use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Cell, LineGauge, List, ListItem, ListState, Padding, Paragraph, Row, Table,
    TableState,
};
use ratatui_image::Image;

use crate::app::{App, Focus, SPOTIFY_GREEN, format_mm_ss, format_total_duration};

const BG_CANVAS: Color = Color::Rgb(0, 0, 0);
const BG_PANEL: Color = Color::Rgb(18, 18, 18);
const BG_ELEVATED: Color = Color::Rgb(34, 34, 34);
const BG_SELECTED: Color = Color::Rgb(46, 46, 46);
const BG_CHIP: Color = Color::Rgb(42, 42, 42);
const BG_BANNER: Color = Color::Rgb(22, 54, 35);
const TEXT_PRIMARY: Color = Color::Rgb(255, 255, 255);
const TEXT_SECONDARY: Color = Color::Rgb(179, 179, 179);
const TEXT_MUTED: Color = Color::Rgb(115, 115, 115);
const BORDER_SUBTLE: Color = Color::Rgb(42, 42, 42);

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), area);

    let [body, player] = area.layout(&Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(5),
    ]));

    let sidebar_width = if body.width >= 76 { 28 } else { 20 };

    if body.width >= 108 {
        let [sidebar, main, right] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
            Constraint::Length(32),
        ]));
        draw_sidebar(frame, sidebar, app);
        draw_main(frame, main, app);
        draw_now_playing_panel(frame, right, app);
    } else {
        let [sidebar, main] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
        ]));
        draw_sidebar(frame, sidebar, app);
        draw_main(frame, main, app);
    }

    draw_player_bar(frame, player, app);
}

fn panel_block<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    let border_color = if focused { SPOTIFY_GREEN } else { BORDER_SUBTLE };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border_color).bg(BG_PANEL))
        .style(Style::new().bg(BG_PANEL).fg(TEXT_PRIMARY))
        .title(title)
}

fn draw_sidebar(frame: &mut Frame, area: Rect, app: &App) {
    let [nav_area, lib_area] = area.layout(&Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1),
    ]));

    let nav_block = panel_block(
        Line::from(vec![
            Span::styled(" ● ", Style::new().fg(SPOTIFY_GREEN)),
            Span::styled("Spotuify ", Style::new().fg(TEXT_PRIMARY).bold()),
        ]),
        false,
    )
    .padding(Padding::horizontal(1));

    let searching =
        app.focus == Focus::Search || !app.search_query.is_empty() || app.search_results_ids.is_some();
    let nav_lines = vec![
        Line::from(vec![
            Span::styled(
                "⌂  ",
                Style::new()
                    .fg(if searching { TEXT_SECONDARY } else { SPOTIFY_GREEN })
                    .bold(),
            ),
            Span::styled(
                "Inicio",
                Style::new()
                    .fg(if searching { TEXT_SECONDARY } else { TEXT_PRIMARY })
                    .bold(),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "⌕  ",
                Style::new().fg(if searching { SPOTIFY_GREEN } else { TEXT_SECONDARY }),
            ),
            Span::styled(
                "Buscar (/)",
                Style::new().fg(if searching { TEXT_PRIMARY } else { TEXT_SECONDARY }),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(nav_lines)
            .block(nav_block)
            .style(Style::new().bg(BG_PANEL)),
        nav_area,
    );

    let lib_focused = app.focus == Focus::Sidebar;
    let lib_block = panel_block(
        Line::from(Span::styled(
            " ▤ Tu biblioteca ",
            Style::new()
                .fg(if lib_focused { SPOTIFY_GREEN } else { TEXT_SECONDARY })
                .bold(),
        )),
        lib_focused,
    )
    .padding(Padding::horizontal(1));
    let lib_inner = lib_block.inner(lib_area);
    frame.render_widget(lib_block, lib_area);

    let [chips_area, list_area] = lib_inner.layout(&Layout::vertical([
        Constraint::Length(2),
        Constraint::Fill(1),
    ]));

    let chips = Line::from(vec![
        Span::styled(
            " Playlists ",
            Style::new().bg(TEXT_PRIMARY).fg(BG_CANVAS).bold(),
        ),
        Span::raw(" "),
        Span::styled(" Artistas ", Style::new().bg(BG_CHIP).fg(TEXT_PRIMARY)),
    ]);
    frame.render_widget(
        Paragraph::new(chips).style(Style::new().bg(BG_PANEL)),
        chips_area,
    );

    if app.playlists.is_empty() {
        frame.render_widget(
            Paragraph::new("Cargando playlists...")
                .style(Style::new().bg(BG_PANEL).fg(TEXT_MUTED)),
            list_area,
        );
        return;
    }

    let items: Vec<ListItem> = app
        .playlists
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let is_active = idx == app.active_playlist && app.search_results_ids.is_none();
            let is_selected = lib_focused && idx == app.selected_playlist;
            let row_bg = if is_selected {
                BG_SELECTED
            } else if is_active {
                BG_ELEVATED
            } else {
                BG_PANEL
            };
            let title_style = if is_active {
                Style::new().fg(SPOTIFY_GREEN).bold().bg(row_bg)
            } else {
                Style::new().fg(TEXT_PRIMARY).bg(row_bg)
            };
            let sub_style = Style::new().fg(TEXT_SECONDARY).bg(row_bg);
            let subtitle = app.playlist_subtitle(idx);

            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(format!("{} ", p.icon), Style::new().fg(p.accent).bg(row_bg)),
                    Span::styled(p.name.as_str(), title_style),
                ]),
                Line::from(Span::styled(format!("  {subtitle}"), sub_style)),
            ])
            .style(Style::new().bg(row_bg))
        })
        .collect();

    let mut state = ListState::default();
    state.select(Some(app.selected_playlist));
    frame.render_stateful_widget(
        List::new(items).style(Style::new().bg(BG_PANEL)),
        list_area,
        &mut state,
    );
}

fn draw_main(frame: &mut Frame, area: Rect, app: &App) {
    let outer = panel_block(Line::default(), app.focus == Focus::Tracks);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let [top_bar, banner, tracks_area] = inner.layout(&Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(8),
        Constraint::Fill(1),
    ]));

    draw_top_bar(frame, top_bar, app);
    draw_playlist_banner(frame, banner, app);
    draw_track_table(frame, tracks_area, app);
}

fn draw_top_bar(frame: &mut Frame, area: Rect, app: &App) {
    let profile_width = (app.username.chars().count() as u16 + 6).clamp(12, 24);
    let [nav_btns, search_box, profile] = area.layout(&Layout::horizontal([
        Constraint::Length(10),
        Constraint::Fill(1),
        Constraint::Length(profile_width),
    ]));

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled(" ◀ ", Style::new().bg(BG_ELEVATED).fg(TEXT_SECONDARY)),
            Span::raw(" "),
            Span::styled(" ▶ ", Style::new().bg(BG_ELEVATED).fg(TEXT_MUTED)),
        ]))
        .style(Style::new().bg(BG_PANEL)),
        nav_btns,
    );

    let search_focused = app.focus == Focus::Search;
    let search_border = if search_focused {
        SPOTIFY_GREEN
    } else {
        BORDER_SUBTLE
    };
    let search_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(search_border).bg(BG_ELEVATED))
        .style(Style::new().bg(BG_ELEVATED));

    let search_line = if search_focused {
        let hint = if app.demo_mode { "" } else { "  (Enter buscar en Spotify)" };
        Line::from(vec![
            Span::styled(" ⌕ ", Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::styled(&app.search_query, Style::new().fg(TEXT_PRIMARY)),
            Span::styled("▏", Style::new().fg(SPOTIFY_GREEN)),
            Span::styled(hint, Style::new().fg(TEXT_MUTED)),
        ])
    } else if !app.search_query.is_empty() {
        Line::from(vec![
            Span::styled(" ⌕ ", Style::new().fg(SPOTIFY_GREEN)),
            Span::styled(&app.search_query, Style::new().fg(TEXT_PRIMARY)),
            Span::styled("  (Esc limpiar)", Style::new().fg(TEXT_MUTED)),
        ])
    } else {
        Line::from(vec![
            Span::styled(" ⌕ ", Style::new().fg(TEXT_SECONDARY)),
            Span::styled("¿Qué quieres reproducir? (pulsa /)", Style::new().fg(TEXT_MUTED)),
        ])
    };
    frame.render_widget(Paragraph::new(search_line).block(search_block), search_box);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" ● ", Style::new().fg(SPOTIFY_GREEN)),
            Span::styled(format!("{} ", app.username), Style::new().fg(TEXT_PRIMARY).bold()),
        ]))
        .alignment(Alignment::Right)
        .style(Style::new().bg(BG_PANEL)),
        profile,
    );
}

fn draw_playlist_banner(frame: &mut Frame, area: Rect, app: &App) {
    let banner_block = Block::new()
        .style(Style::new().bg(BG_BANNER))
        .padding(Padding::new(2, 2, 1, 0));
    let inner = banner_block.inner(area);
    frame.render_widget(banner_block, area);

    let [cover_area, meta_area] = inner.layout(&Layout::horizontal([
        Constraint::Length(14),
        Constraint::Fill(1),
    ]));

    let (accent, icon, badge, title, description, owner, count) =
        if app.search_results_ids.is_some() {
            (
                SPOTIFY_GREEN,
                "⌕",
                "BÚSQUEDA GLOBAL EN SPOTIFY",
                format!("Resultados: \"{}\"", app.search_query),
                "Pulsa Enter en cualquier canción para reproducirla al instante".to_string(),
                "Spotify".to_string(),
                app.visible_tracks().len(),
            )
        } else if let Some(p) = app.active_playlist() {
            let count = if p.is_liked_collection {
                app.playlist_track_ids(app.active_playlist).len()
            } else if p.tracks_loaded {
                p.track_ids.len()
            } else {
                p.total_tracks
            };
            (
                p.accent,
                p.icon.as_str(),
                "PLAYLIST",
                p.name.clone(),
                p.description.clone(),
                p.owner.clone(),
                count,
            )
        } else {
            (
                SPOTIFY_GREEN,
                "♫",
                "SPOTUIFY",
                "Conectando con Spotify...".to_string(),
                "Obteniendo tus playlists y canciones guardadas".to_string(),
                "Spotify".to_string(),
                0,
            )
        };

    let total_dur = format_total_duration(app.active_playlist_total_secs());

    if let Some(proto) = app.active_banner_cover() {
        let img_rect = Rect {
            x: cover_area.x,
            y: cover_area.y,
            width: cover_area.width.min(12),
            height: cover_area.height.min(6),
        };
        frame.render_widget(Image::new(proto), img_rect);
    } else {
        let cover = vec![
            Line::from(Span::styled(
                "██████████",
                Style::new().fg(accent).bg(BG_BANNER),
            )),
            Line::from(Span::styled(
                "██▓▓▓▓▓▓██",
                Style::new().fg(Color::Rgb(24, 150, 70)).bg(BG_BANNER),
            )),
            Line::from(Span::styled(
                format!("██▓ {icon}  ▓██"),
                Style::new()
                    .fg(TEXT_PRIMARY)
                    .bg(Color::Rgb(20, 120, 58))
                    .bold(),
            )),
            Line::from(Span::styled(
                "██▓▓▓▓▓▓██",
                Style::new().fg(Color::Rgb(24, 150, 70)).bg(BG_BANNER),
            )),
            Line::from(Span::styled(
                "██████████",
                Style::new().fg(accent).bg(BG_BANNER),
            )),
        ];
        frame.render_widget(
            Paragraph::new(cover).style(Style::new().bg(BG_BANNER)),
            cover_area,
        );
    }

    let play_btn = if app.is_playing && app.playing_playlist == app.active_playlist {
        "  ⏸ Pausar  "
    } else {
        "  ▶ Reproducir  "
    };

    let meta = vec![
        Line::from(Span::styled(badge, Style::new().fg(TEXT_PRIMARY).bold())),
        Line::from(Span::styled(
            title,
            Style::new()
                .fg(TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(description, Style::new().fg(TEXT_SECONDARY))),
        Line::from(vec![
            Span::styled(format!("● {owner}"), Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::styled(
                format!(" • {count} canciones, {total_dur}"),
                Style::new().fg(TEXT_SECONDARY),
            ),
        ]),
        Line::from(vec![
            Span::styled(play_btn, Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold()),
            Span::raw("   "),
            Span::styled("♥", Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::raw("   "),
            Span::styled(
                app.status_message.as_deref().unwrap_or("•••"),
                Style::new().fg(TEXT_SECONDARY),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(meta).style(Style::new().bg(BG_BANNER)),
        meta_area,
    );
}

fn draw_track_table(frame: &mut Frame, area: Rect, app: &App) {
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));

    let visible = app.visible_tracks();
    if visible.is_empty() {
        let msg = if let Some(p) = app.active_playlist() {
            if !p.tracks_loaded && !app.demo_mode && app.search_results_ids.is_none() {
                app.status_message
                    .as_deref()
                    .unwrap_or("Cargando canciones desde Spotify...")
            } else if !app.search_query.is_empty() {
                "Sin resultados. Pulsa Enter para buscar en todo Spotify o Esc para limpiar."
            } else {
                "No hay canciones en esta playlist."
            }
        } else {
            app.status_message
                .as_deref()
                .unwrap_or("Conectando con tu cuenta de Spotify...")
        };
        frame.render_widget(
            Paragraph::new(msg)
                .wrap(ratatui::widgets::Wrap { trim: true })
                .block(table_block)
                .style(Style::new().bg(BG_PANEL).fg(TEXT_SECONDARY)),
            area,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("#"),
        Cell::from("Título"),
        Cell::from("Álbum"),
        Cell::from(""),
        Cell::from(Line::from("◷").alignment(Alignment::Right)),
    ])
    .style(
        Style::new()
            .fg(TEXT_MUTED)
            .add_modifier(Modifier::UNDERLINED),
    )
    .bottom_margin(1);

    let tracks_focused = app.focus == Focus::Tracks;
    let rows: Vec<Row> = visible
        .iter()
        .enumerate()
        .map(|(row_idx, t)| {
            let is_playing_row = app.playing_track_id == Some(t.id);
            let is_selected = tracks_focused && row_idx == app.selected_track_row;

            let row_bg = if is_selected {
                BG_SELECTED
            } else if is_playing_row {
                BG_ELEVATED
            } else {
                BG_PANEL
            };

            let num_cell = if is_playing_row {
                let sym = if app.is_playing { "▶" } else { "⏸" };
                Cell::from(sym).style(Style::new().fg(SPOTIFY_GREEN).bold())
            } else {
                Cell::from(format!("{}", row_idx + 1)).style(Style::new().fg(TEXT_SECONDARY))
            };

            let title_style = if is_playing_row {
                Style::new().fg(SPOTIFY_GREEN).bold()
            } else {
                Style::new().fg(TEXT_PRIMARY)
            };

            let title_cell = Cell::from(Line::from(vec![
                Span::styled(t.title.as_str(), title_style),
                Span::styled(format!("  {}", t.artist), Style::new().fg(TEXT_SECONDARY)),
            ]));

            let album_cell = Cell::from(t.album.as_str()).style(Style::new().fg(TEXT_SECONDARY));
            let heart_cell = if t.liked {
                Cell::from("♥").style(Style::new().fg(SPOTIFY_GREEN))
            } else {
                Cell::from("♡").style(Style::new().fg(TEXT_MUTED))
            };
            let dur_cell = Cell::from(
                Line::from(format_mm_ss(t.duration_secs)).alignment(Alignment::Right),
            )
            .style(Style::new().fg(TEXT_SECONDARY));

            Row::new(vec![num_cell, title_cell, album_cell, heart_cell, dur_cell])
                .style(Style::new().bg(row_bg))
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(3),
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Length(2),
            Constraint::Length(6),
        ],
    )
    .header(header)
    .block(table_block)
    .column_spacing(2);

    let mut state = TableState::default();
    state.select(Some(app.selected_track_row));
    frame.render_stateful_widget(table, area, &mut state);
}

fn draw_now_playing_panel(frame: &mut Frame, area: Rect, app: &App) {
    let playlist_name = app
        .playlists
        .get(app.playing_playlist)
        .map(|p| p.name.as_str())
        .unwrap_or("Spotuify");

    let block = panel_block(
        Line::from(Span::styled(
            format!(" {playlist_name} "),
            Style::new().fg(TEXT_PRIMARY).bold(),
        )),
        false,
    )
    .padding(Padding::new(1, 1, 1, 0));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [art_area, info_area, queue_area] = inner.layout(&Layout::vertical([
        Constraint::Length(15),
        Constraint::Length(4),
        Constraint::Fill(1),
    ]));

    if let Some(proto) = app.active_now_playing_cover() {
        let img_w = art_area.width.min(28);
        let img_h = art_area.height.min(14);
        let x_pad = art_area.width.saturating_sub(img_w) / 2;
        let img_rect = Rect {
            x: art_area.x + x_pad,
            y: art_area.y,
            width: img_w,
            height: img_h,
        };
        frame.render_widget(Image::new(proto), img_rect);
    } else {
        let status_icon = if app.is_playing { "♫  ▶" } else { "♫  ⏸" };
        let album_label = app
            .playing_track()
            .map(|t| {
                let up: String = t.album.to_uppercase().chars().take(10).collect();
                format!("{up:^10}")
            })
            .unwrap_or_else(|| " SPOTUIFY ".to_string());

        let art = vec![
            Line::from(Span::styled("  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄  ", Style::new().fg(SPOTIFY_GREEN))),
            Line::from(Span::styled(
                "  █▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█  ",
                Style::new().fg(Color::Rgb(28, 130, 65)),
            )),
            Line::from(Span::styled(
                "  █▓▒▒▒▒▒▒▒▒▒▒▒▒▒▒▓█  ",
                Style::new().fg(Color::Rgb(24, 96, 52)),
            )),
            Line::from(Span::styled(
                format!("  █▓▒ {album_label} ▒▓█  "),
                Style::new().fg(TEXT_PRIMARY).bold(),
            )),
            Line::from(Span::styled(
                format!("  █▓▒    {status_icon}    ▒▓█  "),
                Style::new().fg(SPOTIFY_GREEN).bold(),
            )),
            Line::from(Span::styled(
                "  █▓▒▒▒▒▒▒▒▒▒▒▒▒▒▒▓█  ",
                Style::new().fg(Color::Rgb(24, 96, 52)),
            )),
            Line::from(Span::styled(
                "  █▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█  ",
                Style::new().fg(Color::Rgb(28, 130, 65)),
            )),
            Line::from(Span::styled("  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀  ", Style::new().fg(SPOTIFY_GREEN))),
        ];
        frame.render_widget(
            Paragraph::new(art)
                .alignment(Alignment::Center)
                .style(Style::new().bg(BG_PANEL)),
            art_area,
        );
    }

    let info = if let Some(track) = app.playing_track() {
        vec![
            Line::from(vec![
                Span::styled(format!("{} ", track.title), Style::new().fg(TEXT_PRIMARY).bold()),
                Span::styled(
                    if track.liked { "♥" } else { "♡" },
                    Style::new().fg(if track.liked { SPOTIFY_GREEN } else { TEXT_MUTED }),
                ),
            ]),
            Line::from(Span::styled(track.artist.as_str(), Style::new().fg(TEXT_SECONDARY))),
            Line::from(Span::styled(
                format!("{} • {}", track.album, track.year),
                Style::new().fg(TEXT_MUTED),
            )),
        ]
    } else {
        vec![Line::from(Span::styled(
            "Sin reproducción",
            Style::new().fg(TEXT_MUTED),
        ))]
    };
    frame.render_widget(
        Paragraph::new(info).style(Style::new().bg(BG_PANEL)),
        info_area,
    );

    let queue_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER_SUBTLE).bg(BG_ELEVATED))
        .style(Style::new().bg(BG_ELEVATED))
        .title(Span::styled(
            " A continuación ",
            Style::new().fg(TEXT_PRIMARY).bold(),
        ))
        .padding(Padding::horizontal(1));

    let mut queue_lines = Vec::new();
    for (i, t) in app.upcoming_tracks().into_iter().enumerate() {
        if i > 0 {
            queue_lines.push(Line::from(""));
        }
        queue_lines.push(Line::from(Span::styled(
            t.title.as_str(),
            Style::new().fg(TEXT_PRIMARY).bold(),
        )));
        queue_lines.push(Line::from(Span::styled(
            t.artist.as_str(),
            Style::new().fg(TEXT_SECONDARY),
        )));
    }
    frame.render_widget(Paragraph::new(queue_lines).block(queue_block), queue_area);
}

fn draw_player_bar(frame: &mut Frame, area: Rect, app: &App) {
    let bar_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER_SUBTLE).bg(BG_CANVAS))
        .style(Style::new().bg(BG_CANVAS))
        .padding(Padding::horizontal(1));
    let inner = bar_block.inner(area);
    frame.render_widget(bar_block, area);

    let [left, center, right] = inner.layout(&Layout::horizontal([
        Constraint::Percentage(28),
        Constraint::Percentage(44),
        Constraint::Percentage(28),
    ]));

    let now_playing = if let Some(track) = app.playing_track() {
        vec![
            Line::from(vec![
                Span::styled("♫ ", Style::new().fg(SPOTIFY_GREEN).bold()),
                Span::styled(format!("{} ", track.title), Style::new().fg(TEXT_PRIMARY).bold()),
                Span::styled(
                    if track.liked { "♥" } else { "♡" },
                    Style::new().fg(if track.liked { SPOTIFY_GREEN } else { TEXT_MUTED }),
                ),
            ]),
            Line::from(Span::styled(
                format!("  {}", track.artist),
                Style::new().fg(TEXT_SECONDARY),
            )),
        ]
    } else {
        vec![Line::from(Span::styled(
            "Selecciona una canción y pulsa Enter",
            Style::new().fg(TEXT_MUTED),
        ))]
    };
    frame.render_widget(
        Paragraph::new(now_playing).style(Style::new().bg(BG_CANVAS)),
        left,
    );

    let [controls_area, progress_area] = center.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
    ]));

    let play_symbol = if app.is_playing { " ⏸ " } else { " ▶ " };
    let shuffle_color = if app.shuffle { SPOTIFY_GREEN } else { TEXT_MUTED };
    let repeat_color = if app.repeat { SPOTIFY_GREEN } else { TEXT_MUTED };

    let controls = Line::from(vec![
        Span::styled("⇄   ", Style::new().fg(shuffle_color)),
        Span::styled("⏮   ", Style::new().fg(TEXT_SECONDARY)),
        Span::styled(play_symbol, Style::new().bg(TEXT_PRIMARY).fg(BG_CANVAS).bold()),
        Span::styled("   ⏭", Style::new().fg(TEXT_SECONDARY)),
        Span::styled("   ↻", Style::new().fg(repeat_color)),
    ]);
    frame.render_widget(
        Paragraph::new(controls)
            .alignment(Alignment::Center)
            .style(Style::new().bg(BG_CANVAS)),
        controls_area,
    );

    let duration = app
        .playing_track()
        .map(|t| t.duration_secs)
        .unwrap_or(1)
        .max(1);
    let ratio = (app.elapsed_secs / duration as f64).clamp(0.0, 1.0);
    let label = format!(
        "{} / {}",
        format_mm_ss(app.elapsed_secs as u64),
        format_mm_ss(duration)
    );
    let gauge = LineGauge::default()
        .ratio(ratio)
        .filled_style(Style::new().fg(SPOTIFY_GREEN))
        .unfilled_style(Style::new().fg(Color::Rgb(70, 70, 70)))
        .label(Span::styled(label, Style::new().fg(TEXT_SECONDARY)))
        .style(Style::new().bg(BG_CANVAS));
    frame.render_widget(gauge, progress_area);

    let effective_vol = if app.muted { 0 } else { app.volume };
    let filled_bars = ((effective_vol as usize) * 7 + 50) / 100;
    let empty_bars = 7usize.saturating_sub(filled_bars);
    let vol_icon = if app.muted || app.volume == 0 {
        "🔇 "
    } else {
        "🔊 "
    };

    let right_lines = vec![
        Line::from(vec![
            Span::styled(vol_icon, Style::new().fg(TEXT_PRIMARY)),
            Span::styled("━".repeat(filled_bars), Style::new().fg(SPOTIFY_GREEN)),
            Span::styled("━".repeat(empty_bars), Style::new().fg(Color::Rgb(70, 70, 70))),
            Span::styled(format!(" {:>3}%", effective_vol), Style::new().fg(TEXT_SECONDARY)),
        ]),
        Line::from(Span::styled(
            "Tab ↑↓ ⏎ ␣ n/p / f s r +/- q",
            Style::new().fg(TEXT_MUTED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(right_lines)
            .alignment(Alignment::Right)
            .style(Style::new().bg(BG_CANVAS)),
        right,
    );
}
