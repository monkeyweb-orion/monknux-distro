use crate::firewall::FwbullProfile;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::path::{Component, Path};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    EnUs,
    EsEs,
    PtBr,
    FrFr,
}

impl Language {
    /// Supported installer languages. English (US) is the default (index 0).
    pub fn all() -> &'static [Language] {
        &[
            Language::EnUs,
            Language::EsEs,
            Language::PtBr,
            Language::FrFr,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Language::EnUs => "English (United States) — en_US.UTF-8 [Default]",
            Language::EsEs => "Español (España) — es_ES.UTF-8",
            Language::PtBr => "Português (Brasil) — pt_BR.UTF-8",
            Language::FrFr => "Français (France) — fr_FR.UTF-8",
        }
    }

    pub fn locale(&self) -> &'static str {
        match self {
            Language::EnUs => "en_US.UTF-8",
            Language::EsEs => "es_ES.UTF-8",
            Language::PtBr => "pt_BR.UTF-8",
            Language::FrFr => "fr_FR.UTF-8",
        }
    }

    pub fn default_locality(&self) -> Locality {
        match self {
            Language::EnUs => Locality::Us,
            Language::EsEs => Locality::Es,
            Language::PtBr => Locality::Br,
            Language::FrFr => Locality::Fr,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Locality {
    Us,
    Br,
    Pt,
    Es,
    Fr,
    Ar,
    Mx,
    Gb,
    De,
    Global,
}

impl Locality {
    pub fn all() -> &'static [Locality] {
        &[
            Locality::Us,
            Locality::Br,
            Locality::Pt,
            Locality::Es,
            Locality::Fr,
            Locality::Ar,
            Locality::Mx,
            Locality::Gb,
            Locality::De,
            Locality::Global,
        ]
    }

    pub fn code(&self) -> &'static str {
        match self {
            Locality::Us => "US",
            Locality::Br => "BR",
            Locality::Pt => "PT",
            Locality::Es => "ES",
            Locality::Fr => "FR",
            Locality::Ar => "AR",
            Locality::Mx => "MX",
            Locality::Gb => "GB",
            Locality::De => "DE",
            Locality::Global => "UTC",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Locality::Us => "United States (US)",
            Locality::Br => "Brasil (BR)",
            Locality::Pt => "Portugal (PT)",
            Locality::Es => "España (ES)",
            Locality::Fr => "France (FR)",
            Locality::Ar => "Argentina (AR)",
            Locality::Mx => "México (MX)",
            Locality::Gb => "United Kingdom (GB)",
            Locality::De => "Deutschland (DE)",
            Locality::Global => "Global / UTC",
        }
    }

    pub fn timezones(&self) -> &'static [&'static str] {
        match self {
            Locality::Us => &[
                "UTC",
                "America/New_York",
                "America/Chicago",
                "America/Denver",
                "America/Los_Angeles",
            ],
            Locality::Br => &[
                "America/Sao_Paulo",
                "America/Manaus",
                "America/Belem",
                "America/Fortaleza",
                "America/Cuiaba",
                "America/Rio_Branco",
            ],
            Locality::Pt => &["Europe/Lisbon", "Atlantic/Azores", "Atlantic/Madeira"],
            Locality::Es => &["Europe/Madrid", "Atlantic/Canary"],
            Locality::Fr => &["Europe/Paris"],
            Locality::Ar => &["America/Argentina/Buenos_Aires"],
            Locality::Mx => &[
                "America/Mexico_City",
                "America/Monterrey",
                "America/Tijuana",
            ],
            Locality::Gb => &["Europe/London"],
            Locality::De => &["Europe/Berlin"],
            Locality::Global => &["UTC"],
        }
    }

    pub fn default_timezone(&self) -> &'static str {
        self.timezones()[0]
    }

    pub fn default_keyboard(&self) -> KeyboardLayout {
        match self {
            Locality::Us | Locality::Gb | Locality::Global => KeyboardLayout::Us,
            Locality::Br => KeyboardLayout::BrAbnt2,
            Locality::Pt => KeyboardLayout::Pt,
            Locality::Es | Locality::Ar | Locality::Mx => KeyboardLayout::Es,
            Locality::Fr => KeyboardLayout::Fr,
            Locality::De => KeyboardLayout::De,
        }
    }

    pub fn debian_mirrors(&self) -> &'static [&'static str] {
        match self {
            Locality::Us => &[
                "http://deb.debian.org/debian",
                "http://ftp.us.debian.org/debian",
            ],
            Locality::Br => &[
                "http://deb.debian.org/debian",
                "http://ftp.br.debian.org/debian",
                "http://debian.c3sl.ufpr.br/debian",
            ],
            Locality::Pt => &[
                "http://deb.debian.org/debian",
                "http://ftp.pt.debian.org/debian",
            ],
            Locality::Es => &[
                "http://deb.debian.org/debian",
                "http://ftp.es.debian.org/debian",
            ],
            Locality::Fr => &[
                "http://deb.debian.org/debian",
                "http://ftp.fr.debian.org/debian",
            ],
            Locality::De => &[
                "http://deb.debian.org/debian",
                "http://ftp.de.debian.org/debian",
            ],
            _ => &["http://deb.debian.org/debian"],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum KeyboardLayout {
    Us,
    UsIntl,
    BrAbnt2,
    Pt,
    Es,
    Fr,
    De,
}

impl KeyboardLayout {
    pub fn all() -> &'static [KeyboardLayout] {
        &[
            KeyboardLayout::Us,
            KeyboardLayout::UsIntl,
            KeyboardLayout::BrAbnt2,
            KeyboardLayout::Pt,
            KeyboardLayout::Es,
            KeyboardLayout::Fr,
            KeyboardLayout::De,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            KeyboardLayout::Us => "English (US — Standard)",
            KeyboardLayout::UsIntl => "English (US — International / Dead Keys)",
            KeyboardLayout::BrAbnt2 => "Português (Brasil — ABNT2)",
            KeyboardLayout::Pt => "Português (Portugal)",
            KeyboardLayout::Es => "Español (ES)",
            KeyboardLayout::Fr => "Français (AZERTY)",
            KeyboardLayout::De => "Deutsch (DE)",
        }
    }

    pub fn xkb_layout(&self) -> &'static str {
        match self {
            KeyboardLayout::Us | KeyboardLayout::UsIntl => "us",
            KeyboardLayout::BrAbnt2 => "br",
            KeyboardLayout::Pt => "pt",
            KeyboardLayout::Es => "es",
            KeyboardLayout::Fr => "fr",
            KeyboardLayout::De => "de",
        }
    }

    pub fn xkb_variant(&self) -> &'static str {
        match self {
            KeyboardLayout::UsIntl => "intl",
            _ => "",
        }
    }

    pub fn xkb_model(&self) -> &'static str {
        match self {
            KeyboardLayout::BrAbnt2 => "abnt2",
            _ => "pc105",
        }
    }

    pub fn console_keymap(&self) -> &'static str {
        match self {
            KeyboardLayout::Us => "us",
            KeyboardLayout::UsIntl => "us-acentos",
            KeyboardLayout::BrAbnt2 => "br-abnt2",
            KeyboardLayout::Pt => "pt-latin1",
            KeyboardLayout::Es => "es",
            KeyboardLayout::Fr => "fr-latin9",
            KeyboardLayout::De => "de-latin1",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Filesystem {
    Ext4,
    Xfs,
    Btrfs,
}

impl Filesystem {
    pub fn as_str(&self) -> &'static str {
        match self {
            Filesystem::Ext4 => "ext4",
            Filesystem::Xfs => "xfs",
            Filesystem::Btrfs => "btrfs",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Filesystem::Ext4 => Filesystem::Xfs,
            Filesystem::Xfs => Filesystem::Btrfs,
            Filesystem::Btrfs => Filesystem::Ext4,
        }
    }

    pub fn fstab_options(&self) -> &'static str {
        match self {
            Filesystem::Ext4 => "defaults,noatime,errors=remount-ro",
            Filesystem::Xfs => "defaults,noatime",
            Filesystem::Btrfs => "defaults,noatime,compress=zstd:3",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BtrfsSubvolumeSpec {
    pub name: String,
    pub mountpoint: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra_mount_opts: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BtrfsConfig {
    #[serde(default = "default_true")]
    pub subvolumes_enabled: bool,
    #[serde(default = "default_btrfs_compress")]
    pub compress: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subvolumes: Vec<BtrfsSubvolumeSpec>,
}

fn default_btrfs_compress() -> String {
    "zstd:3".to_string()
}

impl Default for BtrfsConfig {
    fn default() -> Self {
        Self {
            subvolumes_enabled: true,
            compress: default_btrfs_compress(),
            subvolumes: Vec::new(),
        }
    }
}

impl BtrfsConfig {
    pub fn is_default(&self) -> bool {
        self.subvolumes_enabled && self.compress == "zstd:3" && self.subvolumes.is_empty()
    }

    pub fn validate(&self) -> Result<()> {
        validate_btrfs_compress(&self.compress)?;
        if !self.subvolumes_enabled || self.subvolumes.is_empty() {
            return Ok(());
        }

        let mut seen_names = HashSet::new();
        let mut seen_mounts = HashSet::new();
        let mut has_root = false;

        for sv in &self.subvolumes {
            let name = sv.name.trim();
            if name.is_empty()
                || name.len() > 64
                || name.starts_with('-')
                || name.starts_with('.')
                || name.contains("..")
                || name.contains('/')
                || has_control_or_whitespace(name)
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '@' | '_' | '-' | '.'))
            {
                bail!("invalid Btrfs subvolume name '{}'", sv.name);
            }
            if !seen_names.insert(name.to_string()) {
                bail!("duplicate Btrfs subvolume name '{}'", name);
            }

            let mp = sv.mountpoint.trim();
            if mp.is_empty()
                || !mp.starts_with('/')
                || has_control_or_whitespace(mp)
                || Path::new(mp)
                    .components()
                    .any(|c| matches!(c, Component::ParentDir))
            {
                bail!("invalid Btrfs subvolume mountpoint '{}'", sv.mountpoint);
            }
            if mp == "/boot" || mp == "/boot/efi" {
                bail!(
                    "Btrfs subvolume mountpoint '{}' conflicts with managed boot partitions",
                    mp
                );
            }
            if !seen_mounts.insert(mp.to_string()) {
                bail!("duplicate Btrfs subvolume mountpoint '{}'", mp);
            }
            if mp == "/" {
                has_root = true;
            }

            let extra = sv.extra_mount_opts.trim();
            if !extra.is_empty() {
                if has_control_or_whitespace(extra) {
                    bail!(
                        "extra_mount_opts for Btrfs subvolume '{}' cannot contain whitespace or control characters",
                        name
                    );
                }
                if extra
                    .split(',')
                    .any(|o| o.starts_with("subvol=") || o.starts_with("subvolid="))
                {
                    bail!(
                        "extra_mount_opts for Btrfs subvolume '{}' must not specify subvol=/subvolid=",
                        name
                    );
                }
            }
        }

        if !has_root {
            bail!("custom Btrfs subvolumes list must include a root ('/') mountpoint");
        }
        Ok(())
    }

    /// Build base mount options (`defaults,noatime[,compress=<algo>][,<extra>]`).
    pub fn base_mount_opts(&self, extra_opts: &str) -> String {
        let mut opts = String::from("defaults,noatime");
        let comp = self.compress.trim();
        if !comp.is_empty() && !comp.eq_ignore_ascii_case("none") {
            opts.push_str(",compress=");
            opts.push_str(comp);
        }
        let extra = extra_opts.trim();
        if !extra.is_empty() {
            opts.push(',');
            opts.push_str(extra);
        }
        opts
    }

    /// Compute the ordered list of Btrfs subvolumes to provision on `/` (root first,
    /// followed by shallower mountpoints before deeper ones). Returns empty when
    /// `subvolumes_enabled` is false (flat Btrfs).
    pub fn effective_subvolumes(
        &self,
        existing_non_root_mountpoints: &[&str],
    ) -> Vec<BtrfsSubvolumeSpec> {
        if !self.subvolumes_enabled {
            return Vec::new();
        }
        if !self.subvolumes.is_empty() {
            let mut out = self.subvolumes.clone();
            out.sort_by_key(|sv| {
                let mp = sv.mountpoint.trim();
                if mp == "/" {
                    0usize
                } else {
                    mp.matches('/').count()
                }
            });
            return out;
        }

        let mut plan = vec![BtrfsSubvolumeSpec {
            name: "@".to_string(),
            mountpoint: "/".to_string(),
            extra_mount_opts: String::new(),
        }];
        if !existing_non_root_mountpoints.contains(&"/home") {
            plan.push(BtrfsSubvolumeSpec {
                name: "@home".to_string(),
                mountpoint: "/home".to_string(),
                extra_mount_opts: String::new(),
            });
        }
        // Keep /var/lib/dpkg inside `@` so Btrfs rollbacks keep package state
        // synchronized with root binaries; isolate only high-churn /var paths.
        let has_sep_var = existing_non_root_mountpoints.contains(&"/var");
        if !has_sep_var && !existing_non_root_mountpoints.contains(&"/var/log") {
            plan.push(BtrfsSubvolumeSpec {
                name: "@var-log".to_string(),
                mountpoint: "/var/log".to_string(),
                extra_mount_opts: String::new(),
            });
        }
        if !has_sep_var && !existing_non_root_mountpoints.contains(&"/var/cache") {
            plan.push(BtrfsSubvolumeSpec {
                name: "@var-cache".to_string(),
                mountpoint: "/var/cache".to_string(),
                extra_mount_opts: String::new(),
            });
        }
        if !has_sep_var && !existing_non_root_mountpoints.contains(&"/var/lib/docker") {
            plan.push(BtrfsSubvolumeSpec {
                name: "@var-lib-docker".to_string(),
                mountpoint: "/var/lib/docker".to_string(),
                extra_mount_opts: String::new(),
            });
        }
        plan.push(BtrfsSubvolumeSpec {
            name: "@snapshots".to_string(),
            mountpoint: "/.snapshots".to_string(),
            extra_mount_opts: String::new(),
        });
        plan
    }

    /// Parse a compact TUI specification string such as `@:/, @home:/home, @var-log:/var/log, @snapshots:/.snapshots`.
    /// An empty string resets to automatic defaults (`Vec::new()`).
    pub fn parse_subvolumes_spec(raw: &str) -> Result<Vec<BtrfsSubvolumeSpec>> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let mut specs = Vec::new();
        for tok in trimmed.split(',') {
            let item = tok.trim();
            if item.is_empty() {
                continue;
            }
            let Some((name, mp)) = item.split_once(':') else {
                bail!(
                    "invalid subvolume entry '{}': expected format <name>:<mountpoint> (e.g. @:/, @home:/home)",
                    item
                );
            };
            specs.push(BtrfsSubvolumeSpec {
                name: name.trim().to_string(),
                mountpoint: mp.trim().to_string(),
                extra_mount_opts: String::new(),
            });
        }
        let check = BtrfsConfig {
            subvolumes_enabled: true,
            compress: default_btrfs_compress(),
            subvolumes: specs.clone(),
        };
        check.validate()?;
        Ok(specs)
    }

    pub fn format_subvolumes_spec(subvols: &[BtrfsSubvolumeSpec]) -> String {
        subvols
            .iter()
            .map(|s| format!("{}:{}", s.name, s.mountpoint))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

pub fn validate_btrfs_compress(raw: &str) -> Result<()> {
    let comp = raw.trim();
    if comp.eq_ignore_ascii_case("none") || comp == "lzo" || comp == "zlib" || comp == "zstd" {
        return Ok(());
    }
    if let Some(level) = comp.strip_prefix("zstd:")
        && let Ok(n) = level.parse::<u8>()
        && (1..=15).contains(&n)
    {
        return Ok(());
    }
    if let Some(level) = comp.strip_prefix("zlib:")
        && let Ok(n) = level.parse::<u8>()
        && (1..=9).contains(&n)
    {
        return Ok(());
    }
    bail!(
        "invalid btrfs.compress '{}': expected zstd[:1-15], zlib[:1-9], lzo, or none",
        raw
    );
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartitionSpec {
    pub mountpoint: String,
    pub size_gb: u32,
    #[serde(default = "default_fs")]
    pub filesystem: Filesystem,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub extra_mount_opts: String,
}

impl PartitionSpec {
    pub fn is_swap(&self) -> bool {
        self.mountpoint.eq_ignore_ascii_case("swap")
    }

    pub fn lv_name(&self) -> String {
        if self.mountpoint == "/" {
            "root".to_string()
        } else if self.is_swap() {
            "swap".to_string()
        } else {
            self.mountpoint
                .trim_start_matches('/')
                .replace('/', "_")
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect()
        }
    }

    pub fn effective_fstab_opts(&self) -> String {
        if self.is_swap() {
            return "sw".to_string();
        }
        let base = if self.mountpoint == "/" {
            self.filesystem.fstab_options()
        } else {
            match self.filesystem {
                Filesystem::Ext4 => "defaults,noatime",
                Filesystem::Xfs => "defaults,noatime",
                Filesystem::Btrfs => "defaults,noatime,compress=zstd:3",
            }
        };
        if self.extra_mount_opts.trim().is_empty() {
            base.to_string()
        } else {
            format!("{},{}", base, self.extra_mount_opts.trim())
        }
    }
}

pub fn default_server_multi_partitions(fs: Filesystem) -> Vec<PartitionSpec> {
    vec![
        PartitionSpec {
            mountpoint: "/".to_string(),
            size_gb: 0,
            filesystem: fs,
            extra_mount_opts: String::new(),
        },
        PartitionSpec {
            mountpoint: "/var".to_string(),
            size_gb: 4,
            filesystem: fs,
            extra_mount_opts: "nodev,nosuid".to_string(),
        },
        PartitionSpec {
            mountpoint: "/home".to_string(),
            size_gb: 2,
            filesystem: fs,
            extra_mount_opts: "nodev,nosuid".to_string(),
        },
        PartitionSpec {
            mountpoint: "/tmp".to_string(),
            size_gb: 1,
            filesystem: fs,
            extra_mount_opts: "nodev,nosuid,noexec".to_string(),
        },
    ]
}

pub fn default_lvm_volumes(fs: Filesystem) -> Vec<PartitionSpec> {
    vec![
        PartitionSpec {
            mountpoint: "/".to_string(),
            size_gb: 0,
            filesystem: fs,
            extra_mount_opts: String::new(),
        },
        PartitionSpec {
            mountpoint: "/var".to_string(),
            size_gb: 3,
            filesystem: fs,
            extra_mount_opts: "nodev,nosuid".to_string(),
        },
    ]
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "layout", rename_all = "kebab-case")]
pub enum StorageLayout {
    EntireDisk,
    Lvm {
        #[serde(default = "default_vg_name")]
        vg_name: String,
        #[serde(default = "default_lvm_vols")]
        volumes: Vec<PartitionSpec>,
    },
    LuksLvm {
        passphrase: String,
        #[serde(default = "default_vg_name")]
        vg_name: String,
        #[serde(default = "default_lvm_vols")]
        volumes: Vec<PartitionSpec>,
    },
    ServerMulti {
        partitions: Vec<PartitionSpec>,
    },
    Raid1 {
        secondary_disk: String,
    },
    Manual {
        partitions: Vec<PartitionSpec>,
    },
}

impl StorageLayout {
    pub fn kind_name(&self) -> &'static str {
        match self {
            StorageLayout::EntireDisk => "entire-disk",
            StorageLayout::Lvm { .. } => "lvm",
            StorageLayout::LuksLvm { .. } => "luks-lvm",
            StorageLayout::ServerMulti { .. } => "server-multi",
            StorageLayout::Raid1 { .. } => "raid1",
            StorageLayout::Manual { .. } => "manual",
        }
    }
}

impl fmt::Debug for StorageLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageLayout::EntireDisk => write!(f, "EntireDisk"),
            StorageLayout::Lvm { vg_name, volumes } => f
                .debug_struct("Lvm")
                .field("vg_name", vg_name)
                .field("volumes", volumes)
                .finish(),
            StorageLayout::LuksLvm {
                vg_name, volumes, ..
            } => f
                .debug_struct("LuksLvm")
                .field("passphrase", &"<REDACTED>")
                .field("vg_name", vg_name)
                .field("volumes", volumes)
                .finish(),
            StorageLayout::ServerMulti { partitions } => f
                .debug_struct("ServerMulti")
                .field("partitions", partitions)
                .finish(),
            StorageLayout::Raid1 { secondary_disk } => f
                .debug_struct("Raid1")
                .field("secondary_disk", secondary_disk)
                .finish(),
            StorageLayout::Manual { partitions } => f
                .debug_struct("Manual")
                .field("partitions", partitions)
                .finish(),
        }
    }
}

fn default_vg_name() -> String {
    "monknux-vg".to_string()
}
fn default_lvm_vols() -> Vec<PartitionSpec> {
    default_lvm_volumes(Filesystem::Ext4)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SwapMode {
    Zram,
    SwapFile { size_mb: u32 },
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KernelProfile {
    Standard,
    Cloud,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContainerRuntime {
    None,
    Docker,
    Podman,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum NetworkConfig {
    Dhcp {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        interface: Option<String>,
    },
    Static {
        interface: String,
        address: String,
        gateway: String,
        dns: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        search_domain: Option<String>,
    },
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserConfig {
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_hash: Option<String>,
    #[serde(default)]
    pub ssh_authorized_keys: Vec<String>,
    #[serde(default)]
    pub disable_password_ssh: bool,
    /// Grant passwordless sudo (`NOPASSWD:ALL`) to the admin user.
    /// Defaults to `false` on passworded bare-metal installs; automatically
    /// enabled when no password/password_hash is set (SSH-key-only headless nodes).
    #[serde(default)]
    pub sudo_nopasswd: bool,
}

impl fmt::Debug for UserConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserConfig")
            .field("username", &self.username)
            .field("password", &self.password.as_ref().map(|_| "<REDACTED>"))
            .field(
                "password_hash",
                &self.password_hash.as_ref().map(|_| "<REDACTED>"),
            )
            .field("ssh_authorized_keys", &self.ssh_authorized_keys)
            .field("disable_password_ssh", &self.disable_password_ssh)
            .field("sudo_nopasswd", &self.sudo_nopasswd)
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleSelection {
    #[serde(default = "default_true")]
    pub firewall: bool,
    #[serde(default = "default_fwbull_profile")]
    pub fwbull_profile: FwbullProfile,
    #[serde(default)]
    pub fwbull_extra_tcp_ports: Vec<u16>,
    #[serde(default = "default_container_none")]
    pub container_runtime: ContainerRuntime,
}

fn default_true() -> bool {
    true
}
fn default_fwbull_profile() -> FwbullProfile {
    FwbullProfile::Minimal
}
fn default_container_none() -> ContainerRuntime {
    ContainerRuntime::None
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstallConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    #[serde(default = "default_lang")]
    pub language: Language,
    #[serde(default = "default_locality")]
    pub locality: Locality,
    #[serde(default = "default_kbd")]
    pub keyboard: KeyboardLayout,
    #[serde(default = "default_debian_mirror")]
    pub debian_mirror: String,
    #[serde(default = "default_true")]
    pub enable_nonfree: bool,
    pub disk: String,
    #[serde(default = "default_fs")]
    pub filesystem: Filesystem,
    #[serde(default, skip_serializing_if = "BtrfsConfig::is_default")]
    pub btrfs: BtrfsConfig,
    #[serde(default = "default_storage_layout")]
    pub storage: StorageLayout,
    #[serde(default)]
    pub separate_var: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub var_size_gb: Option<u32>,
    #[serde(default = "default_swap")]
    pub swap: SwapMode,
    #[serde(default = "default_kernel")]
    pub kernel: KernelProfile,
    #[serde(default = "default_hostname")]
    pub hostname: String,
    #[serde(default = "default_timezone")]
    pub timezone: String,
    #[serde(default = "default_network")]
    pub network: NetworkConfig,
    pub user: UserConfig,
    #[serde(default = "default_modules")]
    pub modules: ModuleSelection,
}

fn default_lang() -> Language {
    Language::EnUs
}
fn default_locality() -> Locality {
    Locality::Us
}
fn default_kbd() -> KeyboardLayout {
    KeyboardLayout::Us
}
fn default_debian_mirror() -> String {
    "http://deb.debian.org/debian".to_string()
}
fn default_fs() -> Filesystem {
    Filesystem::Ext4
}
fn default_storage_layout() -> StorageLayout {
    StorageLayout::EntireDisk
}
fn default_swap() -> SwapMode {
    SwapMode::Zram
}
fn default_kernel() -> KernelProfile {
    KernelProfile::Standard
}
fn default_hostname() -> String {
    "monknux".to_string()
}
fn default_timezone() -> String {
    "UTC".to_string()
}
fn default_network() -> NetworkConfig {
    NetworkConfig::Dhcp { interface: None }
}
fn default_modules() -> ModuleSelection {
    ModuleSelection {
        firewall: true,
        fwbull_profile: FwbullProfile::Minimal,
        fwbull_extra_tcp_ports: Vec::new(),
        container_runtime: ContainerRuntime::None,
    }
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            schema_version: None,
            language: Language::EnUs,
            locality: Locality::Us,
            keyboard: KeyboardLayout::Us,
            debian_mirror: default_debian_mirror(),
            enable_nonfree: true,
            disk: "/dev/vda".to_string(),
            filesystem: Filesystem::Ext4,
            btrfs: BtrfsConfig::default(),
            storage: StorageLayout::EntireDisk,
            separate_var: false,
            var_size_gb: None,
            swap: SwapMode::Zram,
            kernel: KernelProfile::Standard,
            hostname: "monknux".to_string(),
            timezone: "UTC".to_string(),
            network: NetworkConfig::Dhcp { interface: None },
            user: UserConfig {
                username: "monknux".to_string(),
                password: None,
                password_hash: None,
                ssh_authorized_keys: Vec::new(),
                disable_password_ssh: false,
                sudo_nopasswd: false,
            },
            modules: default_modules(),
        }
    }
}

fn has_control_or_whitespace(s: &str) -> bool {
    s.chars().any(|c| c.is_control() || c.is_whitespace())
}

fn validate_block_device_path(path: &str, label: &str) -> Result<()> {
    let Some(rest) = path.strip_prefix("/dev/") else {
        bail!(
            "{} must be a /dev/ block device path, got '{}'",
            label,
            path
        );
    };
    if rest.is_empty()
        || rest.ends_with('/')
        || rest.contains("//")
        || has_control_or_whitespace(path)
        || Path::new(path)
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        || !rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '-' | '.'))
    {
        bail!("invalid {} path '{}'", label, path);
    }
    Ok(())
}

fn validate_vg_name(vg_name: &str) -> Result<()> {
    if vg_name.is_empty()
        || vg_name.len() > 64
        || vg_name == "."
        || vg_name == ".."
        || vg_name.starts_with('-')
        || !vg_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '.'))
    {
        bail!("invalid LVM volume group name '{}'", vg_name);
    }
    Ok(())
}

fn validate_timezone(tz: &str) -> Result<()> {
    if tz.is_empty()
        || tz.starts_with('/')
        || tz.ends_with('/')
        || tz.contains("//")
        || has_control_or_whitespace(tz)
        || Path::new(tz)
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::RootDir))
        || !tz
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '-' | '+'))
    {
        bail!("invalid timezone '{}'", tz);
    }
    Ok(())
}

fn validate_iface_name(iface: &str) -> Result<()> {
    if iface.is_empty()
        || iface.len() > 32
        || iface.starts_with('-')
        || has_control_or_whitespace(iface)
        || !iface
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':'))
    {
        bail!("invalid network interface name '{}'", iface);
    }
    Ok(())
}

pub fn validate_partition_specs(specs: &[PartitionSpec]) -> Result<()> {
    if specs.is_empty() {
        bail!("at least one partition ('/') is required");
    }
    let mut seen_mounts = HashSet::new();
    let mut has_root = false;
    let mut fill_count = 0usize;

    for p in specs {
        let mp = p.mountpoint.trim();
        if mp.is_empty() {
            bail!("partition mountpoint cannot be empty");
        }
        if has_control_or_whitespace(mp) {
            bail!(
                "mountpoint '{}' cannot contain whitespace or control characters",
                mp
            );
        }
        if !p.is_swap() && !mp.starts_with('/') {
            bail!("mountpoint '{}' must start with '/' or be 'swap'", mp);
        }
        if !p.is_swap()
            && Path::new(mp)
                .components()
                .any(|c| matches!(c, Component::ParentDir))
        {
            bail!("mountpoint '{}' cannot contain '..'", mp);
        }
        if mp == "/boot/efi" {
            bail!("EFI partition (/boot/efi) is managed automatically");
        }
        if !p.extra_mount_opts.trim().is_empty()
            && has_control_or_whitespace(p.extra_mount_opts.trim())
        {
            bail!(
                "extra_mount_opts for '{}' cannot contain whitespace or control characters",
                mp
            );
        }
        if p.lv_name().is_empty() {
            bail!("mountpoint '{}' cannot produce a valid volume name", mp);
        }
        if !seen_mounts.insert(mp.to_string()) {
            bail!("duplicate mountpoint '{}'", mp);
        }
        if mp == "/" {
            has_root = true;
        }
        if p.size_gb == 0 {
            fill_count += 1;
        }
    }

    if !has_root {
        bail!("partition layout must include a root ('/') partition");
    }
    if fill_count > 1 {
        bail!("at most one partition may use size 0 (fill remaining space)");
    }
    Ok(())
}

impl InstallConfig {
    pub fn load_yaml(path: impl AsRef<Path>) -> Result<Self> {
        let raw = fs::read_to_string(path.as_ref())
            .with_context(|| format!("failed to read {}", path.as_ref().display()))?;
        let cfg: Self = serde_yaml::from_str(&raw)
            .with_context(|| format!("invalid YAML in {}", path.as_ref().display()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn save_yaml(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        let yaml = serde_yaml::to_string(self)?;
        #[cfg(unix)]
        {
            use std::io::Write;
            use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(path)
                .with_context(|| format!("failed to open {} for writing", path.display()))?;
            file.write_all(yaml.as_bytes())?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        }
        #[cfg(not(unix))]
        {
            fs::write(path, yaml)?;
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if let Some(sv) = self.schema_version
            && sv != crate::SCHEMA_VERSION_V1
        {
            bail!(
                "unsupported install.yaml schema_version {} (supported: {})",
                sv,
                crate::SCHEMA_VERSION_V1
            );
        }
        validate_block_device_path(&self.disk, "disk")?;
        let mirror = self.debian_mirror.trim();
        if (!mirror.starts_with("http://") && !mirror.starts_with("https://"))
            || has_control_or_whitespace(mirror)
        {
            bail!("debian_mirror must be a single-line http:// or https:// URL");
        }
        if self.hostname.is_empty()
            || self.hostname.len() > 63
            || self.hostname.starts_with('-')
            || self.hostname.ends_with('-')
            || !self
                .hostname
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            bail!("invalid hostname '{}'", self.hostname);
        }
        validate_timezone(&self.timezone)?;

        let uname = &self.user.username;
        if uname.is_empty()
            || uname.len() > 32
            || uname == "root"
            || !uname
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
            || !uname
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            bail!("invalid username '{}'", uname);
        }
        let has_pw = !self.user.password.as_deref().unwrap_or("").is_empty();
        let has_pw_hash = !self.user.password_hash.as_deref().unwrap_or("").is_empty();
        if has_pw && has_pw_hash {
            bail!("specify either user.password or user.password_hash, not both");
        }
        if let Some(pw) = &self.user.password
            && pw.chars().any(|c| matches!(c, '\n' | '\r' | '\0'))
        {
            bail!("user password cannot contain newline or NUL characters");
        }
        if let Some(hash) = &self.user.password_hash
            && !hash.is_empty()
            && (!hash.starts_with('$') || hash.contains(':') || has_control_or_whitespace(hash))
        {
            bail!(
                "user.password_hash must be a valid single-line crypt(3) hash starting with '$' (e.g. from `mkpasswd -m yescrypt`)"
            );
        }
        for key in &self.user.ssh_authorized_keys {
            crate::ssh_keys::validate_ssh_key_entry(key)?;
        }
        if !has_pw && !has_pw_hash && self.user.ssh_authorized_keys.is_empty() {
            bail!("configure a user password, password_hash, or at least one SSH authorized key");
        }

        self.btrfs.validate()?;

        match &self.storage {
            StorageLayout::EntireDisk => {
                if self.separate_var && self.var_size_gb.unwrap_or(0) == 0 {
                    bail!("var_size_gb must be >= 1 when separate_var is enabled");
                }
            }
            StorageLayout::Lvm { vg_name, volumes } => {
                validate_vg_name(vg_name)?;
                validate_partition_specs(volumes)?;
            }
            StorageLayout::LuksLvm {
                passphrase,
                vg_name,
                volumes,
            } => {
                if passphrase.len() < 4 {
                    bail!("LUKS2 passphrase must be at least 4 characters");
                }
                if passphrase.chars().any(|c| matches!(c, '\n' | '\r' | '\0')) {
                    bail!("LUKS2 passphrase cannot contain newline or NUL characters");
                }
                validate_vg_name(vg_name)?;
                validate_partition_specs(volumes)?;
            }
            StorageLayout::ServerMulti { partitions } | StorageLayout::Manual { partitions } => {
                validate_partition_specs(partitions)?;
            }
            StorageLayout::Raid1 { secondary_disk } => {
                validate_block_device_path(secondary_disk, "RAID1 secondary_disk")?;
                if secondary_disk == &self.disk {
                    bail!("RAID1 requires two different disks");
                }
            }
        }

        if self.btrfs.subvolumes_enabled && !self.btrfs.subvolumes.is_empty() {
            let explicit_non_root: Vec<&str> = match &self.storage {
                StorageLayout::EntireDisk if self.separate_var => vec!["/var"],
                StorageLayout::EntireDisk | StorageLayout::Raid1 { .. } => vec![],
                StorageLayout::Lvm { volumes, .. }
                | StorageLayout::LuksLvm { volumes, .. }
                | StorageLayout::ServerMulti {
                    partitions: volumes,
                }
                | StorageLayout::Manual {
                    partitions: volumes,
                } => volumes
                    .iter()
                    .filter(|p| p.mountpoint != "/" && !p.is_swap())
                    .map(|p| p.mountpoint.as_str())
                    .collect(),
            };
            for sv in &self.btrfs.subvolumes {
                let mp = sv.mountpoint.trim();
                if mp != "/" && explicit_non_root.contains(&mp) {
                    bail!(
                        "custom Btrfs subvolume '{}' mountpoint '{}' conflicts with an explicit partition/volume",
                        sv.name,
                        mp
                    );
                }
            }
        }

        match &self.network {
            NetworkConfig::Dhcp {
                interface: Some(iface),
            } => {
                validate_iface_name(iface)?;
            }
            NetworkConfig::Dhcp { interface: None } => {}
            NetworkConfig::Static {
                interface,
                address,
                gateway,
                dns,
                search_domain,
            } => {
                validate_iface_name(interface)?;
                let Some((ip_part, prefix_part)) = address.split_once('/') else {
                    bail!("address must be in CIDR notation (e.g. 192.168.1.50/24)");
                };
                let ip: std::net::IpAddr = ip_part
                    .parse()
                    .with_context(|| format!("invalid IP address '{}'", ip_part))?;
                let prefix: u8 = prefix_part
                    .parse()
                    .with_context(|| format!("invalid CIDR prefix '/{}'", prefix_part))?;
                let max_prefix = if ip.is_ipv4() { 32 } else { 128 };
                if prefix == 0 || prefix > max_prefix {
                    bail!("CIDR prefix must be between 1 and {}", max_prefix);
                }
                let _: std::net::IpAddr = gateway
                    .parse()
                    .with_context(|| format!("invalid gateway IP '{}'", gateway))?;
                for d in dns {
                    let trimmed = d.trim();
                    if !trimmed.is_empty() {
                        let _: std::net::IpAddr = trimmed
                            .parse()
                            .with_context(|| format!("invalid DNS IP '{}'", trimmed))?;
                    }
                }
                if let Some(dom) = search_domain {
                    let trimmed = dom.trim();
                    if !trimmed.is_empty()
                        && (trimmed.chars().any(|c| c.is_control())
                            || !trimmed
                                .chars()
                                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ' ')))
                    {
                        bail!("invalid search_domain '{}'", trimmed);
                    }
                }
            }
        }
        Ok(())
    }

    pub fn render_debian_sources(&self) -> String {
        let components = if self.enable_nonfree {
            "main contrib non-free non-free-firmware"
        } else {
            "main non-free-firmware"
        };
        format!(
            "Types: deb\n\
             URIs: {mirror}\n\
             Suites: trixie trixie-updates\n\
             Components: {components}\n\
             Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg\n\n\
             Types: deb\n\
             URIs: http://security.debian.org/debian-security\n\
             Suites: trixie-security\n\
             Components: {components}\n\
             Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg\n",
            mirror = self.debian_mirror.trim(),
            components = components,
        )
    }

    pub fn render_networkd(&self) -> Option<String> {
        match &self.network {
            NetworkConfig::Dhcp { interface: None } => None,
            NetworkConfig::Dhcp {
                interface: Some(iface),
            } => Some(format!(
                "[Match]\nName={}\n\n[Network]\nDHCP=yes\nIPv6AcceptRA=yes\n",
                iface
            )),
            NetworkConfig::Static {
                interface,
                address,
                gateway,
                dns,
                search_domain,
            } => {
                let mut out = String::new();
                out.push_str("[Match]\n");
                out.push_str(&format!("Name={}\n\n", interface));
                out.push_str("[Network]\n");
                out.push_str(&format!("Address={}\n", address));
                out.push_str(&format!("Gateway={}\n", gateway));
                for d in dns {
                    if !d.trim().is_empty() {
                        out.push_str(&format!("DNS={}\n", d.trim()));
                    }
                }
                if let Some(dom) = search_domain
                    && !dom.trim().is_empty()
                {
                    out.push_str(&format!("Domains={}\n", dom.trim()));
                }
                Some(out)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_language_is_english_and_french_is_supported() {
        let cfg = InstallConfig::default();
        assert_eq!(cfg.language, Language::EnUs);
        assert_eq!(Language::all()[0], Language::EnUs);
        assert!(Language::all().contains(&Language::FrFr));
        assert_eq!(Language::FrFr.locale(), "fr_FR.UTF-8");
        assert_eq!(Language::FrFr.default_locality(), Locality::Fr);
    }

    #[test]
    fn yaml_roundtrip_lvm_and_locality() {
        let mut cfg = InstallConfig {
            language: Language::FrFr,
            locality: Locality::Fr,
            debian_mirror: "http://ftp.fr.debian.org/debian".to_string(),
            storage: StorageLayout::Lvm {
                vg_name: "monknux-vg".to_string(),
                volumes: default_lvm_volumes(Filesystem::Ext4),
            },
            ..InstallConfig::default()
        };
        cfg.user.password = Some("monknux123".to_string());
        cfg.modules.container_runtime = ContainerRuntime::Docker;
        cfg.modules.fwbull_profile = FwbullProfile::Containers;
        cfg.modules.fwbull_extra_tcp_ports = vec![8080];
        let yaml = serde_yaml::to_string(&cfg).unwrap();
        let parsed: InstallConfig = serde_yaml::from_str(&yaml).unwrap();
        parsed.validate().unwrap();
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn renders_full_debian_stable_sources() {
        let cfg = InstallConfig::default();
        let sources = cfg.render_debian_sources();
        assert!(sources.contains("Suites: trixie trixie-updates"));
        assert!(sources.contains("Components: main contrib non-free non-free-firmware"));
        assert!(sources.contains("Suites: trixie-security"));
    }

    #[test]
    fn validates_manual_partitions() {
        let ok = default_server_multi_partitions(Filesystem::Ext4);
        validate_partition_specs(&ok).unwrap();

        let no_root = vec![PartitionSpec {
            mountpoint: "/var".to_string(),
            size_gb: 0,
            filesystem: Filesystem::Ext4,
            extra_mount_opts: String::new(),
        }];
        assert!(validate_partition_specs(&no_root).is_err());

        let duplicate = vec![
            PartitionSpec {
                mountpoint: "/".to_string(),
                size_gb: 0,
                filesystem: Filesystem::Ext4,
                extra_mount_opts: String::new(),
            },
            PartitionSpec {
                mountpoint: "/".to_string(),
                size_gb: 4,
                filesystem: Filesystem::Ext4,
                extra_mount_opts: String::new(),
            },
        ];
        assert!(validate_partition_specs(&duplicate).is_err());
    }

    #[test]
    fn rejects_invalid_luks_raid_and_static_net() {
        let mut cfg = InstallConfig::default();
        cfg.user.password = Some("secret123".to_string());

        cfg.storage = StorageLayout::LuksLvm {
            passphrase: "123".to_string(),
            vg_name: "monknux-vg".to_string(),
            volumes: default_lvm_volumes(Filesystem::Ext4),
        };
        assert!(cfg.validate().is_err());

        cfg.storage = StorageLayout::Raid1 {
            secondary_disk: cfg.disk.clone(),
        };
        assert!(cfg.validate().is_err());

        cfg.storage = StorageLayout::EntireDisk;
        cfg.network = NetworkConfig::Static {
            interface: "eth0".to_string(),
            address: "192.168.1.10/99".to_string(),
            gateway: "192.168.1.1".to_string(),
            dns: vec!["1.1.1.1".to_string()],
            search_domain: None,
        };
        assert!(cfg.validate().is_err());
    }

    #[cfg(unix)]
    #[test]
    fn save_yaml_sets_restrictive_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let mut cfg = InstallConfig::default();
        cfg.user.password = Some("s3cr3t".to_string());
        let path =
            std::env::temp_dir().join(format!("monknux-test-install-{}.yaml", std::process::id()));
        cfg.save_yaml(&path).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let _ = fs::remove_file(&path);
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn redacts_secrets_in_debug_output() {
        let mut cfg = InstallConfig::default();
        cfg.user.password = Some("UltraSecretUserPass!".to_string());
        cfg.storage = StorageLayout::LuksLvm {
            passphrase: "UltraSecretLuksPass!".to_string(),
            vg_name: "monknux-vg".to_string(),
            volumes: default_lvm_volumes(Filesystem::Ext4),
        };
        let dbg = format!("{:?}", cfg);
        assert!(!dbg.contains("UltraSecretUserPass!"));
        assert!(!dbg.contains("UltraSecretLuksPass!"));
        assert!(dbg.contains("<REDACTED>"));
    }

    #[test]
    fn rejects_injection_and_path_traversal_inputs() {
        let valid_base = || {
            let mut cfg = InstallConfig::default();
            cfg.user.password = Some("GoodPass123".to_string());
            cfg
        };
        valid_base().validate().unwrap();

        let mut pw_nl = valid_base();
        pw_nl.user.password = Some("ok\nroot:hacked".to_string());
        assert!(pw_nl.validate().is_err());

        let mut mirror_nl = valid_base();
        mirror_nl.debian_mirror = "http://deb.debian.org/debian\nTrusted: yes".to_string();
        assert!(mirror_nl.validate().is_err());

        let mut tz_trav = valid_base();
        tz_trav.timezone = "../../etc/passwd".to_string();
        assert!(tz_trav.validate().is_err());

        let mut tz_abs = valid_base();
        tz_abs.timezone = "/etc/shadow".to_string();
        assert!(tz_abs.validate().is_err());

        let mut root_user = valid_base();
        root_user.user.username = "root".to_string();
        assert!(root_user.validate().is_err());

        let mut dash_user = valid_base();
        dash_user.user.username = "-admin".to_string();
        assert!(dash_user.validate().is_err());

        let mut dash_vg = valid_base();
        dash_vg.storage = StorageLayout::Lvm {
            vg_name: "-evil".to_string(),
            volumes: default_lvm_volumes(Filesystem::Ext4),
        };
        assert!(dash_vg.validate().is_err());

        let mut luks_nl = valid_base();
        luks_nl.storage = StorageLayout::LuksLvm {
            passphrase: "pass\nword".to_string(),
            vg_name: "monknux-vg".to_string(),
            volumes: default_lvm_volumes(Filesystem::Ext4),
        };
        assert!(luks_nl.validate().is_err());

        let mut bad_dns = valid_base();
        bad_dns.network = NetworkConfig::Static {
            interface: "eth0".to_string(),
            address: "192.168.1.10/24".to_string(),
            gateway: "192.168.1.1".to_string(),
            dns: vec!["1.1.1.1\nDHCP=yes".to_string()],
            search_domain: None,
        };
        assert!(bad_dns.validate().is_err());

        let bad_part = vec![
            PartitionSpec {
                mountpoint: "/".to_string(),
                size_gb: 0,
                filesystem: Filesystem::Ext4,
                extra_mount_opts: String::new(),
            },
            PartitionSpec {
                mountpoint: "/var/../etc".to_string(),
                size_gb: 2,
                filesystem: Filesystem::Ext4,
                extra_mount_opts: String::new(),
            },
        ];
        assert!(validate_partition_specs(&bad_part).is_err());
    }

    #[test]
    fn validates_and_redacts_password_hash() {
        let mut cfg = InstallConfig::default();
        cfg.user.password_hash = Some("$y$j9T$abc123salt$hashedvaluehere".to_string());
        cfg.validate().unwrap();

        let dbg = format!("{:?}", cfg);
        assert!(!dbg.contains("$y$j9T$abc123salt$hashedvaluehere"));
        assert!(dbg.contains("<REDACTED>"));

        let mut both = cfg.clone();
        both.user.password = Some("plaintext".to_string());
        assert!(both.validate().is_err());

        let mut bad_prefix = InstallConfig::default();
        bad_prefix.user.password_hash = Some("notahash".to_string());
        assert!(bad_prefix.validate().is_err());

        let mut with_colon = InstallConfig::default();
        with_colon.user.password_hash = Some("$6$salt$abc:extra".to_string());
        assert!(with_colon.validate().is_err());
    }

    #[test]
    fn validates_custom_btrfs_config_and_compression() {
        let mut cfg = InstallConfig {
            filesystem: Filesystem::Btrfs,
            btrfs: BtrfsConfig {
                subvolumes_enabled: true,
                compress: "zstd:1".to_string(),
                subvolumes: vec![
                    BtrfsSubvolumeSpec {
                        name: "@".to_string(),
                        mountpoint: "/".to_string(),
                        extra_mount_opts: String::new(),
                    },
                    BtrfsSubvolumeSpec {
                        name: "@log".to_string(),
                        mountpoint: "/var/log".to_string(),
                        extra_mount_opts: "noexec,nosuid".to_string(),
                    },
                    BtrfsSubvolumeSpec {
                        name: "@var".to_string(),
                        mountpoint: "/var".to_string(),
                        extra_mount_opts: String::new(),
                    },
                    BtrfsSubvolumeSpec {
                        name: "@snapshots".to_string(),
                        mountpoint: "/.snapshots".to_string(),
                        extra_mount_opts: String::new(),
                    },
                ],
            },
            ..InstallConfig::default()
        };
        cfg.user.password = Some("secret123".to_string());
        cfg.validate().unwrap();

        // Effective subvolumes must sort / first and /var before /var/log
        let ordered = cfg.btrfs.effective_subvolumes(&[]);
        let mps: Vec<&str> = ordered.iter().map(|s| s.mountpoint.as_str()).collect();
        assert_eq!(mps, vec!["/", "/var", "/.snapshots", "/var/log"]);
        assert_eq!(
            cfg.btrfs.base_mount_opts("ssd"),
            "defaults,noatime,compress=zstd:1,ssd"
        );

        // Flat Btrfs (subvolumes disabled) and compression=none
        let flat = BtrfsConfig {
            subvolumes_enabled: false,
            compress: "none".to_string(),
            subvolumes: Vec::new(),
        };
        flat.validate().unwrap();
        assert!(flat.effective_subvolumes(&[]).is_empty());
        assert_eq!(flat.base_mount_opts(""), "defaults,noatime");

        // Reject invalid compression, missing root, duplicate subvols, and partition conflict
        assert!(validate_btrfs_compress("zstd:0").is_err());
        assert!(validate_btrfs_compress("zstd:16").is_err());
        assert!(validate_btrfs_compress("zstd:3,evil").is_err());

        let mut no_root = cfg.clone();
        no_root.btrfs.subvolumes.retain(|s| s.mountpoint != "/");
        assert!(no_root.validate().is_err());

        let mut conflict = cfg.clone();
        conflict.separate_var = true;
        conflict.var_size_gb = Some(4);
        assert!(conflict.validate().is_err());

        let parsed =
            BtrfsConfig::parse_subvolumes_spec("@:/, @home:/home, @snapshots:/.snapshots").unwrap();
        assert_eq!(parsed.len(), 3);
        assert!(BtrfsConfig::parse_subvolumes_spec("badformat").is_err());
    }

    #[test]
    fn frozen_v1_install_config_schema_matches_rust_model() {
        let schema_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../schemas/v1/install-config.schema.json");
        let schema: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&schema_path).unwrap()).unwrap();
        let props = schema["properties"].as_object().unwrap();

        // Populate every optional field so serialization emits the complete key set
        let cfg = InstallConfig {
            schema_version: Some(crate::SCHEMA_VERSION_V1),
            filesystem: Filesystem::Btrfs,
            btrfs: BtrfsConfig {
                subvolumes_enabled: true,
                compress: "zstd:1".to_string(),
                subvolumes: vec![BtrfsSubvolumeSpec {
                    name: "@".to_string(),
                    mountpoint: "/".to_string(),
                    extra_mount_opts: "ssd".to_string(),
                }],
            },
            var_size_gb: Some(4),
            user: UserConfig {
                username: "monknux".to_string(),
                password: Some("secret123".to_string()),
                password_hash: None,
                ssh_authorized_keys: vec!["gh:octocat".to_string()],
                disable_password_ssh: true,
                sudo_nopasswd: false,
            },
            ..InstallConfig::default()
        };
        cfg.validate().unwrap();

        let serialized = serde_json::to_value(&cfg).unwrap();
        let obj = serialized.as_object().unwrap();
        for key in obj.keys() {
            assert!(
                props.contains_key(key),
                "InstallConfig field '{}' missing from schemas/v1/install-config.schema.json",
                key
            );
        }
        for key in props.keys() {
            assert!(
                obj.contains_key(key),
                "schemas/v1/install-config.schema.json declares unknown field '{}'",
                key
            );
        }

        // Unsupported schema_version must be rejected cleanly
        let mut bad_ver = cfg.clone();
        bad_ver.schema_version = Some(2);
        assert!(bad_ver.validate().is_err());
    }
}
