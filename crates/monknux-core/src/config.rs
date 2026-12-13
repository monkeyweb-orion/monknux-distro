use crate::firewall::FwbullProfile;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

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
            Locality::Mx => &["America/Mexico_City", "America/Monterrey", "America/Tijuana"],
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserConfig {
    pub username: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default)]
    pub ssh_authorized_keys: Vec<String>,
    #[serde(default)]
    pub disable_password_ssh: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
pub struct InstallConfig {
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
            language: Language::EnUs,
            locality: Locality::Us,
            keyboard: KeyboardLayout::Us,
            debian_mirror: default_debian_mirror(),
            enable_nonfree: true,
            disk: "/dev/vda".to_string(),
            filesystem: Filesystem::Ext4,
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
                ssh_authorized_keys: Vec::new(),
                disable_password_ssh: false,
            },
            modules: default_modules(),
        }
    }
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
        if !p.is_swap() && !mp.starts_with('/') {
            bail!("mountpoint '{}' must start with '/' or be 'swap'", mp);
        }
        if mp == "/boot/efi" {
            bail!("EFI partition (/boot/efi) is managed automatically");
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
        let yaml = serde_yaml::to_string(self)?;
        fs::write(path, yaml)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if !self.disk.starts_with("/dev/") {
            bail!("disk must be a /dev/ block device path, got '{}'", self.disk);
        }
        if !self.debian_mirror.starts_with("http://") && !self.debian_mirror.starts_with("https://") {
            bail!("debian_mirror must start with http:// or https://");
        }
        if self.hostname.trim().is_empty()
            || !self
                .hostname
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            bail!("invalid hostname '{}'", self.hostname);
        }
        if self.user.username.trim().is_empty()
            || !self
                .user
                .username
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
        {
            bail!("invalid username '{}'", self.user.username);
        }
        if self.user.password.as_deref().unwrap_or("").is_empty()
            && self.user.ssh_authorized_keys.is_empty()
        {
            bail!("configure either a user password or at least one SSH authorized key");
        }

        match &self.storage {
            StorageLayout::EntireDisk => {
                if self.separate_var && self.var_size_gb.unwrap_or(0) == 0 {
                    bail!("var_size_gb must be >= 1 when separate_var is enabled");
                }
            }
            StorageLayout::Lvm { vg_name, volumes } => {
                if vg_name.trim().is_empty() {
                    bail!("LVM volume group name cannot be empty");
                }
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
                if vg_name.trim().is_empty() {
                    bail!("LVM volume group name cannot be empty");
                }
                validate_partition_specs(volumes)?;
            }
            StorageLayout::ServerMulti { partitions } | StorageLayout::Manual { partitions } => {
                validate_partition_specs(partitions)?;
            }
            StorageLayout::Raid1 { secondary_disk } => {
                if !secondary_disk.starts_with("/dev/") {
                    bail!("RAID1 secondary_disk must be a /dev/ block device");
                }
                if secondary_disk == &self.disk {
                    bail!("RAID1 requires two different disks");
                }
            }
        }

        if let NetworkConfig::Static {
            interface,
            address,
            gateway,
            ..
        } = &self.network
        {
            if interface.trim().is_empty() {
                bail!("static network requires a network interface name");
            }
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
                if let Some(dom) = search_domain {
                    if !dom.trim().is_empty() {
                        out.push_str(&format!("Domains={}\n", dom.trim()));
                    }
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
        let mut cfg = InstallConfig::default();
        cfg.language = Language::FrFr;
        cfg.locality = Locality::Fr;
        cfg.debian_mirror = "http://ftp.fr.debian.org/debian".to_string();
        cfg.user.password = Some("monknux123".to_string());
        cfg.storage = StorageLayout::Lvm {
            vg_name: "monknux-vg".to_string(),
            volumes: default_lvm_volumes(Filesystem::Ext4),
        };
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
    }
}
