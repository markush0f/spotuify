use ratatui::style::Color;
use reqwest::Client;
use serde::Deserialize;

use crate::app::{Playlist, SPOTIFY_GREEN, Track};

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

    pub async fn search_tracks(&self, query: &str) -> Result<Vec<Track>, String> {
        let resp = self
            .client
            .get(format!("{API_BASE}/search"))
            .query(&[
                ("q", query),
                ("type", "track"),
                ("limit", "25"),
                ("market", "from_token"),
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
