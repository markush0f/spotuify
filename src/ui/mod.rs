//! Top-level TUI layout orchestrator, shared Spotify color palette, and helpers.
//!
//! Responsive breakpoints:
//! - `< 70` cols: library is a one-row toggle; click or Tab opens it full-width.
//! - `< 108` cols: hides the right Now Playing panel.
//! - `< 12` rows: hides the top header bar.
//! - `< 20` rows: switches the bottom player dock to compact 4-row mode.

mod banner;
mod header;
mod now_playing;
mod player_bar;
mod sidebar;
mod tables;

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};
use ratatui::Frame;

use crate::app::{App, Focus, SPOTIFY_GREEN};

pub(super) const BG_CANVAS: Color = Color::Rgb(0, 0, 0);
pub(super) const BG_PANEL: Color = Color::Rgb(18, 18, 18);
pub(super) const BG_ELEVATED: Color = Color::Rgb(34, 34, 34);
pub(super) const BG_SEARCH: Color = Color::Rgb(0, 0, 0);
pub(super) const BG_SEARCH_FOCUSED: Color = Color::Rgb(0, 0, 0);
pub(super) const BG_SELECTED: Color = Color::Rgb(46, 46, 46);
pub(super) const BG_CHIP: Color = Color::Rgb(42, 42, 42);
pub(super) const BG_BANNER: Color = Color::Rgb(22, 54, 35);
pub(super) const TEXT_PRIMARY: Color = Color::Rgb(255, 255, 255);
pub(super) const TEXT_SECONDARY: Color = Color::Rgb(179, 179, 179);
pub(super) const TEXT_MUTED: Color = Color::Rgb(115, 115, 115);
pub(super) const BORDER_SUBTLE: Color = Color::Rgb(42, 42, 42);
pub(super) const BORDER_SEARCH: Color = Color::Rgb(56, 56, 56);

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
        header::draw_header(frame, header, app);
    }

    let sidebar_width = if body.width >= 118 {
        32
    } else if body.width >= 76 {
        28
    } else {
        22
    };

    if body.width >= 108 {
        let [sidebar_area, main_area, right_area] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
            Constraint::Length(32),
        ]));
        sidebar::draw_sidebar(frame, sidebar_area, app);
        banner::draw_main(frame, main_area, app);
        now_playing::draw_now_playing_panel(frame, right_area, app);
    } else if body.width >= 70 {
        let [sidebar_area, main_area] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
        ]));
        sidebar::draw_sidebar(frame, sidebar_area, app);
        banner::draw_main(frame, main_area, app);
    } else {
        draw_narrow_body(frame, body, app);
    }

    player_bar::draw_player_bar(frame, player, app);
}

fn draw_narrow_body(frame: &mut Frame, body: Rect, app: &mut App) {
    // shortcut: library row hidden under 6 body rows, Tab still opens the sidebar
    let content = if body.height >= 6 && body.width >= 8 {
        let [bar, rest] = body.layout(&Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
        ]));
        draw_library_toggle(frame, bar, app);
        rest
    } else {
        body
    };
    if app.focus == Focus::Sidebar {
        sidebar::draw_sidebar(frame, content, app);
    } else {
        banner::draw_main(frame, content, app);
    }
}

fn draw_library_toggle(frame: &mut Frame, area: Rect, app: &mut App) {
    app.hit_map.library_toggle = Some(area);
    let open = app.focus == Focus::Sidebar;
    let label = if open {
        format!("◂  {}", app.t("banner.tab_tracks").trim())
    } else {
        format!("▸  {}", app.t("sidebar.your_library"))
    };
    frame.render_widget(
        Paragraph::new(Span::styled(
            truncate_ellipsis(&label, area.width as usize),
            Style::new()
                .fg(if open { SPOTIFY_GREEN } else { TEXT_PRIMARY })
                .bg(BG_PANEL),
        )),
        area,
    );
}

pub(super) fn panel_block<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    let border_color = if focused {
        SPOTIFY_GREEN
    } else {
        BORDER_SUBTLE
    };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border_color).bg(BG_PANEL))
        .style(Style::new().bg(BG_PANEL).fg(TEXT_PRIMARY))
        .title(title)
}

pub(super) fn draw_scrollbar(
    frame: &mut Frame,
    area: Rect,
    offset: usize,
    viewport: usize,
    total: usize,
) {
    if area.width == 0 || area.height == 0 || total <= viewport {
        return;
    }
    let h = area.height as usize;
    let thumb_h = ((viewport * h) / total).clamp(1, h);
    let max_off = total.saturating_sub(viewport).max(1);
    let thumb_top = (offset.min(max_off) * h.saturating_sub(thumb_h)) / max_off;
    let track = Style::new().fg(Color::Rgb(48, 48, 48)).bg(BG_PANEL);
    let body = Style::new().fg(SPOTIFY_GREEN).bg(BG_PANEL);
    let cap = Style::new().fg(Color::Rgb(30, 215, 96)).bg(BG_PANEL);
    let lines: Vec<Line> = (0..h)
        .map(|y| {
            let in_thumb = y >= thumb_top && y < thumb_top + thumb_h;
            let (glyph, style) = if !in_thumb {
                ("┊", track)
            } else if thumb_h >= 3 && (y == thumb_top || y + 1 == thumb_top + thumb_h) {
                ("●", cap)
            } else {
                ("┃", body)
            };
            Line::from(Span::styled(glyph, style))
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), area);
}

pub(super) fn truncate_ellipsis(s: &str, max_chars: usize) -> String {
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
