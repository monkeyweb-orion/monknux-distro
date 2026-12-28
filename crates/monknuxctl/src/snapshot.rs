use crate::term;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SNAPSHOT_DIR: &str = "/.snapshots";
const META_DIR_NAME: &str = ".meta";
const DEFAULT_APT_KEEP: usize = 10;
const AUTO_APT_DEBOUNCE_SECS: u64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotMeta {
    pub id: String,
    pub created_at: String,
    pub created_unix: u64,
    pub trigger: String,
    pub description: String,
    pub kernel: String,
    pub monknux_version: String,
    pub readonly: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RootBtrfsInfo {
    pub device: String,
    pub subvol: String,
}

#[derive(Serialize)]
pub(crate) struct SnapshotListReport {
    pub(crate) schema_version: u32,
    pub(crate) btrfs_root: bool,
    pub(crate) booted_snapshot: Option<String>,
    pub(crate) snapshots_dir: String,
    pub(crate) snapshots: Vec<SnapshotMeta>,
}

/// If the system was booted directly from a GRUB recovery snapshot entry
/// (e.g. `rootflags=subvol=@snapshots/<id>`), return `<id>`.
pub fn booted_snapshot_id(info: &RootBtrfsInfo) -> Option<&str> {
    info.subvol
        .strip_prefix("@snapshots/")
        .filter(|id| !id.is_empty() && !id.contains('/'))
}

/// Return the primary root subvolume that `snapshot rollback` should replace.
/// When booted into a GRUB snapshot (`@snapshots/<id>`), rollback targets `@`
/// so the next normal reboot enters the restored writable root subvolume.
pub fn target_root_subvol(info: &RootBtrfsInfo) -> &str {
    if booted_snapshot_id(info).is_some() {
        "@"
    } else {
        &info.subvol
    }
}

fn should_skip_grub_update() -> bool {
    std::env::var("MONKNUX_SKIP_GRUB_UPDATE")
        .ok()
        .map(|v| {
            let t = v.trim();
            !t.is_empty() && t != "0" && !t.eq_ignore_ascii_case("false")
        })
        .unwrap_or(false)
}

fn refresh_grub_menu(strict: bool) -> Result<()> {
    if should_skip_grub_update() {
        return Ok(());
    }
    let grub_bin = ["/usr/sbin/update-grub", "/sbin/update-grub"]
        .into_iter()
        .find(|p| Path::new(p).is_file());
    let Some(bin) = grub_bin else {
        if strict {
            bail!("`update-grub` not found on this system");
        }
        return Ok(());
    };
    let output = Command::new(bin)
        .output()
        .with_context(|| format!("failed to execute `{}`", bin))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if strict {
            bail!(
                "`{}` failed (exit {:?}): {}",
                bin,
                output.status.code(),
                stderr
            );
        }
        eprintln!(
            "{} Failed to refresh GRUB snapshot boot entries (`{}`): {}",
            term::warn("WARNING:"),
            bin,
            stderr
        );
    }
    Ok(())
}

/// Convert UNIX epoch seconds into `(YYYY, MM, DD, hh, mm, ss)` in UTC
/// using Howard Hinnant's civil-from-days algorithm.
pub fn unix_to_utc_parts(secs: u64) -> (i64, u32, u32, u32, u32, u32) {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = (rem / 3_600) as u32;
    let min = ((rem % 3_600) / 60) as u32;
    let sec = (rem % 60) as u32;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = y + if month <= 2 { 1 } else { 0 };
    (year, month, day, hour, min, sec)
}

pub fn format_utc_stamp(secs: u64) -> (String, String) {
    let (y, mo, d, h, mi, s) = unix_to_utc_parts(secs);
    let compact = format!("{:04}{:02}{:02}-{:02}{:02}{:02}", y, mo, d, h, mi, s);
    let iso = format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, mo, d, h, mi, s);
    (compact, iso)
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn sanitize_slug(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
        if out.len() >= 32 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "manual".to_string()
    } else {
        trimmed
    }
}

pub fn validate_snapshot_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.len() > 96
        || id.starts_with('.')
        || id.starts_with('-')
        || id.contains("..")
        || id.contains('/')
        || id.contains('\\')
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        bail!(
            "invalid snapshot ID '{}': use letters, digits, '-', '_', or '.'",
            id
        );
    }
    Ok(())
}

/// Parse `/proc/self/mountinfo` to detect whether `/` is a Btrfs filesystem and extract
/// its block device and mounted subvolume name (e.g. `@`).
pub fn parse_root_btrfs_mount(mountinfo: &str) -> Option<RootBtrfsInfo> {
    let mut matched: Option<RootBtrfsInfo> = None;
    for line in mountinfo.lines() {
        let Some((left, right)) = line.split_once(" - ") else {
            continue;
        };
        let left_fields: Vec<&str> = left.split_whitespace().collect();
        let right_fields: Vec<&str> = right.split_whitespace().collect();
        if left_fields.len() < 5 || right_fields.len() < 3 {
            continue;
        }
        let mountpoint = left_fields[4];
        let fstype = right_fields[0];
        let source = right_fields[1];
        let super_opts = right_fields[2];

        if mountpoint != "/" {
            continue;
        }
        if fstype != "btrfs" {
            matched = None;
            continue;
        }

        let subvol = super_opts
            .split(',')
            .find_map(|opt| opt.strip_prefix("subvol="))
            .map(|sv| sv.trim_start_matches('/').to_string())
            .filter(|sv| !sv.is_empty())
            .unwrap_or_else(|| left_fields[3].trim_start_matches('/').to_string());

        matched = Some(RootBtrfsInfo {
            device: source.to_string(),
            subvol: if subvol.is_empty() {
                "@".to_string()
            } else {
                subvol
            },
        });
    }
    matched
}

fn detect_root_btrfs() -> Option<RootBtrfsInfo> {
    let mountinfo = fs::read_to_string("/proc/self/mountinfo").ok()?;
    parse_root_btrfs_mount(&mountinfo)
}

/// Inspect `/proc/self/mountinfo` to detect mountpoints outside the root Btrfs subvolume
/// that can cause package-database or kernel/module drift after a root rollback.
pub fn detect_rollback_warnings(mountinfo: &str, root_info: &RootBtrfsInfo) -> Vec<String> {
    let mut separate_var = false;
    let mut separate_boot = false;

    for line in mountinfo.lines() {
        let Some((left, right)) = line.split_once(" - ") else {
            continue;
        };
        let left_fields: Vec<&str> = left.split_whitespace().collect();
        let right_fields: Vec<&str> = right.split_whitespace().collect();
        if left_fields.len() < 5 || right_fields.len() < 3 {
            continue;
        }
        let mountpoint = left_fields[4];
        let fstype = right_fields[0];
        let super_opts = right_fields[2];

        let subvol = if fstype == "btrfs" {
            super_opts
                .split(',')
                .find_map(|opt| opt.strip_prefix("subvol="))
                .map(|sv| sv.trim_start_matches('/').to_string())
                .unwrap_or_default()
        } else {
            String::new()
        };

        if matches!(mountpoint, "/var" | "/var/lib" | "/var/lib/dpkg")
            && (fstype != "btrfs" || subvol != root_info.subvol)
        {
            separate_var = true;
        }
        if mountpoint == "/boot" && (fstype != "btrfs" || subvol != root_info.subvol) {
            separate_boot = true;
        }
    }

    let mut warnings = Vec::new();
    if separate_var {
        warnings.push(
            "/var (containing /var/lib/dpkg) is mounted separately from the root subvolume; \
             rolling back '@' without restoring /var/lib/dpkg can leave dpkg package state \
             out of sync with rolled-back binaries."
                .to_string(),
        );
    }
    if separate_boot {
        warnings.push(
            "/boot is mounted on a separate partition outside '@' (e.g. LVM or LUKS2+LVM); \
             kernel/initramfs files in /boot are not rolled back with '@', so rolling back \
             across a kernel upgrade may require booting an older kernel entry in GRUB."
                .to_string(),
        );
    }
    warnings
}

fn current_kernel() -> String {
    Command::new("uname")
        .arg("-r")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn run_btrfs(args: &[&str]) -> Result<()> {
    let output = Command::new("btrfs")
        .args(args)
        .output()
        .with_context(|| format!("failed to execute `btrfs {}`", args.join(" ")))?;
    if !output.status.success() {
        bail!(
            "`btrfs {}` failed (exit {:?}): {}",
            args.join(" "),
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

fn meta_path_for(snap_dir: &Path, id: &str) -> PathBuf {
    snap_dir.join(META_DIR_NAME).join(format!("{}.json", id))
}

fn write_snapshot_meta(snap_dir: &Path, meta: &SnapshotMeta) -> Result<()> {
    let meta_dir = snap_dir.join(META_DIR_NAME);
    fs::create_dir_all(&meta_dir)?;
    let body = serde_json::to_string_pretty(meta)?;
    fs::write(meta_path_for(snap_dir, &meta.id), body + "\n")?;
    Ok(())
}

pub fn list_snapshots_in(snap_dir: &Path) -> Result<Vec<SnapshotMeta>> {
    if !snap_dir.is_dir() {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    for entry in fs::read_dir(snap_dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let meta_file = meta_path_for(snap_dir, &name);
        if let Ok(raw) = fs::read_to_string(&meta_file)
            && let Ok(parsed) = serde_json::from_str::<SnapshotMeta>(&raw)
        {
            out.push(parsed);
            continue;
        }

        let created_unix = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let (_, iso) = format_utc_stamp(created_unix);
        out.push(SnapshotMeta {
            id: name,
            created_at: iso,
            created_unix,
            trigger: "external".to_string(),
            description: "-".to_string(),
            kernel: "-".to_string(),
            monknux_version: "-".to_string(),
            readonly: true,
        });
    }

    out.sort_by(|a, b| {
        b.created_unix
            .cmp(&a.created_unix)
            .then_with(|| b.id.cmp(&a.id))
    });
    Ok(out)
}

pub fn select_snapshots_to_prune<'a>(
    snapshots: &'a [SnapshotMeta],
    trigger: &str,
    keep: usize,
) -> Vec<&'a SnapshotMeta> {
    snapshots
        .iter()
        .filter(|s| s.trigger == trigger)
        .skip(keep)
        .collect()
}

fn choose_unique_snapshot_id(snap_dir: &Path, base_id: &str) -> String {
    if !snap_dir.join(base_id).exists() {
        return base_id.to_string();
    }
    for n in 2..=999 {
        let candidate = format!("{}-{}", base_id, n);
        if !snap_dir.join(&candidate).exists() {
            return candidate;
        }
    }
    format!("{}-{}", base_id, std::process::id())
}

fn ensure_btrfs_snapshots_ready() -> Result<RootBtrfsInfo> {
    let Some(info) = detect_root_btrfs() else {
        bail!(
            "root filesystem '/' is not Btrfs (snapshots require a Btrfs root installed with @/@snapshots subvolumes)"
        );
    };
    let snap_dir = Path::new(SNAPSHOT_DIR);
    if !snap_dir.is_dir() {
        bail!(
            "snapshot directory '{}' does not exist or is not mounted",
            SNAPSHOT_DIR
        );
    }
    Ok(info)
}

fn prune_trigger_snapshots(snap_dir: &Path, trigger: &str, keep: usize) -> Result<usize> {
    let all = list_snapshots_in(snap_dir)?;
    let to_delete = select_snapshots_to_prune(&all, trigger, keep);
    let mut removed = 0usize;
    for snap in to_delete {
        let target = snap_dir.join(&snap.id);
        if target.exists() {
            let target_str = target.to_string_lossy().to_string();
            if run_btrfs(&["subvolume", "delete", &target_str]).is_ok() {
                let _ = fs::remove_file(meta_path_for(snap_dir, &snap.id));
                removed += 1;
            }
        }
    }
    Ok(removed)
}

fn create_snapshot_internal(
    description: Option<&str>,
    trigger: &str,
    writable: bool,
    keep: Option<usize>,
) -> Result<SnapshotMeta> {
    let _info = ensure_btrfs_snapshots_ready()?;
    let snap_dir = Path::new(SNAPSHOT_DIR);
    let now = now_unix_secs();
    let (compact, iso) = format_utc_stamp(now);
    let slug = match description {
        Some(desc) if !desc.trim().is_empty() && trigger == "manual" => sanitize_slug(desc),
        _ => sanitize_slug(trigger),
    };
    let id = choose_unique_snapshot_id(snap_dir, &format!("{}-{}", compact, slug));
    validate_snapshot_id(&id)?;

    let dest = snap_dir.join(&id);
    let dest_str = dest.to_string_lossy().to_string();
    if writable {
        run_btrfs(&["subvolume", "snapshot", "/", &dest_str])?;
    } else {
        run_btrfs(&["subvolume", "snapshot", "-r", "/", &dest_str])?;
    }

    let meta = SnapshotMeta {
        id: id.clone(),
        created_at: iso,
        created_unix: now,
        trigger: trigger.to_string(),
        description: description
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("{} snapshot", trigger)),
        kernel: current_kernel(),
        monknux_version: monknux_core::MONKNUX_VERSION.to_string(),
        readonly: !writable,
    };
    write_snapshot_meta(snap_dir, &meta)?;

    if let Some(limit) = keep
        && limit > 0
    {
        let _ = prune_trigger_snapshots(snap_dir, trigger, limit);
    }

    Ok(meta)
}

pub fn handle_list(json_output: bool) -> Result<()> {
    let root_info = detect_root_btrfs();
    let btrfs_root = root_info.is_some();
    let booted_snapshot = root_info
        .as_ref()
        .and_then(booted_snapshot_id)
        .map(ToString::to_string);
    let snap_dir = Path::new(SNAPSHOT_DIR);
    let snapshots = if btrfs_root && snap_dir.is_dir() {
        match list_snapshots_in(snap_dir) {
            Ok(list) => list,
            Err(e) if !monknux_core::is_effective_root() => {
                monknux_core::require_root("monknuxctl snapshot list")?;
                return Err(e);
            }
            Err(e) => return Err(e),
        }
    } else {
        Vec::new()
    };

    if json_output {
        let report = SnapshotListReport {
            schema_version: monknux_core::SCHEMA_VERSION_V1,
            btrfs_root,
            booted_snapshot,
            snapshots_dir: SNAPSHOT_DIR.to_string(),
            snapshots,
        };
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    if !btrfs_root {
        println!(
            "Root filesystem is not Btrfs. Snapshots are available when Monknux OS is installed on Btrfs (@, @home, @var-log, @var-cache, @var-lib-docker, @snapshots)."
        );
        return Ok(());
    }

    if let Some(ref snap_id) = booted_snapshot {
        println!(
            "{} Currently booted from GRUB recovery snapshot '{}'.",
            term::warn("RECOVERY MODE:"),
            snap_id
        );
        println!(
            "  To restore this snapshot permanently as '@', run: {}",
            term::accent(&format!(
                "sudo monknuxctl snapshot rollback {} && sudo reboot",
                snap_id
            ))
        );
        println!();
    }

    if snapshots.is_empty() {
        println!("No Btrfs snapshots found in {}.", SNAPSHOT_DIR);
        println!(
            "Create one with: sudo monknuxctl snapshot create --description \"before change\""
        );
        return Ok(());
    }

    println!(
        "{}",
        term::dim(&format!(
            "{:<28}  {:<20}  {:<12}  {:<4}  {:<20}  DESCRIPTION",
            "ID", "CREATED (UTC)", "TRIGGER", "MODE", "KERNEL"
        ))
    );
    for s in snapshots {
        let mode = if s.readonly {
            term::ok(&format!("{:<4}", "ro"))
        } else {
            term::warn(&format!("{:<4}", "rw"))
        };
        let trigger = if s.trigger == "apt" {
            term::warn(&format!("{:<12}", s.trigger))
        } else {
            term::accent(&format!("{:<12}", s.trigger))
        };
        println!(
            "{}  {}  {}  {}  {}  {}",
            term::key(&format!("{:<28}", s.id)),
            term::dim(&format!("{:<20}", s.created_at)),
            trigger,
            mode,
            term::dim(&format!("{:<20}", s.kernel)),
            s.description
        );
    }
    Ok(())
}

pub fn handle_create(
    description: Option<String>,
    trigger: String,
    writable: bool,
    keep: Option<usize>,
) -> Result<()> {
    monknux_core::require_root("monknuxctl snapshot create")?;
    let clean_trigger = sanitize_slug(&trigger);
    let meta = create_snapshot_internal(description.as_deref(), &clean_trigger, writable, keep)?;
    println!(
        "Created Btrfs snapshot '{}' ({}, mode={}) at {}/{}.",
        meta.id,
        meta.trigger,
        if meta.readonly { "ro" } else { "rw" },
        SNAPSHOT_DIR,
        meta.id
    );
    let _ = refresh_grub_menu(false);
    Ok(())
}

pub fn handle_refresh_grub() -> Result<()> {
    monknux_core::require_root("monknuxctl snapshot refresh-grub")?;
    let _info = ensure_btrfs_snapshots_ready()?;
    refresh_grub_menu(true)?;
    println!("Refreshed GRUB Btrfs snapshot boot entries.");
    Ok(())
}

pub fn handle_auto_apt() -> Result<()> {
    if let Ok(skip) = std::env::var("MONKNUX_SKIP_SNAPSHOT") {
        let v = skip.trim();
        if !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false") {
            return Ok(());
        }
    }
    if !monknux_core::is_effective_root() {
        return Ok(());
    }
    if detect_root_btrfs().is_none() || !Path::new(SNAPSHOT_DIR).is_dir() {
        return Ok(());
    }

    let snap_dir = Path::new(SNAPSHOT_DIR);
    let now = now_unix_secs();
    if let Ok(existing) = list_snapshots_in(snap_dir)
        && let Some(latest_apt) = existing.iter().find(|s| s.trigger == "apt")
        && now.saturating_sub(latest_apt.created_unix) < AUTO_APT_DEBOUNCE_SECS
    {
        return Ok(());
    }

    let keep = std::env::var("MONKNUX_APT_SNAPSHOT_KEEP")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .unwrap_or(DEFAULT_APT_KEEP);

    let meta = create_snapshot_internal(
        Some("Pre-APT package transaction"),
        "apt",
        false,
        if keep > 0 { Some(keep) } else { None },
    )?;
    println!("[monknux] Created pre-APT Btrfs snapshot: {}", meta.id);
    let _ = refresh_grub_menu(false);
    Ok(())
}

pub fn handle_delete(id: &str) -> Result<()> {
    monknux_core::require_root("monknuxctl snapshot delete")?;
    validate_snapshot_id(id)?;
    let _info = ensure_btrfs_snapshots_ready()?;
    let snap_dir = Path::new(SNAPSHOT_DIR);
    let target = snap_dir.join(id);
    if !target.is_dir() {
        bail!("snapshot '{}' not found in {}", id, SNAPSHOT_DIR);
    }
    let target_str = target.to_string_lossy().to_string();
    run_btrfs(&["subvolume", "delete", &target_str])?;
    let _ = fs::remove_file(meta_path_for(snap_dir, id));
    println!("Deleted Btrfs snapshot '{}'.", id);
    let _ = refresh_grub_menu(false);
    Ok(())
}

struct TopLevelMountGuard {
    path: PathBuf,
    mounted: bool,
}

impl TopLevelMountGuard {
    fn mount(device: &str) -> Result<Self> {
        let path = PathBuf::from(format!("/run/monknux-btrfs-top-{}", std::process::id()));
        fs::create_dir_all(&path)?;
        let path_str = path.to_string_lossy().to_string();
        let output = Command::new("mount")
            .args(["-t", "btrfs", "-o", "subvolid=5", device, &path_str])
            .output()
            .with_context(|| format!("failed to mount Btrfs top-level volume {}", device))?;
        if !output.status.success() {
            let _ = fs::remove_dir(&path);
            bail!(
                "failed to mount Btrfs top-level volume {} at {}: {}",
                device,
                path.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        Ok(Self {
            path,
            mounted: true,
        })
    }
}

impl Drop for TopLevelMountGuard {
    fn drop(&mut self) {
        if self.mounted {
            let _ = Command::new("sync").status();
            let _ = Command::new("umount").arg(&self.path).status();
            let _ = fs::remove_dir(&self.path);
            self.mounted = false;
        }
    }
}

pub fn enforce_rollback_warnings(warnings: &[String], force: bool) -> Result<()> {
    if warnings.is_empty() {
        return Ok(());
    }
    for w in warnings {
        eprintln!("{} {}", term::warn("WARNING:"), w);
    }
    if !force {
        bail!(
            "rollback aborted due to separate mountpoint warning(s) above; re-run with `--force` to proceed anyway"
        );
    }
    eprintln!(
        "{} Proceeding with rollback because --force was specified.",
        term::warn("WARNING:")
    );
    Ok(())
}

pub fn handle_rollback(id: &str, no_backup: bool, force: bool) -> Result<()> {
    monknux_core::require_root("monknuxctl snapshot rollback")?;
    validate_snapshot_id(id)?;
    let info = ensure_btrfs_snapshots_ready()?;
    let warnings = fs::read_to_string("/proc/self/mountinfo")
        .map(|m| detect_rollback_warnings(&m, &info))
        .unwrap_or_default();
    enforce_rollback_warnings(&warnings, force)?;

    let top = TopLevelMountGuard::mount(&info.device)?;
    let target_subvol = target_root_subvol(&info);
    let active_root = top.path.join(target_subvol);
    let top_snapshots = top.path.join("@snapshots");
    let source_snap = top_snapshots.join(id);

    if !active_root.is_dir() {
        bail!(
            "active root subvolume '{}' was not found on Btrfs top-level volume {}",
            target_subvol,
            info.device
        );
    }
    if !source_snap.is_dir() {
        bail!(
            "snapshot '{}' was not found under @snapshots on {}",
            id,
            info.device
        );
    }

    let now = now_unix_secs();
    let (compact, iso) = format_utc_stamp(now);
    let backup_id = choose_unique_snapshot_id(&top_snapshots, &format!("{}-pre-rollback", compact));
    let backup_path = top_snapshots.join(&backup_id);
    let staging_path = top.path.join(format!(
        "{}.rollback-staging-{}",
        target_subvol,
        std::process::id()
    ));

    // 1. Clone the target snapshot into a writable staging subvolume.
    let source_str = source_snap.to_string_lossy().to_string();
    let staging_str = staging_path.to_string_lossy().to_string();
    run_btrfs(&["subvolume", "snapshot", &source_str, &staging_str])?;

    // 2. Move active root subvolume into @snapshots/<backup_id> (atomic rename, safe while mounted).
    if let Err(e) = fs::rename(&active_root, &backup_path) {
        let _ = run_btrfs(&["subvolume", "delete", &staging_str]);
        return Err(e).with_context(|| {
            format!(
                "failed to move active subvolume '{}' to '{}'",
                active_root.display(),
                backup_path.display()
            )
        });
    }

    // 3. Move staging subvolume into place as the active root subvolume.
    if let Err(e) = fs::rename(&staging_path, &active_root) {
        // Restore original active root immediately so the system stays bootable.
        let _ = fs::rename(&backup_path, &active_root);
        let _ = run_btrfs(&["subvolume", "delete", &staging_str]);
        return Err(e).with_context(|| {
            format!(
                "failed to activate staged rollback subvolume at '{}'; original '{}' restored",
                active_root.display(),
                target_subvol
            )
        });
    }

    let mut backup_preserved = true;
    if no_backup {
        let backup_str = backup_path.to_string_lossy().to_string();
        if run_btrfs(&["subvolume", "delete", &backup_str]).is_ok() {
            backup_preserved = false;
        }
    }

    if backup_preserved {
        let backup_meta = SnapshotMeta {
            id: backup_id.clone(),
            created_at: iso,
            created_unix: now,
            trigger: "pre-rollback".to_string(),
            description: format!(
                "Previous '{}' saved before rollback to {}",
                target_subvol, id
            ),
            kernel: current_kernel(),
            monknux_version: monknux_core::MONKNUX_VERSION.to_string(),
            readonly: false,
        };
        let _ = write_snapshot_meta(&top_snapshots, &backup_meta);
    }

    drop(top);

    println!(
        "Rolled back root subvolume '{}' to snapshot '{}'.",
        target_subvol, id
    );
    if backup_preserved {
        println!(
            "Previous root preserved as snapshot '{}' (removable after reboot via `sudo monknuxctl snapshot delete {}`).",
            backup_id, backup_id
        );
    }
    if booted_snapshot_id(&info).is_none() {
        let _ = refresh_grub_menu(false);
    }
    println!("Reboot now (`sudo reboot`) to boot into the rolled-back root filesystem.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_utc_timestamps_accurately() {
        assert_eq!(
            format_utc_stamp(0),
            (
                "19700101-000000".to_string(),
                "1970-01-01T00:00:00Z".to_string()
            )
        );
        // 2026-12-15T16:30:45Z
        assert_eq!(
            format_utc_stamp(1_797_352_245),
            (
                "20261215-163045".to_string(),
                "2026-12-15T16:30:45Z".to_string()
            )
        );
    }

    #[test]
    fn parses_btrfs_root_from_mountinfo() {
        let mountinfo = "\
28 1 0:25 /@ / rw,noatime shared:1 - btrfs /dev/vda3 rw,compress=zstd:3,space_cache=v2,subvolid=256,subvol=/@
65 28 0:25 /@home /home rw,noatime shared:2 - btrfs /dev/vda3 rw,compress=zstd:3,subvolid=257,subvol=/@home
66 28 0:25 /@snapshots /.snapshots rw,noatime shared:3 - btrfs /dev/vda3 rw,compress=zstd:3,subvolid=259,subvol=/@snapshots
";
        let info = parse_root_btrfs_mount(mountinfo).unwrap();
        assert_eq!(info.device, "/dev/vda3");
        assert_eq!(info.subvol, "@");
        assert_eq!(booted_snapshot_id(&info), None);
        assert_eq!(target_root_subvol(&info), "@");

        let snap_boot_mountinfo = "28 1 0:25 /@snapshots/20261226-120000-apt / ro,noatime - btrfs /dev/vda3 ro,subvol=/@snapshots/20261226-120000-apt\n";
        let snap_info = parse_root_btrfs_mount(snap_boot_mountinfo).unwrap();
        assert_eq!(booted_snapshot_id(&snap_info), Some("20261226-120000-apt"));
        assert_eq!(target_root_subvol(&snap_info), "@");

        let ext4_mountinfo = "28 1 253:1 / / rw,noatime - ext4 /dev/vda3 rw,errors=remount-ro\n";
        assert!(parse_root_btrfs_mount(ext4_mountinfo).is_none());
    }

    #[test]
    fn detects_separate_var_and_boot_rollback_warnings() {
        let root_info = RootBtrfsInfo {
            device: "/dev/vda3".to_string(),
            subvol: "@".to_string(),
        };

        // Safe 0.2.1 layout: /var/lib/dpkg lives on `@`, only /var/log, /var/cache, /var/lib/docker are separate
        let safe_mountinfo = "\
28 1 0:25 /@ / rw,noatime - btrfs /dev/vda3 rw,subvol=/@
65 28 0:25 /@home /home rw,noatime - btrfs /dev/vda3 rw,subvol=/@home
66 28 0:25 /@var-log /var/log rw,noatime - btrfs /dev/vda3 rw,subvol=/@var-log
67 28 0:25 /@var-cache /var/cache rw,noatime - btrfs /dev/vda3 rw,subvol=/@var-cache
68 28 0:25 /@var-lib-docker /var/lib/docker rw,noatime - btrfs /dev/vda3 rw,subvol=/@var-lib-docker
69 28 0:25 /@snapshots /.snapshots rw,noatime - btrfs /dev/vda3 rw,subvol=/@snapshots
";
        assert!(detect_rollback_warnings(safe_mountinfo, &root_info).is_empty());

        // Legacy @var + separate /boot (LVM/LUKS) must trigger both warnings
        let risky_mountinfo = "\
28 1 0:25 /@ / rw,noatime - btrfs /dev/mapper/monknux--vg-root rw,subvol=/@
65 28 0:25 /@var /var rw,noatime - btrfs /dev/mapper/monknux--vg-root rw,subvol=/@var
66 28 253:3 / /boot rw,noatime - ext4 /dev/vda3 rw
";
        let warns = detect_rollback_warnings(risky_mountinfo, &root_info);
        assert_eq!(warns.len(), 2);
        assert!(warns[0].contains("/var/lib/dpkg"));
        assert!(warns[1].contains("/boot"));

        // Must block rollback unless --force is explicitly passed
        assert!(enforce_rollback_warnings(&[], false).is_ok());
        assert!(enforce_rollback_warnings(&warns, false).is_err());
        assert!(enforce_rollback_warnings(&warns, true).is_ok());

        // Separate /var/lib/dpkg or separate @boot subvolume must also trigger warnings
        let nested_risky = "\
28 1 0:25 /@ / rw,noatime - btrfs /dev/vda3 rw,subvol=/@
65 28 253:4 / /var/lib/dpkg rw,noatime - ext4 /dev/vda4 rw
66 28 0:25 /@boot /boot rw,noatime - btrfs /dev/vda3 rw,subvol=/@boot
";
        let nested_warns = detect_rollback_warnings(nested_risky, &root_info);
        assert_eq!(nested_warns.len(), 2);
        assert!(enforce_rollback_warnings(&nested_warns, false).is_err());
    }

    #[test]
    fn validates_snapshot_ids_and_sanitizes_slugs() {
        validate_snapshot_id("20261215-160000-apt").unwrap();
        validate_snapshot_id("20261215-160000-before_upgrade.1").unwrap();
        assert!(validate_snapshot_id("").is_err());
        assert!(validate_snapshot_id(".hidden").is_err());
        assert!(validate_snapshot_id("-flag").is_err());
        assert!(validate_snapshot_id("../etc").is_err());
        assert!(validate_snapshot_id("a/b").is_err());

        assert_eq!(
            sanitize_slug("Before Kernel Upgrade!"),
            "before-kernel-upgrade"
        );
        assert_eq!(sanitize_slug("   "), "manual");
    }

    #[test]
    fn lists_and_prunes_snapshots_in_temp_dir() {
        let base = std::env::temp_dir().join(format!("monknux-snap-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("20261215-100000-apt")).unwrap();
        fs::create_dir_all(base.join("20261215-110000-apt")).unwrap();
        fs::create_dir_all(base.join("20261215-120000-manual")).unwrap();

        for (id, ts, trig) in [
            ("20261215-100000-apt", 100u64, "apt"),
            ("20261215-110000-apt", 200u64, "apt"),
            ("20261215-120000-manual", 300u64, "manual"),
        ] {
            let (_, iso) = format_utc_stamp(ts);
            write_snapshot_meta(
                &base,
                &SnapshotMeta {
                    id: id.to_string(),
                    created_at: iso,
                    created_unix: ts,
                    trigger: trig.to_string(),
                    description: "test".to_string(),
                    kernel: "6.12.0".to_string(),
                    monknux_version: monknux_core::MONKNUX_VERSION.to_string(),
                    readonly: true,
                },
            )
            .unwrap();
        }

        let listed = list_snapshots_in(&base).unwrap();
        assert_eq!(listed.len(), 3);
        assert_eq!(listed[0].id, "20261215-120000-manual");
        assert_eq!(listed[1].id, "20261215-110000-apt");
        assert_eq!(listed[2].id, "20261215-100000-apt");

        let to_prune = select_snapshots_to_prune(&listed, "apt", 1);
        assert_eq!(to_prune.len(), 1);
        assert_eq!(to_prune[0].id, "20261215-100000-apt");

        let _ = fs::remove_dir_all(&base);
    }
}
