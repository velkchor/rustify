//! Persistent per-track personal notes, tags, and 1–5 star ratings.
use serde::{Deserialize, Serialize};
use spotirs_core::user_data;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TrackMeta {
    pub rating: u8, // 0 = unrated, 1..=5 stars
    pub note: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TrackNotesStore {
    pub items: HashMap<String, TrackMeta>,
}

fn store_path() -> PathBuf {
    user_data::data_dir().join("track_notes.json")
}

impl TrackNotesStore {
    pub fn load() -> Self {
        std::fs::read_to_string(store_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let p = store_path();
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(p, json);
        }
    }

    pub fn get(&self, uri: &str) -> TrackMeta {
        self.items.get(uri).cloned().unwrap_or_default()
    }

    pub fn set_rating(&mut self, uri: &str, rating: u8) {
        let entry = self.items.entry(uri.to_string()).or_default();
        entry.rating = rating.min(5);
        self.prune_if_empty(uri);
    }

    pub fn set_note(&mut self, uri: &str, note: &str) {
        let entry = self.items.entry(uri.to_string()).or_default();
        entry.note = note.trim().to_string();
        self.prune_if_empty(uri);
    }

    pub fn set_tags_csv(&mut self, uri: &str, csv: &str) {
        let entry = self.items.entry(uri.to_string()).or_default();
        entry.tags = csv
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        self.prune_if_empty(uri);
    }

    fn prune_if_empty(&mut self, uri: &str) {
        if let Some(m) = self.items.get(uri) {
            if m.rating == 0 && m.note.is_empty() && m.tags.is_empty() {
                self.items.remove(uri);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rating_note_and_tags_roundtrip_and_prune() {
        let mut s = TrackNotesStore::default();
        s.set_rating("spotify:track:1", 5);
        s.set_note("spotify:track:1", "late night drive");
        s.set_tags_csv("spotify:track:1", "chill, synth, ");
        let m = s.get("spotify:track:1");
        assert_eq!(m.rating, 5);
        assert_eq!(m.note, "late night drive");
        assert_eq!(m.tags, vec!["chill", "synth"]);

        s.set_rating("spotify:track:1", 0);
        s.set_note("spotify:track:1", "");
        s.set_tags_csv("spotify:track:1", "");
        assert!(!s.items.contains_key("spotify:track:1"));
    }
}
