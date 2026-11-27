use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Cell, Padding, Paragraph, Row, Table,
};
use ratatui_image::Image;

use crate::app::{
    App, DetailKind, Focus, SPOTIFY_GREEN, SearchTab, format_mm_ss, format_total_duration,
};
use crate::player_icons::{
    HEADER_ICON_COLS, HEADER_ICON_ROWS, HEADER_NAV_COLS, HEADER_SEARCH_ICON_COLS,
    HEADER_SEARCH_ICON_ROWS, SIDEBAR_ICON_COLS, SIDEBAR_ICON_ROWS, TRANSPORT_COLS, TRANSPORT_ROWS,
};

const BG_CANVAS: Color = Color::Rgb(0, 0, 0);
const BG_PANEL: Color = Color::Rgb(18, 18, 18);
const BG_ELEVATED: Color = Color::Rgb(34, 34, 34);
const BG_SEARCH: Color = Color::Rgb(0, 0, 0);
const BG_SEARCH_FOCUSED: Color = Color::Rgb(0, 0, 0);
const BG_SELECTED: Color = Color::Rgb(46, 46, 46);
const BG_CHIP: Color = Color::Rgb(42, 42, 42);
const BG_BANNER: Color = Color::Rgb(22, 54, 35);
const TEXT_PRIMARY: Color = Color::Rgb(255, 255, 255);
const TEXT_SECONDARY: Color = Color::Rgb(179, 179, 179);
const TEXT_MUTED: Color = Color::Rgb(115, 115, 115);
const BORDER_SUBTLE: Color = Color::Rgb(42, 42, 42);
const BORDER_SEARCH: Color = Color::Rgb(56, 56, 56);

pub fn draw(frame: &mut Frame, app: &mut App) {
    app.hit_map.clear();
    let area = frame.area();
    frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), area);

    let header_height = if area.height >= 12 { 3 } else { 0 };
    let player_height = if area.height >= 20 { 6 } else { 4 };
    let [header, body, player] = area.layout(&Layout::vertical([
        Constraint::Length(header_height),
        Constraint::Fill(1),
        Constraint::Length(player_height),
    ]));

    if header.height > 0 {
        draw_header(frame, header, app);
    }

    let sidebar_width = if body.width >= 118 {
        32
    } else if body.width >= 76 {
        28
    } else {
        22
    };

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

fn draw_header(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.width < 12 || area.height < 3 {
        return;
    }

    let h_pad = if area.width >= 80 { 2 } else { 1 };
    let inner = Rect {
        x: area.x + h_pad,
        y: area.y,
        width: area.width.saturating_sub(h_pad * 2),
        height: area.height,
    };
    if inner.width == 0 {
        return;
    }

    let searching = app.focus == Focus::Search
        || !app.search_query.is_empty()
        || app.search_results_ids.is_some();

    let center_w = if inner.width >= 110 {
        56
    } else if inner.width >= 84 {
        44
    } else if inner.width >= 56 {
        30
    } else {
        inner.width.saturating_sub(14).max(16)
    };

    let [left, center, right] = inner.layout(&Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(center_w),
        Constraint::Fill(1),
    ]));

    // --- Left: Spotuify vector logo + wordmark + nav chevrons ---
    let mut left_x = left.x;
    let left_end = left.x + left.width;

    if let Some(proto) = app.header_icons().and_then(|i| i.logo.as_ref()) {
        if left_x + HEADER_ICON_COLS <= left_end {
            frame.render_widget(
                Image::new(proto),
                Rect {
                    x: left_x,
                    y: left.y,
                    width: HEADER_ICON_COLS,
                    height: HEADER_ICON_ROWS,
                },
            );
            left_x += HEADER_ICON_COLS + 1;
        }
    } else if left_x + 3 <= left_end {
        frame.render_widget(
            Paragraph::new(Span::styled(" ● ", Style::new().fg(SPOTIFY_GREEN).bold()))
                .style(Style::new().bg(BG_CANVAS)),
            Rect {
                x: left_x,
                y: left.y + 1,
                width: 3,
                height: 1,
            },
        );
        left_x += 3;
    }

    let brand_w: u16 = 9;
    if left_x + brand_w <= left_end {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Spotuify",
                Style::new().fg(TEXT_PRIMARY).bold(),
            ))
            .style(Style::new().bg(BG_CANVAS)),
            Rect {
                x: left_x,
                y: left.y + 1,
                width: brand_w,
                height: 1,
            },
        );
        left_x += brand_w + 1;
    }

    let mut nav_rect: Option<Rect> = None;
    if let Some(proto) = app.header_icons().and_then(|i| i.nav_arrows.as_ref()) {
        if left_x + HEADER_NAV_COLS <= left_end {
            let r = Rect {
                x: left_x,
                y: left.y,
                width: HEADER_NAV_COLS,
                height: HEADER_ICON_ROWS,
            };
            frame.render_widget(Image::new(proto), r);
            nav_rect = Some(r);
        }
    }
    if let Some(r) = nav_rect {
        let half = r.width / 2;
        app.hit_map.nav_back = Some(Rect { width: half, ..r });
        app.hit_map.nav_fwd = Some(Rect {
            x: r.x + half,
            width: r.width.saturating_sub(half),
            ..r
        });
    }

    // --- Center: Home circular vector button + rounded search pill ---
    let show_home = center.width >= 26;
    let search_box = if show_home {
        let [home_col, _gap, search_col] = center.layout(&Layout::horizontal([
            Constraint::Length(HEADER_ICON_COLS),
            Constraint::Length(1),
            Constraint::Fill(1),
        ]));
        app.hit_map.home_btn = Some(home_col);
        let home_proto = app.header_icons().and_then(|i| {
            if searching {
                i.home_inactive.as_ref()
            } else {
                i.home_active.as_ref()
            }
        });
        if let Some(proto) = home_proto {
            frame.render_widget(
                Image::new(proto),
                Rect {
                    x: home_col.x,
                    y: home_col.y,
                    width: HEADER_ICON_COLS,
                    height: HEADER_ICON_ROWS,
                },
            );
        } else {
            let home_fg = if searching { TEXT_SECONDARY } else { SPOTIFY_GREEN };
            frame.render_widget(
                Paragraph::new(Span::styled("  ⌂  ", Style::new().bg(BG_SEARCH).fg(home_fg).bold()))
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(BG_CANVAS)),
                Rect {
                    x: home_col.x,
                    y: home_col.y + 1,
                    width: home_col.width,
                    height: 1,
                },
            );
        }
        search_col
    } else {
        center
    };

    app.hit_map.search_box = Some(search_box);

    let search_focused = app.focus == Focus::Search;
    let search_bg = if search_focused {
        BG_SEARCH_FOCUSED
    } else {
        BG_SEARCH
    };
    let search_border = if search_focused {
        SPOTIFY_GREEN
    } else {
        BORDER_SEARCH
    };
    let search_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(search_border).bg(search_bg))
        .style(Style::new().bg(search_bg));
    let search_inner = search_block.inner(search_box);
    frame.render_widget(search_block, search_box);

    if search_inner.width >= 6 && search_inner.height >= 1 {
        let hint_text: Option<(&str, Style)> = if search_inner.width >= 28 {
            if search_focused {
                if app.demo_mode {
                    Some((" Esc ", Style::new().bg(BG_CHIP).fg(TEXT_SECONDARY)))
                } else {
                    Some((" ↵ Buscar ", Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold()))
                }
            } else if !app.search_query.is_empty() || app.search_results_ids.is_some() {
                Some((" Esc ✕ ", Style::new().bg(BG_CHIP).fg(TEXT_SECONDARY)))
            } else {
                Some((" / ", Style::new().bg(BG_CHIP).fg(TEXT_MUTED)))
            }
        } else {
            None
        };
        let hint_w = hint_text
            .as_ref()
            .map(|(t, _)| t.chars().count() as u16 + 1)
            .unwrap_or(0);

        let [_pad_l, icon_col, _pad_m, text_col, hint_col] =
            search_inner.layout(&Layout::horizontal([
                Constraint::Length(1),
                Constraint::Length(HEADER_SEARCH_ICON_COLS),
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(hint_w),
            ]));

        let search_proto = app.header_icons().and_then(|i| {
            if search_focused {
                i.search_active.as_ref()
            } else {
                i.search_idle.as_ref()
            }
        });
        if let Some(proto) = search_proto {
            frame.render_widget(
                Image::new(proto),
                Rect {
                    x: icon_col.x,
                    y: icon_col.y,
                    width: HEADER_SEARCH_ICON_COLS,
                    height: HEADER_SEARCH_ICON_ROWS,
                },
            );
        } else {
            let icon_fg = if search_focused || !app.search_query.is_empty() {
                SPOTIFY_GREEN
            } else {
                TEXT_SECONDARY
            };
            frame.render_widget(
                Paragraph::new(Span::styled("⌕ ", Style::new().fg(icon_fg).bold()))
                    .style(Style::new().bg(search_bg)),
                icon_col,
            );
        }

        let max_q = text_col.width as usize;
        let query_line = if search_focused {
            let q = truncate_ellipsis(&app.search_query, max_q.saturating_sub(1));
            Line::from(vec![
                Span::styled(q, Style::new().fg(TEXT_PRIMARY)),
                Span::styled("▏", Style::new().fg(SPOTIFY_GREEN).bold()),
            ])
        } else if !app.search_query.is_empty() {
            Line::from(Span::styled(
                truncate_ellipsis(&app.search_query, max_q),
                Style::new().fg(TEXT_PRIMARY),
            ))
        } else {
            Line::from(Span::styled(
                truncate_ellipsis("¿Qué quieres reproducir?", max_q),
                Style::new().fg(TEXT_MUTED),
            ))
        };
        frame.render_widget(
            Paragraph::new(query_line).style(Style::new().bg(search_bg)),
            text_col,
        );

        if let Some((label, style)) = hint_text {
            app.hit_map.search_hint = Some(hint_col);
            frame.render_widget(
                Paragraph::new(Span::styled(label, style))
                    .alignment(Alignment::Right)
                    .style(Style::new().bg(search_bg)),
                hint_col,
            );
        }
    }

    // --- Right: Optional DEMO pill + username + circular vector profile avatar ---
    let mut right_end = right.x + right.width;
    let has_profile_icon = app.header_icons().and_then(|i| i.profile.as_ref()).is_some();

    if let Some(proto) = app.header_icons().and_then(|i| i.profile.as_ref()) {
        if right_end >= right.x + HEADER_ICON_COLS {
            let x = right_end - HEADER_ICON_COLS;
            frame.render_widget(
                Image::new(proto),
                Rect {
                    x,
                    y: right.y,
                    width: HEADER_ICON_COLS,
                    height: HEADER_ICON_ROWS,
                },
            );
            right_end = x.saturating_sub(1);
        }
    }

    let avail_w = right_end.saturating_sub(right.x);
    if avail_w >= 4 {
        let mut spans: Vec<Span> = Vec::new();
        if app.demo_mode && avail_w >= 20 {
            spans.push(Span::styled(
                " DEMO ",
                Style::new().bg(BG_SEARCH).fg(TEXT_MUTED),
            ));
            spans.push(Span::raw(" "));
        }
        if !has_profile_icon {
            spans.push(Span::styled("● ", Style::new().fg(SPOTIFY_GREEN)));
        }
        let used: usize = spans.iter().map(|s| s.content.chars().count()).sum();
        let name_budget = (avail_w as usize).saturating_sub(used);
        if name_budget > 0 {
            spans.push(Span::styled(
                truncate_ellipsis(&app.username, name_budget),
                Style::new().fg(TEXT_PRIMARY).bold(),
            ));
        }
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Right)
                .style(Style::new().bg(BG_CANVAS)),
            Rect {
                x: right.x,
                y: right.y + 1,
                width: avail_w,
                height: 1,
            },
        );
    }
}

fn panel_block<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    let border_color = if focused { SPOTIFY_GREEN } else { BORDER_SUBTLE };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border_color).bg(BG_PANEL))
        .style(Style::new().bg(BG_PANEL).fg(TEXT_PRIMARY))
        .title(title)
}

fn draw_sidebar(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.sidebar_area = Some(area);
    let lib_focused = app.focus == Focus::Sidebar;
    let lib_block = panel_block(Line::default(), lib_focused).padding(Padding::new(1, 1, 1, 0));
    let lib_inner = lib_block.inner(area);
    frame.render_widget(lib_block, area);

    if lib_inner.width < 8 || lib_inner.height < 4 {
        return;
    }

    let [header_area, filter_area, divider_area, list_area] =
        lib_inner.layout(&Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ]));

    // --- Internal Library Header: crisp vector 3-books icon + "Tu biblioteca" + count ---
    let [icon_col, _gap, title_col] = header_area.layout(&Layout::horizontal([
        Constraint::Length(SIDEBAR_ICON_COLS),
        Constraint::Length(1),
        Constraint::Fill(1),
    ]));

    let lib_icon = app.header_icons().and_then(|i| {
        if lib_focused {
            i.library_focused.as_ref()
        } else {
            i.library_idle.as_ref()
        }
    });
    if let Some(proto) = lib_icon {
        frame.render_widget(
            Image::new(proto),
            Rect {
                x: icon_col.x,
                y: icon_col.y,
                width: SIDEBAR_ICON_COLS,
                height: SIDEBAR_ICON_ROWS,
            },
        );
    } else {
        frame.render_widget(
            Paragraph::new(Span::styled(
                " ▤ ",
                Style::new()
                    .fg(if lib_focused { SPOTIFY_GREEN } else { TEXT_PRIMARY })
                    .bold(),
            ))
            .style(Style::new().bg(BG_PANEL)),
            icon_col,
        );
    }

    let title_fg = if lib_focused {
        SPOTIFY_GREEN
    } else {
        TEXT_PRIMARY
    };
    let count_label = format!("{} playlists", app.playlists.len());
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                truncate_ellipsis("Tu biblioteca", title_col.width as usize),
                Style::new().fg(title_fg).bold(),
            )),
            Line::from(Span::styled(
                truncate_ellipsis(&count_label, title_col.width as usize),
                Style::new().fg(TEXT_MUTED),
            )),
        ])
        .style(Style::new().bg(BG_PANEL)),
        title_col,
    );

    // --- Subtle filter pill row ---
    let chips = Line::from(vec![
        Span::styled(
            " Playlists ",
            Style::new().bg(Color::Rgb(42, 42, 42)).fg(TEXT_PRIMARY).bold(),
        ),
        Span::raw(" "),
        Span::styled(
            " Recientes ",
            Style::new().bg(Color::Rgb(26, 26, 26)).fg(TEXT_MUTED),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(chips).style(Style::new().bg(BG_PANEL)),
        filter_area,
    );

    // --- Hairline separator ---
    frame.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(divider_area.width as usize),
            Style::new().fg(Color::Rgb(32, 32, 32)),
        ))
        .style(Style::new().bg(BG_PANEL)),
        divider_area,
    );

    if app.playlists.is_empty() {
        frame.render_widget(
            Paragraph::new("Cargando playlists...")
                .style(Style::new().bg(BG_PANEL).fg(TEXT_MUTED)),
            list_area,
        );
        return;
    }

    // Reserve 1 column on right for a subtle scrollbar when list overflows
    let row_stride: u16 = 3;
    let visible_slots = ((list_area.height + 1) / row_stride).max(1) as usize;
    let total = app.playlists.len();
    let needs_scroll = total > visible_slots;
    let (cards_area, scroll_col) = if needs_scroll && list_area.width > 10 {
        let [c, s] = list_area.layout(&Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(1),
        ]));
        (c, Some(s))
    } else {
        (list_area, None)
    };

    let scroll_offset = if app.selected_playlist >= visible_slots {
        (app.selected_playlist + 1 - visible_slots).min(total.saturating_sub(visible_slots))
    } else {
        0
    };

    for (slot_idx, p_idx) in (scroll_offset..total).take(visible_slots).enumerate() {
        let y = cards_area.y + (slot_idx as u16) * row_stride;
        if y + 1 >= cards_area.y + cards_area.height {
            break;
        }
        let card_rect = Rect {
            x: cards_area.x,
            y,
            width: cards_area.width,
            height: 2,
        };
        app.hit_map.playlist_cards.push((card_rect, p_idx));

        let p = &app.playlists[p_idx];
        let is_active = p_idx == app.active_playlist && app.search_results_ids.is_none();
        let is_playing_here =
            p_idx == app.playing_playlist && app.is_playing && app.playing_track_id.is_some();
        let is_selected = lib_focused && p_idx == app.selected_playlist;

        let row_bg = if is_selected {
            Color::Rgb(40, 40, 40)
        } else if is_active {
            Color::Rgb(28, 28, 28)
        } else {
            BG_PANEL
        };

        frame.render_widget(Block::new().style(Style::new().bg(row_bg)), card_rect);

        let [_pad_l, thumb_col, _gap, text_col, status_col] =
            card_rect.layout(&Layout::horizontal([
                Constraint::Length(1),
                Constraint::Length(SIDEBAR_ICON_COLS),
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(2),
            ]));

        // 4x2 cover: real Spotify image -> vector Liked Songs / Playlist cover -> fallback tile
        if let Some(proto) = p.cover_url.as_deref().and_then(|u| app.sidebar_cover(u)) {
            frame.render_widget(Image::new(proto), thumb_col);
        } else if p.is_liked_collection {
            if let Some(proto) = app.header_icons().and_then(|i| i.liked_thumb.as_ref()) {
                frame.render_widget(Image::new(proto), thumb_col);
            } else {
                let tile = vec![
                    Line::from(Span::styled(
                        " ♥  ",
                        Style::new()
                            .bg(Color::Rgb(92, 64, 214))
                            .fg(TEXT_PRIMARY)
                            .bold(),
                    )),
                    Line::from(Span::styled("    ", Style::new().bg(Color::Rgb(66, 98, 196)))),
                ];
                frame.render_widget(Paragraph::new(tile), thumb_col);
            }
        } else if let Some(proto) = app.header_icons().and_then(|i| i.playlist_thumb.as_ref()) {
            frame.render_widget(Image::new(proto), thumb_col);
        } else {
            let tile_bg = Color::Rgb(36, 36, 36);
            let tile = vec![
                Line::from(Span::styled(
                    format!(" {}  ", p.icon),
                    Style::new().bg(tile_bg).fg(p.accent).bold(),
                )),
                Line::from(Span::styled("    ", Style::new().bg(tile_bg))),
            ];
            frame.render_widget(Paragraph::new(tile), thumb_col);
        }

        let max_chars = text_col.width as usize;
        let title_text = truncate_ellipsis(&p.name, max_chars);
        let subtitle_text = truncate_ellipsis(&app.playlist_subtitle(p_idx), max_chars);

        let title_style = if is_playing_here || is_active {
            Style::new().fg(SPOTIFY_GREEN).bold().bg(row_bg)
        } else {
            Style::new().fg(TEXT_PRIMARY).bg(row_bg)
        };
        let sub_style = Style::new().fg(TEXT_MUTED).bg(row_bg);

        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(title_text, title_style)),
                Line::from(Span::styled(subtitle_text, sub_style)),
            ])
            .style(Style::new().bg(row_bg)),
            text_col,
        );

        // Right-aligned subtle indicator: green ♪ when playing, subtle green dot when active
        let badge = if is_playing_here {
            Span::styled("♫ ", Style::new().fg(SPOTIFY_GREEN).bold().bg(row_bg))
        } else if is_active {
            Span::styled("● ", Style::new().fg(SPOTIFY_GREEN).bg(row_bg))
        } else {
            Span::styled("  ", Style::new().bg(row_bg))
        };
        frame.render_widget(
            Paragraph::new(vec![Line::from(badge), Line::from("")])
                .alignment(Alignment::Right)
                .style(Style::new().bg(row_bg)),
            status_col,
        );
    }

    // Subtle thin scrollbar track on the far right when overflowing
    if let Some(sc) = scroll_col {
        let h = sc.height as usize;
        if h > 0 && total > 0 {
            let thumb_h = ((visible_slots * h) / total).clamp(1, h);
            let max_off = total.saturating_sub(visible_slots).max(1);
            let thumb_top = (scroll_offset * (h.saturating_sub(thumb_h))) / max_off;
            let lines: Vec<Line> = (0..h)
                .map(|y| {
                    if y >= thumb_top && y < thumb_top + thumb_h {
                        Line::from(Span::styled("┃", Style::new().fg(Color::Rgb(82, 82, 82))))
                    } else {
                        Line::from(Span::styled("│", Style::new().fg(Color::Rgb(28, 28, 28))))
                    }
                })
                .collect();
            frame.render_widget(Paragraph::new(lines).style(Style::new().bg(BG_PANEL)), sc);
        }
    }
}

fn truncate_ellipsis(s: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let mut out: String = s.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn draw_main(frame: &mut Frame, area: Rect, app: &mut App) {
    let outer = panel_block(Line::default(), app.focus == Focus::Tracks);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let show_bar = app.is_search_mode() || app.detail_view.is_some();
    if show_bar {
        let [banner, tab_bar, content_area] = inner.layout(&Layout::vertical([
            Constraint::Length(8),
            Constraint::Length(2),
            Constraint::Fill(1),
        ]));
        draw_playlist_banner(frame, banner, app);
        draw_mode_tabs(frame, tab_bar, app);
        if app.showing_artists_list() {
            draw_artists_table(frame, content_area, app);
        } else if app.showing_albums_list() {
            draw_albums_table(frame, content_area, app);
        } else {
            draw_track_table(frame, content_area, app);
        }
    } else {
        let [banner, tracks_area] = inner.layout(&Layout::vertical([
            Constraint::Length(8),
            Constraint::Fill(1),
        ]));
        draw_playlist_banner(frame, banner, app);
        draw_track_table(frame, tracks_area, app);
    }
}

fn draw_mode_tabs(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.height < 2 || area.width < 12 {
        return;
    }
    let [row_area, div_area] = area.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
    ]));
    frame.render_widget(Block::new().style(Style::new().bg(BG_PANEL)), area);

    let pad_x = row_area.x.saturating_add(2);
    let max_x = row_area.x + row_area.width.saturating_sub(2);
    let mut cur_x = pad_x;

    if let Some(ref d) = app.detail_view {
        // Back button (" ← Volver ")
        let back_lbl = " ← Volver ";
        let back_w = back_lbl.chars().count() as u16;
        if cur_x + back_w <= max_x {
            let r = Rect {
                x: cur_x,
                y: row_area.y,
                width: back_w,
                height: 1,
            };
            app.hit_map.detail_back_btn = Some(r);
            frame.render_widget(
                Paragraph::new(Span::styled(
                    back_lbl,
                    Style::new().bg(Color::Rgb(34, 34, 34)).fg(TEXT_PRIMARY),
                )),
                r,
            );
            cur_x += back_w + 2;
        }

        if d.kind == DetailKind::Artist {
            let tabs = [
                (" Canciones ", false),
                (" Álbumes ", true),
            ];
            for (lbl, is_albums) in tabs {
                let w = lbl.chars().count() as u16;
                if cur_x + w > max_x {
                    break;
                }
                let active = app.detail_show_albums == is_albums;
                let style = if active {
                    Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold()
                } else {
                    Style::new().bg(Color::Rgb(34, 34, 34)).fg(TEXT_SECONDARY)
                };
                let r = Rect {
                    x: cur_x,
                    y: row_area.y,
                    width: w,
                    height: 1,
                };
                app.hit_map.detail_tabs.push((r, is_albums));
                frame.render_widget(Paragraph::new(Span::styled(lbl, style)), r);
                cur_x += w + 1;
            }
        }
    } else {
        let tabs = [
            (" Canciones ", SearchTab::Tracks),
            (" Artistas ", SearchTab::Artists),
            (" Álbumes ", SearchTab::Albums),
        ];
        for (lbl, tab) in tabs {
            let w = lbl.chars().count() as u16;
            if cur_x + w > max_x {
                break;
            }
            let active = app.search_tab == tab;
            let style = if active {
                Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold()
            } else {
                Style::new().bg(Color::Rgb(34, 34, 34)).fg(TEXT_SECONDARY)
            };
            let r = Rect {
                x: cur_x,
                y: row_area.y,
                width: w,
                height: 1,
            };
            app.hit_map.search_tabs.push((r, tab));
            frame.render_widget(Paragraph::new(Span::styled(lbl, style)), r);
            cur_x += w + 1;
        }
    }

    frame.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(div_area.width.saturating_sub(4) as usize),
            Style::new().fg(Color::Rgb(34, 34, 34)),
        ))
        .style(Style::new().bg(BG_PANEL)),
        Rect {
            x: div_area.x.saturating_add(2),
            y: div_area.y,
            width: div_area.width.saturating_sub(4),
            height: 1,
        },
    );
}

fn draw_artists_table(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.tracks_area = Some(area);
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));
    let table_inner = table_block.inner(area);

    if app.search_artists.is_empty() {
        let msg = app
            .status_message
            .as_deref()
            .unwrap_or("Sin artistas encontrados.");
        frame.render_widget(
            Paragraph::new(msg)
                .block(table_block)
                .style(Style::new().bg(BG_PANEL).fg(TEXT_SECONDARY)),
            area,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("#"),
        Cell::from("Artista"),
        Cell::from("Género"),
        Cell::from(Line::from("Abrir").alignment(Alignment::Right)),
    ])
    .style(
        Style::new()
            .fg(TEXT_MUTED)
            .add_modifier(Modifier::UNDERLINED),
    )
    .bottom_margin(1);

    let focused = app.focus == Focus::Tracks;
    let total = app.search_artists.len();
    let rows: Vec<Row> = app
        .search_artists
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let is_sel = focused && i == app.selected_result_row;
            let row_bg = if is_sel { BG_SELECTED } else { BG_PANEL };
            Row::new(vec![
                Cell::from(format!("{}", i + 1)).style(Style::new().fg(TEXT_SECONDARY)),
                Cell::from(a.name.as_str()).style(Style::new().fg(TEXT_PRIMARY).bold()),
                Cell::from(a.genres.as_str()).style(Style::new().fg(TEXT_SECONDARY)),
                Cell::from(Line::from("→").alignment(Alignment::Right))
                    .style(Style::new().fg(if is_sel { SPOTIFY_GREEN } else { TEXT_MUTED })),
            ])
            .style(Style::new().bg(row_bg))
        })
        .collect();

    let col_constraints = [
        Constraint::Length(3),
        Constraint::Fill(3),
        Constraint::Fill(2),
        Constraint::Length(6),
    ];
    let table = Table::new(rows, col_constraints)
        .header(header)
        .block(table_block)
        .column_spacing(2);

    let mut state = app.track_table_state.clone();
    state.select(Some(app.selected_result_row));
    frame.render_stateful_widget(table, area, &mut state);
    let offset = state.offset();
    app.track_table_state = state;

    let rows_start_y = table_inner.y.saturating_add(2);
    let rows_avail_h = table_inner.height.saturating_sub(2);
    for i in 0..rows_avail_h as usize {
        let idx = offset + i;
        if idx >= total {
            break;
        }
        app.hit_map.result_rows.push((
            Rect {
                x: table_inner.x,
                y: rows_start_y + i as u16,
                width: table_inner.width,
                height: 1,
            },
            idx,
        ));
    }
}

fn draw_albums_table(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.tracks_area = Some(area);
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));
    let table_inner = table_block.inner(area);

    let albums = app.visible_albums();
    if albums.is_empty() {
        let msg = app
            .status_message
            .as_deref()
            .unwrap_or("Sin álbumes encontrados.");
        frame.render_widget(
            Paragraph::new(msg)
                .block(table_block)
                .style(Style::new().bg(BG_PANEL).fg(TEXT_SECONDARY)),
            area,
        );
        return;
    }

    let header = Row::new(vec![
        Cell::from("#"),
        Cell::from("Álbum"),
        Cell::from("Artista"),
        Cell::from("Año"),
        Cell::from(Line::from("Pistas").alignment(Alignment::Right)),
    ])
    .style(
        Style::new()
            .fg(TEXT_MUTED)
            .add_modifier(Modifier::UNDERLINED),
    )
    .bottom_margin(1);

    let focused = app.focus == Focus::Tracks;
    let total = albums.len();
    let rows: Vec<Row> = albums
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let is_sel = focused && i == app.selected_result_row;
            let row_bg = if is_sel { BG_SELECTED } else { BG_PANEL };
            Row::new(vec![
                Cell::from(format!("{}", i + 1)).style(Style::new().fg(TEXT_SECONDARY)),
                Cell::from(a.name.as_str()).style(Style::new().fg(TEXT_PRIMARY).bold()),
                Cell::from(a.artist.as_str()).style(Style::new().fg(TEXT_SECONDARY)),
                Cell::from(a.year.as_str()).style(Style::new().fg(TEXT_MUTED)),
                Cell::from(Line::from(format!("{}", a.total_tracks)).alignment(Alignment::Right))
                    .style(Style::new().fg(TEXT_SECONDARY)),
            ])
            .style(Style::new().bg(row_bg))
        })
        .collect();

    let col_constraints = [
        Constraint::Length(3),
        Constraint::Fill(3),
        Constraint::Fill(2),
        Constraint::Length(6),
        Constraint::Length(7),
    ];
    let table = Table::new(rows, col_constraints)
        .header(header)
        .block(table_block)
        .column_spacing(2);

    let mut state = app.track_table_state.clone();
    state.select(Some(app.selected_result_row));
    frame.render_stateful_widget(table, area, &mut state);
    let offset = state.offset();
    app.track_table_state = state;

    let rows_start_y = table_inner.y.saturating_add(2);
    let rows_avail_h = table_inner.height.saturating_sub(2);
    for i in 0..rows_avail_h as usize {
        let idx = offset + i;
        if idx >= total {
            break;
        }
        app.hit_map.result_rows.push((
            Rect {
                x: table_inner.x,
                y: rows_start_y + i as u16,
                width: table_inner.width,
                height: 1,
            },
            idx,
        ));
    }
}

fn draw_playlist_banner(frame: &mut Frame, area: Rect, app: &mut App) {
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
        if let Some(ref d) = app.detail_view {
            let (badge, icon) = match d.kind {
                DetailKind::Album => ("ÁLBUM", "◎"),
                DetailKind::Artist => ("ARTISTA", "♪"),
            };
            (
                SPOTIFY_GREEN,
                icon,
                badge,
                d.title.clone(),
                d.subtitle.clone(),
                d.meta.clone(),
                d.track_ids.len(),
            )
        } else if app.is_search_mode() {
            let (badge, count) = match app.search_tab {
                SearchTab::Tracks => ("BÚSQUEDA GLOBAL · CANCIONES", app.visible_tracks().len()),
                SearchTab::Artists => ("BÚSQUEDA GLOBAL · ARTISTAS", app.search_artists.len()),
                SearchTab::Albums => ("BÚSQUEDA GLOBAL · ÁLBUMES", app.search_albums.len()),
            };
            (
                SPOTIFY_GREEN,
                "⌕",
                badge,
                format!("Resultados: \"{}\"", app.search_query),
                "Usa las pestañas o 1/2/3 para cambiar entre Canciones, Artistas y Álbumes"
                    .to_string(),
                "Spotify".to_string(),
                count,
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
    let play_btn_w = play_btn.chars().count() as u16;
    if meta_area.height >= 5 {
        let btn_y = meta_area.y + 4;
        app.hit_map.banner_play_btn = Some(Rect {
            x: meta_area.x,
            y: btn_y,
            width: play_btn_w.min(meta_area.width),
            height: 1,
        });
        let heart_x = meta_area.x + play_btn_w + 3;
        if heart_x < meta_area.x + meta_area.width {
            app.hit_map.banner_heart_btn = Some(Rect {
                x: heart_x,
                y: btn_y,
                width: 2.min((meta_area.x + meta_area.width).saturating_sub(heart_x)),
                height: 1,
            });
        }
    }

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

fn draw_track_table(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.tracks_area = Some(area);
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));
    let table_inner = table_block.inner(area);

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

    let visible_len = visible.len();
    let col_constraints = [
        Constraint::Length(3),
        Constraint::Fill(3),
        Constraint::Fill(2),
        Constraint::Length(2),
        Constraint::Length(6),
    ];
    let table = Table::new(rows, col_constraints)
        .header(header)
        .block(table_block)
        .column_spacing(2);

    let mut table_state = app.track_table_state.clone();
    table_state.select(Some(app.selected_track_row));
    frame.render_stateful_widget(table, area, &mut table_state);
    app.track_table_state = table_state;

    // Record exact hit rects for each visible row, its play/# cell, and its ♥ cell
    let offset = app.track_table_state.offset();
    // Header row (1) + bottom_margin (1) = 2 rows before first data row
    let rows_start_y = table_inner.y.saturating_add(2);
    let rows_avail_h = table_inner.height.saturating_sub(2);
    let [c_num, _c_title, _c_album, c_heart, _c_dur] =
        table_inner.layout(&Layout::horizontal(col_constraints).spacing(2));

    for i in 0..rows_avail_h as usize {
        let row_idx = offset + i;
        if row_idx >= visible_len {
            break;
        }
        let y = rows_start_y + i as u16;
        app.hit_map.track_rows.push((
            Rect {
                x: table_inner.x,
                y,
                width: table_inner.width,
                height: 1,
            },
            row_idx,
        ));
        app.hit_map.track_play_cells.push((
            Rect {
                x: c_num.x,
                y,
                width: c_num.width,
                height: 1,
            },
            row_idx,
        ));
        app.hit_map.track_heart_cells.push((
            Rect {
                x: c_heart.x,
                y,
                width: c_heart.width.max(2),
                height: 1,
            },
            row_idx,
        ));
    }
}

fn draw_now_playing_panel(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = panel_block(Line::default(), false).padding(Padding::new(1, 1, 1, 0));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 10 || inner.height < 6 {
        return;
    }

    let [art_area, info_area, queue_area] = inner.layout(&Layout::vertical([
        Constraint::Length(14.min(inner.height.saturating_sub(6))),
        Constraint::Length(4),
        Constraint::Fill(1),
    ]));

    // Large high-res cover image (kept crisp and centered)
    let img_w = art_area.width.min(28);
    let x_pad = art_area.width.saturating_sub(img_w) / 2;
    let cover_y = art_area.y;
    let cover_h = art_area.height.min(14);
    if let Some(proto) = app.active_now_playing_cover() {
        let img_rect = Rect {
            x: art_area.x + x_pad,
            y: cover_y,
            width: img_w,
            height: cover_h,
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
            Rect {
                x: art_area.x,
                y: cover_y,
                width: art_area.width,
                height: cover_h,
            },
        );
    }

    // Track metadata aligned cleanly with cover edges + right-aligned clickable ♥
    let meta_rect = Rect {
        x: info_area.x + x_pad,
        y: info_area.y + if info_area.height >= 5 { 1 } else { 0 },
        width: img_w,
        height: info_area.height.saturating_sub(if info_area.height >= 5 { 1 } else { 0 }),
    };
    if let Some(track) = app.playing_track() {
        let title_str = track.title.clone();
        let artist_str = track.artist.clone();
        let album_str = if track.year.is_empty() {
            track.album.clone()
        } else {
            format!("{} · {}", track.album, track.year)
        };
        let liked = track.liked;

        if meta_rect.height >= 1 {
            let [t_col, h_col] = Rect {
                height: 1,
                ..meta_rect
            }
            .layout(&Layout::horizontal([
                Constraint::Fill(1),
                Constraint::Length(2),
            ]));
            frame.render_widget(
                Paragraph::new(Span::styled(
                    truncate_ellipsis(&title_str, t_col.width as usize),
                    Style::new().fg(TEXT_PRIMARY).bold(),
                ))
                .style(Style::new().bg(BG_PANEL)),
                t_col,
            );
            app.hit_map.now_playing_heart = Some(h_col);
            frame.render_widget(
                Paragraph::new(Span::styled(
                    if liked { " ♥" } else { " ♡" },
                    Style::new().fg(if liked { SPOTIFY_GREEN } else { TEXT_MUTED }),
                ))
                .alignment(Alignment::Right)
                .style(Style::new().bg(BG_PANEL)),
                h_col,
            );
        }
        if meta_rect.height >= 2 {
            frame.render_widget(
                Paragraph::new(Span::styled(
                    truncate_ellipsis(&artist_str, meta_rect.width as usize),
                    Style::new().fg(TEXT_SECONDARY),
                ))
                .style(Style::new().bg(BG_PANEL)),
                Rect {
                    y: meta_rect.y + 1,
                    height: 1,
                    ..meta_rect
                },
            );
        }
        if meta_rect.height >= 3 {
            frame.render_widget(
                Paragraph::new(Span::styled(
                    truncate_ellipsis(&album_str, meta_rect.width as usize),
                    Style::new().fg(TEXT_MUTED),
                ))
                .style(Style::new().bg(BG_PANEL)),
                Rect {
                    y: meta_rect.y + 2,
                    height: 1,
                    ..meta_rect
                },
            );
        }
    } else {
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    "Sin reproducción",
                    Style::new().fg(TEXT_SECONDARY).bold(),
                )),
                Line::from(Span::styled(
                    "Elige una canción",
                    Style::new().fg(TEXT_MUTED),
                )),
            ])
            .style(Style::new().bg(BG_PANEL)),
            meta_rect,
        );
    }

    // Modern borderless elevated card for "A continuación"
    if queue_area.height < 3 {
        return;
    }
    let card_bg = Color::Rgb(24, 24, 24);
    let queue_card = Rect {
        x: queue_area.x + x_pad,
        y: queue_area.y,
        width: img_w,
        height: queue_area.height,
    };
    let top_pad = if queue_area.height >= 8 { 1 } else { 0 };
    let card_block = Block::new()
        .style(Style::new().bg(card_bg))
        .padding(Padding::new(1, 1, top_pad, 0));
    let queue_inner = card_block.inner(queue_card);
    frame.render_widget(card_block, queue_card);

    if queue_inner.height < 2 || queue_inner.width < 8 {
        return;
    }

    let [q_hdr, q_div, q_list] = queue_inner.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ]));

    let [qh_l, qh_r] = q_hdr.layout(&Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(5),
    ]));
    frame.render_widget(
        Paragraph::new(Span::styled(
            "A continuación",
            Style::new().fg(TEXT_PRIMARY).bold(),
        ))
        .style(Style::new().bg(card_bg)),
        qh_l,
    );
    frame.render_widget(
        Paragraph::new(Span::styled("Cola", Style::new().fg(TEXT_MUTED)))
            .alignment(Alignment::Right)
            .style(Style::new().bg(card_bg)),
        qh_r,
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            "─".repeat(q_div.width as usize),
            Style::new().fg(Color::Rgb(38, 38, 38)),
        ))
        .style(Style::new().bg(card_bg)),
        q_div,
    );

    let upcoming: Vec<(usize, String, String, u64)> = app
        .upcoming_tracks()
        .into_iter()
        .map(|t| (t.id, t.title.clone(), t.artist.clone(), t.duration_secs))
        .collect();

    if upcoming.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                "Cola vacía",
                Style::new().fg(TEXT_MUTED),
            ))
            .style(Style::new().bg(card_bg)),
            q_list,
        );
        return;
    }

    let mut cur_y = q_list.y;
    let max_y = q_list.y + q_list.height;
    for (i, (tid, title, artist, dur)) in upcoming.iter().enumerate() {
        if i > 0 {
            cur_y = cur_y.saturating_add(1);
        }
        if cur_y + 1 >= max_y {
            break;
        }
        let item_rect = Rect {
            x: q_list.x,
            y: cur_y,
            width: q_list.width,
            height: 2,
        };
        app.hit_map.queue_items.push((item_rect, *tid));

        let [idx_col, body_col, dur_col] = item_rect.layout(&Layout::horizontal([
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(5),
        ]));

        let idx_span = if i == 0 {
            Span::styled("▸", Style::new().fg(SPOTIFY_GREEN).bold())
        } else {
            Span::styled(format!("{}", i + 1), Style::new().fg(TEXT_MUTED))
        };
        frame.render_widget(
            Paragraph::new(vec![Line::from(idx_span), Line::from("")])
                .style(Style::new().bg(card_bg)),
            idx_col,
        );

        let title_style = if i == 0 {
            Style::new().fg(TEXT_PRIMARY).bold()
        } else {
            Style::new().fg(Color::Rgb(220, 220, 220))
        };
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    truncate_ellipsis(title, body_col.width as usize),
                    title_style,
                )),
                Line::from(Span::styled(
                    truncate_ellipsis(artist, body_col.width as usize),
                    Style::new().fg(TEXT_MUTED),
                )),
            ])
            .style(Style::new().bg(card_bg)),
            body_col,
        );

        frame.render_widget(
            Paragraph::new(vec![
                Line::from(Span::styled(
                    format_mm_ss(*dur),
                    Style::new().fg(TEXT_MUTED),
                )),
                Line::from(""),
            ])
            .alignment(Alignment::Right)
            .style(Style::new().bg(card_bg)),
            dur_col,
        );

        cur_y = cur_y.saturating_add(2);
    }
}

const BG_DOCK: Color = Color::Rgb(13, 13, 13);
const PROGRESS_GLOW: Color = Color::Rgb(92, 236, 142);
const PROGRESS_TRACK: Color = Color::Rgb(42, 42, 42);

fn draw_player_bar(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let spacious = area.height >= 6;
    let (scrubber_row, time_row, main_area, footer_row) = if spacious {
        let [scrubber, times, main, _pad, footer] = area.layout(&Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(1),
        ]));
        frame.render_widget(
            Block::new().style(Style::new().bg(BG_DOCK)),
            Rect {
                x: area.x,
                y: times.y,
                width: area.width,
                height: 4,
            },
        );
        frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), footer);
        (scrubber, Some(times), main, Some(footer))
    } else {
        let [scrubber, main, footer] = area.layout(&Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
        ]));
        frame.render_widget(Block::new().style(Style::new().bg(BG_DOCK)), main);
        frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), footer);
        (scrubber, None, main, Some(footer))
    };

    // --- Row 0: Full-width edge-to-edge progress scrubber ---
    let duration = app.playing_track().map(|t| t.duration_secs).unwrap_or(0);
    let ratio = if duration > 0 {
        (app.elapsed_secs / duration as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let w = scrubber_row.width as usize;
    let scrubber_line = if w >= 4 && duration > 0 {
        let knob_pos = ((ratio * (w - 1) as f64).round() as usize).min(w - 1);
        let glow_len = knob_pos.min(2);
        let solid_len = knob_pos.saturating_sub(glow_len);
        let rem_len = w.saturating_sub(knob_pos + 1);
        let main_color = if app.is_playing {
            SPOTIFY_GREEN
        } else {
            TEXT_SECONDARY
        };
        let glow_color = if app.is_playing {
            PROGRESS_GLOW
        } else {
            TEXT_PRIMARY
        };
        Line::from(vec![
            Span::styled("━".repeat(solid_len), Style::new().fg(main_color)),
            Span::styled("━".repeat(glow_len), Style::new().fg(glow_color)),
            Span::styled("●", Style::new().fg(TEXT_PRIMARY)),
            Span::styled("─".repeat(rem_len), Style::new().fg(PROGRESS_TRACK)),
        ])
    } else {
        Line::from(Span::styled(
            "─".repeat(w),
            Style::new().fg(PROGRESS_TRACK),
        ))
    };
    app.hit_map.scrubber_bar = Some(scrubber_row);
    frame.render_widget(
        Paragraph::new(scrubber_line).style(Style::new().bg(BG_CANVAS)),
        scrubber_row,
    );

    // --- Row 1 (spacious): Subtle elapsed / total timestamps tucked under progress edges ---
    let elapsed_str = format_mm_ss(app.elapsed_secs as u64);
    let total_str = format_mm_ss(duration);
    if let Some(t_row) = time_row {
        if t_row.width >= 16 {
            let [t_left, t_right] = t_row.layout(&Layout::horizontal([
                Constraint::Percentage(50),
                Constraint::Percentage(50),
            ]));
            frame.render_widget(
                Paragraph::new(Span::styled(
                    format!("  {elapsed_str}"),
                    Style::new().fg(TEXT_MUTED),
                ))
                .style(Style::new().bg(BG_DOCK)),
                t_left,
            );
            frame.render_widget(
                Paragraph::new(Span::styled(
                    format!("{total_str}  "),
                    Style::new().fg(TEXT_MUTED),
                ))
                .alignment(Alignment::Right)
                .style(Style::new().bg(BG_DOCK)),
                t_right,
            );
        }
    }

    // --- Rows 2-3: Main 3-column dock (Left & Right on rows 2-3, Center capsule spans rows 1-3 when spacious) ---
    let h_margin = if main_area.width >= 70 { 2 } else { 1 };
    let dock_inner = Rect {
        x: main_area.x + h_margin,
        y: main_area.y,
        width: main_area.width.saturating_sub(h_margin * 2),
        height: main_area.height,
    };
    if dock_inner.width == 0 {
        return;
    }

    let use_gfx_icons = dock_inner.width >= 56 && app.active_transport_icon().is_some();
    let center_w = if use_gfx_icons {
        TRANSPORT_COLS
    } else if dock_inner.width >= 48 {
        22
    } else {
        12
    };
    let [left, center, right] = dock_inner.layout(&Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(center_w),
        Constraint::Fill(1),
    ]));

    // Left: 4x2 cover + Track title ♥ + Artist · Album
    let accent = app
        .playlists
        .get(app.playing_playlist)
        .map(|p| p.accent)
        .unwrap_or(SPOTIFY_GREEN);

    let text_col = if left.width >= 14 {
        let [thumb_col, _gap, text_col] = left.layout(&Layout::horizontal([
            Constraint::Length(4),
            Constraint::Length(2),
            Constraint::Fill(1),
        ]));
        if let Some(proto) = app.active_player_cover() {
            frame.render_widget(Image::new(proto), thumb_col);
        } else {
            let (tile_bg, tile_fg) = if app.playing_track().is_some() {
                (Color::Rgb(24, 52, 34), accent)
            } else {
                (BG_ELEVATED, TEXT_MUTED)
            };
            let tile = vec![
                Line::from(Span::styled(
                    " ♫  ",
                    Style::new().fg(tile_fg).bg(tile_bg).bold(),
                )),
                Line::from(Span::styled("    ", Style::new().bg(tile_bg))),
            ];
            frame.render_widget(Paragraph::new(tile), thumb_col);
        }
        text_col
    } else {
        left
    };

    let text_w = text_col.width as usize;
    let mut player_heart_rect: Option<Rect> = None;
    let track_lines = if let Some(track) = app.playing_track() {
        let title_max = text_w.saturating_sub(3);
        let title_disp = truncate_ellipsis(&track.title, title_max);
        let heart_x = text_col.x + title_disp.chars().count() as u16 + 2;
        if heart_x < text_col.x + text_col.width {
            player_heart_rect = Some(Rect {
                x: heart_x,
                y: text_col.y,
                width: 2.min((text_col.x + text_col.width).saturating_sub(heart_x)),
                height: 1,
            });
        }
        let subtitle = if track.album.is_empty() {
            track.artist.clone()
        } else {
            format!("{}  ·  {}", track.artist, track.album)
        };
        vec![
            Line::from(vec![
                Span::styled(title_disp, Style::new().fg(TEXT_PRIMARY).bold()),
                Span::raw("  "),
                Span::styled(
                    if track.liked { "♥" } else { "♡" },
                    Style::new().fg(if track.liked { SPOTIFY_GREEN } else { TEXT_MUTED }),
                ),
            ]),
            Line::from(Span::styled(
                truncate_ellipsis(&subtitle, text_w),
                Style::new().fg(TEXT_SECONDARY),
            )),
        ]
    } else {
        vec![
            Line::from(Span::styled(
                truncate_ellipsis("Sin reproducción", text_w),
                Style::new().fg(TEXT_SECONDARY),
            )),
            Line::from(Span::styled(
                truncate_ellipsis("Elige una pista y pulsa Enter", text_w),
                Style::new().fg(TEXT_MUTED),
            )),
        ]
    };
    frame.render_widget(
        Paragraph::new(track_lines).style(Style::new().bg(BG_DOCK)),
        text_col,
    );
    app.hit_map.player_heart = player_heart_rect;

    // Center: High-res vector-rendered Spotify transport icons (via Kitty/Sixel/iTerm2/Halfblocks)
    // with clean Unicode fallback when no graphics protocol is active
    let has_track = app.playing_track().is_some();
    if use_gfx_icons {
        let img_rect = Rect {
            x: center.x,
            y: center.y,
            width: center.width.min(TRANSPORT_COLS),
            height: center.height.min(TRANSPORT_ROWS),
        };
        if let Some(proto) = app.active_transport_icon() {
            frame.render_widget(Image::new(proto), img_rect);
        }
        // 5 horizontal hit zones matching the 26-col vector transport layout
        let x0 = img_rect.x;
        let y0 = img_rect.y;
        let h = img_rect.height;
        app.hit_map.transport_shuffle = Some(Rect { x: x0, y: y0, width: 6, height: h });
        app.hit_map.transport_prev = Some(Rect { x: x0 + 6, y: y0, width: 5, height: h });
        app.hit_map.transport_play = Some(Rect { x: x0 + 11, y: y0, width: 5, height: h });
        app.hit_map.transport_next = Some(Rect { x: x0 + 16, y: y0, width: 5, height: h });
        app.hit_map.transport_repeat = Some(Rect { x: x0 + 21, y: y0, width: 5, height: h });
    } else {
        let [ctrl_row, sub_row] = center.layout(&Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
        ]));
        let shuffle_style = if app.shuffle {
            Style::new().fg(SPOTIFY_GREEN).bold()
        } else {
            Style::new().fg(TEXT_MUTED)
        };
        let repeat_style = if app.repeat {
            Style::new().fg(SPOTIFY_GREEN).bold()
        } else {
            Style::new().fg(TEXT_MUTED)
        };
        let skip_style = if has_track {
            Style::new().fg(TEXT_PRIMARY)
        } else {
            Style::new().fg(TEXT_MUTED)
        };
        let play_span = if app.is_playing {
            Span::styled("⏸", Style::new().fg(SPOTIFY_GREEN).bold())
        } else {
            Span::styled("▶", Style::new().fg(TEXT_PRIMARY).bold())
        };
        if center.width >= 20 {
            let controls = Line::from(vec![
                Span::styled("⇄", shuffle_style),
                Span::raw("   "),
                Span::styled("⏮", skip_style),
                Span::raw("   "),
                play_span,
                Span::raw("   "),
                Span::styled("⏭", skip_style),
                Span::raw("   "),
                Span::styled("↻", repeat_style),
            ]);
            frame.render_widget(
                Paragraph::new(controls)
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(BG_DOCK)),
                ctrl_row,
            );
            let pad = ctrl_row.width.saturating_sub(17) / 2;
            let bx = ctrl_row.x + pad;
            let by = ctrl_row.y;
            app.hit_map.transport_shuffle = Some(Rect { x: bx, y: by, width: 3, height: 1 });
            app.hit_map.transport_prev = Some(Rect { x: bx + 3, y: by, width: 4, height: 1 });
            app.hit_map.transport_play = Some(Rect { x: bx + 7, y: by, width: 3, height: 1 });
            app.hit_map.transport_next = Some(Rect { x: bx + 10, y: by, width: 4, height: 1 });
            app.hit_map.transport_repeat = Some(Rect { x: bx + 14, y: by, width: 3, height: 1 });
        } else {
            let controls = Line::from(vec![
                Span::styled("⏮", skip_style),
                Span::raw("  "),
                play_span,
                Span::raw("  "),
                Span::styled("⏭", skip_style),
            ]);
            frame.render_widget(
                Paragraph::new(controls)
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(BG_DOCK)),
                ctrl_row,
            );
            let pad = ctrl_row.width.saturating_sub(7) / 2;
            let bx = ctrl_row.x + pad;
            let by = ctrl_row.y;
            app.hit_map.transport_prev = Some(Rect { x: bx, y: by, width: 2, height: 1 });
            app.hit_map.transport_play = Some(Rect { x: bx + 2, y: by, width: 3, height: 1 });
            app.hit_map.transport_next = Some(Rect { x: bx + 5, y: by, width: 2, height: 1 });
        }
        if !spacious && duration > 0 {
            frame.render_widget(
                Paragraph::new(Span::styled(
                    format!("{elapsed_str} / {total_str}"),
                    Style::new().fg(TEXT_MUTED),
                ))
                .alignment(Alignment::Center)
                .style(Style::new().bg(BG_DOCK)),
                sub_row,
            );
        }
    }

    // Right: Animated audio spectrum + volume slider (row 0) & playing context (row 1)
    app.hit_map.volume_area = Some(right);
    let [vol_row, ctx_row] = right.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
    ]));

    let effective_vol = if app.muted { 0 } else { app.volume };
    let mut right_spans: Vec<Span> = Vec::new();

    if right.width >= 28 {
        const LEVELS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let animating = app.is_playing && !app.muted && has_track;
        let vol_scale = 0.35 + 0.65 * (effective_vol as f64 / 100.0);
        for i in 0..7usize {
            if animating {
                let t = app.elapsed_secs * 5.5;
                let phase = (i as f64) * 0.95;
                let wave = (t + phase).sin() * 0.5
                    + (t * 1.7 - phase * 1.3).cos() * 0.3
                    + (t * 2.9 + phase * 0.7).sin() * 0.2;
                let idx = ((((wave + 1.0) * 0.5) * vol_scale) * 7.0).round() as usize;
                let idx = idx.min(7);
                let color = match idx {
                    0..=2 => Color::Rgb(24, 130, 62),
                    3..=5 => SPOTIFY_GREEN,
                    _ => PROGRESS_GLOW,
                };
                right_spans.push(Span::styled(LEVELS[idx].to_string(), Style::new().fg(color)));
            } else {
                right_spans.push(Span::styled("▁", Style::new().fg(Color::Rgb(50, 50, 50))));
            }
        }
        right_spans.push(Span::styled(
            "  │  ",
            Style::new().fg(Color::Rgb(42, 42, 42)),
        ));
    }

    let slider_w = if right.width >= 20 {
        10
    } else if right.width >= 12 {
        6
    } else {
        0
    };
    if slider_w > 0 {
        let filled = ((effective_vol as usize) * slider_w + 50) / 100;
        let unfilled = slider_w.saturating_sub(filled);
        let fill_color = if app.muted { TEXT_MUTED } else { SPOTIFY_GREEN };
        right_spans.push(Span::styled(
            "━".repeat(filled),
            Style::new().fg(fill_color),
        ));
        right_spans.push(Span::styled(
            "─".repeat(unfilled),
            Style::new().fg(Color::Rgb(56, 56, 56)),
        ));
    }

    if app.muted {
        right_spans.push(Span::raw(" "));
        right_spans.push(Span::styled(
            " MUTE ",
            Style::new()
                .bg(Color::Rgb(62, 24, 24))
                .fg(Color::Rgb(240, 115, 115))
                .bold(),
        ));
    } else {
        right_spans.push(Span::styled(
            format!(" {:>3}%", effective_vol),
            Style::new().fg(TEXT_SECONDARY),
        ));
    }

    let mute_w: u16 = if app.muted { 7 } else { 5 };
    if vol_row.width >= mute_w {
        let mute_x = vol_row.x + vol_row.width - mute_w;
        app.hit_map.volume_mute = Some(Rect {
            x: mute_x,
            y: vol_row.y,
            width: mute_w,
            height: 1,
        });
        if slider_w > 0 && mute_x >= vol_row.x + slider_w as u16 {
            app.hit_map.volume_slider = Some(Rect {
                x: mute_x - slider_w as u16,
                y: vol_row.y,
                width: slider_w as u16,
                height: 1,
            });
        }
    }

    frame.render_widget(
        Paragraph::new(Line::from(right_spans))
            .alignment(Alignment::Right)
            .style(Style::new().bg(BG_DOCK)),
        vol_row,
    );

    let ctx_text = if app.muted {
        "Audio silenciado".to_string()
    } else if let Some(p) = app.playlists.get(app.playing_playlist) {
        if has_track {
            let state = if app.is_playing { "Sonando en" } else { "En pausa ·" };
            format!("{state} {}", p.name)
        } else {
            p.name.clone()
        }
    } else {
        String::new()
    };
    if !ctx_text.is_empty() {
        frame.render_widget(
            Paragraph::new(Span::styled(
                truncate_ellipsis(&ctx_text, ctx_row.width as usize),
                Style::new().fg(TEXT_MUTED),
            ))
            .alignment(Alignment::Right)
            .style(Style::new().bg(BG_DOCK)),
            ctx_row,
        );
    }

    // --- Bottom subtle keycap footer ---
    if let Some(f_row) = footer_row {
        let key_style = Style::new().fg(Color::Rgb(150, 150, 150));
        let lbl_style = Style::new().fg(Color::Rgb(82, 82, 82));
        let sep_style = Style::new().fg(Color::Rgb(46, 46, 46));

        let items: &[(&str, &str)] = if f_row.width >= 100 {
            &[
                ("␣", "Pausa"),
                ("n/p", "Pista"),
                ("←/→", "±5s"),
                ("+/-", "Vol"),
                ("m", "Mute"),
                ("f", "Me gusta"),
                ("s", "Aleat."),
                ("r", "Repetir"),
                ("/", "Buscar"),
                ("q", "Salir"),
            ]
        } else if f_row.width >= 60 {
            &[
                ("␣", "Pausa"),
                ("n/p", "Pista"),
                ("+/-", "Vol"),
                ("f", "Like"),
                ("/", "Buscar"),
                ("q", "Salir"),
            ]
        } else {
            &[("␣", "Play"), ("n/p", "Pista"), ("q", "Salir")]
        };

        let mut spans: Vec<Span> = Vec::new();
        for (idx, (k, lbl)) in items.iter().enumerate() {
            if idx > 0 {
                spans.push(Span::styled("  ·  ", sep_style));
            }
            spans.push(Span::styled(*k, key_style));
            spans.push(Span::raw(" "));
            spans.push(Span::styled(*lbl, lbl_style));
        }
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Center)
                .style(Style::new().bg(BG_CANVAS)),
            f_row,
        );
    }
}
