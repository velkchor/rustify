//! MusicBrainz & Cover Art Archive metadata auto-fill for local audio files.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FetchedMetadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub release_id: String,
    pub cover_url: Option<String>,
}

pub fn build_musicbrainz_query(artist: &str, title: &str) -> String {
    let clean = |s: &str| {
        s.trim()
            .replace('"', "")
            .replace(' ', "%20")
            .replace('&', "%26")
    };
    let mut parts = Vec::new();
    if !title.trim().is_empty() {
        parts.push(format!("recording:{}", clean(title)));
    }
    if !artist.trim().is_empty() {
        parts.push(format!("artist:{}", clean(artist)));
    }
    format!(
        "https://musicbrainz.org/ws/2/recording/?query={}&fmt=json&limit=1",
        parts.join("%20AND%20")
    )
}

pub fn fetch_metadata(artist: &str, title: &str) -> Result<FetchedMetadata, String> {
    if artist.trim().is_empty() && title.trim().is_empty() {
        return Err("Provide at least a title or artist.".into());
    }
    let url = build_musicbrainz_query(artist, title);
    let client = reqwest::blocking::Client::builder()
        .user_agent("Spotirs/0.8.0 (https://github.com/velkchor/spotirs)")
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| e.to_string())?;
    let val: serde_json::Value = client
        .get(&url)
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;
    let rec = val
        .get("recordings")
        .and_then(|r| r.as_array())
        .and_then(|a| a.first())
        .ok_or_else(|| "No MusicBrainz match found.".to_string())?;
    let found_title = rec
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or(title)
        .to_string();
    let found_artist = rec
        .get("artist-credit")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .and_then(|c| c.get("name"))
        .and_then(|v| v.as_str())
        .unwrap_or(artist)
        .to_string();
    let rel = rec
        .get("releases")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first());
    let album = rel
        .and_then(|r| r.get("title"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let release_id = rel
        .and_then(|r| r.get("id"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let cover_url = (!release_id.is_empty())
        .then(|| format!("https://coverartarchive.org/release/{release_id}/front-500"));
    Ok(FetchedMetadata {
        title: found_title,
        artist: found_artist,
        album,
        release_id,
        cover_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_musicbrainz_url() {
        let u = build_musicbrainz_query("Daft Punk", "Veridis Quo");
        assert!(u.contains("musicbrainz.org/ws/2/recording/"));
        assert!(u.contains("recording:Veridis%20Quo"));
        assert!(u.contains("artist:Daft%20Punk"));
    }
}
