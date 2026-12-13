use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use monknux_core::firewall::{
    FWBULL_CONFIG_PATH, FwbullProfile, parse_extra_ports, render_fwbull_toml, write_fwbull_config,
};
use std::fs;
use std::process::Command;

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
    Status,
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
    },
    /// Render a fwbull.toml profile to stdout without applying it
    Render {
        #[arg(default_value = "minimal")]
        profile: ProfileArg,
        #[arg(long, default_value = "")]
        extra_tcp: String,
        #[arg(long)]
        containers: bool,
    },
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
    Enable { module: ModuleName },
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
        bail!("`{} {}` exited with {:?}", program, args.join(" "), status.code());
    }
    Ok(())
}

fn handle_status() -> Result<()> {
    let os = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string())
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

    println!("Monknux OS System Status");
    println!("  OS:       {}", os);
    println!("  Version:  {}", monknux_core::MONKNUX_VERSION);
    println!("  Flavor:   {}", flavor);
    println!("  Locality: {}", locality);
    println!("  Hostname: {}", hostname);
    println!("  Kernel:   {}", kernel);
    match fwbull_ver {
        Some(ver) => println!(
            "  Firewall: {} (service: {}, nft table inet fwbull: {})",
            ver,
            fwbull_service,
            if fwbull_nft { "ACTIVE" } else { "inactive" }
        ),
        None => println!("  Firewall: fwbull not installed"),
    }
    println!(
        "  Docker:   {}",
        docker_ver.unwrap_or_else(|| "not installed".to_string())
    );
    println!(
        "  Podman:   {}",
        podman_ver.unwrap_or_else(|| "not installed".to_string())
    );

    if fwbull_nft {
        println!("\nTip: Run `sudo fwbulltop` for live TUI monitor or `sudo fwbull audit` for port audit.");
    }
    Ok(())
}

fn handle_fw(action: FwAction) -> Result<()> {
    match action {
        FwAction::Status => run_passthrough("fwbull", &["status"]),
        FwAction::Top => run_passthrough("fwbulltop", &[]),
        FwAction::Audit => run_passthrough("fwbull", &["audit"]),
        FwAction::Reload => run_passthrough("fwbull", &["restart"]),
        FwAction::AllowIp { ip, comment } => run_passthrough("fwbull", &["-a", &ip, &comment]),
        FwAction::DenyIp { ip, comment } => run_passthrough("fwbull", &["-d", &ip, &comment]),
        FwAction::Profile {
            profile,
            extra_tcp,
            containers,
        } => {
            let ports = parse_extra_ports(&extra_tcp)?;
            let prof: FwbullProfile = profile.into();
            let auto_containers = containers
                || prof == FwbullProfile::Containers
                || is_pkg_installed("docker-ce")
                || is_pkg_installed("podman");
            write_fwbull_config(FWBULL_CONFIG_PATH, prof, &ports, auto_containers)?;
            run_passthrough("fwbull", &["restart"])?;
            println!(
                "Applied fwbull profile '{}' (containers={}) and restarted fwbull.",
                prof, auto_containers
            );
            Ok(())
        }
        FwAction::Render {
            profile,
            extra_tcp,
            containers,
        } => {
            let ports = parse_extra_ports(&extra_tcp)?;
            print!("{}", render_fwbull_toml(profile.into(), &ports, containers));
            Ok(())
        }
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

fn handle_module(action: ModuleAction) -> Result<()> {
    match action {
        ModuleAction::List => {
            for (name, pkg) in [
                ("fwbull", "fwbull"),
                ("docker", "docker-ce"),
                ("podman", "podman"),
            ] {
                let state = if is_pkg_installed(pkg) {
                    "installed"
                } else {
                    "available"
                };
                println!("  {:10} [{}]", name, state);
            }
        }
        ModuleAction::Enable { module } => match module {
            ModuleName::Docker => {
                fs::create_dir_all("/etc/apt/keyrings")?;
                let status = Command::new("curl")
                    .args([
                        "-fsSL",
                        "https://download.docker.com/linux/debian/gpg",
                        "-o",
                        "/etc/apt/keyrings/docker.asc",
                    ])
                    .status()
                    .context("failed to download Docker GPG key")?;
                if !status.success() {
                    bail!("failed to fetch download.docker.com GPG key");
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
                let _ = Command::new("systemctl")
                    .args(["enable", "--now", "docker.service"])
                    .status();
                println!("Official Docker Engine enabled.");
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
                println!("Podman module enabled.");
            }
        },
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Status => handle_status(),
        Commands::Fw { action } => handle_fw(action),
        Commands::Module { action } => handle_module(action),
    }
}
