//! Localhost OBS / Twitch / Stream Overlay HTTP server (default: http://localhost:9999/overlay).
//! Binds strictly to `127.0.0.1:<port>` with zero external web framework overhead.
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, RwLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

pub const DEFAULT_OBS_PORT: u16 = 9999;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SongRequest {
    pub query: String,
    pub user: String,
    pub priority: bool,
}

#[derive(Default)]
pub struct SrState {
    pub enabled: bool,
    pub blacklist: Vec<String>,
    pub queue: VecDeque<SongRequest>,
    pub recent: VecDeque<SongRequest>,
}

impl SrState {
    pub fn is_blacklisted(&self, q: &str) -> bool {
        let lower = q.to_ascii_lowercase();
        self.blacklist
            .iter()
            .map(|b| b.trim().to_ascii_lowercase())
            .filter(|b| !b.is_empty())
            .any(|b| lower.contains(&b))
    }

    pub fn enqueue(&mut self, req: SongRequest) -> Result<usize, &'static str> {
        if !self.enabled {
            return Err("Song requests are disabled.");
        }
        if req.query.trim().is_empty() {
            return Err("Usage: !sr <song name or link>");
        }
        if self.is_blacklisted(&req.query) {
            return Err("That song or keyword is blacklisted.");
        }
        if self.queue.len() >= 50 {
            return Err("Song request queue is full.");
        }
        if req.priority {
            let insert_at = self.queue.iter().position(|r| !r.priority).unwrap_or(self.queue.len());
            self.queue.insert(insert_at, req);
            Ok(insert_at + 1)
        } else {
            self.queue.push_back(req);
            Ok(self.queue.len())
        }
    }
}

fn parse_query_params(raw_path: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let Some((_, qs)) = raw_path.split_once('?') else {
        return map;
    };
    for pair in qs.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(k.to_ascii_lowercase(), url_decode(v));
        }
    }
    map
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct ObsNowPlaying {
    pub playing: bool,
    pub paused: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: String,
    pub uri: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub accent: String,
    pub lyric: String,
    pub translated_lyric: String,
    pub style: String,
    pub updated_at_ms: u64,
}

pub struct ObsServer {
    state: Arc<RwLock<ObsNowPlaying>>,
    sr: Arc<RwLock<SrState>>,
    controls: Arc<RwLock<VecDeque<String>>>,
    song_template: Arc<RwLock<String>>,
    status: Arc<RwLock<String>>,
    port: u16,
    enabled: bool,
    task: Option<JoinHandle<()>>,
}

impl Default for ObsServer {
    fn default() -> Self {
        Self {
            state: Arc::new(RwLock::new(ObsNowPlaying::default())),
            sr: Arc::new(RwLock::new(SrState::default())),
            controls: Arc::new(RwLock::new(VecDeque::new())),
            song_template: Arc::new(RwLock::new("Now playing: {title} — {artist}".into())),
            status: Arc::new(RwLock::new(String::new())),
            port: DEFAULT_OBS_PORT,
            enabled: false,
            task: None,
        }
    }
}

impl ObsServer {
    pub fn sync_config(&mut self, enabled: bool, port: u16) {
        let port = if port < 1024 { DEFAULT_OBS_PORT } else { port };
        if self.enabled == enabled && self.port == port && (!enabled || self.task.is_some()) {
            return;
        }
        self.stop();
        self.enabled = enabled;
        self.port = port;
        if enabled {
            let state = self.state.clone();
            let sr = self.sr.clone();
            let controls = self.controls.clone();
            let song_template = self.song_template.clone();
            let status = self.status.clone();
            self.task = Some(tokio::spawn(async move {
                run_server(port, state, sr, controls, song_template, status).await;
            }));
        }
    }

    pub fn set_song_template(&self, tpl: &str) {
        if let Ok(mut g) = self.song_template.write() {
            *g = if tpl.trim().is_empty() {
                "Now playing: {title} — {artist}".into()
            } else {
                tpl.trim().to_string()
            };
        }
    }

    pub fn drain_control(&self) -> Option<String> {
        self.controls.write().ok()?.pop_front()
    }

    pub fn sync_sr(&self, enabled: bool, blacklist_csv: &str) {
        if let Ok(mut g) = self.sr.write() {
            g.enabled = enabled;
            g.blacklist = blacklist_csv
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }
    }

    pub fn drain_song_request(&self) -> Option<SongRequest> {
        let mut g = self.sr.write().ok()?;
        let req = g.queue.pop_front()?;
        g.recent.push_front(req.clone());
        g.recent.truncate(15);
        Some(req)
    }

    pub fn sr_queue_len(&self) -> usize {
        self.sr.read().map(|g| g.queue.len()).unwrap_or(0)
    }

    pub fn update(&self, next: ObsNowPlaying) {
        if let Ok(mut guard) = self.state.write() {
            *guard = next;
        }
    }

    pub fn status(&self) -> String {
        self.status
            .read()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    pub fn overlay_url(&self) -> String {
        format!("http://localhost:{}/overlay", self.port)
    }

    pub fn stop(&mut self) {
        if let Some(t) = self.task.take() {
            t.abort();
        }
        self.enabled = false;
        if let Ok(mut s) = self.status.write() {
            s.clear();
        }
    }
}

impl Drop for ObsServer {
    fn drop(&mut self) {
        self.stop();
    }
}

async fn run_server(
    port: u16,
    state: Arc<RwLock<ObsNowPlaying>>,
    sr: Arc<RwLock<SrState>>,
    controls: Arc<RwLock<VecDeque<String>>>,
    song_template: Arc<RwLock<String>>,
    status: Arc<RwLock<String>>,
) {
    let addr = format!("127.0.0.1:{port}");
    let listener = match TcpListener::bind(&addr).await {
        Ok(l) => {
            if let Ok(mut s) = status.write() {
                *s = format!("Running at http://localhost:{port}/overlay");
            }
            l
        }
        Err(e) => {
            if let Ok(mut s) = status.write() {
                *s = format!("Port {port} unavailable: {e}");
            }
            return;
        }
    };
    serve_listener(listener, state, sr, controls, song_template).await;
}

async fn serve_listener(
    listener: TcpListener,
    state: Arc<RwLock<ObsNowPlaying>>,
    sr: Arc<RwLock<SrState>>,
    controls: Arc<RwLock<VecDeque<String>>>,
    song_template: Arc<RwLock<String>>,
) {
    loop {
        let Ok((mut stream, _)) = listener.accept().await else {
            break;
        };
        let state = state.clone();
        let sr = sr.clone();
        let controls = controls.clone();
        let song_template = song_template.clone();
        tokio::spawn(async move {
            let mut buf = [0u8; 2048];
            let Ok(n) = stream.read(&mut buf).await else {
                return;
            };
            if n == 0 {
                return;
            }
            let req = String::from_utf8_lossy(&buf[..n]);
            let path = req
                .lines()
                .next()
                .and_then(|l| l.split_whitespace().nth(1))
                .unwrap_or("/");
            let clean_path = path.split('?').next().unwrap_or("/");
            let (status_line, content_type, body) = match clean_path {
                "/api/now-playing" | "/api/state" | "/api/status" | "/now-playing.json" => {
                    let snap = state
                        .read()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    let json = serde_json::to_string(&snap).unwrap_or_else(|_| "{}".into());
                    ("200 OK", "application/json; charset=utf-8", json)
                }
                "/api/waybar" => {
                    let snap = state.read().map(|g| g.clone()).unwrap_or_default();
                    let cls = if snap.playing && !snap.paused {
                        "playing"
                    } else if snap.paused {
                        "paused"
                    } else {
                        "stopped"
                    };
                    let text = if snap.title.is_empty() {
                        "Spotirs".to_string()
                    } else if snap.artist.is_empty() {
                        snap.title.clone()
                    } else {
                        format!("{} — {}", snap.artist, snap.title)
                    };
                    let obj = serde_json::json!({
                        "text": text,
                        "tooltip": format!("{}\n{}", snap.title, snap.album),
                        "class": cls,
                    });
                    ("200 OK", "application/json; charset=utf-8", obj.to_string())
                }
                "/api/control" => {
                    let qp = parse_query_params(path);
                    let cmd = qp.get("cmd").cloned().unwrap_or_default().to_ascii_lowercase();
                    match cmd.as_str() {
                        "play" | "pause" | "toggle" | "next" | "prev" | "vol_up" | "vol_down"
                        | "mute" | "like" => {
                            if let Ok(mut q) = controls.write() {
                                if q.len() < 32 {
                                    q.push_back(cmd.clone());
                                }
                            }
                            (
                                "200 OK",
                                "application/json; charset=utf-8",
                                serde_json::json!({ "ok": true, "cmd": cmd }).to_string(),
                            )
                        }
                        _ => (
                            "400 Bad Request",
                            "application/json; charset=utf-8",
                            serde_json::json!({ "ok": false, "error": "Unknown cmd" }).to_string(),
                        ),
                    }
                }
                "/api/song" => {
                    let snap = state.read().map(|g| g.clone()).unwrap_or_default();
                    let tpl = song_template
                        .read()
                        .map(|t| t.clone())
                        .unwrap_or_else(|_| "Now playing: {title} — {artist}".into());
                    let msg = if snap.title.is_empty() {
                        "Nothing playing right now.".to_string()
                    } else {
                        tpl.replace("{title}", &snap.title)
                            .replace("{artist}", &snap.artist)
                            .replace("{album}", &snap.album)
                    };
                    ("200 OK", "text/plain; charset=utf-8", msg)
                }
                "/api/sr" => {
                    let qp = parse_query_params(path);
                    let query = qp.get("q").cloned().unwrap_or_default();
                    let user = qp.get("user").cloned().unwrap_or_else(|| "viewer".into());
                    let priority = qp
                        .get("priority")
                        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
                    let res = sr.write().ok().map(|mut g| {
                        g.enqueue(SongRequest {
                            query: query.clone(),
                            user: user.clone(),
                            priority,
                        })
                    });
                    match res {
                        Some(Ok(pos)) => {
                            let tag = if priority { " (priority)" } else { "" };
                            (
                                "200 OK",
                                "text/plain; charset=utf-8",
                                format!("Queued #{pos}{tag}: {query} — requested by @{user}"),
                            )
                        }
                        Some(Err(msg)) => ("400 Bad Request", "text/plain; charset=utf-8", msg.to_string()),
                        None => ("500 Internal Server Error", "text/plain; charset=utf-8", "Queue unavailable".into()),
                    }
                }
                "/api/sr/queue" => {
                    let list: Vec<SongRequest> = sr
                        .read()
                        .map(|g| g.queue.iter().cloned().collect())
                        .unwrap_or_default();
                    let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
                    ("200 OK", "application/json; charset=utf-8", json)
                }
                "/" | "/overlay" | "/index.html" => (
                    "200 OK",
                    "text/html; charset=utf-8",
                    OVERLAY_HTML.to_string(),
                ),
                "/health" => ("200 OK", "text/plain; charset=utf-8", "ok".to_string()),
                _ => ("404 Not Found", "text/plain; charset=utf-8", "Not Found".to_string()),
            };
            let response = format!(
                "HTTP/1.1 {status_line}\r\n\
                 Content-Type: {content_type}\r\n\
                 Content-Length: {}\r\n\
                 Access-Control-Allow-Origin: *\r\n\
                 Cache-Control: no-store, max-age=0\r\n\
                 Connection: close\r\n\r\n\
                 {body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
    }
}

const OVERLAY_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Spotirs OBS Overlay</title>
<style>
  :root { --accent: #2ee89b; --bg: rgba(11, 14, 18, 0.78); }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 100%; height: 100%; background: transparent; overflow: hidden;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
    color: #faf9ff; -webkit-font-smoothing: antialiased;
  }
  .wrap { padding: 16px; display: inline-block; }
  .card {
    position: relative; display: flex; align-items: center; gap: 16px;
    width: 460px; padding: 14px 18px; border-radius: 22px;
    background: var(--bg); backdrop-filter: blur(22px) saturate(140%);
    border: 1px solid rgba(255,255,255,0.14);
    box-shadow: 0 18px 48px rgba(0,0,0,0.48), 0 0 28px color-mix(in srgb, var(--accent) 22%, transparent);
    transition: opacity .38s ease, transform .38s cubic-bezier(.22,1,.36,1);
    overflow: hidden;
  }
  .card.hidden { opacity: 0; transform: translateY(14px) scale(.97); }
  .card::before {
    content: ""; position: absolute; inset: 0; pointer-events: none;
    background: radial-gradient(circle at 12% 20%, color-mix(in srgb, var(--accent) 28%, transparent), transparent 60%);
  }
  .art-wrap {
    position: relative; width: 72px; height: 72px; flex-shrink: 0; border-radius: 14px;
    overflow: hidden; background: rgba(255,255,255,0.08);
    box-shadow: 0 8px 22px rgba(0,0,0,0.45);
  }
  .art-wrap img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .card.style-vinyl .art-wrap { border-radius: 50%; animation: spin 10s linear infinite; }
  .card.style-vinyl.paused .art-wrap { animation-play-state: paused; }
  .card.style-vinyl .art-wrap::after {
    content: ""; position: absolute; inset: 38%; border-radius: 50%;
    background: #0b0e12; border: 2px solid rgba(255,255,255,0.28);
  }
  .card.style-minimal { width: 420px; padding: 10px 14px; border-radius: 12px; background: rgba(9,9,11,0.88); box-shadow: none; }
  .card.style-minimal .art-wrap { width: 54px; height: 54px; border-radius: 8px; }
  .card.style-pill { width: 400px; padding: 10px 18px 10px 10px; border-radius: 999px; }
  .card.style-pill .art-wrap { width: 58px; height: 58px; border-radius: 50%; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .meta { position: relative; flex: 1; min-width: 0; }
  .eyebrow {
    display: flex; align-items: center; gap: 6px; font-size: 10px; font-weight: 700;
    letter-spacing: 1.4px; text-transform: uppercase; color: var(--accent); margin-bottom: 3px;
  }
  .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 10px; }
  .eq i { width: 2.5px; background: var(--accent); border-radius: 2px; animation: eq .8s ease-in-out infinite alternate; }
  .eq i:nth-child(2) { animation-delay: .2s; }
  .eq i:nth-child(3) { animation-delay: .45s; }
  .paused .eq i { animation: none; height: 3px !important; opacity: .5; }
  @keyframes eq { from { height: 3px; } to { height: 10px; } }
  .title { font-size: 17px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .artist { font-size: 13px; color: rgba(235,235,245,0.72); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 2px; }
  .bar { margin-top: 9px; height: 4px; border-radius: 999px; background: rgba(255,255,255,0.14); overflow: hidden; }
  .fill { height: 100%; width: 0%; border-radius: 999px; background: linear-gradient(90deg, var(--accent), #ffffff); transition: width .22s linear; }
  .times { display: flex; justify-content: space-between; font-size: 10.5px; color: rgba(235,235,245,0.56); margin-top: 4px; font-variant-numeric: tabular-nums; }
  .lyric-box {
    margin-top: 8px; padding: 7px 14px; border-radius: 12px; width: 460px;
    background: rgba(11, 14, 18, 0.72); backdrop-filter: blur(18px);
    border: 1px solid rgba(255,255,255,0.10); transition: opacity .25s ease;
  }
  .lyric-box.empty { opacity: 0; display: none; }
  .lyric-main { font-size: 13.5px; font-weight: 600; color: #fff; }
  .lyric-sub { font-size: 12px; color: var(--accent); opacity: .9; margin-top: 2px; }
</style>
</head>
<body>
<div class="wrap">
  <div id="card" class="card hidden">
    <div class="art-wrap"><img id="art" alt=""></div>
    <div class="meta">
      <div class="eyebrow"><span class="eq"><i></i><i></i><i></i></span><span id="state">NOW PLAYING</span></div>
      <div id="title" class="title"></div>
      <div id="artist" class="artist"></div>
      <div class="bar"><div id="fill" class="fill"></div></div>
      <div class="times"><span id="pos">0:00</span><span id="dur">0:00</span></div>
    </div>
  </div>
  <div id="lyricBox" class="lyric-box empty">
    <div id="lyricMain" class="lyric-main"></div>
    <div id="lyricSub" class="lyric-sub"></div>
  </div>
</div>
<script>
const params = new URLSearchParams(location.search);
const forcedStyle = params.get("style");
const hidePaused = params.get("hidePaused") === "1";
const hideLyrics = params.get("lyrics") === "0";
const fmt = ms => {
  const s = Math.max(0, Math.floor(ms / 1000));
  return Math.floor(s / 60) + ":" + String(s % 60).padStart(2, "0");
};
let last = null;
async function poll() {
  try {
    const r = await fetch("/api/now-playing", { cache: "no-store" });
    if (r.ok) last = await r.json();
  } catch (_) {}
  render();
}
function render() {
  const card = document.getElementById("card");
  const lbox = document.getElementById("lyricBox");
  if (!last || !last.title || (!last.playing && (!last.paused || hidePaused))) {
    card.classList.add("hidden");
    lbox.classList.add("empty");
    return;
  }
  const style = forcedStyle || last.style || "glass";
  card.className = "card style-" + style + (last.paused && !last.playing ? " paused" : "");
  if (last.accent) document.documentElement.style.setProperty("--accent", last.accent);
  document.getElementById("state").textContent = last.playing ? "SPOTIRS · LIVE" : "PAUSED";
  document.getElementById("title").textContent = last.title;
  document.getElementById("artist").textContent = last.artist;
  const img = document.getElementById("art");
  if (last.art_url) {
    if (img.src !== last.art_url) img.src = last.art_url;
    img.style.visibility = "visible";
  } else {
    img.removeAttribute("src");
    img.style.visibility = "hidden";
  }
  const elapsed = last.playing ? Math.max(0, Date.now() - (last.updated_at_ms || Date.now())) : 0;
  const pos = Math.min(last.duration_ms || 0, (last.position_ms || 0) + elapsed);
  const pct = last.duration_ms > 0 ? (pos / last.duration_ms) * 100 : 0;
  document.getElementById("fill").style.width = pct.toFixed(2) + "%";
  document.getElementById("pos").textContent = fmt(pos);
  document.getElementById("dur").textContent = fmt(last.duration_ms || 0);
  if (last.title) {
    if (window._lastUri && window._lastUri !== last.uri) {
      card.style.transform = "translateY(-6px) scale(1.02)";
      setTimeout(() => { card.style.transform = ""; }, 420);
    }
    window._lastUri = last.uri;
  }
  if (!hideLyrics && last.lyric) {
    lbox.classList.remove("empty");
    document.getElementById("lyricMain").textContent = last.lyric;
    document.getElementById("lyricSub").textContent = last.translated_lyric || "";
  } else {
    lbox.classList.add("empty");
  }
}
poll();
setInterval(poll, 450);
setInterval(render, 200);
</script>
</body>
</html>"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn obs_overlay_serves_html_and_live_json_over_loopback() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(RwLock::new(ObsNowPlaying {
            playing: true,
            title: "Starboy".into(),
            artist: "The Weeknd".into(),
            accent: "#2ee89b".into(),
            lyric: "I'm a starboy".into(),
            translated_lyric: "Ben bir starboy'um".into(),
            duration_ms: 230_000,
            position_ms: 42_000,
            ..Default::default()
        }));
        let sr = Arc::new(RwLock::new(SrState {
            enabled: true,
            blacklist: vec!["rickroll".into()],
            ..Default::default()
        }));
        let controls = Arc::new(RwLock::new(VecDeque::new()));
        let tpl = Arc::new(RwLock::new("Now playing: {title} — {artist}".into()));
        let server = tokio::spawn(serve_listener(listener, state, sr, controls.clone(), tpl));

        let client = reqwest::Client::new();
        let html = client
            .get(format!("http://127.0.0.1:{port}/overlay"))
            .send()
            .await
            .unwrap();
        assert_eq!(html.status(), 200);
        let text = html.text().await.unwrap();
        assert!(text.contains("Spotirs OBS Overlay"));
        assert!(text.contains("/api/now-playing"));

        let song = client
            .get(format!("http://127.0.0.1:{port}/api/song"))
            .send()
            .await
            .unwrap();
        assert_eq!(song.status(), 200);
        assert!(song.text().await.unwrap().contains("Starboy"));

        let sr_ok = client
            .get(format!("http://127.0.0.1:{port}/api/sr?q=Daft+Punk&user=emir&priority=1"))
            .send()
            .await
            .unwrap();
        assert_eq!(sr_ok.status(), 200);
        assert!(sr_ok.text().await.unwrap().contains("priority"));

        let sr_bl = client
            .get(format!("http://127.0.0.1:{port}/api/sr?q=rickroll+remix&user=troll"))
            .send()
            .await
            .unwrap();
        assert_eq!(sr_bl.status(), 400);

        let api = client
            .get(format!("http://127.0.0.1:{port}/api/now-playing"))
            .send()
            .await
            .unwrap();
        assert_eq!(api.status(), 200);
        let parsed: ObsNowPlaying = api.json().await.unwrap();
        assert_eq!(parsed.title, "Starboy");
        assert_eq!(parsed.translated_lyric, "Ben bir starboy'um");

        let health = client
            .get(format!("http://127.0.0.1:{port}/health"))
            .send()
            .await
            .unwrap();
        assert_eq!(health.status(), 200);
        assert_eq!(health.text().await.unwrap(), "ok");

        let waybar = client
            .get(format!("http://127.0.0.1:{port}/api/waybar"))
            .send()
            .await
            .unwrap();
        assert_eq!(waybar.status(), 200);
        let wb_json: serde_json::Value = waybar.json().await.unwrap();
        assert_eq!(wb_json["class"], "playing");
        assert!(wb_json["text"].as_str().unwrap().contains("Starboy"));

        let ctrl = client
            .get(format!("http://127.0.0.1:{port}/api/control?cmd=next"))
            .send()
            .await
            .unwrap();
        assert_eq!(ctrl.status(), 200);
        assert_eq!(controls.write().unwrap().pop_front().as_deref(), Some("next"));

        let missing = client
            .get(format!("http://127.0.0.1:{port}/does-not-exist"))
            .send()
            .await
            .unwrap();
        assert_eq!(missing.status(), 404);

        server.abort();
    }

    #[test]
    fn obs_port_clamping_and_disabled_url_sync() {
        let mut obs = ObsServer::default();
        assert_eq!(obs.overlay_url(), "http://localhost:9999/overlay");
        obs.sync_config(false, 9998);
        assert_eq!(obs.overlay_url(), "http://localhost:9998/overlay");
        obs.sync_config(false, 80);
        assert_eq!(obs.overlay_url(), "http://localhost:9999/overlay");
    }
}
