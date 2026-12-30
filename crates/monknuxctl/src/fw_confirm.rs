use crate::term;
use anyhow::{Context, Result, bail};
use monknux_core::firewall::{
    FWBULL_CONFIG_PATH, FwbullProfile, enable_containers_in_fwbull_config,
    write_fwbull_config_keeping_outbound,
};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const MIN_CONFIRM_SECS: u64 = 5;
pub const MAX_CONFIRM_SECS: u64 = 600;

// Persistent on purpose: an unconfirmed change must still be undone after a reboot.
// `monknux-fw-rollback.service` checks the same pending file at boot.
const PENDING_STATE_PATH: &str = "/var/lib/monknux/fw-confirm/pending.json";
const BACKUP_CONFIG_PATH: &str = "/var/lib/monknux/fw-confirm/previous.toml";
const BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingConfirmState {
    pub token: String,
    pub config_path: String,
    pub backup_path: String,
    pub had_previous_config: bool,
    pub target_profile: String,
    pub deadline_unix: u64,
    pub boot_id: String,
}

impl PendingConfirmState {
    /// True while the timer started in this boot is still running. A pending change
    /// from an earlier boot, or past its deadline, was never confirmed.
    fn is_active(&self, boot_id: &str, now: u64) -> bool {
        self.boot_id == boot_id && self.deadline_unix > now
    }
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

fn current_boot_id() -> Result<String> {
    let raw = fs::read_to_string(BOOT_ID_PATH)
        .with_context(|| format!("failed to read {}", BOOT_ID_PATH))?;
    Ok(raw.trim().to_string())
}

fn sync_dir(dir: &Path) -> Result<()> {
    File::open(dir)
        .and_then(|d| d.sync_all())
        .with_context(|| format!("failed to sync directory {}", dir.display()))
}

/// Replace `path` atomically with a `0600` file that is on disk when this returns.
fn write_durable(path: &Path, contents: &[u8]) -> Result<()> {
    // Follow an existing symlink so that its target is replaced, not the link.
    let target = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let parent = target
        .parent()
        .with_context(|| format!("{} has no parent directory", target.display()))?;
    let mut tmp_name = target
        .file_name()
        .with_context(|| format!("{} has no file name", target.display()))?
        .to_os_string();
    tmp_name.push(format!(".tmp-{}", std::process::id()));
    let tmp = parent.join(tmp_name);

    let write_tmp = || -> io::Result<()> {
        let _ = fs::remove_file(&tmp);
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp)?;
        file.write_all(contents)?;
        file.sync_all()?;
        fs::rename(&tmp, &target)
    };
    if let Err(e) = write_tmp() {
        let _ = fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("failed to write {}", target.display()));
    }
    sync_dir(parent)
}

fn remove_if_exists(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("failed to remove {}", path.display())),
    }
}

/// Remove the pending state first, so that a leftover backup alone never triggers a rollback.
fn clear_pending(state_path: &Path, state: &PendingConfirmState) -> Result<()> {
    remove_if_exists(state_path)?;
    if let Some(parent) = state_path.parent() {
        sync_dir(parent)?;
    }
    let _ = fs::remove_file(&state.backup_path);
    Ok(())
}

fn read_pending(state_path: &Path) -> Result<Option<PendingConfirmState>> {
    let raw = match fs::read_to_string(state_path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(e).with_context(|| format!("failed to read {}", state_path.display()));
        }
    };
    let state = serde_json::from_str(&raw).with_context(|| {
        format!(
            "corrupted pending state in {0}; check {1} and then remove {0}",
            state_path.display(),
            FWBULL_CONFIG_PATH
        )
    })?;
    Ok(Some(state))
}

/// Undo a pending change that was never confirmed. Refuses while its timer is running.
/// Returns the state that was rolled back, if any.
fn rollback_unconfirmed_at(
    state_path: &Path,
    boot_id: &str,
) -> Result<Option<PendingConfirmState>> {
    let Some(state) = read_pending(state_path)? else {
        return Ok(None);
    };
    let now = now_unix_secs();
    if state.is_active(boot_id, now) {
        bail!(
            "another firewall confirmation timer is already pending (profile '{}', {}s remaining); confirm it with `sudo monknuxctl fw confirm` or wait for rollback",
            state.target_profile,
            state.deadline_unix.saturating_sub(now)
        );
    }
    let rolled_back = rollback_if_token_matches(state_path, &state.token)?;
    Ok(rolled_back.then_some(state))
}

/// Call before any other change to the firewall configuration: refuses while a
/// confirmation timer is running, and undoes a change that was never confirmed.
pub fn settle_pending_change() -> Result<()> {
    if let Some(state) =
        rollback_unconfirmed_at(Path::new(PENDING_STATE_PATH), &current_boot_id()?)?
    {
        eprintln!(
            "{} firewall change '{}' was never confirmed; previous configuration restored first.",
            term::warn("Note:"),
            state.target_profile
        );
        if let Err(e) = restart_fwbull() {
            eprintln!("{} {:#}", term::warn("Warning:"), e);
        }
    }
    Ok(())
}

pub fn stage_backup(
    config_path: &Path,
    backup_path: &Path,
    state_path: &Path,
    target_profile: &str,
    delay_secs: u64,
) -> Result<PendingConfirmState> {
    validate_confirm_secs(delay_secs)?;
    let boot_id = current_boot_id()?;

    // Never back up a configuration that was itself left unconfirmed.
    rollback_unconfirmed_at(state_path, &boot_id)?;

    for dir in [backup_path.parent(), state_path.parent()]
        .into_iter()
        .flatten()
    {
        fs::create_dir_all(dir).with_context(|| format!("failed to create {}", dir.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        }
        // Persist the entries of directories that may have just been created.
        for ancestor in dir.ancestors().skip(1).take(2) {
            sync_dir(ancestor)?;
        }
    }

    let had_previous_config = config_path.is_file();
    if had_previous_config {
        let previous = fs::read(config_path)
            .with_context(|| format!("failed to read {}", config_path.display()))?;
        write_durable(backup_path, &previous).context("failed to back up the firewall config")?;
    } else {
        remove_if_exists(backup_path)?;
    }

    let state = PendingConfirmState {
        token: generate_token(),
        config_path: config_path.to_string_lossy().to_string(),
        backup_path: backup_path.to_string_lossy().to_string(),
        had_previous_config,
        target_profile: target_profile.to_string(),
        deadline_unix: now_unix_secs() + delay_secs,
        boot_id,
    };
    write_durable(
        state_path,
        (serde_json::to_string_pretty(&state)? + "\n").as_bytes(),
    )?;
    Ok(state)
}

pub fn confirm_pending_at(state_path: &Path) -> Result<Option<PendingConfirmState>> {
    let Some(state) = read_pending(state_path)? else {
        return Ok(None);
    };
    // The new config must be on disk before the backup is given up.
    match File::open(&state.config_path) {
        Ok(file) => file
            .sync_all()
            .with_context(|| format!("failed to sync {}", state.config_path))?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e).with_context(|| format!("failed to open {}", state.config_path)),
    }
    clear_pending(state_path, &state)?;
    Ok(Some(state))
}

pub fn rollback_if_token_matches(state_path: &Path, expected_token: &str) -> Result<bool> {
    let Some(state) = read_pending(state_path)? else {
        return Ok(false);
    };
    if state.token != expected_token {
        return Ok(false);
    }

    let config_path = Path::new(&state.config_path);
    if state.had_previous_config {
        let previous = match fs::read(&state.backup_path) {
            Ok(previous) => previous,
            // The watchdog and the foreground timer can finish together: the other one
            // already restored the config and removed both files.
            Err(e) if e.kind() == io::ErrorKind::NotFound && !state_path.exists() => {
                return Ok(false);
            }
            Err(e) => {
                return Err(e).with_context(|| {
                    format!(
                        "failed to read the previous firewall config from {}; {} still has the unconfirmed change '{}' (review it, then run `sudo monknuxctl fw confirm` to keep it)",
                        state.backup_path, state.config_path, state.target_profile
                    )
                });
            }
        };
        write_durable(config_path, &previous)?;
    } else {
        remove_if_exists(config_path)?;
    }

    clear_pending(state_path, &state)?;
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

/// Run by `monknux-fw-rollback.service` before any firewall rule is loaded at boot, so the restored
/// configuration is the one that gets loaded. It must not restart fwbull itself.
pub fn handle_boot_rollback() -> Result<()> {
    monknux_core::require_root("monknuxctl fw boot-rollback")?;
    let state_path = Path::new(PENDING_STATE_PATH);
    let boot_id = current_boot_id()?;
    // `fwbull.service` can also be restarted while a timer is running: leave that one alone.
    if let Some(state) = read_pending(state_path)?
        && state.is_active(&boot_id, now_unix_secs())
    {
        println!("Firewall confirmation timer is still running; nothing to restore.");
        return Ok(());
    }
    if let Some(state) = rollback_unconfirmed_at(state_path, &boot_id)? {
        println!(
            "Firewall change '{}' was not confirmed before the restart; previous configuration restored.",
            state.target_profile
        );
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
    settle_pending_change()?;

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
                confirm_pending_at(state_path)?;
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

/// Write a profile, keep the operator's outbound rules, and say so.
pub fn write_profile_config(
    config_path: &Path,
    prof: FwbullProfile,
    ports: &[u16],
    auto_containers: bool,
) -> Result<()> {
    match write_fwbull_config_keeping_outbound(config_path, prof, ports, auto_containers)? {
        Ok(outbound) if outbound.filter_outbound => println!(
            "Kept outbound filtering on (filter_outbound = true) with your allowed ports: tcp_out = {}, udp_out = {}.",
            outbound.tcp_out, outbound.udp_out
        ),
        Ok(_) => {}
        Err(e) => eprintln!(
            "{} could not read the outbound settings of the existing {}, so outbound filtering is now off: {:#}",
            term::warn("Warning:"),
            config_path.display(),
            e
        ),
    }
    Ok(())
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
        write_profile_config(config_path, prof, ports, auto_containers)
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

    struct Fixture {
        base: std::path::PathBuf,
        cfg: std::path::PathBuf,
        bak: std::path::PathBuf,
        state: std::path::PathBuf,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let base = std::env::temp_dir().join(format!(
                "monknux-fw-confirm-{}-{}",
                name,
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&base);
            fs::create_dir_all(&base).unwrap();
            Fixture {
                cfg: base.join("fwbull.toml"),
                bak: base.join("confirm/previous.toml"),
                state: base.join("confirm/pending.json"),
                base,
            }
        }

        fn stage(&self, label: &str) -> PendingConfirmState {
            stage_backup(&self.cfg, &self.bak, &self.state, label, 600).unwrap()
        }

        fn cfg_text(&self) -> String {
            fs::read_to_string(&self.cfg).unwrap()
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[test]
    fn pending_files_survive_reboot_and_match_the_boot_unit() {
        for path in [PENDING_STATE_PATH, BACKUP_CONFIG_PATH] {
            assert!(path.starts_with("/var/lib/"), "{path} is lost on reboot");
        }
        let unit = include_str!(
            "../../../packages/monknux-base/usr/lib/systemd/system/monknux-fw-rollback.service"
        );
        assert!(unit.contains(&format!("ConditionPathExists={PENDING_STATE_PATH}\n")));
        assert!(unit.contains("Before=monknux-fw-early.service fwbull.service "));
        assert!(unit.contains("ExecStart=/usr/bin/monknuxctl fw boot-rollback\n"));
    }

    #[test]
    fn unconfirmed_change_is_undone_only_after_reboot() {
        let fx = Fixture::new("reboot");
        fs::write(&fx.cfg, "previous\n").unwrap();
        let state = fx.stage("bastion");
        fs::write(&fx.cfg, "unconfirmed\n").unwrap();

        // Same boot, timer running: refuse and change nothing.
        assert!(rollback_unconfirmed_at(&fx.state, &state.boot_id).is_err());
        assert_eq!(fx.cfg_text(), "unconfirmed\n");

        // Another boot: restore, even though the deadline is still in the future.
        let undone = rollback_unconfirmed_at(&fx.state, "another-boot").unwrap();
        assert_eq!(undone.unwrap().target_profile, "bastion");
        assert_eq!(fx.cfg_text(), "previous\n");
        assert!(!fx.state.exists());
        assert!(!fx.bak.exists());
        assert!(
            rollback_unconfirmed_at(&fx.state, "another-boot")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn confirmed_change_is_kept_after_reboot() {
        let fx = Fixture::new("confirmed");
        fs::write(&fx.cfg, "previous\n").unwrap();
        fx.stage("web");
        fs::write(&fx.cfg, "confirmed\n").unwrap();
        confirm_pending_at(&fx.state).unwrap().unwrap();
        assert!(
            rollback_unconfirmed_at(&fx.state, "another-boot")
                .unwrap()
                .is_none()
        );
        assert_eq!(fx.cfg_text(), "confirmed\n");
    }

    #[test]
    fn reboot_removes_config_that_did_not_exist_before() {
        let fx = Fixture::new("no-previous");
        fx.stage("web");
        fs::write(&fx.cfg, "unconfirmed\n").unwrap();
        assert!(
            rollback_unconfirmed_at(&fx.state, "another-boot")
                .unwrap()
                .is_some()
        );
        assert!(!fx.cfg.exists());
    }

    #[test]
    fn staging_never_backs_up_an_unconfirmed_config() {
        let fx = Fixture::new("stale");
        fs::write(&fx.cfg, "previous\n").unwrap();
        let mut stale = fx.stage("bastion");
        fs::write(&fx.cfg, "unconfirmed\n").unwrap();
        // Same boot, but the watchdog died and the deadline passed.
        stale.deadline_unix = 1;
        fs::write(&fx.state, serde_json::to_string(&stale).unwrap()).unwrap();

        fx.stage("web");
        assert_eq!(fs::read_to_string(&fx.bak).unwrap(), "previous\n");
        assert_eq!(fx.cfg_text(), "previous\n");
    }

    #[test]
    fn missing_backup_is_an_error_and_can_be_confirmed() {
        let fx = Fixture::new("missing-backup");
        fs::write(&fx.cfg, "previous\n").unwrap();
        fx.stage("bastion");
        fs::write(&fx.cfg, "unconfirmed\n").unwrap();
        fs::remove_file(&fx.bak).unwrap();

        assert!(rollback_unconfirmed_at(&fx.state, "another-boot").is_err());
        assert!(fx.state.exists());
        assert_eq!(fx.cfg_text(), "unconfirmed\n");
        assert!(confirm_pending_at(&fx.state).unwrap().is_some());
        assert!(!fx.state.exists());
    }

    #[cfg(unix)]
    #[test]
    fn pending_files_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let fx = Fixture::new("modes");
        fs::write(&fx.cfg, "previous\n").unwrap();
        fs::set_permissions(&fx.cfg, fs::Permissions::from_mode(0o644)).unwrap();
        let state = fx.stage("web");
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&fx.bak), 0o600);
        assert_eq!(mode(&fx.state), 0o600);
        assert_eq!(mode(fx.state.parent().unwrap()), 0o700);
        assert!(rollback_if_token_matches(&fx.state, &state.token).unwrap());
        assert_eq!(mode(&fx.cfg), 0o600);
    }
}
