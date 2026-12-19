use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const BACKUP_REL_PATHS: &[&str] = &[
    "etc/monknux",
    "etc/fwbull",
    "etc/ssh/sshd_config.d",
    "etc/systemd/network",
    "etc/systemd/journald.conf.d",
    "etc/systemd/zram-generator.conf",
    "etc/sysctl.d/99-monknux-base.conf",
    "etc/sysctl.d/99-monknux-security.conf",
    "etc/apt/sources.list.d",
    "etc/apt/apt.conf.d/80-monknux-btrfs-snapshot",
    "etc/apt/apt.conf.d/99-monknux",
    "etc/apt/apt.conf.d/99-monknux-auto-upgrades",
    "etc/apt/apt.conf.d/99-monknux-docker-auto-upgrades",
    "etc/docker/daemon.json",
    "etc/containers/containers.conf.d",
    "etc/hostname",
    "etc/timezone",
];

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupManifest {
    pub monknux_version: String,
    pub hostname: String,
    pub exported_at_unix: u64,
    pub included_paths: Vec<String>,
}

struct TempDirGuard(PathBuf);

impl TempDirGuard {
    fn create(prefix: &str) -> Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("{}-{}-{}", prefix, std::process::id(), nanos));
        fs::create_dir_all(&dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
        }
        Ok(Self(dir))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_tree_regular(src: &Path, dst: &Path) -> Result<usize> {
    let meta = fs::symlink_metadata(src)
        .with_context(|| format!("failed to inspect {}", src.display()))?;
    if meta.file_type().is_symlink() {
        return Ok(0);
    }
    if meta.is_dir() {
        fs::create_dir_all(dst)?;
        let mut count = 0;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            count += copy_tree_regular(&entry.path(), &dst.join(entry.file_name()))?;
        }
        Ok(count)
    } else if meta.is_file() {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dst)?;
        #[cfg(unix)]
        {
            let _ = fs::set_permissions(dst, meta.permissions());
        }
        Ok(1)
    } else {
        Ok(0)
    }
}

pub fn validate_archive_entry(entry: &str) -> Result<()> {
    if entry.is_empty() || entry.chars().any(|c| c.is_control()) {
        bail!("invalid archive entry '{}'", entry);
    }
    let p = Path::new(entry);
    if p.is_absolute() {
        bail!("archive entry '{}' must not be an absolute path", entry);
    }
    for comp in p.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir) {
            bail!(
                "archive entry '{}' contains disallowed path traversal",
                entry
            );
        }
    }
    Ok(())
}

fn collect_staged_etc_files(base: &Path, current: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            bail!(
                "refusing to restore symlink inside backup archive: {}",
                path.display()
            );
        }
        if meta.is_dir() {
            collect_staged_etc_files(base, &path, out)?;
        } else if meta.is_file() {
            let rel = path.strip_prefix(base)?.to_path_buf();
            out.push(rel);
        } else {
            bail!(
                "refusing to restore non-regular file inside backup archive: {}",
                path.display()
            );
        }
    }
    Ok(())
}

pub fn export_config_from(root: &Path, output_path: &Path) -> Result<BackupManifest> {
    let stage = TempDirGuard::create("monknux-cfg-export")?;
    let mut included_paths = Vec::new();

    for rel in BACKUP_REL_PATHS {
        let src = root.join(rel);
        if src.exists() {
            let dst = stage.path().join(rel);
            let copied = copy_tree_regular(&src, &dst)?;
            if copied > 0 {
                included_paths.push(format!("/{}", rel));
            }
        }
    }

    if let Ok(out) = Command::new("apt-mark").arg("showmanual").output()
        && out.status.success()
    {
        fs::write(stage.path().join("packages-manual.txt"), out.stdout)?;
    }

    let hostname = fs::read_to_string(root.join("etc/hostname"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let exported_at_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let manifest = BackupManifest {
        monknux_version: monknux_core::MONKNUX_VERSION.to_string(),
        hostname,
        exported_at_unix,
        included_paths,
    };
    fs::write(
        stage.path().join("monknux-manifest.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;

    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let tmp_archive = TempDirGuard::create("monknux-cfg-tar")?;
    let archive_tmp_file = tmp_archive.path().join("backup.tar.gz");
    let status = Command::new("tar")
        .arg("-czf")
        .arg(&archive_tmp_file)
        .arg("-C")
        .arg(stage.path())
        .arg(".")
        .status()
        .context("failed to execute `tar`")?;
    if !status.success() {
        bail!("`tar` failed while creating configuration archive");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let bytes = fs::read(&archive_tmp_file)?;
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(output_path)
            .with_context(|| format!("failed to write {}", output_path.display()))?;
        std::io::Write::write_all(&mut f, &bytes)?;
        fs::set_permissions(output_path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    {
        fs::copy(&archive_tmp_file, output_path)?;
    }

    Ok(manifest)
}

pub fn restore_config_into(
    archive_path: &Path,
    target_root: &Path,
    dry_run: bool,
) -> Result<Vec<PathBuf>> {
    if !archive_path.is_file() {
        bail!("backup archive not found: {}", archive_path.display());
    }

    let list_out = Command::new("tar")
        .arg("-tzf")
        .arg(archive_path)
        .output()
        .context("failed to inspect archive with `tar -tzf`")?;
    if !list_out.status.success() {
        bail!(
            "invalid tar.gz archive {}: {}",
            archive_path.display(),
            String::from_utf8_lossy(&list_out.stderr)
        );
    }

    for line in String::from_utf8_lossy(&list_out.stdout).lines() {
        validate_archive_entry(line.trim())?;
    }

    let stage = TempDirGuard::create("monknux-cfg-restore")?;
    let extract_st = Command::new("tar")
        .arg("-xzf")
        .arg(archive_path)
        .arg("-C")
        .arg(stage.path())
        .status()
        .context("failed to extract archive into staging directory")?;
    if !extract_st.success() {
        bail!("`tar` failed while extracting {}", archive_path.display());
    }

    let etc_dir = stage.path().join("etc");
    if !etc_dir.is_dir() {
        bail!("backup archive does not contain an `etc/` directory");
    }

    let mut rel_files = Vec::new();
    collect_staged_etc_files(stage.path(), &etc_dir, &mut rel_files)?;
    rel_files.sort();

    if !dry_run {
        for rel in &rel_files {
            let src = stage.path().join(rel);
            let dst = target_root.join(rel);
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&src, &dst).with_context(|| format!("failed to restore {}", dst.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if rel == Path::new("etc/fwbull/fwbull.toml") {
                    let _ = fs::set_permissions(&dst, fs::Permissions::from_mode(0o600));
                } else if let Ok(meta) = fs::metadata(&src) {
                    let _ = fs::set_permissions(&dst, meta.permissions());
                }
            }
        }
    }

    Ok(rel_files)
}

pub fn handle_export(output: &Path) -> Result<()> {
    monknux_core::require_root("monknuxctl config export")?;
    let manifest = export_config_from(Path::new("/"), output)?;
    println!(
        "Exported Monknux OS {} configuration ({} section(s)) to {} (mode 0600).",
        manifest.monknux_version,
        manifest.included_paths.len(),
        output.display()
    );
    for p in &manifest.included_paths {
        println!("  + {}", p);
    }
    Ok(())
}

pub fn handle_restore(archive: &Path, dry_run: bool, reload: bool) -> Result<()> {
    monknux_core::require_root("monknuxctl config restore")?;
    let files = restore_config_into(archive, Path::new("/"), dry_run)?;
    if dry_run {
        println!(
            "Dry run — would restore {} file(s) from {}:",
            files.len(),
            archive.display()
        );
        for f in &files {
            println!("  /{}", f.display());
        }
        return Ok(());
    }

    println!(
        "Restored {} configuration file(s) from {}.",
        files.len(),
        archive.display()
    );
    if reload {
        let _ = Command::new("systemctl").arg("daemon-reload").status();
        let _ = Command::new("sysctl").arg("--system").status();
        if Command::new("systemctl")
            .args(["is-active", "--quiet", "fwbull.service"])
            .status()
            .is_ok_and(|s| s.success())
        {
            let _ = Command::new("fwbull").arg("restart").status();
        }
        println!("Reloaded systemd, sysctl, and active fwbull firewall rules.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_archive_entries() {
        assert!(validate_archive_entry("./etc/hostname").is_ok());
        assert!(validate_archive_entry("etc/fwbull/fwbull.toml").is_ok());
        assert!(validate_archive_entry("/etc/shadow").is_err());
        assert!(validate_archive_entry("../etc/passwd").is_err());
        assert!(validate_archive_entry("etc/../../root/.ssh/authorized_keys").is_err());
        assert!(validate_archive_entry("etc/bad\nname").is_err());
    }

    #[test]
    fn exports_and_restores_config_roundtrip() {
        let src_root = TempDirGuard::create("monknux-src-root").unwrap();
        let dst_root = TempDirGuard::create("monknux-dst-root").unwrap();
        let out_dir = TempDirGuard::create("monknux-out-archive").unwrap();

        fs::create_dir_all(src_root.path().join("etc/fwbull")).unwrap();
        fs::create_dir_all(src_root.path().join("etc/monknux")).unwrap();
        fs::write(src_root.path().join("etc/hostname"), "node-01\n").unwrap();
        fs::write(
            src_root.path().join("etc/fwbull/fwbull.toml"),
            "[general]\ntesting_mode = false\n",
        )
        .unwrap();
        fs::write(src_root.path().join("etc/monknux/flavor"), "vps-secure\n").unwrap();

        let archive = out_dir.path().join("monknux-backup.tar.gz");
        let manifest = export_config_from(src_root.path(), &archive).unwrap();
        assert_eq!(manifest.hostname, "node-01");
        assert!(manifest.included_paths.contains(&"/etc/fwbull".to_string()));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&archive).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        // Dry run must not write files
        let planned = restore_config_into(&archive, dst_root.path(), true).unwrap();
        assert!(planned.contains(&PathBuf::from("etc/fwbull/fwbull.toml")));
        assert!(!dst_root.path().join("etc/fwbull/fwbull.toml").exists());

        // Real restore
        let restored = restore_config_into(&archive, dst_root.path(), false).unwrap();
        assert_eq!(restored.len(), planned.len());
        assert_eq!(
            fs::read_to_string(dst_root.path().join("etc/hostname")).unwrap(),
            "node-01\n"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let fw_mode = fs::metadata(dst_root.path().join("etc/fwbull/fwbull.toml"))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(fw_mode, 0o600);
        }
    }
}
