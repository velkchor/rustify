//! Ultra-lightweight Local Spotify-aware AI Assistant.
//! - Zero bloat default engine: ~0 MB extra RAM, <1ms latency, works on every PC.
//! - Understands Turkish & English natural commands (play/çal, pause/durdur, skip/geç,
//!   previous/geri, volume/ses, shuffle/karıştır, repeat/tekrar, folders/klasörler, playlists/listeler).
//! - Optional hook for ultra-tiny local Ollama models (`qwen2.5:0.5b` / `smollm2:135m`)
//!   if the user enables it and Ollama is running at `127.0.0.1:11434`.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiAction {
    Reply(String),
    Pause,
    Resume,
    Next,
    Previous,
    SetVolume(u8),
    AdjustVolume(i16),
    ToggleMute,
    ToggleShuffle,
    CycleRepeat,
    PlayLibraryMatch { uri: String, name: String },
    SearchAndPlay(String),
    OpenRoute(String),
}

#[derive(Clone, Debug, Default)]
pub struct AiContext {
    pub now_title: String,
    pub now_artist: String,
    pub playing: bool,
    pub volume_pct: u8,
    pub shuffle: bool,
    /// `(uri, name, is_folder)` from the user's Spotify Library.
    pub library: Vec<(String, String, bool)>,
}

/// Instant local intent parser + library-aware assistant (Turkish & English).
pub fn handle_prompt(raw: &str, ctx: &AiContext) -> AiAction {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return AiAction::Reply("Ne çalayım veya ne yapmamı istersin?".into());
    }
    let lower = trimmed.to_lowercase();

    // 1. Playback transport controls
    if matches_any(&lower, &["durdur", "duraklat", "pause", "stop"]) {
        return AiAction::Pause;
    }
    if matches_any(&lower, &["devam", "sürdür", "resume", "unpause"]) {
        return AiAction::Resume;
    }
    if matches_any(&lower, &["sonraki", "ileri", "atla", "geç", "next", "skip"]) {
        return AiAction::Next;
    }
    if matches_any(&lower, &["önceki", "geri", "previous", "prev", "back"]) {
        return AiAction::Previous;
    }
    if matches_any(&lower, &["sessiz", "sustur", "mute"]) {
        return AiAction::ToggleMute;
    }
    if matches_any(&lower, &["karıştır", "shuffle"]) {
        return AiAction::ToggleShuffle;
    }
    if matches_any(&lower, &["tekrar", "repeat", "loop"]) {
        return AiAction::CycleRepeat;
    }

    // 2. Volume controls
    if lower.contains("ses") || lower.contains("volume") || lower.contains("vol") {
        if let Some(num) = extract_percent(&lower) {
            return AiAction::SetVolume(num.min(100));
        }
        if matches_any(&lower, &["kıs", "azalt", "düşür", "down", "lower", "quieter"]) {
            return AiAction::AdjustVolume(-15);
        }
        if matches_any(&lower, &["aç", "artır", "yükselt", "up", "louder", "raise"]) {
            return AiAction::AdjustVolume(15);
        }
        return AiAction::Reply(format!("Ses şu an %{}", ctx.volume_pct));
    }

    // 3. Status / Library inspection
    if matches_any(&lower, &["ne çalıyor", "bu şarkı ne", "what's playing", "now playing", "current song"]) {
        if ctx.now_title.is_empty() {
            return AiAction::Reply("Şu an bir şarkı çalmıyor.".into());
        }
        let state = if ctx.playing { "Çalıyor" } else { "Duraklatıldı" };
        let shuf = if ctx.shuffle { " · Karıştır açık" } else { "" };
        return AiAction::Reply(format!("{state}: {} — {}{shuf}", ctx.now_title, ctx.now_artist));
    }
    if matches_any(&lower, &["klasör", "folder"]) && !lower.contains("çal") && !lower.contains("aç") && !lower.contains("play") {
        let folders: Vec<&str> = ctx
            .library
            .iter()
            .filter(|(_, _, is_f)| *is_f)
            .map(|(_, n, _)| n.as_str())
            .collect();
        if folders.is_empty() {
            return AiAction::Reply("Kitaplığında henüz klasör yok.".into());
        }
        return AiAction::Reply(format!("Klasörlerin ({}): {}", folders.len(), folders.join(", ")));
    }
    if matches_any(&lower, &["listeler", "çalma listelerim", "playlists", "my playlists"]) {
        let pls: Vec<&str> = ctx
            .library
            .iter()
            .filter(|(_, _, is_f)| !*is_f)
            .take(12)
            .map(|(_, n, _)| n.as_str())
            .collect();
        if pls.is_empty() {
            return AiAction::Reply("Henüz çalma listesi yüklenmedi.".into());
        }
        return AiAction::Reply(format!("Listelerin: {}", pls.join(", ")));
    }

    // 4. Direct match against user's playlists / folders
    let clean_query = strip_play_verbs(trimmed);
    let q_low = clean_query.to_lowercase();
    if !q_low.is_empty() {
        if let Some((uri, name, _)) = ctx
            .library
            .iter()
            .find(|(_, name, _)| {
                let nl = name.to_lowercase();
                !nl.is_empty() && (nl == q_low || nl.contains(&q_low) || q_low.contains(&nl))
            })
        {
            return AiAction::PlayLibraryMatch {
                uri: uri.clone(),
                name: name.clone(),
            };
        }
    }

    // 5. Quick navigation shortcuts
    if matches_any(&lower, &["wrapped", "istatistik", "stats"]) {
        return AiAction::OpenRoute("stats".into());
    }
    if matches_any(&lower, &["ayar", "settings"]) {
        return AiAction::OpenRoute("settings".into());
    }
    if matches_any(&lower, &["indirilen", "downloads"]) {
        return AiAction::OpenRoute("downloads".into());
    }
    if matches_any(&lower, &["podcast"]) {
        return AiAction::OpenRoute("podcasts".into());
    }

    // 6. Default: search Spotify and play first matching track
    let target = if clean_query.is_empty() {
        trimmed.to_string()
    } else {
        clean_query
    };
    AiAction::SearchAndPlay(target)
}

fn matches_any(text: &str, keys: &[&str]) -> bool {
    keys.iter().any(|k| text.contains(k))
}

fn extract_percent(text: &str) -> Option<u8> {
    let digits: String = text.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u8>().ok()
}

fn strip_play_verbs(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for suffix in [" çal", " oynat", " aç", " play", " çalsana", " dinle"] {
        if s.to_lowercase().ends_with(suffix) {
            let cut = s.len().saturating_sub(suffix.len());
            s.truncate(cut);
        }
    }
    for prefix in ["play ", "çal ", "oynat ", "aç ", "dinle "] {
        if s.to_lowercase().starts_with(prefix) {
            s = s[prefix.len()..].to_string();
        }
    }
    s.trim().to_string()
}

/// Optional tiny local Ollama fallback (`qwen2.5:0.5b` / `smollm2:135m`) on `127.0.0.1:11434`.
/// Returns `None` silently if Ollama isn't installed or running, so the app stays zero-bloat.
#[allow(dead_code)]
pub async fn ask_ollama_tiny(model: &str, prompt: &str, ctx: &AiContext) -> Option<String> {
    let model = if model.trim().is_empty() {
        "qwen2.5:0.5b"
    } else {
        model.trim()
    };
    let sys = format!(
        "You are Spotirs local music assistant. Now playing: {} - {}. Volume: {}%. Folders: {}. Reply briefly in the user's language.",
        ctx.now_title,
        ctx.now_artist,
        ctx.volume_pct,
        ctx.library
            .iter()
            .filter(|(_, _, f)| *f)
            .map(|(_, n, _)| n.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;
    let resp = client
        .post("http://127.0.0.1:11434/api/generate")
        .json(&serde_json::json!({
            "model": model,
            "system": sys,
            "prompt": prompt,
            "stream": false
        }))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: serde_json::Value = resp.json().await.ok()?;
    v.get("response").and_then(|s| s.as_str()).map(|s| s.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_ctx() -> AiContext {
        AiContext {
            now_title: "Starboy".into(),
            now_artist: "The Weeknd".into(),
            playing: true,
            volume_pct: 65,
            shuffle: false,
            library: vec![
                ("spotify:user:me:folder:1".into(), "doggydoggy".into(), true),
                ("spotify:playlist:abc".into(), "Gece Modu".into(), false),
            ],
        }
    }

    #[test]
    fn parses_turkish_and_english_spotify_commands() {
        let ctx = sample_ctx();
        assert_eq!(handle_prompt("şarkıyı durdur", &ctx), AiAction::Pause);
        assert_eq!(handle_prompt("resume", &ctx), AiAction::Resume);
        assert_eq!(handle_prompt("sonraki şarkıya geç", &ctx), AiAction::Next);
        assert_eq!(handle_prompt("geri al", &ctx), AiAction::Previous);
        assert_eq!(handle_prompt("sesi 40 yap", &ctx), AiAction::SetVolume(40));
        assert_eq!(handle_prompt("sesi kıs", &ctx), AiAction::AdjustVolume(-15));
        assert_eq!(handle_prompt("sesi aç", &ctx), AiAction::AdjustVolume(15));
        assert_eq!(
            handle_prompt("doggydoggy aç", &ctx),
            AiAction::PlayLibraryMatch {
                uri: "spotify:user:me:folder:1".into(),
                name: "doggydoggy".into(),
            }
        );
        assert_eq!(
            handle_prompt("Daft Punk Get Lucky çal", &ctx),
            AiAction::SearchAndPlay("Daft Punk Get Lucky".into())
        );
        if let AiAction::Reply(msg) = handle_prompt("klasörlerim", &ctx) {
            assert!(msg.contains("doggydoggy"));
        } else {
            panic!("expected Reply with folders");
        }
    }
}
