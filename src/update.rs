//! Non-blocking GitHub Release update checker with 24-hour local cache.

use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

const RELEASES_API_URL: &str = "https://api.github.com/repos/markush0f/spotuify/releases/latest";
const CACHE_TTL_SECS: u64 = 24 * 60 * 60;
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Deserialize)]
struct UpdateCache {
    checked_at: u64,
    latest: Option<String>,
}

#[derive(Deserialize)]
struct GithubRelease {
    tag_name: String,
}

fn cache_path() -> Option<PathBuf> {
    Some(
        dirs::cache_dir()?
            .join("spotuify")
            .join("update_check.json"),
    )
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let trimmed = s.trim().trim_start_matches('v');
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn read_cache(now: u64) -> Option<Option<String>> {
    let path = cache_path()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let cache: UpdateCache = serde_json::from_str(&raw).ok()?;
    if now.saturating_sub(cache.checked_at) < CACHE_TTL_SECS {
        Some(cache.latest)
    } else {
        None
    }
}

fn write_cache(now: u64, latest: Option<&str>) {
    let Some(path) = cache_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let cache = UpdateCache {
        checked_at: now,
        latest: latest.map(str::to_string),
    };
    if let Ok(json) = serde_json::to_string(&cache) {
        let _ = std::fs::write(path, json);
    }
}

/// Returns the newer version string (without leading `v`) if a newer GitHub
/// Release is available, or `None` on up-to-date / network error.
pub async fn check_for_update() -> Option<String> {
    let now = now_unix_secs();
    if let Some(cached) = read_cache(now) {
        return cached.filter(|v| is_newer(v, CURRENT_VERSION));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .user_agent(format!("spotuify/{CURRENT_VERSION}"))
        .build()
        .ok()?;

    let resp = client.get(RELEASES_API_URL).send().await.ok()?;
    if !resp.status().is_success() {
        // Cache negative result on 404 (no releases yet) to avoid repeated calls
        if resp.status().as_u16() == 404 {
            write_cache(now, None);
        }
        return None;
    }

    let release: GithubRelease = resp.json().await.ok()?;
    let latest = release.tag_name.trim().trim_start_matches('v').to_string();
    write_cache(now, Some(&latest));

    if is_newer(&latest, CURRENT_VERSION) {
        Some(latest)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_versions() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("0.1.10", "0.1.2"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
        assert!(!is_newer("not-a-version", "0.1.0"));
    }
}
