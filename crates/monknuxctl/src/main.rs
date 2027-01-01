mod config_backup;
mod doctor;
mod doctor_ext;
mod fw_confirm;
mod fw_early;
mod optional;
mod snapshot;
mod term;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use monknux_core::firewall::{
    FWBULL_CONFIG_PATH, FwbullProfile, enable_containers_in_fwbull_config, parse_extra_ports,
    patch_fwbull_containers_toml, render_fwbull_toml,
};
use serde::Serialize;
use std::ffi::OsString;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::process::Command;

const DOCKER_GPG_FINGERPRINT: &str = "9DC858229FC7DD38854AE2D88D81803C0EBFCD88";

#[derive(Parser)]
#[command(
    name = "monknuxctl",
    version,
    about = "Monknux OS server management CLI (powered by fwbull, Docker, and Podman)"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show Monknux OS version, fwbull firewall/LFD, and container runtime status
    Status {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Run a comprehensive security and system health audit
    Doctor {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
        /// Exit non-zero on warnings as well as failures
        #[arg(long)]
        strict: bool,
    },
    /// Manage the Monknux OS firewall powered by fwbull
    Fw {
        #[command(subcommand)]
        action: FwAction,
    },
    /// Manage Monknux OS feature modules (fwbull, docker, podman)
    Module {
        #[command(subcommand)]
        action: ModuleAction,
    },
    /// Export or restore server configuration backups
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Manage Btrfs root filesystem snapshots and rollbacks
    Snapshot {
        #[command(subcommand)]
        action: SnapshotAction,
    },
    // `disable_help_flag`: `--help` goes to the tool, like every other argument
    /// Check the server against security rules (optional package monknux-harden)
    #[command(disable_help_flag = true)]
    Harden {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Encrypted backups outside the server (optional package monknux-backup)
    #[command(disable_help_flag = true)]
    Backup {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
    /// Private access with WireGuard (optional package monknux-tunnel)
    #[command(disable_help_flag = true)]
    Tunnel {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<OsString>,
    },
}

#[derive(Subcommand)]
enum SnapshotAction {
    /// List available Btrfs snapshots in /.snapshots
    List {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },
    /// Create a new Btrfs snapshot of the root filesystem (/)
    Create {
        /// Human-readable description for this snapshot
        #[arg(short, long)]
        description: Option<String>,
        /// Snapshot trigger tag (default: manual)
        #[arg(long, default_value = "manual")]
        trigger: String,
        /// Create a writable snapshot instead of read-only
        #[arg(long)]
        writable: bool,
        /// Keep at most N snapshots for this trigger (prunes oldest)
        #[arg(long)]
        keep: Option<usize>,
    },
    /// Roll back the root subvolume (@) to a previous snapshot (takes effect after reboot)
    Rollback {
        /// Snapshot ID from `monknuxctl snapshot list`
        id: String,
        /// Do not preserve the current root subvolume as a pre-rollback snapshot
        #[arg(long)]
        no_backup: bool,
        /// Proceed even if separate /var or /boot mountpoints are detected outside @
        #[arg(long)]
        force: bool,
    },
    /// Delete a Btrfs snapshot by ID
    Delete {
        /// Snapshot ID to delete
        id: String,
    },
    /// Regenerate GRUB boot menu entries for Btrfs recovery snapshots
    RefreshGrub,
    /// Internal APT DPkg::Pre-Invoke hook (no-op on non-Btrfs systems)
    #[command(hide = true)]
    AutoApt,
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Export Monknux OS, firewall, SSH, network, and container configs to a .tar.gz archive
    Export {
        /// Output .tar.gz path (created with mode 0600)
        #[arg(default_value = "/root/monknux-config-backup.tar.gz")]
        output: PathBuf,
    },
    /// Restore configuration files from a backup archive
    Restore {
        /// Path to the backup .tar.gz archive
        archive: PathBuf,
        /// List files that would be restored without modifying the system
        #[arg(long)]
        dry_run: bool,
        /// Reload systemd, sysctl, and active fwbull rules after restoring
        #[arg(long)]
        reload: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ProfileArg {
    Minimal,
    Web,
    Containers,
    Bastion,
}

impl From<ProfileArg> for FwbullProfile {
    fn from(p: ProfileArg) -> Self {
        match p {
            ProfileArg::Minimal => FwbullProfile::Minimal,
            ProfileArg::Web => FwbullProfile::Web,
            ProfileArg::Containers => FwbullProfile::Containers,
            ProfileArg::Bastion => FwbullProfile::Bastion,
        }
    }
}

#[derive(Subcommand)]
enum FwAction {
    /// Show fwbull firewall status and active nftables table
    Status,
    /// Launch interactive fwbulltop TUI dashboard
    Top,
    /// Audit listening sockets against fwbull rules (fwbull audit)
    Audit,
    /// Reload/restart fwbull ruleset (fwbull restart)
    Reload,
    /// Allow an IP or CIDR permanently (fwbull -a)
    AllowIp {
        ip: String,
        #[arg(default_value = "Allowed via monknuxctl")]
        comment: String,
    },
    /// Deny/ban an IP or CIDR permanently (fwbull -d)
    DenyIp {
        ip: String,
        #[arg(default_value = "Denied via monknuxctl")]
        comment: String,
    },
    /// Apply a Monknux OS fwbull production profile and restart fwbull
    Profile {
        profile: ProfileArg,
        #[arg(long, default_value = "")]
        extra_tcp: String,
        #[arg(long)]
        containers: bool,
        /// Anti-lockout confirmation timer in seconds (5-600); rolls back automatically if unconfirmed
        #[arg(long, value_name = "SECONDS")]
        confirm: Option<u64>,
    },
    /// Confirm a pending anti-lockout firewall profile change (cancels automatic rollback)
    Confirm,
    /// Render a fwbull.toml profile to stdout without applying it
    Render {
        #[arg(default_value = "minimal")]
        profile: ProfileArg,
        #[arg(long, default_value = "")]
        extra_tcp: String,
        #[arg(long)]
        containers: bool,
    },
    /// Internal detached rollback timer watchdog
    #[command(hide = true)]
    RollbackWatchdog {
        #[arg(long)]
        token: String,
        #[arg(long)]
        delay: u64,
    },
    /// Internal: undo an unconfirmed change at boot (monknux-fw-rollback.service)
    #[command(hide = true)]
    BootRollback,
    /// Internal: load the early firewall rules (monknux-fw-early.service)
    #[command(hide = true)]
    BootLoad,
    /// Internal: remove the early rules once fwbull is ready (monknux-fw-early-release.service)
    #[command(hide = true)]
    BootRelease,
}

#[derive(Clone, Copy, ValueEnum)]
enum ModuleName {
    Docker,
    Podman,
}

#[derive(Subcommand)]
enum ModuleAction {
    /// List Monknux OS modules and installation state
    List,
    /// Enable and install a Monknux OS container runtime module
    Enable {
        module: ModuleName,
        /// Anti-lockout confirmation timer in seconds (5-600) when updating fwbull
        #[arg(long, value_name = "SECONDS")]
        confirm: Option<u64>,
    },
}

fn cmd_output_trimmed(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

fn is_pkg_installed(pkg: &str) -> bool {
    Command::new("dpkg-query")
        .args(["-W", "-f=${Status}", pkg])
        .output()
        .map(|o| {
            o.status.success()
                && String::from_utf8_lossy(&o.stdout).contains("install ok installed")
        })
        .unwrap_or(false)
}

fn run_passthrough(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("failed to execute `{}`", program))?;
    if !status.success() {
        bail!(
            "`{} {}` exited with {:?}",
            program,
            args.join(" "),
            status.code()
        );
    }
    Ok(())
}

#[derive(Serialize)]
struct StatusSnapshot {
    schema_version: u32,
    os: String,
    version: String,
    flavor: String,
    locality: String,
    hostname: String,
    kernel: String,
    fwbull_version: Option<String>,
    fwbull_service: String,
    fwbull_nft_active: bool,
    docker_version: Option<String>,
    podman_version: Option<String>,
}

fn handle_status(json_output: bool) -> Result<()> {
    let os = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines().find(|l| l.starts_with("PRETTY_NAME=")).map(|l| {
                l.trim_start_matches("PRETTY_NAME=")
                    .trim_matches('"')
                    .to_string()
            })
        })
        .unwrap_or_else(|| format!("Monknux OS {}", monknux_core::MONKNUX_VERSION));

    let flavor = fs::read_to_string("/etc/monknux/flavor")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());

    let locality = fs::read_to_string("/etc/monknux/locality")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "-".to_string());

    let kernel = cmd_output_trimmed("uname", &["-r"]).unwrap_or_else(|| "unknown".to_string());
    let hostname = cmd_output_trimmed("hostname", &[]).unwrap_or_else(|| "unknown".to_string());

    let fwbull_ver = cmd_output_trimmed("fwbull", &["--version"]);
    let fwbull_service = cmd_output_trimmed("systemctl", &["is-active", "fwbull.service"])
        .unwrap_or_else(|| "inactive".to_string());
    let fwbull_nft = Command::new("nft")
        .args(["list", "table", "inet", "fwbull"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    let docker_ver = cmd_output_trimmed("docker", &["--version"]);
    let podman_ver = cmd_output_trimmed("podman", &["--version"]);

    if json_output {
        let snap = StatusSnapshot {
            schema_version: monknux_core::SCHEMA_VERSION_V1,
            os,
            version: monknux_core::MONKNUX_VERSION.to_string(),
            flavor,
            locality,
            hostname,
            kernel,
            fwbull_version: fwbull_ver,
            fwbull_service,
            fwbull_nft_active: fwbull_nft,
            docker_version: docker_ver,
            podman_version: podman_ver,
        };
        println!("{}", serde_json::to_string_pretty(&snap)?);
        return Ok(());
    }

    println!("{}", term::brand("Monknux OS System Status"));
    println!("  {} {}", term::key("OS:      "), term::bold(&os));
    println!(
        "  {} {}",
        term::key("Version: "),
        monknux_core::MONKNUX_VERSION
    );
    println!("  {} {}", term::key("Flavor:  "), flavor);
    println!("  {} {}", term::key("Locality:"), locality);
    println!("  {} {}", term::key("Hostname:"), hostname);
    println!("  {} {}", term::key("Kernel:  "), term::dim(&kernel));
    match fwbull_ver {
        Some(ver) => {
            let svc_colored = if fwbull_service == "active" {
                term::ok(&fwbull_service)
            } else {
                term::fail(&fwbull_service)
            };
            let nft_colored = if fwbull_nft {
                term::ok("ACTIVE")
            } else {
                term::fail("inactive")
            };
            println!(
                "  {} {} (service: {}, nft table inet fwbull: {})",
                term::key("Firewall:"),
                ver,
                svc_colored,
                nft_colored
            );
        }
        None => println!(
            "  {} {}",
            term::key("Firewall:"),
            term::dim("fwbull not installed")
        ),
    }
    println!(
        "  {} {}",
        term::key("Docker:  "),
        docker_ver.unwrap_or_else(|| term::dim("not installed"))
    );
    println!(
        "  {} {}",
        term::key("Podman:  "),
        podman_ver.unwrap_or_else(|| term::dim("not installed"))
    );

    if fwbull_nft {
        println!(
            "\n{} Run {} for live TUI monitor or {} for a full security audit.",
            term::dim("Tip:"),
            term::accent("sudo fwbulltop"),
            term::accent("sudo monknuxctl doctor")
        );
    }
    Ok(())
}

fn validate_ip_or_cidr(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        bail!("invalid IP or CIDR '{}'", raw);
    }
    if let Some((ip_part, prefix_part)) = trimmed.split_once('/') {
        let ip: IpAddr = ip_part
            .parse()
            .with_context(|| format!("invalid IP address '{}'", ip_part))?;
        let prefix: u8 = prefix_part
            .parse()
            .with_context(|| format!("invalid CIDR prefix '/{}'", prefix_part))?;
        let max_prefix = if ip.is_ipv4() { 32 } else { 128 };
        if prefix > max_prefix {
            bail!("CIDR prefix /{} exceeds maximum /{}", prefix, max_prefix);
        }
        Ok(format!("{}/{}", ip, prefix))
    } else {
        let ip: IpAddr = trimmed
            .parse()
            .with_context(|| format!("invalid IP address '{}'", trimmed))?;
        Ok(ip.to_string())
    }
}

fn validate_comment(comment: &str) -> Result<()> {
    if comment.starts_with('-') || comment.chars().any(|c| c.is_control()) {
        bail!("comment cannot start with '-' or contain control characters");
    }
    Ok(())
}

fn verify_gpg_fingerprint(key_path: &Path, expected_fpr: &str) -> Result<()> {
    let tmp_gnupg = std::env::temp_dir().join(format!("monknux-gpg-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_gnupg);
    fs::create_dir_all(&tmp_gnupg)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp_gnupg, fs::Permissions::from_mode(0o700));
    }

    let out = Command::new("gpg")
        .arg("--homedir")
        .arg(&tmp_gnupg)
        .args(["--batch", "--show-keys", "--with-colons"])
        .arg(key_path)
        .output()
        .context("failed to execute `gpg` to verify repository key fingerprint")?;
    let _ = fs::remove_dir_all(&tmp_gnupg);

    if !out.status.success() {
        bail!(
            "gpg failed to inspect downloaded key: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let stdout = String::from_utf8_lossy(&out.stdout);
    let matched = stdout.lines().any(|line| {
        line.starts_with("fpr:")
            && line
                .split(':')
                .nth(9)
                .is_some_and(|fpr| fpr.eq_ignore_ascii_case(expected_fpr))
    });
    if !matched {
        bail!(
            "GPG fingerprint mismatch for {} (expected {})",
            key_path.display(),
            expected_fpr
        );
    }
    Ok(())
}

fn handle_fw(action: FwAction) -> Result<()> {
    match action {
        FwAction::Status => {
            monknux_core::require_root("monknuxctl fw status")?;
            run_passthrough("fwbull", &["status"])
        }
        FwAction::Top => {
            monknux_core::require_root("monknuxctl fw top")?;
            run_passthrough("fwbulltop", &[])
        }
        FwAction::Audit => {
            monknux_core::require_root("monknuxctl fw audit")?;
            run_passthrough("fwbull", &["audit"])
        }
        FwAction::Reload => {
            monknux_core::require_root("monknuxctl fw reload")?;
            run_passthrough("fwbull", &["restart"])
        }
        FwAction::AllowIp { ip, comment } => {
            monknux_core::require_root("monknuxctl fw allow-ip")?;
            let clean_ip = validate_ip_or_cidr(&ip)?;
            validate_comment(&comment)?;
            run_passthrough("fwbull", &["-a", &clean_ip, &comment])
        }
        FwAction::DenyIp { ip, comment } => {
            monknux_core::require_root("monknuxctl fw deny-ip")?;
            let clean_ip = validate_ip_or_cidr(&ip)?;
            validate_comment(&comment)?;
            run_passthrough("fwbull", &["-d", &clean_ip, &comment])
        }
        FwAction::Profile {
            profile,
            extra_tcp,
            containers,
            confirm,
        } => {
            monknux_core::require_root("monknuxctl fw profile")?;
            let ports = parse_extra_ports(&extra_tcp)?;
            let prof: FwbullProfile = profile.into();
            let auto_containers = containers
                || prof == FwbullProfile::Containers
                || is_pkg_installed("docker-ce")
                || is_pkg_installed("podman");
            if let Some(confirm_secs) = confirm {
                fw_confirm::apply_profile_with_confirm(prof, &ports, auto_containers, confirm_secs)
            } else {
                fw_confirm::settle_pending_change()?;
                fw_confirm::write_profile_config(
                    Path::new(FWBULL_CONFIG_PATH),
                    prof,
                    &ports,
                    auto_containers,
                )?;
                run_passthrough("fwbull", &["restart"])?;
                println!(
                    "Applied fwbull profile '{}' (containers={}) and restarted fwbull.",
                    prof, auto_containers
                );
                Ok(())
            }
        }
        FwAction::Confirm => fw_confirm::handle_confirm_command(),
        FwAction::Render {
            profile,
            extra_tcp,
            containers,
        } => {
            let ports = parse_extra_ports(&extra_tcp)?;
            print!("{}", render_fwbull_toml(profile.into(), &ports, containers));
            Ok(())
        }
        FwAction::RollbackWatchdog { token, delay } => {
            fw_confirm::handle_rollback_watchdog(&token, delay)
        }
        FwAction::BootRollback => fw_confirm::handle_boot_rollback(),
        FwAction::BootLoad => fw_early::handle_boot_load(),
        FwAction::BootRelease => fw_early::handle_boot_release(),
    }
}

fn run_apt_install(pkgs: &[&str]) -> Result<()> {
    let upd = Command::new("apt-get").arg("update").status()?;
    if !upd.success() {
        bail!("apt-get update failed");
    }
    let mut args = vec!["install", "-y", "--no-install-recommends"];
    args.extend_from_slice(pkgs);
    let inst = Command::new("apt-get")
        .env("DEBIAN_FRONTEND", "noninteractive")
        .args(&args)
        .status()?;
    if !inst.success() {
        bail!("apt-get install failed for {:?}", pkgs);
    }
    Ok(())
}

fn sync_fwbull_for_containers(
    module_name: &str,
    enable_docker: bool,
    enable_podman: bool,
    confirm: Option<u64>,
) -> Result<()> {
    if !is_pkg_installed("fwbull") {
        return Ok(());
    }

    fw_confirm::settle_pending_change()?;

    let cfg_path = Path::new(FWBULL_CONFIG_PATH);
    if let Some(confirm_secs) = confirm {
        if cfg_path.is_file() {
            let raw = fs::read_to_string(cfg_path)
                .with_context(|| format!("failed to read {}", cfg_path.display()))?;
            let patched = patch_fwbull_containers_toml(&raw, enable_docker, enable_podman)?;
            if patched == raw {
                println!(
                    "fwbull [containers] anti-bypass is already enabled; no firewall reload needed."
                );
                return Ok(());
            }
        }
        return fw_confirm::apply_containers_update_with_confirm(
            module_name,
            enable_docker,
            enable_podman,
            confirm_secs,
        );
    }

    let previous = fs::read(cfg_path).ok();
    let changed = enable_containers_in_fwbull_config(cfg_path, enable_docker, enable_podman)?;
    if !changed {
        println!("fwbull [containers] anti-bypass is already enabled.");
        return Ok(());
    }

    if let Err(e) = run_passthrough("fwbull", &["restart"]) {
        if let Some(prev_bytes) = previous {
            let _ = fs::write(cfg_path, prev_bytes);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(cfg_path, fs::Permissions::from_mode(0o600));
            }
            let _ = run_passthrough("fwbull", &["restart"]);
        }
        return Err(e).context(
            "failed to restart fwbull after updating [containers]; previous fwbull.toml restored",
        );
    }

    println!(
        "Updated [containers] anti-bypass in {} (existing ports & IP lists preserved) and restarted fwbull.",
        FWBULL_CONFIG_PATH
    );
    Ok(())
}

fn handle_module(action: ModuleAction) -> Result<()> {
    match action {
        ModuleAction::List => {
            for (name, pkg) in [
                ("fwbull", "fwbull"),
                ("docker", "docker-ce"),
                ("podman", "podman"),
            ] {
                let state = if is_pkg_installed(pkg) {
                    term::ok("[installed]")
                } else {
                    term::dim("[available]")
                };
                println!("  {} {}", term::key(&format!("{:10}", name)), state);
            }
        }
        ModuleAction::Enable { module, confirm } => {
            monknux_core::require_root("monknuxctl module enable")?;
            if let Some(secs) = confirm {
                fw_confirm::validate_confirm_secs(secs)?;
            }
            match module {
                ModuleName::Docker => {
                    fs::create_dir_all("/etc/apt/keyrings")?;
                    let tmp_key =
                        std::env::temp_dir().join(format!("docker-key-{}.asc", std::process::id()));
                    let status = Command::new("curl")
                        .args([
                            "-fsSL",
                            "https://download.docker.com/linux/debian/gpg",
                            "-o",
                        ])
                        .arg(&tmp_key)
                        .status()
                        .context("failed to download Docker GPG key")?;
                    if !status.success() {
                        let _ = fs::remove_file(&tmp_key);
                        bail!("failed to fetch download.docker.com GPG key");
                    }
                    if let Err(e) = verify_gpg_fingerprint(&tmp_key, DOCKER_GPG_FINGERPRINT) {
                        let _ = fs::remove_file(&tmp_key);
                        return Err(e);
                    }
                    fs::copy(&tmp_key, "/etc/apt/keyrings/docker.asc")?;
                    let _ = fs::remove_file(&tmp_key);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = fs::set_permissions(
                            "/etc/apt/keyrings/docker.asc",
                            fs::Permissions::from_mode(0o644),
                        );
                    }
                    fs::write(
                        "/etc/apt/sources.list.d/docker.sources",
                        "Types: deb\nURIs: https://download.docker.com/linux/debian\nSuites: trixie\nComponents: stable\nSigned-By: /etc/apt/keyrings/docker.asc\n",
                    )?;
                    run_apt_install(&[
                        "docker-ce",
                        "docker-ce-cli",
                        "containerd.io",
                        "docker-buildx-plugin",
                        "docker-compose-plugin",
                    ])?;
                    fs::create_dir_all("/etc/docker")?;
                    if !std::path::Path::new("/etc/docker/daemon.json").exists() {
                        fs::write(
                            "/etc/docker/daemon.json",
                            "{\n  \"log-driver\": \"json-file\",\n  \"log-opts\": { \"max-size\": \"10m\", \"max-file\": \"3\" },\n  \"live-restore\": true\n}\n",
                        )?;
                    }
                    fs::create_dir_all("/etc/apt/apt.conf.d")?;
                    fs::write(
                        "/etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades",
                        "// Monknux OS: include official Docker Engine APT repository in unattended-upgrades\nUnattended-Upgrade::Origins-Pattern {\n    \"origin=Docker,codename=${distro_codename}\";\n};\n",
                    )?;
                    let _ = Command::new("systemctl")
                        .args(["enable", "--now", "docker.service"])
                        .status();
                    sync_fwbull_for_containers("docker", true, false, confirm)?;
                    println!("Official Docker Engine enabled (including unattended-upgrades).");
                }
                ModuleName::Podman => {
                    run_apt_install(&[
                        "podman",
                        "uidmap",
                        "slirp4netns",
                        "passt",
                        "fuse-overlayfs",
                        "dbus-user-session",
                    ])?;
                    let _ = Command::new("systemctl")
                        .args(["enable", "--now", "podman.socket"])
                        .status();
                    sync_fwbull_for_containers("podman", false, true, confirm)?;
                    println!("Podman module enabled.");
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Status { json } => handle_status(json),
        Commands::Doctor { json, strict } => doctor::run_doctor(json, strict),
        Commands::Fw { action } => handle_fw(action),
        Commands::Module { action } => handle_module(action),
        Commands::Config { action } => match action {
            ConfigAction::Export { output } => config_backup::handle_export(&output),
            ConfigAction::Restore {
                archive,
                dry_run,
                reload,
            } => config_backup::handle_restore(&archive, dry_run, reload),
        },
        Commands::Snapshot { action } => match action {
            SnapshotAction::List { json } => snapshot::handle_list(json),
            SnapshotAction::Create {
                description,
                trigger,
                writable,
                keep,
            } => snapshot::handle_create(description, trigger, writable, keep),
            SnapshotAction::Rollback {
                id,
                no_backup,
                force,
            } => snapshot::handle_rollback(&id, no_backup, force),
            SnapshotAction::Delete { id } => snapshot::handle_delete(&id),
            SnapshotAction::RefreshGrub => snapshot::handle_refresh_grub(),
            SnapshotAction::AutoApt => snapshot::handle_auto_apt(),
        },
        Commands::Harden { args } => optional::run(optional::Tool::Harden, &args),
        Commands::Backup { args } => optional::run(optional::Tool::Backup, &args),
        Commands::Tunnel { args } => optional::run(optional::Tool::Tunnel, &args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn optional_tools_get_every_argument() {
        for sent in [
            &[][..],
            &["--help"],
            &["-h"],
            &["report", "--json", "--source", "anssi"],
            &["restore", "latest", "--target", "/var/restore", "--help"],
        ] {
            let line = |tool| ["monknuxctl", tool].into_iter().chain(sent.iter().copied());
            let Commands::Harden { args } = Cli::try_parse_from(line("harden")).unwrap().command
            else {
                panic!("not harden");
            };
            assert_eq!(args, sent);
            let Commands::Backup { args } = Cli::try_parse_from(line("backup")).unwrap().command
            else {
                panic!("not backup");
            };
            assert_eq!(args, sent);
            let Commands::Tunnel { args } = Cli::try_parse_from(line("tunnel")).unwrap().command
            else {
                panic!("not tunnel");
            };
            assert_eq!(args, sent);
        }
    }

    #[test]
    fn parses_status_and_module_subcommands() {
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "status"])
                .unwrap()
                .command,
            Commands::Status { json: false }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "status", "--json"])
                .unwrap()
                .command,
            Commands::Status { json: true }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "doctor", "--json", "--strict"])
                .unwrap()
                .command,
            Commands::Doctor {
                json: true,
                strict: true
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "config", "export", "/tmp/out.tar.gz"])
                .unwrap()
                .command,
            Commands::Config {
                action: ConfigAction::Export { .. }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "monknuxctl",
                "config",
                "restore",
                "/tmp/out.tar.gz",
                "--dry-run",
                "--reload"
            ])
            .unwrap()
            .command,
            Commands::Config {
                action: ConfigAction::Restore {
                    dry_run: true,
                    reload: true,
                    ..
                }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "module", "list"])
                .unwrap()
                .command,
            Commands::Module {
                action: ModuleAction::List
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "module", "enable", "docker"])
                .unwrap()
                .command,
            Commands::Module {
                action: ModuleAction::Enable {
                    module: ModuleName::Docker,
                    confirm: None,
                }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "monknuxctl",
                "module",
                "enable",
                "podman",
                "--confirm",
                "60"
            ])
            .unwrap()
            .command,
            Commands::Module {
                action: ModuleAction::Enable {
                    module: ModuleName::Podman,
                    confirm: Some(60),
                }
            }
        ));
    }

    #[test]
    fn parses_fw_profile_and_render_flags() {
        let cli = Cli::try_parse_from([
            "monknuxctl",
            "fw",
            "profile",
            "web",
            "--extra-tcp",
            "8080,8443",
            "--containers",
            "--confirm",
            "60",
        ])
        .unwrap();
        match cli.command {
            Commands::Fw {
                action:
                    FwAction::Profile {
                        profile,
                        extra_tcp,
                        containers,
                        confirm,
                    },
            } => {
                assert_eq!(FwbullProfile::from(profile), FwbullProfile::Web);
                assert_eq!(extra_tcp, "8080,8443");
                assert!(containers);
                assert_eq!(confirm, Some(60));
            }
            _ => panic!("expected fw profile command"),
        }

        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "fw", "confirm"])
                .unwrap()
                .command,
            Commands::Fw {
                action: FwAction::Confirm
            }
        ));
    }

    #[test]
    fn parses_snapshot_subcommands() {
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "snapshot", "list", "--json"])
                .unwrap()
                .command,
            Commands::Snapshot {
                action: SnapshotAction::List { json: true }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "monknuxctl",
                "snapshot",
                "create",
                "--description",
                "pre-kernel",
                "--keep",
                "5"
            ])
            .unwrap()
            .command,
            Commands::Snapshot {
                action: SnapshotAction::Create {
                    keep: Some(5),
                    writable: false,
                    ..
                }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "snapshot", "rollback", "20261215-160000-apt"])
                .unwrap()
                .command,
            Commands::Snapshot {
                action: SnapshotAction::Rollback {
                    no_backup: false,
                    force: false,
                    ..
                }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from([
                "monknuxctl",
                "snapshot",
                "rollback",
                "20261215-160000-apt",
                "--force"
            ])
            .unwrap()
            .command,
            Commands::Snapshot {
                action: SnapshotAction::Rollback {
                    no_backup: false,
                    force: true,
                    ..
                }
            }
        ));
        assert!(matches!(
            Cli::try_parse_from(["monknuxctl", "snapshot", "delete", "20261215-160000-apt"])
                .unwrap()
                .command,
            Commands::Snapshot {
                action: SnapshotAction::Delete { .. }
            }
        ));
    }

    #[test]
    fn parses_fw_allow_and_deny_ip() {
        let allow = Cli::try_parse_from(["monknuxctl", "fw", "allow-ip", "203.0.113.10"]).unwrap();
        assert!(matches!(
            allow.command,
            Commands::Fw {
                action: FwAction::AllowIp { .. }
            }
        ));

        let deny =
            Cli::try_parse_from(["monknuxctl", "fw", "deny-ip", "198.51.100.5", "brute force"])
                .unwrap();
        assert!(matches!(
            deny.command,
            Commands::Fw {
                action: FwAction::DenyIp { .. }
            }
        ));
    }

    #[test]
    fn validates_ip_cidr_and_comments() {
        assert_eq!(validate_ip_or_cidr("203.0.113.10").unwrap(), "203.0.113.10");
        assert_eq!(
            validate_ip_or_cidr("198.51.100.0/24").unwrap(),
            "198.51.100.0/24"
        );
        assert_eq!(
            validate_ip_or_cidr("2001:db8::/32").unwrap(),
            "2001:db8::/32"
        );
        assert!(validate_ip_or_cidr("--flush").is_err());
        assert!(validate_ip_or_cidr("198.51.100.0/33").is_err());
        assert!(validate_ip_or_cidr("2001:db8::/129").is_err());
        assert!(validate_ip_or_cidr("1.2.3.4\n5.6.7.8").is_err());

        assert!(validate_comment("Allowed via monknuxctl").is_ok());
        assert!(validate_comment("-x").is_err());
        assert!(validate_comment("bad\nline").is_err());
    }

    #[test]
    fn frozen_v1_cli_json_schemas_match_rust_reports() {
        let assert_matches_schema = |schema_rel: &str, value: &serde_json::Value| {
            let schema_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(schema_rel);
            let schema: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(&schema_path).unwrap()).unwrap();
            let props = schema["properties"].as_object().unwrap();
            let obj = value.as_object().unwrap();
            for key in obj.keys() {
                assert!(
                    props.contains_key(key),
                    "field '{}' missing from {}",
                    key,
                    schema_rel
                );
            }
            for req in schema["required"].as_array().unwrap() {
                let req_key = req.as_str().unwrap();
                assert!(
                    obj.contains_key(req_key),
                    "required key '{}' missing from serialized output for {}",
                    req_key,
                    schema_rel
                );
            }
        };

        let status = StatusSnapshot {
            schema_version: monknux_core::SCHEMA_VERSION_V1,
            os: "Monknux OS 0.5.1".to_string(),
            version: monknux_core::MONKNUX_VERSION.to_string(),
            flavor: "vps-secure".to_string(),
            locality: "US".to_string(),
            hostname: "node01".to_string(),
            kernel: "6.12.0".to_string(),
            fwbull_version: Some("0.1.0".to_string()),
            fwbull_service: "active".to_string(),
            fwbull_nft_active: true,
            docker_version: None,
            podman_version: None,
        };
        assert_matches_schema(
            "../../schemas/v1/monknuxctl-status.schema.json",
            &serde_json::to_value(&status).unwrap(),
        );

        let doctor = doctor::DoctorReport {
            schema_version: monknux_core::SCHEMA_VERSION_V1,
            version: monknux_core::MONKNUX_VERSION.to_string(),
            hostname: "node01".to_string(),
            running_as_root: true,
            summary: doctor::DoctorSummary {
                ok: 1,
                warn: 0,
                fail: 0,
            },
            checks: vec![doctor::DoctorCheck {
                id: "firewall.fwbull".to_string(),
                category: "firewall".to_string(),
                status: doctor::CheckStatus::Ok,
                message: "active".to_string(),
                hint: None,
            }],
        };
        assert_matches_schema(
            "../../schemas/v1/monknuxctl-doctor.schema.json",
            &serde_json::to_value(&doctor).unwrap(),
        );

        let snap_list = snapshot::SnapshotListReport {
            schema_version: monknux_core::SCHEMA_VERSION_V1,
            btrfs_root: true,
            booted_snapshot: None,
            snapshots_dir: snapshot::SNAPSHOT_DIR.to_string(),
            snapshots: vec![snapshot::SnapshotMeta {
                id: "20261228-090000-apt".to_string(),
                created_at: "2026-12-28T09:00:00Z".to_string(),
                created_unix: 1_798_448_400,
                trigger: "apt".to_string(),
                description: "pre-apt".to_string(),
                kernel: "6.12.0".to_string(),
                monknux_version: monknux_core::MONKNUX_VERSION.to_string(),
                readonly: true,
            }],
        };
        assert_matches_schema(
            "../../schemas/v1/monknuxctl-snapshot-list.schema.json",
            &serde_json::to_value(&snap_list).unwrap(),
        );
    }
}
