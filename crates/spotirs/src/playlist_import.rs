//! Playlist importer for M3U/M3U8, PLS, XSPF, YouTube Music CSV/JSON, and Apple Music TSV/XML.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportedEntry {
    pub title: String,
    pub artist: String,
    pub spotify_uri: Option<String>,
}

pub fn parse_playlist_text(filename: &str, content: &str) -> Vec<ImportedEntry> {
    let lower = filename.to_ascii_lowercase();
    if lower.ends_with(".pls") || content.trim_start().starts_with("[playlist]") {
        parse_pls(content)
    } else if lower.ends_with(".xspf") || content.contains("<trackList") {
        parse_xspf(content)
    } else if lower.ends_with(".m3u")
        || lower.ends_with(".m3u8")
        || content.contains("#EXTINF")
    {
        parse_m3u(content)
    } else if lower.ends_with(".csv") || lower.ends_with(".tsv") {
        parse_delimited(content)
    } else if content.trim_start().starts_with('[') || content.trim_start().starts_with('{') {
        parse_ytm_json(content)
    } else {
        parse_m3u(content)
    }
}

fn parse_m3u(text: &str) -> Vec<ImportedEntry> {
    let mut out = Vec::new();
    let mut pending: Option<(String, String)> = None;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(meta) = line.strip_prefix("#EXTINF:") {
            let label = meta.split_once(',').map(|(_, r)| r).unwrap_or(meta).trim();
            let (artist, title) = label
                .split_once(" - ")
                .map(|(a, t)| (a.trim().to_string(), t.trim().to_string()))
                .unwrap_or_else(|| (String::new(), label.to_string()));
            pending = Some((artist, title));
        } else if line.starts_with('#') {
            continue;
        } else {
            let uri = line.starts_with("spotify:track:").then(|| line.to_string());
            if let Some((artist, title)) = pending.take() {
                out.push(ImportedEntry { title, artist, spotify_uri: uri });
            } else {
                let title = line
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or(line)
                    .to_string();
                out.push(ImportedEntry { title, artist: String::new(), spotify_uri: uri });
            }
        }
    }
    out
}

fn parse_pls(text: &str) -> Vec<ImportedEntry> {
    let mut titles = std::collections::BTreeMap::<u32, String>::new();
    let mut files = std::collections::BTreeMap::<u32, String>::new();
    for line in text.lines().map(str::trim) {
        if let Some((k, v)) = line.split_once('=') {
            if let Some(n) = k.strip_prefix("Title").and_then(|s| s.parse::<u32>().ok()) {
                titles.insert(n, v.trim().to_string());
            } else if let Some(n) = k.strip_prefix("File").and_then(|s| s.parse::<u32>().ok()) {
                files.insert(n, v.trim().to_string());
            }
        }
    }
    let mut keys: Vec<u32> = titles.keys().chain(files.keys()).copied().collect();
    keys.sort_unstable();
    keys.dedup();
    keys.into_iter()
        .map(|k| {
            let raw = titles
                .get(&k)
                .cloned()
                .or_else(|| files.get(&k).cloned())
                .unwrap_or_default();
            let (artist, title) = raw
                .split_once(" - ")
                .map(|(a, t)| (a.trim().to_string(), t.trim().to_string()))
                .unwrap_or_else(|| (String::new(), raw));
            let uri = files
                .get(&k)
                .filter(|f| f.starts_with("spotify:track:"))
                .cloned();
            ImportedEntry { title, artist, spotify_uri: uri }
        })
        .filter(|e| !e.title.is_empty())
        .collect()
}

fn xml_tag(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = block.find(&open)? + open.len();
    let end = block[start..].find(&close)? + start;
    Some(block[start..end].trim().to_string())
}

fn parse_xspf(text: &str) -> Vec<ImportedEntry> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(s) = rest.find("<track>") {
        let after = &rest[s + 7..];
        let Some(e) = after.find("</track>") else { break };
        let block = &after[..e];
        let title = xml_tag(block, "title").unwrap_or_default();
        let artist = xml_tag(block, "creator").unwrap_or_default();
        let loc = xml_tag(block, "location").filter(|l| l.starts_with("spotify:track:"));
        if !title.is_empty() {
            out.push(ImportedEntry { title, artist, spotify_uri: loc });
        }
        rest = &after[e + 8..];
    }
    out
}

fn parse_delimited(text: &str) -> Vec<ImportedEntry> {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let Some(header) = lines.next() else { return Vec::new() };
    let delim = if header.contains('\t') { '\t' } else { ',' };
    let cols: Vec<String> = header.split(delim).map(|s| s.trim().trim_matches('"').to_ascii_lowercase()).collect();
    let title_idx = cols.iter().position(|c| c.contains("title") || c.contains("name") || c == "track");
    let artist_idx = cols.iter().position(|c| c.contains("artist") || c.contains("author"));
    let uri_idx = cols.iter().position(|c| c.contains("uri"));
    let mut out = Vec::new();
    for line in lines {
        let cells: Vec<&str> = line.split(delim).map(|s| s.trim().trim_matches('"')).collect();
        let title = title_idx.and_then(|i| cells.get(i)).copied().unwrap_or("").to_string();
        if title.is_empty() {
            continue;
        }
        let artist = artist_idx.and_then(|i| cells.get(i)).copied().unwrap_or("").to_string();
        let uri = uri_idx
            .and_then(|i| cells.get(i))
            .filter(|u| u.starts_with("spotify:track:"))
            .map(|u| u.to_string());
        out.push(ImportedEntry { title, artist, spotify_uri: uri });
    }
    out
}

fn parse_ytm_json(text: &str) -> Vec<ImportedEntry> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let arr = val
        .as_array()
        .or_else(|| val.get("tracks").and_then(|t| t.as_array()));
    let Some(items) = arr else { return Vec::new() };
    items
        .iter()
        .filter_map(|it| {
            let title = it.get("title").or_else(|| it.get("name"))?.as_str()?.trim();
            if title.is_empty() {
                return None;
            }
            let artist = it
                .get("artist")
                .or_else(|| it.get("author"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let spotify_uri = it
                .get("uri")
                .and_then(|v| v.as_str())
                .filter(|u| u.starts_with("spotify:track:"))
                .map(|u| u.to_string());
            Some(ImportedEntry {
                title: title.to_string(),
                artist,
                spotify_uri,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_m3u_pls_xspf_csv_and_json() {
        let m3u = "#EXTM3U\n#EXTINF:200,Daft Punk - One More Time\nspotify:track:abc\n";
        assert_eq!(parse_playlist_text("list.m3u8", m3u)[0].artist, "Daft Punk");

        let pls = "[playlist]\nFile1=song.mp3\nTitle1=Radiohead - Creep\n";
        assert_eq!(parse_playlist_text("list.pls", pls)[0].title, "Creep");

        let xspf = "<trackList><track><title>Numb</title><creator>Linkin Park</creator></track></trackList>";
        assert_eq!(parse_playlist_text("list.xspf", xspf)[0].artist, "Linkin Park");

        let tsv = "Name\tArtist\nBlinding Lights\tThe Weeknd\n";
        assert_eq!(parse_playlist_text("apple.tsv", tsv)[0].title, "Blinding Lights");

        let ytm = r#"[{"title":"Believer","artist":"Imagine Dragons"}]"#;
        assert_eq!(parse_playlist_text("ytm.json", ytm)[0].artist, "Imagine Dragons");
    }
}
