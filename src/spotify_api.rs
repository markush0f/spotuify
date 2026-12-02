//! Spotify Web API client (adapted for Feb 2026 Development Mode limits)
//! paired with a `librespot-metadata` fallback for non-owned playlists.
//!
//! Key API constraints handled here:
//! - `/v1/search` caps `limit` at 10 per request, so batches fetch multiple
//!   offsets concurrently via `tokio::join!`.
//! - Playlist tracks fall back to `librespot-metadata` + batched `/v1/tracks`
//!   when Web API playlist-item access is restricted.

use std::sync::Arc;
use std::time::Duration;

use librespot_core::session::Session;
use librespot_core::spotify_uri::SpotifyUri;
use librespot_metadata::{Metadata, Playlist as MetaPlaylist, Track as MetaTrack};
use ratatui::style::Color;
use reqwest::Client;
use serde::Deserialize;
use tokio::sync::Semaphore;

use crate::app::{AlbumItem, ArtistItem, Playlist, SPOTIFY_GREEN, Track};
use crate::auth::TokenManager;
use crate::i18n::Language;

const API_BASE: &str = "https://api.spotify.com/v1";

#[derive(Clone)]
pub struct SpotifyApi {
    client: Client,
    token_manager: TokenManager,
    lang: Language,
}

#[derive(Debug, Deserialize)]
struct MeResponse {
    #[serde(default)]
    display_name: Option<String>,
    #[serde(default)]
    id: String,
}

#[derive(Debug, Deserialize)]
struct PlaylistsPage {
    #[serde(default)]
    items: Vec<Option<ApiPlaylist>>,
}

#[derive(Debug, Deserialize)]
struct ApiImage {
    url: String,
    #[serde(default)]
    width: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct ApiPlaylist {
    id: String,
    name: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    owner: Option<ApiOwner>,
    #[serde(default)]
    tracks: Option<ApiTracksRef>,
    #[serde(default)]
    images: Vec<ApiImage>,
}

#[derive(Debug, Deserialize)]
struct ApiOwner {
    #[serde(default)]
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ApiTracksRef {
    #[serde(default)]
    total: usize,
}

#[derive(Debug, Deserialize)]
struct PlaylistTracksPage {
    #[serde(default)]
    items: Vec<Option<PlaylistTrackItem>>,
}

#[derive(Debug, Deserialize)]
struct PlaylistTrackItem {
    #[serde(default, alias = "item")]
    track: Option<ApiTrack>,
}

#[derive(Debug, Deserialize)]
struct SavedTracksPage {
    #[serde(default)]
    items: Vec<Option<SavedTrackItem>>,
}

#[derive(Debug, Deserialize)]
struct SavedTrackItem {
    #[serde(default)]
    track: Option<ApiTrack>,
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    tracks: SearchTracksPage,
}

#[derive(Debug, Deserialize)]
struct SearchTracksPage {
    #[serde(default)]
    items: Vec<Option<ApiTrack>>,
}

#[derive(Debug, Deserialize)]
struct SearchArtistsResponse {
    artists: SearchArtistsPage,
}

#[derive(Debug, Deserialize)]
struct SearchArtistsPage {
    #[serde(default)]
    items: Vec<Option<ApiArtistFull>>,
}

#[derive(Debug, Deserialize)]
struct ApiArtistFull {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(default)]
    images: Vec<ApiImage>,
}

#[derive(Debug, Deserialize)]
struct SearchAlbumsResponse {
    albums: SearchAlbumsPage,
}

#[derive(Debug, Deserialize)]
struct SearchAlbumsPage {
    #[serde(default)]
    items: Vec<Option<ApiAlbumFull>>,
}

#[derive(Debug, Deserialize)]
struct ApiAlbumFull {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    total_tracks: usize,
    #[serde(default)]
    artists: Vec<ApiArtist>,
    #[serde(default)]
    images: Vec<ApiImage>,
}

#[derive(Debug, Deserialize)]
struct AlbumTracksPage {
    #[serde(default)]
    items: Vec<Option<ApiTrack>>,
}

#[derive(Debug, Deserialize)]
struct ArtistAlbumsPage {
    #[serde(default)]
    items: Vec<Option<ApiAlbumFull>>,
}

#[derive(Debug, Deserialize)]
struct BatchTracksResponse {
    #[serde(default)]
    tracks: Vec<Option<ApiTrack>>,
}

#[derive(Debug, Deserialize)]
struct ApiTrack {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    duration_ms: u64,
    #[serde(default)]
    is_local: bool,
    #[serde(default)]
    is_playable: Option<bool>,
    #[serde(default)]
    artists: Vec<ApiArtist>,
    #[serde(default)]
    album: Option<ApiAlbum>,
}

#[derive(Debug, Deserialize)]
struct ApiArtist {
    #[serde(default)]
    name: String,
}

#[derive(Debug, Deserialize)]
struct ApiAlbum {
    #[serde(default)]
    name: String,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    images: Vec<ApiImage>,
}

fn pick_cover_url(images: &[ApiImage]) -> Option<String> {
    if images.is_empty() {
        return None;
    }
    // Prefer medium ~300px artwork: tiny download (~15KB) and crisp in terminal
    images
        .iter()
        .min_by_key(|img| img.width.unwrap_or(300).abs_diff(300))
        .map(|img| img.url.clone())
}

impl SpotifyApi {
    pub fn new(token_manager: TokenManager, lang: Language) -> Self {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            client,
            token_manager,
            lang,
        }
    }

    async fn send_authed<F>(&self, err_key: &str, build: F) -> Result<reqwest::Response, String>
    where
        F: Fn(&Client, &str) -> reqwest::RequestBuilder,
    {
        let token = self.token_manager.valid_token().await?;
        let mut resp = build(&self.client, &token)
            .send()
            .await
            .map_err(|e| self.lang.tf(err_key, &[("err", &e.to_string())]))?;
        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            let refreshed = self.token_manager.force_refresh(&token).await?;
            resp = build(&self.client, &refreshed)
                .send()
                .await
                .map_err(|e| self.lang.tf(err_key, &[("err", &e.to_string())]))?;
        }
        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let secs = resp
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .filter(|s| !s.is_empty())
                .unwrap_or("5");
            return Err(self.lang.tf("errors.rate_limited", &[("secs", secs)]));
        }
        Ok(resp)
    }

    pub async fn fetch_me(&self) -> Result<String, String> {
        let resp = self
            .send_authed("errors.net_profile", |c, tok| {
                c.get(format!("{API_BASE}/me")).bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            return Err(format!("Spotify API /me: {}", resp.status()));
        }

        let me: MeResponse = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_profile", &[("err", &e.to_string())])
        })?;

        Ok(me.display_name.filter(|s| !s.is_empty()).unwrap_or(me.id))
    }

    pub async fn fetch_playlists(&self) -> Result<Vec<Playlist>, String> {
        let resp = self
            .send_authed("errors.net_playlists", |c, tok| {
                c.get(format!("{API_BASE}/me/playlists?limit=40"))
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API playlists ({status}): {snippet}"));
        }

        let page: PlaylistsPage = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_playlists", &[("err", &e.to_string())])
        })?;

        let accents = [
            SPOTIFY_GREEN,
            Color::Rgb(78, 168, 222),
            Color::Rgb(224, 122, 95),
            Color::Rgb(231, 111, 81),
            Color::Rgb(155, 93, 229),
            Color::Rgb(244, 162, 97),
        ];

        let mut playlists = vec![Playlist {
            spotify_id: "liked".to_string(),
            icon: "♥".to_string(),
            name: self.lang.t("library.liked_songs_name").to_string(),
            description: self.lang.t("library.liked_songs_desc").to_string(),
            owner: self.lang.t("library.liked_songs_owner").to_string(),
            accent: Color::Rgb(118, 92, 232),
            cover_url: None,
            is_liked_collection: true,
            total_tracks: 0,
            tracks_loaded: false,
            track_ids: vec![],
        }];

        for (i, p) in page.items.into_iter().flatten().enumerate() {
            let desc = p.description.unwrap_or_default().trim().to_string();
            let cover_url = pick_cover_url(&p.images);
            playlists.push(Playlist {
                spotify_id: p.id,
                icon: "♫".to_string(),
                name: p.name,
                description: if desc.is_empty() {
                    self.lang.t("library.default_playlist_desc").to_string()
                } else {
                    desc
                },
                owner: p
                    .owner
                    .and_then(|o| o.display_name)
                    .unwrap_or_else(|| "Spotify".to_string()),
                accent: accents[i % accents.len()],
                cover_url,
                is_liked_collection: false,
                total_tracks: p.tracks.map(|t| t.total).unwrap_or(0),
                tracks_loaded: false,
                track_ids: vec![],
            });
        }

        Ok(playlists)
    }

    pub async fn fetch_liked_tracks(&self) -> Result<Vec<Track>, String> {
        let resp = self
            .send_authed("errors.load_liked", |c, tok| {
                c.get(format!("{API_BASE}/me/tracks?limit=50&market=from_token"))
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(self.lang.tf(
                "errors.api_liked",
                &[("status", &status.to_string()), ("snippet", &snippet)],
            ));
        }

        let page: SavedTracksPage = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_liked", &[("err", &e.to_string())])
        })?;

        let lang = self.lang;
        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|item| item.track.and_then(|t| convert_api_track(t, true, lang)))
            .collect())
    }

    pub async fn fetch_playlist_tracks(&self, playlist_id: &str) -> Result<Vec<Track>, String> {
        let resp = self
            .send_authed("errors.load_tracks", |c, tok| {
                c.get(format!(
                    "{API_BASE}/playlists/{playlist_id}/items?limit=100&market=from_token"
                ))
                .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API playlist items ({status}): {snippet}"));
        }

        let page: PlaylistTracksPage = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_tracks", &[("err", &e.to_string())])
        })?;

        let lang = self.lang;
        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|item| item.track.and_then(|t| convert_api_track(t, false, lang)))
            .collect())
    }

    pub async fn search_tracks_from(
        &self,
        query: &str,
        start_offset: u32,
    ) -> Result<Vec<Track>, String> {
        // Spotify Development Mode (Feb 2026+) caps /v1/search at limit=10 per request.
        // Fetch three pages (start_offset + 0, +10, +20) in parallel for up to 30 results per batch.
        let (p0, p1, p2) = tokio::join!(
            self.search_tracks_page(query, start_offset),
            self.search_tracks_page(query, start_offset + 10),
            self.search_tracks_page(query, start_offset + 20),
        );
        let mut tracks = p0?;
        if let Ok(more) = p1 {
            tracks.extend(more);
        }
        if let Ok(more) = p2 {
            tracks.extend(more);
        }
        Ok(tracks)
    }

    async fn search_tracks_page(&self, query: &str, offset: u32) -> Result<Vec<Track>, String> {
        let offset_str = offset.to_string();
        let resp = self
            .send_authed("errors.search", |c, tok| {
                c.get(format!("{API_BASE}/search"))
                    .query(&[
                        ("q", query),
                        ("type", "track"),
                        ("market", "from_token"),
                        ("limit", "10"),
                        ("offset", offset_str.as_str()),
                    ])
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API search ({status}): {snippet}"));
        }

        let page: SearchResponse = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_search", &[("err", &e.to_string())])
        })?;

        let lang = self.lang;
        Ok(page
            .tracks
            .items
            .into_iter()
            .flatten()
            .filter(|t| t.is_playable != Some(false))
            .filter_map(|t| convert_api_track(t, false, lang))
            .collect())
    }

    pub async fn search_artists_from(
        &self,
        query: &str,
        start_offset: u32,
    ) -> Result<Vec<ArtistItem>, String> {
        let (p0, p1) = tokio::join!(
            self.search_artists_page(query, start_offset),
            self.search_artists_page(query, start_offset + 10),
        );
        let mut out = p0?;
        if let Ok(more) = p1 {
            out.extend(more);
        }
        Ok(out)
    }

    async fn search_artists_page(
        &self,
        query: &str,
        offset: u32,
    ) -> Result<Vec<ArtistItem>, String> {
        let offset_str = offset.to_string();
        let resp = self
            .send_authed("errors.search_artists", |c, tok| {
                c.get(format!("{API_BASE}/search"))
                    .query(&[
                        ("q", query),
                        ("type", "artist"),
                        ("limit", "10"),
                        ("offset", offset_str.as_str()),
                    ])
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API artists ({status}): {snippet}"));
        }

        let page: SearchArtistsResponse = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_artists", &[("err", &e.to_string())])
        })?;

        let artist_fallback = self.lang.t("library.artist_label");
        Ok(page
            .artists
            .items
            .into_iter()
            .flatten()
            .filter_map(|a| {
                let spotify_id = a.id?;
                let genres = if a.genres.is_empty() {
                    artist_fallback.to_string()
                } else {
                    a.genres.into_iter().take(2).collect::<Vec<_>>().join(" · ")
                };
                Some(ArtistItem {
                    spotify_id,
                    name: a.name,
                    genres,
                    cover_url: pick_cover_url(&a.images),
                })
            })
            .collect())
    }

    pub async fn search_albums_from(
        &self,
        query: &str,
        start_offset: u32,
    ) -> Result<Vec<AlbumItem>, String> {
        let (p0, p1) = tokio::join!(
            self.search_albums_page(query, start_offset),
            self.search_albums_page(query, start_offset + 10),
        );
        let mut out = p0?;
        if let Ok(more) = p1 {
            out.extend(more);
        }
        Ok(out)
    }

    async fn search_albums_page(&self, query: &str, offset: u32) -> Result<Vec<AlbumItem>, String> {
        let offset_str = offset.to_string();
        let resp = self
            .send_authed("errors.search_albums", |c, tok| {
                c.get(format!("{API_BASE}/search"))
                    .query(&[
                        ("q", query),
                        ("type", "album"),
                        ("market", "from_token"),
                        ("limit", "10"),
                        ("offset", offset_str.as_str()),
                    ])
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API albums ({status}): {snippet}"));
        }

        let page: SearchAlbumsResponse = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_albums", &[("err", &e.to_string())])
        })?;

        let lang = self.lang;
        Ok(page
            .albums
            .items
            .into_iter()
            .flatten()
            .filter_map(|a| convert_api_album(a, lang))
            .collect())
    }

    pub async fn fetch_album_tracks(
        &self,
        album_id: &str,
        album_name: &str,
        album_year: &str,
        cover_url: Option<String>,
    ) -> Result<Vec<Track>, String> {
        let resp = self
            .send_authed("errors.load_album", |c, tok| {
                c.get(format!("{API_BASE}/albums/{album_id}/tracks"))
                    .query(&[("limit", "50"), ("market", "from_token")])
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API album tracks ({status}): {snippet}"));
        }

        let page: AlbumTracksPage = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_album", &[("err", &e.to_string())])
        })?;

        let unknown = self.lang.t("library.unknown_artist");
        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|t| {
                if t.is_local || t.is_playable == Some(false) {
                    return None;
                }
                let spotify_id = t.id?;
                let artist = if t.artists.is_empty() {
                    unknown.to_string()
                } else {
                    t.artists
                        .into_iter()
                        .map(|a| a.name)
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                Some(Track {
                    id: 0,
                    spotify_id,
                    title: t.name,
                    artist,
                    album: album_name.to_string(),
                    year: album_year.to_string(),
                    duration_secs: (t.duration_ms / 1000).max(1),
                    liked: false,
                    cover_url: cover_url.clone(),
                })
            })
            .collect())
    }

    pub async fn fetch_artist_details(
        &self,
        artist_id: &str,
        artist_name: &str,
    ) -> Result<(Vec<Track>, Vec<AlbumItem>), String> {
        let q = format!("artist:\"{artist_name}\"");
        let (tracks_res, albums_res) = tokio::join!(
            self.search_tracks_from(&q, 0),
            self.fetch_artist_albums(artist_id),
        );
        let tracks = tracks_res.unwrap_or_default();
        let albums = albums_res.unwrap_or_default();
        if tracks.is_empty() && albums.is_empty() {
            return Err(self
                .lang
                .tf("errors.artist_empty", &[("artist", artist_name)]));
        }
        Ok((tracks, albums))
    }

    async fn fetch_artist_albums(&self, artist_id: &str) -> Result<Vec<AlbumItem>, String> {
        let (p0, p1) = tokio::join!(
            self.fetch_artist_albums_page(artist_id, 0),
            self.fetch_artist_albums_page(artist_id, 10),
        );
        let mut out = p0?;
        if let Ok(more) = p1 {
            out.extend(more);
        }
        Ok(out)
    }

    async fn fetch_artist_albums_page(
        &self,
        artist_id: &str,
        offset: u32,
    ) -> Result<Vec<AlbumItem>, String> {
        let offset_str = offset.to_string();
        let resp = self
            .send_authed("errors.load_discography", |c, tok| {
                c.get(format!("{API_BASE}/artists/{artist_id}/albums"))
                    .query(&[
                        ("include_groups", "album,single"),
                        ("market", "from_token"),
                        ("limit", "10"),
                        ("offset", offset_str.as_str()),
                    ])
                    .bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API artist albums ({status}): {snippet}"));
        }

        let page: ArtistAlbumsPage = resp.json().await.map_err(|e| {
            self.lang
                .tf("errors.parse_discography", &[("err", &e.to_string())])
        })?;

        let lang = self.lang;
        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|a| convert_api_album(a, lang))
            .collect())
    }

    pub async fn set_track_liked(&self, spotify_id: &str, liked: bool) -> Result<(), String> {
        let url = format!("{API_BASE}/me/tracks");
        let resp = self
            .send_authed("errors.update_like", |c, tok| {
                let req = if liked { c.put(&url) } else { c.delete(&url) };
                req.query(&[("ids", spotify_id)]).bearer_auth(tok)
            })
            .await?;

        if !resp.status().is_success() {
            return Err(format!("Spotify API like: {}", resp.status()));
        }
        Ok(())
    }

    pub async fn fetch_tracks_by_ids(&self, ids: &[String]) -> Result<Vec<Track>, String> {
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let mut handles = Vec::new();
        for (chunk_idx, chunk) in ids.chunks(50).enumerate() {
            let api = self.clone();
            let joined = chunk.join(",");
            handles.push(tokio::spawn(async move {
                let resp = api
                    .send_authed("errors.batch_tracks", |c, tok| {
                        c.get(format!("{API_BASE}/tracks"))
                            .query(&[("ids", joined.as_str()), ("market", "from_token")])
                            .bearer_auth(tok)
                    })
                    .await?;

                if !resp.status().is_success() {
                    return Err(format!("Spotify API /tracks ({})", resp.status()));
                }

                let page: BatchTracksResponse = resp.json().await.map_err(|e| {
                    api.lang
                        .tf("errors.parse_batch_tracks", &[("err", &e.to_string())])
                })?;

                let tracks: Vec<Track> = page
                    .tracks
                    .into_iter()
                    .flatten()
                    .filter_map(|t| convert_api_track(t, false, api.lang))
                    .collect();
                Ok::<(usize, Vec<Track>), String>((chunk_idx, tracks))
            }));
        }

        let mut chunks_out = Vec::new();
        for h in handles {
            let res = h.await.map_err(|e| {
                self.lang
                    .tf("errors.batch_cancelled", &[("err", &e.to_string())])
            })??;
            chunks_out.push(res);
        }
        chunks_out.sort_by_key(|(idx, _)| *idx);
        Ok(chunks_out.into_iter().flat_map(|(_, v)| v).collect())
    }
}

pub async fn fetch_playlist_tracks_via_librespot(
    session: &Session,
    api: &SpotifyApi,
    playlist_id: &str,
) -> Result<Vec<Track>, String> {
    let lang = api.lang;
    let uri_str = format!("spotify:playlist:{playlist_id}");
    let uri = SpotifyUri::from_uri(&uri_str).map_err(|e| {
        lang.tf(
            "errors.invalid_playlist_uri",
            &[("uri", &uri_str), ("err", &e.to_string())],
        )
    })?;

    let meta_playlist = MetaPlaylist::get(session, &uri)
        .await
        .map_err(|e| format!("librespot playlist error: {e}"))?;

    let track_uris: Vec<SpotifyUri> = meta_playlist
        .tracks()
        .filter(|u| matches!(u, SpotifyUri::Track { .. }))
        .take(100)
        .cloned()
        .collect();

    // Fast path: 1-2 parallel Web API batch requests (50 tracks each) instead of 100 individual calls
    let track_ids: Vec<String> = track_uris.iter().filter_map(|u| u.to_id().ok()).collect();
    if let Ok(tracks) = api.fetch_tracks_by_ids(&track_ids).await {
        if !tracks.is_empty() {
            return Ok(tracks);
        }
    }

    // Fallback: parallel librespot-metadata Track::get
    let sem = Arc::new(Semaphore::new(24));
    let mut handles = Vec::with_capacity(track_uris.len());

    for (idx, track_uri) in track_uris.into_iter().enumerate() {
        let session = session.clone();
        let sem = Arc::clone(&sem);
        handles.push(tokio::spawn(async move {
            let _permit = sem.acquire_owned().await.ok()?;
            let meta = MetaTrack::get(&session, &track_uri).await.ok()?;
            let spotify_id = meta.id.to_id().ok()?;
            let artist = if meta.artists.is_empty() {
                lang.t("library.unknown_artist").to_string()
            } else {
                meta.artists
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let cover_url = meta
                .album
                .covers
                .iter()
                .min_by_key(|img| (img.width - 300).abs())
                .map(|img| format!("https://i.scdn.co/image/{}", img.id));

            Some((
                idx,
                Track {
                    id: 0,
                    spotify_id,
                    title: meta.name,
                    artist,
                    album: meta.album.name,
                    year: "—".to_string(),
                    duration_secs: ((meta.duration.max(0) as u64) / 1000).max(1),
                    liked: false,
                    cover_url,
                },
            ))
        }));
    }

    let mut ordered = Vec::new();
    for handle in handles {
        if let Ok(Some(item)) = handle.await {
            ordered.push(item);
        }
    }
    ordered.sort_by_key(|(idx, _)| *idx);
    Ok(ordered.into_iter().map(|(_, t)| t).collect())
}

fn convert_api_album(a: ApiAlbumFull, lang: Language) -> Option<AlbumItem> {
    let spotify_id = a.id?;
    let artist = if a.artists.is_empty() {
        lang.t("library.unknown_artist").to_string()
    } else {
        a.artists
            .into_iter()
            .map(|ar| ar.name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let year = a
        .release_date
        .as_deref()
        .and_then(|d| d.get(0..4))
        .unwrap_or("—")
        .to_string();
    Some(AlbumItem {
        spotify_id,
        name: a.name,
        artist,
        year,
        total_tracks: a.total_tracks,
        cover_url: pick_cover_url(&a.images),
    })
}

fn convert_api_track(t: ApiTrack, liked: bool, lang: Language) -> Option<Track> {
    if t.is_local {
        return None;
    }
    let spotify_id = t.id?;
    let artist = if t.artists.is_empty() {
        lang.t("library.unknown_artist").to_string()
    } else {
        t.artists
            .into_iter()
            .map(|a| a.name)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (album_name, year, cover_url) = match t.album {
        Some(album) => {
            let y = album
                .release_date
                .as_deref()
                .and_then(|d| d.get(0..4))
                .unwrap_or("—")
                .to_string();
            let cover = pick_cover_url(&album.images);
            (album.name, y, cover)
        }
        None => ("—".to_string(), "—".to_string(), None),
    };

    Some(Track {
        id: 0,
        spotify_id,
        title: t.name,
        artist,
        album: album_name,
        year,
        duration_secs: (t.duration_ms / 1000).max(1),
        liked,
        cover_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_response_into_tracks() {
        let raw = r#"{
            "tracks": {
                "items": [{
                    "id": "0VjIjW4GlUZAMYd2vXMi3b",
                    "name": "Blinding Lights",
                    "duration_ms": 200040,
                    "artists": [{"name": "The Weeknd"}],
                    "album": {"name": "After Hours", "release_date": "2020-03-20"}
                }]
            }
        }"#;
        let parsed: SearchResponse = serde_json::from_str(raw).unwrap();
        let track = convert_api_track(
            parsed.tracks.items.into_iter().flatten().next().unwrap(),
            true,
            Language::En,
        )
        .unwrap();
        assert_eq!(track.spotify_id, "0VjIjW4GlUZAMYd2vXMi3b");
        assert_eq!(track.title, "Blinding Lights");
        assert_eq!(track.artist, "The Weeknd");
        assert_eq!(track.year, "2020");
        assert_eq!(track.duration_secs, 200);
        assert!(track.liked);
    }

    #[test]
    fn parses_is_playable_flag_on_api_track() {
        let raw = r#"{
            "tracks": {
                "items": [
                    { "id": "aaa", "name": "Unplayable", "duration_ms": 180000, "is_playable": false },
                    { "id": "bbb", "name": "Playable", "duration_ms": 180000, "is_playable": true }
                ]
            }
        }"#;
        let parsed: SearchResponse = serde_json::from_str(raw).unwrap();
        let tracks: Vec<Track> = parsed
            .tracks
            .items
            .into_iter()
            .flatten()
            .filter(|t| t.is_playable != Some(false))
            .filter_map(|t| convert_api_track(t, false, Language::En))
            .collect();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].spotify_id, "bbb");
    }
}
