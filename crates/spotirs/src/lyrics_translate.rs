//! Dual-language synced lyrics translation + automatic romanization (Romaji/Pinyin/Cyrillic/etc.)
//! with in-memory & disk caching.
use serde::{Deserialize, Serialize};
use spotirs_core::user_data;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TranslatedLyrics {
    pub track_uri: String,
    pub target_lang: String,
    #[serde(default)]
    pub source_lang: String,
    /// Aligned 1:1 with `Lyrics.lines`. Empty string means omit subtitle (e.g., identical or instrumental).
    pub lines: Vec<String>,
    /// Optional romanized reading aligned 1:1 with `Lyrics.lines` (populated for non-Latin scripts).
    #[serde(default)]
    pub romanized: Vec<String>,
}

#[derive(Default)]
pub struct TranslationCache {
    pub entries: HashMap<(String, String), TranslatedLyrics>,
    pub pending: HashSet<(String, String)>,
    pub failed: HashSet<(String, String)>,
}

impl TranslationCache {
    pub fn get(&self, uri: &str, lang: &str) -> Option<&TranslatedLyrics> {
        self.entries.get(&(uri.to_string(), lang.to_string()))
    }

    pub fn needs_fetch(&self, uri: &str, lang: &str) -> bool {
        let key = (uri.to_string(), lang.to_string());
        !self.entries.contains_key(&key)
            && !self.pending.contains(&key)
            && !self.failed.contains(&key)
    }

    pub fn mark_pending(&mut self, uri: &str, lang: &str) {
        self.pending.insert((uri.to_string(), lang.to_string()));
    }

    pub fn insert(&mut self, data: TranslatedLyrics) {
        let key = (data.track_uri.clone(), data.target_lang.clone());
        self.pending.remove(&key);
        self.failed.remove(&key);
        self.entries.insert(key, data);
    }

    pub fn mark_failed(&mut self, uri: &str, lang: &str) {
        let key = (uri.to_string(), lang.to_string());
        self.pending.remove(&key);
        self.failed.insert(key);
    }
}

fn cache_file(uri: &str, lang: &str) -> PathBuf {
    let safe_uri: String = uri
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let safe_lang: String = lang
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
        .collect();
    user_data::data_dir()
        .join("lyrics_cache")
        .join(format!("{safe_uri}__{safe_lang}.json"))
}

pub fn load_disk_cache(uri: &str, lang: &str) -> Option<TranslatedLyrics> {
    let bytes = fs::read(cache_file(uri, lang)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn save_disk_cache(data: &TranslatedLyrics) {
    let path = cache_file(&data.track_uri, &data.target_lang);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(bytes) = serde_json::to_vec(data) {
        let _ = fs::write(path, bytes);
    }
}

fn normalize_google_lang(code: &str) -> &str {
    match code {
        "zh" => "zh-CN",
        "zh-TW" | "zh-tw" => "zh-TW",
        "he" => "iw",
        "no" => "no",
        other => other,
    }
}

fn same_text(a: &str, b: &str) -> bool {
    let norm = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let na = norm(a);
    let nb = norm(b);
    !na.is_empty() && na == nb
}

fn has_non_latin_script(s: &str) -> bool {
    s.chars().any(|c| {
        let cp = c as u32;
        // CJK, Hiragana, Katakana, Hangul, Cyrillic, Arabic, Hebrew, Greek, Devanagari, Thai, etc.
        (0x0370..=0x06FF).contains(&cp)
            || (0x0900..=0x109F).contains(&cp)
            || (0x1100..=0x11FF).contains(&cp)
            || (0x3040..=0x30FF).contains(&cp)
            || (0x4E00..=0x9FFF).contains(&cp)
            || (0xAC00..=0xD7AF).contains(&cp)
    })
}

/// Splits non-empty lyric lines into character-bounded batches so a whole song translates in 1-2 requests.
pub fn build_batches(lines: &[String], max_chars: usize) -> Vec<Vec<(usize, String)>> {
    let mut batches: Vec<Vec<(usize, String)>> = Vec::new();
    let mut cur: Vec<(usize, String)> = Vec::new();
    let mut cur_len = 0usize;

    for (idx, raw) in lines.iter().enumerate() {
        let clean = raw.replace(['\r', '\n'], " ").trim().to_string();
        if clean.is_empty() || clean == "♪" || clean == "♫" {
            continue;
        }
        let add = clean.len() + 2;
        if !cur.is_empty() && cur_len + add > max_chars {
            batches.push(std::mem::take(&mut cur));
            cur_len = 0;
        }
        cur_len += add;
        cur.push((idx, clean));
    }
    if !cur.is_empty() {
        batches.push(cur);
    }
    batches
}

/// Parses Google Translate `client=gtx` JSON array (`[ [ [trans, orig, ...], ... ], ..., src_lang ]`).
pub fn parse_gtx_response(body: &str) -> Result<(String, String, String), String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| format!("json: {e}"))?;
    let sentences = v
        .get(0)
        .and_then(|x| x.as_array())
        .ok_or_else(|| "missing translation array".to_string())?;
    let mut translated = String::new();
    let mut romanized = String::new();
    for seg in sentences {
        if let Some(t) = seg.get(0).and_then(|x| x.as_str()) {
            translated.push_str(t);
        }
        if let Some(rm) = seg.get(3).and_then(|x| x.as_str()) {
            romanized.push_str(rm);
        }
    }
    let src = v
        .get(2)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    Ok((translated, romanized, src))
}

fn align_batch_lines(expected: usize, raw: &str) -> Vec<String> {
    let normalized = raw.replace("\r\n", "\n");
    let parts: Vec<String> = normalized.split('\n').map(|s| s.trim().to_string()).collect();
    if parts.len() == expected {
        return parts;
    }
    if parts.len() > expected {
        let non_empty: Vec<String> = parts.iter().filter(|s| !s.is_empty()).cloned().collect();
        if non_empty.len() == expected {
            return non_empty;
        }
        // Collapse trailing wrapped segments into the final line so indices stay aligned.
        let mut out = non_empty;
        if out.len() > expected && expected > 0 {
            let tail = out.split_off(expected - 1).join(" ");
            out.push(tail);
            return out;
        }
    }
    let mut out = vec![String::new(); expected];
    for (i, p) in parts.into_iter().take(expected).enumerate() {
        out[i] = p;
    }
    out
}

/// Translates all lines of a song asynchronously, using disk cache first.
pub async fn translate_song_lyrics(
    track_uri: String,
    target_lang: String,
    originals: Vec<String>,
) -> Result<TranslatedLyrics, String> {
    if let Some(cached) = load_disk_cache(&track_uri, &target_lang) {
        if cached.lines.len() == originals.len() {
            return Ok(cached);
        }
    }
    let tl = normalize_google_lang(&target_lang);
    let batches = build_batches(&originals, 1400);
    let mut translated_lines = vec![String::new(); originals.len()];
    let mut romanized_lines = vec![String::new(); originals.len()];
    let mut detected_src = String::new();

    if batches.is_empty() {
        return Ok(TranslatedLyrics {
            track_uri,
            target_lang,
            source_lang: String::new(),
            lines: translated_lines,
            romanized: romanized_lines,
        });
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent("Mozilla/5.0")
        .build()
        .map_err(|e| format!("http client: {e}"))?;

    for batch in batches {
        let joined: String = batch
            .iter()
            .map(|(_, s)| s.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let resp = client
            .get("https://translate.googleapis.com/translate_a/single")
            .query(&[
                ("client", "gtx"),
                ("sl", "auto"),
                ("tl", tl),
                ("dt", "t"),
                ("dt", "rm"),
                ("q", joined.as_str()),
            ])
            .send()
            .await
            .map_err(|e| format!("translate request: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("translate HTTP {}", resp.status().as_u16()));
        }
        let body = resp.text().await.map_err(|e| format!("translate read: {e}"))?;
        let (tr_text, rm_text, src) = parse_gtx_response(&body)?;
        if detected_src.is_empty() && !src.is_empty() {
            detected_src = src;
        }
        let tr_parts = align_batch_lines(batch.len(), &tr_text);
        let rm_parts = if rm_text.trim().is_empty() {
            vec![String::new(); batch.len()]
        } else {
            align_batch_lines(batch.len(), &rm_text)
        };
        for ((orig_idx, orig_text), (tr_line, rm_line)) in batch
            .into_iter()
            .zip(tr_parts.into_iter().zip(rm_parts.into_iter()))
        {
            if !same_text(&orig_text, &tr_line) {
                translated_lines[orig_idx] = tr_line;
            }
            if has_non_latin_script(&orig_text) && !rm_line.is_empty() && !same_text(&orig_text, &rm_line) {
                romanized_lines[orig_idx] = rm_line;
            }
        }
    }

    let result = TranslatedLyrics {
        track_uri,
        target_lang,
        source_lang: detected_src,
        lines: translated_lines,
        romanized: romanized_lines,
    };
    save_disk_cache(&result);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_batches_preserving_line_indices_and_skipping_blanks() {
        let lines = vec![
            "Hello world".into(),
            "   ".into(),
            "♪".into(),
            "Second line".into(),
            "Third line".into(),
        ];
        let batches = build_batches(&lines, 25);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0][0], (0, "Hello world".into()));
        assert_eq!(batches[1][0], (3, "Second line".into()));
        assert_eq!(batches[1][1], (4, "Third line".into()));
    }

    #[test]
    fn parses_google_gtx_translation_and_romanization() {
        let sample = r#"[
          [
            ["Merhaba dünya\n", "こんにちは世界\n", null, null, 10],
            ["İyi geceler", "おやすみ", null, null, 10],
            [null, null, null, "Konnichiwa sekai\nOyasumi"]
          ],
          null,
          "ja"
        ]"#;
        let (tr, rm, src) = parse_gtx_response(sample).unwrap();
        assert_eq!(src, "ja");
        assert_eq!(align_batch_lines(2, &tr), vec!["Merhaba dünya", "İyi geceler"]);
        assert_eq!(align_batch_lines(2, &rm), vec!["Konnichiwa sekai", "Oyasumi"]);
        // Verify CRLF + stray blank line drift is absorbed cleanly
        assert_eq!(
            align_batch_lines(2, "Birinci satır\r\n\r\nİkinci satır"),
            vec!["Birinci satır", "İkinci satır"]
        );
        assert!(has_non_latin_script("こんにちは世界"));
        assert!(!has_non_latin_script("Hello world"));
    }

    #[test]
    fn detects_identical_lines_to_avoid_redundant_subtitles() {
        assert!(same_text("Yeah, yeah!", "yeah yeah"));
        assert!(!same_text("Hello world", "Merhaba dünya"));
    }
}
