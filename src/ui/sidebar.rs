//! Left Library panel ("Tu biblioteca") with vector icon, playlist cards,
//! cover thumbnails, active playback badges, and thin overflow scrollbar.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph};
use ratatui_image::Image;

use crate::app::{App, Focus, SPOTIFY_GREEN};
use crate::player_icons::{SIDEBAR_ICON_COLS, SIDEBAR_ICON_ROWS};

use super::{BG_PANEL, TEXT_MUTED, TEXT_PRIMARY, panel_block, truncate_ellipsis};

pub(super) fn draw_sidebar(frame: &mut Frame, area: Rect, app: &mut App) {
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
    let lib_icon = app.header_icons().and_then(|i| {
        if lib_focused {
            i.library_focused.as_ref()
        } else {
            i.library_idle.as_ref()
        }
    });
    let icon_w = if lib_icon.is_some() {
        SIDEBAR_ICON_COLS
    } else {
        2
    };
    let [icon_col, _gap, title_col] = header_area.layout(&Layout::horizontal([
        Constraint::Length(icon_w),
        Constraint::Length(1),
        Constraint::Fill(1),
    ]));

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
                "▤",
                Style::new()
                    .fg(if lib_focused { SPOTIFY_GREEN } else { TEXT_PRIMARY })
                    .bold(),
            ))
            .alignment(Alignment::Center)
            .style(Style::new().bg(BG_PANEL)),
            Rect {
                x: icon_col.x,
                y: icon_col.y,
                width: icon_col.width,
                height: 1,
            },
        );
    }

    let title_fg = if lib_focused {
        SPOTIFY_GREEN
    } else {
        TEXT_PRIMARY
    };
    let count_label = app.tf(
        "library.playlists_count",
        &[("count", &app.playlists.len().to_string())],
    );
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                truncate_ellipsis(app.t("sidebar.your_library"), title_col.width as usize),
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
    let chips = Line::from(Span::styled(
        app.t("sidebar.playlists_chip"),
        Style::new().bg(Color::Rgb(42, 42, 42)).fg(TEXT_PRIMARY).bold(),
    ));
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
            Paragraph::new(app.t("sidebar.loading_playlists"))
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

        let has_gfx_thumb = p
            .cover_url
            .as_deref()
            .and_then(|u| app.sidebar_cover(u))
            .is_some()
            || (p.is_liked_collection
                && app.header_icons().and_then(|i| i.liked_thumb.as_ref()).is_some())
            || (!p.is_liked_collection
                && app.header_icons().and_then(|i| i.playlist_thumb.as_ref()).is_some());

        let thumb_w = if has_gfx_thumb { SIDEBAR_ICON_COLS } else { 2 };
        let [_pad_l, thumb_col, _gap, text_col, status_col] =
            card_rect.layout(&Layout::horizontal([
                Constraint::Length(1),
                Constraint::Length(thumb_w),
                Constraint::Length(1),
                Constraint::Fill(1),
                Constraint::Length(2),
            ]));

        // Cover: real Spotify image -> vector Liked Songs / Playlist cover -> clean Unicode emblem
        if let Some(proto) = p.cover_url.as_deref().and_then(|u| app.sidebar_cover(u)) {
            frame.render_widget(Image::new(proto), thumb_col);
        } else if p.is_liked_collection {
            if let Some(proto) = app.header_icons().and_then(|i| i.liked_thumb.as_ref()) {
                frame.render_widget(Image::new(proto), thumb_col);
            } else {
                frame.render_widget(
                    Paragraph::new(Span::styled(
                        "♥",
                        Style::new()
                            .fg(Color::Rgb(160, 132, 255))
                            .bg(row_bg)
                            .bold(),
                    ))
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(row_bg)),
                    Rect {
                        height: 1,
                        ..thumb_col
                    },
                );
            }
        } else if let Some(proto) = app.header_icons().and_then(|i| i.playlist_thumb.as_ref()) {
            frame.render_widget(Image::new(proto), thumb_col);
        } else {
            let (glyph, fg) = if is_playing_here {
                ("▸", SPOTIFY_GREEN)
            } else if is_active {
                ("♫", SPOTIFY_GREEN)
            } else {
                ("♫", TEXT_MUTED)
            };
            frame.render_widget(
                Paragraph::new(Span::styled(glyph, Style::new().fg(fg).bg(row_bg).bold()))
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(row_bg)),
                Rect {
                    height: 1,
                    ..thumb_col
                },
            );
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

