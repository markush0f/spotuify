//! Bottom playback dock: edge-to-edge progress scrubber, track thumbnail,
//! vector/Unicode transport controls, live animated equalizer, and volume slider.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};
use ratatui_image::Image;

use crate::app::{App, SPOTIFY_GREEN, format_mm_ss};
use crate::covers::blend_rgb;
use crate::player_icons::{TRANSPORT_COLS, TRANSPORT_ROWS};

use super::{
    BG_CANVAS, BG_PANEL, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, truncate_ellipsis,
};

const BG_DOCK: Color = Color::Rgb(13, 13, 13);
const PROGRESS_TRACK: Color = Color::Rgb(42, 42, 42);

pub(super) fn draw_player_bar(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.width == 0 || area.height == 0 {
        return;
    }

    let spacious = area.height >= 6;
    let use_gfx_icons = area.width >= 60 && app.active_transport_icon().is_some();
    let duration = app.playing_track().map(|t| t.duration_secs).unwrap_or(0);
    let ratio = if duration > 0 {
        (app.elapsed_secs / duration as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let elapsed_str = format_mm_ss(app.elapsed_secs as u64);
    let total_str = format_mm_ss(duration);
    let bar_accent = if app.active_player_cover().is_none() {
        app.active_player_accent().unwrap_or(SPOTIFY_GREEN)
    } else {
        SPOTIFY_GREEN
    };

    // In spacious non-graphics mode, render a sleek rounded Spotify-style player card
    // matching the Sidebar / Main / Now Playing panels above.
    let (dock_bg, main_area, scrubber_row, inline_timestamps, footer_row) =
        if spacious && !use_gfx_icons {
            let [card_area, footer] = area.layout(&Layout::vertical([
                Constraint::Length(5),
                Constraint::Length(1),
            ]));
            let border_fg = if app.is_playing {
                blend_rgb((42, 42, 42), bar_accent, 0.45)
            } else {
                BORDER_SUBTLE
            };
            let card = Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(border_fg).bg(BG_PANEL))
                .style(Style::new().bg(BG_PANEL));
            let card_inner = card.inner(card_area);
            frame.render_widget(card, card_area);
            frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), footer);

            let [top_main, progress_row] = card_inner.layout(&Layout::vertical([
                Constraint::Length(2),
                Constraint::Length(1),
            ]));
            (BG_PANEL, top_main, progress_row, true, Some(footer))
        } else if spacious {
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

            if times.width >= 16 {
                let [t_left, t_right] = times.layout(&Layout::horizontal([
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
            (BG_DOCK, main, scrubber, false, Some(footer))
        } else {
            let [scrubber, main, footer] = area.layout(&Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(2),
                Constraint::Length(1),
            ]));
            frame.render_widget(Block::new().style(Style::new().bg(BG_DOCK)), main);
            frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), footer);
            (BG_DOCK, main, scrubber, false, Some(footer))
        };

    // --- Progress scrubber ---
    let render_scrubber = |frame: &mut Frame, bar_rect: Rect, bg: Color| {
        let w = bar_rect.width as usize;
        let line = if w >= 4 && duration > 0 {
            let knob_pos = ((ratio * (w - 1) as f64).round() as usize).min(w - 1);
            let glow_len = knob_pos.min(2);
            let solid_len = knob_pos.saturating_sub(glow_len);
            let rem_len = w.saturating_sub(knob_pos + 1);
            let main_color = if app.is_playing {
                bar_accent
            } else {
                TEXT_SECONDARY
            };
            let glow_color = if app.is_playing {
                blend_rgb((255, 255, 255), bar_accent, 0.55)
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
            Line::from(Span::styled("─".repeat(w), Style::new().fg(PROGRESS_TRACK)))
        };
        frame.render_widget(Paragraph::new(line).style(Style::new().bg(bg)), bar_rect);
    };

    if inline_timestamps && scrubber_row.width >= 20 {
        let h_pad = if scrubber_row.width >= 60 { 2 } else { 1 };
        let padded = Rect {
            x: scrubber_row.x + h_pad,
            y: scrubber_row.y,
            width: scrubber_row.width.saturating_sub(h_pad * 2),
            height: 1,
        };
        let [t_l, bar_r, t_r] = padded.layout(&Layout::horizontal([
            Constraint::Length(7),
            Constraint::Fill(1),
            Constraint::Length(7),
        ]));
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!("{elapsed_str}  "),
                Style::new().fg(TEXT_MUTED),
            ))
            .style(Style::new().bg(dock_bg)),
            t_l,
        );
        app.hit_map.scrubber_bar = Some(bar_r);
        render_scrubber(frame, bar_r, dock_bg);
        frame.render_widget(
            Paragraph::new(Span::styled(
                format!("  {total_str}"),
                Style::new().fg(TEXT_MUTED),
            ))
            .alignment(Alignment::Right)
            .style(Style::new().bg(dock_bg)),
            t_r,
        );
    } else {
        app.hit_map.scrubber_bar = Some(scrubber_row);
        render_scrubber(
            frame,
            scrubber_row,
            if inline_timestamps {
                dock_bg
            } else {
                BG_CANVAS
            },
        );
    }

    // --- Main 3-column dock ---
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

    let center_w = if use_gfx_icons {
        TRANSPORT_COLS
    } else if dock_inner.width >= 48 {
        24
    } else {
        14
    };
    let [left, center, right] = dock_inner.layout(&Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(center_w),
        Constraint::Fill(1),
    ]));

    // Left: 4x2 cover (or clean vertical accent bar) + Track title ♥ + Artist · Album
    let text_col = if left.width >= 14 {
        if let Some(proto) = app.active_player_cover() {
            let [thumb_col, _gap, text_col] = left.layout(&Layout::horizontal([
                Constraint::Length(4),
                Constraint::Length(2),
                Constraint::Fill(1),
            ]));
            frame.render_widget(Image::new(proto), thumb_col);
            text_col
        } else {
            let [accent_col, _gap, text_col] = left.layout(&Layout::horizontal([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Fill(1),
            ]));
            let bar_fg = if app.playing_track().is_some() {
                bar_accent
            } else {
                Color::Rgb(46, 46, 46)
            };
            let tile = vec![
                Line::from(Span::styled("┃", Style::new().fg(bar_fg))),
                Line::from(Span::styled("┃", Style::new().fg(bar_fg))),
            ];
            frame.render_widget(
                Paragraph::new(tile).style(Style::new().bg(dock_bg)),
                accent_col,
            );
            text_col
        }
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
                    Style::new().fg(if track.liked {
                        SPOTIFY_GREEN
                    } else {
                        TEXT_MUTED
                    }),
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
                truncate_ellipsis(app.t("now_playing.nothing_playing"), text_w),
                Style::new().fg(TEXT_SECONDARY),
            )),
            Line::from(Span::styled(
                truncate_ellipsis(app.t("player_bar.pick_track_enter"), text_w),
                Style::new().fg(TEXT_MUTED),
            )),
        ]
    };
    frame.render_widget(
        Paragraph::new(track_lines).style(Style::new().bg(dock_bg)),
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
        app.hit_map.transport_shuffle = Some(Rect {
            x: x0,
            y: y0,
            width: 6,
            height: h,
        });
        app.hit_map.transport_prev = Some(Rect {
            x: x0 + 6,
            y: y0,
            width: 5,
            height: h,
        });
        app.hit_map.transport_play = Some(Rect {
            x: x0 + 11,
            y: y0,
            width: 5,
            height: h,
        });
        app.hit_map.transport_next = Some(Rect {
            x: x0 + 16,
            y: y0,
            width: 5,
            height: h,
        });
        app.hit_map.transport_repeat = Some(Rect {
            x: x0 + 21,
            y: y0,
            width: 5,
            height: h,
        });
    } else {
        let [ctrl_row, sub_row] = center.layout(&Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
        ]));
        let shuffle_style = if app.shuffle {
            Style::new().fg(bar_accent).bold()
        } else {
            Style::new().fg(TEXT_MUTED)
        };
        let repeat_style = if app.repeat {
            Style::new().fg(bar_accent).bold()
        } else {
            Style::new().fg(TEXT_MUTED)
        };
        let skip_style = if has_track {
            Style::new().fg(TEXT_PRIMARY)
        } else {
            Style::new().fg(TEXT_MUTED)
        };
        let play_pill = if app.is_playing {
            Span::styled(" ‖ ", Style::new().bg(bar_accent).fg(BG_CANVAS).bold())
        } else if has_track {
            Span::styled(" ▸ ", Style::new().bg(TEXT_PRIMARY).fg(BG_CANVAS).bold())
        } else {
            Span::styled(
                " ▸ ",
                Style::new().bg(Color::Rgb(42, 42, 42)).fg(TEXT_MUTED),
            )
        };
        if center.width >= 22 {
            // 19 cols total: "⇄   «   [ ▸ ]   »   ↻"
            let controls = Line::from(vec![
                Span::styled("⇄", shuffle_style),
                Span::raw("   "),
                Span::styled("«", skip_style),
                Span::raw("   "),
                play_pill,
                Span::raw("   "),
                Span::styled("»", skip_style),
                Span::raw("   "),
                Span::styled("↻", repeat_style),
            ]);
            frame.render_widget(
                Paragraph::new(controls)
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(dock_bg)),
                ctrl_row,
            );
            let pad = ctrl_row.width.saturating_sub(19) / 2;
            let bx = ctrl_row.x + pad;
            let by = ctrl_row.y;
            app.hit_map.transport_shuffle = Some(Rect {
                x: bx,
                y: by,
                width: 3,
                height: 1,
            });
            app.hit_map.transport_prev = Some(Rect {
                x: bx + 3,
                y: by,
                width: 4,
                height: 1,
            });
            app.hit_map.transport_play = Some(Rect {
                x: bx + 7,
                y: by,
                width: 5,
                height: 1,
            });
            app.hit_map.transport_next = Some(Rect {
                x: bx + 12,
                y: by,
                width: 4,
                height: 1,
            });
            app.hit_map.transport_repeat = Some(Rect {
                x: bx + 16,
                y: by,
                width: 3,
                height: 1,
            });

            if spacious && (app.shuffle || app.repeat) {
                let dots = Line::from(vec![
                    Span::styled(
                        if app.shuffle { "•" } else { " " },
                        Style::new().fg(bar_accent),
                    ),
                    Span::raw("                 "),
                    Span::styled(
                        if app.repeat { "•" } else { " " },
                        Style::new().fg(bar_accent),
                    ),
                ]);
                frame.render_widget(
                    Paragraph::new(dots)
                        .alignment(Alignment::Center)
                        .style(Style::new().bg(dock_bg)),
                    sub_row,
                );
            }
        } else {
            let controls = Line::from(vec![
                Span::styled("«", skip_style),
                Span::raw("  "),
                play_pill,
                Span::raw("  "),
                Span::styled("»", skip_style),
            ]);
            frame.render_widget(
                Paragraph::new(controls)
                    .alignment(Alignment::Center)
                    .style(Style::new().bg(dock_bg)),
                ctrl_row,
            );
            let pad = ctrl_row.width.saturating_sub(9) / 2;
            let bx = ctrl_row.x + pad;
            let by = ctrl_row.y;
            app.hit_map.transport_prev = Some(Rect {
                x: bx,
                y: by,
                width: 2,
                height: 1,
            });
            app.hit_map.transport_play = Some(Rect {
                x: bx + 2,
                y: by,
                width: 5,
                height: 1,
            });
            app.hit_map.transport_next = Some(Rect {
                x: bx + 7,
                y: by,
                width: 2,
                height: 1,
            });
        }
        if !spacious && duration > 0 {
            frame.render_widget(
                Paragraph::new(Span::styled(
                    format!("{elapsed_str} / {total_str}"),
                    Style::new().fg(TEXT_MUTED),
                ))
                .alignment(Alignment::Center)
                .style(Style::new().bg(dock_bg)),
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

    if use_gfx_icons && right.width >= 28 {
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
                    0..=2 => blend_rgb((18, 18, 18), bar_accent, 0.55),
                    3..=5 => bar_accent,
                    _ => blend_rgb((255, 255, 255), bar_accent, 0.55),
                };
                right_spans.push(Span::styled(
                    LEVELS[idx].to_string(),
                    Style::new().fg(color),
                ));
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
    if !use_gfx_icons && right.width >= 20 {
        right_spans.push(Span::styled(
            app.t("player_bar.volume_label"),
            Style::new().fg(TEXT_MUTED),
        ));
    }
    if slider_w > 0 {
        let filled = ((effective_vol as usize) * slider_w + 50) / 100;
        let unfilled = slider_w.saturating_sub(filled);
        let fill_color = if app.muted { TEXT_MUTED } else { bar_accent };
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
            .style(Style::new().bg(dock_bg)),
        vol_row,
    );

    let lang = app.lang;
    let ctx_text = if app.muted {
        lang.t("player_bar.audio_muted").to_string()
    } else if let Some(p) = app.playlists.get(app.playing_playlist) {
        if has_track {
            let state = if app.is_playing {
                lang.t("player_bar.playing_from")
            } else {
                lang.t("player_bar.paused_prefix")
            };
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
            .style(Style::new().bg(dock_bg)),
            ctx_row,
        );
    }

    // --- Bottom subtle keycap footer ---
    if let Some(f_row) = footer_row {
        let key_style = Style::new().fg(Color::Rgb(150, 150, 150));
        let lbl_style = Style::new().fg(Color::Rgb(82, 82, 82));
        let sep_style = Style::new().fg(Color::Rgb(46, 46, 46));

        let footer_width = |list: &[(String, String)]| -> usize {
            list.iter()
                .enumerate()
                .map(|(i, (k, l))| {
                    (if i > 0 { 5 } else { 0 }) + k.chars().count() + 1 + l.chars().count()
                })
                .sum()
        };
        let avail = f_row.width as usize;
        let wide = lang.pairs("player_bar.footer_wide");
        let medium = lang.pairs("player_bar.footer_medium");
        let compact = lang.pairs("player_bar.footer_compact");
        let items: &[(String, String)] = if footer_width(wide) <= avail {
            wide
        } else if footer_width(medium) <= avail {
            medium
        } else {
            compact
        };

        let mut spans: Vec<Span> = Vec::new();
        for (idx, (k, lbl)) in items.iter().enumerate() {
            if idx > 0 {
                spans.push(Span::styled("  ·  ", sep_style));
            }
            spans.push(Span::styled(k.as_str(), key_style));
            spans.push(Span::raw(" "));
            spans.push(Span::styled(lbl.as_str(), lbl_style));
        }
        frame.render_widget(
            Paragraph::new(Line::from(spans))
                .alignment(Alignment::Center)
                .style(Style::new().bg(BG_CANVAS)),
            f_row,
        );
    }
}
