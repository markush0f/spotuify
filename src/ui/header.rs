//! Full-width 3-row top header bar (embedded logo, `SPOTUIFY`, nav chevrons,
//! Home button, live search pill, and user profile badge).

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};
use ratatui_image::Image;

use crate::app::{App, Focus, SPOTIFY_GREEN};
use crate::player_icons::{
    HEADER_ICON_COLS, HEADER_ICON_ROWS, HEADER_NAV_COLS, HEADER_SEARCH_ICON_COLS,
    HEADER_SEARCH_ICON_ROWS,
};

use super::{
    BG_CANVAS, BG_CHIP, BG_SEARCH, BG_SEARCH_FOCUSED, BORDER_SEARCH, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, truncate_ellipsis,
};

pub(super) fn draw_header(frame: &mut Frame, area: Rect, app: &mut App) {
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
                "SPOTUIFY",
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
    } else if left_x + 6 <= left_end {
        let r = Rect {
            x: left_x,
            y: left.y + 1,
            width: 6,
            height: 1,
        };
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" ‹ ", Style::new().bg(BG_SEARCH).fg(TEXT_SECONDARY).bold()),
                Span::styled(" › ", Style::new().bg(BG_SEARCH).fg(TEXT_SECONDARY).bold()),
            ]))
            .style(Style::new().bg(BG_CANVAS)),
            r,
        );
        nav_rect = Some(r);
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
            let home_fg = if searching {
                TEXT_SECONDARY
            } else {
                SPOTIFY_GREEN
            };
            let home_border = if searching {
                BORDER_SEARCH
            } else {
                SPOTIFY_GREEN
            };
            let home_block = Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(home_border).bg(BG_SEARCH))
                .style(Style::new().bg(BG_SEARCH));
            let home_inner = home_block.inner(home_col);
            frame.render_widget(home_block, home_col);
            if home_inner.height >= 1 {
                frame.render_widget(
                    Paragraph::new(Span::styled("⌂", Style::new().fg(home_fg).bold()))
                        .alignment(Alignment::Center)
                        .style(Style::new().bg(BG_SEARCH)),
                    home_inner,
                );
            }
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
                    Some((
                        app.t("header.search_hint_submit"),
                        Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold(),
                    ))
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
                truncate_ellipsis(app.t("header.search_placeholder"), max_q),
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
    let has_profile_icon = app
        .header_icons()
        .and_then(|i| i.profile.as_ref())
        .is_some();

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
        if let Some(ref ver) = app.update_available {
            if avail_w >= 20 {
                spans.push(Span::styled(
                    format!(" ↑ v{ver} "),
                    Style::new().bg(BG_CHIP).fg(SPOTIFY_GREEN).bold(),
                ));
                spans.push(Span::raw(" "));
            }
        }
        if app.demo_mode && avail_w >= 20 && !app.username.eq_ignore_ascii_case("demo") {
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
