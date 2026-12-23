//! Playlist Deduplicator and Backup / Export / Restore (.json, .m3u8, .csv).
use spotirs_core::{catalog::Track, user_data};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct DuplicateRow {
    pub uid: Option<String>,
}

/// Finds duplicate tracks in a playlist while keeping the first occurrence.
/// Matches both exact Spotify URI duplicates and identical re-releases (same normalized title + primary artist + ~duration).
pub fn find_duplicates(tracks: &[Track], uids: &[String]) -> Vec<DuplicateRow> {
    let mut seen_uri: HashSet<String> = HashSet::with_capacity(tracks.len());
    let mut seen_sig: HashSet<(String, String, u64)> = HashSet::with_capacity(tracks.len());
    let mut dupes = Vec::new();
    for (i, t) in tracks.iter().enumerate() {
        if t.uri.is_empty() {
            continue;
        }
        let norm_title = normalize_key(&t.title);
        let norm_artist = normalize_key(t.artist_names.split(',').next().unwrap_or(&t.artist_names));
        let dur_bucket = t.duration_ms / 4_000;
        let uri_dup = !seen_uri.insert(t.uri.clone());
        let sig_dup = !norm_title.is_empty()
            && !norm_artist.is_empty()
            && !seen_sig.insert((norm_title, norm_artist, dur_bucket));
        if uri_dup || sig_dup {
            let uid = uids.get(i).filter(|u| !u.is_empty()).cloned();
            dupes.push(DuplicateRow { uid });
        }
    }
    dupes
}

fn normalize_key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupTrack {
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlaylistBackup {
    pub format: String,
    pub name: String,
    pub uri: String,
    pub exported_at_unix: u64,
    pub tracks: Vec<BackupTrack>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Json,
    M3u8,
    Csv,
}

impl ExportFormat {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::M3u8 => "m3u8",
            Self::Csv => "csv",
        }
    }
}

pub fn backups_dir() -> PathBuf {
    user_data::data_dir().join("backups")
}

fn safe_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "playlist".to_string()
    } else {
        trimmed.chars().take(72).collect()
    }
}

pub fn export_playlist(
    name: &str,
    uri: &str,
    tracks: &[Track],
    format: ExportFormat,
) -> Result<PathBuf, String> {
    let dir = backups_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create backups folder: {e}"))?;
    let path = dir.join(format!("{}.{}", safe_filename(name), format.ext()));
    let content = serialize_playlist(name, uri, tracks, format)?;
    fs::write(&path, content).map_err(|e| format!("write backup: {e}"))?;
    Ok(path)
}

pub fn serialize_playlist(
    name: &str,
    uri: &str,
    tracks: &[Track],
    format: ExportFormat,
) -> Result<String, String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    match format {
        ExportFormat::Json => {
            let backup = PlaylistBackup {
                format: "spotirs-playlist-v1".into(),
                name: name.into(),
                uri: uri.into(),
                exported_at_unix: now,
                tracks: tracks
                    .iter()
                    .map(|t| BackupTrack {
                        uri: t.uri.clone(),
                        title: t.title.clone(),
                        artist: t.artist_names.clone(),
                        album: t.album.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
                        duration_ms: t.duration_ms,
                    })
                    .collect(),
            };
            serde_json::to_string_pretty(&backup).map_err(|e| format!("json export: {e}"))
        }
        ExportFormat::M3u8 => {
            let mut out = String::from("#EXTM3U\n");
            out.push_str(&format!("#PLAYLIST:{}\n", name.replace(['\r', '\n'], " ")));
            for t in tracks {
                let secs = t.duration_ms / 1000;
                let artist = t.artist_names.replace(['\r', '\n'], " ");
                let title = t.title.replace(['\r', '\n'], " ");
                out.push_str(&format!("#EXTINF:{secs},{artist} - {title}\n"));
                out.push_str(&format!("{}\n", t.uri));
            }
            Ok(out)
        }
        ExportFormat::Csv => {
            let mut out = String::from("uri,title,artist,album,duration_ms\n");
            for t in tracks {
                let album = t.album.as_ref().map(|a| a.name.as_str()).unwrap_or("");
                out.push_str(&format!(
                    "{},{},{},{},{}\n",
                    csv_escape(&t.uri),
                    csv_escape(&t.title),
                    csv_escape(&t.artist_names),
                    csv_escape(album),
                    t.duration_ms
                ));
            }
            Ok(out)
        }
    }
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn normalize_spotify_uri(raw: &str) -> Option<String> {
    let s = raw.trim().trim_matches('"');
    if s.starts_with("spotify:track:") || s.starts_with("spotify:episode:") {
        return Some(s.to_string());
    }
    if let Some(rest) = s
        .strip_prefix("https://open.spotify.com/")
        .or_else(|| s.strip_prefix("http://open.spotify.com/"))
    {
        let clean = rest.split(['?', '#']).next().unwrap_or("");
        let mut parts = clean.split('/').filter(|p| !p.is_empty()).rev();
        let id = parts.next()?;
        let kind = parts.next()?;
        if matches!(kind, "track" | "episode") && !id.is_empty() {
            return Some(format!("spotify:{kind}:{id}"));
        }
    }
    None
}

/// Parses a Spotirs `.json`, `.m3u8`/`.m3u`, or `.csv` playlist backup file into `(playlist_name, track_uris)`.
pub fn parse_backup_file(path: &Path) -> Result<(String, Vec<String>), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read backup: {e}"))?;
    let fallback_name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Restored Playlist")
        .to_string();
    parse_backup_str(&text, &fallback_name)
}

pub fn parse_backup_str(text: &str, fallback_name: &str) -> Result<(String, Vec<String>), String> {
    let trimmed = text.trim_start_matches('\u{feff}').trim();
    // 1. JSON format
    if trimmed.starts_with('{') {
        if let Ok(b) = serde_json::from_str::<PlaylistBackup>(trimmed) {
            let uris: Vec<String> = b
                .tracks
                .iter()
                .filter_map(|t| normalize_spotify_uri(&t.uri))
                .collect();
            let name = if b.name.trim().is_empty() {
                fallback_name.to_string()
            } else {
                b.name
            };
            return Ok((name, uris));
        }
    }
    // 2. M3U / M3U8 format
    if trimmed.starts_with("#EXTM3U") || trimmed.lines().any(|l| l.starts_with("#EXTINF:")) {
        let mut name = fallback_name.to_string();
        let mut uris = Vec::new();
        for line in trimmed.lines() {
            let l = line.trim();
            if let Some(p) = l.strip_prefix("#PLAYLIST:") {
                if !p.trim().is_empty() {
                    name = p.trim().to_string();
                }
            } else if !l.is_empty() && !l.starts_with('#') {
                if let Some(u) = normalize_spotify_uri(l) {
                    uris.push(u);
                }
            }
        }
        return Ok((name, uris));
    }
    // 3. CSV or plain line-delimited URI list
    let mut uris = Vec::new();
    for line in trimmed.lines() {
        let l = line.trim();
        if l.is_empty() || l.to_ascii_lowercase().starts_with("uri,") {
            continue;
        }
        let first_col = if let Some(rest) = l.strip_prefix('"') {
            rest.split('"').next().unwrap_or("")
        } else {
            l.split(',').next().unwrap_or("")
        };
        if let Some(u) = normalize_spotify_uri(first_col) {
            uris.push(u);
        }
    }
    if uris.is_empty() {
        return Err("No valid Spotify track URIs found in backup file".into());
    }
    Ok((fallback_name.to_string(), uris))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(uri: &str, title: &str, artist: &str, dur: u64) -> Track {
        Track {
            uri: uri.into(),
            title: title.into(),
            artist_names: artist.into(),
            duration_ms: dur,
            ..Default::default()
        }
    }

    #[test]
    fn deduplicator_catches_exact_and_rerelease_duplicates() {
        let tracks = vec![
            mk("spotify:track:aaa", "Blinding Lights", "The Weeknd", 200_000),
            mk("spotify:track:bbb", "Starboy", "The Weeknd, Daft Punk", 230_000),
            mk("spotify:track:aaa", "Blinding Lights", "The Weeknd", 200_000),
            mk("spotify:track:ccc", "blinding lights", "The Weeknd", 201_000),
        ];
        let uids: Vec<String> = ["u1", "u2", "u3", "u4"].iter().map(|s| s.to_string()).collect();
        let dupes = find_duplicates(&tracks, &uids);
        assert_eq!(dupes.len(), 2);
        assert_eq!(dupes[0].uid.as_deref(), Some("u3"));
        assert_eq!(dupes[1].uid.as_deref(), Some("u4"));
    }

    #[test]
    fn roundtrip_json_m3u8_and_csv_backups() {
        let tracks = vec![
            mk("spotify:track:111", "Track, One", "Artist \"A\"", 185_000),
            mk("spotify:track:222", "Track Two", "Artist B", 210_000),
        ];
        for fmt in [ExportFormat::Json, ExportFormat::M3u8, ExportFormat::Csv] {
            let data = serialize_playlist("My List", "spotify:playlist:xyz", &tracks, fmt).unwrap();
            let (name, uris) = parse_backup_str(&data, "My List").unwrap();
            assert_eq!(name, "My List");
            assert_eq!(uris, vec!["spotify:track:111", "spotify:track:222"]);
        }
    }
}
