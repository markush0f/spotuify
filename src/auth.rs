//! Spotify OAuth PKCE authentication and persistent `librespot` session setup.
//!
//! Uses two distinct OAuth grants when needed:
//! - User's own `SPOTUIFY_CLIENT_ID` for Spotify Web API metadata (playlists, search, likes).
//! - Public `librespot` desktop client ID for the `streaming` audio scope required by `spclient`.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use librespot_core::authentication::Credentials;
use librespot_core::cache::Cache;
use librespot_core::config::SessionConfig;
use librespot_core::session::Session;
use librespot_oauth::OAuthClientBuilder;
use serde::{Deserialize, Serialize};

use crate::i18n::Language;

/// Official librespot/desktop PKCE client ID required by Spotify's internal spclient for audio streaming.
const LIBRESPOT_CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";
const DEFAULT_REDIRECT_URI: &str = "http://127.0.0.1:8898/login";


const WEB_API_SCOPES: &[&str] = &[
    "playlist-read-private",
    "playlist-read-collaborative",
    "user-library-read",
    "user-library-modify",
    "user-read-private",
];

const AUDIO_SCOPES: &[&str] = &["streaming"];

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredToken {
    access_token: String,
    refresh_token: String,
    expires_at_unix: u64,
}

pub struct AuthSession {
    pub session: Session,
    pub access_token: String,
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("spotuify")
}

fn token_path() -> PathBuf {
    config_dir().join("token.json")
}

fn client_id_path() -> PathBuf {
    config_dir().join("client_id.txt")
}

fn librespot_cache_dir() -> PathBuf {
    config_dir().join("librespot_cache")
}

pub fn clear_cached_session() -> Result<(), Box<dyn std::error::Error>> {
    let token = token_path();
    if token.exists() {
        fs::remove_file(&token)?;
    }
    let cache = librespot_cache_dir();
    if cache.exists() {
        fs::remove_dir_all(&cache)?;
    }
    Ok(())
}

fn read_dotenv_var(key: &str) -> Option<String> {
    let content = fs::read_to_string(".env").ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        if k.trim() == key {
            let val = v.trim().trim_matches('"').trim_matches('\'').trim();
            if !val.is_empty() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn resolve_web_api_client_id() -> String {
    if let Ok(env_id) = std::env::var("SPOTUIFY_CLIENT_ID") {
        let trimmed = env_id.trim();
        if !trimmed.is_empty() {
            let _ = fs::create_dir_all(config_dir());
            let _ = fs::write(client_id_path(), trimmed);
            return trimmed.to_string();
        }
    }
    if let Some(dotenv_id) = read_dotenv_var("SPOTUIFY_CLIENT_ID") {
        let _ = fs::create_dir_all(config_dir());
        let _ = fs::write(client_id_path(), &dotenv_id);
        return dotenv_id;
    }
    if let Ok(saved) = fs::read_to_string(client_id_path()) {
        let trimmed = saved.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    LIBRESPOT_CLIENT_ID.to_string()
}

fn resolve_redirect_uri() -> String {
    std::env::var("SPOTUIFY_REDIRECT_URI")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| read_dotenv_var("SPOTUIFY_REDIRECT_URI"))
        .unwrap_or_else(|| DEFAULT_REDIRECT_URI.to_string())
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn build_oauth_client(
    client_id: &str,
    redirect_uri: &str,
    scopes: &[&str],
    lang: Language,
) -> Result<librespot_oauth::OAuthClient, Box<dyn std::error::Error>> {
    let client = OAuthClientBuilder::new(client_id, redirect_uri, scopes.to_vec())
        .open_in_browser()
        .with_custom_message(lang.t("cli.oauth_html_success"))
        .build()?;
    Ok(client)
}

fn load_stored_token() -> Option<StoredToken> {
    let raw = fs::read_to_string(token_path()).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_stored_token(token: &StoredToken) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(config_dir())?;
    let json = serde_json::to_string_pretty(token)?;
    fs::write(token_path(), json)?;
    Ok(())
}

async fn obtain_web_api_token(
    client_id: &str,
    redirect_uri: &str,
    lang: Language,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut scopes = WEB_API_SCOPES.to_vec();
    if client_id == LIBRESPOT_CLIENT_ID {
        scopes.push("streaming");
    }
    let oauth_client = build_oauth_client(client_id, redirect_uri, &scopes, lang)?;
    let now = now_unix();

    if let Some(stored) = load_stored_token() {
        if stored.expires_at_unix > now.saturating_add(120) && !stored.access_token.is_empty() {
            return Ok(stored.access_token);
        }
        if !stored.refresh_token.is_empty() {
            if let Ok(refreshed) = oauth_client.refresh_token_async(&stored.refresh_token).await {
                let ttl = refreshed
                    .expires_at
                    .saturating_duration_since(std::time::Instant::now())
                    .as_secs();
                let next = StoredToken {
                    access_token: refreshed.access_token.clone(),
                    refresh_token: if refreshed.refresh_token.is_empty() {
                        stored.refresh_token
                    } else {
                        refreshed.refresh_token
                    },
                    expires_at_unix: now_unix().saturating_add(ttl),
                };
                let _ = save_stored_token(&next);
                return Ok(next.access_token);
            }
        }
    }

    println!("{}", lang.t("cli.auth_opening_library_login"));
    let token = oauth_client.get_access_token_async().await?;
    let ttl = token
        .expires_at
        .saturating_duration_since(std::time::Instant::now())
        .as_secs();
    let stored = StoredToken {
        access_token: token.access_token.clone(),
        refresh_token: token.refresh_token,
        expires_at_unix: now_unix().saturating_add(ttl),
    };
    let _ = save_stored_token(&stored);
    Ok(stored.access_token)
}

async fn connect_audio_session(
    web_client_id: &str,
    web_access_token: &str,
    lang: Language,
) -> Result<Session, Box<dyn std::error::Error>> {
    let cache_dir = librespot_cache_dir();
    let audio_cache_dir = cache_dir.join("audio");
    fs::create_dir_all(&audio_cache_dir)?;
    const AUDIO_CACHE_LIMIT_BYTES: u64 = 512 * 1024 * 1024;
    let cache = Cache::new(
        Some(cache_dir),
        None,
        Some(audio_cache_dir),
        Some(AUDIO_CACHE_LIMIT_BYTES),
    )
    .ok();

    let session_config = SessionConfig::default();
    let session = Session::new(session_config, cache.clone());

    if let Some(cached_creds) = cache.as_ref().and_then(|c| c.credentials()) {
        if session.connect(cached_creds, true).await.is_ok() {
            return Ok(session);
        }
    }

    let audio_token = if web_client_id == LIBRESPOT_CLIENT_ID {
        web_access_token.to_string()
    } else {
        println!("{}", lang.t("cli.auth_authorizing_audio"));
        let audio_oauth =
            build_oauth_client(LIBRESPOT_CLIENT_ID, DEFAULT_REDIRECT_URI, AUDIO_SCOPES, lang)?;
        audio_oauth.get_access_token_async().await?.access_token
    };

    let creds = Credentials::with_access_token(&audio_token);
    session.connect(creds, true).await?;
    Ok(session)
}

pub async fn authenticate(lang: Language) -> Result<AuthSession, Box<dyn std::error::Error>> {
    let web_client_id = resolve_web_api_client_id();
    let redirect_uri = resolve_redirect_uri();

    let access_token = obtain_web_api_token(&web_client_id, &redirect_uri, lang).await?;
    let session = connect_audio_session(&web_client_id, &access_token, lang).await?;

    Ok(AuthSession {
        session,
        access_token,
    })
}
