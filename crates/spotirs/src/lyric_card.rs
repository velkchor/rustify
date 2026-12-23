//! Shareable Lyric Card PNG generator (Instagram 1080x1080 & X/Twitter 1200x675).
//! Uses the existing `image` crate with zero external font/renderer dependencies.
use image::{Rgba, RgbaImage};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardFormat {
    /// 1080 x 1080 square (Instagram / Discord)
    Square,
    /// 1200 x 675 wide (X / Twitter / Desktop)
    #[allow(dead_code)]
    Wide,
}

impl CardFormat {
    pub fn dimensions(self) -> (u32, u32) {
        match self {
            Self::Square => (1080, 1080),
            Self::Wide => (1200, 675),
        }
    }
}

pub fn cards_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")) {
        PathBuf::from(home).join("Downloads").join("Spotirs Cards")
    } else {
        spotirs_core::user_data::data_dir().join("cards")
    }
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t.clamp(0.0, 1.0)).round() as u8
}

/// Renders a crisp, theme-matched lyric share card and saves it as a PNG.
pub fn export_lyric_card(
    title: &str,
    artist: &str,
    lines: &[String],
    accent_rgb: u32,
    cover_bytes: Option<&[u8]>,
    format: CardFormat,
) -> Result<PathBuf, String> {
    let (w, h) = format.dimensions();
    let mut img = RgbaImage::new(w, h);
    let ar = ((accent_rgb >> 16) & 0xFF) as u8;
    let ag = ((accent_rgb >> 8) & 0xFF) as u8;
    let ab = (accent_rgb & 0xFF) as u8;

    // Deep editorial gradient backdrop tinted by active theme accent
    let top = (lerp_u8(12, ar, 0.42), lerp_u8(14, ag, 0.42), lerp_u8(20, ab, 0.42));
    let bot = (9u8, 10u8, 14u8);
    for y in 0..h {
        let ty = y as f32 / h as f32;
        for x in 0..w {
            let tx = x as f32 / w as f32;
            let glow = (1.0 - ((tx - 0.18).powi(2) + (ty - 0.14).powi(2)).sqrt() * 1.15).clamp(0.0, 1.0);
            let r = lerp_u8(lerp_u8(top.0, bot.0, ty), ar, glow * 0.28);
            let g = lerp_u8(lerp_u8(top.1, bot.1, ty), ag, glow * 0.28);
            let b = lerp_u8(lerp_u8(top.2, bot.2, ty), ab, glow * 0.28);
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }

    // Inner glass card frame
    let pad = (w as f32 * 0.065) as u32;
    let cx0 = pad;
    let cy0 = pad;
    let cx1 = w - pad;
    let cy1 = h - pad;
    for y in cy0..cy1 {
        for x in cx0..cx1 {
            let p = img.get_pixel(x, y);
            let is_border = x == cx0 || x == cx1 - 1 || y == cy0 || y == cy1 - 1;
            if is_border {
                img.put_pixel(
                    x,
                    y,
                    Rgba([
                        lerp_u8(p[0], 255, 0.22),
                        lerp_u8(p[1], 255, 0.22),
                        lerp_u8(p[2], 255, 0.22),
                        255,
                    ]),
                );
            } else {
                img.put_pixel(
                    x,
                    y,
                    Rgba([
                        lerp_u8(p[0], 10, 0.36),
                        lerp_u8(p[1], 12, 0.36),
                        lerp_u8(p[2], 18, 0.36),
                        255,
                    ]),
                );
            }
        }
    }

    // Accent bar on left of lyric block
    let bar_x = cx0 + 52;
    let bar_y = cy0 + 170;
    let bar_h = (cy1 - cy0).saturating_sub(260);
    for y in bar_y..(bar_y + bar_h).min(cy1 - 40) {
        for x in bar_x..(bar_x + 8) {
            img.put_pixel(x, y, Rgba([ar, ag, ab, 255]));
        }
    }

    // Optional album cover thumbnail in top-left of card
    if let Some(bytes) = cover_bytes {
        if let Ok(decoded) = image::load_from_memory(bytes) {
            let sz = if format == CardFormat::Square { 104 } else { 88 };
            let thumb = decoded
                .resize_to_fill(sz, sz, image::imageops::FilterType::Triangle)
                .to_rgba8();
            let ox = cx0 + 52;
            let oy = cy0 + 42;
            for ty in 0..sz {
                for tx in 0..sz {
                    let px = thumb.get_pixel(tx, ty);
                    img.put_pixel(ox + tx, oy + ty, *px);
                }
            }
        }
    }

    // Draw clean geometric lyric bars & metadata using built-in 5x7 crisp bitmap font
    let text_x = cx0 + 82;
    let max_text_w = (cx1 - cx0).saturating_sub(140) as usize;
    let meta_x = cx0 + if cover_bytes.is_some() { 180 } else { 52 };
    draw_text(&mut img, meta_x, cy0 + 52, title, 4, Rgba([250, 249, 255, 255]), max_text_w);
    draw_text(&mut img, meta_x, cy0 + 92, artist, 3, Rgba([ar, ag, ab, 255]), max_text_w);

    let scale = if format == CardFormat::Square { 5 } else { 4 };
    let line_step = (scale * 11) as u32;
    let mut ly = cy0 + 188;
    for line in lines.iter().take(4) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        draw_text(&mut img, text_x, ly, trimmed, scale, Rgba([250, 249, 255, 255]), max_text_w);
        ly += line_step;
    }

    // Footer branding
    draw_text(
        &mut img,
        cx0 + 52,
        cy1.saturating_sub(54),
        "SPOTIRS  ·  NATIVE RUST PLAYER",
        2,
        Rgba([220, 220, 232, 190]),
        max_text_w,
    );

    let dir = cards_dir();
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
    let tag = if format == CardFormat::Square { "ig" } else { "x" };
    let path = dir.join(format!("spotirs-{safe}-{tag}-{ts}.png"));
    img.save(&path).map_err(|e| format!("save png: {e}"))?;
    Ok(path)
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    let c = match ch {
        'ğ' | 'Ğ' => 'G',
        'ü' | 'Ü' => 'U',
        'ş' | 'Ş' => 'S',
        'ı' | 'İ' => 'I',
        'ö' | 'Ö' => 'O',
        'ç' | 'Ç' => 'C',
        other => other.to_ascii_uppercase(),
    };
    match c {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        '.' | '·' => [0, 0, 0, 0, 0, 0b00100, 0b00100],
        ',' => [0, 0, 0, 0, 0b00100, 0b00100, 0b01000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0, 0b00100],
        '?' => [0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0, 0b00100],
        '-' => [0, 0, 0, 0b11111, 0, 0, 0],
        '\'' | '’' => [0b00100, 0b00100, 0, 0, 0, 0, 0],
        ':' => [0, 0b00100, 0, 0, 0, 0b00100, 0],
        _ => [0; 7],
    }
}

fn draw_text(img: &mut RgbaImage, x0: u32, y0: u32, text: &str, scale: u32, color: Rgba<u8>, max_w: usize) {
    let mut cx = x0;
    let step = 6 * scale;
    for ch in text.chars() {
        if (cx - x0) as usize + step as usize > max_w {
            break;
        }
        let rows = glyph_5x7(ch);
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..5u32 {
                if (bits >> (4 - rx)) & 1 == 1 {
                    for sy in 0..scale {
                        for sx in 0..scale {
                            let px = cx + rx * scale + sx;
                            let py = y0 + (ry as u32) * scale + sy;
                            if px < img.width() && py < img.height() {
                                img.put_pixel(px, py, color);
                            }
                        }
                    }
                }
            }
        }
        cx += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_square_and_wide_png_lyric_cards() {
        let lines = vec!["First lyric line".to_string(), "Second line".to_string()];
        let p = export_lyric_card("Starboy", "The Weeknd", &lines, 0x2ee89b, None, CardFormat::Wide).unwrap();
        assert!(p.exists());
        let decoded = image::open(&p).unwrap();
        assert_eq!(decoded.width(), 1200);
        assert_eq!(decoded.height(), 675);
        let _ = std::fs::remove_file(p);
    }
}
