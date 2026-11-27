//! Top-level TUI layout orchestrator, shared Spotify color palette, and helpers.
//!
//! Responsive breakpoints:
//! - `< 108` cols: hides the right Now Playing panel.
//! - `< 12` rows: hides the top header bar.
//! - `< 20` rows: switches the bottom player dock to compact 4-row mode.

mod banner;
mod header;
mod now_playing;
mod player_bar;
mod sidebar;
mod tables;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType};

use crate::app::{App, SPOTIFY_GREEN};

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
    } else {
        let [sidebar_area, main_area] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
        ]));
        sidebar::draw_sidebar(frame, sidebar_area, app);
        banner::draw_main(frame, main_area, app);
    }

    player_bar::draw_player_bar(frame, player, app);
}

pub(super) fn panel_block<'a>(title: impl Into<Line<'a>>, focused: bool) -> Block<'a> {
    let border_color = if focused { SPOTIFY_GREEN } else { BORDER_SUBTLE };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(border_color).bg(BG_PANEL))
        .style(Style::new().bg(BG_PANEL).fg(TEXT_PRIMARY))
        .title(title)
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
