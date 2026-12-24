//! Live appearance & customization engine for Spotirs.
//! Ships 36 original Spotirs themes tailored for glass/surface/stage UI,
//! while preserving full per-control customization.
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
    pub tag: &'static str,
    pub blurb: &'static str,
    pub bg_mode: BgMode,
    /// Backdrop gradient colors (top -> bottom) and scrim tint.
    pub top: u32,
    pub bottom: u32,
    pub scrim: u32,
    /// Card / row / control surface tint + border tint so every theme has its own tactile identity.
    pub surface_tint: u32,
    pub surface_alpha: f32,
    pub border_tint: u32,
    pub border_alpha: f32,
    /// Default accent hex when Accent is set to Auto (`None` = follows album cover).
    pub accent: Option<u32>,
    /// Secondary muted ink tint (Aeri `app.text_dim`).
    pub text_dim: u32,
    /// Player bar tint + opacity.
    pub bar_color: Option<u32>,
    pub bar_alpha: f32,
    /// Sidebar fill tint + opacity (solid opaque or tinted glass).
    pub sidebar_tint: u32,
    pub sidebar_alpha: f32,
    pub sidebar_solid: bool,
    /// Characteristic corner radii (scaled by user's Corner roundness setting).
    pub cover_radius: f32,
    pub card_radius: f32,
    pub bar_radius: f32,
    /// Pill corner style (`None` = full capsule, `Some(r)` = rounded architectural button like Fluent/Better-YTM).
    pub pill_radius: Option<f32>,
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

/// 36 original Spotirs themes deeply tuned for glass cards, sidebar, player bar, lyrics, and stage.
pub const THEME_PRESETS: &[ThemePreset] = &[
    ThemePreset {
        id: "aeri",
        name: "Velvet Haze",
        tag: "Kawarp",
        blurb: "Animated album-art background, cover-driven accent, refined lavender glass.",
        bg_mode: BgMode::Kawarp,
        top: 0x241a34,
        bottom: 0x0c0a0e,
        scrim: 0x0c0a0e,
        surface_tint: 0x2a2238,
        surface_alpha: 0.34,
        border_tint: 0xd8ccff,
        border_alpha: 0.14,
        accent: None,
        text_dim: 0xb2acba,
        bar_color: Some(0x161220),
        bar_alpha: 0.55,
        sidebar_tint: 0x161220,
        sidebar_alpha: 0.36,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 14.0,
        bar_radius: 24.0,
        pill_radius: None,
        np_dim: 0.54,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.38,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.28,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "classic",
        name: "Crimson Flat",
        tag: "Flat",
        blurb: "Clean dark obsidian with crimson accents and zero album-art clutter.",
        bg_mode: BgMode::AccentGradient,
        top: 0x261018,
        bottom: 0x0b090d,
        scrim: 0x0b090d,
        surface_tint: 0x1c1519,
        surface_alpha: 0.62,
        border_tint: 0xff6b7f,
        border_alpha: 0.16,
        accent: Some(0xff3048),
        text_dim: 0xb2acba,
        bar_color: Some(0x140e12),
        bar_alpha: 0.78,
        sidebar_tint: 0x130e12,
        sidebar_alpha: 0.65,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 10.0,
        bar_radius: 18.0,
        pill_radius: Some(12.0),
        np_dim: 0.72,
        scrim_across: false,
        blur_mul: 0.85,
        vinyl_record: false,
        lyric_sung: Some(0xff6b7f),
        lyric_dim_alpha: 0.38,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.18,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "apple-music",
        name: "Cupertino Dark",
        tag: "Solid",
        blurb: "Rich cover wash, Apple rose-red accent, solid jet-black sidebar & bar.",
        bg_mode: BgMode::Kawarp,
        top: 0x2b0f18,
        bottom: 0x000000,
        scrim: 0x000000,
        surface_tint: 0x1a1518,
        surface_alpha: 0.68,
        border_tint: 0xffffff,
        border_alpha: 0.11,
        accent: Some(0xfa586a),
        text_dim: 0xb0adb6,
        bar_color: Some(0x0a0a0c),
        bar_alpha: 0.86,
        sidebar_tint: 0x09090b,
        sidebar_alpha: 0.88,
        sidebar_solid: true,
        cover_radius: 12.0,
        card_radius: 12.0,
        bar_radius: 18.0,
        pill_radius: None,
        np_dim: 0.56,
        scrim_across: false,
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
        id: "apple-music-v3",
        name: "Cupertino Glass",
        tag: "Glass",
        blurb: "Horizontal scrim gradient, floating capsule bar, plush 20px covers.",
        bg_mode: BgMode::Kawarp,
        top: 0x221424,
        bottom: 0x040406,
        scrim: 0x040406,
        surface_tint: 0x241d26,
        surface_alpha: 0.42,
        border_tint: 0xffd2da,
        border_alpha: 0.16,
        accent: Some(0xfa586a),
        text_dim: 0xb8b3c0,
        bar_color: Some(0x1e1e22),
        bar_alpha: 0.82,
        sidebar_tint: 0x18151d,
        sidebar_alpha: 0.48,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 18.0,
        bar_radius: 36.0,
        pill_radius: None,
        np_dim: 0.55,
        scrim_across: true,
        blur_mul: 1.25,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.12,
        light: false,
    },
    ThemePreset {
        id: "ad-nextgen",
        name: "Ruby Hybrid",
        tag: "Hybrid",
        blurb: "Apple crimson highlights over pitch-black static backdrop & pill bar.",
        bg_mode: BgMode::CoverStatic,
        top: 0x260b12,
        bottom: 0x000000,
        scrim: 0x000000,
        surface_tint: 0x161416,
        surface_alpha: 0.72,
        border_tint: 0xfa243c,
        border_alpha: 0.22,
        accent: Some(0xfa243c),
        text_dim: 0x949098,
        bar_color: Some(0x1b1a1d),
        bar_alpha: 0.84,
        sidebar_tint: 0x111013,
        sidebar_alpha: 0.78,
        sidebar_solid: true,
        cover_radius: 20.0,
        card_radius: 14.0,
        bar_radius: 34.0,
        pill_radius: None,
        np_dim: 0.48,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "burn",
        name: "Burn",
        tag: "Fullbleed",
        blurb: "Full-bleed crisp cover stage with crimson-lit lyrics over stark white.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x38101c,
        bottom: 0x0c0608,
        scrim: 0x0a0507,
        surface_tint: 0x1e0e13,
        surface_alpha: 0.56,
        border_tint: 0xd9485f,
        border_alpha: 0.26,
        accent: Some(0xd9485f),
        text_dim: 0xb0a4a8,
        bar_color: Some(0x12090c),
        bar_alpha: 0.42,
        sidebar_tint: 0x140a0d,
        sidebar_alpha: 0.52,
        sidebar_solid: false,
        cover_radius: 12.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        pill_radius: Some(10.0),
        np_dim: 0.34,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: Some(0xf2526b),
        lyric_dim_alpha: 0.86,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.22,
        lyric_scale: 1.08,
        light: false,
    },
    ThemePreset {
        id: "clarity-theme",
        name: "Clarity",
        tag: "Spotify",
        blurb: "Crisp Spotify emerald green, spacious bold lyrics, matte dark deck.",
        bg_mode: BgMode::CoverStatic,
        top: 0x0e281a,
        bottom: 0x090c0b,
        scrim: 0x0a0d0c,
        surface_tint: 0x131d18,
        surface_alpha: 0.62,
        border_tint: 0x1db954,
        border_alpha: 0.20,
        accent: Some(0x1db954),
        text_dim: 0xb3bcb6,
        bar_color: Some(0x0e1210),
        bar_alpha: 0.86,
        sidebar_tint: 0x0d120f,
        sidebar_alpha: 0.70,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 16.0,
        bar_radius: 20.0,
        pill_radius: None,
        np_dim: 0.58,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: Some(0x4ade80),
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.15,
        light: false,
    },
    ThemePreset {
        id: "colorful-vocals",
        name: "Colorful Vocals",
        tag: "Pastel",
        blurb: "10-color pastel vocal lines with radiant backlit aura & Kawarp drift.",
        bg_mode: BgMode::Kawarp,
        top: 0x2b1940,
        bottom: 0x0d0918,
        scrim: 0x0b0814,
        surface_tint: 0x261b38,
        surface_alpha: 0.44,
        border_tint: 0xffb8e6,
        border_alpha: 0.20,
        accent: None,
        text_dim: 0xc6bce0,
        bar_color: Some(0x191228),
        bar_alpha: 0.56,
        sidebar_tint: 0x1a132a,
        sidebar_alpha: 0.46,
        sidebar_solid: false,
        cover_radius: 16.0,
        card_radius: 16.0,
        bar_radius: 26.0,
        pill_radius: None,
        np_dim: 0.42,
        scrim_across: false,
        blur_mul: 1.2,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.48,
        lyric_colorful: true,
        lyric_line_only: false,
        lyric_glow: 0.85,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "darky",
        name: "Darky",
        tag: "AMOLED",
        blurb: "Pitch-black AMOLED glass with whisper-thin rose trim & airy bar.",
        bg_mode: BgMode::Kawarp,
        top: 0x130e13,
        bottom: 0x000000,
        scrim: 0x000000,
        surface_tint: 0x0c0b0e,
        surface_alpha: 0.72,
        border_tint: 0xffffff,
        border_alpha: 0.09,
        accent: Some(0xfa586a),
        text_dim: 0x94909e,
        bar_color: Some(0x0c0c0e),
        bar_alpha: 0.46,
        sidebar_tint: 0x060608,
        sidebar_alpha: 0.78,
        sidebar_solid: true,
        cover_radius: 12.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        pill_radius: None,
        np_dim: 0.68,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.20,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "dynamic-background",
        name: "Dynamic Background",
        tag: "Glow",
        blurb: "Vivid cover-driven backdrop, strong glowing lyrics, 20px soft cards.",
        bg_mode: BgMode::Kawarp,
        top: 0x1c2842,
        bottom: 0x080c16,
        scrim: 0x070a12,
        surface_tint: 0x1a2234,
        surface_alpha: 0.36,
        border_tint: 0xbfd8ff,
        border_alpha: 0.16,
        accent: None,
        text_dim: 0xb6c0d0,
        bar_color: Some(0x101522),
        bar_alpha: 0.38,
        sidebar_tint: 0x101522,
        sidebar_alpha: 0.34,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 20.0,
        bar_radius: 28.0,
        pill_radius: None,
        np_dim: 0.46,
        scrim_across: false,
        blur_mul: 1.25,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.92,
        lyric_scale: 1.05,
        light: false,
    },
    ThemePreset {
        id: "eblp",
        name: "Nordic Glass",
        tag: "Kawarp",
        blurb: "Energetic animated cover wash with plush 20px artwork & glass.",
        bg_mode: BgMode::Kawarp,
        top: 0x201c38,
        bottom: 0x090912,
        scrim: 0x090912,
        surface_tint: 0x201e34,
        surface_alpha: 0.42,
        border_tint: 0xd0ccff,
        border_alpha: 0.15,
        accent: None,
        text_dim: 0xb4b2c8,
        bar_color: Some(0x141322),
        bar_alpha: 0.54,
        sidebar_tint: 0x141322,
        sidebar_alpha: 0.42,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 16.0,
        bar_radius: 24.0,
        pill_radius: None,
        np_dim: 0.50,
        scrim_across: false,
        blur_mul: 1.15,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.24,
        lyric_scale: 1.04,
        light: false,
    },
    ThemePreset {
        id: "expressive",
        name: "Expressive",
        tag: "Contrast",
        blurb: "Punchy studio contrast, solid black dock, vivid active lyric pop.",
        bg_mode: BgMode::CoverStatic,
        top: 0x241628,
        bottom: 0x050507,
        scrim: 0x040406,
        surface_tint: 0x18131b,
        surface_alpha: 0.70,
        border_tint: 0xe8d8ff,
        border_alpha: 0.18,
        accent: None,
        text_dim: 0xb2adc0,
        bar_color: Some(0x040406),
        bar_alpha: 0.88,
        sidebar_tint: 0x0a090d,
        sidebar_alpha: 0.78,
        sidebar_solid: true,
        cover_radius: 12.0,
        card_radius: 12.0,
        bar_radius: 16.0,
        pill_radius: Some(12.0),
        np_dim: 0.58,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.32,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.34,
        lyric_scale: 1.08,
        light: false,
    },
    ThemePreset {
        id: "fluent",
        name: "Fluent",
        tag: "Mica",
        blurb: "Windows 11 Mica slate, crisp 8px Fluent geometry, sky-blue accent.",
        bg_mode: BgMode::Kawarp,
        top: 0x2c2f34,
        bottom: 0x1c1d20,
        scrim: 0x202024,
        surface_tint: 0x2d2e32,
        surface_alpha: 0.74,
        border_tint: 0xffffff,
        border_alpha: 0.14,
        accent: Some(0x60cdff),
        text_dim: 0xc5c7cc,
        bar_color: Some(0x232428),
        bar_alpha: 0.82,
        sidebar_tint: 0x202124,
        sidebar_alpha: 0.72,
        sidebar_solid: false,
        cover_radius: 8.0,
        card_radius: 8.0,
        bar_radius: 10.0,
        pill_radius: Some(7.0),
        np_dim: 0.64,
        scrim_across: false,
        blur_mul: 1.3,
        vinyl_record: false,
        lyric_sung: Some(0x99e0ff),
        lyric_dim_alpha: 0.35,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.16,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "glassy-blur",
        name: "Glassy Blur",
        tag: "Frosted",
        blurb: "Ultra-thick frosted glass panes, luminous rim borders, airy 20px cards.",
        bg_mode: BgMode::Kawarp,
        top: 0x1e2832,
        bottom: 0x0c1016,
        scrim: 0x0e1218,
        surface_tint: 0xdceeff,
        surface_alpha: 0.12,
        border_tint: 0xffffff,
        border_alpha: 0.24,
        accent: Some(0xffffff),
        text_dim: 0xbdc6d0,
        bar_color: Some(0x161c24),
        bar_alpha: 0.26,
        sidebar_tint: 0x161c24,
        sidebar_alpha: 0.22,
        sidebar_solid: false,
        cover_radius: 18.0,
        card_radius: 20.0,
        bar_radius: 28.0,
        pill_radius: None,
        np_dim: 0.52,
        scrim_across: false,
        blur_mul: 1.5,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.24,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.12,
        lyric_scale: 1.02,
        light: false,
    },
    ThemePreset {
        id: "lucid",
        name: "Lucid",
        tag: "Crystal",
        blurb: "Crystal-clear translucent panels with cool specular highlights.",
        bg_mode: BgMode::Kawarp,
        top: 0x172b38,
        bottom: 0x091016,
        scrim: 0x0a1016,
        surface_tint: 0xbce6ff,
        surface_alpha: 0.11,
        border_tint: 0xd8f2ff,
        border_alpha: 0.22,
        accent: Some(0x9ce3ff),
        text_dim: 0xb8cad6,
        bar_color: Some(0x101820),
        bar_alpha: 0.26,
        sidebar_tint: 0x101820,
        sidebar_alpha: 0.24,
        sidebar_solid: false,
        cover_radius: 16.0,
        card_radius: 14.0,
        bar_radius: 26.0,
        pill_radius: None,
        np_dim: 0.48,
        scrim_across: false,
        blur_mul: 1.38,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.24,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.22,
        lyric_scale: 1.02,
        light: false,
    },
    ThemePreset {
        id: "lyric-glow",
        name: "Lyric Glow",
        tag: "Cyan Glow",
        blurb: "Obsidian zinc surfaces with ice-cyan accents & luminous halo lyrics.",
        bg_mode: BgMode::Kawarp,
        top: 0x0d2633,
        bottom: 0x09090b,
        scrim: 0x09090b,
        surface_tint: 0x121920,
        surface_alpha: 0.62,
        border_tint: 0x67d9ff,
        border_alpha: 0.22,
        accent: Some(0x67d9ff),
        text_dim: 0xa6b4be,
        bar_color: Some(0x0b0e12),
        bar_alpha: 0.80,
        sidebar_tint: 0x0b0e12,
        sidebar_alpha: 0.64,
        sidebar_solid: false,
        cover_radius: 18.0,
        card_radius: 14.0,
        bar_radius: 22.0,
        pill_radius: None,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.12,
        vinyl_record: false,
        lyric_sung: Some(0x67d9ff),
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.90,
        lyric_scale: 1.05,
        light: false,
    },
    ThemePreset {
        id: "material3",
        name: "Material 3",
        tag: "Tonal",
        blurb: "Warm cocoa tonal surfaces, pastel peach accent, plush 20px M3 cards.",
        bg_mode: BgMode::CoverStatic,
        top: 0x301e1c,
        bottom: 0x1a1110,
        scrim: 0x1a1110,
        surface_tint: 0x2c1e1c,
        surface_alpha: 0.80,
        border_tint: 0xffb4a9,
        border_alpha: 0.20,
        accent: Some(0xffb4a9),
        text_dim: 0xd8c2bf,
        bar_color: Some(0x261a19),
        bar_alpha: 0.88,
        sidebar_tint: 0x221716,
        sidebar_alpha: 0.84,
        sidebar_solid: true,
        cover_radius: 18.0,
        card_radius: 20.0,
        bar_radius: 28.0,
        pill_radius: None,
        np_dim: 0.68,
        scrim_across: false,
        blur_mul: 0.8,
        vinyl_record: false,
        lyric_sung: Some(0xffdad5),
        lyric_dim_alpha: 0.28,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.12,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "minimal",
        name: "Minimal",
        tag: "Fullbleed",
        blurb: "Full-bleed artwork with distraction-free line-by-line typography.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x18181b,
        bottom: 0x09090b,
        scrim: 0x09090b,
        surface_tint: 0x16161a,
        surface_alpha: 0.48,
        border_tint: 0xffffff,
        border_alpha: 0.10,
        accent: Some(0xffffff),
        text_dim: 0xa3a3a3,
        bar_color: Some(0x101013),
        bar_alpha: 0.34,
        sidebar_tint: 0x101013,
        sidebar_alpha: 0.42,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 8.0,
        bar_radius: 16.0,
        pill_radius: Some(9.0),
        np_dim: 0.42,
        scrim_across: false,
        blur_mul: 0.85,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.44,
        lyric_colorful: false,
        lyric_line_only: true,
        lyric_glow: 0.0,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "minimalism-music",
        name: "Minimalism Music",
        tag: "Clean",
        blurb: "Restrained monochrome static backdrop, crisp 10px cards, zero glow.",
        bg_mode: BgMode::CoverStatic,
        top: 0x191a1f,
        bottom: 0x0b0b0e,
        scrim: 0x0b0b0e,
        surface_tint: 0x18191e,
        surface_alpha: 0.60,
        border_tint: 0xffffff,
        border_alpha: 0.09,
        accent: Some(0xe4e4ec),
        text_dim: 0xa4a4b0,
        bar_color: Some(0x121216),
        bar_alpha: 0.62,
        sidebar_tint: 0x121216,
        sidebar_alpha: 0.56,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 10.0,
        bar_radius: 14.0,
        pill_radius: Some(8.0),
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 0.88,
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
        tag: "Plush",
        blurb: "Deep midnight indigo cards with plush 24px rounded corners.",
        bg_mode: BgMode::CoverStatic,
        top: 0x1b1e30,
        bottom: 0x080a12,
        scrim: 0x080910,
        surface_tint: 0x1b1f32,
        surface_alpha: 0.58,
        border_tint: 0x9eb4ff,
        border_alpha: 0.18,
        accent: Some(0x8ea8ff),
        text_dim: 0xb0b8cc,
        bar_color: Some(0x121524),
        bar_alpha: 0.66,
        sidebar_tint: 0x121524,
        sidebar_alpha: 0.58,
        sidebar_solid: false,
        cover_radius: 24.0,
        card_radius: 24.0,
        bar_radius: 30.0,
        pill_radius: None,
        np_dim: 0.66,
        scrim_across: false,
        blur_mul: 1.1,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.24,
        lyric_scale: 1.02,
        light: false,
    },
    ThemePreset {
        id: "opacity-based-karaoke",
        name: "Opacity Based Karaoke",
        tag: "Karaoke",
        blurb: "Full-bleed cover with sharp opacity-driven word-by-word karaoke.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x1f1e28,
        bottom: 0x09090e,
        scrim: 0x09090e,
        surface_tint: 0x1a1a22,
        surface_alpha: 0.52,
        border_tint: 0xffffff,
        border_alpha: 0.14,
        accent: Some(0xffffff),
        text_dim: 0xa8a8b2,
        bar_color: Some(0x101016),
        bar_alpha: 0.38,
        sidebar_tint: 0x101016,
        sidebar_alpha: 0.44,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        pill_radius: None,
        np_dim: 0.36,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.22,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.0,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "recover-theme",
        name: "reCover",
        tag: "Cover",
        blurb: "Cover-first editorial view with crisp 10px corners and dark scrim.",
        bg_mode: BgMode::CoverStatic,
        top: 0x221d2a,
        bottom: 0x0a090e,
        scrim: 0x0a090e,
        surface_tint: 0x1d1a24,
        surface_alpha: 0.54,
        border_tint: 0xe2dcf2,
        border_alpha: 0.14,
        accent: None,
        text_dim: 0xb6b0c4,
        bar_color: Some(0x14121a),
        bar_alpha: 0.56,
        sidebar_tint: 0x14121a,
        sidebar_alpha: 0.48,
        sidebar_solid: false,
        cover_radius: 10.0,
        card_radius: 10.0,
        bar_radius: 18.0,
        pill_radius: Some(10.0),
        np_dim: 0.50,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "spicy-for-ytm",
        name: "Neon Pulse",
        tag: "Vibrant",
        blurb: "High-saturation dynamic artwork, warm rose-plum glass, soft glow.",
        bg_mode: BgMode::Kawarp,
        top: 0x36162c,
        bottom: 0x0c070e,
        scrim: 0x0c070e,
        surface_tint: 0x2b1726,
        surface_alpha: 0.42,
        border_tint: 0xffb3d9,
        border_alpha: 0.20,
        accent: Some(0xff77b7),
        text_dim: 0xc8b6c4,
        bar_color: Some(0x1a0e18),
        bar_alpha: 0.44,
        sidebar_tint: 0x1a0e18,
        sidebar_alpha: 0.42,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 12.0,
        bar_radius: 24.0,
        pill_radius: None,
        np_dim: 0.46,
        scrim_across: false,
        blur_mul: 1.25,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.48,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.48,
        lyric_scale: 1.05,
        light: false,
    },
    ThemePreset {
        id: "spinning-record",
        name: "Spinning Record",
        tag: "Vinyl",
        blurb: "Spinning circular vinyl platter with grooves & spindle on Now Playing.",
        bg_mode: BgMode::CoverStatic,
        top: 0x281e18,
        bottom: 0x0b0908,
        scrim: 0x0b0908,
        surface_tint: 0x211a16,
        surface_alpha: 0.62,
        border_tint: 0xf2c99b,
        border_alpha: 0.18,
        accent: Some(0xf0b26e),
        text_dim: 0xbdb3aa,
        bar_color: Some(0x17120f),
        bar_alpha: 0.68,
        sidebar_tint: 0x16110e,
        sidebar_alpha: 0.62,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 14.0,
        bar_radius: 22.0,
        pill_radius: None,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: true,
        lyric_sung: Some(0xffe1b8),
        lyric_dim_alpha: 0.24,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.18,
        lyric_scale: 1.0,
        light: false,
    },
    ThemePreset {
        id: "spotifont",
        name: "Spotifont",
        tag: "Classic SP",
        blurb: "Signature Spotify #121212 charcoal, solid black sidebar, #1ed760 green.",
        bg_mode: BgMode::CoverStatic,
        top: 0x14261a,
        bottom: 0x121212,
        scrim: 0x121212,
        surface_tint: 0x181818,
        surface_alpha: 0.86,
        border_tint: 0x2a2a2a,
        border_alpha: 0.45,
        accent: Some(0x1ed760),
        text_dim: 0xb3b3b3,
        bar_color: Some(0x000000),
        bar_alpha: 0.92,
        sidebar_tint: 0x080808,
        sidebar_alpha: 0.94,
        sidebar_solid: true,
        cover_radius: 7.5,
        card_radius: 8.0,
        bar_radius: 10.0,
        pill_radius: None,
        np_dim: 0.66,
        scrim_across: false,
        blur_mul: 0.75,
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
        tag: "Focus",
        blurb: "Deeply dimmed surrounding lines putting pure spotlight on active lyrics.",
        bg_mode: BgMode::CoverStatic,
        top: 0x191826,
        bottom: 0x06060a,
        scrim: 0x06060a,
        surface_tint: 0x14141e,
        surface_alpha: 0.64,
        border_tint: 0xd0d4ff,
        border_alpha: 0.14,
        accent: None,
        text_dim: 0x9896aa,
        bar_color: Some(0x0b0b11),
        bar_alpha: 0.66,
        sidebar_tint: 0x0b0b11,
        sidebar_alpha: 0.60,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 12.0,
        bar_radius: 20.0,
        pill_radius: None,
        np_dim: 0.68,
        scrim_across: false,
        blur_mul: 1.05,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.16,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.62,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "sustain",
        name: "Sustain",
        tag: "Kawarp",
        blurb: "Vibrant cover motion, plush 20px cards and airy translucent chrome.",
        bg_mode: BgMode::Kawarp,
        top: 0x1d1b34,
        bottom: 0x0a0a12,
        scrim: 0x0a0a12,
        surface_tint: 0x1d1c2e,
        surface_alpha: 0.38,
        border_tint: 0xc8c8ff,
        border_alpha: 0.16,
        accent: None,
        text_dim: 0xb6b6c8,
        bar_color: Some(0x14141c),
        bar_alpha: 0.32,
        sidebar_tint: 0x14141c,
        sidebar_alpha: 0.34,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 20.0,
        bar_radius: 26.0,
        pill_radius: None,
        np_dim: 0.48,
        scrim_across: false,
        blur_mul: 1.25,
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
        tag: "Round",
        blurb: "Ultra-round 25px covers with balanced 50% smoked glass panels.",
        bg_mode: BgMode::CoverStatic,
        top: 0x1c2230,
        bottom: 0x0b0e14,
        scrim: 0x0b0e14,
        surface_tint: 0x1a202c,
        surface_alpha: 0.50,
        border_tint: 0xc4d4f0,
        border_alpha: 0.18,
        accent: None,
        text_dim: 0xb2b8c6,
        bar_color: Some(0x131822),
        bar_alpha: 0.54,
        sidebar_tint: 0x131822,
        sidebar_alpha: 0.50,
        sidebar_solid: false,
        cover_radius: 25.0,
        card_radius: 18.0,
        bar_radius: 28.0,
        pill_radius: None,
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.18,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.22,
        lyric_scale: 1.05,
        light: false,
    },
    ThemePreset {
        id: "wolfthee-theme-bytm",
        name: "Deck Carbon",
        tag: "Sharp",
        blurb: "Architectural 6px corners, solid obsidian sidebar, high-contrast edge.",
        bg_mode: BgMode::Kawarp,
        top: 0x16161a,
        bottom: 0x050505,
        scrim: 0x050505,
        surface_tint: 0x101014,
        surface_alpha: 0.80,
        border_tint: 0xffffff,
        border_alpha: 0.20,
        accent: Some(0xffffff),
        text_dim: 0xbcbcbc,
        bar_color: Some(0x050505),
        bar_alpha: 0.88,
        sidebar_tint: 0x050505,
        sidebar_alpha: 0.90,
        sidebar_solid: true,
        cover_radius: 6.0,
        card_radius: 6.0,
        bar_radius: 6.0,
        pill_radius: Some(6.0),
        np_dim: 0.44,
        scrim_across: false,
        blur_mul: 0.9,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.42,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.16,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "living-room",
        name: "Living Room",
        tag: "Cinema",
        blurb: "Lean-back 10-foot cinema look with oversized bold lyrics & dark glass.",
        bg_mode: BgMode::CoverStatic,
        top: 0x241016,
        bottom: 0x09090b,
        scrim: 0x09090b,
        surface_tint: 0x181316,
        surface_alpha: 0.62,
        border_tint: 0xff5a6e,
        border_alpha: 0.16,
        accent: Some(0xff3048),
        text_dim: 0xb8b2ba,
        bar_color: Some(0x0d0b0d),
        bar_alpha: 0.40,
        sidebar_tint: 0x0d0b0d,
        sidebar_alpha: 0.56,
        sidebar_solid: false,
        cover_radius: 20.0,
        card_radius: 16.0,
        bar_radius: 22.0,
        pill_radius: None,
        np_dim: 0.54,
        scrim_across: false,
        blur_mul: 1.05,
        vinyl_record: false,
        lyric_sung: None,
        lyric_dim_alpha: 0.30,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.24,
        lyric_scale: 1.24,
        light: false,
    },
    ThemePreset {
        id: "slate-cobalt",
        name: "Slate Cobalt",
        tag: "Clean Blue",
        blurb: "Midnight navy deck, cobalt selection highlights, rounded floating player pill.",
        bg_mode: BgMode::CoverStatic,
        top: 0x162238,
        bottom: 0x0b0f17,
        scrim: 0x0b0f17,
        surface_tint: 0x152034,
        surface_alpha: 0.68,
        border_tint: 0x5aa2ff,
        border_alpha: 0.22,
        accent: Some(0x3b82f6),
        text_dim: 0x93a8c8,
        bar_color: Some(0x0f1726),
        bar_alpha: 0.84,
        sidebar_tint: 0x0d1320,
        sidebar_alpha: 0.82,
        sidebar_solid: true,
        cover_radius: 14.0,
        card_radius: 14.0,
        bar_radius: 26.0,
        pill_radius: Some(12.0),
        np_dim: 0.56,
        scrim_across: false,
        blur_mul: 1.0,
        vinyl_record: false,
        lyric_sung: Some(0x60a5fa),
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.20,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "noir-vinyl",
        name: "Noir Vinyl",
        tag: "Monochrome",
        blurb: "Stark black-and-white full-bleed backdrop with spinning circular vinyl art.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x1a1a1a,
        bottom: 0x050505,
        scrim: 0x050505,
        surface_tint: 0x141414,
        surface_alpha: 0.52,
        border_tint: 0xffffff,
        border_alpha: 0.14,
        accent: Some(0xf0f0f0),
        text_dim: 0x9c9c9c,
        bar_color: Some(0x0a0a0a),
        bar_alpha: 0.72,
        sidebar_tint: 0x0a0a0a,
        sidebar_alpha: 0.65,
        sidebar_solid: false,
        cover_radius: 999.0,
        card_radius: 12.0,
        bar_radius: 22.0,
        pill_radius: None,
        np_dim: 0.64,
        scrim_across: true,
        blur_mul: 0.7,
        vinyl_record: true,
        lyric_sung: Some(0xffffff),
        lyric_dim_alpha: 0.28,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.28,
        lyric_scale: 1.12,
        light: false,
    },
    ThemePreset {
        id: "sunset-horizon",
        name: "Sunset Horizon",
        tag: "Warm Blur",
        blurb: "Rose-amber atmospheric wash with crisp bold left-aligned stage lyrics.",
        bg_mode: BgMode::Kawarp,
        top: 0x5c3648,
        bottom: 0x241714,
        scrim: 0x1d1212,
        surface_tint: 0x3b262a,
        surface_alpha: 0.36,
        border_tint: 0xffc6a8,
        border_alpha: 0.18,
        accent: Some(0xffa07a),
        text_dim: 0xd0b4ae,
        bar_color: Some(0x201514),
        bar_alpha: 0.58,
        sidebar_tint: 0x221618,
        sidebar_alpha: 0.42,
        sidebar_solid: false,
        cover_radius: 18.0,
        card_radius: 16.0,
        bar_radius: 28.0,
        pill_radius: None,
        np_dim: 0.46,
        scrim_across: true,
        blur_mul: 1.35,
        vinyl_record: false,
        lyric_sung: Some(0xfff1e6),
        lyric_dim_alpha: 0.32,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.22,
        lyric_scale: 1.14,
        light: false,
    },
    ThemePreset {
        id: "obsidian-twin",
        name: "Obsidian Twin",
        tag: "Duo Glass",
        blurb: "Deep charcoal-violet dual-orb geometry with calm low-glare surfaces.",
        bg_mode: BgMode::AccentGradient,
        top: 0x1e1a2e,
        bottom: 0x0c0b10,
        scrim: 0x0c0b10,
        surface_tint: 0x221f30,
        surface_alpha: 0.52,
        border_tint: 0x9b87f5,
        border_alpha: 0.18,
        accent: Some(0x8b72ff),
        text_dim: 0xa6a0b8,
        bar_color: Some(0x13111c),
        bar_alpha: 0.78,
        sidebar_tint: 0x110f19,
        sidebar_alpha: 0.68,
        sidebar_solid: false,
        cover_radius: 16.0,
        card_radius: 14.0,
        bar_radius: 24.0,
        pill_radius: None,
        np_dim: 0.60,
        scrim_across: false,
        blur_mul: 1.1,
        vinyl_record: false,
        lyric_sung: Some(0xd8ccff),
        lyric_dim_alpha: 0.36,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.24,
        lyric_scale: 1.06,
        light: false,
    },
    ThemePreset {
        id: "ultraviolet",
        name: "Ultraviolet",
        tag: "Neon Mint",
        blurb: "Crimson-plum glow backdrop paired with electric mint sung lyrics.",
        bg_mode: BgMode::CoverFullbleed,
        top: 0x2a0f24,
        bottom: 0x0a040e,
        scrim: 0x0b050f,
        surface_tint: 0x1f1126,
        surface_alpha: 0.46,
        border_tint: 0x38f2a2,
        border_alpha: 0.24,
        accent: Some(0x38f2a2),
        text_dim: 0xb09ab8,
        bar_color: Some(0x14081c),
        bar_alpha: 0.74,
        sidebar_tint: 0x120718,
        sidebar_alpha: 0.54,
        sidebar_solid: false,
        cover_radius: 999.0,
        card_radius: 16.0,
        bar_radius: 30.0,
        pill_radius: None,
        np_dim: 0.62,
        scrim_across: false,
        blur_mul: 1.2,
        vinyl_record: true,
        lyric_sung: Some(0x38f2a2),
        lyric_dim_alpha: 0.28,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.48,
        lyric_scale: 1.10,
        light: false,
    },
    ThemePreset {
        id: "seafoam-deck",
        name: "Seafoam Deck",
        tag: "Teal Grid",
        blurb: "Crisp frosted teal-slate studio deck with vibrant aqua playbar controls.",
        bg_mode: BgMode::Kawarp,
        top: 0x254e52,
        bottom: 0x0d1b1e,
        scrim: 0x0c191c,
        surface_tint: 0x1c3a3e,
        surface_alpha: 0.44,
        border_tint: 0x5eead4,
        border_alpha: 0.22,
        accent: Some(0x2dd4bf),
        text_dim: 0x9ec4c2,
        bar_color: Some(0x122629),
        bar_alpha: 0.78,
        sidebar_tint: 0x102225,
        sidebar_alpha: 0.62,
        sidebar_solid: false,
        cover_radius: 14.0,
        card_radius: 14.0,
        bar_radius: 24.0,
        pill_radius: Some(12.0),
        np_dim: 0.50,
        scrim_across: false,
        blur_mul: 1.25,
        vinyl_record: false,
        lyric_sung: Some(0x99f6e4),
        lyric_dim_alpha: 0.34,
        lyric_colorful: false,
        lyric_line_only: false,
        lyric_glow: 0.26,
        lyric_scale: 1.05,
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
    pub surface_tint: Color,
    pub surface_alpha: f32,
    pub border_tint: Color,
    pub border_alpha: f32,
    pub text_dim: Color,
    pub bar_color: Option<Color>,
    pub bar_alpha: f32,
    pub sidebar_tint: Color,
    pub sidebar_alpha: f32,
    pub sidebar_solid: bool,
    pub cover_radius: f32,
    pub card_radius: f32,
    pub bar_radius: f32,
    pub pill_radius: Option<f32>,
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
    pub glass_opacity: f32,  // 0.04..=0.70 user slider
    pub corner_style: u8,    // 0 Sharp, 1 Balanced, 2 Round
    pub corner_scale: f32,   // 0.45 Sharp, 1.0 Balanced, 1.35 Round
    pub font_scale: f32,     // 0.90 Compact, 1.0 Normal, 1.12 Large
    pub glow_intensity: f32, // 0.0..=1.0
    pub wallpaper_dim: f32,  // 0.20..=0.92
    pub window_style: u8,    // 0 macOS Right, 1 macOS Left, 2 Windows Right
    pub show_titlebar_name: bool,
    pub sidebar_right: bool,
    pub player_style: u8,    // 0 Floating, 1 Docked, 2 Compact
}

impl Default for LiveStyle {
    fn default() -> Self {
        let p = &THEME_PRESETS[0];
        Self {
            bg_mode: p.bg_mode,
            accent: Color::hex(0xc0adff),
            bg_top: Color::hex(p.top),
            bg_bottom: Color::hex(p.bottom),
            scrim: Color::hex(p.scrim),
            surface_tint: Color::hex(p.surface_tint),
            surface_alpha: p.surface_alpha,
            border_tint: Color::hex(p.border_tint),
            border_alpha: p.border_alpha,
            text_dim: Color::hex(p.text_dim),
            bar_color: p.bar_color.map(Color::hex),
            bar_alpha: p.bar_alpha,
            sidebar_tint: Color::hex(p.sidebar_tint),
            sidebar_alpha: p.sidebar_alpha,
            sidebar_solid: p.sidebar_solid,
            cover_radius: p.cover_radius,
            card_radius: p.card_radius,
            bar_radius: p.bar_radius,
            pill_radius: p.pill_radius,
            scrim_across: p.scrim_across,
            vinyl_record: p.vinyl_record,
            lyric_sung: p.lyric_sung.map(Color::hex),
            lyric_dim_alpha: p.lyric_dim_alpha,
            lyric_colorful: p.lyric_colorful,
            lyric_line_only: p.lyric_line_only,
            lyric_glow: p.lyric_glow,
            lyric_scale: p.lyric_scale,
            light: p.light,
            surface_style: 0,
            glass_opacity: 0.22,
            corner_style: 1,
            corner_scale: 1.0,
            font_scale: 1.0,
            glow_intensity: 0.46,
            wallpaper_dim: 0.54,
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
    let s = live();
    match s.corner_style {
        // Sharp: user explicitly wants crisp corners across every theme.
        0 => (base * 0.42).clamp(3.0, 14.0),
        // Round: user explicitly wants soft rounded corners without theme double-shrinking.
        2 => (base * 1.32).clamp(8.0, 42.0),
        // Dock: ultra-soft macOS-Dock pill geometry.
        3 => (base * 1.65).clamp(14.0, 48.0),
        // Balanced: blend active theme geometry gently with requested base radius.
        _ => {
            let theme_factor = (s.card_radius / 14.0).clamp(0.70, 1.30);
            (base * theme_factor).clamp(4.0, 36.0)
        }
    }
}

/// Player bar corner radius obeying both `player_style` (Floating / Docked / Compact)
/// and user's `corner_style` (Sharp / Balanced / Round) without double-scaling sharp themes.
pub fn bar_corner(player_style: u8) -> f32 {
    let s = live();
    match player_style {
        // Docked full-width bottom bar is always flush with window bottom edge.
        1 => 0.0,
        // Compact centered floating pill (78px tall -> 39px is a true capsule).
        2 => match s.corner_style {
            0 => 10.0,
            2 | 3 => 39.0,
            _ => s.bar_radius.clamp(20.0, 30.0),
        },
        // Floating glass dock (94px tall).
        _ => match s.corner_style {
            0 => 10.0,
            2 => 38.0,
            3 => 47.0,
            _ => s.bar_radius.clamp(16.0, 30.0),
        },
    }
}

/// Major panel corner radius (sidebar, drawer, search popover).
pub fn panel_corner(base: f32) -> f32 {
    let s = live();
    match s.corner_style {
        0 => 10.0,
        2 => (base + 8.0).clamp(24.0, 36.0),
        3 => (base + 14.0).clamp(28.0, 44.0),
        _ => {
            let theme_factor = (s.card_radius / 14.0).clamp(0.75, 1.25);
            (base * theme_factor).clamp(12.0, 30.0)
        }
    }
}

/// Player bar tint opacity combining user's `surface_style` + `glass_opacity` with active theme `bar_alpha`.
pub fn bar_fill_alpha() -> f32 {
    let s = live();
    let op = s.glass_opacity.clamp(0.04, 0.70);
    let theme_w = 0.45 + s.bar_alpha.clamp(0.15, 0.95) * 0.55;
    match s.surface_style {
        // Liquid Glass: translucent tint so live glass blur & opacity slider visibly breathe.
        0 => (op * theme_w).clamp(0.06, 0.58),
        // Frosted: deeper translucent frosted veil.
        1 => ((op + 0.14) * theme_w).clamp(0.18, 0.74),
        // Flat: clean opaque matte deck.
        2 => (0.74 + op * 0.30).max(s.bar_alpha * 0.85).clamp(0.76, 0.95),
        // High Contrast: solid high-legibility surface.
        _ => 0.92,
    }
}

/// Sidebar tint opacity combining user's `surface_style` + `glass_opacity` with active theme `sidebar_alpha`.
pub fn sidebar_fill_alpha() -> f32 {
    let s = live();
    let op = s.glass_opacity.clamp(0.04, 0.70);
    let base = if s.sidebar_solid {
        (s.sidebar_alpha * 0.65).clamp(0.35, 0.80)
    } else {
        (s.sidebar_alpha * 0.50).clamp(0.14, 0.55)
    };
    match s.surface_style {
        0 => (op * 0.85 + base * 0.38).clamp(0.06, 0.62),
        1 => (op * 0.95 + base * 0.52 + 0.10).clamp(0.20, 0.78),
        2 => (0.76 + op * 0.25).max(s.sidebar_alpha * 0.85).clamp(0.76, 0.95),
        _ => 0.92,
    }
}

/// Scales UI typography sizes according to the user's Font size setting (Compact / Normal / Large).
pub fn scaled_font(size: f32) -> f32 {
    (size * live().font_scale).clamp(9.5, 96.0)
}

pub fn pill_corner() -> Corner {
    let s = live();
    match s.pill_radius {
        Some(r) => Corner::Radius((r * s.corner_scale).clamp(4.0, 24.0)),
        None => Corner::Capsule,
    }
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

    let corner_style = extra.corner_style.min(3);
    let corner_scale = match corner_style {
        0 => 0.45,
        2 => 1.35,
        3 => 1.65,
        _ => 1.0,
    };
    let font_scale = match extra.font_scale {
        0 => 0.90,
        2 => 1.12,
        _ => 1.0,
    };

    let p = preset.unwrap_or(&THEME_PRESETS[0]);
    let dim_delta = extra.wallpaper_dim.clamp(0.20, 0.92) - 0.62;
    let effective_dim = (p.np_dim + dim_delta).clamp(0.18, 0.94);

    LiveStyle {
        bg_mode: if preset.is_some() { p.bg_mode } else { BgMode::Kawarp },
        accent,
        bg_top: color_from_u32(top),
        bg_bottom: color_from_u32(bottom),
        scrim: color_from_u32(scrim),
        surface_tint: color_from_u32(p.surface_tint),
        surface_alpha: p.surface_alpha,
        border_tint: color_from_u32(p.border_tint),
        border_alpha: p.border_alpha,
        text_dim: color_from_u32(p.text_dim),
        bar_color: p.bar_color.map(color_from_u32),
        bar_alpha: p.bar_alpha,
        sidebar_tint: color_from_u32(p.sidebar_tint),
        sidebar_alpha: p.sidebar_alpha,
        sidebar_solid: p.sidebar_solid,
        cover_radius: p.cover_radius,
        card_radius: p.card_radius,
        bar_radius: p.bar_radius,
        pill_radius: p.pill_radius,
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
        glass_opacity: extra.glass_opacity.clamp(0.04, 0.70),
        corner_style,
        corner_scale,
        font_scale,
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
        assert_eq!(THEME_PRESETS.len(), 36);
        assert_eq!(THEME_PRESETS[0].id, "aeri");
        assert_eq!(THEME_PRESETS[1].id, "classic");

        let mut e = Extras::default();
        let aeri = compute_with_cover(&e, Some(0x22c55e));
        assert_eq!(aeri.bg_mode, BgMode::Kawarp);
        assert!(!aeri.light);

        e.theme_preset = 1;
        let classic = compute_with_cover(&e, Some(0x22c55e));
        assert_eq!(classic.bg_mode, BgMode::AccentGradient);
        assert_eq!(color_to_u32(classic.accent), 0xff3048);

        let sr_idx = THEME_PRESETS.iter().position(|p| p.id == "spinning-record").unwrap();
        e.theme_preset = sr_idx as u8;
        assert!(compute(&e).vinyl_record);

        let burn_idx = THEME_PRESETS.iter().position(|p| p.id == "burn").unwrap();
        e.theme_preset = burn_idx as u8;
        let burn = compute(&e);
        assert_eq!(burn.bg_mode, BgMode::CoverFullbleed);
        assert_eq!(burn.lyric_sung.map(color_to_u32), Some(0xf2526b));

        e.theme_preset = THEME_PRESETS.len() as u8;
        e.custom_bg_top = 0xf4f6fc;
        e.custom_bg_bottom = 0xe4e9f5;
        assert!(compute(&e).light);

        e.accent_preset = ACCENT_PRESETS.len() as u8;
        e.custom_accent = 0xff3366;
        assert_eq!(color_to_u32(compute(&e).accent), 0xff3366);
    }

    #[test]
    fn player_bar_customization_respects_user_controls_on_sharp_opaque_themes() {
        // Reproduce Emir's screenshot: Spotifont (card_radius=8, bar_radius=10, bar_alpha=0.92)
        // with Corner roundness = Round (2) and Player bar style = Floating (0).
        let sp_idx = THEME_PRESETS.iter().position(|p| p.id == "spotifont").unwrap();
        let mut e = Extras::default();
        e.theme_preset = sp_idx as u8;
        e.corner_style = 2; // Round
        e.player_style = 0; // Floating
        let style = compute(&e);
        LIVE.with(|c| c.set(style));
        let floating_round_r = bar_corner(style.player_style);
        assert!(
            floating_round_r >= 34.0,
            "Round Floating player bar on Spotifont should be clearly rounded, got {floating_round_r}px"
        );

        // Sharp Floating -> crisp corner
        e.corner_style = 0;
        LIVE.with(|c| c.set(compute(&e)));
        assert!(bar_corner(0) <= 12.0);

        // Docked -> always 0.0 regardless of corner_style
        e.corner_style = 2;
        LIVE.with(|c| c.set(compute(&e)));
        assert_eq!(bar_corner(1), 0.0);

        // Compact + Round -> full capsule pill (39px for 78px bar)
        assert!(bar_corner(2) >= 36.0);

        // Glass opacity & Surface style visibly affect bar_fill_alpha even on opaque themes
        e.surface_style = 0; // Liquid Glass
        e.glass_opacity = 0.08;
        LIVE.with(|c| c.set(compute(&e)));
        let low_glass = bar_fill_alpha();
        e.glass_opacity = 0.60;
        LIVE.with(|c| c.set(compute(&e)));
        let high_glass = bar_fill_alpha();
        assert!(
            high_glass - low_glass > 0.25,
            "glass_opacity slider must visibly change player bar opacity: {low_glass} vs {high_glass}"
        );
        e.surface_style = 2; // Flat
        LIVE.with(|c| c.set(compute(&e)));
        assert!(bar_fill_alpha() >= 0.76);

        // Font scale actually scales typography
        e.font_scale = 0;
        LIVE.with(|c| c.set(compute(&e)));
        assert!(scaled_font(15.0) < 14.0);
        e.font_scale = 2;
        LIVE.with(|c| c.set(compute(&e)));
        assert!(scaled_font(15.0) > 16.5);
    }
}
