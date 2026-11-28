//! Global Spotify search (Tracks, Artists, Albums), detail drill-down views,
//! and infinite-scroll pagination state.

use std::collections::HashSet;

use super::{
    AlbumItem, App, AppAction, ArtistItem, DetailKind, DetailView, Focus, SearchTab, Track,
};

impl App {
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
        let total = self
            .search_results_ids
            .as_ref()
            .map(|v| v.len())
            .unwrap_or(0);
        self.status_message =
            Some(self.tf("search.results_count", &[("total", &total.to_string())]));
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
                if !self
                    .search_artists
                    .iter()
                    .any(|x| x.spotify_id == a.spotify_id)
                {
                    self.search_artists.push(a);
                }
            }
        }
        self.artists_next_offset = offset.saturating_add(20);
        self.artists_has_more = fetched >= 10 && self.artists_next_offset < 1000;
        self.status_message = Some(self.tf(
            "search.artists_found",
            &[("total", &self.search_artists.len().to_string())],
        ));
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
                if !self
                    .search_albums
                    .iter()
                    .any(|x| x.spotify_id == a.spotify_id)
                {
                    self.search_albums.push(a);
                }
            }
        }
        self.albums_next_offset = offset.saturating_add(20);
        self.albums_has_more = fetched >= 10 && self.albums_next_offset < 1000;
        self.status_message = Some(self.tf(
            "search.albums_found",
            &[("total", &self.search_albums.len().to_string())],
        ));
    }

    pub fn apply_album_tracks(&mut self, incoming: Vec<Track>) {
        let mut ids = Vec::with_capacity(incoming.len());
        for t in incoming {
            ids.push(self.upsert_track(t));
        }
        let count = ids.len();
        let lang = self.lang;
        if let Some(ref mut d) = self.detail_view {
            if d.kind == DetailKind::Album {
                d.track_ids = ids;
                d.loading = false;
                self.selected_track_row = 0;
                let count_s = count.to_string();
                self.status_message = Some(lang.tf(
                    "library.playlist_loaded",
                    &[("name", &d.title), ("count", &count_s)],
                ));
            }
        }
    }

    pub fn apply_artist_details(
        &mut self,
        incoming_tracks: Vec<Track>,
        incoming_albums: Vec<AlbumItem>,
    ) {
        let mut ids = Vec::with_capacity(incoming_tracks.len());
        for t in incoming_tracks {
            ids.push(self.upsert_track(t));
        }
        let t_count = ids.len();
        let a_count = incoming_albums.len();
        let lang = self.lang;
        if let Some(ref mut d) = self.detail_view {
            if d.kind == DetailKind::Artist {
                d.track_ids = ids;
                d.albums = incoming_albums;
                d.loading = false;
                self.selected_track_row = 0;
                let t_s = t_count.to_string();
                let a_s = a_count.to_string();
                self.status_message = Some(lang.tf(
                    "library.artist_loaded",
                    &[("name", &d.title), ("tracks", &t_s), ("albums", &a_s)],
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
        (self.detail_view.is_none()
            && self.is_search_mode()
            && self.search_tab == SearchTab::Albums)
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
                meta: self.t("library.artist_label").to_string(),
                cover_url: artist.cover_url,
                track_ids,
                albums,
                loading: false,
            });
            return;
        }

        self.status_message = Some(self.tf("library.loading", &[("name", &artist.name)]));
        self.detail_view = Some(DetailView {
            kind: DetailKind::Artist,
            title: artist.name.clone(),
            subtitle: artist.genres,
            meta: self.t("library.artist_label").to_string(),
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

        self.status_message = Some(self.tf("library.loading", &[("name", &album.name)]));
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

    pub(super) fn clear_search(&mut self) {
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

    pub(super) fn dispatch_current_search_tab(&mut self, query: String) {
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
        self.status_message = Some(self.tf("search.searching_global", &[("query", &query)]));
        self.pending_actions
            .push(AppAction::SearchGlobal { query, offset: 0 });
    }

    fn start_artist_search(&mut self, query: String) {
        self.last_artists_query = query.clone();
        self.artists_next_offset = 0;
        self.artists_has_more = false;
        self.artists_loading_more = true;
        self.status_message = Some(self.tf("search.searching_artists", &[("query", &query)]));
        self.pending_actions
            .push(AppAction::SearchArtists { query, offset: 0 });
    }

    fn start_album_search(&mut self, query: String) {
        self.last_albums_query = query.clone();
        self.albums_next_offset = 0;
        self.albums_has_more = false;
        self.albums_loading_more = true;
        self.status_message = Some(self.tf("search.searching_albums", &[("query", &query)]));
        self.pending_actions
            .push(AppAction::SearchAlbums { query, offset: 0 });
    }

    pub(super) fn maybe_load_more_artists(&mut self) {
        if self.demo_mode || !self.artists_has_more || self.artists_loading_more {
            return;
        }
        if self.selected_result_row.saturating_add(6) >= self.search_artists.len() {
            let q = self.search_query.trim().to_string();
            if !q.is_empty() {
                self.artists_loading_more = true;
                self.status_message = Some(self.t("search.loading_more_artists").to_string());
                self.pending_actions.push(AppAction::SearchArtists {
                    query: q,
                    offset: self.artists_next_offset,
                });
            }
        }
    }

    pub(super) fn maybe_load_more_albums(&mut self) {
        if self.demo_mode || !self.albums_has_more || self.albums_loading_more {
            return;
        }
        if self.selected_result_row.saturating_add(6) >= self.search_albums.len() {
            let q = self.search_query.trim().to_string();
            if !q.is_empty() {
                self.albums_loading_more = true;
                self.status_message = Some(self.t("search.loading_more_albums").to_string());
                self.pending_actions.push(AppAction::SearchAlbums {
                    query: q,
                    offset: self.albums_next_offset,
                });
            }
        }
    }

    pub(super) fn maybe_load_more_search(&mut self) {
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
                self.status_message = Some(self.t("search.loading_more_results").to_string());
                self.pending_actions.push(AppAction::SearchGlobal {
                    query: q,
                    offset: self.search_next_offset,
                });
            }
        }
    }
}
