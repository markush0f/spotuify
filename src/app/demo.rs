//! Offline `--demo` seed data (playlists, tracks, and local artist/album search).

use std::collections::{HashMap, HashSet};

use ratatui::style::Color;
use ratatui::widgets::TableState;

use crate::i18n::Language;

use super::{AlbumItem, App, ArtistItem, Focus, Playlist, SPOTIFY_GREEN, SearchTab, Track, UiHitMap};

impl App {
    pub fn demo() -> Self {
        Self::demo_with_lang(Language::En)
    }

    pub fn demo_with_lang(lang: Language) -> Self {
        let mut app = Self {
            lang,
            demo_mode: true,
            username: "Demo".to_string(),
            status_message: Some(lang.t("demo.status").to_string()),
            update_available: None,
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
            cover_colors: HashMap::new(),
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

        for (idx, (sid, title, artist, album, year, duration_secs, liked)) in
            demo_tracks.into_iter().enumerate()
        {
            app.upsert_track(Track {
                id: 0,
                spotify_id: sid.to_string(),
                title: title.to_string(),
                artist: artist.to_string(),
                album: album.to_string(),
                year: year.to_string(),
                duration_secs,
                liked,
                cover_url: Some(format!("demo://cover_{idx}")),
            });
        }

        app.playlists = vec![
            Playlist {
                spotify_id: "liked".to_string(),
                icon: "♥".to_string(),
                name: lang.t("library.liked_songs_name").to_string(),
                description: lang.t("demo.liked_desc").to_string(),
                owner: "Demo".to_string(),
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
                description: lang.t("demo.daily1_desc").to_string(),
                owner: "Spotify".to_string(),
                accent: SPOTIFY_GREEN,
                cover_url: Some("demo://cover_0".to_string()),
                is_liked_collection: false,
                total_tracks: 8,
                tracks_loaded: true,
                track_ids: vec![0, 1, 2, 3, 4, 5, 6, 7],
            },
            Playlist {
                spotify_id: "coding".to_string(),
                icon: "♫".to_string(),
                name: "Coding Focus".to_string(),
                description: lang.t("demo.coding_desc").to_string(),
                owner: "Demo".to_string(),
                accent: Color::Rgb(78, 168, 222),
                cover_url: Some("demo://cover_5".to_string()),
                is_liked_collection: false,
                total_tracks: 5,
                tracks_loaded: true,
                track_ids: vec![5, 7, 9, 10, 0],
            },
            Playlist {
                spotify_id: "discover".to_string(),
                icon: "♫".to_string(),
                name: "Discover Weekly".to_string(),
                description: lang.t("demo.discover_desc").to_string(),
                owner: "Spotify".to_string(),
                accent: Color::Rgb(224, 122, 95),
                cover_url: Some("demo://cover_4".to_string()),
                is_liked_collection: false,
                total_tracks: 5,
                tracks_loaded: true,
                track_ids: vec![4, 8, 9, 10, 11],
            },
            Playlist {
                spotify_id: "rock".to_string(),
                icon: "♫".to_string(),
                name: "Rock Classics".to_string(),
                description: lang.t("demo.rock_desc").to_string(),
                owner: "Spotify".to_string(),
                accent: Color::Rgb(231, 111, 81),
                cover_url: Some("demo://cover_8".to_string()),
                is_liked_collection: false,
                total_tracks: 4,
                tracks_loaded: true,
                track_ids: vec![8, 11, 5, 7],
            },
            Playlist {
                spotify_id: "night".to_string(),
                icon: "♫".to_string(),
                name: "Night Drive".to_string(),
                description: lang.t("demo.night_desc").to_string(),
                owner: "Demo".to_string(),
                accent: Color::Rgb(155, 93, 229),
                cover_url: Some("demo://cover_9".to_string()),
                is_liked_collection: false,
                total_tracks: 6,
                tracks_loaded: true,
                track_ids: vec![0, 3, 6, 7, 9, 10],
            },
        ];

        app
    }


    pub(super) fn populate_demo_search_tab(&mut self, query: &str, tab: SearchTab) {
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

}
