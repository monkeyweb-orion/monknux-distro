mod app;
mod i18n;
mod ui;

use anyhow::Result;
use app::{App, Step, StorageModeIdx};
use clap::Parser;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers,
    MouseButton, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use monknux_core::config::{
    ContainerRuntime, Filesystem, InstallConfig, KernelProfile, KeyboardLayout, Language, Locality,
    StorageLayout, SwapMode, default_lvm_volumes,
};
use monknux_core::firewall::FwbullProfile;
use monknux_core::install_engine::{apply_live_keymap, btrfs_subvolume_plan, execute_install};
use monknux_core::ssh_keys::parse_github_key_ref;
use ratatui::layout::Rect;
use ratatui::prelude::*;
use serde::Serialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser)]
#[command(
    name = "monknux-install",
    version,
    about = "Monknux OS 100% Offline Server Installer (Debian-Style Partitioning + Subiquity TUI)"
)]
struct Cli {
    /// Run unattended installation using an install.yaml file
    #[arg(long)]
    config: Option<PathBuf>,

    /// Validate an install.yaml manifest without root privileges or disk changes (for CI/GitOps)
    #[arg(long, value_name = "INSTALL_YAML")]
    validate: Option<PathBuf>,

    /// Output machine-readable JSON (used with --validate)
    #[arg(long)]
    json: bool,

    /// Check /proc/cmdline for monknux.config=<path> and run unattended if present
    #[arg(long)]
    auto_cmdline: bool,

    /// Print an example install.yaml to stdout and exit
    #[arg(long)]
    example_config: bool,

    /// Automatically reboot after a successful unattended installation
    #[arg(long)]
    reboot: bool,
}

#[derive(Debug, Serialize)]
struct ValidationSummary {
    schema_version: u32,
    valid: bool,
    file: String,
    monknux_version: String,
    hostname: String,
    disk: String,
    storage_layout: String,
    filesystem: String,
    btrfs_compress: Option<String>,
    btrfs_subvolumes_enabled: Option<bool>,
    btrfs_subvolumes: Vec<String>,
    username: String,
    auth_methods: Vec<String>,
    github_ssh_users: Vec<String>,
    firewall: bool,
    fwbull_profile: String,
    container_runtime: String,
}

fn summarize_validated_config(cfg_path: &Path, cfg: &InstallConfig) -> ValidationSummary {
    let (root_fs, explicit_non_root): (Filesystem, Vec<&str>) = match &cfg.storage {
        StorageLayout::EntireDisk | StorageLayout::Raid1 { .. } => {
            if matches!(cfg.storage, StorageLayout::EntireDisk) && cfg.separate_var {
                (cfg.filesystem, vec!["/var"])
            } else {
                (cfg.filesystem, vec![])
            }
        }
        StorageLayout::Lvm { volumes, .. }
        | StorageLayout::LuksLvm { volumes, .. }
        | StorageLayout::ServerMulti {
            partitions: volumes,
        }
        | StorageLayout::Manual {
            partitions: volumes,
        } => {
            let root = volumes
                .iter()
                .find(|p| p.mountpoint == "/")
                .map(|p| p.filesystem)
                .unwrap_or(cfg.filesystem);
            let non_root = volumes
                .iter()
                .filter(|p| p.mountpoint != "/" && !p.is_swap())
                .map(|p| p.mountpoint.as_str())
                .collect();
            (root, non_root)
        }
    };

    let (btrfs_compress, btrfs_subvolumes_enabled, btrfs_subvolumes) =
        if root_fs == Filesystem::Btrfs {
            let subvols = btrfs_subvolume_plan(&cfg.btrfs, &explicit_non_root)
                .into_iter()
                .map(|sv| format!("{} ({})", sv.name, sv.mountpoint))
                .collect();
            (
                Some(cfg.btrfs.compress.clone()),
                Some(cfg.btrfs.subvolumes_enabled),
                subvols,
            )
        } else {
            (None, None, Vec::new())
        };

    let mut auth_methods = Vec::new();
    if !cfg.user.password.as_deref().unwrap_or("").is_empty() {
        auth_methods.push("password".to_string());
    }
    if !cfg.user.password_hash.as_deref().unwrap_or("").is_empty() {
        auth_methods.push("password_hash".to_string());
    }
    let mut static_keys = 0usize;
    let mut github_ssh_users = Vec::new();
    for entry in &cfg.user.ssh_authorized_keys {
        if let Some(gh_user) = parse_github_key_ref(entry) {
            github_ssh_users.push(gh_user.to_string());
        } else {
            static_keys += 1;
        }
    }
    if static_keys > 0 {
        auth_methods.push(format!("ssh_keys({})", static_keys));
    }
    if !github_ssh_users.is_empty() {
        auth_methods.push(format!("github_keys({})", github_ssh_users.join(",")));
    }

    let container_runtime = match cfg.modules.container_runtime {
        ContainerRuntime::None => "none",
        ContainerRuntime::Docker => "docker",
        ContainerRuntime::Podman => "podman",
    };

    ValidationSummary {
        schema_version: monknux_core::SCHEMA_VERSION_V1,
        valid: true,
        file: cfg_path.display().to_string(),
        monknux_version: monknux_core::MONKNUX_VERSION.to_string(),
        hostname: cfg.hostname.clone(),
        disk: cfg.disk.clone(),
        storage_layout: cfg.storage.kind_name().to_string(),
        filesystem: root_fs.as_str().to_string(),
        btrfs_compress,
        btrfs_subvolumes_enabled,
        btrfs_subvolumes,
        username: cfg.user.username.clone(),
        auth_methods,
        github_ssh_users,
        firewall: cfg.modules.firewall,
        fwbull_profile: cfg.modules.fwbull_profile.as_str().to_string(),
        container_runtime: container_runtime.to_string(),
    }
}

fn run_validate(cfg_path: &Path, json_output: bool) -> Result<()> {
    let cfg = InstallConfig::load_yaml(cfg_path)?;
    let summary = summarize_validated_config(cfg_path, &cfg);
    if json_output {
        println!("{}", serde_json::to_string_pretty(&summary)?);
    } else {
        println!(
            "OK: {} is a valid Monknux OS {} install manifest.",
            summary.file, summary.monknux_version
        );
        println!("  Hostname:   {}", summary.hostname);
        println!(
            "  Storage:    {} ({}, {})",
            summary.disk, summary.storage_layout, summary.filesystem
        );
        if let Some(comp) = &summary.btrfs_compress {
            if !summary.btrfs_subvolumes.is_empty() {
                println!(
                    "  Btrfs:      {} [compress={}]",
                    summary.btrfs_subvolumes.join(", "),
                    comp
                );
            } else {
                println!(
                    "  Btrfs:      flat (subvolumes disabled) [compress={}]",
                    comp
                );
            }
        }
        println!(
            "  User:       {} (auth: {})",
            summary.username,
            summary.auth_methods.join(", ")
        );
        println!(
            "  Firewall:   {}",
            if summary.firewall {
                format!("fwbull ({})", summary.fwbull_profile)
            } else {
                "disabled".to_string()
            }
        );
        println!("  Containers: {}", summary.container_runtime);
    }
    Ok(())
}

fn rect_contains(r: Rect, x: u16, y: u16) -> bool {
    x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height
}

fn run_unattended(cfg_path: &PathBuf, reboot: bool) -> Result<()> {
    monknux_core::require_root("monknux-install")?;
    println!(
        "==> Monknux OS {} Unattended Installer (config: {})",
        monknux_core::MONKNUX_VERSION,
        cfg_path.display()
    );
    let cfg = InstallConfig::load_yaml(cfg_path)?;
    execute_install(&cfg, |pct, msg| {
        println!("[{:3}%] {}", pct, msg);
    })?;
    println!("==> Monknux OS unattended installation finished successfully.");
    if reboot {
        let _ = Command::new("reboot").status();
    }
    Ok(())
}

fn find_cmdline_config() -> Option<PathBuf> {
    let cmdline = fs::read_to_string("/proc/cmdline").ok()?;
    for tok in cmdline.split_whitespace() {
        if let Some(val) = tok.strip_prefix("monknux.config=") {
            return Some(PathBuf::from(val));
        }
    }
    None
}

fn step_delta(cur: usize, len: usize, forward: bool) -> usize {
    if len == 0 {
        0
    } else if forward {
        (cur + 1) % len
    } else if cur == 0 {
        len - 1
    } else {
        cur - 1
    }
}

fn handle_cycle_or_toggle(app: &mut App, forward: bool) {
    match app.step {
        Step::Language if app.focus == 0 => {
            app.lang_idx = step_delta(app.lang_idx, Language::all().len(), forward);
        }
        Step::Locality => match app.focus {
            0 => {
                app.locality_idx = step_delta(app.locality_idx, Locality::all().len(), forward);
                app.apply_locality_defaults();
            }
            1 => {
                let tzs = app.locality().timezones();
                app.tz_idx = step_delta(app.tz_idx, tzs.len(), forward);
                app.timezone = tzs[app.tz_idx].to_string();
            }
            2 => {
                let mirrors = app.locality().debian_mirrors();
                app.mirror_idx = step_delta(app.mirror_idx, mirrors.len(), forward);
                app.debian_mirror = mirrors[app.mirror_idx].to_string();
            }
            3 => {
                app.enable_nonfree = !app.enable_nonfree;
            }
            _ => {}
        },
        Step::Keyboard if app.focus == 0 => {
            app.kbd_idx = step_delta(app.kbd_idx, KeyboardLayout::all().len(), forward);
            apply_live_keymap(app.keyboard());
        }
        Step::Network => match app.focus {
            0 if !app.nics.is_empty() => {
                app.nic_idx = step_delta(app.nic_idx, app.nics.len(), forward);
                app.iface = app.nics[app.nic_idx].name.clone();
            }
            1 => app.static_net = !app.static_net,
            _ => {}
        },
        Step::Storage => {
            let (fs_f, sw_f, kn_f) = match app.storage_mode {
                StorageModeIdx::EntireDisk => (2, 3, 4),
                StorageModeIdx::LuksLvm => (5, 6, 7),
                _ => (3, 4, 5),
            };
            if app.focus == 0 && !app.disks.is_empty() {
                app.disk_idx = step_delta(app.disk_idx, app.disks.len(), forward);
            } else if app.focus == 1 {
                let next_m = step_delta(app.storage_mode as usize, 6, forward);
                app.switch_storage_mode(StorageModeIdx::from_usize(next_m));
            } else if app.focus == 2 && app.has_partition_editor() && !app.partitions.is_empty() {
                app.part_idx = step_delta(app.part_idx, app.partitions.len(), forward);
            } else if app.focus == 2
                && app.storage_mode == StorageModeIdx::Raid1
                && !app.disks.is_empty()
            {
                app.raid_disk2_idx = step_delta(app.raid_disk2_idx, app.disks.len(), forward);
            } else if app.focus == fs_f {
                app.filesystem = app.filesystem.next();
            } else if app.focus == sw_f {
                app.swap = match app.swap {
                    SwapMode::Zram => SwapMode::SwapFile { size_mb: 1024 },
                    SwapMode::SwapFile { .. } => SwapMode::None,
                    SwapMode::None => SwapMode::Zram,
                };
            } else if app.focus == kn_f {
                app.kernel = match app.kernel {
                    KernelProfile::Standard => KernelProfile::Cloud,
                    KernelProfile::Cloud => KernelProfile::Standard,
                };
            }
        }
        Step::User if app.focus == 4 => {
            app.disable_password_ssh = !app.disable_password_ssh;
        }
        Step::User if app.focus == 5 => {
            app.sudo_nopasswd = !app.sudo_nopasswd;
        }
        Step::Modules => match app.focus {
            0 => app.enable_fwbull = !app.enable_fwbull,
            1 => {
                app.fwbull_profile_idx =
                    step_delta(app.fwbull_profile_idx, FwbullProfile::all().len(), forward);
            }
            3 => {
                app.container_runtime = match app.container_runtime {
                    ContainerRuntime::None => ContainerRuntime::Docker,
                    ContainerRuntime::Docker => ContainerRuntime::Podman,
                    ContainerRuntime::Podman => ContainerRuntime::None,
                };
                if app.container_runtime != ContainerRuntime::None {
                    app.fwbull_profile_idx = 2;
                }
            }
            _ => {}
        },
        _ => {}
    }
}

fn save_yaml_action(app: &mut App) {
    match app
        .build_install_config()
        .and_then(|c| c.save_yaml("/tmp/install.yaml"))
    {
        Ok(_) => app.status_msg = "Saved /tmp/install.yaml".to_string(),
        Err(e) => app.error_msg = Some(format!("{}", e)),
    }
}

fn run_tui() -> Result<()> {
    monknux_core::require_root("monknux-install")?;
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, &mut app))?;

        if app.step == Step::Installing {
            match app.build_install_config() {
                Ok(cfg) => {
                    let res = execute_install(&cfg, |pct, msg| {
                        app.progress_pct = pct;
                        app.progress_msg = msg.to_string();
                        app.install_logs.push(format!("[{:3}%] {}", pct, msg));
                        let _ = terminal.draw(|f| ui::draw(f, &mut app));
                    });
                    if let Err(e) = res {
                        app.install_err = Some(format!("{:#}", e));
                    }
                }
                Err(e) => {
                    app.install_err = Some(format!("{:#}", e));
                }
            }
            app.step = Step::Done;
            continue;
        }

        match event::read()? {
            Event::Mouse(mouse) if mouse.kind == MouseEventKind::Down(MouseButton::Left) => {
                let (x, y) = (mouse.column, mouse.row);
                if app.part_modal.is_some() || app.btrfs_modal.is_some() {
                    continue;
                }
                if app.show_confirm_modal {
                    if let Some(r) = app.clicks.modal_cancel
                        && rect_contains(r, x, y)
                    {
                        app.show_confirm_modal = false;
                        continue;
                    }
                    if let Some(r) = app.clicks.modal_confirm
                        && rect_contains(r, x, y)
                    {
                        app.show_confirm_modal = false;
                        app.step = Step::Installing;
                        continue;
                    }
                    continue;
                }

                if app.step != Step::Done && app.step != Step::Installing {
                    for (r, idx) in &app.clicks.sidebar_steps {
                        if rect_contains(*r, x, y) && *idx <= app.max_reached_step {
                            if let Some(target_step) = Step::from_sidebar_idx(*idx) {
                                app.step = target_step;
                                app.focus = 0;
                                app.error_msg = None;
                            }
                            break;
                        }
                    }
                    if let Some(r) = app.clicks.btn_back
                        && rect_contains(r, x, y)
                    {
                        app.go_back();
                        continue;
                    }
                    if let Some(r) = app.clicks.btn_extra
                        && rect_contains(r, x, y)
                    {
                        save_yaml_action(&mut app);
                        continue;
                    }
                    if let Some(r) = app.clicks.btn_next
                        && rect_contains(r, x, y)
                    {
                        app.go_next();
                        continue;
                    }
                }
            }
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                app.status_msg.clear();

                if key.modifiers.contains(KeyModifiers::CONTROL)
                    && matches!(key.code, KeyCode::Char('q') | KeyCode::Char('c'))
                {
                    app.should_quit = true;
                    continue;
                }

                if app.step == Step::Done {
                    match key.code {
                        KeyCode::Char('r') if app.install_err.is_none() => {
                            app.should_reboot = true;
                            app.should_quit = true;
                        }
                        KeyCode::Char('q') => app.should_quit = true,
                        _ => {}
                    }
                    continue;
                }

                if let Some(bm) = app.btrfs_modal.as_mut() {
                    match key.code {
                        KeyCode::Esc => {
                            app.btrfs_modal = None;
                        }
                        KeyCode::Tab | KeyCode::Down => {
                            bm.field = (bm.field + 1) % 3;
                        }
                        KeyCode::BackTab | KeyCode::Up => {
                            bm.field = if bm.field == 0 { 2 } else { bm.field - 1 };
                        }
                        KeyCode::Char(' ') if bm.field == 0 => {
                            bm.subvolumes_enabled = !bm.subvolumes_enabled;
                        }
                        KeyCode::Char(' ') if bm.field == 1 => {
                            const PRESETS: &[&str] =
                                &["zstd:3", "zstd:1", "zstd:6", "lzo", "zlib", "none"];
                            let cur = PRESETS.iter().position(|p| *p == bm.compress.trim());
                            let next = cur.map(|i| (i + 1) % PRESETS.len()).unwrap_or(0);
                            bm.compress = PRESETS[next].to_string();
                        }
                        KeyCode::Backspace => match bm.field {
                            1 => {
                                bm.compress.pop();
                            }
                            2 => {
                                bm.subvolumes_spec.pop();
                            }
                            _ => {}
                        },
                        KeyCode::Char(c) => match bm.field {
                            1 => bm.compress.push(c),
                            2 => bm.subvolumes_spec.push(c),
                            _ => {}
                        },
                        KeyCode::Enter => {
                            app.save_btrfs_modal();
                        }
                        _ => {}
                    }
                    continue;
                }

                if let Some(m) = app.part_modal.as_mut() {
                    match key.code {
                        KeyCode::Esc => {
                            app.part_modal = None;
                        }
                        KeyCode::Tab | KeyCode::Down => {
                            m.field = (m.field + 1) % 4;
                        }
                        KeyCode::BackTab | KeyCode::Up => {
                            m.field = if m.field == 0 { 3 } else { m.field - 1 };
                        }
                        KeyCode::Char(' ') if m.field == 2 => {
                            m.filesystem = m.filesystem.next();
                        }
                        KeyCode::Backspace => match m.field {
                            0 => {
                                m.mountpoint.pop();
                            }
                            1 => {
                                m.size_gb.pop();
                            }
                            3 => {
                                m.extra_opts.pop();
                            }
                            _ => {}
                        },
                        KeyCode::Char(c) => match m.field {
                            0 => m.mountpoint.push(c),
                            1 if c.is_ascii_digit() => m.size_gb.push(c),
                            3 => m.extra_opts.push(c),
                            _ => {}
                        },
                        KeyCode::Enter => {
                            app.save_partition_modal();
                        }
                        _ => {}
                    }
                    continue;
                }

                if app.show_confirm_modal {
                    match key.code {
                        KeyCode::Left | KeyCode::Right | KeyCode::Tab | KeyCode::BackTab => {
                            app.modal_focus_confirm = !app.modal_focus_confirm;
                        }
                        KeyCode::Esc => app.show_confirm_modal = false,
                        KeyCode::Enter => {
                            if app.modal_focus_confirm {
                                app.show_confirm_modal = false;
                                app.step = Step::Installing;
                            } else {
                                app.show_confirm_modal = false;
                            }
                        }
                        _ => {}
                    }
                    continue;
                }

                if app.step == Step::Storage
                    && app.active_text_field_mut().is_none()
                    && app.effective_root_filesystem() == Filesystem::Btrfs
                    && matches!(key.code, KeyCode::Char('b'))
                {
                    app.open_btrfs_modal();
                    continue;
                }

                if app.step == Step::Storage && app.focus == 2 && app.has_partition_editor() {
                    match key.code {
                        KeyCode::Char('a') => {
                            app.open_add_partition_modal();
                            continue;
                        }
                        KeyCode::Char('e') | KeyCode::Enter => {
                            app.open_edit_partition_modal();
                            continue;
                        }
                        KeyCode::Char('d') | KeyCode::Delete => {
                            app.delete_selected_partition();
                            continue;
                        }
                        _ => {}
                    }
                }

                match key.code {
                    KeyCode::Tab => app.focus_next(),
                    KeyCode::BackTab => app.focus_prev(),
                    KeyCode::F(2) => app.go_back(),
                    KeyCode::F(10) => app.go_next(),
                    KeyCode::Esc => app.go_back(),
                    KeyCode::Up => {
                        if app.active_text_field_mut().is_none()
                            && !app.is_back_focused()
                            && !app.is_next_focused()
                        {
                            handle_cycle_or_toggle(&mut app, false);
                        } else {
                            app.focus_prev();
                        }
                    }
                    KeyCode::Down => {
                        if app.active_text_field_mut().is_none()
                            && !app.is_back_focused()
                            && !app.is_next_focused()
                        {
                            handle_cycle_or_toggle(&mut app, true);
                        } else {
                            app.focus_next();
                        }
                    }
                    KeyCode::Left => {
                        if app.active_text_field_mut().is_none() {
                            if app.is_next_focused() || app.is_save_yaml_focused() {
                                app.focus_prev();
                            } else {
                                handle_cycle_or_toggle(&mut app, false);
                            }
                        }
                    }
                    KeyCode::Right => {
                        if app.active_text_field_mut().is_none() {
                            if app.is_back_focused() || app.is_save_yaml_focused() {
                                app.focus_next();
                            } else {
                                handle_cycle_or_toggle(&mut app, true);
                            }
                        }
                    }
                    KeyCode::Char(' ') => {
                        if app.step == Step::Locality && (app.focus == 1 || app.focus == 2) {
                            handle_cycle_or_toggle(&mut app, true);
                        } else if let Some(s) = app.active_text_field_mut() {
                            s.push(' ');
                        } else if app.is_back_focused() {
                            app.go_back();
                        } else if app.is_next_focused() {
                            app.go_next();
                        } else if app.is_save_yaml_focused() {
                            save_yaml_action(&mut app);
                        } else {
                            handle_cycle_or_toggle(&mut app, true);
                        }
                    }
                    KeyCode::Backspace => {
                        if let Some(s) = app.active_text_field_mut() {
                            s.pop();
                        }
                    }
                    KeyCode::Char(c) => {
                        if let Some(s) = app.active_text_field_mut() {
                            s.push(c);
                        }
                    }
                    KeyCode::Enter => {
                        if app.is_back_focused() {
                            app.go_back();
                        } else if app.is_save_yaml_focused() {
                            save_yaml_action(&mut app);
                        } else if app.is_next_focused() || app.step == Step::Language {
                            app.go_next();
                        } else {
                            app.focus_next();
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if app.should_reboot {
        let _ = Command::new("reboot").status();
    }
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.example_config {
        let mut example = InstallConfig::default();
        example.user.password = Some("changeme".to_string());
        example.storage = StorageLayout::Lvm {
            vg_name: "monknux-vg".to_string(),
            volumes: default_lvm_volumes(Filesystem::Ext4),
        };
        example.modules.container_runtime = ContainerRuntime::Docker;
        example.modules.fwbull_profile = FwbullProfile::Containers;
        example.modules.fwbull_extra_tcp_ports = vec![8080];
        println!("{}", serde_yaml::to_string(&example)?);
        return Ok(());
    }

    if let Some(validate_path) = cli.validate {
        return run_validate(&validate_path, cli.json);
    }

    if let Some(cfg_path) = cli.config {
        return run_unattended(&cfg_path, cli.reboot);
    }

    if cli.auto_cmdline
        && let Some(cfg_path) = find_cmdline_config()
    {
        return run_unattended(&cfg_path, true);
    }

    run_tui()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_delta_wraps_cleanly() {
        assert_eq!(step_delta(0, 0, true), 0);
        assert_eq!(step_delta(0, 4, true), 1);
        assert_eq!(step_delta(3, 4, true), 0);
        assert_eq!(step_delta(0, 4, false), 3);
        assert_eq!(step_delta(2, 4, false), 1);
    }

    #[test]
    fn rect_contains_checks_exclusive_upper_bounds() {
        let r = Rect::new(10, 5, 4, 2);
        assert!(rect_contains(r, 10, 5));
        assert!(rect_contains(r, 13, 6));
        assert!(!rect_contains(r, 14, 5));
        assert!(!rect_contains(r, 10, 7));
    }

    #[test]
    fn cli_parses_unattended_and_example_flags() {
        let cli = Cli::try_parse_from([
            "monknux-install",
            "--config",
            "/tmp/install.yaml",
            "--reboot",
        ])
        .unwrap();
        assert_eq!(cli.config, Some(PathBuf::from("/tmp/install.yaml")));
        assert!(cli.reboot);
        assert!(!cli.example_config);

        let ex = Cli::try_parse_from(["monknux-install", "--example-config"]).unwrap();
        assert!(ex.example_config);

        let val = Cli::try_parse_from([
            "monknux-install",
            "--validate",
            "/tmp/install.yaml",
            "--json",
        ])
        .unwrap();
        assert_eq!(val.validate, Some(PathBuf::from("/tmp/install.yaml")));
        assert!(val.json);
    }

    #[test]
    fn rootless_validate_checks_schema_and_redacts_secrets() {
        let path =
            std::env::temp_dir().join(format!("monknux-validate-test-{}.yaml", std::process::id()));
        let mut cfg = InstallConfig {
            filesystem: Filesystem::Btrfs,
            ..InstallConfig::default()
        };
        cfg.user.password = Some("SuperSecretPass123!".to_string());
        cfg.user.ssh_authorized_keys = vec!["gh:octocat".to_string()];
        cfg.save_yaml(&path).unwrap();

        let loaded = InstallConfig::load_yaml(&path).unwrap();
        let summary = summarize_validated_config(&path, &loaded);
        assert!(summary.valid);
        assert_eq!(summary.filesystem, "btrfs");
        assert_eq!(
            summary.btrfs_subvolumes,
            vec![
                "@ (/)",
                "@home (/home)",
                "@var-log (/var/log)",
                "@var-cache (/var/cache)",
                "@var-lib-docker (/var/lib/docker)",
                "@snapshots (/.snapshots)"
            ]
        );
        assert_eq!(summary.github_ssh_users, vec!["octocat"]);
        let json = serde_json::to_string(&summary).unwrap();
        assert!(!json.contains("SuperSecretPass123!"));

        // Unknown YAML fields must be rejected for GitOps safety
        let mut bad_yaml = fs::read_to_string(&path).unwrap();
        bad_yaml.push_str("\nunknown_typo_field: true\n");
        fs::write(&path, bad_yaml).unwrap();
        assert!(InstallConfig::load_yaml(&path).is_err());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn example_config_and_advanced_layouts_validate_cleanly() {
        let dir = std::env::temp_dir().join(format!("monknux-install-val-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        // 1. Default --example-config must be rejected without credentials (no hardcoded default password),
        //    and must validate cleanly as soon as an SSH key or password is provided.
        let example_path = dir.join("example.yaml");
        let default_cfg = InstallConfig::default();
        fs::write(&example_path, serde_yaml::to_string(&default_cfg).unwrap()).unwrap();
        assert!(InstallConfig::load_yaml(&example_path).is_err());

        let mut ready_cfg = default_cfg;
        ready_cfg.user.ssh_authorized_keys =
            vec!["ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMockKeyForUnitTestOnly admin@test".into()];
        fs::write(&example_path, serde_yaml::to_string(&ready_cfg).unwrap()).unwrap();
        let loaded = InstallConfig::load_yaml(&example_path).unwrap();
        let summary = summarize_validated_config(&example_path, &loaded);
        assert!(summary.valid);
        assert_eq!(summary.storage_layout, "entire-disk");

        // 2. LUKS2 + LVM + Btrfs flat + sudo_nopasswd manifest validates and redacts secrets
        let luks_path = dir.join("luks-btrfs.yaml");
        let luks_yaml = r#"
hostname: edge-luks
disk: /dev/vda
filesystem: btrfs
btrfs:
  subvolumes_enabled: false
  compress: zstd:1
storage:
  layout: luks-lvm
  passphrase: TopSecretLuksPassphrase!
  vg_name: monknux-vg
  volumes:
    - mountpoint: /
      size_gb: 20
      filesystem: btrfs
user:
  username: ops
  password: OpsPassword123!
  sudo_nopasswd: true
  ssh_authorized_keys:
    - ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMockKeyForUnitTestOnly ops@test
modules:
  firewall: true
  fwbull_profile: containers
  container_runtime: docker
"#;
        fs::write(&luks_path, luks_yaml).unwrap();
        let luks_cfg = InstallConfig::load_yaml(&luks_path).unwrap();
        let luks_summary = summarize_validated_config(&luks_path, &luks_cfg);
        assert!(luks_summary.valid);
        assert_eq!(luks_summary.storage_layout, "luks-lvm");
        assert_eq!(luks_summary.btrfs_subvolumes_enabled, Some(false));
        assert_eq!(luks_summary.btrfs_compress.as_deref(), Some("zstd:1"));
        assert_eq!(luks_summary.container_runtime, "docker");
        let json = serde_json::to_string(&luks_summary).unwrap();
        assert!(!json.contains("TopSecretLuksPassphrase!"));
        assert!(!json.contains("OpsPassword123!"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn storage_mode_wraps_roundtrip() {
        assert_eq!(StorageModeIdx::from_usize(0), StorageModeIdx::EntireDisk);
        assert_eq!(StorageModeIdx::from_usize(2), StorageModeIdx::LuksLvm);
        assert_eq!(StorageModeIdx::from_usize(4), StorageModeIdx::Raid1);
        assert_eq!(StorageModeIdx::from_usize(6), StorageModeIdx::EntireDisk);
    }

    #[test]
    fn tui_renders_cleanly_on_compact_and_large_terminals() {
        use ratatui::backend::TestBackend;

        for (w, h) in [(80u16, 24u16), (120u16, 36u16)] {
            let backend = TestBackend::new(w, h);
            let mut terminal = Terminal::new(backend).unwrap();
            let mut app = App::new();
            terminal.draw(|f| ui::draw(f, &mut app)).unwrap();
            let buf = terminal.backend().buffer();
            let rendered: String = (0..h)
                .map(|y| (0..w).map(|x| buf[(x, y)].symbol()).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(rendered.contains("[MONKNUX]"));
            assert!(rendered.contains("English (United States)"));
        }
    }

    #[test]
    fn frozen_v1_validate_json_schema_matches_struct() {
        let schema_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../schemas/v1/monknux-install-validate.schema.json");
        let schema: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&schema_path).unwrap()).unwrap();
        let props = schema["properties"].as_object().unwrap();
        let required: Vec<&str> = schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();

        let mut cfg = InstallConfig::default();
        cfg.user.password = Some("secret123".to_string());
        let summary = summarize_validated_config(Path::new("/tmp/install.yaml"), &cfg);
        assert_eq!(summary.schema_version, monknux_core::SCHEMA_VERSION_V1);

        let serialized = serde_json::to_value(&summary).unwrap();
        let obj = serialized.as_object().unwrap();
        for key in obj.keys() {
            assert!(
                props.contains_key(key),
                "ValidationSummary field '{}' missing from schemas/v1/monknux-install-validate.schema.json",
                key
            );
        }
        for req in required {
            assert!(
                obj.contains_key(req),
                "required schema key '{}' missing from ValidationSummary JSON",
                req
            );
        }
    }
}
