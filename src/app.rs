use std::collections::{HashMap, HashSet};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::TableState;
use ratatui_image::protocol::Protocol;

use crate::covers::CoverSlot;
use crate::player_icons::HeaderIcons;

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

#[derive(Default, Debug, Clone)]
pub struct UiHitMap {
    pub nav_back: Option<Rect>,
    pub nav_fwd: Option<Rect>,
    pub home_btn: Option<Rect>,
    pub search_box: Option<Rect>,
    pub search_hint: Option<Rect>,

    pub sidebar_area: Option<Rect>,
    pub playlist_cards: Vec<(Rect, usize)>,

    pub banner_play_btn: Option<Rect>,
    pub banner_heart_btn: Option<Rect>,

    pub search_tabs: Vec<(Rect, SearchTab)>,
    pub detail_tabs: Vec<(Rect, bool)>,
    pub detail_back_btn: Option<Rect>,

    pub tracks_area: Option<Rect>,
    pub track_rows: Vec<(Rect, usize)>,
    pub track_play_cells: Vec<(Rect, usize)>,
    pub track_heart_cells: Vec<(Rect, usize)>,
    pub result_rows: Vec<(Rect, usize)>,

    pub queue_items: Vec<(Rect, usize)>,
    pub now_playing_heart: Option<Rect>,

    pub scrubber_bar: Option<Rect>,
    pub transport_shuffle: Option<Rect>,
    pub transport_prev: Option<Rect>,
    pub transport_play: Option<Rect>,
    pub transport_next: Option<Rect>,
    pub transport_repeat: Option<Rect>,
    pub player_heart: Option<Rect>,
    pub volume_area: Option<Rect>,
    pub volume_slider: Option<Rect>,
    pub volume_mute: Option<Rect>,
}

impl UiHitMap {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

fn rect_contains(rect: Rect, col: u16, row: u16) -> bool {
    rect.width > 0
        && rect.height > 0
        && col >= rect.x
        && col < rect.x.saturating_add(rect.width)
        && row >= rect.y
        && row < rect.y.saturating_add(rect.height)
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
    pub demo_mode: bool,
    pub username: String,
    pub status_message: Option<String>,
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
    transport_icons: HashMap<(bool, bool, bool), Protocol>,
    header_icons: Option<HeaderIcons>,
    requested_covers: HashSet<(CoverSlot, String)>,
    pub hit_map: UiHitMap,
    pub track_table_state: TableState,
}

impl App {
    pub fn new_live() -> Self {
        Self {
            demo_mode: false,
            username: "Spotify".to_string(),
            status_message: Some("Cargando tu biblioteca de Spotify...".to_string()),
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
            transport_icons: HashMap::new(),
            header_icons: None,
            requested_covers: HashSet::new(),
            hit_map: UiHitMap::default(),
            track_table_state: TableState::default(),
        }
    }

    pub fn demo() -> Self {
        let mut app = Self {
            demo_mode: true,
            username: "Markus (Demo)".to_string(),
            status_message: Some("Modo demo offline".to_string()),
            focus: Focus::Tracks,
            playlists: vec![],
            tracks: vec![],
            track_index_by_spotify_id: HashMap::new(),
            selected_playlist: 1,
            active_playlist: 1,
            selected_track_row: 0,
            playing_track_id: Some(0),
            playing_playlist: 1,
            is_playing: true,
            elapsed_secs: 84.0,
            shuffle: true,
            repeat: false,
            volume: 70,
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
            transport_icons: HashMap::new(),
            header_icons: None,
            requested_covers: HashSet::new(),
            hit_map: UiHitMap::default(),
            track_table_state: TableState::default(),
        };

        let demo_tracks = vec![
            ("demo0", "Blinding Lights", "The Weeknd", "After Hours", "2020", 200, true),
            ("demo1", "As It Was", "Harry Styles", "Harry's House", "2022", 167, true),
            ("demo2", "Levitating", "Dua Lipa", "Future Nostalgia", "2020", 203, false),
            ("demo3", "Starboy", "The Weeknd, Daft Punk", "Starboy", "2016", 230, true),
            ("demo4", "Heat Waves", "Glass Animals", "Dreamland", "2020", 238, false),
            ("demo5", "Instant Crush", "Daft Punk, Julian Casablancas", "Random Access Memories", "2013", 337, true),
            ("demo6", "Save Your Tears", "The Weeknd", "After Hours", "2020", 215, false),
            ("demo7", "Midnight City", "M83", "Hurry Up, We're Dreaming", "2011", 243, true),
            ("demo8", "Do I Wanna Know?", "Arctic Monkeys", "AM", "2013", 272, true),
            ("demo9", "Nightcall", "Kavinsky", "OutRun", "2010", 258, false),
            ("demo10", "Resonance", "HOME", "Odyssey", "2014", 212, true),
            ("demo11", "Dreams", "Fleetwood Mac", "Rumours", "1977", 257, false),
        ];

        for (sid, title, artist, album, year, duration_secs, liked) in demo_tracks {
            app.upsert_track(Track {
                id: 0,
                spotify_id: sid.to_string(),
                title: title.to_string(),
                artist: artist.to_string(),
                album: album.to_string(),
                year: year.to_string(),
                duration_secs,
                liked,
                cover_url: None,
            });
        }

        app.playlists = vec![
            Playlist {
                spotify_id: "liked".to_string(),
                icon: "♥".to_string(),
                name: "Canciones que te gustan".to_string(),
                description: "Tus pistas marcadas con Me gusta".to_string(),
                owner: "Markus".to_string(),
                accent: Color::Rgb(118, 92, 232),
                cover_url: None,
                is_liked_collection: true,
                total_tracks: 7,
                tracks_loaded: true,
                track_ids: vec![],
            },
            Playlist {
                spotify_id: "daily1".to_string(),
                icon: "♫".to_string(),
                name: "Daily Mix 1".to_string(),
                description: "The Weeknd, Harry Styles, Dua Lipa, Daft Punk y más".to_string(),
                owner: "Spotify".to_string(),
                accent: SPOTIFY_GREEN,
                cover_url: None,
                is_liked_collection: false,
                total_tracks: 8,
                tracks_loaded: true,
                track_ids: vec![0, 1, 2, 3, 4, 5, 6, 7],
            },
            Playlist {
                spotify_id: "coding".to_string(),
                icon: "♫".to_string(),
                name: "Coding Focus".to_string(),
                description: "Synthwave, electrónica y ritmo constante para programar".to_string(),
                owner: "Markus".to_string(),
                accent: Color::Rgb(78, 168, 222),
                cover_url: None,
                is_liked_collection: false,
                total_tracks: 5,
                tracks_loaded: true,
                track_ids: vec![5, 7, 9, 10, 0],
            },
            Playlist {
                spotify_id: "discover".to_string(),
                icon: "♫".to_string(),
                name: "Discover Weekly".to_string(),
                description: "Tu selección semanal de nueva música y joyas ocultas".to_string(),
                owner: "Spotify".to_string(),
                accent: Color::Rgb(224, 122, 95),
                cover_url: None,
                is_liked_collection: false,
                total_tracks: 5,
                tracks_loaded: true,
                track_ids: vec![4, 8, 9, 10, 11],
            },
            Playlist {
                spotify_id: "rock".to_string(),
                icon: "♫".to_string(),
                name: "Rock Classics".to_string(),
                description: "Himnos atemporales de guitarras y clásicos modernos".to_string(),
                owner: "Spotify".to_string(),
                accent: Color::Rgb(231, 111, 81),
                cover_url: None,
                is_liked_collection: false,
                total_tracks: 4,
                tracks_loaded: true,
                track_ids: vec![8, 11, 5, 7],
            },
            Playlist {
                spotify_id: "night".to_string(),
                icon: "♫".to_string(),
                name: "Night Drive".to_string(),
                description: "Luces de neón y carretera nocturna".to_string(),
                owner: "Markus".to_string(),
                accent: Color::Rgb(155, 93, 229),
                cover_url: None,
                is_liked_collection: false,
                total_tracks: 6,
                tracks_loaded: true,
                track_ids: vec![0, 3, 6, 7, 9, 10],
            },
        ];

        app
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
        self.status_message = Some("Biblioteca cargada".to_string());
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
        if let Some(p) = self.playlists.get_mut(playlist_idx) {
            p.total_tracks = ids.len();
            p.track_ids = ids;
            p.tracks_loaded = true;
            self.status_message = Some(format!("{} ({} canciones)", p.name, p.total_tracks));
        }
        self.clamp_track_selection();
    }

    pub fn apply_search_results(&mut self, query: String, offset: u32, incoming: Vec<Track>) {
        // Ignore stale responses if the user already changed or cleared the query
        if !self.search_query.trim().eq_ignore_ascii_case(query.trim()) {
            return;
        }
        self.search_loading_more = false;
        let fetched = incoming.len();
        let mut new_ids = Vec::with_capacity(fetched);
        for t in incoming {
            new_ids.push(self.upsert_track(t));
        }

        if offset == 0 {
            self.search_results_ids = Some(new_ids);
            self.selected_track_row = 0;
        } else {
            let list = self.search_results_ids.get_or_insert_with(Vec::new);
            for id in new_ids {
                if !list.contains(&id) {
                    list.push(id);
                }
            }
        }

        self.search_next_offset = offset.saturating_add(30);
        self.search_has_more = fetched >= 10 && self.search_next_offset < 1000;
        let total = self.search_results_ids.as_ref().map(|v| v.len()).unwrap_or(0);
        self.status_message = Some(format!("{total} resultados en Spotify"));
    }

    pub fn on_search_error(&mut self, msg: String) {
        self.search_loading_more = false;
        self.artists_loading_more = false;
        self.albums_loading_more = false;
        if let Some(ref mut d) = self.detail_view {
            d.loading = false;
        }
        self.status_message = Some(msg);
    }

    pub fn apply_artist_results(&mut self, query: String, offset: u32, incoming: Vec<ArtistItem>) {
        if !self.search_query.trim().eq_ignore_ascii_case(query.trim()) {
            return;
        }
        self.artists_loading_more = false;
        let fetched = incoming.len();
        if offset == 0 {
            self.search_artists = incoming;
            self.selected_result_row = 0;
        } else {
            for a in incoming {
                if !self.search_artists.iter().any(|x| x.spotify_id == a.spotify_id) {
                    self.search_artists.push(a);
                }
            }
        }
        self.artists_next_offset = offset.saturating_add(20);
        self.artists_has_more = fetched >= 10 && self.artists_next_offset < 1000;
        self.status_message = Some(format!("{} artistas encontrados", self.search_artists.len()));
    }

    pub fn apply_album_results(&mut self, query: String, offset: u32, incoming: Vec<AlbumItem>) {
        if !self.search_query.trim().eq_ignore_ascii_case(query.trim()) {
            return;
        }
        self.albums_loading_more = false;
        let fetched = incoming.len();
        if offset == 0 {
            self.search_albums = incoming;
            self.selected_result_row = 0;
        } else {
            for a in incoming {
                if !self.search_albums.iter().any(|x| x.spotify_id == a.spotify_id) {
                    self.search_albums.push(a);
                }
            }
        }
        self.albums_next_offset = offset.saturating_add(20);
        self.albums_has_more = fetched >= 10 && self.albums_next_offset < 1000;
        self.status_message = Some(format!("{} álbumes encontrados", self.search_albums.len()));
    }

    pub fn apply_album_tracks(&mut self, incoming: Vec<Track>) {
        let mut ids = Vec::with_capacity(incoming.len());
        for t in incoming {
            ids.push(self.upsert_track(t));
        }
        let count = ids.len();
        if let Some(ref mut d) = self.detail_view {
            if d.kind == DetailKind::Album {
                d.track_ids = ids;
                d.loading = false;
                self.selected_track_row = 0;
                self.status_message = Some(format!("{} ({count} canciones)", d.title));
            }
        }
    }

    pub fn apply_artist_details(&mut self, incoming_tracks: Vec<Track>, incoming_albums: Vec<AlbumItem>) {
        let mut ids = Vec::with_capacity(incoming_tracks.len());
        for t in incoming_tracks {
            ids.push(self.upsert_track(t));
        }
        let t_count = ids.len();
        let a_count = incoming_albums.len();
        if let Some(ref mut d) = self.detail_view {
            if d.kind == DetailKind::Artist {
                d.track_ids = ids;
                d.albums = incoming_albums;
                d.loading = false;
                self.selected_track_row = 0;
                self.status_message = Some(format!(
                    "{} ({t_count} canciones · {a_count} álbumes)",
                    d.title
                ));
            }
        }
    }

    pub fn is_search_mode(&self) -> bool {
        self.detail_view.is_none()
            && (!self.search_query.is_empty()
                || self.search_results_ids.is_some()
                || !self.search_artists.is_empty()
                || !self.search_albums.is_empty())
    }

    pub fn showing_artists_list(&self) -> bool {
        self.detail_view.is_none() && self.is_search_mode() && self.search_tab == SearchTab::Artists
    }

    pub fn showing_albums_list(&self) -> bool {
        (self.detail_view.is_none() && self.is_search_mode() && self.search_tab == SearchTab::Albums)
            || (self
                .detail_view
                .as_ref()
                .is_some_and(|d| d.kind == DetailKind::Artist)
                && self.detail_show_albums)
    }

    pub fn visible_albums(&self) -> &[AlbumItem] {
        if let Some(ref d) = self.detail_view {
            if d.kind == DetailKind::Artist && self.detail_show_albums {
                return &d.albums;
            }
        }
        &self.search_albums
    }

    pub fn set_search_tab(&mut self, tab: SearchTab) {
        self.search_tab = tab;
        self.selected_result_row = 0;
        let q = self.search_query.trim().to_string();
        if q.is_empty() {
            return;
        }
        if self.demo_mode {
            self.populate_demo_search_tab(&q, tab);
            return;
        }
        match tab {
            SearchTab::Tracks => {
                if !q.eq_ignore_ascii_case(&self.last_dispatched_search) {
                    self.start_global_search(q);
                }
            }
            SearchTab::Artists => {
                if !q.eq_ignore_ascii_case(&self.last_artists_query) {
                    self.start_artist_search(q);
                }
            }
            SearchTab::Albums => {
                if !q.eq_ignore_ascii_case(&self.last_albums_query) {
                    self.start_album_search(q);
                }
            }
        }
    }

    fn populate_demo_search_tab(&mut self, query: &str, tab: SearchTab) {
        let q = query.to_lowercase();
        match tab {
            SearchTab::Tracks => {}
            SearchTab::Artists => {
                let mut seen = HashSet::new();
                self.search_artists = self
                    .tracks
                    .iter()
                    .filter(|t| t.artist.to_lowercase().contains(&q) || t.title.to_lowercase().contains(&q))
                    .filter(|t| seen.insert(t.artist.clone()))
                    .map(|t| ArtistItem {
                        spotify_id: format!("demo_artist_{}", t.id),
                        name: t.artist.clone(),
                        genres: "Demo".to_string(),
                        cover_url: t.cover_url.clone(),
                    })
                    .collect();
            }
            SearchTab::Albums => {
                let mut seen = HashSet::new();
                self.search_albums = self
                    .tracks
                    .iter()
                    .filter(|t| {
                        t.album.to_lowercase().contains(&q)
                            || t.artist.to_lowercase().contains(&q)
                            || t.title.to_lowercase().contains(&q)
                    })
                    .filter(|t| seen.insert(t.album.clone()))
                    .map(|t| {
                        let count = self.tracks.iter().filter(|x| x.album == t.album).count();
                        AlbumItem {
                            spotify_id: format!("demo_album_{}", t.id),
                            name: t.album.clone(),
                            artist: t.artist.clone(),
                            year: t.year.clone(),
                            total_tracks: count,
                            cover_url: t.cover_url.clone(),
                        }
                    })
                    .collect();
            }
        }
    }

    pub fn open_artist(&mut self, idx: usize) {
        let Some(artist) = self.search_artists.get(idx).cloned() else {
            return;
        };
        self.detail_show_albums = false;
        self.selected_track_row = 0;
        self.selected_result_row = 0;
        self.focus = Focus::Tracks;

        if self.demo_mode {
            let track_ids: Vec<usize> = self
                .tracks
                .iter()
                .filter(|t| t.artist == artist.name)
                .map(|t| t.id)
                .collect();
            let mut seen = HashSet::new();
            let albums: Vec<AlbumItem> = self
                .tracks
                .iter()
                .filter(|t| t.artist == artist.name && seen.insert(t.album.clone()))
                .map(|t| AlbumItem {
                    spotify_id: format!("demo_album_{}", t.id),
                    name: t.album.clone(),
                    artist: t.artist.clone(),
                    year: t.year.clone(),
                    total_tracks: self.tracks.iter().filter(|x| x.album == t.album).count(),
                    cover_url: t.cover_url.clone(),
                })
                .collect();
            self.detail_view = Some(DetailView {
                kind: DetailKind::Artist,
                title: artist.name,
                subtitle: artist.genres,
                meta: "Artista".to_string(),
                cover_url: artist.cover_url,
                track_ids,
                albums,
                loading: false,
            });
            return;
        }

        self.status_message = Some(format!("Cargando {}...", artist.name));
        self.detail_view = Some(DetailView {
            kind: DetailKind::Artist,
            title: artist.name.clone(),
            subtitle: artist.genres,
            meta: "Artista".to_string(),
            cover_url: artist.cover_url,
            track_ids: vec![],
            albums: vec![],
            loading: true,
        });
        self.pending_actions.push(AppAction::LoadArtist {
            spotify_id: artist.spotify_id,
            name: artist.name,
        });
    }

    pub fn open_album(&mut self, idx: usize) {
        let Some(album) = self.visible_albums().get(idx).cloned() else {
            return;
        };
        self.detail_show_albums = false;
        self.selected_track_row = 0;
        self.selected_result_row = 0;
        self.focus = Focus::Tracks;

        if self.demo_mode {
            let track_ids: Vec<usize> = self
                .tracks
                .iter()
                .filter(|t| t.album == album.name)
                .map(|t| t.id)
                .collect();
            self.detail_view = Some(DetailView {
                kind: DetailKind::Album,
                title: album.name,
                subtitle: album.artist,
                meta: album.year,
                cover_url: album.cover_url,
                track_ids,
                albums: vec![],
                loading: false,
            });
            return;
        }

        self.status_message = Some(format!("Cargando {}...", album.name));
        self.detail_view = Some(DetailView {
            kind: DetailKind::Album,
            title: album.name.clone(),
            subtitle: album.artist,
            meta: album.year.clone(),
            cover_url: album.cover_url.clone(),
            track_ids: vec![],
            albums: vec![],
            loading: true,
        });
        self.pending_actions.push(AppAction::LoadAlbum {
            spotify_id: album.spotify_id,
            name: album.name,
            year: album.year,
            cover_url: album.cover_url,
        });
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    pub fn apply_cover(&mut self, slot: CoverSlot, url: String, protocol: Protocol) {
        match slot {
            CoverSlot::Banner => {
                self.banner_covers.insert(url, protocol);
            }
            CoverSlot::NowPlaying => {
                self.now_playing_covers.insert(url, protocol);
            }
            CoverSlot::SidebarThumb => {
                self.sidebar_covers.insert(url, protocol);
            }
            CoverSlot::PlayerThumb => {
                self.player_covers.insert(url, protocol);
            }
        }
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
        if let Some(url) = self.desired_banner_cover_url() {
            if !self.banner_covers.contains_key(&url)
                && self.requested_covers.insert((CoverSlot::Banner, url.clone()))
            {
                out.push((CoverSlot::Banner, url));
            }
        }
        if let Some(url) = self.desired_now_playing_cover_url() {
            if !self.now_playing_covers.contains_key(&url)
                && self
                    .requested_covers
                    .insert((CoverSlot::NowPlaying, url.clone()))
            {
                out.push((CoverSlot::NowPlaying, url));
            }
        }
        if let Some(url) = self.playing_track().and_then(|t| t.cover_url.clone()) {
            if !self.player_covers.contains_key(&url)
                && self
                    .requested_covers
                    .insert((CoverSlot::PlayerThumb, url.clone()))
            {
                out.push((CoverSlot::PlayerThumb, url));
            }
        }
        // Preload small sidebar thumbnails around the selected playlist
        if !self.playlists.is_empty() {
            let start = self.selected_playlist.saturating_sub(6);
            let end = (self.selected_playlist + 12).min(self.playlists.len());
            for p in &self.playlists[start..end] {
                if let Some(ref url) = p.cover_url {
                    if !self.sidebar_covers.contains_key(url)
                        && self
                            .requested_covers
                            .insert((CoverSlot::SidebarThumb, url.clone()))
                    {
                        out.push((CoverSlot::SidebarThumb, url.clone()));
                    }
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

    pub fn next_track_spotify_id(&self) -> Option<String> {
        self.upcoming_tracks()
            .first()
            .map(|t| t.spotify_id.clone())
    }

    fn active_playback_ids(&self) -> Vec<usize> {
        if let Some(ref d) = self.detail_view {
            if !d.track_ids.is_empty() {
                return d.track_ids.clone();
            }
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
        if p.is_liked_collection {
            format!("{count} canciones")
        } else {
            format!("{count} pistas · {}", p.owner)
        }
    }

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
            KeyCode::Char('n') => self.next_track(),
            KeyCode::Char('p') => self.prev_track(),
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

    fn on_search_key(&mut self, code: KeyCode) {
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
                            self.selected_track_row = wrap_step(self.selected_track_row, delta, len);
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

                if let Some(p) = self.playlists.get(self.active_playlist) {
                    if !p.tracks_loaded && !self.demo_mode {
                        self.status_message = Some(format!("Cargando {}...", p.name));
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
                        self.status_message = Some(format!("Reproduciendo {title}"));
                    }
                    self.pending_actions.push(AppAction::PlayTrack { spotify_id });
                }
            }
            Focus::Search => {}
        }
    }

    fn toggle_like_selected(&mut self) {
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

    pub fn next_track(&mut self) {
        let ids = if let Some(ref search_ids) = self.search_results_ids {
            search_ids.clone()
        } else {
            self.playlist_track_ids(self.playing_playlist)
        };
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
        let ids = if let Some(ref search_ids) = self.search_results_ids {
            search_ids.clone()
        } else {
            self.playlist_track_ids(self.playing_playlist)
        };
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
                self.pending_actions.push(AppAction::PlayTrack { spotify_id });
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

    pub fn on_mouse(&mut self, mouse: MouseEvent) {
        let col = mouse.column;
        let row = mouse.row;
        let hit = self.hit_map.clone();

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
                        if self.focus == Focus::Search && !self.demo_mode && !self.search_query.trim().is_empty() {
                            self.on_search_key(KeyCode::Enter);
                        } else if !self.search_query.is_empty() || self.search_results_ids.is_some() {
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

                // Sidebar: playlist cards
                for (r, p_idx) in hit.playlist_cards {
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
                if hit.banner_play_btn.is_some_and(|r| rect_contains(r, col, row)) {
                    if self.playing_track_id.is_some() && self.playing_playlist == self.active_playlist {
                        self.toggle_play_pause();
                    } else if let Some(first_id) = self.visible_tracks().first().map(|t| t.id) {
                        self.play_track_by_id(first_id, self.active_playlist);
                    }
                    return;
                }
                if hit.banner_heart_btn.is_some_and(|r| rect_contains(r, col, row)) {
                    self.toggle_like_selected();
                    return;
                }

                // Search tabs (Canciones / Artistas / Álbumes) & Detail tabs / Back button
                if hit.detail_back_btn.is_some_and(|r| rect_contains(r, col, row)) {
                    self.detail_view = None;
                    self.detail_show_albums = false;
                    return;
                }
                for (r, tab) in hit.search_tabs {
                    if rect_contains(r, col, row) {
                        self.set_search_tab(tab);
                        return;
                    }
                }
                for (r, show_albums) in hit.detail_tabs {
                    if rect_contains(r, col, row) {
                        self.detail_show_albums = show_albums;
                        self.selected_result_row = 0;
                        return;
                    }
                }
                // Artist / Album result rows: click opens directly
                for (r, row_idx) in hit.result_rows {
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
                for (r, row_idx) in hit.track_heart_cells {
                    if rect_contains(r, col, row) {
                        if let Some(track_id) = self.visible_tracks().get(row_idx).map(|t| t.id) {
                            self.toggle_like_track_id(track_id);
                        }
                        return;
                    }
                }
                // Track table: # / play column plays immediately
                for (r, row_idx) in hit.track_play_cells {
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
                for (r, row_idx) in hit.track_rows {
                    if rect_contains(r, col, row) {
                        let already_selected =
                            self.focus == Focus::Tracks && self.selected_track_row == row_idx;
                        self.focus = Focus::Tracks;
                        self.selected_track_row = row_idx;
                        if already_selected {
                            if let Some(track_id) = self.visible_tracks().get(row_idx).map(|t| t.id) {
                                self.play_track_by_id(track_id, self.active_playlist);
                            }
                        }
                        return;
                    }
                }

                // Now Playing panel: like heart & upcoming queue items
                if hit.now_playing_heart.is_some_and(|r| rect_contains(r, col, row)) {
                    if let Some(id) = self.playing_track_id {
                        self.toggle_like_track_id(id);
                    }
                    return;
                }
                for (r, track_id) in hit.queue_items {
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
                if hit.transport_shuffle.is_some_and(|r| rect_contains(r, col, row)) {
                    self.shuffle = !self.shuffle;
                    return;
                }
                if hit.transport_prev.is_some_and(|r| rect_contains(r, col, row)) {
                    self.prev_track();
                    return;
                }
                if hit.transport_play.is_some_and(|r| rect_contains(r, col, row)) {
                    self.toggle_play_pause();
                    return;
                }
                if hit.transport_next.is_some_and(|r| rect_contains(r, col, row)) {
                    self.next_track();
                    return;
                }
                if hit.transport_repeat.is_some_and(|r| rect_contains(r, col, row)) {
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
            self.status_message = Some(format!("Reproduciendo {title}"));
        }
        self.pending_actions.push(AppAction::PlayTrack { spotify_id });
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

        if let Some(p) = self.playlists.get(self.active_playlist) {
            if !p.tracks_loaded && !self.demo_mode {
                self.status_message = Some(format!("Cargando {}...", p.name));
                self.pending_actions.push(AppAction::LoadPlaylist {
                    playlist_idx: self.active_playlist,
                    spotify_id: p.spotify_id.clone(),
                    is_liked: p.is_liked_collection,
                });
            }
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

    fn clear_search(&mut self) {
        self.search_query.clear();
        self.search_results_ids = None;
        self.search_artists.clear();
        self.search_albums.clear();
        self.detail_view = None;
        self.detail_show_albums = false;
        self.search_debounce_secs = None;
        self.last_dispatched_search.clear();
        self.last_artists_query.clear();
        self.last_albums_query.clear();
        self.search_has_more = false;
        self.artists_has_more = false;
        self.albums_has_more = false;
        self.search_loading_more = false;
        self.artists_loading_more = false;
        self.albums_loading_more = false;
        self.selected_result_row = 0;
        self.clamp_track_selection();
    }

    fn dispatch_current_search_tab(&mut self, query: String) {
        match self.search_tab {
            SearchTab::Tracks => {
                if !query.eq_ignore_ascii_case(&self.last_dispatched_search) {
                    self.start_global_search(query);
                }
            }
            SearchTab::Artists => {
                if !query.eq_ignore_ascii_case(&self.last_artists_query) {
                    self.start_artist_search(query);
                }
            }
            SearchTab::Albums => {
                if !query.eq_ignore_ascii_case(&self.last_albums_query) {
                    self.start_album_search(query);
                }
            }
        }
    }

    fn start_global_search(&mut self, query: String) {
        self.last_dispatched_search = query.clone();
        self.search_next_offset = 0;
        self.search_has_more = false;
        self.search_loading_more = true;
        self.status_message = Some(format!("Buscando \"{query}\" en Spotify..."));
        self.pending_actions
            .push(AppAction::SearchGlobal { query, offset: 0 });
    }

    fn start_artist_search(&mut self, query: String) {
        self.last_artists_query = query.clone();
        self.artists_next_offset = 0;
        self.artists_has_more = false;
        self.artists_loading_more = true;
        self.status_message = Some(format!("Buscando artistas \"{query}\"..."));
        self.pending_actions
            .push(AppAction::SearchArtists { query, offset: 0 });
    }

    fn start_album_search(&mut self, query: String) {
        self.last_albums_query = query.clone();
        self.albums_next_offset = 0;
        self.albums_has_more = false;
        self.albums_loading_more = true;
        self.status_message = Some(format!("Buscando álbumes \"{query}\"..."));
        self.pending_actions
            .push(AppAction::SearchAlbums { query, offset: 0 });
    }

    fn maybe_load_more_artists(&mut self) {
        if self.demo_mode || !self.artists_has_more || self.artists_loading_more {
            return;
        }
        if self.selected_result_row.saturating_add(6) >= self.search_artists.len() {
            let q = self.search_query.trim().to_string();
            if !q.is_empty() {
                self.artists_loading_more = true;
                self.status_message = Some("Cargando más artistas...".to_string());
                self.pending_actions.push(AppAction::SearchArtists {
                    query: q,
                    offset: self.artists_next_offset,
                });
            }
        }
    }

    fn maybe_load_more_albums(&mut self) {
        if self.demo_mode || !self.albums_has_more || self.albums_loading_more {
            return;
        }
        if self.selected_result_row.saturating_add(6) >= self.search_albums.len() {
            let q = self.search_query.trim().to_string();
            if !q.is_empty() {
                self.albums_loading_more = true;
                self.status_message = Some("Cargando más álbumes...".to_string());
                self.pending_actions.push(AppAction::SearchAlbums {
                    query: q,
                    offset: self.albums_next_offset,
                });
            }
        }
    }

    fn maybe_load_more_search(&mut self) {
        if self.demo_mode || !self.search_has_more || self.search_loading_more {
            return;
        }
        let Some(ref ids) = self.search_results_ids else {
            return;
        };
        if self.selected_track_row.saturating_add(8) >= ids.len() {
            let q = self.search_query.trim().to_string();
            if !q.is_empty() {
                self.search_loading_more = true;
                self.status_message = Some("Cargando más resultados...".to_string());
                self.pending_actions.push(AppAction::SearchGlobal {
                    query: q,
                    offset: self.search_next_offset,
                });
            }
        }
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
