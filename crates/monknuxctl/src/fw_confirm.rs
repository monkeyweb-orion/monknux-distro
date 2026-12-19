use crate::term;
use anyhow::{Context, Result, bail};
use monknux_core::firewall::{
    FWBULL_CONFIG_PATH, FwbullProfile, enable_containers_in_fwbull_config, write_fwbull_config,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const MIN_CONFIRM_SECS: u64 = 5;
pub const MAX_CONFIRM_SECS: u64 = 600;

const PENDING_STATE_PATH: &str = "/run/monknux-fw-confirm.json";
const BACKUP_CONFIG_PATH: &str = "/run/monknux-fw-rollback.toml";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingConfirmState {
    pub token: String,
    pub config_path: String,
    pub backup_path: String,
    pub had_previous_config: bool,
    pub target_profile: String,
    pub deadline_unix: u64,
}

pub fn validate_confirm_secs(secs: u64) -> Result<()> {
    if !(MIN_CONFIRM_SECS..=MAX_CONFIRM_SECS).contains(&secs) {
        bail!(
            "--confirm timeout must be between {} and {} seconds (got {})",
            MIN_CONFIRM_SECS,
            MAX_CONFIRM_SECS,
            secs
        );
    }
    Ok(())
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn generate_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{}", std::process::id(), nanos)
}

fn set_mode_0600(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
}

pub fn stage_backup(
    config_path: &Path,
    backup_path: &Path,
    state_path: &Path,
    target_profile: &str,
    delay_secs: u64,
) -> Result<PendingConfirmState> {
    validate_confirm_secs(delay_secs)?;

    let now = now_unix_secs();
    if let Ok(raw) = fs::read_to_string(state_path)
        && let Ok(existing) = serde_json::from_str::<PendingConfirmState>(&raw)
        && existing.deadline_unix > now
    {
        bail!(
            "another firewall confirmation timer is already pending (profile '{}', {}s remaining); confirm it with `sudo monknuxctl fw confirm` or wait for rollback",
            existing.target_profile,
            existing.deadline_unix.saturating_sub(now)
        );
    }

    let had_previous_config = config_path.is_file();
    if had_previous_config {
        if let Some(parent) = backup_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(config_path, backup_path).with_context(|| {
            format!(
                "failed to back up {} to {}",
                config_path.display(),
                backup_path.display()
            )
        })?;
        set_mode_0600(backup_path);
    } else {
        let _ = fs::remove_file(backup_path);
    }

    let state = PendingConfirmState {
        token: generate_token(),
        config_path: config_path.to_string_lossy().to_string(),
        backup_path: backup_path.to_string_lossy().to_string(),
        had_previous_config,
        target_profile: target_profile.to_string(),
        deadline_unix: now + delay_secs,
    };

    if let Some(parent) = state_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(state_path, serde_json::to_string_pretty(&state)? + "\n")
        .with_context(|| format!("failed to write {}", state_path.display()))?;
    set_mode_0600(state_path);
    Ok(state)
}

pub fn confirm_pending_at(state_path: &Path) -> Result<Option<PendingConfirmState>> {
    let Ok(raw) = fs::read_to_string(state_path) else {
        return Ok(None);
    };
    let state: PendingConfirmState = serde_json::from_str(&raw)
        .with_context(|| format!("corrupted pending state in {}", state_path.display()))?;
    let _ = fs::remove_file(state_path);
    let _ = fs::remove_file(&state.backup_path);
    Ok(Some(state))
}

pub fn rollback_if_token_matches(state_path: &Path, expected_token: &str) -> Result<bool> {
    let Ok(raw) = fs::read_to_string(state_path) else {
        return Ok(false);
    };
    let state: PendingConfirmState = serde_json::from_str(&raw)
        .with_context(|| format!("corrupted pending state in {}", state_path.display()))?;
    if state.token != expected_token {
        return Ok(false);
    }

    let config_path = Path::new(&state.config_path);
    let backup_path = Path::new(&state.backup_path);
    if state.had_previous_config && backup_path.is_file() {
        fs::copy(backup_path, config_path).with_context(|| {
            format!(
                "failed to restore {} from {}",
                config_path.display(),
                backup_path.display()
            )
        })?;
        set_mode_0600(config_path);
    } else if !state.had_previous_config {
        let _ = fs::remove_file(config_path);
    }

    let _ = fs::remove_file(state_path);
    let _ = fs::remove_file(backup_path);
    Ok(true)
}

fn restart_fwbull() -> Result<()> {
    let status = Command::new("fwbull")
        .arg("restart")
        .status()
        .context("failed to execute `fwbull restart`")?;
    if !status.success() {
        bail!("`fwbull restart` exited with {:?}", status.code());
    }
    Ok(())
}

fn spawn_rollback_watchdog(token: &str, delay_secs: u64) -> Result<()> {
    let exe = std::env::current_exe().context("failed to locate monknuxctl executable")?;
    let delay_str = delay_secs.to_string();

    // Prefer `setsid` so the watchdog runs in a detached session immune to SSH SIGHUP.
    let setsid_attempt = Command::new("setsid")
        .arg(&exe)
        .args([
            "fw",
            "rollback-watchdog",
            "--token",
            token,
            "--delay",
            &delay_str,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    if setsid_attempt.is_ok() {
        return Ok(());
    }

    let mut fallback = Command::new(&exe);
    fallback
        .args([
            "fw",
            "rollback-watchdog",
            "--token",
            token,
            "--delay",
            &delay_str,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        fallback.process_group(0);
    }
    fallback
        .spawn()
        .context("failed to spawn anti-lockout rollback watchdog")?;
    Ok(())
}

pub fn handle_confirm_command() -> Result<()> {
    monknux_core::require_root("monknuxctl fw confirm")?;
    match confirm_pending_at(Path::new(PENDING_STATE_PATH))? {
        Some(state) => {
            println!(
                "Confirmed firewall profile '{}'. Anti-lockout rollback timer cancelled.",
                state.target_profile
            );
        }
        None => {
            println!("No pending firewall confirmation timer is active.");
        }
    }
    Ok(())
}

pub fn handle_rollback_watchdog(token: &str, delay_secs: u64) -> Result<()> {
    let state_path = Path::new(PENDING_STATE_PATH);
    let start = Instant::now();
    let total = Duration::from_secs(delay_secs);

    while start.elapsed() < total {
        // Exit early if already confirmed or replaced.
        let Ok(raw) = fs::read_to_string(state_path) else {
            return Ok(());
        };
        let Ok(state) = serde_json::from_str::<PendingConfirmState>(&raw) else {
            return Ok(());
        };
        if state.token != token {
            return Ok(());
        }
        let remaining = total.saturating_sub(start.elapsed());
        thread::sleep(remaining.min(Duration::from_millis(500)));
    }

    if rollback_if_token_matches(state_path, token)? {
        let _ = restart_fwbull();
    }
    Ok(())
}

fn apply_change_with_confirm(
    change_label: &str,
    applied_msg: &str,
    confirm_secs: u64,
    apply_fn: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    validate_confirm_secs(confirm_secs)?;

    let config_path = Path::new(FWBULL_CONFIG_PATH);
    let backup_path = Path::new(BACKUP_CONFIG_PATH);
    let state_path = Path::new(PENDING_STATE_PATH);

    let state = stage_backup(
        config_path,
        backup_path,
        state_path,
        change_label,
        confirm_secs,
    )?;

    if let Err(e) = apply_fn(config_path).and_then(|()| restart_fwbull()) {
        let _ = rollback_if_token_matches(state_path, &state.token);
        let _ = restart_fwbull();
        return Err(e)
            .context("failed to apply new fwbull configuration; previous configuration restored");
    }

    if let Err(e) = spawn_rollback_watchdog(&state.token, confirm_secs) {
        let _ = rollback_if_token_matches(state_path, &state.token);
        let _ = restart_fwbull();
        return Err(e);
    }

    println!("{}", applied_msg);
    println!(
        "{} Firewall will roll back automatically in {}s unless confirmed.",
        term::warn("ANTI-LOCKOUT TIMER ACTIVE:"),
        term::bold(&confirm_secs.to_string())
    );
    println!(
        "Press {} here (or run {} in a new SSH session) to keep these rules, or type 'n' to roll back immediately.",
        term::bold("[Enter]"),
        term::accent("sudo monknuxctl fw confirm")
    );

    let (tx, rx) = mpsc::channel::<io::Result<String>>();
    thread::spawn(move || {
        let mut line = String::new();
        let res = io::stdin().read_line(&mut line).map(|n| {
            if n == 0 {
                // EOF (e.g. non-interactive stdin or closed pipe): signal disconnect instead of confirming.
                String::from("\u{0004}")
            } else {
                line
            }
        });
        let _ = tx.send(res);
    });

    let start = Instant::now();
    let total = Duration::from_secs(confirm_secs);
    let mut last_printed_secs: Option<u64> = None;

    while start.elapsed() < total {
        if !state_path.exists() {
            println!("\nFirewall change '{}' confirmed.", change_label);
            return Ok(());
        }

        if let Ok(Ok(line)) = rx.try_recv()
            && line != "\u{0004}"
        {
            let trimmed = line.trim().to_ascii_lowercase();
            if trimmed.is_empty() || matches!(trimmed.as_str(), "y" | "yes" | "confirm") {
                let _ = confirm_pending_at(state_path);
                println!(
                    "Firewall change '{}' confirmed and persisted.",
                    change_label
                );
                return Ok(());
            } else {
                println!("Rolling back firewall configuration as requested...");
                if rollback_if_token_matches(state_path, &state.token)? {
                    restart_fwbull()?;
                }
                bail!("firewall configuration change cancelled by operator; rolled back");
            }
        }

        let rem_secs = total.saturating_sub(start.elapsed()).as_secs().max(1);
        if last_printed_secs != Some(rem_secs) {
            print!(
                "\r  Remaining: {:3}s — press [Enter] to confirm: ",
                rem_secs
            );
            let _ = io::stdout().flush();
            last_printed_secs = Some(rem_secs);
        }

        thread::sleep(Duration::from_millis(200));
    }

    println!(
        "\nConfirmation timed out after {}s — rolling back firewall configuration...",
        confirm_secs
    );
    if rollback_if_token_matches(state_path, &state.token)? {
        restart_fwbull()?;
    }
    bail!(
        "firewall change '{}' was not confirmed within {}s; rolled back to previous configuration",
        change_label,
        confirm_secs
    );
}

pub fn apply_profile_with_confirm(
    prof: FwbullProfile,
    ports: &[u16],
    auto_containers: bool,
    confirm_secs: u64,
) -> Result<()> {
    let applied_msg = format!(
        "{} (containers={}).",
        term::ok(&format!("Applied fwbull profile '{}'", prof)),
        auto_containers
    );
    apply_change_with_confirm(prof.as_str(), &applied_msg, confirm_secs, |config_path| {
        write_fwbull_config(config_path, prof, ports, auto_containers)
    })
}

pub fn apply_containers_update_with_confirm(
    module_name: &str,
    enable_docker: bool,
    enable_podman: bool,
    confirm_secs: u64,
) -> Result<()> {
    let label = format!("{}-containers", module_name);
    let applied_msg = format!(
        "{} (existing ports and IP lists preserved).",
        term::ok(&format!(
            "Updated [containers] in {} for {}",
            FWBULL_CONFIG_PATH, module_name
        ))
    );
    apply_change_with_confirm(&label, &applied_msg, confirm_secs, |config_path| {
        enable_containers_in_fwbull_config(config_path, enable_docker, enable_podman).map(|_| ())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_confirm_timeout_bounds() {
        assert!(validate_confirm_secs(0).is_err());
        assert!(validate_confirm_secs(4).is_err());
        assert!(validate_confirm_secs(5).is_ok());
        assert!(validate_confirm_secs(60).is_ok());
        assert!(validate_confirm_secs(600).is_ok());
        assert!(validate_confirm_secs(601).is_err());
    }

    #[test]
    fn stages_confirms_and_rolls_back_config_cleanly() {
        let base =
            std::env::temp_dir().join(format!("monknux-fw-confirm-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let cfg_path = base.join("fwbull.toml");
        let bak_path = base.join("rollback.toml");
        let state_path = base.join("pending.json");

        fs::write(&cfg_path, "# original config\n").unwrap();

        // 1. Stage backup and confirm
        let state = stage_backup(&cfg_path, &bak_path, &state_path, "bastion", 60).unwrap();
        assert!(state.had_previous_config);
        assert!(bak_path.is_file());
        assert!(state_path.is_file());

        // Overlapping timer must be rejected while pending
        assert!(stage_backup(&cfg_path, &bak_path, &state_path, "web", 60).is_err());

        fs::write(&cfg_path, "# new bastion config\n").unwrap();
        let confirmed = confirm_pending_at(&state_path).unwrap().unwrap();
        assert_eq!(confirmed.token, state.token);
        assert!(!state_path.exists());
        assert!(!bak_path.exists());
        assert_eq!(
            fs::read_to_string(&cfg_path).unwrap(),
            "# new bastion config\n"
        );

        // Rollback after confirmation must be a no-op
        assert!(!rollback_if_token_matches(&state_path, &state.token).unwrap());

        // 2. Stage backup and simulate unconfirmed timeout rollback
        let state2 = stage_backup(&cfg_path, &bak_path, &state_path, "minimal", 30).unwrap();
        fs::write(&cfg_path, "# broken lockout config\n").unwrap();

        // Wrong token must NOT roll back
        assert!(!rollback_if_token_matches(&state_path, "wrong-token").unwrap());
        assert_eq!(
            fs::read_to_string(&cfg_path).unwrap(),
            "# broken lockout config\n"
        );

        // Matching token restores previous config and cleans up
        assert!(rollback_if_token_matches(&state_path, &state2.token).unwrap());
        assert_eq!(
            fs::read_to_string(&cfg_path).unwrap(),
            "# new bastion config\n"
        );
        assert!(!state_path.exists());
        assert!(!bak_path.exists());

        let _ = fs::remove_dir_all(&base);
    }
}
