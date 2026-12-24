//! Automatic multi-source synced lyrics fallback (Spotify primary -> LRCLIB synced/plain).
use spotirs_core::lyrics::{LyricLine, Lyrics};
use spotirs_core::{catalog, ApiClient, Pathfinder, SpotifyError};

/// Parse standard `[mm:ss.xx]` / `[mm:ss.xxx]` LRC synced lyrics into `LyricLine`s.
pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw in lrc.lines() {
        let trimmed = raw.trim();
        let Some(rest) = trimmed.strip_prefix('[') else { continue };
        let Some((ts, words)) = rest.split_once(']') else { continue };
        let Some((mm, ss_part)) = ts.split_once(':') else { continue };
        let Ok(mins) = mm.trim().parse::<u64>() else { continue };
        let (secs_s, frac_s) = ss_part.split_once('.').unwrap_or((ss_part, "0"));
        let Ok(secs) = secs_s.trim().parse::<u64>() else { continue };
        let frac_ms = match frac_s.len() {
            0 => 0,
            1 => frac_s.parse::<u64>().unwrap_or(0) * 100,
            2 => frac_s.parse::<u64>().unwrap_or(0) * 10,
            _ => frac_s[..3].parse::<u64>().unwrap_or(0),
        };
        let start_ms = mins * 60_000 + secs * 1_000 + frac_ms;
        let text = words.trim().to_string();
        lines.push(LyricLine {
            start_ms,
            end_ms: None,
            words: text,
            syllables: Vec::new(),
        });
    }
    lines.sort_by_key(|l| l.start_ms);
    lines
}

fn plain_to_lyrics(plain: &str, provider: &str) -> Lyrics {
    let lines = plain
        .lines()
        .map(|s| LyricLine {
            start_ms: 0,
            end_ms: None,
            words: s.trim().to_string(),
            syllables: Vec::new(),
        })
        .collect();
    Lyrics {
        sync_type: "UNSYNCED".into(),
        lines,
        provider: Some(provider.to_string()),
        provider_display_name: Some(provider.to_string()),
        language: None,
        is_rtl: false,
    }
}

async fn fetch_lrclib(artist: &str, title: &str, duration_s: u64) -> Option<Lyrics> {
    let client = reqwest::Client::builder()
        .user_agent("Spotirs/0.8.4 (https://github.com/velkchor/spotirs)")
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;
    let mut url = reqwest::Url::parse("https://lrclib.net/api/get").ok()?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("artist_name", artist.trim());
        q.append_pair("track_name", title.trim());
        if duration_s > 0 {
            q.append_pair("duration", &duration_s.to_string());
        }
    }
    let val: serde_json::Value = client.get(url).send().await.ok()?.json().await.ok()?;
    if let Some(synced) = val.get("syncedLyrics").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        let lines = parse_lrc(synced);
        if !lines.is_empty() {
            return Some(Lyrics {
                sync_type: "LINE_SYNCED".into(),
                lines,
                provider: Some("lrclib".into()),
                provider_display_name: Some("LRCLIB".into()),
                language: None,
                is_rtl: false,
            });
        }
    }
    if let Some(plain) = val.get("plainLyrics").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()) {
        return Some(plain_to_lyrics(plain, "LRCLIB"));
    }
    None
}

/// Primary Spotify lyrics loader with automatic LRCLIB synced fallback when Spotify has none.
pub async fn load_with_fallback(api: &ApiClient, track_uri: &str) -> Result<Lyrics, SpotifyError> {
    match spotirs_core::lyrics::load_lyrics(api, track_uri).await {
        Ok(l) if !l.lines.is_empty() => return Ok(l),
        Ok(empty) => {
            if let Some(fb) = try_fallback(api, track_uri).await {
                return Ok(fb);
            }
            Ok(empty)
        }
        Err(err) => {
            if let Some(fb) = try_fallback(api, track_uri).await {
                return Ok(fb);
            }
            Err(err)
        }
    }
}

async fn try_fallback(api: &ApiClient, track_uri: &str) -> Option<Lyrics> {
    if !track_uri.starts_with("spotify:track:") {
        return None;
    }
    let pf = Pathfinder::new(api.clone());
    let track = catalog::load_track(&pf, track_uri).await.ok()?;
    let primary_artist = track
        .artists
        .first()
        .map(|a| a.name.as_str())
        .unwrap_or(&track.artist_names);
    let dur_s = track.duration_ms / 1000;
    fetch_lrclib(primary_artist, &track.title, dur_s).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lrc_timestamps_cleanly() {
        let lrc = "[00:12.50]First line\n[01:02.125]Second line\n[bad]ignore";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].start_ms, 12_500);
        assert_eq!(lines[0].words, "First line");
        assert_eq!(lines[1].start_ms, 62_125);
        assert_eq!(lines[1].words, "Second line");
    }
}
