//! Asynchronous cover-art downloader, FNV-1a disk cache, and terminal encoder.
//!
//! Image decoding and `Lanczos3` downscaling run on `tokio::task::spawn_blocking`
//! so cover loads never stall the TUI render loop.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use image::DynamicImage;
use ratatui::layout::Size;
use ratatui::style::Color;
use ratatui_image::picker::{Picker, ProtocolType};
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

/// Removes the oldest cached `.img` files when the disk cover cache exceeds `max_bytes`.
pub fn prune_disk_cache(max_bytes: u64) {
    prune_dir_to_limit(&covers_cache_dir(), max_bytes);
}

fn prune_dir_to_limit(dir: &Path, max_bytes: u64) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(PathBuf, u64, SystemTime)> = entries
        .flatten()
        .filter_map(|e| {
            let path = e.path();
            if path.extension().and_then(|s| s.to_str()) != Some("img") {
                return None;
            }
            let meta = e.metadata().ok()?;
            if !meta.is_file() {
                return None;
            }
            let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
            Some((path, meta.len(), modified))
        })
        .collect();

    let mut total: u64 = files.iter().map(|(_, len, _)| *len).sum();
    if total <= max_bytes {
        return;
    }
    files.sort_by_key(|(_, _, modified)| *modified);
    for (path, len, _) in files {
        if total <= max_bytes {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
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

pub fn supports_native_graphics(picker: &Picker) -> bool {
    picker.protocol_type() != ProtocolType::Halfblocks
}

pub fn encode_embedded_demo(picker: &Picker, url: &str, slot: CoverSlot) -> Option<Protocol> {
    if !supports_native_graphics(picker) {
        return None;
    }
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

pub fn blend_rgb(base: (u8, u8, u8), accent: Color, t: f32) -> Color {
    let (ar, ag, ab) = match accent {
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (29, 185, 84),
    };
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| -> u8 {
        (a as f32 * (1.0 - t) + b as f32 * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color::Rgb(mix(base.0, ar), mix(base.1, ag), mix(base.2, ab))
}

pub fn extract_accent_color(img: &DynamicImage) -> Option<Color> {
    let thumb = img.thumbnail(16, 16).to_rgb8();
    let mut sum_r = 0.0f32;
    let mut sum_g = 0.0f32;
    let mut sum_b = 0.0f32;
    let mut sum_w = 0.0f32;

    let mut avg_r = 0.0f32;
    let mut avg_g = 0.0f32;
    let mut avg_b = 0.0f32;
    let mut count = 0.0f32;

    for p in thumb.pixels() {
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        avg_r += r;
        avg_g += g;
        avg_b += b;
        count += 1.0;

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        if max < 40.0 || min > 225.0 {
            continue;
        }
        let chroma = max - min;
        if chroma < 18.0 {
            continue;
        }
        let luma = 0.299 * r + 0.587 * g + 0.114 * b;
        let luma_weight = 1.0 - ((luma - 135.0).abs() / 160.0).min(0.75);
        let w = (chroma / 255.0).powf(1.6) * luma_weight;
        sum_r += r * w;
        sum_g += g * w;
        sum_b += b * w;
        sum_w += w;
    }

    if count == 0.0 {
        return None;
    }

    let (mut r, mut g, mut b) = if sum_w > 0.01 {
        (sum_r / sum_w, sum_g / sum_w, sum_b / sum_w)
    } else {
        (avg_r / count, avg_g / count, avg_b / count)
    };

    // Keep accent readable on dark terminal backgrounds
    let peak = r.max(g).max(b);
    if peak > 1.0 && peak < 120.0 {
        let scale = 120.0 / peak;
        r = (r * scale).min(255.0);
        g = (g * scale).min(255.0);
        b = (b * scale).min(255.0);
    }

    Some(Color::Rgb(
        r.round() as u8,
        g.round() as u8,
        b.round() as u8,
    ))
}

pub fn extract_embedded_demo_color(url: &str) -> Option<Color> {
    let bytes = embedded_demo_cover(url)?;
    let dyn_img = image::load_from_memory(bytes).ok()?;
    extract_accent_color(&dyn_img)
}

async fn load_cover_bytes(client: &Client, url: &str, lang: Language) -> Result<Vec<u8>, String> {
    if let Some(embedded) = embedded_demo_cover(url) {
        return Ok(embedded.to_vec());
    }
    let cache_path = url_cache_path(url);
    if let Ok(cached) = fs::read(&cache_path) {
        return Ok(cached);
    }
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| lang.tf("errors.cover_download", &[("err", &e.to_string())]))?;
    if !resp.status().is_success() {
        return Err(lang.tf(
            "errors.cover_http",
            &[("status", &resp.status().to_string())],
        ));
    }
    let data = resp
        .bytes()
        .await
        .map_err(|e| lang.tf("errors.cover_read", &[("err", &e.to_string())]))?
        .to_vec();
    let _ = fs::create_dir_all(covers_cache_dir());
    let _ = fs::write(&cache_path, &data);
    Ok(data)
}

pub async fn fetch_accent_color(
    client: Client,
    url: String,
    lang: Language,
) -> Result<Color, String> {
    let bytes = load_cover_bytes(&client, &url, lang).await?;
    tokio::task::spawn_blocking(move || {
        let dyn_img = image::load_from_memory(&bytes)
            .map_err(|e| lang.tf("errors.cover_decode", &[("err", &e.to_string())]))?;
        extract_accent_color(&dyn_img).ok_or_else(|| "empty cover image".to_string())
    })
    .await
    .map_err(|e| lang.tf("errors.cover_cancelled", &[("err", &e.to_string())]))?
}

pub async fn fetch_and_encode(
    client: Client,
    picker: Picker,
    url: String,
    slot: CoverSlot,
    lang: Language,
) -> Result<Protocol, String> {
    let bytes = load_cover_bytes(&client, &url, lang).await?;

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

    #[test]
    fn skips_raster_covers_on_halfblocks_terminals() {
        let picker = Picker::halfblocks();
        assert!(!supports_native_graphics(&picker));
        assert!(encode_embedded_demo(&picker, "demo://cover_0", CoverSlot::Banner).is_none());
    }

    #[test]
    fn extracts_dominant_color_and_blends() {
        let img =
            DynamicImage::ImageRgb8(image::RgbImage::from_pixel(8, 8, image::Rgb([220, 40, 80])));
        assert_eq!(extract_accent_color(&img), Some(Color::Rgb(220, 40, 80)));
        assert_eq!(
            blend_rgb((0, 0, 0), Color::Rgb(200, 100, 50), 0.5),
            Color::Rgb(100, 50, 25)
        );
    }

    #[test]
    fn prunes_oldest_cover_files_over_limit() {
        let dir = std::env::temp_dir().join(format!("spotuify_cover_prune_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.img");
        let b = dir.join("b.img");
        fs::write(&a, vec![0u8; 64]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(15));
        fs::write(&b, vec![1u8; 64]).unwrap();

        prune_dir_to_limit(&dir, 80);
        assert!(!a.exists());
        assert!(b.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
