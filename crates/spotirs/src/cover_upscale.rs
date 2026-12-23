//! Missing/Low-res Album Cover Refresher & 4K Super-Resolution Upscaler.
//! Uses Lanczos3 resampling + unsharp-mask edge sharpening (zero external ML runtime bloat).
use image::{imageops, Rgba, RgbaImage};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Upgrades low-resolution Spotify CDN cover URLs (64px / 300px) to their crisp 640px master URL.
pub fn upgrade_spotify_cover_url(url: &str) -> String {
    if !url.contains("i.scdn.co/image/") {
        return url.to_string();
    }
    url.replace("ab67616d00004851", "ab67616d0000b273")
        .replace("ab67616d00001e02", "ab67616d0000b273")
}

/// Applies mild unsharp-mask sharpening so upscaled album art stays crisp and detailed.
fn unsharp_mask(img: &RgbaImage, amount: f32) -> RgbaImage {
    let blurred = imageops::blur(img, 1.15);
    let mut out = img.clone();
    for (p, b) in out.pixels_mut().zip(blurred.pixels()) {
        for c in 0..3 {
            let orig = p[c] as f32;
            let blur = b[c] as f32;
            let sharp = orig + (orig - blur) * amount;
            p[c] = sharp.clamp(0.0, 255.0).round() as u8;
        }
    }
    out
}

pub fn covers_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        PathBuf::from(home).join("Downloads").join("Spotirs 4K Covers")
    } else {
        spotirs_core::user_data::data_dir().join("covers_4k")
    }
}

/// Upscales cover bytes to `target_size x target_size` (e.g., 3840 for 4K) PNG with Lanczos3 + sharpening.
pub fn upscale_to_4k(bytes: &[u8], title: &str, target_size: u32) -> Result<PathBuf, String> {
    let decoded = image::load_from_memory(bytes)
        .map_err(|e| format!("decode cover: {e}"))?
        .to_rgba8();
    let resized = imageops::resize(
        &decoded,
        target_size,
        target_size,
        imageops::FilterType::Lanczos3,
    );
    let crisp = unsharp_mask(&resized, 0.55);
    let dir = covers_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create dir: {e}"))?;
    let safe: String = title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(32)
        .collect();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let path = dir.join(format!("spotirs-{safe}-{target_size}px-{ts}.png"));
    crisp.save(&path).map_err(|e| format!("save 4k png: {e}"))?;
    Ok(path)
}

#[allow(dead_code)]
pub fn is_placeholder_cover(img: &RgbaImage) -> bool {
    img.width() < 120
        || img.height() < 120
        || img.pixels().all(|&Rgba([r, g, b, _])| r < 12 && g < 12 && b < 12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrades_spotify_cover_url_and_upscales_image() {
        let low = "https://i.scdn.co/image/ab67616d00004851abcdef";
        assert_eq!(
            upgrade_spotify_cover_url(low),
            "https://i.scdn.co/image/ab67616d0000b273abcdef"
        );
        let tiny = RgbaImage::from_pixel(16, 16, Rgba([40, 180, 120, 255]));
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgba8(tiny)
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();
        let out = upscale_to_4k(&buf, "test_art", 128).unwrap();
        let loaded = image::open(&out).unwrap();
        assert_eq!(loaded.width(), 128);
        assert_eq!(loaded.height(), 128);
        let _ = std::fs::remove_file(out);
    }
}
