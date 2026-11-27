use std::fs;
use std::path::PathBuf;

use ratatui::layout::Size;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use ratatui_image::{FilterType, Resize};
use reqwest::Client;

use crate::auth::config_dir;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CoverSlot {
    Banner,
    NowPlaying,
    SidebarThumb,
    PlayerThumb,
}

impl CoverSlot {
    pub fn target_size(self) -> Size {
        match self {
            CoverSlot::Banner => Size::new(12, 6),
            CoverSlot::NowPlaying => Size::new(28, 14),
            CoverSlot::SidebarThumb => Size::new(4, 2),
            CoverSlot::PlayerThumb => Size::new(4, 2),
        }
    }
}

fn covers_cache_dir() -> PathBuf {
    config_dir().join("covers")
}

fn url_cache_path(url: &str) -> PathBuf {
    // Fast FNV-1a 64-bit hash for deterministic filename without extra crates
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in url.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    covers_cache_dir().join(format!("{hash:016x}.img"))
}

pub async fn fetch_and_encode(
    client: Client,
    picker: Picker,
    url: String,
    slot: CoverSlot,
) -> Result<Protocol, String> {
    let cache_path = url_cache_path(&url);

    let bytes = if let Ok(cached) = fs::read(&cache_path) {
        cached
    } else {
        let resp = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Error descargando portada: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Portada HTTP {}", resp.status()));
        }
        let data = resp
            .bytes()
            .await
            .map_err(|e| format!("Error leyendo portada: {e}"))?
            .to_vec();
        let _ = fs::create_dir_all(covers_cache_dir());
        let _ = fs::write(&cache_path, &data);
        data
    };

    let size = slot.target_size();
    tokio::task::spawn_blocking(move || {
        let dyn_img = image::load_from_memory(&bytes)
            .map_err(|e| format!("Error decodificando portada: {e}"))?;
        picker
            .new_protocol(dyn_img, size, Resize::Fit(Some(FilterType::Lanczos3)))
            .map_err(|e| format!("Error codificando portada para terminal: {e}"))
    })
    .await
    .map_err(|e| format!("Task de portada cancelada: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_cover_urls_deterministically() {
        let a = url_cache_path("https://i.scdn.co/image/abc");
        let b = url_cache_path("https://i.scdn.co/image/abc");
        let c = url_cache_path("https://i.scdn.co/image/xyz");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}
