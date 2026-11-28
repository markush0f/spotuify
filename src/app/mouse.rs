//! Mouse click, drag (scrubber & volume), and scroll-wheel interaction handler.
//!
//! Temporarily moves `self.hit_map` out via `std::mem::take` and restores it on
//! exit so hit-testing performs zero heap allocations per mouse event.

use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};

use super::hit_map::rect_contains;
use super::{wrap_step, App, AppAction, Focus, UiHitMap};

impl App {
    pub fn on_mouse(&mut self, mouse: MouseEvent) {
        let hit = std::mem::take(&mut self.hit_map);
        self.handle_mouse_with_hit(mouse, &hit);
        self.hit_map = hit;
    }

    fn handle_mouse_with_hit(&mut self, mouse: MouseEvent, hit: &UiHitMap) {
        let col = mouse.column;
        let row = mouse.row;

        match mouse.kind {
            MouseEventKind::ScrollUp => {
                if hit.sidebar_area.is_some_and(|r| rect_contains(r, col, row)) {
                    let len = self.playlists.len();
                    if len > 0 {
                        self.selected_playlist = self.selected_playlist.saturating_sub(1);
                    }
                } else if hit.volume_area.is_some_and(|r| rect_contains(r, col, row)) {
                    self.set_volume_level((self.volume + 5).min(100));
                } else if hit.tracks_area.is_some_and(|r| rect_contains(r, col, row)) {
                    if self.showing_artists_list() || self.showing_albums_list() {
                        self.selected_result_row = self.selected_result_row.saturating_sub(1);
                    } else {
                        self.selected_track_row = self.selected_track_row.saturating_sub(1);
                    }
                }
            }
            MouseEventKind::ScrollDown => {
                if hit.sidebar_area.is_some_and(|r| rect_contains(r, col, row)) {
                    let len = self.playlists.len();
                    if len > 0 {
                        self.selected_playlist = (self.selected_playlist + 1).min(len - 1);
                    }
                } else if hit.volume_area.is_some_and(|r| rect_contains(r, col, row)) {
                    self.set_volume_level(self.volume.saturating_sub(5));
                } else if hit.tracks_area.is_some_and(|r| rect_contains(r, col, row)) {
                    if self.showing_artists_list() {
                        let len = self.search_artists.len();
                        if len > 0 {
                            self.selected_result_row = (self.selected_result_row + 1).min(len - 1);
                            self.maybe_load_more_artists();
                        }
                    } else if self.showing_albums_list() {
                        let len = self.visible_albums().len();
                        if len > 0 {
                            self.selected_result_row = (self.selected_result_row + 1).min(len - 1);
                            if self.detail_view.is_none() {
                                self.maybe_load_more_albums();
                            }
                        }
                    } else {
                        let len = self.visible_tracks().len();
                        if len > 0 {
                            self.selected_track_row = (self.selected_track_row + 1).min(len - 1);
                            self.maybe_load_more_search();
                        }
                    }
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some(r) = hit.scrubber_bar {
                    if rect_contains(r, col, row) {
                        let ratio = if r.width > 1 {
                            (col.saturating_sub(r.x)) as f64 / (r.width - 1) as f64
                        } else {
                            0.0
                        };
                        self.seek_to_ratio(ratio);
                        return;
                    }
                }
                if let Some(r) = hit.volume_slider {
                    if rect_contains(r, col, row) {
                        let ratio = if r.width > 1 {
                            (col.saturating_sub(r.x)) as f64 / (r.width - 1) as f64
                        } else {
                            0.0
                        };
                        self.set_volume_level((ratio * 100.0).round().clamp(0.0, 100.0) as u8);
                    }
                }
            }
            MouseEventKind::Down(MouseButton::Left) => {
                // Header: search hint badge (Esc ✕ / ↵ Buscar)
                if let Some(r) = hit.search_hint {
                    if rect_contains(r, col, row) {
                        if self.focus == Focus::Search
                            && !self.demo_mode
                            && !self.search_query.trim().is_empty()
                        {
                            self.on_search_key(KeyCode::Enter);
                        } else if !self.search_query.is_empty() || self.search_results_ids.is_some()
                        {
                            self.search_query.clear();
                            self.search_results_ids = None;
                            self.focus = Focus::Tracks;
                            self.clamp_track_selection();
                        } else {
                            self.focus = Focus::Search;
                        }
                        return;
                    }
                }

                // Header: search input box
                if hit.search_box.is_some_and(|r| rect_contains(r, col, row)) {
                    self.focus = Focus::Search;
                    return;
                }

                // Clicking outside search exits Search focus
                if self.focus == Focus::Search {
                    self.focus = Focus::Tracks;
                }

                // Header: Home button
                if hit.home_btn.is_some_and(|r| rect_contains(r, col, row)) {
                    self.clear_search();
                    self.focus = Focus::Tracks;
                    return;
                }

                // Header: Nav back / forward chevrons
                if hit.nav_back.is_some_and(|r| rect_contains(r, col, row)) {
                    if self.detail_view.is_some() {
                        self.detail_view = None;
                        self.detail_show_albums = false;
                    } else if self.is_search_mode() {
                        self.clear_search();
                    } else if !self.playlists.is_empty() {
                        let prev = wrap_step(self.active_playlist, -1, self.playlists.len());
                        self.select_and_activate_playlist(prev);
                    }
                    return;
                }
                if hit.nav_fwd.is_some_and(|r| rect_contains(r, col, row)) {
                    if !self.playlists.is_empty() {
                        let next = wrap_step(self.active_playlist, 1, self.playlists.len());
                        self.select_and_activate_playlist(next);
                    }
                    return;
                }

                if hit
                    .library_toggle
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.focus = if self.focus == Focus::Sidebar {
                        Focus::Tracks
                    } else {
                        Focus::Sidebar
                    };
                    return;
                }

                // Sidebar: playlist cards
                for &(r, p_idx) in &hit.playlist_cards {
                    if rect_contains(r, col, row) {
                        self.select_and_activate_playlist(p_idx);
                        return;
                    }
                }
                if hit.sidebar_area.is_some_and(|r| rect_contains(r, col, row)) {
                    self.focus = Focus::Sidebar;
                    return;
                }

                // Banner: Play/Pause pill & Heart
                if hit
                    .banner_play_btn
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    if self.playing_track_id.is_some()
                        && self.playing_playlist == self.active_playlist
                    {
                        self.toggle_play_pause();
                    } else if let Some(first_id) = self.visible_tracks().first().map(|t| t.id) {
                        self.play_track_by_id(first_id, self.active_playlist);
                    }
                    return;
                }
                if hit
                    .banner_heart_btn
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.toggle_like_selected();
                    return;
                }

                // Search tabs (Canciones / Artistas / Álbumes) & Detail tabs / Back button
                if hit
                    .detail_back_btn
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.detail_view = None;
                    self.detail_show_albums = false;
                    return;
                }
                for &(r, tab) in &hit.search_tabs {
                    if rect_contains(r, col, row) {
                        self.set_search_tab(tab);
                        return;
                    }
                }
                for &(r, show_albums) in &hit.detail_tabs {
                    if rect_contains(r, col, row) {
                        self.detail_show_albums = show_albums;
                        self.selected_result_row = 0;
                        return;
                    }
                }
                // Artist / Album result rows: click opens directly
                for &(r, row_idx) in &hit.result_rows {
                    if rect_contains(r, col, row) {
                        self.focus = Focus::Tracks;
                        self.selected_result_row = row_idx;
                        if self.showing_artists_list() {
                            self.open_artist(row_idx);
                        } else if self.showing_albums_list() {
                            self.open_album(row_idx);
                        }
                        return;
                    }
                }

                // Track table: heart column toggles like immediately
                for &(r, row_idx) in &hit.track_heart_cells {
                    if rect_contains(r, col, row) {
                        if let Some(track_id) = self.visible_tracks().get(row_idx).map(|t| t.id) {
                            self.toggle_like_track_id(track_id);
                        }
                        return;
                    }
                }
                // Track table: # / play column plays immediately
                for &(r, row_idx) in &hit.track_play_cells {
                    if rect_contains(r, col, row) {
                        self.focus = Focus::Tracks;
                        self.selected_track_row = row_idx;
                        if let Some(track_id) = self.visible_tracks().get(row_idx).map(|t| t.id) {
                            self.play_track_by_id(track_id, self.active_playlist);
                        }
                        return;
                    }
                }
                // Track table: clicking a row selects it; clicking an already-selected row plays it
                for &(r, row_idx) in &hit.track_rows {
                    if rect_contains(r, col, row) {
                        let already_selected =
                            self.focus == Focus::Tracks && self.selected_track_row == row_idx;
                        self.focus = Focus::Tracks;
                        self.selected_track_row = row_idx;
                        if already_selected {
                            if let Some(track_id) = self.visible_tracks().get(row_idx).map(|t| t.id)
                            {
                                self.play_track_by_id(track_id, self.active_playlist);
                            }
                        }
                        return;
                    }
                }

                // Now Playing panel: like heart & upcoming queue items
                if hit
                    .now_playing_heart
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    if let Some(id) = self.playing_track_id {
                        self.toggle_like_track_id(id);
                    }
                    return;
                }
                for &(r, track_id) in &hit.queue_items {
                    if rect_contains(r, col, row) {
                        self.play_track_by_id(track_id, self.playing_playlist);
                        return;
                    }
                }

                // Player bar: scrubber
                if let Some(r) = hit.scrubber_bar {
                    if rect_contains(r, col, row) {
                        let ratio = if r.width > 1 {
                            (col.saturating_sub(r.x)) as f64 / (r.width - 1) as f64
                        } else {
                            0.0
                        };
                        self.seek_to_ratio(ratio);
                        return;
                    }
                }

                // Player bar: transport controls
                if hit
                    .transport_shuffle
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.shuffle = !self.shuffle;
                    return;
                }
                if hit
                    .transport_prev
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.prev_track();
                    return;
                }
                if hit
                    .transport_play
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.toggle_play_pause();
                    return;
                }
                if hit
                    .transport_next
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.next_track();
                    return;
                }
                if hit
                    .transport_repeat
                    .is_some_and(|r| rect_contains(r, col, row))
                {
                    self.repeat = !self.repeat;
                    return;
                }

                // Player bar: like heart on playing track
                if hit.player_heart.is_some_and(|r| rect_contains(r, col, row)) {
                    if let Some(id) = self.playing_track_id {
                        self.toggle_like_track_id(id);
                    }
                    return;
                }

                // Player bar: volume slider & mute
                if let Some(r) = hit.volume_slider {
                    if rect_contains(r, col, row) {
                        let ratio = if r.width > 1 {
                            (col.saturating_sub(r.x)) as f64 / (r.width - 1) as f64
                        } else {
                            0.0
                        };
                        self.set_volume_level((ratio * 100.0).round().clamp(0.0, 100.0) as u8);
                        return;
                    }
                }
                if hit.volume_mute.is_some_and(|r| rect_contains(r, col, row)) {
                    self.muted = !self.muted;
                    self.pending_actions.push(AppAction::SetVolume {
                        volume: self.volume,
                        muted: self.muted,
                    });
                }
            }
            _ => {}
        }
    }
}
