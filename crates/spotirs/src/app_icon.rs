//! Customizable persistent app icons (never overwritten by auto-updates).
//! Icon 0 ("Spotirs") uses the embedded real `assets/spotirs_logo.png`;
//! variants 1..=9 are rendered procedurally at crisp 128x128 RGBA.
use rust_glass::winit::window::Icon as WinIcon;

#[derive(Clone, Copy, Debug)]
pub struct AppIconChoice {
    pub id: &'static str,
    pub label: &'static str,
    pub index: u8,
}

pub const APP_ICONS: &[AppIconChoice] = &[
    AppIconChoice { id: "default", label: "Spotirs", index: 0 },
    AppIconChoice { id: "classic_green", label: "Signal", index: 1 },
    AppIconChoice { id: "wave_ring", label: "Pulse Ring", index: 2 },
    AppIconChoice { id: "rust_gear", label: "Gear", index: 3 },
    AppIconChoice { id: "waveform", label: "Waveform", index: 4 },
    AppIconChoice { id: "vinyl", label: "Vinyl", index: 5 },
    AppIconChoice { id: "glow_bars", label: "Glow Bars", index: 6 },
    AppIconChoice { id: "duet", label: "Duet", index: 7 },
    AppIconChoice { id: "warp", label: "Prism", index: 8 },
    AppIconChoice { id: "fluent", label: "Fluent", index: 9 },
];

/// Returns `(width, height, rgba_bytes)` for the selected icon index.
pub fn render_rgba(idx: u8, size: u32) -> (u32, u32, Vec<u8>) {
    if idx == 0 {
        let bytes = include_bytes!("../../../assets/spotirs_logo.png");
        if let Ok(img) = image::load_from_memory(bytes) {
            let resized = if img.width() == size && img.height() == size {
                img.to_rgba8()
            } else {
                img.resize_exact(size, size, image::imageops::FilterType::Lanczos3)
                    .to_rgba8()
            };
            return (size, size, resized.into_raw());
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
    let sq = rounded_box_sdf(u, v, 0.45, 0.14);
    let inside_sq = sq < 0.0;
    let inside_circ = r < 0.46;
    let white = [248, 250, 250, 255];
    let green = [30, 215, 96, 255];
    let dark = [15, 17, 20, 255];

    match idx {
        // 1: Classic Spotify-inspired green circle with 3 crisp curved arcs
        1 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            let arc1 = (r - 0.25).abs() < 0.032 && dy < 0.06 && dx.abs() < 0.26;
            let arc2 = (r - 0.16).abs() < 0.028 && dy < 0.09 && dx.abs() < 0.20;
            let arc3 = (r - 0.08).abs() < 0.024 && dy < 0.11 && dx.abs() < 0.14;
            if arc1 || arc2 || arc3 { dark } else { green }
        }
        // 2: Pulse Ring
        2 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            let ring = (r - 0.30).abs() < 0.038;
            let play = dx >= -0.07 && dx <= 0.14 && dy.abs() <= (0.14 - dx) * 0.58;
            if ring || play { white } else { [18, 170, 92, 255] }
        }
        // 3: Rust-inspired gear + play triangle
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
        // 4: Waveform
        4 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let bars = [
                (0.24, 0.08),
                (0.32, 0.18),
                (0.40, 0.28),
                (0.48, 0.22),
                (0.56, 0.15),
                (0.64, 0.10),
                (0.72, 0.05),
            ];
            for (bx, bh) in bars {
                if (u - bx).abs() < 0.022 && (v - 0.5).abs() < bh {
                    return green;
                }
            }
            dark
        }
        // 5: Vinyl
        5 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            if r < 0.35 && r > 0.14 {
                let groove = ((r * 80.0).sin().abs() > 0.85) as u8;
                let c = 18 + groove * 24;
                return [c, c, c + 4, 255];
            }
            if r <= 0.14 {
                let play = dx >= -0.035 && dx <= 0.06 && dy.abs() <= (0.06 - dx) * 0.6;
                return if play { white } else { green };
            }
            [14, 15, 18, 255]
        }
        // 6: Glow Bars
        6 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let b1 = (v - 0.34).abs() < 0.035 && (u - 0.5).abs() < 0.18;
            let b2 = (v - 0.50).abs() < 0.042 && (u - 0.44).abs() < 0.22;
            let b3 = (v - 0.66).abs() < 0.035 && (u - 0.52).abs() < 0.14;
            if b1 || b2 || b3 {
                return white;
            }
            let t = ((1.0 - r * 1.4).max(0.0) * 65.0) as u8;
            [20 + t / 4, 22 + t, 32 + t / 2, 255]
        }
        // 7: Duet overlapping rings
        7 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            let r1 = ((u - 0.41).powi(2) + (v - 0.5).powi(2)).sqrt();
            let r2 = ((u - 0.59).powi(2) + (v - 0.5).powi(2)).sqrt();
            if (r1 - 0.20).abs() < 0.032 {
                return [46, 232, 155, 255];
            }
            if (r2 - 0.20).abs() < 0.032 {
                return [154, 114, 255, 255];
            }
            if dx >= -0.05 && dx <= 0.09 && dy.abs() <= (0.09 - dx) * 0.62 {
                return white;
            }
            dark
        }
        // 8: Prism / Warp gradient
        8 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            if dx >= -0.08 && dx <= 0.15 && dy.abs() <= (0.15 - dx) * 0.60 {
                return white;
            }
            let rr = (46.0 + u * 185.0).clamp(0.0, 255.0) as u8;
            let gg = (220.0 - v * 120.0).clamp(0.0, 255.0) as u8;
            let bb = (140.0 + v * 110.0).clamp(0.0, 255.0) as u8;
            [rr, gg, bb, 255]
        }
        // 9: Fluent glossy sphere
        _ => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            if r < 0.27 {
                if dx >= -0.05 && dx <= 0.10 && dy.abs() <= (0.10 - dx) * 0.62 {
                    return white;
                }
                let shade = (1.0 - r * 1.4).max(0.45);
                return [
                    (36.0 * shade) as u8,
                    (224.0 * shade) as u8,
                    (136.0 * shade) as u8,
                    255,
                ];
            }
            [20, 22, 26, 255]
        }
    }
}

/// Apply the chosen icon live to the app window and Windows system tray.
pub fn apply_runtime(window: Option<&rust_glass::winit::window::Window>, idx: u8) {
    if let Some(w) = window {
        if let Some(icon) = window_icon(idx) {
            w.set_window_icon(Some(icon));
        }
    }
    #[cfg(windows)]
    {
        if let Some(w) = window {
            crate::tray::refresh_icon(w);
        }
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
}
