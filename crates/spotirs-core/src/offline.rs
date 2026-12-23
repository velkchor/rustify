//! Permanent offline audio downloads (tracks & playlists/albums) that are never
//! evicted by the LRU `AudioCache` and play with zero network access.

use crate::catalog::{ImageSet, Track};
use crate::error::SpotifyError;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static INDEX_LOCK: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OfflineCollection {
    pub uri: String,
    pub title: String,
    pub subtitle: String,
    pub is_album: bool,
    pub art: ImageSet,
    pub track_uris: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OfflineIndex {
    pub tracks: HashMap<String, Track>,
    pub collections: HashMap<String, OfflineCollection>,
    /// Tracks explicitly downloaded individually (kept even if a collection is deleted).
    #[serde(default)]
    pub standalone: HashSet<String>,
}

pub fn offline_dir() -> PathBuf {
    crate::user_data::data_dir().join("offline")
}

fn audio_dir_in(base: &Path) -> PathBuf {
    base.join("audio")
}

fn index_path_in(base: &Path) -> PathBuf {
    base.join("index.json")
}

fn key(uri: &str) -> String {
    let raw = uri.strip_prefix("spotify:track:").unwrap_or(uri);
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn data_path_in(base: &Path, uri: &str) -> PathBuf {
    audio_dir_in(base).join(format!("{}.ogg", key(uri)))
}

fn format_path_in(base: &Path, uri: &str) -> PathBuf {
    audio_dir_in(base).join(format!("{}.fmt", key(uri)))
}

pub fn load_index_in(base: &Path) -> OfflineIndex {
    match fs::read(index_path_in(base)) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => OfflineIndex::default(),
    }
}

pub fn load_index() -> OfflineIndex {
    let _g = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    load_index_in(&offline_dir())
}

fn save_index_in(base: &Path, idx: &OfflineIndex) -> Result<(), SpotifyError> {
    fs::create_dir_all(base)?;
    let path = index_path_in(base);
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(idx)?;
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

/// Opens a permanently downloaded offline audio file if present on disk.
pub fn open_audio_in(base: &Path, uri: &str) -> Option<(u32, fs::File)> {
    let file = fs::File::open(data_path_in(base, uri)).ok()?;
    if file.metadata().ok()?.len() < 64 {
        return None;
    }
    let format = fs::read_to_string(format_path_in(base, uri))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(1);
    Some((format, file))
}

pub fn open_audio(uri: &str) -> Option<(u32, fs::File)> {
    open_audio_in(&offline_dir(), uri)
}

pub fn has_track(uri: &str) -> bool {
    data_path_in(&offline_dir(), uri)
        .metadata()
        .is_ok_and(|m| m.len() >= 64)
}

pub fn has_collection(uri: &str) -> bool {
    load_index().collections.contains_key(uri)
}

pub fn save_track_in(
    base: &Path,
    track: &Track,
    format: u32,
    data: &[u8],
    standalone: bool,
) -> Result<(), SpotifyError> {
    if data.len() < 64 {
        return Ok(());
    }
    let dir = audio_dir_in(base);
    fs::create_dir_all(&dir)?;
    let data_path = data_path_in(base, &track.uri);
    let tmp = data_path.with_extension("ogg.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, &data_path)?;
    fs::write(format_path_in(base, &track.uri), format.to_string())?;

    let _g = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut idx = load_index_in(base);
    idx.tracks.insert(track.uri.clone(), track.clone());
    if standalone {
        idx.standalone.insert(track.uri.clone());
    }
    save_index_in(base, &idx)
}

pub fn save_track(
    track: &Track,
    format: u32,
    data: &[u8],
    standalone: bool,
) -> Result<(), SpotifyError> {
    save_track_in(&offline_dir(), track, format, data, standalone)
}

pub fn save_collection_in(base: &Path, col: OfflineCollection) -> Result<(), SpotifyError> {
    let _g = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut idx = load_index_in(base);
    idx.collections.insert(col.uri.clone(), col);
    save_index_in(base, &idx)
}

pub fn save_collection(col: OfflineCollection) -> Result<(), SpotifyError> {
    save_collection_in(&offline_dir(), col)
}

pub fn remove_track_in(base: &Path, uri: &str) -> Result<(), SpotifyError> {
    let _g = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut idx = load_index_in(base);
    idx.standalone.remove(uri);
    let still_in_col = idx
        .collections
        .values()
        .any(|c| c.track_uris.iter().any(|u| u == uri));
    if !still_in_col {
        idx.tracks.remove(uri);
        let _ = fs::remove_file(data_path_in(base, uri));
        let _ = fs::remove_file(format_path_in(base, uri));
    }
    save_index_in(base, &idx)
}

pub fn remove_track(uri: &str) -> Result<(), SpotifyError> {
    remove_track_in(&offline_dir(), uri)
}

pub fn remove_collection_in(base: &Path, uri: &str) -> Result<(), SpotifyError> {
    let _g = INDEX_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut idx = load_index_in(base);
    let Some(removed) = idx.collections.remove(uri) else {
        return Ok(());
    };
    for track_uri in removed.track_uris {
        if idx.standalone.contains(&track_uri) {
            continue;
        }
        let used_elsewhere = idx
            .collections
            .values()
            .any(|c| c.track_uris.iter().any(|u| u == &track_uri));
        if !used_elsewhere {
            idx.tracks.remove(&track_uri);
            let _ = fs::remove_file(data_path_in(base, &track_uri));
            let _ = fs::remove_file(format_path_in(base, &track_uri));
        }
    }
    save_index_in(base, &idx)
}

pub fn remove_collection(uri: &str) -> Result<(), SpotifyError> {
    remove_collection_in(&offline_dir(), uri)
}

pub fn total_bytes() -> u64 {
    let Ok(rd) = fs::read_dir(audio_dir_in(&offline_dir())) else {
        return 0;
    };
    rd.flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

pub fn has_any_downloads() -> bool {
    !load_index().tracks.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_roundtrip_and_collection_cleanup() {
        let dir = std::env::temp_dir().join(format!("spotirs-offline-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let t1 = Track {
            uri: "spotify:track:test1".into(),
            title: "Song One".into(),
            ..Default::default()
        };
        let t2 = Track {
            uri: "spotify:track:test2".into(),
            title: "Song Two".into(),
            ..Default::default()
        };
        let payload = vec![0x4fu8; 256];
        save_track_in(&dir, &t1, 2, &payload, true).unwrap();
        save_track_in(&dir, &t2, 2, &payload, false).unwrap();
        save_collection_in(
            &dir,
            OfflineCollection {
                uri: "spotify:playlist:p1".into(),
                title: "My Mix".into(),
                track_uris: vec![t1.uri.clone(), t2.uri.clone()],
                ..Default::default()
            },
        )
        .unwrap();

        assert!(open_audio_in(&dir, &t1.uri).is_some());
        assert!(open_audio_in(&dir, &t2.uri).is_some());
        remove_collection_in(&dir, "spotify:playlist:p1").unwrap();
        // t1 was standalone so it stays; t2 belonged only to p1 so it is removed.
        assert!(open_audio_in(&dir, &t1.uri).is_some());
        assert!(open_audio_in(&dir, &t2.uri).is_none());
        let _ = fs::remove_dir_all(&dir);
    }
}
