//! Live appearance & customization engine for Rustify.
//! Ships all 30 official Aeri (ytm-rs) themes while preserving full per-control customization.
use crate::model::Extras;
use rust_glass::prelude::*;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BgMode {
    /// Animated cover-art backdrop with organic ambient drift.
    Kawarp,
    /// Static blurred album-art backdrop.
    CoverStatic,
    /// Flat dark base with an accent gradient and no album-art wallpaper.
    AccentGradient,
    /// Full-bleed crisp album cover behind a controlled contrast scrim.
    CoverFullbleed,
}

#[derive(Clone, Copy, Debug)]
pub struct ThemePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub bg_mode: BgMode,
    /// Preview & base backdrop gradient colors (top -> bottom) and scrim tint.
    pub top: u32,
    pub bottom: u32,
    pub scrim: u32,
    /// Default accent hex when Accent is set to Auto (`None` = follows album cover).
    pub accent: Option<u32>,
    /// Secondary muted ink tint (Aeri `app.text_dim`).
    pub text_dim: u32,
    /// Optional player bar solid tint + opacity.
    pub bar_color: Option<u32>,
    pub bar_alpha: f32,
    /// Solid sidebar vs translucent glass sidebar.
    pub sidebar_solid: bool,
    /// Characteristic corner radii (scaled by user's Corner roundness setting).
    pub cover_radius: f32,
    pub card_radius: f32,
    pub bar_radius: f32,
    /// Now-playing backdrop dim & horizontal gradient scrim option.
    pub np_dim: f32,
    pub scrim_across: bool,
    /// Extra blur multiplier for glass-heavy themes.
    pub blur_mul: f32,
    /// Render Now Playing artwork as a spinning circular vinyl record.
    pub vinyl_record: bool,
    /// Lyric styling tokens ported from Aeri / Better Lyrics themes.
    pub lyric_sung: Option<u32>,
    pub lyric_dim_alpha: f32,
    pub lyric_colorful: bool,
    pub lyric_line_only: bool,
    pub lyric_glow: f32,
    pub lyric_scale: f32,
    pub light: bool,
}

/// All 30 official themes from Aeri (`grapedjuice/ytm-rs` & `themes.aerimusic.app`).
pub const THEME_PRESETS: &[ThemePreset] = &[
    ThemePreset {
        id: "aeri",
        name: "Aeri",
        blurb: "Animated album-art background, cover-driven accent, glass chrome.",
        bg_mode: BgMode::Kawarp,
        top: 0x221a2d,
        bottom: 0x0c0a0e,
        scrim: 0x0c0a0e,
        accent: None,
        text_dim: 0xb2acba,
        bar_color: None,
        bar_alpha: 0.55,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 10.0,
        bar_radius: 22.0,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.38,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.25,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "classic",
        name: "Classic",
        blurb: "Plain dark with red accents and no album-art wallpaper.",
        bg_mode: BgMode::AccentGradient,
        top: 0x211018,
        bottom: 0x0c0a0e,
        scrim: 0x0c0a0e,
        accent: Some(0xff3048),
        text_dim: 0xb2acba,
        bar_color: None,
        bar_alpha: 0.55,
        sidebar_solid: false,
        cover_radius: 12.0,
        card_radius: 8.0,
        bar_radius: 18.0,
        np_dim: 0.72,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.38,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.15,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "apple-music",
        name: "Apple Music",
        blurb: "Saturated cover wash, rose-red accent, solid obsidian sidebar.",
        bg_mode: BgMode::Kawarp,
        top: 0x261016,
        bottom: 0x000000,
        scrim: 0x000000,
        accent: Some(0xfa586a),
        text_dim: 0xb0adb6,
        bar_color: Some(0x000000),
        bar_alpha: 0.78,
        sidebar_solid: true,
        cover_radius: 12.0,
        card_radius: 10.0,
        bar_radius: 16.0,
        np_dim: 0.57,
        scrim_across: false,
        blur_mul: 1.1,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.08,
        light: false,
    },
    ThemePreset {
        id: "apple-music-v3",
        name: "Apple Music Refine",
        blurb: "Horizontal scrim gradient, pill floating bar, plush 20px covers.",
        bg_mode: BgMode::Kawarp,
        top: 0x201522,
        bottom: 0x000000,
        scrim: 0x000000,
        accent: Some(0xfa586a),
        text_dim: 0xb6b2be,
        bar_color: Some(0x1e1e1e),
        bar_alpha: 0.85,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 14.0,
        bar_radius: 36.0,
        np_dim: 0.57,
        scrim_across: true,
        blur_mul: 1.15,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.10,
        light: false,
    },
    ThemePreset {
        id: "ad-nextgen",
        name: "AppleTify",
        blurb: "Apple crimson highlights over pitch-black static cover backdrop.",
        bg_mode: BgMode::CoverStatic,
        top: 0x220d13,
        bottom: 0x000000,
        scrim: 0x000000,
        accent: Some(0xfa243c),
        text_dim: 0x8c8c8c,
        bar_color: Some(0x1e1e1e),
        bar_alpha: 0.80,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 12.0,
        bar_radius: 36.0,
        np_dim: 0.48,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "burn",
        name: "Burn",
        blurb: "Full-bleed crisp cover with crimson-lit lyrics over stark white.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x33121a,
        bottom: 0x0c0709,
        scrim: 0x090607,
        accent: Some(0xffffff),
        text_dim: 0xa3a3a3,
        bar_color: None,
        bar_alpha: 0.24,
        sidebar_solid: false,
        cover_radius: 12.0,
        card_radius: 10.0,
        bar_radius: 20.0,
        np_dim: 0.34,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: Some(0xd9485f),
        lyric_dim_alpha: 0.88,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "clarity-theme",
        name: "Clarity",
        blurb: "Spotify green accent, spacious lyrics, dark floating bar.",
        bg_mode: BgMode::CoverStatic,
        top: 0x102419,
        bottom: 0x0a0d0c,
        scrim: 0x0b0e0d,
        accent: Some(0x1db954),
        text_dim: 0xb3b3b3,
        bar_color: Some(0x0e0e12),
        bar_alpha: 0.86,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 14.0,
        bar_radius: 20.0,
        np_dim: 0.60,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.15,
        lyric_scale: 1.15,
        light: false,
    },
    ThemePreset {
        id: "colorful-vocals",
        name: "Colorful Vocals",
        blurb: "Multi-color pastel vocal lines with vibrant animated glow.",
        bg_mode: BgMode::Kawarp,
        top: 0x261a38,
        bottom: 0x0d0a14,
        scrim: 0x0b0812,
        accent: None,
        text_dim: 0xc2b8d6,
        bar_color: None,
        bar_alpha: 0.45,
        sidebar_solid: false,
        cover_radius: 16.0,
        card_radius: 12.0,
        bar_radius: 24.0,
        np_dim: 0.42,
        scrim_across: false,
        blur_mul: 1.15,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.46,
        lyric_colorful: true,
        lyric_line_only: false,
        lyric_glow: 0.80,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "darky",
        name: "Darky",
        blurb: "Deep black glass canvas with rose highlights and airy bar.",
        bg_mode: BgMode::Kawarp,
        top: 0x161216,
        bottom: 0x000000,
        scrim: 0x000000,
        accent: Some(0xfa586a),
        text_dim: 0x9e9aa6,
        bar_color: Some(0x141414),
        bar_alpha: 0.24,
        sidebar_solid: false,
        cover_radius: 12.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        np_dim: 0.64,
        scrim_across: false,
        blur_mul: 1.05,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "dynamic-background",
        name: "Dynamic Background",
        blurb: "Vivid cover-driven backdrop, glowing active lines, 20px cards.",
        bg_mode: BgMode::Kawarp,
        top: 0x1d2538,
        bottom: 0x0a0d14,
        scrim: 0x090b12,
        accent: Some(0xffffff),
        text_dim: 0xb3b3b3,
        bar_color: None,
        bar_alpha: 0.20,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 20.0,
        bar_radius: 26.0,
        np_dim: 0.50,
        scrim_across: false,
        blur_mul: 1.2,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.90,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "eblp",
        name: "Even Better Lyrics Plus",
        blurb: "Lively animated cover wash with soft rounded 20px artwork.",
        bg_mode: BgMode::Kawarp,
        top: 0x1c1a2e,
        bottom: 0x0a0a10,
        scrim: 0x0a0a10,
        accent: None,
        text_dim: 0xb4b2c4,
        bar_color: None,
        bar_alpha: 0.48,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 14.0,
        bar_radius: 24.0,
        np_dim: 0.52,
        scrim_across: false,
        blur_mul: 1.1,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "expressive",
        name: "Expressive",
        blurb: "Punchy contrast over deep jet-black bar and crisp covers.",
        bg_mode: BgMode::CoverStatic,
        top: 0x201520,
        bottom: 0x050507,
        scrim: 0x040406,
        accent: None,
        text_dim: 0xb0abb8,
        bar_color: Some(0x000000),
        bar_alpha: 0.82,
        sidebar_solid: false,
        cover_radius: 12.0,
        card_radius: 10.0,
        bar_radius: 16.0,
        np_dim: 0.58,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.30,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "fluent",
        name: "Fluent",
        blurb: "Windows 11 Mica-inspired slate grey with crisp 8px Fluent geometry.",
        bg_mode: BgMode::Kawarp,
        top: 0x2b2d30,
        bottom: 0x1c1c1e,
        scrim: 0x202020,
        accent: Some(0x60cdff),
        text_dim: 0xc5c5c5,
        bar_color: Some(0x202020),
        bar_alpha: 0.72,
        sidebar_solid: false,
        cover_radius: 8.0,
        card_radius: 8.0,
        bar_radius: 10.0,
        np_dim: 0.64,
        scrim_across: false,
        blur_mul: 1.25,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.35,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.15,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "glassy-blur",
        name: "Glassy Blur",
        blurb: "Extra-thick frosted glass chrome, ultra-translucent dark bar.",
        bg_mode: BgMode::Kawarp,
        top: 0x1d232a,
        bottom: 0x0d1014,
        scrim: 0x101215,
        accent: Some(0xffffff),
        text_dim: 0xb3b3b3,
        bar_color: Some(0x141414),
        bar_alpha: 0.22,
        sidebar_solid: false,
        cover_radius: 16.0,
        card_radius: 20.0,
        bar_radius: 26.0,
        np_dim: 0.57,
        scrim_across: false,
        blur_mul: 1.45,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.02,
        light: false,
    },
    ThemePreset {
        id: "lucid",
        name: "Lucid",
        blurb: "Clear luminous glass surfaces over bright animated cover tones.",
        bg_mode: BgMode::Kawarp,
        top: 0x1a2630,
        bottom: 0x0a0f14,
        scrim: 0x0b0f14,
        accent: Some(0xffffff),
        text_dim: 0xb8c2cc,
        bar_color: Some(0x141414),
        bar_alpha: 0.22,
        sidebar_solid: false,
        cover_radius: 16.0,
        card_radius: 12.0,
        bar_radius: 24.0,
        np_dim: 0.50,
        scrim_across: false,
        blur_mul: 1.30,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.15,
        lyric_scale: 1.02,
        light: false,
    },
    ThemePreset {
        id: "lyric-glow",
        name: "Lyric Glow",
        blurb: "Ice-cyan accent on obsidian zinc with luminous glowing lyrics.",
        bg_mode: BgMode::Kawarp,
        top: 0x10222c,
        bottom: 0x09090b,
        scrim: 0x09090b,
        accent: Some(0x67d9ff),
        text_dim: 0xa8a8a8,
        bar_color: Some(0x0c0c0e),
        bar_alpha: 0.78,
        sidebar_solid: false,
        cover_radius: 18.0,
        card_radius: 14.0,
        bar_radius: 22.0,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.1,
        vinyl_record: false,
        lyric_sung: Some(0x67d9ff),
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.85,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "material3",
        name: "Material 3",
        blurb: "Warm tonal cocoa-dark canvas, peach accent, 20px Material cards.",
        bg_mode: BgMode::CoverStatic,
        top: 0x2c1c1a,
        bottom: 0x1a1110,
        scrim: 0x1a1110,
        accent: Some(0xffb4a9),
        text_dim: 0xd8c2bf,
        bar_color: Some(0x231918),
        bar_alpha: 0.84,
        sidebar_solid: false,
        cover_radius: 18.0,
        card_radius: 20.0,
        bar_radius: 28.0,
        np_dim: 0.68,
        scrim_across: false,
        blur_mul: 0.85,
        vinyl_record: false,
        lyric_sung: Some(0xffdad5),
        lyric_dim_alpha: 0.24,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.10,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "minimal",
        name: "Minimal",
        blurb: "Full-bleed artwork with distraction-free line-by-line lyrics.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x18181b,
        bottom: 0x09090b,
        scrim: 0x09090b,
        accent: Some(0xffffff),
        text_dim: 0xa3a3a3,
        bar_color: None,
        bar_alpha: 0.22,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 8.0,
        bar_radius: 18.0,
        np_dim: 0.40,
        scrim_across: false,
        blur_mul: 0.85,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.45,
        lyric_colorful: false,
        lyric_line_only: true,
        lyric_glow: 0.0,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "minimalism-music",
        name: "Minimalism Music",
        blurb: "Clean restrained static backdrop, sharp 10px covers, zero glow.",
        bg_mode: BgMode::CoverStatic,
        top: 0x17181c,
        bottom: 0x0b0b0e,
        scrim: 0x0b0b0e,
        accent: None,
        text_dim: 0xa8a8b2,
        bar_color: None,
        bar_alpha: 0.44,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 10.0,
        bar_radius: 16.0,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 0.98,
        light: false,
    },
    ThemePreset {
        id: "modern-player",
        name: "ModernPlayer",
        blurb: "Deep moody contrast with plush 24px rounded covers and cards.",
        bg_mode: BgMode::CoverStatic,
        top: 0x191b28,
        bottom: 0x090a10,
        scrim: 0x08090e,
        accent: None,
        text_dim: 0xb0b4c4,
        bar_color: None,
        bar_alpha: 0.58,
        sidebar_solid: false,
        cover_radius: 24.0,
        card_radius: 24.0,
        bar_radius: 28.0,
        np_dim: 0.68,
        scrim_across: false,
        blur_mul: 1.05,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.02,
        light: false,
    },
    ThemePreset {
        id: "opacity-based-karaoke",
        name: "Opacity Based Karaoke",
        blurb: "Full-bleed cover stage with pure opacity-driven word karaoke.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x1c1c22,
        bottom: 0x09090d,
        scrim: 0x09090d,
        accent: Some(0xffffff),
        text_dim: 0xa3a3a3,
        bar_color: None,
        bar_alpha: 0.24,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        np_dim: 0.36,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.24,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "recover-theme",
        name: "reCover",
        blurb: "Cover-first listening view with crisp 10px corners and dark scrim.",
        bg_mode: BgMode::CoverStatic,
        top: 0x1e1b24,
        bottom: 0x0a090e,
        scrim: 0x0a090e,
        accent: None,
        text_dim: 0xb4b0be,
        bar_color: None,
        bar_alpha: 0.50,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 10.0,
        bar_radius: 18.0,
        np_dim: 0.52,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.18,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "spicy-for-ytm",
        name: "Spicy for YouTube Music",
        blurb: "High-saturation dynamic artwork, soft glowing lyrics, glass bar.",
        bg_mode: BgMode::Kawarp,
        top: 0x2c1828,
        bottom: 0x0c080e,
        scrim: 0x0c080e,
        accent: Some(0xffffff),
        text_dim: 0xc2b8c6,
        bar_color: None,
        bar_alpha: 0.35,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 10.0,
        bar_radius: 22.0,
        np_dim: 0.48,
        scrim_across: false,
        blur_mul: 1.2,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.50,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.45,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "spinning-record",
        name: "Spinning Record",
        blurb: "Circular vinyl record artwork with spindle & grooves on Now Playing.",
        bg_mode: BgMode::CoverStatic,
        top: 0x221b18,
        bottom: 0x0b0908,
        scrim: 0x0b0908,
        accent: None,
        text_dim: 0xb8b0aa,
        bar_color: None,
        bar_alpha: 0.50,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 12.0,
        bar_radius: 22.0,
        np_dim: 0.58,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: true,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.15,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "spotifont",
        name: "Spotifont",
        blurb: "Signature Spotify dark charcoal, crisp 7.5px covers, emerald accent.",
        bg_mode: BgMode::CoverStatic,
        top: 0x16241a,
        bottom: 0x121212,
        scrim: 0x121212,
        accent: Some(0x1ed760),
        text_dim: 0xb3b3b3,
        bar_color: Some(0x121212),
        bar_alpha: 0.86,
        sidebar_solid: true,
        cover_radius: 7.5,
        card_radius: 8.0,
        bar_radius: 12.0,
        np_dim: 0.64,
        scrim_across: false,
        blur_mul: 0.85,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.12,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "spotlight",
        name: "Spotlight",
        blurb: "Deeply dimmed surrounding lines putting full spotlight on the active lyric.",
        bg_mode: BgMode::CoverStatic,
        top: 0x181722,
        bottom: 0x07070b,
        scrim: 0x07070b,
        accent: None,
        text_dim: 0x9e9cae,
        bar_color: None,
        bar_alpha: 0.52,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        np_dim: 0.66,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.18,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.55,
        lyric_scale: 1.05,
        light: false,
    },
    ThemePreset {
        id: "sustain",
        name: "Sustain",
        blurb: "Vibrant cover motion, soft 20px cards and airy translucent bar.",
        bg_mode: BgMode::Kawarp,
        top: 0x1d1c2e,
        bottom: 0x0b0b12,
        scrim: 0x0b0b12,
        accent: None,
        text_dim: 0xb6b6c6,
        bar_color: Some(0x141414),
        bar_alpha: 0.22,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 20.0,
        bar_radius: 26.0,
        np_dim: 0.50,
        scrim_across: false,
        blur_mul: 1.2,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.32,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "thejosueps-equal-tweaks-id",
        name: "EqualTweaks",
        blurb: "Ultra-round 25px covers with balanced 50% translucent glass panels.",
        bg_mode: BgMode::CoverStatic,
        top: 0x1c202a,
        bottom: 0x0c0e14,
        scrim: 0x0c0e14,
        accent: None,
        text_dim: 0xb2b6c2,
        bar_color: None,
        bar_alpha: 0.50,
        sidebar_solid: false,
        cover_radius: 25.0,
        card_radius: 15.0,
        bar_radius: 26.0,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.15,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.05,
        light: false,
    },
    ThemePreset {
        id: "wolfthee-theme-bytm",
        name: "Better-YTM",
        blurb: "Sharp 6px architectural chrome, solid obsidian sidebar, vivid backdrop.",
        bg_mode: BgMode::Kawarp,
        top: 0x16161a,
        bottom: 0x050505,
        scrim: 0x050505,
        accent: Some(0xffffff),
        text_dim: 0xbcbcbc,
        bar_color: Some(0x050505),
        bar_alpha: 0.78,
        sidebar_solid: true,
        cover_radius: 6.0,
        card_radius: 6.0,
        bar_radius: 6.0,
        np_dim: 0.44,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.42,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.15,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "youtube-tv-theme",
        name: "YouTube TV",
        blurb: "Lean-back cinema layout with oversized bold lyrics and clean bar.",
        bg_mode: BgMode::CoverStatic,
        top: 0x1e1116,
        bottom: 0x09090b,
        scrim: 0x09090b,
        accent: Some(0xff3048),
        text_dim: 0xb6b2ba,
        bar_color: None,
        bar_alpha: 0.18,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 14.0,
        bar_radius: 20.0,
        np_dim: 0.54,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.30,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.24,
        light: false,
    },
];

/// 10 rotating pastel vocal colors from Aeri's Colorful Vocals theme.
pub const COLORFUL_VOCAL_PALETTE: &[u32] = &[
    0xf0f0f0, 0x99ccff, 0xff99cc, 0xcc99ff, 0xffcc99,
    0x99ffcc, 0xccffcc, 0xccff99, 0xffccff, 0xffffcc,
];

#[derive(Clone, Copy, Debug)]
pub struct AccentPreset {
    pub name: &'static str,
    /// `None` = Auto (follows the active Aeri theme's accent / dynamic cover color).
    pub hex: Option<u32>,
}

pub const ACCENT_PRESETS: &[AccentPreset] = &[
    AccentPreset { name: "Auto", hex: None },
    AccentPreset { name: "Lavender", hex: Some(0xc0adff) },
    AccentPreset { name: "Coral Rose", hex: Some(0xff6b9d) },
    AccentPreset { name: "Emerald", hex: Some(0x3ddc97) },
    AccentPreset { name: "Sky Blue", hex: Some(0x58b8ff) },
    AccentPreset { name: "Sunset Amber", hex: Some(0xffb35c) },
    AccentPreset { name: "Crimson", hex: Some(0xff5964) },
    AccentPreset { name: "Mint", hex: Some(0x64f4d4) },
    AccentPreset { name: "Pearl", hex: Some(0xf4f2ff) },
];

#[derive(Clone, Copy, Debug)]
pub struct LiveStyle {
    pub bg_mode: BgMode,
    pub accent: Color,
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub scrim: Color,
    pub text_dim: Color,
    pub bar_color: Option<Color>,
    pub bar_alpha: f32,
    pub sidebar_solid: bool,
    pub cover_radius: f32,
    pub card_radius: f32,
    pub bar_radius: f32,
    pub scrim_across: bool,
    pub vinyl_record: bool,
    pub lyric_sung: Option<Color>,
    pub lyric_dim_alpha: f32,
    pub lyric_colorful: bool,
    pub lyric_line_only: bool,
    pub lyric_glow: f32,
    pub lyric_scale: f32,
    pub light: bool,
    pub surface_style: u8,   // 0 Glass, 1 Frosted, 2 Flat, 3 High Contrast
    pub corner_scale: f32,   // 0.45 Sharp, 1.0 Balanced, 1.35 Round
    pub glow_intensity: f32, // 0.0..=1.0
    pub wallpaper_dim: f32,  // 0.20..=0.92
    pub window_style: u8,    // 0 macOS Right, 1 macOS Left, 2 Windows Right
    pub show_titlebar_name: bool,
    pub sidebar_right: bool,
    pub player_style: u8,    // 0 Floating, 1 Docked, 2 Compact
}

impl Default for LiveStyle {
    fn default() -> Self {
        Self {
            bg_mode: BgMode::Kawarp,
            accent: Color::hex(0xc0adff),
            bg_top: Color::hex(0x221a2d),
            bg_bottom: Color::hex(0x0c0a0e),
            scrim: Color::hex(0x0c0a0e),
            text_dim: Color::hex(0xb2acba),
            bar_color: None,
            bar_alpha: 0.55,
            sidebar_solid: false,
            cover_radius: 14.0,
            card_radius: 10.0,
            bar_radius: 22.0,
            scrim_across: false,
            vinyl_record: false,
            lyric_sung: None,
            lyric_dim_alpha: 0.38,
            lyric_colorful: false,
            lyric_line_only: false,
            lyric_glow: 0.25,
            lyric_scale: 1.0,
            light: false,
            surface_style: 0,
            corner_scale: 1.0,
            glow_intensity: 0.46,
            wallpaper_dim: 0.62,
            window_style: 0,
            show_titlebar_name: true,
            sidebar_right: false,
            player_style: 0,
        }
    }
}

thread_local! {
    static LIVE: Cell<LiveStyle> = Cell::new(LiveStyle::default());
}

pub fn live() -> LiveStyle {
    LIVE.with(Cell::get)
}

pub fn accent() -> Color {
    live().accent
}

pub fn text_primary() -> Color {
    if live().light {
        Color::hex(0x161229)
    } else {
        Color::hex(0xfaf9ff)
    }
}

pub fn text_muted() -> Color {
    let s = live();
    if s.light {
        Color::hex(0x4b4668)
    } else {
        s.text_dim
    }
}

pub fn text_faint() -> Color {
    let s = live();
    if s.light {
        Color::hex(0x6b6588)
    } else {
        s.text_dim.lerp(s.bg_bottom, 0.24)
    }
}

pub fn corner(base: f32) -> f32 {
    (base * live().corner_scale).clamp(4.0, 42.0)
}

pub fn cover_corner(width: f32) -> f32 {
    let s = live();
    let scaled = (s.cover_radius * s.corner_scale).clamp(3.0, 42.0);
    scaled.min(width * 0.24)
}

pub fn color_from_u32(hex: u32) -> Color {
    Color::hex(hex & 0x00ff_ffff)
}

pub fn color_to_u32(c: Color) -> u32 {
    c.to_hex() & 0x00ff_ffff
}

fn is_light_rgb(hex: u32) -> bool {
    let r = ((hex >> 16) & 0xff) as f32;
    let g = ((hex >> 8) & 0xff) as f32;
    let b = (hex & 0xff) as f32;
    (0.299 * r + 0.587 * g + 0.114 * b) > 165.0
}

fn lift_cover_accent(hex: u32) -> Color {
    let (h, s, v) = Color::hex(hex).to_hsv();
    Color::from_hsv(h, s.clamp(0.42, 0.88), v.max(0.84))
}

pub fn active_preset(extra: &Extras) -> Option<&'static ThemePreset> {
    THEME_PRESETS.get(extra.theme_preset as usize)
}

#[cfg(test)]
pub fn compute(extra: &Extras) -> LiveStyle {
    compute_with_cover(extra, None)
}

pub fn compute_with_cover(extra: &Extras, cover_color: Option<u32>) -> LiveStyle {
    let preset = active_preset(extra);

    let (top, bottom, scrim, light) = match preset {
        Some(p) => (p.top, p.bottom, p.scrim, p.light),
        None => {
            let l = is_light_rgb(extra.custom_bg_top) && is_light_rgb(extra.custom_bg_bottom);
            (extra.custom_bg_top, extra.custom_bg_bottom, extra.custom_bg_bottom, l)
        }
    };

    let accent = if extra.accent_preset as usize >= ACCENT_PRESETS.len() {
        color_from_u32(extra.custom_accent)
    } else if let Some(hex) = ACCENT_PRESETS[extra.accent_preset as usize].hex {
        color_from_u32(hex)
    } else if let Some(p) = preset {
        match p.accent {
            Some(hex) => color_from_u32(hex),
            None => cover_color
                .map(lift_cover_accent)
                .unwrap_or_else(|| Color::hex(0xc0adff)),
        }
    } else {
        cover_color
            .map(lift_cover_accent)
            .unwrap_or_else(|| color_from_u32(extra.custom_accent))
    };

    let corner_scale = match extra.corner_style {
        0 => 0.45,
        2 => 1.35,
        _ => 1.0,
    };

    let p = preset.unwrap_or(&THEME_PRESETS[0]);
    // Combine the theme's character with the user's wallpaper_dim slider (default 0.62 -> neutral)
    let dim_delta = extra.wallpaper_dim.clamp(0.20, 0.92) - 0.62;
    let effective_dim = (p.np_dim + dim_delta).clamp(0.18, 0.94);

    LiveStyle {
        bg_mode: if preset.is_some() { p.bg_mode } else { BgMode::Kawarp },
        accent,
        bg_top: color_from_u32(top),
        bg_bottom: color_from_u32(bottom),
        scrim: color_from_u32(scrim),
        text_dim: color_from_u32(p.text_dim),
        bar_color: p.bar_color.map(color_from_u32),
        bar_alpha: p.bar_alpha,
        sidebar_solid: p.sidebar_solid,
        cover_radius: p.cover_radius,
        card_radius: p.card_radius,
        bar_radius: p.bar_radius,
        scrim_across: p.scrim_across,
        vinyl_record: p.vinyl_record,
        lyric_sung: p.lyric_sung.map(color_from_u32),
        lyric_dim_alpha: p.lyric_dim_alpha,
        lyric_colorful: p.lyric_colorful,
        lyric_line_only: p.lyric_line_only,
        lyric_glow: p.lyric_glow,
        lyric_scale: p.lyric_scale,
        light,
        surface_style: extra.surface_style.min(3),
        corner_scale,
        glow_intensity: extra.glow_intensity.clamp(0.0, 1.0),
        wallpaper_dim: effective_dim,
        window_style: extra.window_style.min(2),
        show_titlebar_name: extra.show_titlebar_name,
        sidebar_right: extra.sidebar_side == 1,
        player_style: extra.player_style.min(2),
    }
}

pub fn sync(extra: &Extras, market: &str, cover_color: Option<u32>, ctx: &mut Context) {
    crate::i18n::resolve_and_apply(&extra.lang, market);
    let style = compute_with_cover(extra, cover_color);
    LIVE.with(|cell| cell.set(style));
    crate::chrome::set_window_style(style.window_style);

    ctx.theme.dark = !style.light;
    ctx.theme.accent = style.accent;
    ctx.theme.reduce_motion = extra.reduce;
    ctx.theme.body_size = match extra.font_scale {
        0 => 13.5,
        2 => 16.5,
        _ => 15.0,
    };
    let theme_blur_mul = active_preset(extra).map(|p| p.blur_mul).unwrap_or(1.0);
    let blur = (extra.blur_strength.clamp(0.0, 1.5) * theme_blur_mul).clamp(0.0, 2.0);
    let opacity = extra.glass_opacity.clamp(0.04, 0.70);
    match style.surface_style {
        // Liquid Glass
        0 => {
            ctx.theme.glass_tint = opacity;
            ctx.theme.thick.blur = 32.0 * blur;
            ctx.theme.regular.blur = 24.0 * blur;
            ctx.theme.reduce_transparency = false;
            ctx.theme.increase_contrast = false;
        }
        // Frosted
        1 => {
            ctx.theme.glass_tint = (opacity + 0.18).min(0.82);
            ctx.theme.thick.blur = 42.0 * blur.max(0.4);
            ctx.theme.regular.blur = 32.0 * blur.max(0.4);
            ctx.theme.reduce_transparency = false;
            ctx.theme.increase_contrast = false;
        }
        // Minimal Flat
        2 => {
            ctx.theme.glass_tint = (opacity + 0.35).min(0.92);
            ctx.theme.thick.blur = 0.0;
            ctx.theme.regular.blur = 0.0;
            ctx.theme.reduce_transparency = true;
            ctx.theme.increase_contrast = false;
        }
        // High Contrast
        _ => {
            ctx.theme.glass_tint = (opacity + 0.45).min(0.96);
            ctx.theme.thick.blur = 10.0 * blur;
            ctx.theme.regular.blur = 8.0 * blur;
            ctx.theme.reduce_transparency = true;
            ctx.theme.increase_contrast = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aeri_presets_count_and_behavior() {
        assert_eq!(THEME_PRESETS.len(), 30);
        assert_eq!(THEME_PRESETS[0].id, "aeri");
        assert_eq!(THEME_PRESETS[1].id, "classic");

        let mut e = Extras::default();
        let aeri = compute_with_cover(&e, Some(0x22c55e));
        assert_eq!(aeri.bg_mode, BgMode::Kawarp);
        assert!(!aeri.light);

        // Classic uses AccentGradient and #ff3048 red when accent is Auto (0)
        e.theme_preset = 1;
        let classic = compute_with_cover(&e, Some(0x22c55e));
        assert_eq!(classic.bg_mode, BgMode::AccentGradient);
        assert_eq!(color_to_u32(classic.accent), 0xff3048);

        // Spinning Record sets vinyl_record
        let sr_idx = THEME_PRESETS.iter().position(|p| p.id == "spinning-record").unwrap();
        e.theme_preset = sr_idx as u8;
        assert!(compute(&e).vinyl_record);

        // Burn sets fullbleed + crimson sung lyrics
        let burn_idx = THEME_PRESETS.iter().position(|p| p.id == "burn").unwrap();
        e.theme_preset = burn_idx as u8;
        let burn = compute(&e);
        assert_eq!(burn.bg_mode, BgMode::CoverFullbleed);
        assert_eq!(burn.lyric_sung.map(color_to_u32), Some(0xd9485f));

        // Custom theme + custom accent override cleanly
        e.theme_preset = THEME_PRESETS.len() as u8;
        e.custom_bg_top = 0xf4f6fc;
        e.custom_bg_bottom = 0xe4e9f5;
        assert!(compute(&e).light);

        e.accent_preset = ACCENT_PRESETS.len() as u8;
        e.custom_accent = 0xff3366;
        assert_eq!(color_to_u32(compute(&e).accent), 0xff3366);
    }
}
