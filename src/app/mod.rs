//! Core application state, playback control, cover-art cache, and domain types.
//!
//! Input handling, mouse hit-testing, global search/pagination, and offline demo
//! fixtures live in dedicated submodules to keep state transitions isolated.

mod demo;
mod hit_map;
mod input;
mod mouse;
mod search;

use std::collections::{HashMap, HashSet};

use ratatui::style::Color;
use ratatui::widgets::TableState;
use ratatui_image::protocol::Protocol;

use crate::covers::CoverSlot;
use crate::i18n::Language;
use crate::player_icons::HeaderIcons;

pub use hit_map::UiHitMap;

pub const SPOTIFY_GREEN: Color = Color::Rgb(29, 185, 84);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Sidebar,
    Tracks,
    Search,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchTab {
    Tracks,
    Artists,
    Albums,
}

#[derive(Clone, Debug)]
pub struct ArtistItem {
    pub spotify_id: String,
    pub name: String,
    pub genres: String,
    pub cover_url: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AlbumItem {
    pub spotify_id: String,
    pub name: String,
    pub artist: String,
    pub year: String,
    pub total_tracks: usize,
    pub cover_url: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetailKind {
    Album,
    Artist,
}

#[derive(Clone, Debug)]
pub struct DetailView {
    pub kind: DetailKind,
    pub title: String,
    pub subtitle: String,
    pub meta: String,
    pub cover_url: Option<String>,
    pub track_ids: Vec<usize>,
    pub albums: Vec<AlbumItem>,
    pub loading: bool,
}

#[derive(Clone, Debug)]
pub struct Track {
    pub id: usize,
    pub spotify_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub year: String,
    pub duration_secs: u64,
    pub liked: bool,
    pub cover_url: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Playlist {
    pub spotify_id: String,
    pub icon: String,
    pub name: String,
    pub description: String,
    pub owner: String,
    pub accent: Color,
    pub cover_url: Option<String>,
    pub is_liked_collection: bool,
    pub total_tracks: usize,
    pub tracks_loaded: bool,
    pub track_ids: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppAction {
    LoadPlaylist {
        playlist_idx: usize,
        spotify_id: String,
        is_liked: bool,
    },
    PlayTrack {
        spotify_id: String,
    },
    Pause,
    Resume,
    SeekMs(u32),
    SetVolume {
        volume: u8,
        muted: bool,
    },
    SetLike {
        spotify_id: String,
        liked: bool,
    },
    SearchGlobal {
        query: String,
        offset: u32,
    },
    SearchArtists {
        query: String,
        offset: u32,
    },
    SearchAlbums {
        query: String,
        offset: u32,
    },
    LoadAlbum {
        spotify_id: String,
        name: String,
        year: String,
        cover_url: Option<String>,
    },
    LoadArtist {
        spotify_id: String,
        name: String,
    },
}

pub struct App {
    pub lang: Language,
    pub demo_mode: bool,
    pub username: String,
    pub status_message: Option<String>,
    pub update_available: Option<String>,
    pub focus: Focus,
    pub playlists: Vec<Playlist>,
    pub tracks: Vec<Track>,
    track_index_by_spotify_id: HashMap<String, usize>,
    pub selected_playlist: usize,
    pub active_playlist: usize,
    pub selected_track_row: usize,
    pub playing_track_id: Option<usize>,
    pub playing_playlist: usize,
    pub is_playing: bool,
    pub elapsed_secs: f64,
    pub shuffle: bool,
    pub repeat: bool,
    pub volume: u8,
    pub muted: bool,
    pub search_query: String,
    pub search_tab: SearchTab,
    pub search_results_ids: Option<Vec<usize>>,
    pub search_artists: Vec<ArtistItem>,
    pub search_albums: Vec<AlbumItem>,
    pub selected_result_row: usize,
    pub detail_view: Option<DetailView>,
    pub detail_show_albums: bool,
    search_debounce_secs: Option<f64>,
    last_dispatched_search: String,
    last_artists_query: String,
    last_albums_query: String,
    search_next_offset: u32,
    search_has_more: bool,
    search_loading_more: bool,
    artists_next_offset: u32,
    artists_has_more: bool,
    artists_loading_more: bool,
    albums_next_offset: u32,
    albums_has_more: bool,
    albums_loading_more: bool,
    pub should_quit: bool,
    pending_actions: Vec<AppAction>,
    banner_covers: HashMap<String, Protocol>,
    now_playing_covers: HashMap<String, Protocol>,
    sidebar_covers: HashMap<String, Protocol>,
    player_covers: HashMap<String, Protocol>,
    cover_colors: HashMap<String, Color>,
    transport_icons: HashMap<(bool, bool, bool), Protocol>,
    header_icons: Option<HeaderIcons>,
    requested_covers: HashSet<(CoverSlot, String)>,
    pub hit_map: UiHitMap,
    pub track_table_state: TableState,
}

impl App {
    pub fn new_live_with_lang(lang: Language) -> Self {
        Self {
            lang,
            demo_mode: false,
            username: "Spotify".to_string(),
            status_message: Some(lang.t("library.loading_spotify_library").to_string()),
            update_available: None,
            focus: Focus::Tracks,
            playlists: vec![],
            tracks: vec![],
            track_index_by_spotify_id: HashMap::new(),
            selected_playlist: 0,
            active_playlist: 0,
            selected_track_row: 0,
            playing_track_id: None,
            playing_playlist: 0,
            is_playing: false,
            elapsed_secs: 0.0,
            shuffle: false,
            repeat: false,
            volume: 75,
            muted: false,
            search_query: String::new(),
            search_tab: SearchTab::Tracks,
            search_results_ids: None,
            search_artists: vec![],
            search_albums: vec![],
            selected_result_row: 0,
            detail_view: None,
            detail_show_albums: false,
            search_debounce_secs: None,
            last_dispatched_search: String::new(),
            last_artists_query: String::new(),
            last_albums_query: String::new(),
            search_next_offset: 0,
            search_has_more: false,
            search_loading_more: false,
            artists_next_offset: 0,
            artists_has_more: false,
            artists_loading_more: false,
            albums_next_offset: 0,
            albums_has_more: false,
            albums_loading_more: false,
            should_quit: false,
            pending_actions: vec![],
            banner_covers: HashMap::new(),
            now_playing_covers: HashMap::new(),
            sidebar_covers: HashMap::new(),
            player_covers: HashMap::new(),
            cover_colors: HashMap::new(),
            transport_icons: HashMap::new(),
            header_icons: None,
            requested_covers: HashSet::new(),
            hit_map: UiHitMap::default(),
            track_table_state: TableState::default(),
        }
    }

    pub fn t<'a>(&self, key: &'a str) -> &'a str {
        self.lang.t(key)
    }

    pub fn tf(&self, key: &str, vars: &[(&str, &str)]) -> String {
        self.lang.tf(key, vars)
    }

    pub fn take_actions(&mut self) -> Vec<AppAction> {
        std::mem::take(&mut self.pending_actions)
    }

    fn upsert_track(&mut self, mut track: Track) -> usize {
        if let Some(&existing_id) = self.track_index_by_spotify_id.get(&track.spotify_id) {
            if track.liked {
                self.tracks[existing_id].liked = true;
            }
            return existing_id;
        }
        let id = self.tracks.len();
        track.id = id;
        self.track_index_by_spotify_id
            .insert(track.spotify_id.clone(), id);
        self.tracks.push(track);
        id
    }

    pub fn apply_username(&mut self, name: String) {
        self.username = name;
    }

    pub fn apply_playlists(&mut self, playlists: Vec<Playlist>) {
        self.playlists = playlists;
        self.selected_playlist = 0;
        self.active_playlist = 0;
        self.selected_track_row = 0;
        self.status_message = Some(self.t("library.library_loaded").to_string());
        if let Some(first) = self.playlists.first() {
            self.pending_actions.push(AppAction::LoadPlaylist {
                playlist_idx: 0,
                spotify_id: first.spotify_id.clone(),
                is_liked: first.is_liked_collection,
            });
        }
    }

    pub fn apply_playlist_tracks(&mut self, playlist_idx: usize, incoming: Vec<Track>) {
        let mut ids = Vec::with_capacity(incoming.len());
        for t in incoming {
            ids.push(self.upsert_track(t));
        }
        let lang = self.lang;
        if let Some(p) = self.playlists.get_mut(playlist_idx) {
            p.total_tracks = ids.len();
            p.track_ids = ids;
            p.tracks_loaded = true;
            let count_s = p.total_tracks.to_string();
            self.status_message = Some(lang.tf(
                "library.playlist_loaded",
                &[("name", &p.name), ("count", &count_s)],
            ));
        }
        self.clamp_track_selection();
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    pub fn apply_cover(&mut self, slot: CoverSlot, url: String, protocol: Protocol) {
        const MAX_COVER_ENTRIES: usize = 64;
        let map = match slot {
            CoverSlot::Banner => &mut self.banner_covers,
            CoverSlot::NowPlaying => &mut self.now_playing_covers,
            CoverSlot::SidebarThumb => &mut self.sidebar_covers,
            CoverSlot::PlayerThumb => &mut self.player_covers,
        };
        if map.len() >= MAX_COVER_ENTRIES && !map.contains_key(&url) {
            map.clear();
            self.requested_covers.retain(|(s, _)| *s != slot);
        }
        map.insert(url, protocol);
    }

    pub fn sidebar_cover(&self, url: &str) -> Option<&Protocol> {
        self.sidebar_covers.get(url)
    }

    pub fn active_player_cover(&self) -> Option<&Protocol> {
        let url = self.playing_track()?.cover_url.as_deref()?;
        self.player_covers.get(url)
    }

    pub fn transport_icon_key(&self) -> (bool, bool, bool) {
        (self.is_playing, self.shuffle, self.repeat)
    }

    pub fn has_transport_icon(&self, key: (bool, bool, bool)) -> bool {
        self.transport_icons.contains_key(&key)
    }

    pub fn set_transport_icon(&mut self, key: (bool, bool, bool), proto: Protocol) {
        self.transport_icons.insert(key, proto);
    }

    pub fn active_transport_icon(&self) -> Option<&Protocol> {
        self.transport_icons.get(&self.transport_icon_key())
    }

    pub fn set_header_icons(&mut self, icons: HeaderIcons) {
        self.header_icons = Some(icons);
    }

    pub fn header_icons(&self) -> Option<&HeaderIcons> {
        self.header_icons.as_ref()
    }

    fn desired_banner_cover_url(&self) -> Option<String> {
        if let Some(ref d) = self.detail_view {
            return d.cover_url.clone().or_else(|| {
                self.visible_tracks()
                    .first()
                    .and_then(|t| t.cover_url.clone())
            });
        }
        if self.showing_artists_list() {
            return self
                .search_artists
                .get(self.selected_result_row)
                .and_then(|a| a.cover_url.clone());
        }
        if self.showing_albums_list() {
            return self
                .visible_albums()
                .get(self.selected_result_row)
                .and_then(|a| a.cover_url.clone());
        }
        if self.search_results_ids.is_some() {
            return self
                .visible_tracks()
                .get(self.selected_track_row)
                .and_then(|t| t.cover_url.clone());
        }
        self.active_playlist()
            .and_then(|p| p.cover_url.clone())
            .or_else(|| {
                self.visible_tracks()
                    .first()
                    .and_then(|t| t.cover_url.clone())
            })
    }

    fn desired_now_playing_cover_url(&self) -> Option<String> {
        self.playing_track()
            .and_then(|t| t.cover_url.clone())
            .or_else(|| {
                self.visible_tracks()
                    .get(self.selected_track_row)
                    .and_then(|t| t.cover_url.clone())
            })
    }

    pub fn apply_cover_color(&mut self, url: String, color: Color) {
        self.cover_colors.insert(url, color);
    }

    pub fn active_banner_accent(&self) -> Option<Color> {
        let url = self.desired_banner_cover_url()?;
        self.cover_colors.get(&url).copied()
    }

    pub fn active_now_playing_accent(&self) -> Option<Color> {
        let url = self.desired_now_playing_cover_url()?;
        self.cover_colors.get(&url).copied()
    }

    pub fn active_player_accent(&self) -> Option<Color> {
        let url = self.playing_track()?.cover_url.as_deref()?;
        self.cover_colors.get(url).copied()
    }

    pub fn active_banner_cover(&self) -> Option<&Protocol> {
        let url = self.desired_banner_cover_url()?;
        self.banner_covers.get(&url)
    }

    pub fn active_now_playing_cover(&self) -> Option<&Protocol> {
        let url = self.desired_now_playing_cover_url()?;
        self.now_playing_covers.get(&url)
    }

    pub fn take_cover_requests(&mut self) -> Vec<(CoverSlot, String)> {
        let mut out = Vec::new();
        if let Some(url) = self.desired_banner_cover_url()
            && !self.banner_covers.contains_key(&url)
            && self
                .requested_covers
                .insert((CoverSlot::Banner, url.clone()))
        {
            out.push((CoverSlot::Banner, url));
        }
        if let Some(url) = self.desired_now_playing_cover_url()
            && !self.now_playing_covers.contains_key(&url)
            && self
                .requested_covers
                .insert((CoverSlot::NowPlaying, url.clone()))
        {
            out.push((CoverSlot::NowPlaying, url));
        }
        if let Some(url) = self.playing_track().and_then(|t| t.cover_url.clone())
            && !self.player_covers.contains_key(&url)
            && self
                .requested_covers
                .insert((CoverSlot::PlayerThumb, url.clone()))
        {
            out.push((CoverSlot::PlayerThumb, url));
        }
        // Preload small sidebar thumbnails around the selected playlist
        if !self.playlists.is_empty() {
            let start = self.selected_playlist.saturating_sub(6);
            let end = (self.selected_playlist + 12).min(self.playlists.len());
            for p in &self.playlists[start..end] {
                if let Some(ref url) = p.cover_url
                    && !self.sidebar_covers.contains_key(url)
                    && self
                        .requested_covers
                        .insert((CoverSlot::SidebarThumb, url.clone()))
                {
                    out.push((CoverSlot::SidebarThumb, url.clone()));
                }
            }
        }
        out
    }

    pub fn playlist_track_ids(&self, playlist_idx: usize) -> Vec<usize> {
        let Some(playlist) = self.playlists.get(playlist_idx) else {
            return vec![];
        };
        if playlist.is_liked_collection {
            self.tracks
                .iter()
                .filter(|t| t.liked)
                .map(|t| t.id)
                .collect()
        } else {
            playlist.track_ids.clone()
        }
    }

    pub fn visible_tracks(&self) -> Vec<&Track> {
        if let Some(ref d) = self.detail_view {
            return d
                .track_ids
                .iter()
                .filter_map(|&id| self.tracks.get(id))
                .collect();
        }
        if let Some(ref ids) = self.search_results_ids {
            return ids.iter().filter_map(|&id| self.tracks.get(id)).collect();
        }

        let ids = self.playlist_track_ids(self.active_playlist);
        let query = self.search_query.trim().to_lowercase();

        ids.into_iter()
            .filter_map(|id| self.tracks.get(id))
            .filter(|t| {
                if query.is_empty() {
                    true
                } else {
                    t.title.to_lowercase().contains(&query)
                        || t.artist.to_lowercase().contains(&query)
                        || t.album.to_lowercase().contains(&query)
                }
            })
            .collect()
    }

    pub fn active_playlist(&self) -> Option<&Playlist> {
        self.playlists.get(self.active_playlist)
    }

    pub fn playing_track(&self) -> Option<&Track> {
        self.playing_track_id.and_then(|id| self.tracks.get(id))
    }

    pub fn is_playing_visible_view(&self) -> bool {
        if self.detail_view.is_some() || self.search_results_ids.is_some() {
            self.playing_track_id
                .is_some_and(|id| self.visible_tracks().iter().any(|t| t.id == id))
        } else {
            self.playing_track_id.is_some() && self.playing_playlist == self.active_playlist
        }
    }

    pub fn playing_context_label(&self) -> Option<String> {
        if let Some(id) = self.playing_track_id {
            if let Some(ref d) = self.detail_view
                && d.track_ids.contains(&id)
            {
                return Some(d.title.clone());
            }
            if let Some(ref ids) = self.search_results_ids
                && ids.contains(&id)
            {
                let q = self.search_query.trim();
                return Some(self.tf("search.results_title", &[("query", q)]));
            }
        }
        self.playlists
            .get(self.playing_playlist)
            .map(|p| p.name.clone())
    }

    pub fn next_track_spotify_id(&self) -> Option<String> {
        self.upcoming_tracks().first().map(|t| t.spotify_id.clone())
    }

    fn active_playback_ids(&self) -> Vec<usize> {
        if let Some(ref d) = self.detail_view
            && !d.track_ids.is_empty()
        {
            return d.track_ids.clone();
        }
        if let Some(ref search_ids) = self.search_results_ids {
            search_ids.clone()
        } else {
            self.playlist_track_ids(self.playing_playlist)
        }
    }

    pub fn upcoming_tracks(&self) -> Vec<&Track> {
        let ids = self.active_playback_ids();
        if ids.is_empty() {
            return vec![];
        }
        let start = self
            .playing_track_id
            .and_then(|cur| ids.iter().position(|&id| id == cur))
            .map(|pos| pos + 1)
            .unwrap_or(0);

        let count = if ids.len() <= 1 {
            ids.len()
        } else {
            (ids.len() - 1).min(20)
        };
        (0..count)
            .filter_map(|offset| {
                let idx = (start + offset) % ids.len();
                let id = ids[idx];
                if Some(id) == self.playing_track_id && ids.len() > 1 {
                    None
                } else {
                    self.tracks.get(id)
                }
            })
            .collect()
    }

    pub fn active_playlist_total_secs(&self) -> u64 {
        self.visible_tracks().iter().map(|t| t.duration_secs).sum()
    }

    pub fn playlist_subtitle(&self, idx: usize) -> String {
        let p = &self.playlists[idx];
        let count = if p.is_liked_collection {
            self.playlist_track_ids(idx).len()
        } else if p.tracks_loaded {
            p.track_ids.len()
        } else {
            p.total_tracks
        };
        let count_s = count.to_string();
        if p.is_liked_collection {
            self.tf("library.liked_count", &[("count", &count_s)])
        } else {
            self.tf(
                "library.playlist_subtitle",
                &[("count", &count_s), ("owner", &p.owner)],
            )
        }
    }

    pub fn next_track(&mut self) {
        let ids = self.active_playback_ids();
        if ids.is_empty() {
            return;
        }
        let next_idx = match self
            .playing_track_id
            .and_then(|cur| ids.iter().position(|&id| id == cur))
        {
            Some(pos) if self.shuffle && ids.len() > 2 => (pos + 2) % ids.len(),
            Some(pos) => (pos + 1) % ids.len(),
            None => 0,
        };
        let next_id = ids[next_idx];
        self.playing_track_id = Some(next_id);
        self.elapsed_secs = 0.0;
        self.is_playing = true;
        if let Some(t) = self.tracks.get(next_id) {
            self.pending_actions.push(AppAction::PlayTrack {
                spotify_id: t.spotify_id.clone(),
            });
        }
    }

    pub fn prev_track(&mut self) {
        if self.elapsed_secs > 3.0 {
            self.elapsed_secs = 0.0;
            self.pending_actions.push(AppAction::SeekMs(0));
            return;
        }
        let ids = self.active_playback_ids();
        if ids.is_empty() {
            return;
        }
        let prev_idx = match self
            .playing_track_id
            .and_then(|cur| ids.iter().position(|&id| id == cur))
        {
            Some(pos) => wrap_step(pos, -1, ids.len()),
            None => 0,
        };
        let prev_id = ids[prev_idx];
        self.playing_track_id = Some(prev_id);
        self.elapsed_secs = 0.0;
        self.is_playing = true;
        if let Some(t) = self.tracks.get(prev_id) {
            self.pending_actions.push(AppAction::PlayTrack {
                spotify_id: t.spotify_id.clone(),
            });
        }
    }

    fn seek(&mut self, delta: f64) {
        let Some(track) = self.playing_track() else {
            return;
        };
        let max = track.duration_secs as f64;
        self.elapsed_secs = (self.elapsed_secs + delta).clamp(0.0, max);
        self.pending_actions
            .push(AppAction::SeekMs((self.elapsed_secs * 1000.0) as u32));
    }

    pub fn on_end_of_track(&mut self) {
        if self.repeat {
            if let Some(t) = self.playing_track() {
                let spotify_id = t.spotify_id.clone();
                self.elapsed_secs = 0.0;
                self.is_playing = true;
                self.pending_actions
                    .push(AppAction::PlayTrack { spotify_id });
            }
        } else {
            self.next_track();
        }
    }

    pub fn tick(&mut self, dt_secs: f64) {
        if let Some(rem) = self.search_debounce_secs {
            let next = rem - dt_secs;
            if next <= 0.0 {
                self.search_debounce_secs = None;
                let q = self.search_query.trim().to_string();
                if !self.demo_mode && q.chars().count() >= 2 {
                    self.dispatch_current_search_tab(q);
                }
            } else {
                self.search_debounce_secs = Some(next);
            }
        }

        if !self.is_playing {
            return;
        }
        let Some(duration) = self.playing_track().map(|t| t.duration_secs as f64) else {
            return;
        };
        self.elapsed_secs = (self.elapsed_secs + dt_secs).min(duration);
        if self.demo_mode && self.elapsed_secs >= duration {
            self.on_end_of_track();
        }
    }

    fn clamp_track_selection(&mut self) {
        let len = self.visible_tracks().len();
        if len == 0 {
            self.selected_track_row = 0;
        } else if self.selected_track_row >= len {
            self.selected_track_row = len - 1;
        }
    }

    fn toggle_play_pause(&mut self) {
        if self.playing_track_id.is_some() {
            self.is_playing = !self.is_playing;
            self.pending_actions.push(if self.is_playing {
                AppAction::Resume
            } else {
                AppAction::Pause
            });
        } else if let Some(first_id) = self.visible_tracks().first().map(|t| t.id) {
            self.play_track_by_id(first_id, self.active_playlist);
        }
    }

    fn play_track_by_id(&mut self, track_id: usize, playlist_idx: usize) {
        let Some((spotify_id, title)) = self
            .tracks
            .get(track_id)
            .map(|t| (t.spotify_id.clone(), t.title.clone()))
        else {
            return;
        };
        self.playing_track_id = Some(track_id);
        self.playing_playlist = playlist_idx;
        self.elapsed_secs = 0.0;
        self.is_playing = true;
        if !self.demo_mode {
            self.status_message = Some(self.tf("library.playing", &[("title", &title)]));
        }
        self.pending_actions
            .push(AppAction::PlayTrack { spotify_id });
    }

    fn toggle_like_track_id(&mut self, track_id: usize) {
        if let Some(track) = self.tracks.get_mut(track_id) {
            track.liked = !track.liked;
            let spotify_id = track.spotify_id.clone();
            let liked = track.liked;
            self.pending_actions
                .push(AppAction::SetLike { spotify_id, liked });
        }
        self.clamp_track_selection();
    }

    fn select_and_activate_playlist(&mut self, playlist_idx: usize) {
        if playlist_idx >= self.playlists.len() {
            return;
        }
        self.selected_playlist = playlist_idx;
        self.active_playlist = playlist_idx;
        self.selected_track_row = 0;
        self.clear_search();
        self.focus = Focus::Tracks;

        let lang = self.lang;
        if let Some(p) = self.playlists.get(self.active_playlist)
            && !p.tracks_loaded
            && !self.demo_mode
        {
            self.status_message = Some(lang.tf("library.loading", &[("name", &p.name)]));
            self.pending_actions.push(AppAction::LoadPlaylist {
                playlist_idx: self.active_playlist,
                spotify_id: p.spotify_id.clone(),
                is_liked: p.is_liked_collection,
            });
        }
    }

    fn seek_to_ratio(&mut self, ratio: f64) {
        let Some(track) = self.playing_track() else {
            return;
        };
        let max = track.duration_secs as f64;
        self.elapsed_secs = (ratio.clamp(0.0, 1.0) * max).clamp(0.0, max);
        self.pending_actions
            .push(AppAction::SeekMs((self.elapsed_secs * 1000.0) as u32));
    }

    fn set_volume_level(&mut self, volume: u8) {
        self.muted = false;
        self.volume = volume.min(100);
        self.pending_actions.push(AppAction::SetVolume {
            volume: self.volume,
            muted: self.muted,
        });
    }
}

fn wrap_step(index: usize, delta: isize, len: usize) -> usize {
    let n = len as isize;
    (index as isize + delta).rem_euclid(n) as usize
}

pub fn format_mm_ss(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

pub fn format_total_duration(secs: u64) -> String {
    let mins = secs / 60;
    let rem = secs % 60;
    format!("{mins} min {rem:02} s")
}
