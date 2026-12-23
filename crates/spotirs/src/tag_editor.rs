//! Non-destructive Local File Tag & Cover Editor.
//! Stores user edits in `local_tags.json` so MP3/FLAC/OGG/WAV/M4A files are never corrupted
//! while immediately updating titles, artists, albums, and covers inside Spotirs.
use serde::{Deserialize, Serialize};
use spotirs_core::catalog::Track;
use spotirs_core::user_data;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalTagOverride {
    pub title: String,
    pub artist: String,
    pub album: String,
    #[serde(default)]
    pub cover_path: String,
}

#[derive(Default)]
pub struct TagEditorState {
    pub editing_uri: Option<String>,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_path: String,
    overrides: HashMap<String, LocalTagOverride>,
    loaded: bool,
}

fn store_path() -> PathBuf {
    user_data::data_dir().join("local_tags.json")
}

fn load_from(path: &Path) -> HashMap<String, LocalTagOverride> {
    fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_to(path: &Path, map: &HashMap<String, LocalTagOverride>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create dir: {e}"))?;
    }
    let bytes = serde_json::to_vec_pretty(map).map_err(|e| format!("json: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, bytes).map_err(|e| format!("write: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("rename: {e}"))?;
    Ok(())
}

impl TagEditorState {
    pub fn ensure_loaded(&mut self) {
        if !self.loaded {
            self.overrides = load_from(&store_path());
            self.loaded = true;
        }
    }

    pub fn open(&mut self, track: &Track) {
        self.ensure_loaded();
        let existing = self.overrides.get(&track.uri);
        self.editing_uri = Some(track.uri.clone());
        self.title = existing
            .map(|e| e.title.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| track.title.clone());
        self.artist = existing
            .map(|e| e.artist.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| track.artist_names.clone());
        self.album = existing
            .map(|e| e.album.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| track.album.as_ref().map(|a| a.name.clone()).unwrap_or_default());
        self.cover_path = existing.map(|e| e.cover_path.clone()).unwrap_or_default();
    }

    pub fn save_current(&mut self) -> Result<(), String> {
        let Some(uri) = self.editing_uri.clone() else {
            return Ok(());
        };
        self.ensure_loaded();
        self.overrides.insert(
            uri,
            LocalTagOverride {
                title: self.title.trim().to_string(),
                artist: self.artist.trim().to_string(),
                album: self.album.trim().to_string(),
                cover_path: self.cover_path.trim().to_string(),
            },
        );
        save_to(&store_path(), &self.overrides)?;
        self.editing_uri = None;
        Ok(())
    }

    pub fn cancel(&mut self) {
        self.editing_uri = None;
    }

    pub fn apply_to(&mut self, track: &mut Track) {
        self.ensure_loaded();
        if let Some(ov) = self.overrides.get(&track.uri) {
            if !ov.title.is_empty() {
                track.title = ov.title.clone();
            }
            if !ov.artist.is_empty() {
                track.artist_names = ov.artist.clone();
            }
            if !ov.album.is_empty() {
                if let Some(al) = &mut track.album {
                    al.name = ov.album.clone();
                } else {
                    track.album = Some(spotirs_core::catalog::AlbumRef {
                        uri: String::new(),
                        name: ov.album.clone(),
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_local_tag_overrides_cleanly() {
        let dir = std::env::temp_dir().join("spotirs-tag-editor-test");
        let path = dir.join("local_tags.json");
        let mut map = HashMap::new();
        map.insert(
            "spotirs:local:demo.flac".to_string(),
            LocalTagOverride {
                title: "My Song".into(),
                artist: "My Artist".into(),
                album: "My Album".into(),
                cover_path: "C:/cover.png".into(),
            },
        );
        save_to(&path, &map).unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded.get("spotirs:local:demo.flac").unwrap().title, "My Song");
        let _ = fs::remove_dir_all(&dir);
    }
}
