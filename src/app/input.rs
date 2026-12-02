//! Keyboard event handling, panel focus cycling, and list navigation.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{App, AppAction, Focus, SearchTab, wrap_step};

impl App {
    pub fn on_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.should_quit = true;
            return;
        }

        if self.focus == Focus::Search {
            self.on_search_key(key.code);
            return;
        }

        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Esc => {
                if self.detail_view.is_some() {
                    self.detail_view = None;
                    self.detail_show_albums = false;
                } else if !self.search_query.is_empty()
                    || self.search_results_ids.is_some()
                    || !self.search_artists.is_empty()
                    || !self.search_albums.is_empty()
                {
                    self.clear_search();
                } else {
                    self.should_quit = true;
                }
            }
            KeyCode::Char('1') if self.is_search_mode() => {
                self.set_search_tab(SearchTab::Tracks);
            }
            KeyCode::Char('2') if self.is_search_mode() => {
                self.set_search_tab(SearchTab::Artists);
            }
            KeyCode::Char('3') if self.is_search_mode() => {
                self.set_search_tab(SearchTab::Albums);
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.focus = match self.focus {
                    Focus::Sidebar => Focus::Tracks,
                    Focus::Tracks | Focus::Search => Focus::Sidebar,
                };
            }
            KeyCode::Char('/') => {
                self.focus = Focus::Search;
            }
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Enter => self.activate_selection(),
            KeyCode::Char(' ') => {
                if self.playing_track_id.is_some() {
                    self.is_playing = !self.is_playing;
                    self.pending_actions.push(if self.is_playing {
                        AppAction::Resume
                    } else {
                        AppAction::Pause
                    });
                } else {
                    self.activate_selection();
                }
            }
            KeyCode::Char('p') => self.prev_track(),
            KeyCode::Char('n') => self.next_track(),
            KeyCode::Right | KeyCode::Char('l') => self.seek(5.0),
            KeyCode::Left | KeyCode::Char('h') => self.seek(-5.0),
            KeyCode::Char('f') => self.toggle_like_selected(),
            KeyCode::Char('s') => self.shuffle = !self.shuffle,
            KeyCode::Char('r') => self.repeat = !self.repeat,
            KeyCode::Char('+') | KeyCode::Char('=') => {
                self.muted = false;
                self.volume = (self.volume + 10).min(100);
                self.pending_actions.push(AppAction::SetVolume {
                    volume: self.volume,
                    muted: self.muted,
                });
            }
            KeyCode::Char('-') => {
                self.muted = false;
                self.volume = self.volume.saturating_sub(10);
                self.pending_actions.push(AppAction::SetVolume {
                    volume: self.volume,
                    muted: self.muted,
                });
            }
            KeyCode::Char('m') => {
                self.muted = !self.muted;
                self.pending_actions.push(AppAction::SetVolume {
                    volume: self.volume,
                    muted: self.muted,
                });
            }
            _ => {}
        }
    }

    pub(super) fn on_search_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.clear_search();
                self.focus = Focus::Tracks;
            }
            KeyCode::Enter => {
                self.focus = Focus::Tracks;
                self.search_debounce_secs = None;
                self.detail_view = None;
                let q = self.search_query.trim().to_string();
                if !q.is_empty() {
                    if self.demo_mode {
                        self.populate_demo_search_tab(&q, self.search_tab);
                    } else {
                        self.dispatch_current_search_tab(q);
                    }
                }
                self.clamp_track_selection();
            }
            KeyCode::Tab => {
                self.focus = Focus::Tracks;
                self.clamp_track_selection();
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.detail_view = None;
                self.search_loading_more = false;
                self.artists_loading_more = false;
                self.albums_loading_more = false;
                if self.search_query.trim().is_empty() {
                    self.clear_search();
                } else if self.demo_mode {
                    let q = self.search_query.trim().to_string();
                    self.populate_demo_search_tab(&q, self.search_tab);
                } else if self.search_query.trim().chars().count() >= 2 {
                    self.search_debounce_secs = Some(0.35);
                }
                self.clamp_track_selection();
            }
            KeyCode::Char(c) => {
                self.search_query.push(c);
                self.detail_view = None;
                self.search_loading_more = false;
                self.artists_loading_more = false;
                self.albums_loading_more = false;
                if self.demo_mode {
                    let q = self.search_query.trim().to_string();
                    self.populate_demo_search_tab(&q, self.search_tab);
                } else if self.search_query.trim().chars().count() >= 2 {
                    self.search_debounce_secs = Some(0.35);
                }
                self.clamp_track_selection();
            }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: isize) {
        match self.focus {
            Focus::Sidebar => {
                let len = self.playlists.len();
                if len > 0 {
                    self.selected_playlist = wrap_step(self.selected_playlist, delta, len);
                }
            }
            Focus::Tracks => {
                if self.showing_artists_list() {
                    let len = self.search_artists.len();
                    if len > 0 {
                        self.selected_result_row = (self.selected_result_row as isize + delta)
                            .clamp(0, (len - 1) as isize)
                            as usize;
                        self.maybe_load_more_artists();
                    }
                } else if self.showing_albums_list() {
                    let len = self.visible_albums().len();
                    if len > 0 {
                        self.selected_result_row = (self.selected_result_row as isize + delta)
                            .clamp(0, (len - 1) as isize)
                            as usize;
                        if self.detail_view.is_none() {
                            self.maybe_load_more_albums();
                        }
                    }
                } else {
                    let len = self.visible_tracks().len();
                    if len > 0 {
                        if self.search_results_ids.is_some()
                            && self.detail_view.is_none()
                            && self.search_has_more
                        {
                            let next = (self.selected_track_row as isize + delta)
                                .clamp(0, (len - 1) as isize)
                                as usize;
                            self.selected_track_row = next;
                        } else {
                            self.selected_track_row =
                                wrap_step(self.selected_track_row, delta, len);
                        }
                        self.maybe_load_more_search();
                    }
                }
            }
            Focus::Search => {}
        }
    }

    fn activate_selection(&mut self) {
        match self.focus {
            Focus::Sidebar => {
                if self.playlists.is_empty() {
                    return;
                }
                self.active_playlist = self.selected_playlist;
                self.selected_track_row = 0;
                self.search_query.clear();
                self.search_results_ids = None;
                self.focus = Focus::Tracks;

                let lang = self.lang;
                if let Some(p) = self.playlists.get(self.active_playlist) {
                    if !p.tracks_loaded && !self.demo_mode {
                        self.status_message =
                            Some(lang.tf("library.loading", &[("name", &p.name)]));
                        self.pending_actions.push(AppAction::LoadPlaylist {
                            playlist_idx: self.active_playlist,
                            spotify_id: p.spotify_id.clone(),
                            is_liked: p.is_liked_collection,
                        });
                    }
                }
            }
            Focus::Tracks => {
                if self.showing_artists_list() {
                    self.open_artist(self.selected_result_row);
                    return;
                }
                if self.showing_albums_list() {
                    self.open_album(self.selected_result_row);
                    return;
                }
                let target = self
                    .visible_tracks()
                    .get(self.selected_track_row)
                    .map(|t| (t.id, t.spotify_id.clone(), t.title.clone()));
                if let Some((id, spotify_id, title)) = target {
                    self.playing_track_id = Some(id);
                    self.playing_playlist = self.active_playlist;
                    self.elapsed_secs = 0.0;
                    self.is_playing = true;
                    if !self.demo_mode {
                        self.status_message =
                            Some(self.tf("library.playing", &[("title", &title)]));
                    }
                    self.pending_actions
                        .push(AppAction::PlayTrack { spotify_id });
                }
            }
            Focus::Search => {}
        }
    }

    pub(super) fn toggle_like_selected(&mut self) {
        let target_id = match self.focus {
            Focus::Tracks => self
                .visible_tracks()
                .get(self.selected_track_row)
                .map(|t| t.id),
            _ => self.playing_track_id,
        };
        if let Some(id) = target_id {
            if let Some(track) = self.tracks.get_mut(id) {
                track.liked = !track.liked;
                let spotify_id = track.spotify_id.clone();
                let liked = track.liked;
                self.pending_actions
                    .push(AppAction::SetLike { spotify_id, liked });
            }
            self.clamp_track_selection();
        }
    }
}
