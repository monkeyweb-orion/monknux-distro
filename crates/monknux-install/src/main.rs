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
use monknux_core::install_engine::{apply_live_keymap, execute_install};
use ratatui::layout::Rect;
use ratatui::prelude::*;
use std::fs;
use std::io;
use std::path::PathBuf;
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
                if app.part_modal.is_some() {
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
}
