//! Automatic multi-source synced lyrics loader (Spotify -> LRCLIB -> NetEase Cloud Music).
use std::sync::atomic::{AtomicU8, Ordering};

use spotirs_core::lyrics::{LyricLine, Lyrics};
use spotirs_core::{catalog, ApiClient, Pathfinder, SpotifyError};

const SRC_SPOTIFY: u8 = 1 << 0;
const SRC_LRCLIB: u8 = 1 << 1;
const SRC_NETEASE: u8 = 1 << 2;

static ENABLED_MASK: AtomicU8 = AtomicU8::new(SRC_SPOTIFY | SRC_LRCLIB | SRC_NETEASE);

/// Update which lyrics providers are tried when loading lyrics.
pub fn set_sources(spotify: bool, lrclib: bool, netease: bool) {
    let mut mask = 0u8;
    if spotify {
        mask |= SRC_SPOTIFY;
    }
    if lrclib {
        mask |= SRC_LRCLIB;
    }
    if netease {
        mask |= SRC_NETEASE;
    }
    ENABLED_MASK.store(mask, Ordering::Relaxed);
}

#[cfg(test)]
pub fn sources_mask() -> u8 {
    ENABLED_MASK.load(Ordering::Relaxed)
}

/// Parse standard `[mm:ss.xx]` / `[mm:ss.xxx]` LRC synced lyrics into `LyricLine`s.
pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw in lrc.lines() {
        let trimmed = raw.trim();
        let Some(rest) = trimmed.strip_prefix('[') else {
            continue;
        };
        let Some((ts, words)) = rest.split_once(']') else {
            continue;
        };
        let Some((mm, ss_part)) = ts.split_once(':') else {
            continue;
        };
        let Ok(mins) = mm.trim().parse::<u64>() else {
            continue;
        };
        let (secs_s, frac_s) = ss_part.split_once('.').unwrap_or((ss_part, "0"));
        let Ok(secs) = secs_s.trim().parse::<u64>() else {
            continue;
        };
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
        provider: Some(provider.to_lowercase()),
        provider_display_name: Some(provider.to_string()),
        language: None,
        is_rtl: false,
    }
}

fn lrclib_value_to_lyrics(val: &serde_json::Value) -> Option<Lyrics> {
    if let Some(synced) = val
        .get("syncedLyrics")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
    {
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
    if let Some(plain) = val
        .get("plainLyrics")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
    {
        return Some(plain_to_lyrics(plain, "LRCLIB"));
    }
    None
}

async fn fetch_lrclib(artist: &str, title: &str, duration_s: u64) -> Option<Lyrics> {
    let client = reqwest::Client::builder()
        .user_agent("Spotirs/0.8.5 (https://github.com/velkchor/spotirs)")
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;
    // 1. Exact match by artist, title, and duration.
    let mut url = reqwest::Url::parse("https://lrclib.net/api/get").ok()?;
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("artist_name", artist.trim());
        q.append_pair("track_name", title.trim());
        if duration_s > 0 {
            q.append_pair("duration", &duration_s.to_string());
        }
    }
    if let Ok(resp) = client.get(url).send().await {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<serde_json::Value>().await {
                if let Some(lyrics) = lrclib_value_to_lyrics(&val) {
                    return Some(lyrics);
                }
            }
        }
    }
    // 2. Fuzzy search fallback when exact duration/title misses.
    let mut search_url = reqwest::Url::parse("https://lrclib.net/api/search").ok()?;
    {
        let mut q = search_url.query_pairs_mut();
        q.append_pair("q", &format!("{} {}", artist.trim(), title.trim()));
    }
    let arr: Vec<serde_json::Value> = client
        .get(search_url)
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    // Prefer synced lyrics closest to track duration.
    let mut best_synced: Option<(u64, Lyrics)> = None;
    let mut best_plain: Option<Lyrics> = None;
    for item in arr.iter().take(10) {
        let Some(lyrics) = lrclib_value_to_lyrics(item) else {
            continue;
        };
        let dur = item
            .get("duration")
            .and_then(|v| v.as_f64())
            .map(|d| d.max(0.0) as u64)
            .unwrap_or(duration_s);
        let diff = dur.abs_diff(duration_s);
        if lyrics.sync_type == "LINE_SYNCED" {
            if best_synced.as_ref().is_none_or(|(bd, _)| diff < *bd) {
                best_synced = Some((diff, lyrics));
            }
        } else if best_plain.is_none() {
            best_plain = Some(lyrics);
        }
    }
    best_synced.map(|(_, l)| l).or(best_plain)
}

async fn fetch_netease(artist: &str, title: &str) -> Option<Lyrics> {
    let client = reqwest::Client::builder()
        .user_agent("Spotirs/0.8.5 (https://github.com/velkchor/spotirs)")
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;
    let mut search_url = reqwest::Url::parse("https://music.163.com/api/search/get").ok()?;
    {
        let mut q = search_url.query_pairs_mut();
        q.append_pair("s", &format!("{} {}", artist.trim(), title.trim()));
        q.append_pair("type", "1");
        q.append_pair("limit", "3");
    }
    let val: serde_json::Value = client
        .get(search_url)
        .header("Referer", "https://music.163.com/")
        .send()
        .await
        .ok()?
        .json()
        .await
        .ok()?;
    let songs = val
        .get("result")
        .and_then(|r| r.get("songs"))
        .and_then(|s| s.as_array())?;
    for song in songs.iter().take(3) {
        let Some(id) = song.get("id").and_then(|v| v.as_u64()) else {
            continue;
        };
        let lyric_url = format!("https://music.163.com/api/song/lyric?id={id}&lv=1");
        let Ok(resp) = client
            .get(&lyric_url)
            .header("Referer", "https://music.163.com/")
            .send()
            .await
        else {
            continue;
        };
        let Ok(lval) = resp.json::<serde_json::Value>().await else {
            continue;
        };
        if let Some(lrc) = lval
            .get("lrc")
            .and_then(|l| l.get("lyric"))
            .and_then(|s| s.as_str())
            .filter(|s| !s.trim().is_empty())
        {
            let lines = parse_lrc(lrc);
            if !lines.is_empty() {
                return Some(Lyrics {
                    sync_type: "LINE_SYNCED".into(),
                    lines,
                    provider: Some("netease".into()),
                    provider_display_name: Some("NetEase Cloud Music".into()),
                    language: None,
                    is_rtl: false,
                });
            }
            return Some(plain_to_lyrics(lrc, "NetEase Cloud Music"));
        }
    }
    None
}

/// Multi-source lyrics loader honoring the user's Settings toggles.
pub async fn load_with_fallback(api: &ApiClient, track_uri: &str) -> Result<Lyrics, SpotifyError> {
    let mask = ENABLED_MASK.load(Ordering::Relaxed);
    let mut last_err: Option<SpotifyError> = None;

    if (mask & SRC_SPOTIFY) != 0 {
        match spotirs_core::lyrics::load_lyrics(api, track_uri).await {
            Ok(l) if !l.lines.is_empty() => return Ok(l),
            Ok(empty) => {
                if let Some(fb) = try_fallbacks(api, track_uri, mask).await {
                    return Ok(fb);
                }
                return Ok(empty);
            }
            Err(err) => last_err = Some(err),
        }
    }

    if let Some(fb) = try_fallbacks(api, track_uri, mask).await {
        return Ok(fb);
    }

    Err(last_err.unwrap_or_else(|| SpotifyError::Status {
        status: 404,
        body: "no lyrics found from enabled sources".into(),
    }))
}

async fn try_fallbacks(api: &ApiClient, track_uri: &str, mask: u8) -> Option<Lyrics> {
    if !track_uri.starts_with("spotify:track:") {
        return None;
    }
    if (mask & (SRC_LRCLIB | SRC_NETEASE)) == 0 {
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

    if (mask & SRC_LRCLIB) != 0 {
        if let Some(l) = fetch_lrclib(primary_artist, &track.title, dur_s).await {
            return Some(l);
        }
    }
    if (mask & SRC_NETEASE) != 0 {
        if let Some(l) = fetch_netease(primary_artist, &track.title).await {
            return Some(l);
        }
    }
    None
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

    #[test]
    fn set_sources_updates_bitmask() {
        set_sources(true, false, true);
        assert_eq!(sources_mask(), SRC_SPOTIFY | SRC_NETEASE);
        set_sources(true, true, true);
        assert_eq!(sources_mask(), SRC_SPOTIFY | SRC_LRCLIB | SRC_NETEASE);
    }
}
