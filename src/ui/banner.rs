//! Main content frame: playlist/artist/album hero banner and interactive mode tabs.

use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};
use ratatui::Frame;
use ratatui_image::Image;

use crate::app::{format_total_duration, App, DetailKind, Focus, SearchTab, SPOTIFY_GREEN};
use crate::covers::blend_rgb;

use super::{panel_block, tables, BG_BANNER, BG_CANVAS, BG_PANEL, TEXT_PRIMARY, TEXT_SECONDARY};

pub(super) fn draw_main(frame: &mut Frame, area: Rect, app: &mut App) {
    let outer = panel_block(Line::default(), app.focus == Focus::Tracks);
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let show_bar = app.is_search_mode() || app.detail_view.is_some();
    let (banner_h, tab_h) = main_chrome(inner.height, show_bar);
    if banner_h > 0 && tab_h > 0 {
        let [banner, tab_bar, content_area] = inner.layout(&Layout::vertical([
            Constraint::Length(banner_h),
            Constraint::Length(tab_h),
            Constraint::Fill(1),
        ]));
        draw_playlist_banner(frame, banner, app);
        draw_mode_tabs(frame, tab_bar, app);
        draw_list(frame, content_area, app);
    } else if banner_h > 0 {
        let [banner, content_area] = inner.layout(&Layout::vertical([
            Constraint::Length(banner_h),
            Constraint::Fill(1),
        ]));
        draw_playlist_banner(frame, banner, app);
        draw_list(frame, content_area, app);
    } else if tab_h > 0 {
        let [tab_bar, content_area] = inner.layout(&Layout::vertical([
            Constraint::Length(tab_h),
            Constraint::Fill(1),
        ]));
        draw_mode_tabs(frame, tab_bar, app);
        draw_list(frame, content_area, app);
    } else {
        draw_list(frame, inner, app);
    }
}

fn draw_list(frame: &mut Frame, area: Rect, app: &mut App) {
    if app.showing_artists_list() {
        tables::draw_artists_table(frame, area, app);
    } else if app.showing_albums_list() {
        tables::draw_albums_table(frame, area, app);
    } else {
        tables::draw_track_table(frame, area, app);
    }
}

/// Keep list chrome plus two tracks when the terminal is short. Banner shrinks first.
fn main_chrome(inner_h: u16, with_tabs: bool) -> (u16, u16) {
    let tabs = if with_tabs && inner_h >= 6 { 2 } else { 0 };
    let rest = inner_h.saturating_sub(tabs);
    let list_floor = 6.min(rest);
    let room = rest.saturating_sub(list_floor);
    let banner = if room >= 8 {
        8
    } else if room >= 5 {
        5
    } else if room >= 3 {
        3
    } else {
        0
    };
    (banner, tabs)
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

    let lang = app.lang;
    if let Some(ref d) = app.detail_view {
        // Back button (" ← Back " / " ← Volver ")
        let back_lbl = lang.t("banner.back_btn");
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
                (lang.t("banner.tab_tracks"), false),
                (lang.t("banner.tab_albums"), true),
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
            (lang.t("banner.tab_tracks"), SearchTab::Tracks),
            (lang.t("banner.tab_artists"), SearchTab::Artists),
            (lang.t("banner.tab_albums"), SearchTab::Albums),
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

fn draw_playlist_banner(frame: &mut Frame, area: Rect, app: &mut App) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let has_banner_cover = app.active_banner_cover().is_some();
    let dyn_accent = if has_banner_cover {
        None
    } else {
        app.active_banner_accent()
    };
    let banner_bg = dyn_accent
        .map(|c| blend_rgb((18, 18, 18), c, 0.16))
        .unwrap_or(BG_BANNER);

    let h_pad = if area.width < 40 { 1 } else { 2 };
    let v_pad = if area.height <= 3 { 0 } else { 1 };
    let banner_block = Block::new()
        .style(Style::new().bg(banner_bg))
        .padding(Padding::new(h_pad, h_pad, v_pad, 0));
    let inner = banner_block.inner(area);
    frame.render_widget(banner_block, area);

    let cover_w = if inner.width >= 52 {
        14
    } else if inner.width >= 36 {
        8
    } else {
        0
    };
    let (cover_area, meta_area) = if cover_w == 0 {
        (Rect::default(), inner)
    } else {
        let [cover_area, meta_area] = inner.layout(&Layout::horizontal([
            Constraint::Length(cover_w),
            Constraint::Fill(1),
        ]));
        (cover_area, meta_area)
    };

    let lang = app.lang;
    let (accent, icon, badge, title, description, owner, count) =
        if let Some(ref d) = app.detail_view {
            let (badge, icon) = match d.kind {
                DetailKind::Album => (lang.t("banner.badge_album"), "◎"),
                DetailKind::Artist => (lang.t("banner.badge_artist"), "♪"),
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
                SearchTab::Tracks => (
                    lang.t("banner.badge_search_tracks"),
                    app.visible_tracks().len(),
                ),
                SearchTab::Artists => (
                    lang.t("banner.badge_search_artists"),
                    app.search_artists.len(),
                ),
                SearchTab::Albums => (
                    lang.t("banner.badge_search_albums"),
                    app.search_albums.len(),
                ),
            };
            (
                SPOTIFY_GREEN,
                "⌕",
                badge,
                lang.tf("search.results_title", &[("query", &app.search_query)]),
                lang.t("banner.search_banner_desc").to_string(),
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
                lang.t("banner.badge_playlist"),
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
                lang.t("banner.connecting_spotify").to_string(),
                lang.t("banner.fetching_playlists").to_string(),
                "Spotify".to_string(),
                0,
            )
        };

    let total_dur = format_total_duration(app.active_playlist_total_secs());

    if cover_w > 0 {
        if let Some(proto) = app.active_banner_cover() {
            let img_rect = Rect {
                x: cover_area.x,
                y: cover_area.y,
                width: cover_area.width.min(12),
                height: cover_area.height.min(6),
            };
            frame.render_widget(Image::new(proto), img_rect);
        } else {
            let is_liked = app.detail_view.is_none()
                && !app.is_search_mode()
                && app.active_playlist().is_some_and(|p| p.is_liked_collection);
            let effective_accent = dyn_accent.unwrap_or(if is_liked {
                Color::Rgb(138, 108, 236)
            } else {
                accent
            });
            let (tile_bg, tile_border, tile_fg) = (
                blend_rgb((18, 18, 18), effective_accent, 0.24),
                blend_rgb((36, 36, 36), effective_accent, 0.65),
                blend_rgb((255, 255, 255), effective_accent, 0.45),
            );
            let tile_rect = Rect {
                x: cover_area.x,
                y: cover_area.y,
                width: cover_area.width.min(11),
                height: cover_area.height.min(5),
            };
            let tile_block = Block::bordered()
                .border_type(BorderType::Rounded)
                .border_style(Style::new().fg(tile_border).bg(tile_bg))
                .style(Style::new().bg(tile_bg));
            let tile_inner = tile_block.inner(tile_rect);
            frame.render_widget(tile_block, tile_rect);
            if tile_inner.height >= 1 {
                let icon_y = tile_inner.y + tile_inner.height / 2;
                frame.render_widget(
                    Paragraph::new(Span::styled(icon, Style::new().fg(tile_fg).bold()))
                        .alignment(Alignment::Center)
                        .style(Style::new().bg(tile_bg)),
                    Rect {
                        x: tile_inner.x,
                        y: icon_y,
                        width: tile_inner.width,
                        height: 1,
                    },
                );
            }
        }
    }

    let play_btn = if app.is_playing && app.playing_playlist == app.active_playlist {
        lang.t("banner.btn_pause")
    } else {
        lang.t("banner.btn_play")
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
            Style::new().fg(TEXT_PRIMARY).add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(description, Style::new().fg(TEXT_SECONDARY))),
        Line::from(vec![
            Span::styled(format!("● {owner}"), Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::styled(
                lang.tf(
                    "banner.stats",
                    &[("count", &count.to_string()), ("duration", &total_dur)],
                ),
                Style::new().fg(TEXT_SECONDARY),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                play_btn,
                Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold(),
            ),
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
        Paragraph::new(meta).style(Style::new().bg(banner_bg)),
        meta_area,
    );
}
