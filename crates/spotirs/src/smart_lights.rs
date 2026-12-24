//! Home Assistant / WLED / Philips Hue webhook color sync.
use serde_json::json;

pub fn rgb_from_hex(hex: u32) -> (u8, u8, u8) {
    (((hex >> 16) & 0xFF) as u8, ((hex >> 8) & 0xFF) as u8, (hex & 0xFF) as u8)
}

/// Sends a non-blocking HTTP POST with the current cover RGB color to:
/// - WLED (`/json/state`)
/// - Home Assistant webhook (`/api/webhook/...`)
/// - Any custom REST endpoint
pub fn push_color_async(endpoint: String, hex: u32, playing: bool) {
    let url = endpoint.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    let (r, g, b) = rgb_from_hex(hex);
    tokio::spawn(async move {
        let client = match reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(3))
            .build()
        {
            Ok(c) => c,
            Err(_) => return,
        };
        let body = if url.contains("/json/state") {
            json!({
                "on": playing,
                "bri": if playing { 220 } else { 40 },
                "seg": [{ "col": [[r, g, b]] }]
            })
        } else {
            json!({
                "hex": format!("#{:06x}", hex & 0xFF_FFFF),
                "rgb": [r, g, b],
                "playing": playing
            })
        };
        let _ = client.post(&url).json(&body).send().await;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_rgb_channels() {
        assert_eq!(rgb_from_hex(0x2EE89B), (0x2E, 0xE8, 0x9B));
        assert_eq!(rgb_from_hex(0xFF0044), (255, 0, 68));
    }
}
