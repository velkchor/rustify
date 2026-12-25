//! Customizable persistent app icons (never overwritten by auto-updates).
//! `0: Spotirs` uses `assets/spotirs_logo.png`.
//! `1: Spotify` uses the user's exact cutout `assets/icon_spotify.png`.
//! `2: Signal` and `3: Gear` are kept; `4..=9` are 6 completely distinct creative silhouettes.
use rust_glass::winit::window::Icon as WinIcon;

#[derive(Clone, Copy, Debug)]
pub struct AppIconChoice {
    pub id: &'static str,
    pub label: &'static str,
    pub index: u8,
}

pub const APP_ICONS: &[AppIconChoice] = &[
    AppIconChoice { id: "default", label: "Spotirs", index: 0 },
    AppIconChoice { id: "spotify", label: "Spotify", index: 1 },
    AppIconChoice { id: "signal", label: "Signal", index: 2 },
    AppIconChoice { id: "rust_gear", label: "Gear", index: 3 },
    AppIconChoice { id: "boombox", label: "Boombox", index: 4 },
    AppIconChoice { id: "equalizer", label: "Equalizer", index: 5 },
    AppIconChoice { id: "headphones", label: "Headphones", index: 6 },
    AppIconChoice { id: "starburst", label: "Starburst", index: 7 },
    AppIconChoice { id: "cassette", label: "Cassette", index: 8 },
    AppIconChoice { id: "crescent", label: "Crescent", index: 9 },
];

fn load_embedded_png(bytes: &[u8], size: u32) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(bytes).ok()?;
    let resized = if img.width() == size && img.height() == size {
        img.to_rgba8()
    } else {
        img.resize_exact(size, size, image::imageops::FilterType::Lanczos3)
            .to_rgba8()
    };
    Some((size, size, resized.into_raw()))
}

/// Returns `(width, height, rgba_bytes)` for the selected icon index.
pub fn render_rgba(idx: u8, size: u32) -> (u32, u32, Vec<u8>) {
    if idx == 0 {
        if let Some(res) = load_embedded_png(include_bytes!("../../../assets/spotirs_logo.png"), size) {
            return res;
        }
    }
    if idx == 1 {
        if let Some(res) = load_embedded_png(include_bytes!("../../../assets/icon_spotify.png"), size) {
            return res;
        }
    }
    let s = size as f32;
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) / s;
            let v = (y as f32 + 0.5) / s;
            let px = sample_icon(idx, u, v);
            let i = ((y * size + x) * 4) as usize;
            out[i] = px[0];
            out[i + 1] = px[1];
            out[i + 2] = px[2];
            out[i + 3] = px[3];
        }
    }
    (size, size, out)
}

pub fn startup_window_icon(idx: u8) -> rust_glass::WindowIcon {
    let (width, height, rgba) = render_rgba(idx, 128);
    rust_glass::WindowIcon { rgba, width, height }
}

pub fn load_saved_index() -> u8 {
    let path = spotirs_core::user_data::data_dir().join("ui.json");
    std::fs::read(path)
        .ok()
        .or_else(|| std::fs::read(spotirs_core::user_data::data_dir().join("extras.json")).ok())
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.get("app_icon").and_then(|x| x.as_u64()))
        .map(|n| n as u8)
        .unwrap_or(0)
}

pub fn window_icon(idx: u8) -> Option<WinIcon> {
    let (w, h, rgba) = render_rgba(idx, 128);
    WinIcon::from_rgba(rgba, w, h).ok()
}

fn rounded_box_sdf(u: f32, v: f32, half: f32, radius: f32) -> f32 {
    let dx = (u - 0.5).abs() - (half - radius);
    let dy = (v - 0.5).abs() - (half - radius);
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    outside + dx.max(dy).min(0.0) - radius
}

fn sample_icon(idx: u8, u: f32, v: f32) -> [u8; 4] {
    let dx = u - 0.5;
    let dy = v - 0.5;
    let r = (dx * dx + dy * dy).sqrt();
    let sq = rounded_box_sdf(u, v, 0.45, 0.16);
    let inside_sq = sq < 0.0;
    let inside_circ = r < 0.46;
    let white = [248, 250, 250, 255];
    let sp_bright = [30, 215, 96, 255];
    let mint = [74, 240, 178, 255];
    let amber = [255, 184, 77, 255];
    let violet = [164, 118, 255, 255];
    let dark = [14, 16, 20, 255];

    match idx {
        // 2: Signal (swapped with Spotify per user request)
        2 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            let arc1 = (r - 0.25).abs() < 0.032 && dy < 0.06 && dx.abs() < 0.26;
            let arc2 = (r - 0.16).abs() < 0.028 && dy < 0.09 && dx.abs() < 0.20;
            let arc3 = (r - 0.08).abs() < 0.024 && dy < 0.11 && dx.abs() < 0.14;
            if arc1 || arc2 || arc3 { dark } else { sp_bright }
        }
        // 3: Gear (kept)
        3 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let angle = dy.atan2(dx);
            let tooth = ((angle * 8.0).cos() * 0.055) + 0.30;
            let gear = r < tooth && r > 0.17;
            let play = dx >= -0.07 && dx <= 0.11 && dy.abs() <= (0.11 - dx) * 0.62;
            if gear || play {
                [235, 94, 52, 255]
            } else {
                [18, 16, 18, 255]
            }
        }
        // 4: Boombox (retro twin-speaker stereo deck + handle)
        4 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let handle = v >= 0.24 && v <= 0.30 && (u - 0.5).abs() < 0.20 && !(v > 0.28 && (u - 0.5).abs() < 0.14);
            let body = v >= 0.35 && v <= 0.72 && (u - 0.5).abs() < 0.36;
            let sp_l = ((u - 0.30).powi(2) + (v - 0.55).powi(2)).sqrt();
            let sp_r = ((u - 0.70).powi(2) + (v - 0.55).powi(2)).sqrt();
            let deck = v >= 0.45 && v <= 0.60 && (u - 0.5).abs() < 0.09;
            if sp_l < 0.11 || sp_r < 0.11 {
                if sp_l < 0.045 || sp_r < 0.045 { return dark; }
                return sp_bright;
            }
            if deck { return [42, 48, 56, 255]; }
            if handle || body { return [226, 232, 236, 255]; }
            [18, 20, 26, 255]
        }
        // 5: Equalizer (5 bold asymmetric spectrum bars)
        5 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let bars = [
                (0.24, 0.14, amber),
                (0.37, 0.28, sp_bright),
                (0.50, 0.21, mint),
                (0.63, 0.31, violet),
                (0.76, 0.16, sp_bright),
            ];
            for (bx, bh, col) in bars {
                if (u - bx).abs() < 0.042 && v >= 0.74 - bh * 1.4 && v <= 0.74 {
                    return col;
                }
            }
            [14, 15, 22, 255]
        }
        // 6: Headphones (studio curved headband + glowing ear-pads)
        6 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let arch = (r - 0.27).abs() < 0.042 && v <= 0.56;
            let cup_l = (u - 0.24).abs() < 0.068 && v >= 0.48 && v <= 0.72;
            let cup_r = (u - 0.76).abs() < 0.068 && v >= 0.48 && v <= 0.72;
            if cup_l || cup_r { return sp_bright; }
            if arch { return white; }
            [18, 26, 30, 255]
        }
        // 7: Starburst (8-point harmonic sonic star)
        7 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let angle = dy.atan2(dx);
            let spikes = 0.24 + 0.13 * (angle * 8.0).cos();
            if r < 0.07 { return white; }
            if r < spikes {
                let t = (r / 0.37).clamp(0.0, 1.0);
                return [
                    (46.0 + t * 120.0) as u8,
                    (232.0 - t * 110.0) as u8,
                    (155.0 + t * 90.0) as u8,
                    255,
                ];
            }
            [12, 12, 18, 255]
        }
        // 8: Cassette (retro tape deck with amber/emerald label & twin reels)
        8 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let shell = (u - 0.5).abs() < 0.35 && (v - 0.5).abs() < 0.24;
            let label = (u - 0.5).abs() < 0.29 && v >= 0.32 && v <= 0.54;
            let reel_l = ((u - 0.37).powi(2) + (v - 0.46).powi(2)).sqrt();
            let reel_r = ((u - 0.63).powi(2) + (v - 0.46).powi(2)).sqrt();
            if reel_l < 0.065 || reel_r < 0.065 { return dark; }
            if label {
                return if v < 0.40 { amber } else { white };
            }
            if shell { return [40, 44, 52, 255]; }
            [16, 17, 22, 255]
        }
        // 9: Crescent (midnight vinyl moon cradling glowing emerald orb)
        _ => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let outer = r < 0.32;
            let inner = ((u - 0.59).powi(2) + (v - 0.43).powi(2)).sqrt() < 0.26;
            let orb = ((u - 0.63).powi(2) + (v - 0.41).powi(2)).sqrt() < 0.10;
            if orb { return sp_bright; }
            if outer && !inner { return violet; }
            [12, 14, 22, 255]
        }
    }
}

pub fn window_title(idx: u8) -> &'static str {
    APP_ICONS
        .iter()
        .find(|c| c.index == idx)
        .map(|c| c.label)
        .unwrap_or("Spotirs")
}

/// Apply the chosen icon and matching title live to the app window and Windows system tray.
pub fn apply_runtime(window: Option<&rust_glass::winit::window::Window>, idx: u8) {
    if let Some(w) = window {
        if let Some(icon) = window_icon(idx) {
            w.set_window_icon(Some(icon));
        }
        w.set_title(window_title(idx));
    }
    #[cfg(windows)]
    {
        if let Some(w) = window {
            crate::tray::refresh_icon(w);
        }
    }
    #[cfg(target_os = "android")]
    {
        crate::android_bridge::set_app_icon(idx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icons_render_valid_rgba() {
        for choice in APP_ICONS {
            let (w, h, bytes) = render_rgba(choice.index, 64);
            assert_eq!(w, 64);
            assert_eq!(h, 64);
            assert_eq!(bytes.len(), 64 * 64 * 4);
            assert!(bytes.iter().skip(3).step_by(4).any(|&a| a > 0));
        }
    }

    #[test]
    fn spotify_and_signal_order_matches_request() {
        assert_eq!(APP_ICONS[0].label, "Spotirs");
        assert_eq!(APP_ICONS[1].label, "Spotify");
        assert_eq!(APP_ICONS[2].label, "Signal");
        assert_eq!(APP_ICONS[3].label, "Gear");
    }
}
