//! Asynchronous cover-art downloader, FNV-1a disk cache, and terminal encoder.
//!
//! Image decoding and `Lanczos3` downscaling run on `tokio::task::spawn_blocking`
//! so cover loads never stall the TUI render loop.

use std::fs;
use std::path::PathBuf;

use ratatui::layout::Size;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use ratatui_image::{FilterType, Resize};
use reqwest::Client;

use crate::auth::config_dir;
use crate::i18n::Language;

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

fn embedded_demo_cover(url: &str) -> Option<&'static [u8]> {
    match url {
        "demo://cover_0" => Some(include_bytes!("../assets/demo_covers/cover_0.jpg")),
        "demo://cover_1" => Some(include_bytes!("../assets/demo_covers/cover_1.jpg")),
        "demo://cover_2" => Some(include_bytes!("../assets/demo_covers/cover_2.jpg")),
        "demo://cover_3" => Some(include_bytes!("../assets/demo_covers/cover_3.jpg")),
        "demo://cover_4" => Some(include_bytes!("../assets/demo_covers/cover_4.jpg")),
        "demo://cover_5" => Some(include_bytes!("../assets/demo_covers/cover_5.jpg")),
        "demo://cover_6" => Some(include_bytes!("../assets/demo_covers/cover_6.jpg")),
        "demo://cover_7" => Some(include_bytes!("../assets/demo_covers/cover_7.jpg")),
        "demo://cover_8" => Some(include_bytes!("../assets/demo_covers/cover_8.jpg")),
        "demo://cover_9" => Some(include_bytes!("../assets/demo_covers/cover_9.jpg")),
        "demo://cover_10" => Some(include_bytes!("../assets/demo_covers/cover_10.jpg")),
        "demo://cover_11" => Some(include_bytes!("../assets/demo_covers/cover_11.jpg")),
        _ => None,
    }
}

pub fn encode_embedded_demo(picker: &Picker, url: &str, slot: CoverSlot) -> Option<Protocol> {
    let bytes = embedded_demo_cover(url)?;
    let dyn_img = image::load_from_memory(bytes).ok()?;
    picker
        .new_protocol(
            dyn_img,
            slot.target_size(),
            Resize::Fit(Some(FilterType::Lanczos3)),
        )
        .ok()
}

pub async fn fetch_and_encode(
    client: Client,
    picker: Picker,
    url: String,
    slot: CoverSlot,
    lang: Language,
) -> Result<Protocol, String> {
    let bytes = if let Some(embedded) = embedded_demo_cover(&url) {
        embedded.to_vec()
    } else {
        let cache_path = url_cache_path(&url);
        if let Ok(cached) = fs::read(&cache_path) {
            cached
        } else {
            let resp = client
                .get(&url)
                .send()
                .await
                .map_err(|e| lang.tf("errors.cover_download", &[("err", &e.to_string())]))?;
            if !resp.status().is_success() {
                return Err(lang.tf("errors.cover_http", &[("status", &resp.status().to_string())]));
            }
            let data = resp
                .bytes()
                .await
                .map_err(|e| lang.tf("errors.cover_read", &[("err", &e.to_string())]))?
                .to_vec();
            let _ = fs::create_dir_all(covers_cache_dir());
            let _ = fs::write(&cache_path, &data);
            data
        }
    };

    let size = slot.target_size();
    tokio::task::spawn_blocking(move || {
        let dyn_img = image::load_from_memory(&bytes)
            .map_err(|e| lang.tf("errors.cover_decode", &[("err", &e.to_string())]))?;
        picker
            .new_protocol(dyn_img, size, Resize::Fit(Some(FilterType::Lanczos3)))
            .map_err(|e| lang.tf("errors.cover_encode", &[("err", &e.to_string())]))
    })
    .await
    .map_err(|e| lang.tf("errors.cover_cancelled", &[("err", &e.to_string())]))?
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
