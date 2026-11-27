//! Right Now Playing panel: high-res 28x14 cover art, track metadata with
//! clickable like heart, and borderless "A continuación" upcoming queue card.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph};
use ratatui_image::Image;

use crate::app::{App, SPOTIFY_GREEN, format_mm_ss};

use super::{BG_PANEL, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, panel_block, truncate_ellipsis};

pub(super) fn draw_now_playing_panel(frame: &mut Frame, area: Rect, app: &mut App) {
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
                    app.t("now_playing.nothing_playing"),
                    Style::new().fg(TEXT_SECONDARY).bold(),
                )),
                Line::from(Span::styled(
                    app.t("now_playing.pick_a_track"),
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
            app.t("now_playing.up_next"),
            Style::new().fg(TEXT_PRIMARY).bold(),
        ))
        .style(Style::new().bg(card_bg)),
        qh_l,
    );
    frame.render_widget(
        Paragraph::new(Span::styled(app.t("now_playing.queue_badge"), Style::new().fg(TEXT_MUTED)))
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
                app.t("now_playing.queue_empty"),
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
