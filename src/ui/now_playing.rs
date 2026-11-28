//! Right Now Playing panel: high-res 28x14 cover art, track metadata with
//! clickable like heart, and borderless "A continuación" upcoming queue card.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};
use ratatui_image::Image;

use crate::app::{App, SPOTIFY_GREEN, format_mm_ss};
use crate::covers::blend_rgb;

use super::{BG_PANEL, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, panel_block, truncate_ellipsis};

pub(super) fn draw_now_playing_panel(frame: &mut Frame, area: Rect, app: &mut App) {
    let block = panel_block(Line::default(), false).padding(Padding::new(1, 1, 1, 0));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 10 || inner.height < 6 {
        return;
    }

    let has_cover = app.active_now_playing_cover().is_some();
    let art_target_h = if has_cover { 14 } else { 7 };
    let [art_area, info_area, queue_area] = inner.layout(&Layout::vertical([
        Constraint::Length(art_target_h.min(inner.height.saturating_sub(6))),
        Constraint::Length(4),
        Constraint::Fill(1),
    ]));

    // Large high-res cover image (or sleek minimalist visualizer card on text-only terminals)
    let img_w = art_area.width.min(28);
    let x_pad = art_area.width.saturating_sub(img_w) / 2;
    let cover_y = art_area.y;
    let cover_h = art_area.height.min(art_target_h);
    if let Some(proto) = app.active_now_playing_cover() {
        let img_rect = Rect {
            x: art_area.x + x_pad,
            y: cover_y,
            width: img_w,
            height: cover_h,
        };
        frame.render_widget(Image::new(proto), img_rect);
    } else {
        let card_rect = Rect {
            x: art_area.x + x_pad,
            y: cover_y,
            width: img_w,
            height: cover_h,
        };
        let accent = app.active_now_playing_accent().unwrap_or(SPOTIFY_GREEN);
        let card_bg = blend_rgb(
            (18, 18, 18),
            accent,
            if app.is_playing { 0.14 } else { 0.08 },
        );
        let border_fg = blend_rgb(
            (38, 38, 38),
            accent,
            if app.is_playing { 0.65 } else { 0.35 },
        );
        let card = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(border_fg).bg(card_bg))
            .style(Style::new().bg(card_bg));
        let card_inner = card.inner(card_rect);
        frame.render_widget(card, card_rect);

        if card_inner.width >= 6 && card_inner.height >= 3 {
            let (badge_dot, badge_label, badge_fg) = if app.is_playing {
                ("● ", app.t("now_playing.status_playing"), accent)
            } else if app.playing_track().is_some() {
                ("○ ", app.t("now_playing.status_paused"), TEXT_SECONDARY)
            } else {
                ("○ ", "SPOTUIFY", TEXT_MUTED)
            };

            const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
            let bar_count = ((card_inner.width.saturating_sub(4)) / 2).clamp(5, 11) as usize;
            let mut wave_spans: Vec<Span> = Vec::with_capacity(bar_count * 2);
            let t = app.elapsed_secs * 5.0;
            let peak_fg = blend_rgb((255, 255, 255), accent, 0.55);
            let idle_bar_fg = blend_rgb((40, 40, 40), accent, 0.28);
            for i in 0..bar_count {
                if i > 0 {
                    wave_spans.push(Span::raw(" "));
                }
                if app.is_playing {
                    let phase = (i as f64) * 0.85 + t;
                    let v = (phase.sin() * 0.5 + 0.5) * 0.65
                        + ((phase * 1.7 + 1.1).cos() * 0.5 + 0.5) * 0.35;
                    let idx = ((v * 7.0).round() as usize).min(7);
                    let fg = if idx >= 5 { peak_fg } else { accent };
                    wave_spans.push(Span::styled(BARS[idx].to_string(), Style::new().fg(fg)));
                } else {
                    wave_spans.push(Span::styled("▁", Style::new().fg(idle_bar_fg)));
                }
            }

            let album_label = app
                .playing_track()
                .map(|tr| truncate_ellipsis(&tr.album, card_inner.width.saturating_sub(2) as usize))
                .unwrap_or_default();

            let mut lines = vec![
                Line::from(vec![
                    Span::styled(badge_dot, Style::new().fg(badge_fg).bold()),
                    Span::styled(badge_label, Style::new().fg(badge_fg).bold()),
                ]),
                Line::default(),
                Line::from(wave_spans),
            ];
            if card_inner.height >= 5 && !album_label.is_empty() {
                lines.push(Line::default());
                lines.push(Line::from(Span::styled(
                    album_label,
                    Style::new().fg(TEXT_MUTED),
                )));
            }
            frame.render_widget(
                Paragraph::new(lines)
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(card_bg)),
                card_inner,
            );
        }
    }

    // Track metadata aligned cleanly with cover edges + right-aligned clickable ♥
    let meta_rect = Rect {
        x: info_area.x + x_pad,
        y: info_area.y + if info_area.height >= 5 { 1 } else { 0 },
        width: img_w,
        height: info_area
            .height
            .saturating_sub(if info_area.height >= 5 { 1 } else { 0 }),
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
        Paragraph::new(Span::styled(
            app.t("now_playing.queue_badge"),
            Style::new().fg(TEXT_MUTED),
        ))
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
