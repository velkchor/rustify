//! Discord Voice Channel "Spotirs Bot" HTTP/webhook bridge helper.
use serde_json::json;

pub fn send_bot_command(bridge_url: &str, channel_id: &str, cmd: &str, uri: &str) {
    let url = bridge_url.trim().to_string();
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return;
    }
    let channel_id = channel_id.trim().to_string();
    let cmd = cmd.to_string();
    let uri = uri.to_string();
    tokio::spawn(async move {
        let Ok(client) = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(4))
            .build()
        else {
            return;
        };
        let payload = json!({
            "command": cmd,
            "channel_id": channel_id,
            "uri": uri,
            "source": "spotirs"
        });
        let _ = client.post(&url).json(&payload).send().await;
    });
}

/// Turn a natural-language mood/activity prompt into a clean Spotify search query.
pub fn discovery_query(prompt: &str) -> String {
    let cleaned: String = prompt
        .to_lowercase()
        .replace("şarkı", "")
        .replace("sarki", "")
        .replace("çalma listesi", "")
        .replace("playlist", "")
        .replace("aç", "")
        .replace("çal", "")
        .replace("play", "")
        .trim()
        .to_string();
    if cleaned.is_empty() {
        "chill mix".to_string()
    } else {
        cleaned
    }
}

/// Extract key vocabulary tokens from a lyric line for Language Learning mode.
pub fn vocab_words(line: &str) -> Vec<String> {
    line.split(|c: char| !c.is_alphabetic())
        .filter(|w| w.chars().count() >= 4)
        .map(|w| w.to_string())
        .take(8)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_and_vocab_helpers_work() {
        assert_eq!(discovery_query("play synthwave night drive"), "synthwave night drive");
        assert_eq!(discovery_query("çal"), "chill mix");
        let words = vocab_words("Running through the midnight rain!");
        assert!(words.contains(&"Running".to_string()));
        assert!(words.contains(&"midnight".to_string()));
    }
}
