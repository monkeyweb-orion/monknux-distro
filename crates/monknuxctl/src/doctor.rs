use crate::{doctor_ext, term};
use anyhow::{Result, bail};
use monknux_core::firewall::FWBULL_CONFIG_PATH;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

impl CheckStatus {
    fn tag(self) -> &'static str {
        match self {
            CheckStatus::Ok => " OK ",
            CheckStatus::Warn => "WARN",
            CheckStatus::Fail => "FAIL",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorCheck {
    pub id: String,
    pub category: String,
    pub status: CheckStatus,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorSummary {
    pub ok: usize,
    pub warn: usize,
    pub fail: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub schema_version: u32,
    pub version: String,
    pub hostname: String,
    pub running_as_root: bool,
    pub summary: DoctorSummary,
    pub checks: Vec<DoctorCheck>,
}

fn check_ok(id: &str, category: &str, message: impl Into<String>) -> DoctorCheck {
    DoctorCheck {
        id: id.to_string(),
        category: category.to_string(),
        status: CheckStatus::Ok,
        message: message.into(),
        hint: None,
    }
}

fn check_warn(
    id: &str,
    category: &str,
    message: impl Into<String>,
    hint: impl Into<String>,
) -> DoctorCheck {
    DoctorCheck {
        id: id.to_string(),
        category: category.to_string(),
        status: CheckStatus::Warn,
        message: message.into(),
        hint: Some(hint.into()),
    }
}

fn check_fail(
    id: &str,
    category: &str,
    message: impl Into<String>,
    hint: impl Into<String>,
) -> DoctorCheck {
    DoctorCheck {
        id: id.to_string(),
        category: category.to_string(),
        status: CheckStatus::Fail,
        message: message.into(),
        hint: Some(hint.into()),
    }
}

fn cmd_stdout(program: &str, args: &[&str]) -> Option<String> {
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

fn read_sysctl(key_path: &str) -> Option<String> {
    let full = Path::new("/proc/sys").join(key_path);
    fs::read_to_string(full).ok().map(|s| s.trim().to_string())
}

pub fn parse_sshd_t_value(output: &str, key: &str) -> Option<String> {
    let key_lower = key.to_ascii_lowercase();
    output.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let k = parts.next()?;
        if k.eq_ignore_ascii_case(&key_lower) {
            parts.next().map(|v| v.to_ascii_lowercase())
        } else {
            None
        }
    })
}

pub fn parse_df_use_percent(output: &str) -> Option<u8> {
    let data_line = output.lines().nth(1)?;
    let pct_tok = data_line.split_whitespace().nth(4)?;
    pct_tok.trim_end_matches('%').parse::<u8>().ok()
}

pub fn evaluate_docker_daemon_json(raw: &str) -> (bool, bool) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return (false, false);
    };
    let live_restore = val
        .get("live-restore")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let log_rot = val
        .get("log-opts")
        .and_then(|v| v.get("max-size"))
        .and_then(|v| v.as_str())
        .is_some_and(|s| !s.is_empty());
    (live_restore, log_rot)
}

fn check_firewall(checks: &mut Vec<DoctorCheck>, is_root: bool) {
    if !is_pkg_installed("fwbull") {
        checks.push(check_warn(
            "fw.installed",
            "firewall",
            "fwbull firewall is not installed",
            "Install the monknux-firewall / fwbull package for host nftables and LFD protection.",
        ));
        return;
    }

    let svc = cmd_stdout("systemctl", &["is-active", "fwbull.service"])
        .unwrap_or_else(|| "inactive".to_string());
    if svc == "active" {
        checks.push(check_ok(
            "fw.service",
            "firewall",
            "fwbull.service is active",
        ));
    } else {
        checks.push(check_fail(
            "fw.service",
            "firewall",
            format!("fwbull.service is {}", svc),
            "Run `sudo systemctl enable --now fwbull.service` or `sudo monknuxctl fw reload`.",
        ));
    }

    if is_root {
        let nft_ok = Command::new("nft")
            .args(["list", "table", "inet", "fwbull"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if nft_ok {
            checks.push(check_ok(
                "fw.nftables",
                "firewall",
                "nftables table `inet fwbull` is loaded",
            ));
        } else {
            checks.push(check_fail(
                "fw.nftables",
                "firewall",
                "nftables table `inet fwbull` is not active",
                "Run `sudo monknuxctl fw reload` to apply firewall rules.",
            ));
        }

        match fs::read_to_string(FWBULL_CONFIG_PATH) {
            Ok(cfg) => {
                let testing = cfg
                    .lines()
                    .any(|l| l.trim().starts_with("testing_mode") && l.contains("true"));
                if testing {
                    checks.push(check_warn(
                        "fw.testing_mode",
                        "firewall",
                        "fwbull is running with testing_mode = true",
                        "Apply a production profile via `sudo monknuxctl fw profile minimal`.",
                    ));
                } else {
                    checks.push(check_ok(
                        "fw.testing_mode",
                        "firewall",
                        "fwbull testing_mode is disabled (production mode)",
                    ));
                }
            }
            Err(_) => {
                checks.push(check_fail(
                    "fw.config",
                    "firewall",
                    format!("{} could not be read", FWBULL_CONFIG_PATH),
                    "Run `sudo monknuxctl fw profile minimal` to generate a valid configuration.",
                ));
            }
        }
    } else {
        checks.push(check_warn(
            "fw.privileges",
            "firewall",
            "Skipped nftables table and fwbull.toml inspection (not running as root)",
            "Re-run with `sudo monknuxctl doctor` for complete firewall and SSH checks.",
        ));
    }
}

fn check_ssh(checks: &mut Vec<DoctorCheck>, is_root: bool) {
    if !is_pkg_installed("openssh-server") {
        checks.push(check_ok(
            "ssh.installed",
            "ssh",
            "openssh-server is not installed",
        ));
        return;
    }

    if !is_root {
        checks.push(check_warn(
            "ssh.privileges",
            "ssh",
            "Skipped effective `sshd -T` inspection (not running as root)",
            "Re-run with `sudo monknuxctl doctor` to verify effective SSH policy.",
        ));
        return;
    }

    let Some(sshd_out) = cmd_stdout("sshd", &["-T"]) else {
        checks.push(check_warn(
            "ssh.sshd_test",
            "ssh",
            "Could not evaluate effective SSH configuration via `sshd -T`",
            "Check `sudo sshd -t` for configuration errors.",
        ));
        return;
    };

    match parse_sshd_t_value(&sshd_out, "permitrootlogin").as_deref() {
        Some("no") | Some("prohibit-password") | Some("without-password") => checks.push(check_ok(
            "ssh.root_login",
            "ssh",
            "SSH root password login is disabled",
        )),
        Some(other) => checks.push(check_fail(
            "ssh.root_login",
            "ssh",
            format!("PermitRootLogin is set to '{}'", other),
            "Set `PermitRootLogin prohibit-password` or `no` in /etc/ssh/sshd_config.d/.",
        )),
        None => {}
    }

    match parse_sshd_t_value(&sshd_out, "passwordauthentication").as_deref() {
        Some("no") => checks.push(check_ok(
            "ssh.password_auth",
            "ssh",
            "SSH PasswordAuthentication is disabled (key-only)",
        )),
        Some(other) => checks.push(check_warn(
            "ssh.password_auth",
            "ssh",
            format!("SSH PasswordAuthentication is '{}'", other),
            "Add an SSH public key and disable password auth in /etc/ssh/sshd_config.d/.",
        )),
        None => {}
    }

    if parse_sshd_t_value(&sshd_out, "permitemptypasswords").as_deref() == Some("yes") {
        checks.push(check_fail(
            "ssh.empty_passwords",
            "ssh",
            "SSH PermitEmptyPasswords is enabled",
            "Set `PermitEmptyPasswords no` in /etc/ssh/sshd_config.d/.",
        ));
    } else {
        checks.push(check_ok(
            "ssh.empty_passwords",
            "ssh",
            "SSH PermitEmptyPasswords is disabled",
        ));
    }
}

fn check_updates(checks: &mut Vec<DoctorCheck>) {
    if !is_pkg_installed("unattended-upgrades") {
        checks.push(check_warn(
            "updates.unattended",
            "updates",
            "unattended-upgrades is not installed",
            "Install `unattended-upgrades` (included in `monknux-firewall`) for automatic security patches.",
        ));
    } else {
        let periodic = cmd_stdout("apt-config", &["dump", "APT::Periodic::Unattended-Upgrade"])
            .unwrap_or_default();
        if periodic.contains("\"1\"") {
            checks.push(check_ok(
                "updates.unattended",
                "updates",
                "Automatic security updates (unattended-upgrades) are enabled",
            ));
        } else {
            checks.push(check_warn(
                "updates.unattended",
                "updates",
                "unattended-upgrades is installed but periodic execution is disabled",
                "Ensure `APT::Periodic::Unattended-Upgrade \"1\";` is set in /etc/apt/apt.conf.d/.",
            ));
        }
    }

    if Path::new("/var/run/reboot-required").exists() {
        checks.push(check_warn(
            "updates.reboot_required",
            "updates",
            "System reboot is required to finish applying updates",
            "Schedule a maintenance reboot (`sudo reboot`).",
        ));
    } else {
        checks.push(check_ok(
            "updates.reboot_required",
            "updates",
            "No pending reboot required",
        ));
    }
}

fn check_kernel_and_mac(checks: &mut Vec<DoctorCheck>) {
    let aa = fs::read_to_string("/sys/module/apparmor/parameters/enabled")
        .map(|s| s.trim().eq_ignore_ascii_case("y"))
        .unwrap_or(false);
    if aa {
        checks.push(check_ok(
            "kernel.apparmor",
            "kernel",
            "AppArmor LSM is enabled",
        ));
    } else {
        checks.push(check_warn(
            "kernel.apparmor",
            "kernel",
            "AppArmor LSM does not appear active",
            "Install and enable `apparmor` for mandatory access control profiles.",
        ));
    }

    let mut weak = Vec::new();
    for (key, min_val) in [
        ("net/ipv4/tcp_syncookies", 1i64),
        ("kernel/kptr_restrict", 1),
        ("kernel/dmesg_restrict", 1),
        ("kernel/unprivileged_bpf_disabled", 1),
        ("fs/protected_hardlinks", 1),
        ("fs/protected_symlinks", 1),
    ] {
        let actual = read_sysctl(key).and_then(|v| v.parse::<i64>().ok());
        if actual.is_none_or(|v| v < min_val) {
            weak.push(key.replace('/', "."));
        }
    }
    if weak.is_empty() {
        checks.push(check_ok(
            "kernel.sysctl",
            "kernel",
            "Core kernel & network hardening sysctls are active",
        ));
    } else {
        checks.push(check_warn(
            "kernel.sysctl",
            "kernel",
            format!("Hardening sysctl(s) not enabled: {}", weak.join(", ")),
            "Install `monknux-firewall` or apply /etc/sysctl.d/99-monknux-security.conf via `sudo sysctl --system`.",
        ));
    }
}

fn check_system_health(checks: &mut Vec<DoctorCheck>) {
    if let Some(failed) = cmd_stdout("systemctl", &["--failed", "--no-legend", "--plain"]) {
        let failed_units: Vec<&str> = failed
            .lines()
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        if failed_units.is_empty() {
            checks.push(check_ok(
                "system.systemd",
                "system",
                "No failed systemd units",
            ));
        } else {
            checks.push(check_fail(
                "system.systemd",
                "system",
                format!("Failed systemd unit(s): {}", failed_units.join(", ")),
                "Inspect logs with `systemctl status <unit>` and `journalctl -xeu <unit>`.",
            ));
        }
    }

    if let Some(df_out) = cmd_stdout("df", &["-P", "/"])
        && let Some(pct) = parse_df_use_percent(&df_out)
    {
        if pct >= 90 {
            checks.push(check_fail(
                "system.disk_root",
                "system",
                format!("Root filesystem usage is critically high ({}%)", pct),
                "Free disk space (`apt-get clean`, `journalctl --vacuum-size=100M`, prune unused container images).",
            ));
        } else if pct >= 80 {
            checks.push(check_warn(
                "system.disk_root",
                "system",
                format!("Root filesystem usage is elevated ({}%)", pct),
                "Monitor disk usage and consider expanding the root volume.",
            ));
        } else {
            checks.push(check_ok(
                "system.disk_root",
                "system",
                format!("Root filesystem usage is healthy ({}%)", pct),
            ));
        }
    }

    let swaps = fs::read_to_string("/proc/swaps")
        .map(|s| s.lines().count().saturating_sub(1))
        .unwrap_or(0);
    if swaps > 0 {
        checks.push(check_ok(
            "system.swap",
            "system",
            format!("Swap/ZRAM is active ({} device(s))", swaps),
        ));
    } else {
        checks.push(check_warn(
            "system.swap",
            "system",
            "No swap or ZRAM device is active",
            "Enable systemd-zram-generator or a swapfile to guard against OOM spikes.",
        ));
    }
}

fn has_fwbull_container_antibypass(fw_cfg: &str, has_podman: bool) -> bool {
    fw_cfg.contains("filter_forward = true")
        && (has_podman || fw_cfg.contains("docker_support = true"))
}

fn check_containers(checks: &mut Vec<DoctorCheck>, is_root: bool) {
    let has_docker = is_pkg_installed("docker-ce");
    let has_podman = is_pkg_installed("podman");
    if !has_docker && !has_podman {
        return;
    }

    if has_docker {
        match fs::read_to_string("/etc/docker/daemon.json") {
            Ok(raw) => {
                let (live_restore, log_rot) = evaluate_docker_daemon_json(&raw);
                if live_restore && log_rot {
                    checks.push(check_ok(
                        "containers.docker_daemon",
                        "containers",
                        "Docker daemon.json enables log rotation and live-restore",
                    ));
                } else {
                    checks.push(check_warn(
                        "containers.docker_daemon",
                        "containers",
                        format!(
                            "Docker daemon.json hardening incomplete (live-restore={}, log-rotation={})",
                            live_restore, log_rot
                        ),
                        "Configure `live-restore: true` and `log-opts.max-size` in /etc/docker/daemon.json.",
                    ));
                }
            }
            Err(_) => checks.push(check_warn(
                "containers.docker_daemon",
                "containers",
                "/etc/docker/daemon.json not found",
                "Configure log rotation and live-restore in /etc/docker/daemon.json.",
            )),
        }
    }

    if is_root
        && is_pkg_installed("fwbull")
        && let Ok(fw_cfg) = fs::read_to_string(FWBULL_CONFIG_PATH)
    {
        if has_fwbull_container_antibypass(&fw_cfg, has_podman) {
            checks.push(check_ok(
                "containers.fwbull_antibypass",
                "containers",
                "fwbull container anti-bypass (`filter_forward`) is enabled",
            ));
        } else {
            checks.push(check_warn(
                "containers.fwbull_antibypass",
                "containers",
                "Container runtime detected but fwbull anti-bypass is not enabled",
                "Run `sudo monknuxctl fw profile containers` to prevent container firewall bypass.",
            ));
        }
    }
}

pub fn run_doctor(json_output: bool, strict: bool) -> Result<()> {
    let is_root = monknux_core::is_effective_root();
    let hostname = cmd_stdout("hostname", &[]).unwrap_or_else(|| "unknown".to_string());

    let mut checks = Vec::new();
    check_firewall(&mut checks, is_root);
    check_ssh(&mut checks, is_root);
    check_updates(&mut checks);
    check_kernel_and_mac(&mut checks);
    check_system_health(&mut checks);
    check_containers(&mut checks, is_root);
    checks.extend(doctor_ext::run_all(
        Path::new(doctor_ext::PROGRAM_DIR),
        doctor_ext::TIMEOUT,
    ));

    let ok = checks
        .iter()
        .filter(|c| c.status == CheckStatus::Ok)
        .count();
    let warn = checks
        .iter()
        .filter(|c| c.status == CheckStatus::Warn)
        .count();
    let fail = checks
        .iter()
        .filter(|c| c.status == CheckStatus::Fail)
        .count();

    let report = DoctorReport {
        schema_version: monknux_core::SCHEMA_VERSION_V1,
        version: monknux_core::MONKNUX_VERSION.to_string(),
        hostname,
        running_as_root: is_root,
        summary: DoctorSummary { ok, warn, fail },
        checks,
    };

    if json_output {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!(
            "{} {}",
            term::brand(&format!(
                "Monknux OS {} Security & Health Doctor",
                report.version
            )),
            term::dim(&format!("(host: {})", report.hostname))
        );
        println!(
            "{}",
            term::dim("------------------------------------------------------------")
        );
        for c in &report.checks {
            let badge = match c.status {
                CheckStatus::Ok => term::ok(&format!("[{}]", c.status.tag())),
                CheckStatus::Warn => term::warn(&format!("[{}]", c.status.tag())),
                CheckStatus::Fail => term::fail(&format!("[{}]", c.status.tag())),
            };
            println!(
                "{} {} {}",
                badge,
                term::key(&format!("{:10}", c.category)),
                c.message
            );
            if let Some(hint) = &c.hint {
                println!("       {}", term::dim(&format!("-> {}", hint)));
            }
        }
        println!(
            "{}",
            term::dim("------------------------------------------------------------")
        );
        let warn_str = if report.summary.warn > 0 {
            term::warn(&format!("{} warning(s)", report.summary.warn))
        } else {
            term::dim("0 warning(s)")
        };
        let fail_str = if report.summary.fail > 0 {
            term::fail(&format!("{} failed", report.summary.fail))
        } else {
            term::dim("0 failed")
        };
        println!(
            "{} {}, {}, {}",
            term::dim("Summary:"),
            term::ok(&format!("{} ok", report.summary.ok)),
            warn_str,
            fail_str
        );
    }

    if report.summary.fail > 0 {
        bail!("doctor reported {} failed check(s)", report.summary.fail);
    }
    if strict && report.summary.warn > 0 {
        bail!(
            "doctor (--strict) reported {} warning(s)",
            report.summary.warn
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sshd_t_directives_case_insensitively() {
        let sample = "port 22\npermitrootlogin prohibit-password\npasswordauthentication no\npermitemptypasswords no\n";
        assert_eq!(
            parse_sshd_t_value(sample, "PermitRootLogin").as_deref(),
            Some("prohibit-password")
        );
        assert_eq!(
            parse_sshd_t_value(sample, "PasswordAuthentication").as_deref(),
            Some("no")
        );
        assert_eq!(parse_sshd_t_value(sample, "MissingDirective"), None);
    }

    #[test]
    fn parses_df_root_percentage() {
        let df_out = "Filesystem     1024-blocks    Used Available Capacity Mounted on\n/dev/vda3         10190136 1420312   8230120      15% /\n";
        assert_eq!(parse_df_use_percent(df_out), Some(15));
        assert_eq!(parse_df_use_percent("header only"), None);
    }

    #[test]
    fn evaluates_docker_daemon_json_hardening() {
        let good = r#"{"live-restore": true, "log-opts": {"max-size": "10m", "max-file": "3"}}"#;
        assert_eq!(evaluate_docker_daemon_json(good), (true, true));

        let partial = r#"{"live-restore": false}"#;
        assert_eq!(evaluate_docker_daemon_json(partial), (false, false));

        assert_eq!(evaluate_docker_daemon_json("not json"), (false, false));
    }

    #[test]
    fn evaluates_fwbull_container_antibypass_after_surgical_patch() {
        let minimal = monknux_core::firewall::render_fwbull_toml(
            monknux_core::firewall::FwbullProfile::Minimal,
            &[2222],
            false,
        );
        assert!(!has_fwbull_container_antibypass(&minimal, false));
        assert!(!has_fwbull_container_antibypass(&minimal, true));

        let docker_patched =
            monknux_core::firewall::patch_fwbull_containers_toml(&minimal, true, false).unwrap();
        assert!(has_fwbull_container_antibypass(&docker_patched, false));
        assert!(docker_patched.contains("2222"));

        let podman_patched =
            monknux_core::firewall::patch_fwbull_containers_toml(&minimal, false, true).unwrap();
        assert!(has_fwbull_container_antibypass(&podman_patched, true));
        assert!(!has_fwbull_container_antibypass(&podman_patched, false));
    }
}
