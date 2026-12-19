use crate::app::{App, ClickRegions, Step, StorageModeIdx};
use crate::i18n::tr;
use monknux_core::config::{
    ContainerRuntime, Filesystem, KernelProfile, KeyboardLayout, Language, Locality, StorageLayout,
    SwapMode,
};
use monknux_core::firewall::FwbullProfile;
use monknux_core::install_engine::format_bytes_human;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Clear, Gauge, List, ListItem, Paragraph, Row, Table, Wrap};

fn field_block(title: &str, focused: bool) -> Block<'_> {
    let border_style = if focused {
        Style::default().fg(Color::Yellow).bold()
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let title_style = if focused {
        Style::default().fg(Color::Yellow).bold()
    } else {
        Style::default().fg(Color::White)
    };
    Block::default()
        .title(Span::styled(format!(" {} ", title), title_style))
        .borders(Borders::ALL)
        .border_style(border_style)
}

fn render_input(f: &mut Frame, area: Rect, label: &str, value: &str, focused: bool, masked: bool) {
    let display = if masked {
        "*".repeat(value.len())
    } else {
        value.to_string()
    };
    let text = if focused {
        format!("{}▌", display)
    } else {
        display
    };
    let p = Paragraph::new(text)
        .style(if focused {
            Style::default().fg(Color::White).bold()
        } else {
            Style::default().fg(Color::Gray)
        })
        .block(field_block(label, focused));
    f.render_widget(p, area);
}

fn render_buttons(f: &mut Frame, area: Rect, app: &mut App) {
    let s = tr(app.language());
    let has_back = app.step != Step::Language;

    let mut constraints = vec![Constraint::Min(1)];
    if has_back {
        constraints.push(Constraint::Length((s.btn_back.len() + 4) as u16));
        constraints.push(Constraint::Length(2));
    }
    if app.step == Step::Review {
        constraints.push(Constraint::Length((s.btn_save_yaml.len() + 4) as u16));
        constraints.push(Constraint::Length(2));
        constraints.push(Constraint::Length((s.btn_install.len() + 4) as u16));
    } else {
        constraints.push(Constraint::Length((s.btn_next.len() + 4) as u16));
    }

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(constraints)
        .split(area);

    let mut idx = 1;
    if has_back {
        let focused = app.is_back_focused();
        let style = if focused {
            Style::default().fg(Color::Black).bg(Color::Yellow).bold()
        } else {
            Style::default().fg(Color::White).bg(Color::DarkGray)
        };
        let btn = Paragraph::new(s.btn_back)
            .alignment(Alignment::Center)
            .style(style)
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(btn, cols[idx]);
        app.clicks.btn_back = Some(cols[idx]);
        idx += 2;
    } else {
        app.clicks.btn_back = None;
    }

    if app.step == Step::Review {
        let save_focused = app.is_save_yaml_focused();
        let save_style = if save_focused {
            Style::default().fg(Color::Black).bg(Color::Cyan).bold()
        } else {
            Style::default().fg(Color::Cyan)
        };
        let save_btn = Paragraph::new(s.btn_save_yaml)
            .alignment(Alignment::Center)
            .style(save_style)
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(save_btn, cols[idx]);
        app.clicks.btn_extra = Some(cols[idx]);
        idx += 2;

        let inst_focused = app.is_next_focused();
        let inst_style = if inst_focused {
            Style::default().fg(Color::Black).bg(Color::Green).bold()
        } else {
            Style::default().fg(Color::Green).bold()
        };
        let inst_btn = Paragraph::new(s.btn_install)
            .alignment(Alignment::Center)
            .style(inst_style)
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(inst_btn, cols[idx]);
        app.clicks.btn_next = Some(cols[idx]);
    } else {
        let next_focused = app.is_next_focused();
        let next_style = if next_focused {
            Style::default().fg(Color::Black).bg(Color::Green).bold()
        } else {
            Style::default().fg(Color::Green).bold()
        };
        let next_btn = Paragraph::new(s.btn_next)
            .alignment(Alignment::Center)
            .style(next_style)
            .block(Block::default().borders(Borders::ALL));
        f.render_widget(next_btn, cols[idx]);
        app.clicks.btn_next = Some(cols[idx]);
        app.clicks.btn_extra = None;
    }
}

pub fn draw(f: &mut Frame, app: &mut App) {
    app.clicks = ClickRegions::default();
    let s = tr(app.language());

    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(18),
            Constraint::Length(3),
        ])
        .split(f.area());

    let env_tag = if app.is_vm { "VM/KVM" } else { "Bare-Metal" };
    let header_line = Line::from(vec![
        Span::styled(
            " [MONKNUX] ",
            Style::default().fg(Color::Cyan).bg(Color::Black).bold(),
        ),
        Span::styled(
            format!(
                " {}   |   {} • {} vCPU • {} MiB RAM • {} ",
                s.app_title,
                env_tag,
                app.cpus,
                app.mem_mb,
                app.locality().code()
            ),
            Style::default().fg(Color::Black).bg(Color::Yellow).bold(),
        ),
    ]);
    let header = Paragraph::new(header_line)
        .style(Style::default().fg(Color::Black).bg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, root[0]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(27), Constraint::Min(50)])
        .split(root[1]);

    let sidebar = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(12), Constraint::Min(6)])
        .split(body[0]);
    let (steps_area, help_area) = (sidebar[0], sidebar[1]);

    let step_items: Vec<ListItem> = s
        .step_names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let cur = app.step.index();
            let (icon, style) = if cur == i {
                ("▶ ", Style::default().fg(Color::Yellow).bold())
            } else if i < cur || (cur > 7 && i <= 7) {
                ("✓ ", Style::default().fg(Color::Green))
            } else {
                ("○ ", Style::default().fg(Color::DarkGray))
            };
            ListItem::new(format!("{}{}", icon, name)).style(style)
        })
        .collect();
    let steps_list =
        List::new(step_items).block(Block::default().title(s.steps_title).borders(Borders::ALL));
    f.render_widget(steps_list, steps_area);

    for i in 0..8 {
        let row_rect = Rect {
            x: steps_area.x + 1,
            y: steps_area.y + 1 + i as u16,
            width: steps_area.width.saturating_sub(2),
            height: 1,
        };
        app.clicks.sidebar_steps.push((row_rect, i));
    }

    let help_text = match app.step {
        Step::Language => s.lang_help,
        Step::Locality => s.loc_help,
        Step::Keyboard => s.kbd_help,
        Step::Network => s.net_help,
        Step::Storage => s.disk_help,
        Step::User => s.user_help,
        Step::Modules => s.mod_help,
        Step::Review => s.rev_help,
        Step::Installing | Step::Done => "Monknux OS offline engine (Debian 13 Stable + fwbull).",
    };
    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::Cyan))
        .wrap(Wrap { trim: true })
        .block(Block::default().title(s.help_title).borders(Borders::ALL));
    f.render_widget(help, help_area);

    let has_err = app.error_msg.is_some();
    let main_constraints = if app.step == Step::Installing || app.step == Step::Done {
        vec![Constraint::Min(10)]
    } else if has_err {
        vec![
            Constraint::Min(10),
            Constraint::Length(3),
            Constraint::Length(3),
        ]
    } else {
        vec![Constraint::Min(10), Constraint::Length(3)]
    };

    let step_title = match app.step {
        Step::Language => format!(" {} ", s.lang_heading),
        Step::Locality => format!(" {} ", s.loc_heading),
        Step::Keyboard => format!(" {} ", s.kbd_heading),
        Step::Network => format!(" {} ", s.net_heading),
        Step::Storage => format!(" {} ", s.disk_heading),
        Step::User => format!(" {} ", s.user_heading),
        Step::Modules => format!(" {} ", s.mod_heading),
        Step::Review => format!(" {} ", s.rev_heading),
        Step::Installing => s.inst_title.to_string(),
        Step::Done => " Monknux OS ".to_string(),
    };
    let main_block = Block::default()
        .title(Span::styled(
            step_title,
            Style::default().fg(Color::Yellow).bold(),
        ))
        .borders(Borders::ALL);
    let inner_main = main_block.inner(body[1]);
    f.render_widget(main_block, body[1]);

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(main_constraints)
        .split(inner_main);

    match app.step {
        Step::Language => draw_language(f, main_chunks[0], app),
        Step::Locality => draw_locality(f, main_chunks[0], app),
        Step::Keyboard => draw_keyboard(f, main_chunks[0], app),
        Step::Network => draw_network(f, main_chunks[0], app),
        Step::Storage => draw_storage(f, main_chunks[0], app),
        Step::User => draw_user(f, main_chunks[0], app),
        Step::Modules => draw_modules(f, main_chunks[0], app),
        Step::Review => draw_review(f, main_chunks[0], app),
        Step::Installing => draw_installing(f, main_chunks[0], app),
        Step::Done => draw_done(f, main_chunks[0], app),
    }

    if app.step != Step::Installing && app.step != Step::Done {
        if let Some(err) = &app.error_msg {
            let err_box = Paragraph::new(format!(" ✗ {}", err))
                .style(Style::default().fg(Color::White).bg(Color::Red).bold())
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::Red)),
                );
            f.render_widget(err_box, main_chunks[1]);
            render_buttons(f, main_chunks[2], app);
        } else {
            render_buttons(f, main_chunks[1], app);
        }
    }

    let footer_str = if !app.status_msg.is_empty() {
        format!(" ✓ {}", app.status_msg)
    } else {
        s.footer_keys.to_string()
    };
    let footer = Paragraph::new(footer_str)
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(footer, root[2]);

    if app.part_modal.is_some() {
        draw_partition_modal(f, app);
    } else if app.btrfs_modal.is_some() {
        draw_btrfs_modal(f, app);
    } else if app.show_confirm_modal {
        draw_confirm_modal(f, app);
    }
}

fn draw_language(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(3), Constraint::Min(7)])
        .split(area);

    f.render_widget(
        Paragraph::new(s.lang_sub)
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: true }),
        rows[0],
    );

    let items: Vec<ListItem> = Language::all()
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let radio = if i == app.lang_idx { "(●) " } else { "( ) " };
            let style = if i == app.lang_idx {
                Style::default().fg(Color::Yellow).bold()
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(format!("  {}{}", radio, l.label())).style(style)
        })
        .collect();
    f.render_widget(
        List::new(items).block(field_block("Language / Idioma / Langue", app.focus == 0)),
        rows[1],
    );
}

fn draw_locality(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Min(7),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(area);

    let items: Vec<ListItem> = Locality::all()
        .iter()
        .enumerate()
        .map(|(i, loc)| {
            let radio = if i == app.locality_idx {
                "(●) "
            } else {
                "( ) "
            };
            let style = if i == app.locality_idx {
                Style::default().fg(Color::Yellow).bold()
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(format!(
                "  {}{:<24} [TZ: {}]",
                radio,
                loc.label(),
                loc.default_timezone()
            ))
            .style(style)
        })
        .collect();
    f.render_widget(
        List::new(items).block(field_block(s.loc_country, app.focus == 0)),
        rows[0],
    );

    render_input(
        f,
        rows[1],
        s.loc_timezone,
        &app.timezone,
        app.focus == 1,
        false,
    );
    render_input(
        f,
        rows[2],
        s.loc_mirror,
        &app.debian_mirror,
        app.focus == 2,
        false,
    );

    let cb = Paragraph::new(format!(
        "  [{}] {}",
        if app.enable_nonfree { "✓" } else { " " },
        s.loc_nonfree
    ))
    .style(if app.enable_nonfree {
        Style::default().fg(Color::Green).bold()
    } else {
        Style::default().fg(Color::Gray)
    })
    .block(field_block("Debian 13 Stable (trixie) APT", app.focus == 3));
    f.render_widget(cb, rows[3]);
}

fn draw_keyboard(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(9), Constraint::Length(3)])
        .split(area);

    let items: Vec<ListItem> = KeyboardLayout::all()
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let radio = if i == app.kbd_idx { "(●) " } else { "( ) " };
            let style = if i == app.kbd_idx {
                Style::default().fg(Color::Yellow).bold()
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(format!(
                "  {}{}  [keymap: {}]",
                radio,
                k.label(),
                k.console_keymap()
            ))
            .style(style)
        })
        .collect();
    f.render_widget(
        List::new(items).block(field_block(s.kbd_heading, app.focus == 0)),
        rows[0],
    );

    render_input(
        f,
        rows[1],
        s.kbd_test_label,
        &app.kbd_test,
        app.focus == 1,
        false,
    );
}

fn draw_network(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let constraints = if app.static_net {
        vec![
            Constraint::Length(5),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ]
    } else {
        vec![
            Constraint::Length(6),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(1),
        ]
    };

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(constraints)
        .split(area);

    let table_rows: Vec<Row> = if app.nics.is_empty() {
        vec![Row::new(vec![
            "(no NIC detected — offline mode)",
            "-",
            "-",
            "-",
        ])]
    } else {
        app.nics
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let mark = if i == app.nic_idx { "● " } else { "  " };
                let ip = if n.ipv4_addrs.is_empty() {
                    "-".to_string()
                } else {
                    n.ipv4_addrs.join(", ")
                };
                let style = if i == app.nic_idx {
                    Style::default().fg(Color::Yellow).bold()
                } else {
                    Style::default()
                };
                Row::new(vec![
                    format!("{}{}", mark, n.name),
                    n.state.clone(),
                    n.mac.clone(),
                    ip,
                ])
                .style(style)
            })
            .collect()
    };
    let nic_table = Table::new(
        table_rows,
        [
            Constraint::Length(14),
            Constraint::Length(9),
            Constraint::Length(19),
            Constraint::Min(16),
        ],
    )
    .header(
        Row::new(vec!["Interface", "State", "MAC", "IPv4"])
            .style(Style::default().fg(Color::Cyan).bold()),
    )
    .block(field_block(s.net_nics_label, app.focus == 0));
    f.render_widget(nic_table, rows[0]);

    let mode_text = format!(
        "  {} {}     {} {}",
        if !app.static_net { "(●)" } else { "( )" },
        s.net_dhcp,
        if app.static_net { "(●)" } else { "( )" },
        s.net_static
    );
    f.render_widget(
        Paragraph::new(mode_text).block(field_block(s.net_mode_label, app.focus == 1)),
        rows[1],
    );

    render_input(
        f,
        rows[2],
        s.net_hostname,
        &app.hostname,
        app.focus == 2,
        false,
    );

    if app.static_net {
        let r3 = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(35), Constraint::Percentage(65)])
            .split(rows[3]);
        render_input(f, r3[0], s.net_iface, &app.iface, app.focus == 3, false);
        render_input(f, r3[1], s.net_cidr, &app.address, app.focus == 4, false);

        let r4 = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
            .split(rows[4]);
        render_input(f, r4[0], s.net_gateway, &app.gateway, app.focus == 5, false);
        render_input(f, r4[1], s.net_dns, &app.dns, app.focus == 6, false);

        render_input(
            f,
            rows[5],
            s.net_domain,
            &app.search_domain,
            app.focus == 7,
            false,
        );
    }
}

fn draw_storage(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = match app.storage_mode {
        StorageModeIdx::EntireDisk => Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(8),
                Constraint::Length(3),
                Constraint::Min(4),
            ])
            .split(area),
        StorageModeIdx::Raid1 => Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(8),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(3),
            ])
            .split(area),
        StorageModeIdx::LuksLvm => Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(8),
                Constraint::Min(5),
                Constraint::Length(3),
                Constraint::Length(3),
            ])
            .split(area),
        _ => Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(4),
                Constraint::Length(8),
                Constraint::Min(5),
                Constraint::Length(3),
                Constraint::Length(4),
            ])
            .split(area),
    };

    let disk_rows: Vec<Row> = if app.disks.is_empty() {
        vec![Row::new(vec!["/dev/vda (fallback)", "-", "-", "-"])]
    } else {
        app.disks
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let mark = if i == app.disk_idx { "● " } else { "  " };
                let style = if i == app.disk_idx {
                    Style::default().fg(Color::Yellow).bold()
                } else {
                    Style::default()
                };
                Row::new(vec![
                    format!("{}{}", mark, d.path),
                    d.size.clone(),
                    d.transport.clone(),
                    d.model.clone(),
                ])
                .style(style)
            })
            .collect()
    };
    let disk_table = Table::new(
        disk_rows,
        [
            Constraint::Length(16),
            Constraint::Length(12),
            Constraint::Length(10),
            Constraint::Min(14),
        ],
    )
    .header(
        Row::new(vec!["Device", "Size", "Bus", "Model"])
            .style(Style::default().fg(Color::Cyan).bold()),
    )
    .block(field_block(s.disk_select, app.focus == 0));
    f.render_widget(disk_table, rows[0]);

    let mode_lines: Vec<Line> = s
        .disk_modes
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let selected = app.storage_mode as usize == i;
            let style = if selected {
                Style::default().fg(Color::Yellow).bold()
            } else {
                Style::default().fg(Color::White)
            };
            Line::from(Span::styled(
                format!("  {} {}", if selected { "(●)" } else { "( )" }, label),
                style,
            ))
        })
        .collect();
    f.render_widget(
        Paragraph::new(mode_lines).block(field_block(s.disk_layout_mode, app.focus == 1)),
        rows[1],
    );

    let draw_options_row =
        |f: &mut Frame, rect: Rect, fs_focus: usize, swap_focus: usize, kern_focus: usize| {
            let cols = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Percentage(34),
                    Constraint::Percentage(34),
                    Constraint::Percentage(32),
                ])
                .split(rect);

            let fs_label = if app.effective_root_filesystem() == Filesystem::Btrfs {
                format!(" {} [b: Btrfs opts]", app.filesystem.as_str())
            } else {
                format!(" {}", app.filesystem.as_str())
            };
            f.render_widget(
                Paragraph::new(fs_label).block(field_block(s.disk_fs, app.focus == fs_focus)),
                cols[0],
            );
            let sw_str = match app.swap {
                SwapMode::Zram => " zram",
                SwapMode::SwapFile { .. } => " swapfile (1G)",
                SwapMode::None => " none",
            };
            f.render_widget(
                Paragraph::new(sw_str).block(field_block(s.disk_swap, app.focus == swap_focus)),
                cols[1],
            );
            let kn_str = match app.kernel {
                KernelProfile::Standard => " standard",
                KernelProfile::Cloud => " cloud",
            };
            f.render_widget(
                Paragraph::new(kn_str).block(field_block(s.disk_kernel, app.focus == kern_focus)),
                cols[2],
            );
        };

    let draw_parts_table = |f: &mut Frame, rect: Rect| {
        let part_rows: Vec<Row> = app
            .partitions
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let mark = if i == app.part_idx { "▶ " } else { "  " };
                let sz = if p.size_gb == 0 {
                    "fill remaining".to_string()
                } else {
                    format!("{} GiB", p.size_gb)
                };
                let fs_col = if p.is_swap() {
                    "linux-swap".to_string()
                } else {
                    p.filesystem.as_str().to_string()
                };
                let style = if i == app.part_idx && app.focus == 2 {
                    Style::default().fg(Color::Yellow).bold()
                } else {
                    Style::default()
                };
                Row::new(vec![
                    format!("{}{}", mark, p.mountpoint),
                    sz,
                    fs_col,
                    if p.extra_mount_opts.is_empty() {
                        "default".to_string()
                    } else {
                        p.extra_mount_opts.clone()
                    },
                ])
                .style(style)
            })
            .collect();

        let tbl = Table::new(
            part_rows,
            [
                Constraint::Length(14),
                Constraint::Length(16),
                Constraint::Length(12),
                Constraint::Min(14),
            ],
        )
        .header(
            Row::new(vec!["Mount", "Size", "Filesystem", "Options"])
                .style(Style::default().fg(Color::Cyan).bold()),
        )
        .block(field_block(s.disk_parts_title, app.focus == 2));
        f.render_widget(tbl, rect);
    };

    match app.storage_mode {
        StorageModeIdx::EntireDisk => {
            draw_options_row(f, rows[2], 2, 3, 4);
            let total = format_bytes_human(app.selected_disk_bytes());
            let bar = Line::from(vec![
                Span::styled(
                    " BIOS 1M ",
                    Style::default().fg(Color::Black).bg(Color::DarkGray),
                ),
                Span::raw(" "),
                Span::styled(
                    " EFI 256M ",
                    Style::default().fg(Color::Black).bg(Color::Cyan),
                ),
                Span::raw(" "),
                Span::styled(
                    format!(" / ({}) {} ", app.filesystem.as_str(), total),
                    Style::default().fg(Color::Black).bg(Color::Green).bold(),
                ),
            ]);
            let mut lines = vec![bar];
            if app.effective_root_filesystem() == Filesystem::Btrfs {
                lines.push(Line::from(Span::styled(
                    format!(
                        " Btrfs: {}  (press 'b' to customize)",
                        app.btrfs_summary_line()
                    ),
                    Style::default().fg(Color::Cyan),
                )));
            }
            f.render_widget(
                Paragraph::new(lines).block(
                    Block::default()
                        .title(format!(" {} ", s.disk_preview))
                        .borders(Borders::ALL),
                ),
                rows[3],
            );
        }
        StorageModeIdx::Raid1 => {
            let sec_text = format!(
                "  {} (mirrored with {})",
                app.secondary_disk_path(),
                app.selected_disk_path()
            );
            f.render_widget(
                Paragraph::new(sec_text).block(field_block(s.disk_raid_second, app.focus == 2)),
                rows[2],
            );
            draw_options_row(f, rows[3], 3, 4, 5);
            let bar = Line::from(vec![
                Span::styled(
                    " BIOS+EFI (x2) ",
                    Style::default().fg(Color::Black).bg(Color::Cyan),
                ),
                Span::raw(" "),
                Span::styled(
                    format!(" /dev/md0 RAID1 ({}) ", app.filesystem.as_str()),
                    Style::default().fg(Color::Black).bg(Color::Magenta).bold(),
                ),
            ]);
            let mut lines = vec![bar];
            if app.effective_root_filesystem() == Filesystem::Btrfs {
                lines.push(Line::from(Span::styled(
                    format!(
                        " Btrfs: {}  (press 'b' to customize)",
                        app.btrfs_summary_line()
                    ),
                    Style::default().fg(Color::Cyan),
                )));
            }
            f.render_widget(
                Paragraph::new(lines).block(
                    Block::default()
                        .title(format!(" {} ", s.disk_preview))
                        .borders(Borders::ALL),
                ),
                rows[4],
            );
        }
        StorageModeIdx::LuksLvm => {
            draw_parts_table(f, rows[2]);
            let luks_cols = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(rows[3]);
            render_input(
                f,
                luks_cols[0],
                s.disk_luks_pass,
                &app.luks_passphrase,
                app.focus == 3,
                true,
            );
            render_input(
                f,
                luks_cols[1],
                s.disk_luks_confirm,
                &app.luks_confirm,
                app.focus == 4,
                true,
            );
            draw_options_row(f, rows[4], 5, 6, 7);
        }
        StorageModeIdx::Lvm | StorageModeIdx::ServerMulti | StorageModeIdx::Manual => {
            draw_parts_table(f, rows[2]);
            draw_options_row(f, rows[3], 3, 4, 5);
            let mut spans = vec![
                Span::styled(
                    " BIOS ",
                    Style::default().fg(Color::Black).bg(Color::DarkGray),
                ),
                Span::raw(" "),
                Span::styled(" EFI ", Style::default().fg(Color::Black).bg(Color::Cyan)),
            ];
            if app.storage_mode == StorageModeIdx::Lvm {
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    " /boot 1G ",
                    Style::default().fg(Color::Black).bg(Color::Blue),
                ));
            }
            for p in &app.partitions {
                let sz = if p.size_gb == 0 {
                    "rest".to_string()
                } else {
                    format!("{}G", p.size_gb)
                };
                let bg = if p.mountpoint == "/" {
                    Color::Green
                } else if p.is_swap() {
                    Color::Magenta
                } else {
                    Color::Yellow
                };
                spans.push(Span::raw(" "));
                spans.push(Span::styled(
                    format!(" {} {} ", p.mountpoint, sz),
                    Style::default().fg(Color::Black).bg(bg).bold(),
                ));
            }
            let mut lines = vec![Line::from(spans)];
            if app.effective_root_filesystem() == Filesystem::Btrfs {
                lines.push(Line::from(Span::styled(
                    format!(
                        " Btrfs: {}  (press 'b' to customize)",
                        app.btrfs_summary_line()
                    ),
                    Style::default().fg(Color::Cyan),
                )));
            }
            f.render_widget(
                Paragraph::new(lines).block(
                    Block::default()
                        .title(format!(" {} ", s.disk_preview))
                        .borders(Borders::ALL),
                ),
                rows[4],
            );
        }
    }
}

fn draw_partition_modal(f: &mut Frame, app: &App) {
    let Some(m) = &app.part_modal else { return };
    let s = tr(app.language());
    let area = f.area();
    let w = area.width.min(62);
    let h = 15;
    let rect = Rect {
        x: (area.width.saturating_sub(w)) / 2,
        y: (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, rect);
    let block = Block::default()
        .title(s.part_modal_title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow).bold());
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(inner);

    render_input(
        f,
        rows[0],
        "Mountpoint (/, /var, /home, /srv, swap)",
        &m.mountpoint,
        m.field == 0,
        false,
    );
    render_input(
        f,
        rows[1],
        "Size in GiB (0 = fill remaining space)",
        &m.size_gb,
        m.field == 1,
        false,
    );
    let fs_text = format!(
        "  {} (Space to cycle: ext4 / xfs / btrfs)",
        m.filesystem.as_str()
    );
    f.render_widget(
        Paragraph::new(fs_text).block(field_block("Filesystem", m.field == 2)),
        rows[2],
    );
    render_input(
        f,
        rows[3],
        "Extra mount options (e.g. nodev,nosuid)",
        &m.extra_opts,
        m.field == 3,
        false,
    );
}

fn draw_btrfs_modal(f: &mut Frame, app: &App) {
    let Some(bm) = &app.btrfs_modal else { return };
    let area = f.area();
    let w = area.width.min(68);
    let h = 14;
    let rect = Rect {
        x: (area.width.saturating_sub(w)) / 2,
        y: (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, rect);
    let block = Block::default()
        .title(" Btrfs Options (Enter: Save | Esc: Cancel) ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow).bold());
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Min(1),
        ])
        .split(inner);

    let subvol_toggle = if bm.subvolumes_enabled {
        " [x] Enabled (Space to toggle flat Btrfs)"
    } else {
        " [ ] Disabled — flat Btrfs (Space to enable subvolumes)"
    };
    f.render_widget(
        Paragraph::new(subvol_toggle).block(field_block("Subvolumes", bm.field == 0)),
        rows[0],
    );
    render_input(
        f,
        rows[1],
        "Compression (Space cycles presets: zstd:3, zstd:1, lzo, none)",
        &bm.compress,
        bm.field == 1,
        false,
    );
    render_input(
        f,
        rows[2],
        "Custom subvolumes (empty = default @, @home, @var-log/cache/docker, @snapshots)",
        &bm.subvolumes_spec,
        bm.field == 2,
        false,
    );
    f.render_widget(
        Paragraph::new(
            " Format: @:/, @home:/home, @var-log:/var/log, @var-cache:/var/cache, @snapshots:/.snapshots",
        )
        .style(Style::default().fg(Color::DarkGray)),
        rows[3],
    );
}

fn draw_user(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ])
        .split(area);

    render_input(
        f,
        rows[0],
        s.user_name,
        &app.username,
        app.focus == 0,
        false,
    );
    render_input(f, rows[1], s.user_pass, &app.password, app.focus == 1, true);
    render_input(
        f,
        rows[2],
        s.user_pass_confirm,
        &app.password_confirm,
        app.focus == 2,
        true,
    );
    render_input(
        f,
        rows[3],
        s.user_ssh_key,
        &app.ssh_key_input,
        app.focus == 3,
        false,
    );

    let cb = Paragraph::new(format!(
        "  [{}] {}",
        if app.disable_password_ssh { "✓" } else { " " },
        s.user_disable_ssh_pw
    ))
    .block(field_block("SSH", app.focus == 4));
    f.render_widget(cb, rows[4]);

    let sudo_cb = Paragraph::new(format!(
        "  [{}] {}",
        if app.sudo_nopasswd { "✓" } else { " " },
        s.user_sudo_nopasswd
    ))
    .block(field_block("sudo", app.focus == 5));
    f.render_widget(sudo_cb, rows[5]);
}

fn draw_modules(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(6),
            Constraint::Length(3),
            Constraint::Length(5),
        ])
        .split(area);

    let fw_cb = Paragraph::new(format!(
        "  [{}] {}",
        if app.enable_fwbull { "✓" } else { " " },
        s.mod_enable_fwbull
    ))
    .style(if app.enable_fwbull {
        Style::default().fg(Color::Green).bold()
    } else {
        Style::default().fg(Color::Gray)
    })
    .block(field_block("fwbull Firewall + LFD", app.focus == 0));
    f.render_widget(fw_cb, rows[0]);

    let profile_descs = [
        ("minimal", "SSH (22) + LFD + Portscan"),
        ("web", "SSH (22) + HTTP (80) + HTTPS (443) + LFD"),
        ("containers", "SSH + HTTP/S + Docker/Podman anti-bypass"),
        ("bastion", "Strict SSH + SYN Flood + Port Flood hardening"),
    ];
    let prof_lines: Vec<Line> = FwbullProfile::all()
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let (name, desc) = profile_descs[i];
            let radio = if i == app.fwbull_profile_idx {
                "(●)"
            } else {
                "( )"
            };
            let style = if i == app.fwbull_profile_idx && app.enable_fwbull {
                Style::default().fg(Color::Yellow).bold()
            } else {
                Style::default().fg(Color::Gray)
            };
            Line::from(Span::styled(
                format!("  {} {:12} — {}", radio, name, desc),
                style,
            ))
        })
        .collect();
    f.render_widget(
        Paragraph::new(prof_lines).block(field_block(s.mod_fwbull_profile, app.focus == 1)),
        rows[1],
    );

    render_input(
        f,
        rows[2],
        s.mod_extra_ports,
        &app.extra_tcp_ports,
        app.focus == 2,
        false,
    );

    let rt_lines = vec![
        Line::from(format!(
            "  {} None — Clean minimal server",
            if app.container_runtime == ContainerRuntime::None {
                "(●)"
            } else {
                "( )"
            }
        )),
        Line::from(format!(
            "  {} Docker Engine (official download.docker.com, offline)",
            if app.container_runtime == ContainerRuntime::Docker {
                "(●)"
            } else {
                "( )"
            }
        )),
        Line::from(format!(
            "  {} Podman (rootless + systemd Quadlets, offline)",
            if app.container_runtime == ContainerRuntime::Podman {
                "(●)"
            } else {
                "( )"
            }
        )),
    ];
    f.render_widget(
        Paragraph::new(rt_lines).block(field_block(s.mod_containers, app.focus == 3)),
        rows[3],
    );
}

fn draw_review(f: &mut Frame, area: Rect, app: &App) {
    let summary = match app.build_install_config() {
        Ok(cfg) => {
            let net_str = match &cfg.network {
                monknux_core::config::NetworkConfig::Dhcp { interface } => {
                    format!("DHCP ({})", interface.as_deref().unwrap_or("auto"))
                }
                monknux_core::config::NetworkConfig::Static {
                    interface,
                    address,
                    gateway,
                    ..
                } => format!("Static {} {} via {}", interface, address, gateway),
            };
            let storage_str = match &cfg.storage {
                StorageLayout::EntireDisk => format!("Entire Disk ({})", cfg.filesystem.as_str()),
                StorageLayout::Lvm { vg_name, volumes } => {
                    format!("LVM ({}, {} LVs)", vg_name, volumes.len())
                }
                StorageLayout::LuksLvm {
                    vg_name, volumes, ..
                } => {
                    format!("LUKS2 Encrypted + LVM ({}, {} LVs)", vg_name, volumes.len())
                }
                StorageLayout::ServerMulti { partitions } => {
                    format!("Server Multi-Partition ({} partitions)", partitions.len())
                }
                StorageLayout::Raid1 { secondary_disk } => {
                    format!("RAID 1 Mirror ({} + {})", cfg.disk, secondary_disk)
                }
                StorageLayout::Manual { partitions } => {
                    format!("Manual GPT ({} partitions)", partitions.len())
                }
            };
            let fw_str = if cfg.modules.firewall {
                format!(
                    "fwbull ACTIVE (profile={}, extra_tcp={:?})",
                    cfg.modules.fwbull_profile, cfg.modules.fwbull_extra_tcp_ports
                )
            } else {
                "disabled".to_string()
            };
            let btrfs_line = if app.effective_root_filesystem() == Filesystem::Btrfs {
                format!("  Btrfs Layout:        {}\n", app.btrfs_summary_line())
            } else {
                String::new()
            };
            format!(
                "  OS / Version:        Monknux OS {} (Debian 13 Trixie)\n\
                 \x20 Language / Locale:   {}\n\
                 \x20 Locality / Timezone: {} / {}\n\
                 \x20 Debian Stable APT:   {} (non-free: {})\n\
                 \x20 Keyboard Layout:     {} ({})\n\
                 \x20 Hostname / Network:  {} / {}\n\
                 \x20 Target Disk:         {} — {}\n\
                 {btrfs_line}\
                 \x20 Swap / Kernel:       {:?} / {:?}\n\
                 \x20 Admin User:          {} (SSH keys: {}, password: {})\n\
                 \x20 Firewall & LFD:      {}\n\
                 \x20 Container Runtime:   {:?}\n",
                monknux_core::MONKNUX_VERSION,
                cfg.language.label(),
                cfg.locality.label(),
                cfg.timezone,
                cfg.debian_mirror,
                cfg.enable_nonfree,
                cfg.keyboard.label(),
                cfg.keyboard.console_keymap(),
                cfg.hostname,
                net_str,
                cfg.disk,
                storage_str,
                cfg.swap,
                cfg.kernel,
                cfg.user.username,
                cfg.user.ssh_authorized_keys.len(),
                if cfg.user.password.is_some() || cfg.user.password_hash.is_some() {
                    "set"
                } else {
                    "none"
                },
                fw_str,
                cfg.modules.container_runtime,
            )
        }
        Err(e) => format!("  Configuration error: {}", e),
    };

    f.render_widget(
        Paragraph::new(summary)
            .wrap(Wrap { trim: false })
            .block(Block::default().borders(Borders::ALL)),
        area,
    );
}

fn draw_installing(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Min(6),
        ])
        .split(area);

    let gauge = Gauge::default()
        .block(Block::default().title(s.inst_title).borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Green).bold())
        .percent(app.progress_pct as u16);
    f.render_widget(gauge, rows[0]);

    f.render_widget(
        Paragraph::new(format!("  ▶ {}", app.progress_msg))
            .style(Style::default().fg(Color::Yellow).bold()),
        rows[1],
    );

    let logs: Vec<ListItem> = app
        .install_logs
        .iter()
        .rev()
        .take(20)
        .rev()
        .map(|l| ListItem::new(format!("  {}", l)))
        .collect();
    f.render_widget(
        List::new(logs).block(
            Block::default()
                .title(s.inst_log_title)
                .borders(Borders::ALL),
        ),
        rows[2],
    );
}

fn draw_done(f: &mut Frame, area: Rect, app: &App) {
    let s = tr(app.language());
    let (body, color) = if let Some(err) = &app.install_err {
        (format!("\n  {}{}", s.done_err, err), Color::Red)
    } else {
        (format!("\n  {}", s.done_ok), Color::Green)
    };
    f.render_widget(
        Paragraph::new(body)
            .style(Style::default().fg(color).bold())
            .wrap(Wrap { trim: false })
            .block(Block::default().title(" Monknux OS ").borders(Borders::ALL)),
        area,
    );
}

fn draw_confirm_modal(f: &mut Frame, app: &mut App) {
    let s = tr(app.language());
    let area = f.area();
    let modal_w = area.width.min(64);
    let modal_h = 11;
    let rect = Rect {
        x: (area.width.saturating_sub(modal_w)) / 2,
        y: (area.height.saturating_sub(modal_h)) / 2,
        width: modal_w,
        height: modal_h,
    };

    f.render_widget(Clear, rect);
    let block = Block::default()
        .title(s.modal_title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red).bold());
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(4), Constraint::Length(3)])
        .split(inner);

    let disk_desc = if app.storage_mode == StorageModeIdx::Raid1 {
        format!(
            "{} + {} (RAID 1)",
            app.selected_disk_path(),
            app.secondary_disk_path()
        )
    } else {
        format!(
            "{} ({})",
            app.selected_disk_path(),
            format_bytes_human(app.selected_disk_bytes())
        )
    };
    let text = format!("{}\n\n  {}", s.modal_body, disk_desc);
    f.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(Color::White).bold())
            .wrap(Wrap { trim: true }),
        chunks[0],
    );

    let btns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(42),
            Constraint::Length(2),
            Constraint::Percentage(56),
        ])
        .split(chunks[1]);

    let cancel_style = if !app.modal_focus_confirm {
        Style::default().fg(Color::Black).bg(Color::Yellow).bold()
    } else {
        Style::default().fg(Color::White)
    };
    let confirm_style = if app.modal_focus_confirm {
        Style::default().fg(Color::White).bg(Color::Red).bold()
    } else {
        Style::default().fg(Color::Red).bold()
    };

    f.render_widget(
        Paragraph::new(s.btn_cancel)
            .alignment(Alignment::Center)
            .style(cancel_style)
            .block(Block::default().borders(Borders::ALL)),
        btns[0],
    );
    f.render_widget(
        Paragraph::new(s.btn_confirm_wipe)
            .alignment(Alignment::Center)
            .style(confirm_style)
            .block(Block::default().borders(Borders::ALL)),
        btns[2],
    );

    app.clicks.modal_cancel = Some(btns[0]);
    app.clicks.modal_confirm = Some(btns[2]);
}
