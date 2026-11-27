use std::sync::Arc;

use librespot_core::session::Session;
use librespot_core::spotify_uri::SpotifyUri;
use librespot_metadata::{Metadata, Playlist as MetaPlaylist, Track as MetaTrack};
use ratatui::style::Color;
use reqwest::Client;
use serde::Deserialize;
use tokio::sync::Semaphore;

use crate::app::{AlbumItem, ArtistItem, Playlist, SPOTIFY_GREEN, Track};

const API_BASE: &str = "https://api.spotify.com/v1";

#[derive(Clone)]
pub struct SpotifyApi {
    client: Client,
    access_token: String,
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
    pub fn new(access_token: String) -> Self {
        Self {
            client: Client::new(),
            access_token,
        }
    }

    pub async fn fetch_me(&self) -> Result<String, String> {
        let resp = self
            .client
            .get(format!("{API_BASE}/me"))
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error de red al cargar perfil: {e}"))?;

        if !resp.status().is_success() {
            return Err(format!("Spotify API /me: {}", resp.status()));
        }

        let me: MeResponse = resp
            .json()
            .await
            .map_err(|e| format!("Error al leer perfil: {e}"))?;

        Ok(me.display_name.filter(|s| !s.is_empty()).unwrap_or(me.id))
    }

    pub async fn fetch_playlists(&self) -> Result<Vec<Playlist>, String> {
        let resp = self
            .client
            .get(format!("{API_BASE}/me/playlists?limit=40"))
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error de red al cargar playlists: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API playlists ({status}): {snippet}"));
        }

        let page: PlaylistsPage = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear playlists: {e}"))?;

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
            name: "Canciones que te gustan".to_string(),
            description: "Tu biblioteca de canciones guardadas en Spotify".to_string(),
            owner: "Tú".to_string(),
            accent: Color::Rgb(118, 92, 232),
            cover_url: None,
            is_liked_collection: true,
            total_tracks: 0,
            tracks_loaded: false,
            track_ids: vec![],
        }];

        for (i, p) in page.items.into_iter().flatten().enumerate() {
            let desc = p
                .description
                .unwrap_or_default()
                .trim()
                .to_string();
            let cover_url = pick_cover_url(&p.images);
            playlists.push(Playlist {
                spotify_id: p.id,
                icon: "♫".to_string(),
                name: p.name,
                description: if desc.is_empty() {
                    "Playlist de Spotify".to_string()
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
            .client
            .get(format!("{API_BASE}/me/tracks?limit=50&market=from_token"))
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al cargar favoritos: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API favoritos ({status}): {snippet}"));
        }

        let page: SavedTracksPage = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear favoritos: {e}"))?;

        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|item| item.track.and_then(|t| convert_api_track(t, true)))
            .collect())
    }

    pub async fn fetch_playlist_tracks(&self, playlist_id: &str) -> Result<Vec<Track>, String> {
        let resp = self
            .client
            .get(format!(
                "{API_BASE}/playlists/{playlist_id}/items?limit=100&market=from_token"
            ))
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al cargar canciones: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API playlist items ({status}): {snippet}"));
        }

        let page: PlaylistTracksPage = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear canciones: {e}"))?;

        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|item| item.track.and_then(|t| convert_api_track(t, false)))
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
            .client
            .get(format!("{API_BASE}/search"))
            .query(&[
                ("q", query),
                ("type", "track"),
                ("limit", "10"),
                ("offset", offset_str.as_str()),
            ])
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al buscar en Spotify: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API search ({status}): {snippet}"));
        }

        let page: SearchResponse = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear búsqueda: {e}"))?;

        Ok(page
            .tracks
            .items
            .into_iter()
            .flatten()
            .filter_map(|t| convert_api_track(t, false))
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
            .client
            .get(format!("{API_BASE}/search"))
            .query(&[
                ("q", query),
                ("type", "artist"),
                ("limit", "10"),
                ("offset", offset_str.as_str()),
            ])
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al buscar artistas: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API artists ({status}): {snippet}"));
        }

        let page: SearchArtistsResponse = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear artistas: {e}"))?;

        Ok(page
            .artists
            .items
            .into_iter()
            .flatten()
            .filter_map(|a| {
                let spotify_id = a.id?;
                let genres = if a.genres.is_empty() {
                    "Artista".to_string()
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

    async fn search_albums_page(
        &self,
        query: &str,
        offset: u32,
    ) -> Result<Vec<AlbumItem>, String> {
        let offset_str = offset.to_string();
        let resp = self
            .client
            .get(format!("{API_BASE}/search"))
            .query(&[
                ("q", query),
                ("type", "album"),
                ("limit", "10"),
                ("offset", offset_str.as_str()),
            ])
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al buscar álbumes: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API albums ({status}): {snippet}"));
        }

        let page: SearchAlbumsResponse = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear álbumes: {e}"))?;

        Ok(page
            .albums
            .items
            .into_iter()
            .flatten()
            .filter_map(convert_api_album)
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
            .client
            .get(format!("{API_BASE}/albums/{album_id}/tracks"))
            .query(&[("limit", "50")])
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al cargar álbum: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API album tracks ({status}): {snippet}"));
        }

        let page: AlbumTracksPage = resp
            .json()
            .await
            .map_err(|e| format!("Error al parsear pistas del álbum: {e}"))?;

        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(|t| {
                if t.is_local {
                    return None;
                }
                let spotify_id = t.id?;
                let artist = if t.artists.is_empty() {
                    "Desconocido".to_string()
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
            return Err(format!("No se encontraron canciones ni álbumes de {artist_name}"));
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
            .client
            .get(format!("{API_BASE}/artists/{artist_id}/albums"))
            .query(&[
                ("include_groups", "album,single"),
                ("limit", "10"),
                ("offset", offset_str.as_str()),
            ])
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error cargando discografía: {e}"))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(140).collect();
            return Err(format!("Spotify API artist albums ({status}): {snippet}"));
        }

        let page: ArtistAlbumsPage = resp
            .json()
            .await
            .map_err(|e| format!("Error parseando discografía: {e}"))?;

        Ok(page
            .items
            .into_iter()
            .flatten()
            .filter_map(convert_api_album)
            .collect())
    }

    pub async fn set_track_liked(&self, spotify_id: &str, liked: bool) -> Result<(), String> {
        let url = format!("{API_BASE}/me/tracks");
        let req = if liked {
            self.client.put(url)
        } else {
            self.client.delete(url)
        };
        let resp = req
            .query(&[("ids", spotify_id)])
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| format!("Error al actualizar favorito: {e}"))?;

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
            let client = self.client.clone();
            let token = self.access_token.clone();
            let joined = chunk.join(",");
            handles.push(tokio::spawn(async move {
                let resp = client
                    .get(format!("{API_BASE}/tracks"))
                    .query(&[("ids", joined.as_str()), ("market", "from_token")])
                    .bearer_auth(&token)
                    .send()
                    .await
                    .map_err(|e| format!("Error batch tracks: {e}"))?;

                if !resp.status().is_success() {
                    return Err(format!("Spotify API /tracks ({})", resp.status()));
                }

                let page: BatchTracksResponse = resp
                    .json()
                    .await
                    .map_err(|e| format!("Error parseando batch tracks: {e}"))?;

                let tracks: Vec<Track> = page
                    .tracks
                    .into_iter()
                    .flatten()
                    .filter_map(|t| convert_api_track(t, false))
                    .collect();
                Ok::<(usize, Vec<Track>), String>((chunk_idx, tracks))
            }));
        }

        let mut chunks_out = Vec::new();
        for h in handles {
            let res = h.await.map_err(|e| format!("Task batch cancelada: {e}"))??;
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
    let uri_str = format!("spotify:playlist:{playlist_id}");
    let uri = SpotifyUri::from_uri(&uri_str)
        .map_err(|e| format!("URI de playlist inválida ({uri_str}): {e}"))?;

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
    let track_ids: Vec<String> = track_uris
        .iter()
        .filter_map(|u| u.to_id().ok())
        .collect();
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
                "Desconocido".to_string()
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

fn convert_api_album(a: ApiAlbumFull) -> Option<AlbumItem> {
    let spotify_id = a.id?;
    let artist = if a.artists.is_empty() {
        "Desconocido".to_string()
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

fn convert_api_track(t: ApiTrack, liked: bool) -> Option<Track> {
    if t.is_local {
        return None;
    }
    let spotify_id = t.id?;
    let artist = if t.artists.is_empty() {
        "Desconocido".to_string()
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
        )
        .unwrap();
        assert_eq!(track.spotify_id, "0VjIjW4GlUZAMYd2vXMi3b");
        assert_eq!(track.title, "Blinding Lights");
        assert_eq!(track.artist, "The Weeknd");
        assert_eq!(track.year, "2020");
        assert_eq!(track.duration_secs, 200);
        assert!(track.liked);
    }
}
