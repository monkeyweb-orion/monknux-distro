use crate::i18n::tr;
use monknux_core::config::{
    BtrfsConfig, ContainerRuntime, Filesystem, InstallConfig, KernelProfile, KeyboardLayout,
    Language, Locality, NetworkConfig, PartitionSpec, StorageLayout, SwapMode, default_lvm_volumes,
    default_server_multi_partitions, validate_partition_specs,
};
use monknux_core::firewall::{FwbullProfile, parse_extra_ports};
use monknux_core::install_engine::{
    DiskInfo, NetInterfaceInfo, apply_live_keymap, cloud_kernel_supports_nics,
    detect_system_summary, detect_vm_environment, list_installable_disks, list_network_interfaces,
};
use ratatui::layout::Rect;
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Language = 0,
    Locality = 1,
    Keyboard = 2,
    Network = 3,
    Storage = 4,
    User = 5,
    Modules = 6,
    Review = 7,
    Installing = 8,
    Done = 9,
}

impl Step {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn from_sidebar_idx(idx: usize) -> Option<Self> {
        match idx {
            0 => Some(Step::Language),
            1 => Some(Step::Locality),
            2 => Some(Step::Keyboard),
            3 => Some(Step::Network),
            4 => Some(Step::Storage),
            5 => Some(Step::User),
            6 => Some(Step::Modules),
            7 => Some(Step::Review),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StorageModeIdx {
    EntireDisk = 0,
    Lvm = 1,
    LuksLvm = 2,
    ServerMulti = 3,
    Raid1 = 4,
    Manual = 5,
}

impl StorageModeIdx {
    pub fn from_usize(i: usize) -> Self {
        match i % 6 {
            0 => Self::EntireDisk,
            1 => Self::Lvm,
            2 => Self::LuksLvm,
            3 => Self::ServerMulti,
            4 => Self::Raid1,
            _ => Self::Manual,
        }
    }
}

pub struct PartitionEditorModal {
    pub index: Option<usize>,
    pub mountpoint: String,
    pub size_gb: String,
    pub filesystem: Filesystem,
    pub extra_opts: String,
    pub field: usize,
}

pub struct BtrfsModal {
    pub subvolumes_enabled: bool,
    pub compress: String,
    pub subvolumes_spec: String,
    pub field: usize,
}

#[derive(Default)]
pub struct ClickRegions {
    pub sidebar_steps: Vec<(Rect, usize)>,
    pub btn_back: Option<Rect>,
    pub btn_next: Option<Rect>,
    pub btn_extra: Option<Rect>,
    pub modal_cancel: Option<Rect>,
    pub modal_confirm: Option<Rect>,
}

pub struct App {
    pub step: Step,
    pub max_reached_step: usize,
    pub focus: usize,
    pub is_vm: bool,
    pub cpus: usize,
    pub mem_mb: u64,

    pub disks: Vec<DiskInfo>,
    pub disk_idx: usize,
    pub raid_disk2_idx: usize,
    pub nics: Vec<NetInterfaceInfo>,
    pub nic_idx: usize,

    pub lang_idx: usize,
    pub locality_idx: usize,
    pub tz_idx: usize,
    pub timezone: String,
    pub mirror_idx: usize,
    pub debian_mirror: String,
    pub enable_nonfree: bool,

    pub kbd_idx: usize,
    pub kbd_test: String,

    pub static_net: bool,
    pub hostname: String,
    pub iface: String,
    pub address: String,
    pub gateway: String,
    pub dns: String,
    pub search_domain: String,

    pub storage_mode: StorageModeIdx,
    pub filesystem: Filesystem,
    pub btrfs: BtrfsConfig,
    pub swap: SwapMode,
    pub kernel: KernelProfile,
    pub partitions: Vec<PartitionSpec>,
    pub part_idx: usize,
    pub luks_passphrase: String,
    pub luks_confirm: String,
    pub part_modal: Option<PartitionEditorModal>,
    pub btrfs_modal: Option<BtrfsModal>,

    pub username: String,
    pub password: String,
    pub password_confirm: String,
    pub ssh_key_input: String,
    pub disable_password_ssh: bool,
    pub sudo_nopasswd: bool,

    pub enable_fwbull: bool,
    pub fwbull_profile_idx: usize,
    pub extra_tcp_ports: String,
    pub container_runtime: ContainerRuntime,

    pub show_confirm_modal: bool,
    pub modal_focus_confirm: bool,
    pub status_msg: String,
    pub error_msg: Option<String>,
    pub progress_pct: u8,
    pub progress_msg: String,
    pub install_logs: Vec<String>,
    pub install_err: Option<String>,
    pub should_quit: bool,
    pub should_reboot: bool,

    pub clicks: ClickRegions,
}

impl App {
    pub fn new() -> Self {
        let disks = list_installable_disks().unwrap_or_default();
        let nics = list_network_interfaces();
        let is_vm = detect_vm_environment();
        let (cpus, mem_mb) = detect_system_summary();
        let default_iface = nics
            .first()
            .map(|n| n.name.clone())
            .unwrap_or_else(|| "ens3".to_string());
        let raid_disk2_idx = if disks.len() > 1 { 1 } else { 0 };

        Self {
            step: Step::Language,
            max_reached_step: 0,
            focus: 0,
            is_vm,
            cpus,
            mem_mb,
            disks,
            disk_idx: 0,
            raid_disk2_idx,
            nics,
            nic_idx: 0,
            lang_idx: 0,     // English (US) default
            locality_idx: 0, // US default
            tz_idx: 0,
            timezone: "UTC".to_string(),
            mirror_idx: 0,
            debian_mirror: "http://deb.debian.org/debian".to_string(),
            enable_nonfree: true,
            kbd_idx: 0, // US keyboard default
            kbd_test: String::new(),
            static_net: false,
            hostname: "monknux".to_string(),
            iface: default_iface,
            address: "192.168.1.50/24".to_string(),
            gateway: "192.168.1.1".to_string(),
            dns: "1.1.1.1, 8.8.8.8".to_string(),
            search_domain: String::new(),
            storage_mode: StorageModeIdx::EntireDisk,
            filesystem: Filesystem::Ext4,
            btrfs: BtrfsConfig::default(),
            swap: SwapMode::Zram,
            kernel: if is_vm && cloud_kernel_supports_nics() {
                KernelProfile::Cloud
            } else {
                KernelProfile::Standard
            },
            partitions: default_lvm_volumes(Filesystem::Ext4),
            part_idx: 0,
            luks_passphrase: String::new(),
            luks_confirm: String::new(),
            part_modal: None,
            btrfs_modal: None,
            username: "monknux".to_string(),
            password: String::new(),
            password_confirm: String::new(),
            ssh_key_input: String::new(),
            disable_password_ssh: false,
            sudo_nopasswd: false,
            enable_fwbull: true,
            fwbull_profile_idx: 0,
            extra_tcp_ports: String::new(),
            container_runtime: ContainerRuntime::None,
            show_confirm_modal: false,
            modal_focus_confirm: false,
            status_msg: String::new(),
            error_msg: None,
            progress_pct: 0,
            progress_msg: String::new(),
            install_logs: Vec::new(),
            install_err: None,
            should_quit: false,
            should_reboot: false,
            clicks: ClickRegions::default(),
        }
    }

    pub fn language(&self) -> Language {
        Language::all()[self.lang_idx]
    }

    pub fn locality(&self) -> Locality {
        Locality::all()[self.locality_idx]
    }

    pub fn keyboard(&self) -> KeyboardLayout {
        KeyboardLayout::all()[self.kbd_idx]
    }

    pub fn fwbull_profile(&self) -> FwbullProfile {
        FwbullProfile::all()[self.fwbull_profile_idx]
    }

    pub fn selected_disk_path(&self) -> String {
        self.disks
            .get(self.disk_idx)
            .map(|d| d.path.clone())
            .unwrap_or_else(|| "/dev/vda".to_string())
    }

    pub fn secondary_disk_path(&self) -> String {
        self.disks
            .get(self.raid_disk2_idx)
            .map(|d| d.path.clone())
            .unwrap_or_else(|| "/dev/vdb".to_string())
    }

    pub fn selected_disk_bytes(&self) -> u64 {
        self.disks
            .get(self.disk_idx)
            .map(|d| d.size_bytes)
            .unwrap_or(20 * 1024 * 1024 * 1024)
    }

    pub fn apply_language_defaults(&mut self) {
        let loc = self.language().default_locality();
        if let Some(pos) = Locality::all().iter().position(|l| *l == loc) {
            self.locality_idx = pos;
        }
        self.apply_locality_defaults();
    }

    pub fn apply_locality_defaults(&mut self) {
        let loc = self.locality();
        self.tz_idx = 0;
        self.timezone = loc.default_timezone().to_string();
        self.mirror_idx = 0;
        self.debian_mirror = loc.debian_mirrors()[0].to_string();
        let def_kbd = loc.default_keyboard();
        if let Some(pos) = KeyboardLayout::all().iter().position(|k| *k == def_kbd) {
            self.kbd_idx = pos;
            apply_live_keymap(def_kbd);
        }
    }

    pub fn switch_storage_mode(&mut self, new_mode: StorageModeIdx) {
        self.storage_mode = new_mode;
        self.part_idx = 0;
        match new_mode {
            StorageModeIdx::Lvm | StorageModeIdx::LuksLvm => {
                self.partitions = default_lvm_volumes(self.filesystem);
            }
            StorageModeIdx::ServerMulti | StorageModeIdx::Manual => {
                self.partitions = default_server_multi_partitions(self.filesystem);
            }
            StorageModeIdx::EntireDisk | StorageModeIdx::Raid1 => {}
        }
    }

    pub fn effective_root_filesystem(&self) -> Filesystem {
        if self.has_partition_editor() {
            self.partitions
                .iter()
                .find(|p| p.mountpoint == "/")
                .map(|p| p.filesystem)
                .unwrap_or(self.filesystem)
        } else {
            self.filesystem
        }
    }

    pub fn btrfs_summary_line(&self) -> String {
        let non_root: Vec<&str> = if self.has_partition_editor() {
            self.partitions
                .iter()
                .filter(|p| p.mountpoint != "/" && !p.is_swap())
                .map(|p| p.mountpoint.as_str())
                .collect()
        } else {
            Vec::new()
        };
        let subvols = self.btrfs.effective_subvolumes(&non_root);
        let comp = self.btrfs.compress.trim();
        if subvols.is_empty() {
            format!("flat (no subvolumes) | compress={}", comp)
        } else {
            let names: Vec<&str> = subvols.iter().map(|s| s.name.as_str()).collect();
            format!("subvols={} | compress={}", names.join(","), comp)
        }
    }

    pub fn open_btrfs_modal(&mut self) {
        self.btrfs_modal = Some(BtrfsModal {
            subvolumes_enabled: self.btrfs.subvolumes_enabled,
            compress: self.btrfs.compress.clone(),
            subvolumes_spec: BtrfsConfig::format_subvolumes_spec(&self.btrfs.subvolumes),
            field: 0,
        });
    }

    pub fn save_btrfs_modal(&mut self) {
        if let Some(m) = self.btrfs_modal.take() {
            match BtrfsConfig::parse_subvolumes_spec(&m.subvolumes_spec) {
                Ok(subvolumes) => {
                    let candidate = BtrfsConfig {
                        subvolumes_enabled: m.subvolumes_enabled,
                        compress: m.compress.trim().to_string(),
                        subvolumes,
                    };
                    match candidate.validate() {
                        Ok(()) => {
                            self.btrfs = candidate;
                            self.error_msg = None;
                        }
                        Err(e) => {
                            self.error_msg = Some(format!("{}", e));
                        }
                    }
                }
                Err(e) => {
                    self.error_msg = Some(format!("{}", e));
                }
            }
        }
    }

    pub fn has_partition_editor(&self) -> bool {
        matches!(
            self.storage_mode,
            StorageModeIdx::Lvm
                | StorageModeIdx::LuksLvm
                | StorageModeIdx::ServerMulti
                | StorageModeIdx::Manual
        )
    }

    pub fn open_add_partition_modal(&mut self) {
        let suggested = ["/srv", "/opt", "/data", "/home", "/var", "swap"]
            .iter()
            .find(|mp| !self.partitions.iter().any(|p| p.mountpoint == **mp))
            .copied()
            .unwrap_or("/data");
        self.part_modal = Some(PartitionEditorModal {
            index: None,
            mountpoint: suggested.to_string(),
            size_gb: "4".to_string(),
            filesystem: self.filesystem,
            extra_opts: String::new(),
            field: 0,
        });
    }

    pub fn open_edit_partition_modal(&mut self) {
        if let Some(p) = self.partitions.get(self.part_idx) {
            self.part_modal = Some(PartitionEditorModal {
                index: Some(self.part_idx),
                mountpoint: p.mountpoint.clone(),
                size_gb: p.size_gb.to_string(),
                filesystem: p.filesystem,
                extra_opts: p.extra_mount_opts.clone(),
                field: 0,
            });
        }
    }

    pub fn delete_selected_partition(&mut self) {
        if self.partitions.len() <= 1 {
            self.error_msg = Some("Cannot remove the last remaining partition.".to_string());
            return;
        }
        if let Some(p) = self.partitions.get(self.part_idx) {
            if p.mountpoint == "/" {
                self.error_msg = Some("Root partition '/' cannot be removed.".to_string());
                return;
            }
            self.partitions.remove(self.part_idx);
            if self.part_idx >= self.partitions.len() {
                self.part_idx = self.partitions.len() - 1;
            }
            self.error_msg = None;
        }
    }

    pub fn save_partition_modal(&mut self) {
        if let Some(m) = self.part_modal.take() {
            let size_gb: u32 = m.size_gb.trim().parse().unwrap_or(0);
            let spec = PartitionSpec {
                mountpoint: m.mountpoint.trim().to_string(),
                size_gb,
                filesystem: m.filesystem,
                extra_mount_opts: m.extra_opts.trim().to_string(),
            };
            let mut candidate = self.partitions.clone();
            if let Some(idx) = m.index {
                if idx < candidate.len() {
                    candidate[idx] = spec;
                }
            } else {
                candidate.push(spec);
            }
            match validate_partition_specs(&candidate) {
                Ok(_) => {
                    self.partitions = candidate;
                    self.error_msg = None;
                }
                Err(e) => {
                    self.error_msg = Some(format!("{}", e));
                }
            }
        }
    }

    pub fn focus_count(&self) -> usize {
        match self.step {
            Step::Language => 2,
            Step::Locality => 6,
            Step::Keyboard => 4,
            Step::Network => {
                if self.static_net {
                    10
                } else {
                    5
                }
            }
            Step::Storage => match self.storage_mode {
                StorageModeIdx::EntireDisk => 7,
                StorageModeIdx::Lvm | StorageModeIdx::ServerMulti | StorageModeIdx::Manual => 8,
                StorageModeIdx::LuksLvm => 10,
                StorageModeIdx::Raid1 => 8,
            },
            Step::User => 8,
            Step::Modules => 6,
            Step::Review => 3,
            Step::Installing | Step::Done => 0,
        }
    }

    pub fn is_back_focused(&self) -> bool {
        match self.step {
            Step::Language => false,
            Step::Review => self.focus == 0,
            _ => self.focus + 2 == self.focus_count(),
        }
    }

    pub fn is_next_focused(&self) -> bool {
        match self.step {
            Step::Review => self.focus == 2,
            Step::Installing | Step::Done => false,
            _ => self.focus + 1 == self.focus_count(),
        }
    }

    pub fn is_save_yaml_focused(&self) -> bool {
        self.step == Step::Review && self.focus == 1
    }

    pub fn active_text_field_mut(&mut self) -> Option<&mut String> {
        match self.step {
            Step::Locality => match self.focus {
                1 => Some(&mut self.timezone),
                2 => Some(&mut self.debian_mirror),
                _ => None,
            },
            Step::Keyboard if self.focus == 1 => Some(&mut self.kbd_test),
            Step::Network => match self.focus {
                2 => Some(&mut self.hostname),
                3 if self.static_net => Some(&mut self.iface),
                4 if self.static_net => Some(&mut self.address),
                5 if self.static_net => Some(&mut self.gateway),
                6 if self.static_net => Some(&mut self.dns),
                7 if self.static_net => Some(&mut self.search_domain),
                _ => None,
            },
            Step::Storage if self.storage_mode == StorageModeIdx::LuksLvm => match self.focus {
                3 => Some(&mut self.luks_passphrase),
                4 => Some(&mut self.luks_confirm),
                _ => None,
            },
            Step::User => match self.focus {
                0 => Some(&mut self.username),
                1 => Some(&mut self.password),
                2 => Some(&mut self.password_confirm),
                3 => Some(&mut self.ssh_key_input),
                _ => None,
            },
            Step::Modules if self.focus == 2 => Some(&mut self.extra_tcp_ports),
            _ => None,
        }
    }

    pub fn build_install_config(&self) -> anyhow::Result<InstallConfig> {
        let storage = match self.storage_mode {
            StorageModeIdx::EntireDisk => StorageLayout::EntireDisk,
            StorageModeIdx::Lvm => StorageLayout::Lvm {
                vg_name: "monknux-vg".to_string(),
                volumes: self.partitions.clone(),
            },
            StorageModeIdx::LuksLvm => StorageLayout::LuksLvm {
                passphrase: self.luks_passphrase.clone(),
                vg_name: "monknux-vg".to_string(),
                volumes: self.partitions.clone(),
            },
            StorageModeIdx::ServerMulti => StorageLayout::ServerMulti {
                partitions: self.partitions.clone(),
            },
            StorageModeIdx::Raid1 => StorageLayout::Raid1 {
                secondary_disk: self.secondary_disk_path(),
            },
            StorageModeIdx::Manual => StorageLayout::Manual {
                partitions: self.partitions.clone(),
            },
        };

        let network = if self.static_net {
            NetworkConfig::Static {
                interface: self.iface.trim().to_string(),
                address: self.address.trim().to_string(),
                gateway: self.gateway.trim().to_string(),
                dns: self
                    .dns
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect(),
                search_domain: if self.search_domain.trim().is_empty() {
                    None
                } else {
                    Some(self.search_domain.trim().to_string())
                },
            }
        } else {
            NetworkConfig::Dhcp {
                interface: self.nics.get(self.nic_idx).map(|n| n.name.clone()),
            }
        };

        let mut ssh_keys = Vec::new();
        let trimmed_key = self.ssh_key_input.trim();
        if !trimmed_key.is_empty() {
            let p = Path::new(trimmed_key);
            if p.exists() && p.is_file() {
                let content = fs::read_to_string(p)?;
                for line in content.lines() {
                    let l = line.trim();
                    if !l.is_empty() && !l.starts_with('#') {
                        ssh_keys.push(l.to_string());
                    }
                }
            } else if trimmed_key
                .split(',')
                .all(|part| monknux_core::ssh_keys::parse_github_key_ref(part).is_some())
            {
                for part in trimmed_key.split(',') {
                    let entry = part.trim();
                    if !entry.is_empty() {
                        ssh_keys.push(entry.to_string());
                    }
                }
            } else {
                ssh_keys.push(trimmed_key.to_string());
            }
        }

        let extra_ports = parse_extra_ports(&self.extra_tcp_ports)?;

        let cfg = InstallConfig {
            schema_version: Some(monknux_core::SCHEMA_VERSION_V1),
            language: self.language(),
            locality: self.locality(),
            keyboard: self.keyboard(),
            debian_mirror: self.debian_mirror.trim().to_string(),
            enable_nonfree: self.enable_nonfree,
            disk: self.selected_disk_path(),
            filesystem: self.filesystem,
            btrfs: self.btrfs.clone(),
            storage,
            separate_var: false,
            var_size_gb: None,
            swap: self.swap,
            kernel: self.kernel,
            hostname: self.hostname.trim().to_string(),
            timezone: self.timezone.trim().to_string(),
            network,
            user: monknux_core::config::UserConfig {
                username: self.username.trim().to_string(),
                password: if self.password.is_empty() {
                    None
                } else {
                    Some(self.password.clone())
                },
                password_hash: None,
                ssh_authorized_keys: ssh_keys,
                disable_password_ssh: self.disable_password_ssh,
                sudo_nopasswd: self.sudo_nopasswd,
            },
            modules: monknux_core::config::ModuleSelection {
                firewall: self.enable_fwbull,
                fwbull_profile: self.fwbull_profile(),
                fwbull_extra_tcp_ports: extra_ports,
                container_runtime: self.container_runtime,
            },
        };
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate_current_step(&mut self) -> bool {
        let s = tr(self.language());
        self.error_msg = None;

        match self.step {
            Step::Locality => {
                if !self.debian_mirror.starts_with("http://")
                    && !self.debian_mirror.starts_with("https://")
                {
                    self.error_msg =
                        Some("Debian mirror must start with http:// or https://".to_string());
                    return false;
                }
            }
            Step::Network => {
                if self.hostname.trim().is_empty()
                    || !self
                        .hostname
                        .trim()
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-')
                {
                    self.error_msg =
                        Some("Invalid hostname (use letters, digits, and hyphen).".to_string());
                    return false;
                }
                if self.static_net {
                    let mut dummy = InstallConfig::default();
                    dummy.user.password = Some("ok".to_string());
                    dummy.network = NetworkConfig::Static {
                        interface: self.iface.trim().to_string(),
                        address: self.address.trim().to_string(),
                        gateway: self.gateway.trim().to_string(),
                        dns: vec![],
                        search_domain: None,
                    };
                    if let Err(e) = dummy.validate() {
                        self.error_msg = Some(format!("{}", e));
                        return false;
                    }
                }
            }
            Step::Storage => {
                if self.has_partition_editor()
                    && let Err(e) = validate_partition_specs(&self.partitions)
                {
                    self.error_msg = Some(format!("{}", e));
                    return false;
                }
                if self.storage_mode == StorageModeIdx::LuksLvm
                    && (self.luks_passphrase.len() < 4 || self.luks_passphrase != self.luks_confirm)
                {
                    self.error_msg = Some(s.err_luks_mismatch.to_string());
                    return false;
                }
                if self.storage_mode == StorageModeIdx::Raid1
                    && self.selected_disk_path() == self.secondary_disk_path()
                {
                    self.error_msg =
                        Some("RAID 1 requires two different physical disks.".to_string());
                    return false;
                }
            }
            Step::User => {
                if self.password != self.password_confirm {
                    self.error_msg = Some(s.err_pass_mismatch.to_string());
                    return false;
                }
                if self.password.is_empty() && self.ssh_key_input.trim().is_empty() {
                    self.error_msg = Some(s.err_no_auth.to_string());
                    return false;
                }
                let trimmed_key = self.ssh_key_input.trim();
                if !trimmed_key.is_empty() && !Path::new(trimmed_key).is_file() {
                    let entries: Vec<&str> = if trimmed_key
                        .split(',')
                        .all(|part| monknux_core::ssh_keys::parse_github_key_ref(part).is_some())
                    {
                        trimmed_key.split(',').map(str::trim).collect()
                    } else {
                        vec![trimmed_key]
                    };
                    for entry in entries {
                        if let Err(e) = monknux_core::ssh_keys::validate_ssh_key_entry(entry) {
                            self.error_msg = Some(format!("{}", e));
                            return false;
                        }
                    }
                }
            }
            Step::Modules => {
                if let Err(e) = parse_extra_ports(&self.extra_tcp_ports) {
                    self.error_msg = Some(format!("{}", e));
                    return false;
                }
            }
            Step::Review => {
                if let Err(e) = self.build_install_config() {
                    self.error_msg = Some(format!("{}", e));
                    return false;
                }
            }
            _ => {}
        }
        true
    }

    pub fn go_next(&mut self) {
        if !self.validate_current_step() {
            return;
        }
        if self.step == Step::Language {
            self.apply_language_defaults();
        }
        if self.step == Step::Keyboard {
            apply_live_keymap(self.keyboard());
        }
        if self.step == Step::Review {
            self.show_confirm_modal = true;
            self.modal_focus_confirm = false;
            return;
        }
        let next_idx = self.step.index() + 1;
        if let Some(next_step) = Step::from_sidebar_idx(next_idx) {
            self.step = next_step;
            self.max_reached_step = self.max_reached_step.max(next_idx);
            self.focus = 0;
            self.error_msg = None;
        }
    }

    pub fn go_back(&mut self) {
        if self.step.index() > 0
            && self.step.index() <= 7
            && let Some(prev) = Step::from_sidebar_idx(self.step.index() - 1)
        {
            self.step = prev;
            self.focus = 0;
            self.error_msg = None;
        }
    }

    pub fn focus_next(&mut self) {
        let cnt = self.focus_count();
        if cnt > 0 {
            self.focus = (self.focus + 1) % cnt;
        }
    }

    pub fn focus_prev(&mut self) {
        let cnt = self.focus_count();
        if cnt > 0 {
            self.focus = if self.focus == 0 {
                cnt - 1
            } else {
                self.focus - 1
            };
        }
    }
}
