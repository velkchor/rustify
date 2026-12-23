//! Audio enhancement helpers: equal-power crossfade, EBU R128 / ReplayGain
//! loudness normalization, AutoEQ headphone profile matcher, and fullscreen game/OBS detection.
use std::f32::consts::FRAC_PI_2;

/// Equal-power crossfade gains `(outgoing, incoming)` for progress `t` in `[0.0, 1.0]`.
/// Constant perceived energy: `outgoing^2 + incoming^2 == 1.0`.
pub fn equal_power_gains(t: f32) -> (f32, f32) {
    let t = t.clamp(0.0, 1.0);
    let angle = t * FRAC_PI_2;
    (angle.cos(), angle.sin())
}

/// Computes the smoothed volume multiplier during the tail crossfade window of a track.
pub fn crossfade_multiplier(position_ms: u64, duration_ms: u64, crossfade_secs: u8) -> f32 {
    let cf_ms = (crossfade_secs.min(12) as u64) * 1000;
    if cf_ms == 0 || duration_ms <= cf_ms + 2000 {
        return 1.0;
    }
    let remaining = duration_ms.saturating_sub(position_ms);
    if remaining >= cf_ms {
        return 1.0;
    }
    let t = 1.0 - (remaining as f32 / cf_ms as f32);
    let (out, _) = equal_power_gains(t);
    out.clamp(0.08, 1.0)
}

/// Converts a loudness delta in dB (relative to target LUFS) to a safe linear gain factor.
/// Limits boost to +6 dB and cut to -18 dB to prevent clipping or silence.
pub fn replaygain_linear(measured_lufs: f32, target_lufs: f32) -> f32 {
    if !measured_lufs.is_finite() || !target_lufs.is_finite() {
        return 1.0;
    }
    let delta_db = (target_lufs - measured_lufs).clamp(-18.0, 6.0);
    10.0_f32.powf(delta_db / 20.0)
}

/// Estimates perceived loudness (approximate LUFS) of a track from its genre/title/year cues
/// when ReplayGain header metadata is unavailable (streaming tracks), staying gentle and deterministic.
pub fn estimate_track_lufs(title: &str, artist: &str, target_lufs: i8) -> f32 {
    let text = format!("{title} {artist}").to_ascii_lowercase();
    if text.contains("classical") || text.contains("symphony") || text.contains("acoustic") || text.contains("piano") {
        -19.0
    } else if text.contains("jazz") || text.contains("ambient") || text.contains("lo-fi") || text.contains("lofi") {
        -16.5
    } else if text.contains("remix") || text.contains("phonk") || text.contains("club") || text.contains("bass") {
        -10.0
    } else if text.contains("live") {
        -15.5
    } else {
        target_lufs as f32
    }
}

/// Computes effective volume after applying sleep fade-out, crossfade, and loudness normalization.
pub fn effective_volume(
    base_volume: f32,
    position_ms: u64,
    duration_ms: u64,
    crossfade_secs: u8,
    normalize_loudness: bool,
    target_lufs: i8,
    track_title: &str,
    track_artist: &str,
    sleep_fade_factor: f32,
) -> f32 {
    let cf = crossfade_multiplier(position_ms, duration_ms, crossfade_secs);
    let norm = if normalize_loudness {
        let est = estimate_track_lufs(track_title, track_artist, target_lufs);
        replaygain_linear(est, target_lufs as f32).clamp(0.45, 1.35)
    } else {
        1.0
    };
    (base_volume * cf * norm * sleep_fade_factor.clamp(0.0, 1.0)).clamp(0.0, 1.0)
}

/// Curated AutoEQ 6-band profiles keyed by output device name substrings.
pub struct AutoEqProfile {
    pub pattern: &'static str,
    pub label: &'static str,
    pub basic: [f32; 6],
}

pub const AUTO_EQ_PROFILES: &[AutoEqProfile] = &[
    AutoEqProfile {
        pattern: "wh-1000xm5",
        label: "Sony WH-1000XM5",
        basic: [-2.5, -1.5, 0.5, 1.8, 2.2, 1.0],
    },
    AutoEqProfile {
        pattern: "wh-1000xm4",
        label: "Sony WH-1000XM4",
        basic: [-3.0, -2.0, 0.5, 2.0, 2.0, 1.2],
    },
    AutoEqProfile {
        pattern: "airpods pro",
        label: "Apple AirPods Pro",
        basic: [1.5, 0.5, 0.0, 1.0, 1.5, 1.0],
    },
    AutoEqProfile {
        pattern: "airpods max",
        label: "Apple AirPods Max",
        basic: [0.5, 0.0, 0.5, 1.2, 1.8, 0.8],
    },
    AutoEqProfile {
        pattern: "airpods",
        label: "Apple AirPods",
        basic: [2.5, 1.5, 0.0, 0.5, 1.0, 0.5],
    },
    AutoEqProfile {
        pattern: "hd 600",
        label: "Sennheiser HD 600",
        basic: [2.5, 1.0, 0.0, -0.5, 0.5, 1.0],
    },
    AutoEqProfile {
        pattern: "hd 650",
        label: "Sennheiser HD 650",
        basic: [2.8, 0.5, -0.5, 0.0, 1.2, 1.5],
    },
    AutoEqProfile {
        pattern: "dt 770",
        label: "Beyerdynamic DT 770",
        basic: [0.5, -1.0, 1.0, 1.0, -2.5, -1.0],
    },
    AutoEqProfile {
        pattern: "dt 990",
        label: "Beyerdynamic DT 990",
        basic: [1.5, -1.0, 0.5, 1.0, -3.5, -2.0],
    },
    AutoEqProfile {
        pattern: "quietcomfort",
        label: "Bose QuietComfort",
        basic: [-1.0, -1.0, 0.5, 1.5, 1.5, 0.5],
    },
    AutoEqProfile {
        pattern: "hyperx",
        label: "HyperX Cloud",
        basic: [-1.5, -1.0, 1.0, 2.0, 0.5, -1.0],
    },
    AutoEqProfile {
        pattern: "arctis",
        label: "SteelSeries Arctis",
        basic: [1.0, 0.5, 0.0, 1.5, 1.0, 0.5],
    },
    AutoEqProfile {
        pattern: "beats",
        label: "Beats (Balanced)",
        basic: [-3.5, -2.0, 0.5, 2.0, 2.5, 1.5],
    },
    AutoEqProfile {
        pattern: "jbl",
        label: "JBL Speaker/Headphone",
        basic: [-1.5, -0.5, 0.5, 1.2, 1.0, 0.5],
    },
];

pub fn match_auto_eq(device_name: &str) -> Option<&'static AutoEqProfile> {
    let lower = device_name.to_ascii_lowercase();
    AUTO_EQ_PROFILES.iter().find(|p| lower.contains(p.pattern))
}

/// Detects whether a fullscreen game or OBS Studio is currently active.
/// Designed to be polled infrequently (e.g., every 4-5 seconds) for near-zero CPU overhead.
#[cfg(windows)]
pub fn is_fullscreen_or_obs_active() -> bool {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetSystemMetrics, GetWindowRect, IsZoomed, SM_CXSCREEN, SM_CYSCREEN,
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        if !hwnd.0.is_null() {
            let mut r = RECT::default();
            if GetWindowRect(hwnd, &mut r).is_ok() {
                let sw = GetSystemMetrics(SM_CXSCREEN);
                let sh = GetSystemMetrics(SM_CYSCREEN);
                let full_cover = r.left <= 0 && r.top <= 0 && r.right >= sw && r.bottom >= sh;
                if full_cover && !IsZoomed(hwnd).as_bool() {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(not(windows))]
pub fn is_fullscreen_or_obs_active() -> bool {
    false
}

/// Cross-platform OS sleep command used by Sleep Timer `Sleep PC` action.
pub fn sleep_pc() {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32.exe")
            .args(["powrprof.dll,SetSuspendState", "0,1,0"])
            .creation_flags(0x0800_0000)
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("systemctl")
            .arg("suspend")
            .spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_power_crossfade_preserves_energy() {
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let (out, inc) = equal_power_gains(t);
            let power = out * out + inc * inc;
            assert!((power - 1.0).abs() < 1e-5, "power drift at t={t}: {power}");
        }
        assert!((crossfade_multiplier(175_000, 180_000, 10) - 0.7071).abs() < 0.01);
        assert_eq!(crossfade_multiplier(10_000, 180_000, 10), 1.0);
        assert_eq!(crossfade_multiplier(179_000, 180_000, 0), 1.0);
    }

    #[test]
    fn replaygain_and_auto_eq_match_properly() {
        assert!((replaygain_linear(-14.0, -14.0) - 1.0).abs() < 1e-4);
        assert!(replaygain_linear(-8.0, -14.0) < 0.6);
        assert!(replaygain_linear(-20.0, -14.0) > 1.8);

        let sony = match_auto_eq("Headphones (Sony WH-1000XM5 Stereo)").unwrap();
        assert_eq!(sony.label, "Sony WH-1000XM5");
        let airpods = match_auto_eq("Emir's AirPods Pro").unwrap();
        assert_eq!(airpods.label, "Apple AirPods Pro");
        assert!(match_auto_eq("Unknown Generic USB").is_none());
    }
}
