//! Spotify OAuth PKCE authentication and persistent `librespot` session setup.
//!
//! Uses two distinct OAuth grants when needed:
//! - User's own `SPOTUIFY_CLIENT_ID` for Spotify Web API metadata (playlists, search, likes).
//! - Public `librespot` desktop client ID for the `streaming` audio scope required by `spclient`.

use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use librespot_core::authentication::Credentials;
use librespot_core::cache::Cache;
use librespot_core::config::SessionConfig;
use librespot_core::session::Session;
use librespot_oauth::OAuthClientBuilder;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, RwLock};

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
    pub token_manager: TokenManager,
}

#[derive(Clone)]
pub struct TokenManager {
    inner: Arc<TokenManagerInner>,
}

struct TokenManagerInner {
    client_id: String,
    redirect_uri: String,
    scopes: Vec<&'static str>,
    lang: Language,
    state: RwLock<StoredToken>,
    refresh_lock: Mutex<()>,
}

impl TokenManager {
    fn new(
        client_id: String,
        redirect_uri: String,
        scopes: Vec<&'static str>,
        lang: Language,
        token: StoredToken,
    ) -> Self {
        Self {
            inner: Arc::new(TokenManagerInner {
                client_id,
                redirect_uri,
                scopes,
                lang,
                state: RwLock::new(token),
                refresh_lock: Mutex::new(()),
            }),
        }
    }

    pub async fn valid_token(&self) -> Result<String, String> {
        {
            let current = self.inner.state.read().await;
            if current.expires_at_unix > now_unix().saturating_add(120)
                && !current.access_token.is_empty()
            {
                return Ok(current.access_token.clone());
            }
        }
        self.refresh_if_needed(None).await
    }

    pub async fn force_refresh(&self, failed_token: &str) -> Result<String, String> {
        self.refresh_if_needed(Some(failed_token)).await
    }

    async fn refresh_if_needed(&self, failed_token: Option<&str>) -> Result<String, String> {
        let _guard = self.inner.refresh_lock.lock().await;
        let current = self.inner.state.read().await.clone();
        if let Some(ft) = failed_token {
            if !current.access_token.is_empty() && current.access_token != ft {
                return Ok(current.access_token);
            }
        } else if current.expires_at_unix > now_unix().saturating_add(120)
            && !current.access_token.is_empty()
        {
            return Ok(current.access_token);
        }

        if current.refresh_token.is_empty() {
            return Err(
                "Spotify token expired without refresh token. Run `spotuify --logout`.".to_string(),
            );
        }

        let oauth_client = build_oauth_client(
            &self.inner.client_id,
            &self.inner.redirect_uri,
            &self.inner.scopes,
            self.inner.lang,
        )
        .map_err(|e| format!("OAuth refresh client error: {e}"))?;

        let refreshed = oauth_client
            .refresh_token_async(&current.refresh_token)
            .await
            .map_err(|e| format!("Spotify token refresh failed: {e}"))?;

        let ttl = refreshed
            .expires_at
            .saturating_duration_since(std::time::Instant::now())
            .as_secs();
        let next = StoredToken {
            access_token: refreshed.access_token,
            refresh_token: if refreshed.refresh_token.is_empty() {
                current.refresh_token
            } else {
                refreshed.refresh_token
            },
            expires_at_unix: now_unix().saturating_add(ttl),
        };
        let _ = save_stored_token(&next);
        let access_token = next.access_token.clone();
        *self.inner.state.write().await = next;
        Ok(access_token)
    }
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
    if let Ok(entry) = keyring_entry() {
        let _ = entry.delete_credential();
    }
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

fn keyring_entry() -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new("spotuify", "oauth_token")
}

fn ensure_private_dir(dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

fn write_private_file(
    path: &std::path::Path,
    content: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        f.write_all(content.as_bytes())?;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    #[cfg(not(unix))]
    {
        fs::write(path, content)?;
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

fn looks_like_client_id(id: &str) -> bool {
    let id = id.trim();
    id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

fn save_client_id(client_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(config_dir())?;
    fs::write(client_id_path(), client_id.trim())?;
    Ok(())
}

fn resolve_web_api_client_id() -> Option<String> {
    if let Ok(env_id) = std::env::var("SPOTUIFY_CLIENT_ID") {
        let trimmed = env_id.trim();
        if !trimmed.is_empty() {
            let _ = save_client_id(trimmed);
            return Some(trimmed.to_string());
        }
    }
    if let Some(dotenv_id) = read_dotenv_var("SPOTUIFY_CLIENT_ID") {
        let _ = save_client_id(&dotenv_id);
        return Some(dotenv_id);
    }
    if let Ok(saved) = fs::read_to_string(client_id_path()) {
        let trimmed = saved.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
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
    if let Ok(raw) = keyring_entry().and_then(|e| e.get_password()) {
        if let Ok(token) = serde_json::from_str(&raw) {
            return Some(token);
        }
    }
    let raw = fs::read_to_string(token_path()).ok()?;
    let token: StoredToken = serde_json::from_str(&raw).ok()?;
    // Migrate legacy plaintext token into the OS keyring when available.
    if keyring_entry().and_then(|e| e.set_password(&raw)).is_ok() {
        let _ = fs::remove_file(token_path());
    }
    Some(token)
}

fn save_stored_token(token: &StoredToken) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(token)?;
    if keyring_entry().and_then(|e| e.set_password(&json)).is_ok() {
        let _ = fs::remove_file(token_path());
        return Ok(());
    }
    // Fallback for headless environments without a running keyring daemon.
    write_private_file(&token_path(), &json)
}

async fn obtain_web_api_token(
    client_id: &str,
    redirect_uri: &str,
    scopes: &[&str],
    lang: Language,
) -> Result<StoredToken, Box<dyn std::error::Error>> {
    let oauth_client = build_oauth_client(client_id, redirect_uri, scopes, lang)?;
    let now = now_unix();

    if let Some(stored) = load_stored_token() {
        if stored.expires_at_unix > now.saturating_add(120) && !stored.access_token.is_empty() {
            return Ok(stored);
        }
        if !stored.refresh_token.is_empty() {
            if let Ok(refreshed) = oauth_client
                .refresh_token_async(&stored.refresh_token)
                .await
            {
                let ttl = refreshed
                    .expires_at
                    .saturating_duration_since(std::time::Instant::now())
                    .as_secs();
                let next = StoredToken {
                    access_token: refreshed.access_token,
                    refresh_token: if refreshed.refresh_token.is_empty() {
                        stored.refresh_token
                    } else {
                        refreshed.refresh_token
                    },
                    expires_at_unix: now_unix().saturating_add(ttl),
                };
                let _ = save_stored_token(&next);
                return Ok(next);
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
        access_token: token.access_token,
        refresh_token: token.refresh_token,
        expires_at_unix: now_unix().saturating_add(ttl),
    };
    let _ = save_stored_token(&stored);
    Ok(stored)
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
        let audio_oauth = build_oauth_client(
            LIBRESPOT_CLIENT_ID,
            DEFAULT_REDIRECT_URI,
            AUDIO_SCOPES,
            lang,
        )?;
        audio_oauth.get_access_token_async().await?.access_token
    };

    let creds = Credentials::with_access_token(&audio_token);
    session.connect(creds, true).await?;
    Ok(session)
}

fn open_url_in_browser(url: &str) {
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    };
    let _ = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn decode_query_value(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                    if let Ok(val) = u8::from_str_radix(hex, 16) {
                        out.push(val);
                        i += 3;
                        continue;
                    }
                }
                out.push(bytes[i]);
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).trim().to_string()
}

fn parse_request_target(request: &str) -> Option<(&str, &str)> {
    let first_line = request.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?;
    let target = parts.next()?;
    Some((method, target))
}

fn parse_save_client_id(target: &str) -> Option<String> {
    let query = target.strip_prefix("/save?")?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == "client_id" {
                return Some(decode_query_value(v));
            }
        }
    }
    None
}

const SETUP_HTML_TEMPLATE: &str = include_str!("../assets/setup.html");
const LOGO_PNG: &[u8] = include_bytes!("../logo.png");

fn render_setup_html(
    redirect_uri: &str,
    lang: Language,
    error: Option<&str>,
    client_id: Option<&str>,
) -> String {
    let uri = escape_html(redirect_uri);
    let cid_value = client_id.map(escape_html).unwrap_or_default();
    let error_html = match error {
        Some(msg) => format!("<div class='err'>{}</div>", escape_html(msg)),
        None => String::new(),
    };
    let replacements = [
        ("{{title}}", escape_html(lang.t("cli.setup_title"))),
        ("{{subtitle}}", escape_html(lang.t("cli.setup_subtitle"))),
        ("{{error_html}}", error_html),
        ("{{step1}}", escape_html(lang.t("cli.setup_step1"))),
        (
            "{{open_dash}}",
            escape_html(lang.t("cli.setup_open_dashboard")),
        ),
        ("{{step2}}", escape_html(lang.t("cli.setup_step2"))),
        ("{{uri}}", uri),
        ("{{copy}}", escape_html(lang.t("cli.setup_copy"))),
        ("{{copied}}", escape_html(lang.t("cli.setup_copied"))),
        ("{{step3}}", escape_html(lang.t("cli.setup_step3"))),
        ("{{client_id}}", cid_value),
        (
            "{{placeholder}}",
            escape_html(lang.t("cli.setup_placeholder")),
        ),
        ("{{submit}}", escape_html(lang.t("cli.setup_submit"))),
    ];
    let mut html = SETUP_HTML_TEMPLATE.to_string();
    for (key, value) in replacements {
        html = html.replace(key, &value);
    }
    html
}

fn render_saved_html(lang: Language) -> String {
    format!(
        "<!DOCTYPE html><html><head><meta charset='utf-8' /><title>{title}</title></head>\
         <body style='background:#121212;color:#1DB954;font-family:system-ui,sans-serif;text-align:center;padding-top:4rem;'>\
         <h1>{title}</h1><p style='color:#fff;'>{body}</p></body></html>",
        title = escape_html(lang.t("cli.setup_saved_title")),
        body = escape_html(lang.t("cli.setup_saved_body")),
    )
}

fn write_http_bytes(stream: &mut impl Write, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
    let _ = stream.flush();
}

fn write_http_response(stream: &mut impl Write, status: &str, content_type: &str, body: &str) {
    write_http_bytes(stream, status, content_type, body.as_bytes());
}

fn setup_client_id_via_browser(
    redirect_uri: &str,
    lang: Language,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let url = format!("http://127.0.0.1:{port}/");

    println!("{}", lang.tf("cli.setup_opening_browser", &[("url", &url)]));
    open_url_in_browser(&url);

    for incoming in listener.incoming() {
        let Ok(mut stream) = incoming else {
            continue;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));

        let mut buf = Vec::with_capacity(1024);
        let mut chunk = [0u8; 1024];
        while buf.len() < 8192 {
            match stream.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    if buf.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                Err(_) => break,
            }
        }

        let req = String::from_utf8_lossy(&buf);
        let Some((method, target)) = parse_request_target(&req) else {
            write_http_response(&mut stream, "400 Bad Request", "text/plain", "Bad Request");
            continue;
        };

        if method != "GET" {
            write_http_response(
                &mut stream,
                "405 Method Not Allowed",
                "text/plain",
                "Method Not Allowed",
            );
            continue;
        }

        if target == "/logo.png" || target == "/favicon.ico" {
            write_http_bytes(&mut stream, "200 OK", "image/png", LOGO_PNG);
            continue;
        }

        if target.starts_with("/save") {
            let parsed = parse_save_client_id(target);
            if let Some(cid) = parsed.as_deref().filter(|c| looks_like_client_id(c)) {
                let html = render_saved_html(lang);
                write_http_response(&mut stream, "200 OK", "text/html; charset=utf-8", &html);
                return Ok(cid.to_string());
            }
            let html = render_setup_html(
                redirect_uri,
                lang,
                Some(lang.t("cli.setup_invalid_id")),
                parsed.as_deref(),
            );
            write_http_response(
                &mut stream,
                "400 Bad Request",
                "text/html; charset=utf-8",
                &html,
            );
            continue;
        }

        let html = render_setup_html(redirect_uri, lang, None, None);
        write_http_response(&mut stream, "200 OK", "text/html; charset=utf-8", &html);
    }

    Err("Client ID setup server closed before receiving a Client ID".into())
}

pub async fn authenticate(lang: Language) -> Result<AuthSession, Box<dyn std::error::Error>> {
    let redirect_uri = resolve_redirect_uri();
    let (web_client_id, from_setup) = match resolve_web_api_client_id() {
        Some(id) => (id, false),
        None => {
            let uri = redirect_uri.clone();
            let id = tokio::task::spawn_blocking(move || setup_client_id_via_browser(&uri, lang))
                .await
                .map_err(|e| format!("Setup task failed: {e}"))?
                .map_err(|e| -> Box<dyn std::error::Error> { e })?;
            (id, true)
        }
    };

    let mut scopes = WEB_API_SCOPES.to_vec();
    if web_client_id == LIBRESPOT_CLIENT_ID {
        scopes.push("streaming");
    }
    let stored_token = obtain_web_api_token(&web_client_id, &redirect_uri, &scopes, lang).await?;
    if from_setup {
        let _ = save_client_id(&web_client_id);
    }
    let session = connect_audio_session(&web_client_id, &stored_token.access_token, lang).await?;
    let token_manager =
        TokenManager::new(web_client_id, redirect_uri, scopes, lang, stored_token);

    Ok(AuthSession {
        session,
        token_manager,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_spotify_client_id_shape() {
        assert!(looks_like_client_id("0123456789abcdef0123456789ABCDEF"));
        assert!(looks_like_client_id("  0123456789abcdef0123456789abcdef\n"));
        assert!(!looks_like_client_id("0123456789abcdef"));
        assert!(!looks_like_client_id("0123456789abcdef0123456789abcdeg"));
        assert!(!looks_like_client_id(""));
    }

    #[test]
    fn parses_client_id_from_save_query() {
        assert_eq!(
            parse_save_client_id("/save?client_id=0123456789abcdef0123456789abcdef"),
            Some("0123456789abcdef0123456789abcdef".to_string())
        );
        assert_eq!(
            parse_save_client_id("/save?foo=1&client_id=%200123456789abcdef0123456789abcdef%20"),
            Some("0123456789abcdef0123456789abcdef".to_string())
        );
        assert_eq!(parse_save_client_id("/save?other=123"), None);
        assert_eq!(parse_save_client_id("/"), None);
    }

    #[test]
    fn renders_setup_html_with_redirect_uri_and_error() {
        let html = render_setup_html(
            DEFAULT_REDIRECT_URI,
            Language::Es,
            Some("bad <id>"),
            Some("0123456789abcdef0123456789abcdef"),
        );
        assert!(html.contains(DEFAULT_REDIRECT_URI));
        assert!(html.contains("https://developer.spotify.com/dashboard"));
        assert!(html.contains("bad &lt;id&gt;"));
        assert!(html.contains("value=\"0123456789abcdef0123456789abcdef\""));
    }

    #[cfg(unix)]
    #[test]
    fn private_file_uses_owner_only_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let path =
            std::env::temp_dir().join(format!("spotuify_perm_test_{}.json", std::process::id()));
        write_private_file(&path, "{\"ok\":true}").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let _ = fs::remove_file(&path);
        assert_eq!(mode, 0o600);
    }

    #[tokio::test]
    async fn token_manager_returns_fresh_token_and_errors_without_refresh_token() {
        let mgr = TokenManager::new(
            "0123456789abcdef0123456789abcdef".to_string(),
            DEFAULT_REDIRECT_URI.to_string(),
            WEB_API_SCOPES.to_vec(),
            Language::En,
            StoredToken {
                access_token: "fresh_tok".to_string(),
                refresh_token: String::new(),
                expires_at_unix: now_unix().saturating_add(600),
            },
        );
        assert_eq!(mgr.valid_token().await.unwrap(), "fresh_tok");
        assert!(mgr.force_refresh("fresh_tok").await.is_err());
    }
}
