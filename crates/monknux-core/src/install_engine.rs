use crate::config::{
    BtrfsConfig, BtrfsSubvolumeSpec, ContainerRuntime, Filesystem, InstallConfig, KernelProfile,
    KeyboardLayout, PartitionSpec, StorageLayout, SwapMode,
};
use crate::firewall::write_fwbull_config;
use crate::ssh_keys::resolve_ssh_authorized_keys;
use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const DEFAULT_CDROM_ROOT: &str = "/run/live/medium";
pub const DEFAULT_TARGET_MNT: &str = "/mnt/monknux-target";

pub fn supports_bios_boot() -> bool {
    !cfg!(target_arch = "aarch64")
}

pub fn is_uefi_boot() -> bool {
    cfg!(target_arch = "aarch64") || Path::new("/sys/firmware/efi").is_dir()
}

pub fn grub_efi_target() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64-efi"
    } else {
        "x86_64-efi"
    }
}

/// Return the Debian GRUB metapackage whose `postinst` re-runs `grub-install`
/// on GRUB and `shim-signed` package upgrades.
pub fn grub_upgrade_package(is_arm64: bool, is_uefi: bool) -> &'static str {
    if is_arm64 {
        "grub-efi-arm64"
    } else if is_uefi {
        "grub-efi-amd64"
    } else {
        "grub-pc"
    }
}

/// Read by GRUB after `99-monknux.cfg`. Only for systems installed from the ISO: VPS images keep the
/// serial port as the main console, because providers read their logs from it.
const GRUB_CONSOLE_CFG_PATH: &str = "etc/default/grub.d/zz-monknux-console.cfg";

/// systemd writes the list of services only to `/dev/console`, which is the last `console=`.
const GRUB_CONSOLE_CFG: &str = r#"# Written by the Monknux OS installer: shows the services on the screen while the system starts.
# To use the serial port as the main console again, delete this file and run `update-grub`.
GRUB_CMDLINE_LINUX_DEFAULT="$GRUB_CMDLINE_LINUX_DEFAULT systemd.show_status=true"
GRUB_CMDLINE_LINUX="$GRUB_CMDLINE_LINUX console=tty0"
"#;

/// Without a screen, the serial port must stay the main console: LUKS asks for its passphrase there.
fn has_screen(sys_class: &Path) -> bool {
    sys_class.join("graphics/fb0").exists()
        || fs::read_dir(sys_class.join("drm")).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|entry| entry.file_name().to_string_lossy().starts_with("card"))
        })
}

/// Render `debconf-set-selections` entries so unattended GRUB/shim upgrades
/// keep the EFI removable fallback path or BIOS boot device updated automatically.
pub fn render_grub_debconf_preseed(is_arm64: bool, is_uefi: bool, grub_disks: &[String]) -> String {
    if is_arm64 {
        "grub-efi-arm64 grub2/force_efi_extra_removable boolean true\n".to_string()
    } else if is_uefi {
        "grub-efi-amd64 grub2/force_efi_extra_removable boolean true\n".to_string()
    } else {
        let joined = grub_disks.join(", ");
        format!(
            "grub-pc grub-pc/install_devices multiselect {}\ngrub-pc grub-pc/install_devices_empty boolean false\n",
            joined
        )
    }
}

pub fn cloud_kernel_package() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "linux-image-cloud-arm64"
    } else {
        "linux-image-cloud-amd64"
    }
}

/// Network drivers (sysfs names) that Debian's cloud kernel includes. It has none for the cards
/// that desktop hypervisors emulate by default, such as `e1000` (VirtualBox) or `e1000e` (VMware).
const CLOUD_KERNEL_NIC_DRIVERS: &[&str] = &[
    "virtio_net",
    "vmxnet3",
    "hv_netvsc",
    "vif", // xen-netfront
    "ena",
    "gve",
    "idpf",
    "ionic",
    "ixgbevf",
    "mana",
    "mlx4_core",
    "mlx5_core",
];

/// Drivers bound to the network cards under `sys_class_net`, as `(interface, driver)`.
/// Virtual interfaces have no `device` link and are left out.
fn nic_drivers(sys_class_net: &Path) -> Vec<(String, String)> {
    let Ok(entries) = fs::read_dir(sys_class_net) else {
        return Vec::new();
    };
    let mut found: Vec<(String, String)> = entries
        .flatten()
        .filter_map(|e| {
            let driver = fs::read_link(e.path().join("device/driver")).ok()?;
            Some((
                e.file_name().to_string_lossy().into_owned(),
                driver.file_name()?.to_string_lossy().into_owned(),
            ))
        })
        .collect();
    found.sort();
    found
}

fn nics_without_cloud_driver(nics: &[(String, String)]) -> Vec<String> {
    nics.iter()
        .filter(|(_, driver)| !CLOUD_KERNEL_NIC_DRIVERS.contains(&driver.as_str()))
        .map(|(name, driver)| format!("{} ({})", name, driver))
        .collect()
}

/// True when this machine has network cards and the cloud kernel can drive all of them.
pub fn cloud_kernel_supports_nics() -> bool {
    let nics = nic_drivers(Path::new("/sys/class/net"));
    !nics.is_empty() && nics_without_cloud_driver(&nics).is_empty()
}

/// Render `/etc/sudoers.d/90-monknux-<user>` rule.
/// Passworded bare-metal installs default to password-prompted `sudo` unless
/// `sudo_nopasswd` is explicitly enabled; SSH-key-only installs without any password
/// retain `NOPASSWD:ALL` so the admin is not locked out of privilege escalation.
pub fn render_sudoers_rule(username: &str, sudo_nopasswd: bool, has_user_password: bool) -> String {
    if sudo_nopasswd || !has_user_password {
        format!("{} ALL=(ALL) NOPASSWD:ALL\n", username)
    } else {
        format!("{} ALL=(ALL:ALL) ALL\n", username)
    }
}

/// Build base GPT boot partition arguments for sgdisk.
/// Returns `(args, efi_part_num, first_data_part_num)`.
fn boot_prefix_sgdisk_args(with_bios: bool) -> (Vec<String>, u8, u8) {
    if with_bios {
        (
            vec![
                "-n".into(),
                "1:2048:+1M".into(),
                "-t".into(),
                "1:ef02".into(),
                "-c".into(),
                "1:BIOS boot".into(),
                "-n".into(),
                "2:0:+256M".into(),
                "-t".into(),
                "2:ef00".into(),
                "-c".into(),
                "2:EFI System".into(),
            ],
            2,
            3,
        )
    } else {
        (
            vec![
                "-n".into(),
                "1:2048:+256M".into(),
                "-t".into(),
                "1:ef00".into(),
                "-c".into(),
                "1:EFI System".into(),
            ],
            1,
            2,
        )
    }
}

#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub path: String,
    pub size: String,
    pub size_bytes: u64,
    pub model: String,
    pub transport: String,
    pub removable: bool,
}

#[derive(Debug, Clone)]
pub struct NetInterfaceInfo {
    pub name: String,
    pub mac: String,
    pub state: String,
    pub ipv4_addrs: Vec<String>,
}

#[derive(Deserialize)]
struct LsblkOutput {
    blockdevices: Vec<LsblkDevice>,
}

#[derive(Deserialize)]
struct LsblkDevice {
    name: String,
    size: Option<serde_json::Value>,
    model: Option<String>,
    tran: Option<String>,
    #[serde(rename = "type")]
    dev_type: Option<String>,
    rm: Option<serde_json::Value>,
}

pub fn format_bytes_human(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB)
    } else if bytes as f64 >= MIB {
        format!("{:.0} MiB", bytes as f64 / MIB)
    } else {
        format!("{} B", bytes)
    }
}

pub fn list_installable_disks() -> Result<Vec<DiskInfo>> {
    let out = Command::new("lsblk")
        .args(["--json", "-b", "-d", "-o", "NAME,SIZE,MODEL,TRAN,TYPE,RM"])
        .output()
        .context("failed to run lsblk")?;
    if !out.status.success() {
        bail!("lsblk failed: {}", String::from_utf8_lossy(&out.stderr));
    }
    let parsed: LsblkOutput = serde_json::from_slice(&out.stdout)?;
    let mut disks = Vec::new();
    for d in parsed.blockdevices {
        if d.dev_type.as_deref() != Some("disk") {
            continue;
        }
        if d.name.starts_with("loop") || d.name.starts_with("ram") || d.name.starts_with("zram") {
            continue;
        }
        let size_bytes = match d.size {
            Some(serde_json::Value::Number(n)) => n.as_u64().unwrap_or(0),
            Some(serde_json::Value::String(s)) => s.parse::<u64>().unwrap_or(0),
            _ => 0,
        };
        let rm = match d.rm {
            Some(serde_json::Value::Bool(b)) => b,
            Some(serde_json::Value::Number(n)) => n.as_u64() == Some(1),
            Some(serde_json::Value::String(s)) => s == "1" || s == "true",
            _ => false,
        };
        let transport = d.tran.unwrap_or_else(|| {
            if d.name.starts_with("vd") {
                "virtio".to_string()
            } else if d.name.starts_with("nvme") {
                "nvme".to_string()
            } else {
                "disk".to_string()
            }
        });
        disks.push(DiskInfo {
            path: format!("/dev/{}", d.name),
            size: format_bytes_human(size_bytes),
            size_bytes,
            model: d.model.unwrap_or_default().trim().to_string(),
            transport,
            removable: rm,
        });
    }
    Ok(disks)
}

#[derive(Deserialize)]
struct IpAddrEntry {
    ifname: String,
    operstate: Option<String>,
    address: Option<String>,
    addr_info: Option<Vec<IpAddrInfo>>,
}

#[derive(Deserialize)]
struct IpAddrInfo {
    family: Option<String>,
    local: Option<String>,
    prefixlen: Option<u8>,
}

pub fn list_network_interfaces() -> Vec<NetInterfaceInfo> {
    let mut result = Vec::new();
    if let Ok(out) = Command::new("ip").args(["-j", "addr", "show"]).output()
        && out.status.success()
        && let Ok(entries) = serde_json::from_slice::<Vec<IpAddrEntry>>(&out.stdout)
    {
        for e in entries {
            if e.ifname == "lo"
                || e.ifname.starts_with("docker")
                || e.ifname.starts_with("br-")
                || e.ifname.starts_with("veth")
            {
                continue;
            }
            let mut ipv4s = Vec::new();
            if let Some(infos) = e.addr_info {
                for ai in infos {
                    if ai.family.as_deref() == Some("inet")
                        && let Some(local) = ai.local
                    {
                        let pfx = ai.prefixlen.unwrap_or(24);
                        ipv4s.push(format!("{}/{}", local, pfx));
                    }
                }
            }
            result.push(NetInterfaceInfo {
                name: e.ifname,
                mac: e.address.unwrap_or_else(|| "-".to_string()),
                state: e.operstate.unwrap_or_else(|| "UNKNOWN".to_string()),
                ipv4_addrs: ipv4s,
            });
        }
    }
    result
}

pub fn apply_live_keymap(kbd: KeyboardLayout) {
    let _ = Command::new("loadkeys")
        .arg(kbd.console_keymap())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn detect_vm_environment() -> bool {
    Command::new("systemd-detect-virt")
        .arg("--quiet")
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn detect_system_summary() -> (usize, u64) {
    let cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let mem_mb = fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("MemTotal:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u64>().ok())
                .map(|kb| kb / 1024)
        })
        .unwrap_or(0);
    (cpus, mem_mb)
}

pub fn partition_path(disk: &str, number: u8) -> String {
    let needs_p = disk
        .chars()
        .last()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false);
    if needs_p {
        format!("{}p{}", disk, number)
    } else {
        format!("{}{}", disk, number)
    }
}

fn run_cmd(program: &str, args: &[&str]) -> Result<()> {
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("failed to spawn {} {:?}", program, args))?;
    if !output.status.success() {
        let stderr_raw = String::from_utf8_lossy(&output.stderr);
        let stderr = stderr_raw.trim();
        let stdout_raw = String::from_utf8_lossy(&output.stdout);
        let stdout_lines: Vec<&str> = stdout_raw.lines().collect();
        let stdout_tail = if stdout_lines.len() > 12 {
            format!(
                "... ({} earlier lines omitted)\n{}",
                stdout_lines.len() - 12,
                stdout_lines[stdout_lines.len() - 12..].join("\n")
            )
        } else {
            stdout_raw.trim().to_string()
        };
        bail!(
            "command `{} {}` failed (exit {:?}):\nstderr: {}\nstdout: {}",
            program,
            args.join(" "),
            output.status.code(),
            if stderr.is_empty() { "(empty)" } else { stderr },
            if stdout_tail.is_empty() {
                "(empty)"
            } else {
                &stdout_tail
            }
        );
    }
    Ok(())
}

fn run_cmd_stdin(program: &str, args: &[&str], input: &str) -> Result<()> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("failed to spawn {} {:?}", program, args))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        bail!(
            "command `{} {}` failed (exit {:?}):\n{}",
            program,
            args.join(" "),
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

fn run_chroot(target: &Path, args: &[&str]) -> Result<()> {
    let target_str = target.to_string_lossy();
    let mut full = vec![target_str.as_ref()];
    full.extend_from_slice(args);
    run_cmd("chroot", &full)
}

fn blkid_uuid(dev: &str) -> Result<String> {
    let out = Command::new("blkid")
        .args(["-s", "UUID", "-o", "value", dev])
        .output()
        .with_context(|| format!("failed to run blkid on {}", dev))?;
    if !out.status.success() {
        bail!("blkid failed for {}", dev);
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn find_cdrom_root() -> Result<(PathBuf, PathBuf)> {
    for candidate in [
        DEFAULT_CDROM_ROOT,
        "/cdrom",
        "/mnt/cdrom",
        "/lib/live/mount/medium",
    ] {
        let p = PathBuf::from(candidate);
        for rel in ["images/rootfs.squashfs", "live/rootfs.squashfs"] {
            let sq = p.join(rel);
            if sq.exists() {
                return Ok((p, sq));
            }
        }
    }
    bail!("could not locate Monknux OS installation medium (images/rootfs.squashfs)");
}

fn format_partition(dev: &str, fs_type: Filesystem, label: &str) -> Result<()> {
    let short_label: String = label.chars().take(12).collect();
    match fs_type {
        Filesystem::Ext4 => run_cmd("mkfs.ext4", &["-F", "-L", &short_label, dev]),
        Filesystem::Xfs => run_cmd("mkfs.xfs", &["-f", "-L", &short_label, dev]),
        Filesystem::Btrfs => run_cmd("mkfs.btrfs", &["-f", "-L", &short_label, dev]),
    }
}

struct MountGuard {
    mounts: Vec<PathBuf>,
    lvm_vg: Option<String>,
    luks_name: Option<String>,
    raid_dev: Option<String>,
}

impl MountGuard {
    fn new() -> Self {
        Self {
            mounts: Vec::new(),
            lvm_vg: None,
            luks_name: None,
            raid_dev: None,
        }
    }

    fn mount(
        &mut self,
        source: &str,
        target: &Path,
        fs_type: Option<&str>,
        bind: bool,
    ) -> Result<()> {
        self.mount_with_opts(source, target, fs_type, None, bind)
    }

    fn mount_with_opts(
        &mut self,
        source: &str,
        target: &Path,
        fs_type: Option<&str>,
        options: Option<&str>,
        bind: bool,
    ) -> Result<()> {
        fs::create_dir_all(target)?;
        let target_str = target.to_string_lossy();
        if bind {
            run_cmd("mount", &["--bind", source, target_str.as_ref()])?;
        } else {
            let mut args: Vec<&str> = Vec::new();
            if let Some(ft) = fs_type {
                args.push("-t");
                args.push(ft);
            }
            if let Some(opts) = options
                && !opts.is_empty()
            {
                args.push("-o");
                args.push(opts);
            }
            args.push(source);
            args.push(target_str.as_ref());
            run_cmd("mount", &args)?;
        }
        self.mounts.push(target.to_path_buf());
        Ok(())
    }

    fn cleanup_all(&mut self) {
        let _ = Command::new("sync").status();
        while let Some(path) = self.mounts.pop() {
            let _ = Command::new("umount").args(["-lf"]).arg(&path).status();
        }
        if let Some(vg) = self.lvm_vg.take() {
            let _ = Command::new("vgchange").args(["-an", &vg]).status();
        }
        if let Some(luks) = self.luks_name.take() {
            let _ = Command::new("cryptsetup").args(["close", &luks]).status();
        }
        if let Some(md) = self.raid_dev.take() {
            let _ = Command::new("mdadm").args(["--stop", &md]).status();
        }
    }
}

impl Drop for MountGuard {
    fn drop(&mut self) {
        self.cleanup_all();
    }
}

/// Compute the Monknux OS Btrfs subvolume layout for a Btrfs root filesystem.
/// Respects custom `BtrfsConfig` (`subvolumes_enabled`, custom `subvolumes`) and falls back
/// to `@`, `@home`, `@var-log`, `@var-cache`, `@var-lib-docker`, `@snapshots` (keeping
/// `/var/lib/dpkg` inside `@` for rollback consistency, and skipping subvolumes covered
/// by explicit separate partitions).
pub fn btrfs_subvolume_plan(
    btrfs_cfg: &BtrfsConfig,
    existing_mountpoints: &[&str],
) -> Vec<BtrfsSubvolumeSpec> {
    btrfs_cfg.effective_subvolumes(existing_mountpoints)
}

fn subvolume_mount_opts(base_opts: &str, sv: &BtrfsSubvolumeSpec) -> String {
    let extra = sv.extra_mount_opts.trim();
    if extra.is_empty() {
        format!("{},subvol={}", base_opts, sv.name.trim())
    } else {
        format!("{},{},subvol={}", base_opts, extra, sv.name.trim())
    }
}

/// Render `/etc/fstab` lines for the planned Btrfs subvolumes.
pub fn btrfs_subvolume_fstab_lines(
    uuid: &str,
    base_opts: &str,
    subvols: &[BtrfsSubvolumeSpec],
) -> Vec<String> {
    subvols
        .iter()
        .map(|sv| {
            format!(
                "UUID={}  {}  btrfs  {}  0 0",
                uuid,
                sv.mountpoint.trim(),
                subvolume_mount_opts(base_opts, sv)
            )
        })
        .collect()
}

fn create_btrfs_subvolumes(dev: &str, subvols: &[BtrfsSubvolumeSpec]) -> Result<()> {
    let top_mnt = std::env::temp_dir().join(format!("monknux-btrfs-top-{}", std::process::id()));
    fs::create_dir_all(&top_mnt)?;
    let top_str = top_mnt.to_string_lossy().to_string();
    run_cmd("mount", &["-t", "btrfs", "-o", "subvolid=5", dev, &top_str])?;

    let create_res = (|| -> Result<()> {
        for sv in subvols {
            let sv_path = top_mnt.join(sv.name.trim());
            run_cmd(
                "btrfs",
                &["subvolume", "create", &sv_path.to_string_lossy()],
            )?;
        }
        Ok(())
    })();

    let _ = Command::new("umount").arg(&top_mnt).status();
    let _ = fs::remove_dir(&top_mnt);
    create_res
}

struct MountedTarget {
    root_dev: String,
    root_uuid: String,
    root_is_btrfs: bool,
    fstab_lines: Vec<String>,
    crypttab_line: Option<String>,
    grub_disks: Vec<String>,
    extra_storage_pkgs: Vec<&'static str>,
    raid_active: bool,
}

fn settle_disk(disk: &str) {
    let _ = Command::new("partprobe").arg(disk).status();
    let _ = Command::new("udevadm").args(["settle"]).status();
}

struct FormattedSpecs {
    root_dev: String,
    root_uuid: String,
    root_is_btrfs: bool,
    fstab_lines: Vec<String>,
}

fn format_and_mount_specs(
    entries: &[(PartitionSpec, String)],
    efi_part: &str,
    boot_part: Option<&str>,
    btrfs_cfg: &BtrfsConfig,
    target: &Path,
    mounts: &mut MountGuard,
) -> Result<FormattedSpecs> {
    let mut fstab_lines = Vec::new();
    let mut non_root_mounts: Vec<(&PartitionSpec, String, String)> = Vec::new();
    let mut root_dev = String::new();
    let mut root_uuid = String::new();
    let mut root_spec: Option<&PartitionSpec> = None;

    for (spec, dev) in entries {
        if spec.is_swap() {
            run_cmd("mkswap", &[dev])?;
            let uuid = blkid_uuid(dev)?;
            fstab_lines.push(format!("UUID={}  none  swap  sw  0 0", uuid));
        } else {
            let label = format!("MNX_{}", spec.lv_name().to_uppercase());
            format_partition(dev, spec.filesystem, &label)?;
            let uuid = blkid_uuid(dev)?;
            if spec.mountpoint == "/" {
                root_dev = dev.clone();
                root_uuid = uuid.clone();
                root_spec = Some(spec);
            } else {
                let (mount_opts, passno) = if spec.filesystem == Filesystem::Btrfs {
                    (btrfs_cfg.base_mount_opts(&spec.extra_mount_opts), 0)
                } else {
                    (spec.effective_fstab_opts(), 2)
                };
                fstab_lines.push(format!(
                    "UUID={}  {}  {}  {}  0 {}",
                    uuid,
                    spec.mountpoint,
                    spec.filesystem.as_str(),
                    mount_opts,
                    passno
                ));
                non_root_mounts.push((spec, dev.clone(), uuid));
            }
        }
    }

    let Some(root_spec) = root_spec else {
        bail!("no root ('/') filesystem found in storage plan");
    };

    let root_is_btrfs = root_spec.filesystem == Filesystem::Btrfs;
    if root_is_btrfs {
        let existing_mps: Vec<&str> = non_root_mounts
            .iter()
            .map(|(s, _, _)| s.mountpoint.as_str())
            .collect();
        let subvols = btrfs_subvolume_plan(btrfs_cfg, &existing_mps);
        let base_opts = btrfs_cfg.base_mount_opts(&root_spec.extra_mount_opts);

        if subvols.is_empty() {
            // Flat Btrfs (subvolumes explicitly disabled)
            mounts.mount_with_opts(&root_dev, target, Some("btrfs"), Some(&base_opts), false)?;
            fstab_lines.insert(
                0,
                format!("UUID={}  /  btrfs  {}  0 0", root_uuid, base_opts),
            );
        } else {
            create_btrfs_subvolumes(&root_dev, &subvols)?;

            let root_opts = subvolume_mount_opts(&base_opts, &subvols[0]);
            mounts.mount_with_opts(&root_dev, target, Some("btrfs"), Some(&root_opts), false)?;

            for sv in subvols.iter().skip(1) {
                let rel = sv.mountpoint.trim().trim_start_matches('/');
                let sv_opts = subvolume_mount_opts(&base_opts, sv);
                mounts.mount_with_opts(
                    &root_dev,
                    &target.join(rel),
                    Some("btrfs"),
                    Some(&sv_opts),
                    false,
                )?;
            }

            let mut root_fstab = btrfs_subvolume_fstab_lines(&root_uuid, &base_opts, &subvols);
            root_fstab.append(&mut fstab_lines);
            fstab_lines = root_fstab;
        }
    } else {
        fstab_lines.insert(
            0,
            format!(
                "UUID={}  /  {}  {}  0 1",
                root_uuid,
                root_spec.filesystem.as_str(),
                root_spec.effective_fstab_opts()
            ),
        );
        mounts.mount(&root_dev, target, None, false)?;
    }

    if let Some(bp) = boot_part {
        format_partition(bp, Filesystem::Ext4, "MONKNUXBOOT")?;
        let boot_uuid = blkid_uuid(bp)?;
        mounts.mount(bp, &target.join("boot"), None, false)?;
        fstab_lines.push(format!(
            "UUID={}  /boot  ext4  defaults,noatime  0 2",
            boot_uuid
        ));
    }

    run_cmd("mkfs.vfat", &["-F", "32", "-n", "MONKNUXEFI", efi_part])?;
    let efi_uuid = blkid_uuid(efi_part)?;
    mounts.mount(efi_part, &target.join("boot/efi"), None, false)?;
    fstab_lines.push(format!(
        "UUID={}  /boot/efi  vfat  umask=0077  0 2",
        efi_uuid
    ));

    non_root_mounts.sort_by_key(|(s, _, _)| s.mountpoint.matches('/').count());
    for (spec, dev, _) in non_root_mounts {
        let rel = spec.mountpoint.trim_start_matches('/');
        if spec.filesystem == Filesystem::Btrfs {
            let opts = btrfs_cfg.base_mount_opts(&spec.extra_mount_opts);
            mounts.mount_with_opts(&dev, &target.join(rel), Some("btrfs"), Some(&opts), false)?;
        } else {
            mounts.mount(&dev, &target.join(rel), None, false)?;
        }
    }

    Ok(FormattedSpecs {
        root_dev,
        root_uuid,
        root_is_btrfs,
        fstab_lines,
    })
}

fn setup_lvm_volumes(
    pv_dev: &str,
    vg_name: &str,
    volumes: &[PartitionSpec],
    mounts: &mut MountGuard,
) -> Result<Vec<(PartitionSpec, String)>> {
    run_cmd("pvcreate", &["-ff", "-y", pv_dev])?;
    run_cmd("vgcreate", &["-y", vg_name, pv_dev])?;
    mounts.lvm_vg = Some(vg_name.to_string());

    let mut fixed: Vec<&PartitionSpec> = volumes.iter().filter(|v| v.size_gb > 0).collect();
    let mut fill: Vec<&PartitionSpec> = volumes.iter().filter(|v| v.size_gb == 0).collect();
    fixed.append(&mut fill);

    let mut mapped = Vec::new();
    for spec in fixed {
        let lv = spec.lv_name();
        if spec.size_gb == 0 {
            run_cmd("lvcreate", &["-y", "-l", "100%FREE", "-n", &lv, vg_name])?;
        } else {
            let sz = format!("{}G", spec.size_gb);
            run_cmd("lvcreate", &["-y", "-L", &sz, "-n", &lv, vg_name])?;
        }
        let dev_path = format!("/dev/{}/{}", vg_name, lv);
        mapped.push((spec.clone(), dev_path));
    }
    Ok(mapped)
}

fn prepare_storage(
    cfg: &InstallConfig,
    target: &Path,
    mounts: &mut MountGuard,
) -> Result<MountedTarget> {
    let effective_layout = if matches!(cfg.storage, StorageLayout::EntireDisk) && cfg.separate_var {
        StorageLayout::Manual {
            partitions: vec![
                PartitionSpec {
                    mountpoint: "/var".to_string(),
                    size_gb: cfg.var_size_gb.unwrap_or(4),
                    filesystem: cfg.filesystem,
                    extra_mount_opts: String::new(),
                },
                PartitionSpec {
                    mountpoint: "/".to_string(),
                    size_gb: 0,
                    filesystem: cfg.filesystem,
                    extra_mount_opts: String::new(),
                },
            ],
        }
    } else {
        cfg.storage.clone()
    };

    let with_bios = supports_bios_boot();

    match effective_layout {
        StorageLayout::EntireDisk => {
            run_cmd("wipefs", &["-af", &cfg.disk])?;
            run_cmd("sgdisk", &["--zap-all", &cfg.disk])?;
            let (mut sgdisk_args, efi_num, root_num) = boot_prefix_sgdisk_args(with_bios);
            sgdisk_args.extend([
                "-n".into(),
                format!("{}:0:0", root_num),
                "-t".into(),
                format!("{}:8300", root_num),
                "-c".into(),
                format!("{}:Monknux Root", root_num),
                cfg.disk.clone(),
            ]);
            let arg_refs: Vec<&str> = sgdisk_args.iter().map(|s| s.as_str()).collect();
            run_cmd("sgdisk", &arg_refs)?;
            settle_disk(&cfg.disk);
            let efi_part = partition_path(&cfg.disk, efi_num);
            let root_part = partition_path(&cfg.disk, root_num);
            let entries = vec![(
                PartitionSpec {
                    mountpoint: "/".to_string(),
                    size_gb: 0,
                    filesystem: cfg.filesystem,
                    extra_mount_opts: String::new(),
                },
                root_part,
            )];
            let formatted =
                format_and_mount_specs(&entries, &efi_part, None, &cfg.btrfs, target, mounts)?;
            Ok(MountedTarget {
                root_dev: formatted.root_dev,
                root_uuid: formatted.root_uuid,
                root_is_btrfs: formatted.root_is_btrfs,
                fstab_lines: formatted.fstab_lines,
                crypttab_line: None,
                grub_disks: vec![cfg.disk.clone()],
                extra_storage_pkgs: vec![],
                raid_active: false,
            })
        }

        StorageLayout::ServerMulti { partitions } | StorageLayout::Manual { partitions } => {
            run_cmd("wipefs", &["-af", &cfg.disk])?;
            run_cmd("sgdisk", &["--zap-all", &cfg.disk])?;

            let (mut sgdisk_args, efi_num, first_data) = boot_prefix_sgdisk_args(with_bios);

            let mut ordered: Vec<&PartitionSpec> =
                partitions.iter().filter(|p| p.size_gb > 0).collect();
            ordered.extend(partitions.iter().filter(|p| p.size_gb == 0));

            let mut entries = Vec::new();
            for (idx, spec) in ordered.iter().enumerate() {
                let pnum = first_data + idx as u8;
                let size_arg = if spec.size_gb == 0 {
                    format!("{}:0:0", pnum)
                } else {
                    format!("{}:0:+{}G", pnum, spec.size_gb)
                };
                let ptype = if spec.is_swap() {
                    format!("{}:8200", pnum)
                } else {
                    format!("{}:8300", pnum)
                };
                let pname = format!("{}:Monknux {}", pnum, spec.mountpoint);
                sgdisk_args.extend([
                    "-n".into(),
                    size_arg,
                    "-t".into(),
                    ptype,
                    "-c".into(),
                    pname,
                ]);
                entries.push(((*spec).clone(), partition_path(&cfg.disk, pnum)));
            }
            sgdisk_args.push(cfg.disk.clone());
            let arg_refs: Vec<&str> = sgdisk_args.iter().map(|s| s.as_str()).collect();
            run_cmd("sgdisk", &arg_refs)?;
            settle_disk(&cfg.disk);

            let efi_part = partition_path(&cfg.disk, efi_num);
            let formatted =
                format_and_mount_specs(&entries, &efi_part, None, &cfg.btrfs, target, mounts)?;
            Ok(MountedTarget {
                root_dev: formatted.root_dev,
                root_uuid: formatted.root_uuid,
                root_is_btrfs: formatted.root_is_btrfs,
                fstab_lines: formatted.fstab_lines,
                crypttab_line: None,
                grub_disks: vec![cfg.disk.clone()],
                extra_storage_pkgs: vec![],
                raid_active: false,
            })
        }

        StorageLayout::Lvm { vg_name, volumes } => {
            run_cmd("wipefs", &["-af", &cfg.disk])?;
            run_cmd("sgdisk", &["--zap-all", &cfg.disk])?;
            let (mut sgdisk_args, efi_num, boot_num) = boot_prefix_sgdisk_args(with_bios);
            let lvm_num = boot_num + 1;
            sgdisk_args.extend([
                "-n".into(),
                format!("{}:0:+1G", boot_num),
                "-t".into(),
                format!("{}:8300", boot_num),
                "-c".into(),
                format!("{}:Monknux Boot", boot_num),
                "-n".into(),
                format!("{}:0:0", lvm_num),
                "-t".into(),
                format!("{}:8e00", lvm_num),
                "-c".into(),
                format!("{}:Monknux LVM", lvm_num),
                cfg.disk.clone(),
            ]);
            let arg_refs: Vec<&str> = sgdisk_args.iter().map(|s| s.as_str()).collect();
            run_cmd("sgdisk", &arg_refs)?;
            settle_disk(&cfg.disk);

            let efi_part = partition_path(&cfg.disk, efi_num);
            let boot_part = partition_path(&cfg.disk, boot_num);
            let lvm_part = partition_path(&cfg.disk, lvm_num);

            let entries = setup_lvm_volumes(&lvm_part, &vg_name, &volumes, mounts)?;
            let formatted = format_and_mount_specs(
                &entries,
                &efi_part,
                Some(&boot_part),
                &cfg.btrfs,
                target,
                mounts,
            )?;
            Ok(MountedTarget {
                root_dev: formatted.root_dev,
                root_uuid: formatted.root_uuid,
                root_is_btrfs: formatted.root_is_btrfs,
                fstab_lines: formatted.fstab_lines,
                crypttab_line: None,
                grub_disks: vec![cfg.disk.clone()],
                extra_storage_pkgs: vec!["lvm2"],
                raid_active: false,
            })
        }

        StorageLayout::LuksLvm {
            passphrase,
            vg_name,
            volumes,
        } => {
            run_cmd("wipefs", &["-af", &cfg.disk])?;
            run_cmd("sgdisk", &["--zap-all", &cfg.disk])?;
            let (mut sgdisk_args, efi_num, boot_num) = boot_prefix_sgdisk_args(with_bios);
            let luks_num = boot_num + 1;
            sgdisk_args.extend([
                "-n".into(),
                format!("{}:0:+1G", boot_num),
                "-t".into(),
                format!("{}:8300", boot_num),
                "-c".into(),
                format!("{}:Monknux Boot", boot_num),
                "-n".into(),
                format!("{}:0:0", luks_num),
                "-t".into(),
                format!("{}:8309", luks_num),
                "-c".into(),
                format!("{}:Monknux LUKS2", luks_num),
                cfg.disk.clone(),
            ]);
            let arg_refs: Vec<&str> = sgdisk_args.iter().map(|s| s.as_str()).collect();
            run_cmd("sgdisk", &arg_refs)?;
            settle_disk(&cfg.disk);

            let efi_part = partition_path(&cfg.disk, efi_num);
            let boot_part = partition_path(&cfg.disk, boot_num);
            let luks_part = partition_path(&cfg.disk, luks_num);

            run_cmd_stdin(
                "cryptsetup",
                &[
                    "luksFormat",
                    "--type",
                    "luks2",
                    "--batch-mode",
                    "--key-file",
                    "-",
                    &luks_part,
                ],
                &passphrase,
            )?;
            run_cmd_stdin(
                "cryptsetup",
                &["open", "--key-file", "-", &luks_part, "cryptroot"],
                &passphrase,
            )?;
            mounts.luks_name = Some("cryptroot".to_string());

            let luks_uuid = blkid_uuid(&luks_part)?;
            let entries = setup_lvm_volumes("/dev/mapper/cryptroot", &vg_name, &volumes, mounts)?;
            let formatted = format_and_mount_specs(
                &entries,
                &efi_part,
                Some(&boot_part),
                &cfg.btrfs,
                target,
                mounts,
            )?;

            Ok(MountedTarget {
                root_dev: formatted.root_dev,
                root_uuid: formatted.root_uuid,
                root_is_btrfs: formatted.root_is_btrfs,
                fstab_lines: formatted.fstab_lines,
                crypttab_line: Some(format!("cryptroot UUID={} none luks,discard", luks_uuid)),
                grub_disks: vec![cfg.disk.clone()],
                extra_storage_pkgs: vec!["lvm2", "cryptsetup", "cryptsetup-initramfs"],
                raid_active: false,
            })
        }

        StorageLayout::Raid1 { secondary_disk } => {
            let (base_args, efi_num, raid_num) = boot_prefix_sgdisk_args(with_bios);
            for d in [&cfg.disk, &secondary_disk] {
                run_cmd("wipefs", &["-af", d])?;
                run_cmd("sgdisk", &["--zap-all", d])?;
                let mut sgdisk_args = base_args.clone();
                sgdisk_args.extend([
                    "-n".into(),
                    format!("{}:0:0", raid_num),
                    "-t".into(),
                    format!("{}:fd00", raid_num),
                    "-c".into(),
                    format!("{}:Monknux RAID1", raid_num),
                    d.clone(),
                ]);
                let arg_refs: Vec<&str> = sgdisk_args.iter().map(|s| s.as_str()).collect();
                run_cmd("sgdisk", &arg_refs)?;
                settle_disk(d);
            }

            let efi1 = partition_path(&cfg.disk, efi_num);
            let efi2 = partition_path(&secondary_disk, efi_num);
            let raid1 = partition_path(&cfg.disk, raid_num);
            let raid2 = partition_path(&secondary_disk, raid_num);

            run_cmd("mkfs.vfat", &["-F", "32", "-n", "MONKNUXEFI2", &efi2])?;
            run_cmd(
                "mdadm",
                &[
                    "--create",
                    "/dev/md0",
                    "--level=1",
                    "--raid-devices=2",
                    "--metadata=1.2",
                    "--force",
                    "--run",
                    &raid1,
                    &raid2,
                ],
            )?;
            mounts.raid_dev = Some("/dev/md0".to_string());

            let entries = vec![(
                PartitionSpec {
                    mountpoint: "/".to_string(),
                    size_gb: 0,
                    filesystem: cfg.filesystem,
                    extra_mount_opts: String::new(),
                },
                "/dev/md0".to_string(),
            )];
            let formatted =
                format_and_mount_specs(&entries, &efi1, None, &cfg.btrfs, target, mounts)?;

            Ok(MountedTarget {
                root_dev: formatted.root_dev,
                root_uuid: formatted.root_uuid,
                root_is_btrfs: formatted.root_is_btrfs,
                fstab_lines: formatted.fstab_lines,
                crypttab_line: None,
                grub_disks: vec![cfg.disk.clone(), secondary_disk],
                extra_storage_pkgs: vec!["mdadm"],
                raid_active: true,
            })
        }
    }
}

pub fn execute_install<F>(cfg: &InstallConfig, mut progress: F) -> Result<()>
where
    F: FnMut(u8, &str),
{
    crate::require_root("monknux-install")?;
    cfg.validate()?;
    let (cdrom, squashfs) = find_cdrom_root()?;
    let target = PathBuf::from(DEFAULT_TARGET_MNT);
    let mut mounts = MountGuard::new();

    progress(
        8,
        &format!(
            "Preparing storage on {} ({})...",
            cfg.disk,
            cfg.storage.kind_name()
        ),
    );
    let mut storage_info = prepare_storage(cfg, &target, &mut mounts)?;

    progress(25, "Extracting Monknux OS base system (offline)...");
    let target_str = target.to_string_lossy().to_string();
    let squashfs_str = squashfs.to_string_lossy().to_string();
    // Buffers in MiB. The default is 256 each, which runs out of memory on a server with 512 MB.
    run_cmd(
        "unsquashfs",
        &[
            "-da",
            "32",
            "-fr",
            "32",
            "-f",
            "-d",
            &target_str,
            &squashfs_str,
        ],
    )?;

    progress(
        45,
        "Writing fstab, Debian Stable repos, locale, keyboard, locality, and network...",
    );
    match cfg.swap {
        SwapMode::Zram => {}
        SwapMode::SwapFile { size_mb } => {
            let _ = fs::remove_file(target.join("etc/systemd/zram-generator.conf"));
            let swapfile = target.join("swapfile");
            if storage_info.root_is_btrfs {
                // Btrfs swapfiles require NOCOW and no compression; btrfs-progs handles both.
                run_cmd(
                    "btrfs",
                    &[
                        "filesystem",
                        "mkswapfile",
                        "--size",
                        &format!("{}m", size_mb),
                        &swapfile.to_string_lossy(),
                    ],
                )?;
            } else {
                run_cmd(
                    "dd",
                    &[
                        "if=/dev/zero",
                        &format!("of={}", swapfile.display()),
                        "bs=1M",
                        &format!("count={}", size_mb),
                        "status=none",
                    ],
                )?;
                run_cmd("chmod", &["600", &swapfile.to_string_lossy()])?;
                run_cmd("mkswap", &[&swapfile.to_string_lossy()])?;
            }
            storage_info
                .fstab_lines
                .push("/swapfile  none  swap  sw  0 0".to_string());
        }
        SwapMode::None => {
            let _ = fs::remove_file(target.join("etc/systemd/zram-generator.conf"));
        }
    }
    fs::write(
        target.join("etc/fstab"),
        storage_info.fstab_lines.join("\n") + "\n",
    )?;

    if let Some(crypt_line) = &storage_info.crypttab_line {
        fs::write(target.join("etc/crypttab"), format!("{}\n", crypt_line))?;
    }

    let apt_d = target.join("etc/apt/sources.list.d");
    fs::create_dir_all(&apt_d)?;
    let _ = fs::remove_file(target.join("etc/apt/sources.list"));
    fs::write(apt_d.join("debian.sources"), cfg.render_debian_sources())?;

    fs::write(target.join("etc/hostname"), format!("{}\n", cfg.hostname))?;
    fs::write(
        target.join("etc/hosts"),
        format!(
            "127.0.0.1 localhost\n127.0.1.1 {}\n\n::1 localhost ip6-localhost ip6-loopback\n",
            cfg.hostname
        ),
    )?;

    // Configure keyboard layout (/etc/default/keyboard + independent /etc/vconsole.conf)
    fs::create_dir_all(target.join("etc/default"))?;
    let vconsole_path = target.join("etc/vconsole.conf");
    if vconsole_path.symlink_metadata().is_ok() {
        let _ = fs::remove_file(&vconsole_path);
    }
    fs::write(
        target.join("etc/default/keyboard"),
        format!(
            "XKBMODEL=\"{}\"\nXKBLAYOUT=\"{}\"\nXKBVARIANT=\"{}\"\nXKBOPTIONS=\"\"\nBACKSPACE=\"guess\"\n",
            cfg.keyboard.xkb_model(),
            cfg.keyboard.xkb_layout(),
            cfg.keyboard.xkb_variant()
        ),
    )?;
    fs::write(
        &vconsole_path,
        format!("KEYMAP={}\n", cfg.keyboard.console_keymap()),
    )?;

    let zone_src = Path::new("/usr/share/zoneinfo").join(&cfg.timezone);
    if target
        .join(zone_src.strip_prefix("/").unwrap_or(&zone_src))
        .exists()
    {
        let localtime = target.join("etc/localtime");
        let _ = fs::remove_file(&localtime);
        std::os::unix::fs::symlink(&zone_src, &localtime)?;
        fs::write(target.join("etc/timezone"), format!("{}\n", cfg.timezone))?;
    }

    if let Some(net_unit) = cfg.render_networkd() {
        let net_dir = target.join("etc/systemd/network");
        fs::create_dir_all(&net_dir)?;
        fs::write(net_dir.join("10-monknux.network"), net_unit)?;
    }

    mounts.mount("/dev", &target.join("dev"), None, true)?;
    mounts.mount("/dev/pts", &target.join("dev/pts"), None, true)?;
    mounts.mount("proc", &target.join("proc"), Some("proc"), false)?;
    mounts.mount("sysfs", &target.join("sys"), Some("sysfs"), false)?;
    mounts.mount("tmpfs", &target.join("run"), Some("tmpfs"), false)?;

    let offline_repo_src = cdrom.join("repo");
    let offline_repo_mnt = target.join("mnt/offline-repo");
    if offline_repo_src.exists() {
        mounts.mount(
            &offline_repo_src.to_string_lossy(),
            &offline_repo_mnt,
            None,
            true,
        )?;
    }

    let locale = cfg.language.locale();
    let locale_gen = target.join("etc/locale.gen");
    if let Ok(mut lg) = fs::read_to_string(&locale_gen) {
        let uncommented = format!("{} UTF-8", locale);
        let commented = format!("# {} UTF-8", locale);
        if lg.contains(&commented) {
            lg = lg.replace(&commented, &uncommented);
        } else if !lg.contains(&uncommented) {
            lg.push_str(&format!("\n{}\n", uncommented));
        }
        fs::write(&locale_gen, lg)?;
        let _ = run_chroot(&target, &["locale-gen"]);
    }
    fs::write(
        target.join("etc/default/locale"),
        format!("LANG={}\n", locale),
    )?;

    progress(58, "Creating user account and SSH configuration...");
    let uname = &cfg.user.username;
    run_chroot(
        &target,
        &[
            "useradd",
            "-m",
            "-s",
            "/bin/bash",
            "-G",
            "adm,sudo,systemd-journal",
            uname,
        ],
    )?;
    if let Some(hash) = &cfg.user.password_hash
        && !hash.is_empty()
    {
        let mut child = Command::new("chroot")
            .args([target.to_string_lossy().as_ref(), "chpasswd", "-e"])
            .stdin(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            writeln!(stdin, "{}:{}", uname, hash)?;
        }
        let st = child.wait()?;
        if !st.success() {
            bail!("chpasswd -e failed");
        }
    } else if let Some(pw) = &cfg.user.password
        && !pw.is_empty()
    {
        let mut child = Command::new("chroot")
            .args([target.to_string_lossy().as_ref(), "chpasswd"])
            .stdin(Stdio::piped())
            .spawn()?;
        if let Some(mut stdin) = child.stdin.take() {
            writeln!(stdin, "{}:{}", uname, pw)?;
        }
        let st = child.wait()?;
        if !st.success() {
            bail!("chpasswd failed");
        }
    }
    let has_user_password = !cfg.user.password.as_deref().unwrap_or("").is_empty()
        || !cfg.user.password_hash.as_deref().unwrap_or("").is_empty();
    let sudoers_line = render_sudoers_rule(uname, cfg.user.sudo_nopasswd, has_user_password);
    fs::write(
        target.join(format!("etc/sudoers.d/90-monknux-{}", uname)),
        sudoers_line,
    )?;
    run_cmd(
        "chmod",
        &[
            "0440",
            &target
                .join(format!("etc/sudoers.d/90-monknux-{}", uname))
                .to_string_lossy(),
        ],
    )?;

    let resolved_ssh = if cfg.user.ssh_authorized_keys.is_empty() {
        crate::ssh_keys::ResolvedSshKeys::default()
    } else {
        let res = resolve_ssh_authorized_keys(&cfg.user.ssh_authorized_keys);
        for warn in &res.warnings {
            progress(60, &format!("Warning: {}", warn));
        }
        if res.keys.is_empty() && !has_user_password {
            bail!(
                "no SSH authorized keys could be resolved (and no user password/password_hash is set): {}",
                res.warnings.join("; ")
            );
        }
        res
    };

    if !resolved_ssh.keys.is_empty() {
        let ssh_dir = target.join(format!("home/{}/.ssh", uname));
        fs::create_dir_all(&ssh_dir)?;
        let keys_body = resolved_ssh.keys.join("\n") + "\n";
        fs::write(ssh_dir.join("authorized_keys"), keys_body)?;
        run_chroot(
            &target,
            &[
                "chown",
                "-R",
                &format!("{}:{}", uname, uname),
                &format!("/home/{}/.ssh", uname),
            ],
        )?;
        run_chroot(&target, &["chmod", "700", &format!("/home/{}/.ssh", uname)])?;
        run_chroot(
            &target,
            &[
                "chmod",
                "600",
                &format!("/home/{}/.ssh/authorized_keys", uname),
            ],
        )?;
    }

    let _ = run_chroot(&target, &["ssh-keygen", "-A"]);

    let is_arm64 = cfg!(target_arch = "aarch64");
    let uefi_mode = is_uefi_boot();
    let grub_preseed = render_grub_debconf_preseed(is_arm64, uefi_mode, &storage_info.grub_disks);
    let _ = run_cmd_stdin(
        "chroot",
        &[target.to_string_lossy().as_ref(), "debconf-set-selections"],
        &grub_preseed,
    );

    let mut offline_pkgs: Vec<&str> = storage_info.extra_storage_pkgs.clone();
    if !is_arm64 {
        // Install the firmware-matching GRUB package (grub-efi-amd64 or grub-pc) so future
        // `apt upgrade` transactions automatically re-run `grub-install` to disk / EFI.
        offline_pkgs.push(grub_upgrade_package(false, uefi_mode));
    }
    if cfg.modules.firewall {
        offline_pkgs.push("fwbull");
        offline_pkgs.push("monknux-firewall");
    }
    match cfg.modules.container_runtime {
        ContainerRuntime::None => {}
        ContainerRuntime::Docker => offline_pkgs.push("monknux-docker"),
        ContainerRuntime::Podman => offline_pkgs.push("monknux-podman"),
    }
    if cfg.kernel == KernelProfile::Cloud {
        let missing = nics_without_cloud_driver(&nic_drivers(Path::new("/sys/class/net")));
        if !missing.is_empty() {
            progress(
                69,
                &format!(
                    "Warning: the cloud kernel has no driver for {}; use `kernel: standard` or a virtio network card",
                    missing.join(", ")
                ),
            );
        }
        offline_pkgs.push(cloud_kernel_package());
    }

    if !offline_pkgs.is_empty() {
        progress(
            70,
            &format!(
                "Installing offline packages: {}...",
                offline_pkgs.join(", ")
            ),
        );
        let offline_list = target.join("tmp/offline-repo.list");
        fs::write(
            &offline_list,
            "deb [trusted=yes] file:/mnt/offline-repo ./\n",
        )?;

        run_chroot(
            &target,
            &[
                "apt-get",
                "-o",
                "Dir::Etc::sourcelist=/tmp/offline-repo.list",
                "-o",
                "Dir::Etc::sourceparts=-",
                "-o",
                "APT::Get::List-Cleanup=0",
                "update",
            ],
        )?;

        let mut install_args = vec![
            "env",
            "DEBIAN_FRONTEND=noninteractive",
            "MONKNUX_SKIP_SNAPSHOT=1",
            "apt-get",
            "-o",
            "Dir::Etc::sourcelist=/tmp/offline-repo.list",
            "-o",
            "Dir::Etc::sourceparts=-",
            "-o",
            "APT::Get::List-Cleanup=0",
            "install",
            "-y",
            "--no-install-recommends",
        ];
        install_args.extend(offline_pkgs.iter().copied());
        run_chroot(&target, &install_args)?;
        let _ = fs::remove_file(&offline_list);

        if storage_info.raid_active {
            let md_out = Command::new("mdadm")
                .args(["--detail", "--scan"])
                .output()?;
            fs::create_dir_all(target.join("etc/mdadm"))?;
            fs::write(target.join("etc/mdadm/mdadm.conf"), md_out.stdout)?;
        }

        if cfg.modules.firewall {
            let has_containers = cfg.modules.container_runtime != ContainerRuntime::None;
            write_fwbull_config(
                target.join("etc/fwbull/fwbull.toml"),
                cfg.modules.fwbull_profile,
                &cfg.modules.fwbull_extra_tcp_ports,
                has_containers,
            )?;
            let _ = run_chroot(&target, &["systemctl", "enable", "fwbull.service"]);
        }

        if cfg.modules.container_runtime == ContainerRuntime::Docker {
            let key_src = cdrom.join("keys/docker.asc");
            if key_src.exists() {
                let key_dir = target.join("etc/apt/keyrings");
                fs::create_dir_all(&key_dir)?;
                fs::copy(&key_src, key_dir.join("docker.asc"))?;
                fs::write(
                    target.join("etc/apt/sources.list.d/docker.sources"),
                    "Types: deb\nURIs: https://download.docker.com/linux/debian\nSuites: trixie\nComponents: stable\nSigned-By: /etc/apt/keyrings/docker.asc\n",
                )?;
            }
            let _ = run_chroot(&target, &["usermod", "-aG", "docker", uname]);
        }
    }

    if resolved_ssh.keys.is_empty() && !cfg.user.disable_password_ssh {
        let sshd_d = target.join("etc/ssh/sshd_config.d");
        fs::create_dir_all(&sshd_d)?;
        // OpenSSH applies first-match-wins in lexical order, so 50-* must sort
        // before 99-monknux-hardening.conf (which sets PasswordAuthentication no).
        fs::write(
            sshd_d.join("50-monknux-password-auth.conf"),
            "PasswordAuthentication yes\n",
        )?;
    }

    let monknux_dir = target.join("etc/monknux");
    fs::create_dir_all(&monknux_dir)?;
    let flavor_label = match (cfg.modules.firewall, cfg.modules.container_runtime) {
        (_, ContainerRuntime::Docker) => "iso-docker",
        (_, ContainerRuntime::Podman) => "iso-podman",
        (true, ContainerRuntime::None) => "iso-secure",
        (false, ContainerRuntime::None) => "iso-base",
    };
    fs::write(monknux_dir.join("flavor"), format!("{}\n", flavor_label))?;
    fs::write(
        monknux_dir.join("locality"),
        format!("{}\n", cfg.locality.code()),
    )?;
    fs::write(
        monknux_dir.join("version"),
        format!("{}\n", crate::MONKNUX_VERSION),
    )?;

    let efi_target_flag = format!("--target={}", grub_efi_target());
    if supports_bios_boot() {
        progress(84, "Installing GRUB bootloader (BIOS + UEFI)...");
        for disk in &storage_info.grub_disks {
            run_chroot(
                &target,
                &[
                    "grub-install",
                    "--target=i386-pc",
                    "--recheck",
                    "--force",
                    disk,
                ],
            )?;
        }
    } else {
        progress(84, "Installing GRUB bootloader (UEFI arm64)...");
    }
    run_chroot(
        &target,
        &[
            "grub-install",
            &efi_target_flag,
            "--efi-directory=/boot/efi",
            "--bootloader-id=debian",
            "--force-extra-removable",
            "--no-nvram",
            "--recheck",
        ],
    )?;
    run_chroot(&target, &["update-initramfs", "-u", "-k", "all"])?;
    if has_screen(Path::new("/sys/class")) {
        fs::write(target.join(GRUB_CONSOLE_CFG_PATH), GRUB_CONSOLE_CFG)?;
    }
    run_chroot(&target, &["update-grub"])?;

    let grub_cfg = target.join("boot/grub/grub.cfg");
    if let Ok(content) = fs::read_to_string(&grub_cfg) {
        let fixed = content.replace(
            &format!("root={}", storage_info.root_dev),
            &format!("root=UUID={}", storage_info.root_uuid),
        );
        fs::write(&grub_cfg, fixed)?;
    }

    if storage_info.root_is_btrfs {
        let snap_dir = target.join(".snapshots");
        if snap_dir.exists() {
            let _ = run_cmd("chmod", &["0750", &snap_dir.to_string_lossy()]);
        }
    }

    let _ = fs::write(target.join("etc/machine-id"), "");

    progress(95, "Syncing and unmounting target storage...");
    mounts.cleanup_all();

    progress(100, "Monknux OS installation completed successfully!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_partition_paths_for_sata_virtio_and_nvme() {
        assert_eq!(partition_path("/dev/vda", 1), "/dev/vda1");
        assert_eq!(partition_path("/dev/sda", 3), "/dev/sda3");
        assert_eq!(partition_path("/dev/nvme0n1", 2), "/dev/nvme0n1p2");
        assert_eq!(partition_path("/dev/mmcblk0", 4), "/dev/mmcblk0p4");
    }

    #[test]
    fn finds_nics_that_the_cloud_kernel_cannot_drive() {
        let root = std::env::temp_dir().join(format!("monknux-nics-{}", std::process::id()));
        for (nic, driver) in [("enp0s3", "e1000"), ("enp1s0", "virtio_net")] {
            let dev = root.join(nic).join("device");
            fs::create_dir_all(&dev).unwrap();
            std::os::unix::fs::symlink(format!("/bus/drivers/{}", driver), dev.join("driver"))
                .unwrap();
        }
        fs::create_dir_all(root.join("lo")).unwrap();
        let nics = nic_drivers(&root);
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(nics.len(), 2);
        assert_eq!(nics_without_cloud_driver(&nics), ["enp0s3 (e1000)"]);
        assert!(nics_without_cloud_driver(&nics[1..]).is_empty());
    }

    #[test]
    fn formats_human_readable_sizes() {
        assert_eq!(format_bytes_human(512), "512 B");
        assert_eq!(format_bytes_human(64 * 1024 * 1024), "64 MiB");
        assert_eq!(format_bytes_human(20 * 1024 * 1024 * 1024), "20.0 GiB");
    }

    #[test]
    fn builds_boot_prefix_for_x86_and_arm64() {
        let (x86_args, x86_efi, x86_data) = boot_prefix_sgdisk_args(true);
        assert_eq!((x86_efi, x86_data), (2, 3));
        assert!(x86_args.iter().any(|a| a == "1:ef02"));
        assert!(x86_args.iter().any(|a| a == "2:ef00"));

        let (arm_args, arm_efi, arm_data) = boot_prefix_sgdisk_args(false);
        assert_eq!((arm_efi, arm_data), (1, 2));
        assert!(!arm_args.iter().any(|a| a.contains("ef02")));
        assert!(arm_args.iter().any(|a| a == "1:ef00"));
    }

    #[test]
    fn plans_btrfs_subvolumes_and_avoids_duplicate_mountpoints() {
        let default_btrfs = BtrfsConfig::default();
        let full = btrfs_subvolume_plan(&default_btrfs, &[]);
        let names: Vec<&str> = full.iter().map(|s| s.name.as_str()).collect();
        let mounts: Vec<&str> = full.iter().map(|s| s.mountpoint.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "@",
                "@home",
                "@var-log",
                "@var-cache",
                "@var-lib-docker",
                "@snapshots"
            ]
        );
        assert_eq!(
            mounts,
            vec![
                "/",
                "/home",
                "/var/log",
                "/var/cache",
                "/var/lib/docker",
                "/.snapshots"
            ]
        );
        // /var itself must stay on `@` so /var/lib/dpkg rolls back atomically with root binaries.
        assert!(!mounts.contains(&"/var"));

        let base_opts = default_btrfs.base_mount_opts("");
        let fstab = btrfs_subvolume_fstab_lines("1111-2222", &base_opts, &full);
        assert_eq!(fstab.len(), 6);
        assert_eq!(
            fstab[0],
            "UUID=1111-2222  /  btrfs  defaults,noatime,compress=zstd:3,subvol=@  0 0"
        );
        assert_eq!(
            fstab[1],
            "UUID=1111-2222  /home  btrfs  defaults,noatime,compress=zstd:3,subvol=@home  0 0"
        );
        assert_eq!(
            fstab[2],
            "UUID=1111-2222  /var/log  btrfs  defaults,noatime,compress=zstd:3,subvol=@var-log  0 0"
        );
        assert_eq!(
            fstab[3],
            "UUID=1111-2222  /var/cache  btrfs  defaults,noatime,compress=zstd:3,subvol=@var-cache  0 0"
        );
        assert_eq!(
            fstab[4],
            "UUID=1111-2222  /var/lib/docker  btrfs  defaults,noatime,compress=zstd:3,subvol=@var-lib-docker  0 0"
        );
        assert_eq!(
            fstab[5],
            "UUID=1111-2222  /.snapshots  btrfs  defaults,noatime,compress=zstd:3,subvol=@snapshots  0 0"
        );

        let with_sep_var = btrfs_subvolume_plan(&default_btrfs, &["/var"]);
        let names_var: Vec<&str> = with_sep_var.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names_var, vec!["@", "@home", "@snapshots"]);

        let custom = BtrfsConfig {
            subvolumes_enabled: true,
            compress: "zstd:1".to_string(),
            subvolumes: vec![
                BtrfsSubvolumeSpec {
                    name: "@".to_string(),
                    mountpoint: "/".to_string(),
                    extra_mount_opts: String::new(),
                },
                BtrfsSubvolumeSpec {
                    name: "@docker".to_string(),
                    mountpoint: "/var/lib/docker".to_string(),
                    extra_mount_opts: "nodatacow".to_string(),
                },
            ],
        };
        let custom_plan = btrfs_subvolume_plan(&custom, &[]);
        let custom_fstab =
            btrfs_subvolume_fstab_lines("aaaa-bbbb", &custom.base_mount_opts(""), &custom_plan);
        assert_eq!(
            custom_fstab[1],
            "UUID=aaaa-bbbb  /var/lib/docker  btrfs  defaults,noatime,compress=zstd:1,nodatacow,subvol=@docker  0 0"
        );
    }

    #[test]
    fn selects_grub_upgrade_package_and_debconf_preseed() {
        assert_eq!(grub_upgrade_package(false, true), "grub-efi-amd64");
        assert_eq!(grub_upgrade_package(false, false), "grub-pc");
        assert_eq!(grub_upgrade_package(true, true), "grub-efi-arm64");

        let uefi_seed = render_grub_debconf_preseed(false, true, &["/dev/vda".to_string()]);
        assert!(uefi_seed.contains("grub-efi-amd64 grub2/force_efi_extra_removable boolean true"));

        let bios_seed = render_grub_debconf_preseed(
            false,
            false,
            &["/dev/sda".to_string(), "/dev/sdb".to_string()],
        );
        assert!(
            bios_seed.contains("grub-pc grub-pc/install_devices multiselect /dev/sda, /dev/sdb")
        );

        let arm_seed = render_grub_debconf_preseed(true, true, &["/dev/vda".to_string()]);
        assert!(arm_seed.contains("grub-efi-arm64 grub2/force_efi_extra_removable boolean true"));
    }

    #[test]
    fn finds_a_screen_only_when_there_is_one() {
        let dir = std::env::temp_dir().join(format!("monknux-screen-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        assert!(!has_screen(&dir));
        fs::create_dir_all(dir.join("drm")).unwrap();
        fs::write(dir.join("drm/version"), "drm 1.1.0").unwrap();
        assert!(!has_screen(&dir));
        fs::create_dir(dir.join("drm/card0")).unwrap();
        assert!(has_screen(&dir));
        fs::remove_dir_all(dir.join("drm")).unwrap();
        fs::create_dir_all(dir.join("graphics/fb0")).unwrap();
        assert!(has_screen(&dir));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn renders_sudoers_rule_with_optional_nopasswd() {
        // Passworded bare-metal defaults to password-prompted sudo
        assert_eq!(
            render_sudoers_rule("admin", false, true),
            "admin ALL=(ALL:ALL) ALL\n"
        );
        // Explicit opt-in grants NOPASSWD:ALL
        assert_eq!(
            render_sudoers_rule("admin", true, true),
            "admin ALL=(ALL) NOPASSWD:ALL\n"
        );
        // SSH-key-only (no password set) retains NOPASSWD:ALL to avoid lockout
        assert_eq!(
            render_sudoers_rule("admin", false, false),
            "admin ALL=(ALL) NOPASSWD:ALL\n"
        );
    }
}
