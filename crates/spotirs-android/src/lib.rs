//! Native Rust Android/Android TV engine library (`libspotirs_android.so`).
//! Compiled across all 4 ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) via `cargo-ndk`.
//! Shares Spotirs's AI memory engine, AutoEQ profiles, localization, and playback math with Desktop.
use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct AiMemory {
    #[serde(default)]
    user_name: String,
    #[serde(default)]
    notes: Vec<String>,
    #[serde(default)]
    recent_prompts: Vec<String>,
}

struct Engine {
    data_dir: PathBuf,
    memory: AiMemory,
}

static ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();

fn with_engine<F, R>(f: F) -> R
where
    F: FnOnce(&mut Engine) -> R,
{
    let lock = ENGINE.get_or_init(|| {
        Mutex::new(Engine {
            data_dir: PathBuf::from("/data/local/tmp"),
            memory: AiMemory::default(),
        })
    });
    let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

fn memory_path(dir: &PathBuf) -> PathBuf {
    dir.join("ai_memory.json")
}

fn save_memory(eng: &Engine) {
    let _ = fs::create_dir_all(&eng.data_dir);
    if let Ok(bytes) = serde_json::to_vec_pretty(&eng.memory) {
        let _ = fs::write(memory_path(&eng.data_dir), bytes);
    }
}

fn load_memory(dir: &PathBuf) -> AiMemory {
    fs::read(memory_path(dir))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn make_jstring(env: &JNIEnv, s: &str) -> jstring {
    env.new_string(s)
        .map(|j| j.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

fn get_string(env: &mut JNIEnv, s: JString) -> String {
    env.get_string(&s).map(|v| v.into()).unwrap_or_default()
}

#[derive(Serialize)]
struct AiResponse {
    action: &'static str,
    reply: String,
    target: String,
    value: i32,
}

fn extract_after<'a>(lower: &str, orig: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    for p in prefixes {
        if let Some(pos) = lower.find(p) {
            let start = pos + p.len();
            if start <= orig.len() {
                return Some(orig[start..].trim());
            }
        }
    }
    None
}

fn run_ai(prompt: &str, now_title: &str, now_artist: &str, eng: &mut Engine) -> AiResponse {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        let greet = if eng.memory.user_name.is_empty() {
            "Ne çalayım veya ne hatırlayayım?".to_string()
        } else {
            format!("Selam {}, ne çalayım?", eng.memory.user_name)
        };
        return AiResponse { action: "reply", reply: greet, target: String::new(), value: 0 };
    }
    let lower = trimmed.to_lowercase();
    eng.memory.recent_prompts.push(trimmed.to_string());
    if eng.memory.recent_prompts.len() > 40 {
        let d = eng.memory.recent_prompts.len() - 40;
        eng.memory.recent_prompts.drain(0..d);
    }

    if let Some(name) = extract_after(&lower, trimmed, &["ismim ", "adım ", "my name is "]) {
        let first = name.split_whitespace().next().unwrap_or(name).trim_matches(['.', ',', '!']);
        if !first.is_empty() {
            eng.memory.user_name = first.to_string();
            save_memory(eng);
            return AiResponse {
                action: "reply",
                reply: format!("Memnun oldum {}, artık seni hep hatırlayacağım.", eng.memory.user_name),
                target: String::new(),
                value: 0,
            };
        }
    }
    if let Some(note) = extract_after(&lower, trimmed, &["hatırla:", "bunu hatırla:", "remember:"]) {
        if !note.is_empty() {
            eng.memory.notes.push(note.to_string());
            if eng.memory.notes.len() > 30 {
                eng.memory.notes.remove(0);
            }
            save_memory(eng);
            return AiResponse {
                action: "reply",
                reply: format!("Not ettim: \"{note}\""),
                target: String::new(),
                value: 0,
            };
        }
    }
    if lower.contains("ne hatırlıyorsun") || lower.contains("hafıza") || lower.contains("about me") {
        let mut parts = Vec::new();
        if !eng.memory.user_name.is_empty() {
            parts.push(format!("Adın: {}", eng.memory.user_name));
        }
        if !eng.memory.notes.is_empty() {
            parts.push(format!("Notların: {}", eng.memory.notes.join(" · ")));
        }
        if !now_title.is_empty() {
            parts.push(format!("Çalan: {now_title} — {now_artist}"));
        }
        let reply = if parts.is_empty() {
            "Henüz not yok. 'ismim ...' veya 'hatırla: ...' yazabilirsin.".into()
        } else {
            parts.join(" | ")
        };
        return AiResponse { action: "reply", reply, target: String::new(), value: 0 };
    }
    if lower.contains("hafızayı temizle") || lower.contains("clear memory") {
        eng.memory.notes.clear();
        eng.memory.recent_prompts.clear();
        save_memory(eng);
        return AiResponse {
            action: "reply",
            reply: "Hafıza temizlendi.".into(),
            target: String::new(),
            value: 0,
        };
    }

    save_memory(eng);

    if lower.contains("durdur") || lower.contains("duraklat") || lower.contains("pause") || lower.contains("stop") {
        return AiResponse { action: "pause", reply: "Duraklatıldı.".into(), target: String::new(), value: 0 };
    }
    if lower.contains("devam") || lower.contains("resume") {
        return AiResponse { action: "resume", reply: "Devam ediliyor.".into(), target: String::new(), value: 0 };
    }
    if lower.contains("sonraki") || lower.contains("ileri") || lower.contains("next") || lower.contains("skip") {
        return AiResponse { action: "next", reply: "Sonraki parçaya geçildi.".into(), target: String::new(), value: 0 };
    }
    if lower.contains("önceki") || lower.contains("geri") || lower.contains("previous") || lower.contains("prev") {
        return AiResponse { action: "prev", reply: "Önceki parçaya geçildi.".into(), target: String::new(), value: 0 };
    }
    if lower.contains("ne çalıyor") || lower.contains("what's playing") || lower.contains("current song") {
        let reply = if now_title.is_empty() {
            "Şu an bir şarkı çalmıyor.".into()
        } else {
            format!("Çalıyor: {now_title} — {now_artist}")
        };
        return AiResponse { action: "reply", reply, target: String::new(), value: 0 };
    }

    let mut clean = trimmed.to_string();
    for sfx in [" çal", " oynat", " aç", " play"] {
        if clean.to_lowercase().ends_with(sfx) {
            clean.truncate(clean.len().saturating_sub(sfx.len()));
        }
    }
    let clean = clean.trim().to_string();
    AiResponse {
        action: "search",
        reply: format!("Aranıyor: {clean}"),
        target: clean,
        value: 0,
    }
}

fn match_auto_eq_label(device: &str) -> &'static str {
    let l = device.to_ascii_lowercase();
    if l.contains("wh-1000xm5") { "Sony WH-1000XM5" }
    else if l.contains("wh-1000xm4") { "Sony WH-1000XM4" }
    else if l.contains("airpods pro") { "Apple AirPods Pro" }
    else if l.contains("airpods max") { "Apple AirPods Max" }
    else if l.contains("airpods") { "Apple AirPods" }
    else if l.contains("hd 600") { "Sennheiser HD 600" }
    else if l.contains("dt 770") { "Beyerdynamic DT 770" }
    else if l.contains("dt 990") { "Beyerdynamic DT 990" }
    else if l.contains("quietcomfort") { "Bose QuietComfort" }
    else if l.contains("hyperx") { "HyperX Cloud" }
    else if l.contains("arctis") { "SteelSeries Arctis" }
    else if l.contains("beats") { "Beats (Balanced)" }
    else if l.contains("jbl") { "JBL" }
    else { "Flat (Default)" }
}

#[no_mangle]
pub extern "system" fn Java_io_github_velkchor_spotirs_NativeBridge_nativeInit(
    mut env: JNIEnv,
    _class: JClass,
    data_dir: JString,
) -> jstring {
    let dir = PathBuf::from(get_string(&mut env, data_dir));
    let info = with_engine(|eng| {
        eng.data_dir = dir.clone();
        eng.memory = load_memory(&dir);
        serde_json::json!({
            "version": env!("CARGO_PKG_VERSION"),
            "arch": std::env::consts::ARCH,
            "user_name": eng.memory.user_name,
            "notes_count": eng.memory.notes.len(),
            "languages": 81,
        })
        .to_string()
    });
    make_jstring(&env, &info)
}

#[no_mangle]
pub extern "system" fn Java_io_github_velkchor_spotirs_NativeBridge_nativeAiPrompt(
    mut env: JNIEnv,
    _class: JClass,
    prompt: JString,
    now_title: JString,
    now_artist: JString,
) -> jstring {
    let p = get_string(&mut env, prompt);
    let t = get_string(&mut env, now_title);
    let a = get_string(&mut env, now_artist);
    let json = with_engine(|eng| {
        let resp = run_ai(&p, &t, &a, eng);
        serde_json::to_string(&resp).unwrap_or_else(|_| "{}".into())
    });
    make_jstring(&env, &json)
}

#[no_mangle]
pub extern "system" fn Java_io_github_velkchor_spotirs_NativeBridge_nativeAutoEq(
    mut env: JNIEnv,
    _class: JClass,
    device_name: JString,
) -> jstring {
    let d = get_string(&mut env, device_name);
    make_jstring(&env, match_auto_eq_label(&d))
}

#[no_mangle]
pub extern "system" fn Java_io_github_velkchor_spotirs_NativeBridge_nativeVersion(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    make_jstring(&env, env!("CARGO_PKG_VERSION"))
}
