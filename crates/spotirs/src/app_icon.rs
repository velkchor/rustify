//! Customizable persistent app icons (never overwritten by auto-updates).
//! Keeps `0: Spotirs`, `1: Signal`, and `3: Gear`, and adds authentic Spotify
//! icon geometry (`2: Spotify`) plus 6 creative Spotify-inspired variants (`4..=9`).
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
    AppIconChoice { id: "spotify", label: "Spotify", index: 2 },
    AppIconChoice { id: "rust_gear", label: "Gear", index: 3 },
    AppIconChoice { id: "neon_wave", label: "Neon Wave", index: 4 },
    AppIconChoice { id: "obsidian_green", label: "Obsidian Green", index: 5 },
    AppIconChoice { id: "aurora", label: "Aurora", index: 6 },
    AppIconChoice { id: "glass_mint", label: "Glass Mint", index: 7 },
    AppIconChoice { id: "inverted", label: "Inverted", index: 8 },
    AppIconChoice { id: "holo_disc", label: "Holo Disc", index: 9 },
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

/// Signed distance to a tilted rounded-cap Spotify soundwave arc.
/// Evaluates a smooth circular arc centered below the mark with slight clockwise tilt (~10°).
fn spotify_wave_mask(u: f32, v: f32, scale: f32) -> bool {
    let angle = -0.17f32; // subtle iconic Spotify tilt
    let ca = angle.cos();
    let sa = angle.sin();
    let ox = (u - 0.5) / scale;
    let oy = (v - 0.5) / scale;
    let x = ox * ca - oy * sa;
    let y = ox * sa + oy * ca;

    // 3 iconic arcs: (center_y, radius, half_span_angle, half_thickness)
    let arcs: &[(f32, f32, f32, f32)] = &[
        (0.56, 0.72, 0.37, 0.044),  // top thickest wave
        (0.52, 0.54, 0.39, 0.037),  // middle wave
        (0.49, 0.37, 0.42, 0.030),  // bottom shortest wave
    ];
    for &(cy, rad, span, thick) in arcs {
        let dy = y - cy;
        let dist = (x * x + dy * dy).sqrt();
        // Angle measured from straight up (0, -1)
        let theta = x.atan2(-dy);
        if theta.abs() <= span {
            if (dist - rad).abs() <= thick {
                return true;
            }
        } else {
            // Rounded end-caps
            let cap_ang = span.copysign(theta);
            let cx = rad * cap_ang.sin();
            let cpy = cy - rad * cap_ang.cos();
            let cd = ((x - cx).powi(2) + (y - cpy).powi(2)).sqrt();
            if cd <= thick {
                return true;
            }
        }
    }
    false
}

fn sample_icon(idx: u8, u: f32, v: f32) -> [u8; 4] {
    let dx = u - 0.5;
    let dy = v - 0.5;
    let r = (dx * dx + dy * dy).sqrt();
    let sq = rounded_box_sdf(u, v, 0.45, 0.16);
    let inside_sq = sq < 0.0;
    let inside_circ = r < 0.46;
    let white = [248, 250, 250, 255];
    let sp_green = [29, 185, 84, 255]; // #1DB954
    let sp_bright = [30, 215, 96, 255]; // #1ED760
    let dark = [14, 16, 18, 255];

    match idx {
        // 1: Signal (kept per user request)
        1 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            let arc1 = (r - 0.25).abs() < 0.032 && dy < 0.06 && dx.abs() < 0.26;
            let arc2 = (r - 0.16).abs() < 0.028 && dy < 0.09 && dx.abs() < 0.20;
            let arc3 = (r - 0.08).abs() < 0.024 && dy < 0.11 && dx.abs() < 0.14;
            if arc1 || arc2 || arc3 { dark } else { sp_bright }
        }
        // 2: Authentic Spotify icon (#1DB954 circle + tilted rounded-cap black soundwaves)
        2 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            if spotify_wave_mask(u, v, 0.92) {
                [10, 10, 10, 255]
            } else {
                sp_green
            }
        }
        // 3: Gear (kept per user request)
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
        // 4: Neon Wave (dark squircle + glowing emerald Spotify soundwaves)
        4 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            if spotify_wave_mask(u, v, 0.94) {
                return sp_bright;
            }
            let glow = ((1.0 - r * 2.0).max(0.0) * 52.0) as u8;
            [8, 14 + glow, 12 + glow / 2, 255]
        }
        // 5: Obsidian Green (matte black circle + thin emerald rim + bright Spotify waves)
        5 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            if r > 0.425 {
                return sp_bright;
            }
            if spotify_wave_mask(u, v, 0.88) {
                sp_bright
            } else {
                [12, 13, 15, 255]
            }
        }
        // 6: Aurora (emerald -> teal -> violet gradient squircle + dark Spotify waves)
        6 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            if spotify_wave_mask(u, v, 0.90) {
                return [10, 12, 16, 255];
            }
            let rr = (24.0 + v * 105.0).clamp(0.0, 255.0) as u8;
            let gg = (218.0 - v * 108.0 + u * 20.0).clamp(0.0, 255.0) as u8;
            let bb = (118.0 + u * 128.0).clamp(0.0, 255.0) as u8;
            [rr, gg, bb, 255]
        }
        // 7: Glass Mint (frosted dark-teal squircle + white Spotify waves)
        7 => {
            if !inside_sq {
                return [0, 0, 0, 0];
            }
            if spotify_wave_mask(u, v, 0.90) {
                return white;
            }
            let shade = (1.0 - (v * 0.6 + r * 0.4)).clamp(0.0, 1.0);
            [
                (16.0 + shade * 28.0) as u8,
                (52.0 + shade * 112.0) as u8,
                (44.0 + shade * 82.0) as u8,
                255,
            ]
        }
        // 8: Inverted (clean white circle + #1DB954 Spotify waves)
        8 => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            if spotify_wave_mask(u, v, 0.90) {
                sp_green
            } else {
                white
            }
        }
        // 9: Holo Disc (metallic vinyl/CD disc + emerald ring + Spotify waves)
        _ => {
            if !inside_circ {
                return [0, 0, 0, 0];
            }
            if (r - 0.39).abs() < 0.025 {
                return sp_bright;
            }
            if spotify_wave_mask(u, v, 0.80) {
                return white;
            }
            let groove = ((r * 75.0).sin().abs() * 20.0) as u8;
            let spec = (((dy.atan2(dx) * 2.0).cos().abs()) * 32.0) as u8;
            [
                16 + groove + spec / 2,
                20 + groove + spec,
                22 + groove + spec,
                255,
            ]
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

    #[test]
    fn spotify_slot_matches_expected_label_and_wave_mask() {
        assert_eq!(APP_ICONS[2].label, "Spotify");
        assert!(spotify_wave_mask(0.5, 0.35, 0.92) || spotify_wave_mask(0.5, 0.50, 0.92));
    }
}
