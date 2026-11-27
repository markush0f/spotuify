//! Interactive tables for Tracks, Artists, and Albums with per-row mouse hit rects.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Padding, Paragraph, Row, Table};

use crate::app::{App, Focus, SPOTIFY_GREEN, format_mm_ss};

use super::{BG_ELEVATED, BG_PANEL, BG_SELECTED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY};

pub(super) fn draw_artists_table(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.tracks_area = Some(area);
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));
    let table_inner = table_block.inner(area);

    let lang = app.lang;
    if app.search_artists.is_empty() {
        let msg = app
            .status_message
            .as_deref()
            .unwrap_or(lang.t("tables.no_artists_found"));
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
        Cell::from(lang.t("tables.col_artist")),
        Cell::from(lang.t("tables.col_genre")),
        Cell::from(Line::from(lang.t("tables.col_open")).alignment(Alignment::Right)),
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

pub(super) fn draw_albums_table(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.tracks_area = Some(area);
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));
    let table_inner = table_block.inner(area);

    let lang = app.lang;
    let albums = app.visible_albums();
    if albums.is_empty() {
        let msg = app
            .status_message
            .as_deref()
            .unwrap_or(lang.t("tables.no_albums_found"));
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
        Cell::from(lang.t("tables.col_album")),
        Cell::from(lang.t("tables.col_artist")),
        Cell::from(lang.t("tables.col_year")),
        Cell::from(Line::from(lang.t("tables.col_tracks")).alignment(Alignment::Right)),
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


pub(super) fn draw_track_table(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.tracks_area = Some(area);
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));
    let table_inner = table_block.inner(area);

    let lang = app.lang;
    let visible = app.visible_tracks();
    if visible.is_empty() {
        let msg = if let Some(p) = app.active_playlist() {
            if !p.tracks_loaded && !app.demo_mode && app.search_results_ids.is_none() {
                app.status_message
                    .as_deref()
                    .unwrap_or(lang.t("tables.loading_tracks_from_spotify"))
            } else if !app.search_query.is_empty() {
                lang.t("tables.no_search_results_hint")
            } else {
                lang.t("tables.no_tracks_in_playlist")
            }
        } else {
            app.status_message
                .as_deref()
                .unwrap_or(lang.t("tables.connecting_account"))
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
        Cell::from(lang.t("tables.col_title")),
        Cell::from(lang.t("tables.col_album")),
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

