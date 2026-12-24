//! Listen-Together: serverless WebSocket shared listening rooms + live chat.
//! Hosts run a local `tokio-tungstenite` WebSocket listener on `0.0.0.0:<port>`
//! (works over LAN, Tailscale, ngrok, or port forwarding). Guests connect with
//! `spotirs://join/<host>:<port>/<code>`, `ws://<host>:<port>`, or `<host>:<port>`.
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use tokio::sync::{broadcast, mpsc};
use tokio::task::JoinHandle;
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message};

pub const DEFAULT_ROOM_PORT: u16 = 9998;
const MAX_CHAT_HISTORY: usize = 100;
const SEEK_DRIFT_THRESHOLD_MS: u64 = 2500;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncPayload {
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub art_url: String,
    pub position_ms: u64,
    pub playing: bool,
    pub seq: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChatLine {
    pub sender: String,
    pub text: String,
    pub ts_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RoomMessage {
    Join {
        name: String,
        code: String,
    },
    Welcome {
        room_code: String,
        host: String,
        peers: Vec<String>,
        sync: SyncPayload,
        chat: Vec<ChatLine>,
    },
    PeerList {
        peers: Vec<String>,
    },
    Sync {
        #[serde(flatten)]
        payload: SyncPayload,
    },
    Chat {
        sender: String,
        text: String,
        ts_ms: u64,
    },
    Error {
        message: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomMode {
    Idle,
    Hosting,
    Guest,
}

#[derive(Clone, Debug)]
pub enum RoomEvent {
    ApplySync(SyncPayload),
    Status(String),
}

struct SharedRoom {
    mode: RoomMode,
    room_code: String,
    invite_link: String,
    display_name: String,
    port: u16,
    peers: Vec<String>,
    chat: VecDeque<ChatLine>,
    last_sync: SyncPayload,
    status: String,
    events: VecDeque<RoomEvent>,
}

impl Default for SharedRoom {
    fn default() -> Self {
        Self {
            mode: RoomMode::Idle,
            room_code: String::new(),
            invite_link: String::new(),
            display_name: "Listener".into(),
            port: DEFAULT_ROOM_PORT,
            peers: Vec::new(),
            chat: VecDeque::new(),
            last_sync: SyncPayload::default(),
            status: String::new(),
            events: VecDeque::new(),
        }
    }
}

pub struct ListenTogether {
    shared: Arc<RwLock<SharedRoom>>,
    tx_bcast: Option<broadcast::Sender<String>>,
    tx_guest: Option<mpsc::UnboundedSender<String>>,
    task: Option<JoinHandle<()>>,
    last_sent_seq: u64,
}

impl Default for ListenTogether {
    fn default() -> Self {
        Self {
            shared: Arc::new(RwLock::new(SharedRoom::default())),
            tx_bcast: None,
            tx_guest: None,
            task: None,
            last_sent_seq: 0,
        }
    }
}

impl Drop for ListenTogether {
    fn drop(&mut self) {
        self.leave();
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn generate_room_code() -> String {
    let raw = now_ms() ^ (std::process::id() as u64 * 2654435761);
    format!("SP-{:04}", (raw % 9000) + 1000)
}

/// Parse user-entered room target (`spotirs://join/host:port/CODE`, `ws://host:port`, `host:port`, or `host`).
pub fn parse_join_target(raw: &str) -> Result<(String, String), &'static str> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("Enter a room link or host:port address.");
    }
    if let Some(rest) = s.strip_prefix("spotirs://join/") {
        let mut parts = rest.splitn(2, '/');
        let host = parts.next().unwrap_or("").trim();
        let code = parts.next().unwrap_or("").trim().to_ascii_uppercase();
        if host.is_empty() {
            return Err("Invalid invite link.");
        }
        let ws = if host.contains(':') {
            format!("ws://{host}")
        } else {
            format!("ws://{host}:{DEFAULT_ROOM_PORT}")
        };
        return Ok((ws, code));
    }
    if s.starts_with("ws://") || s.starts_with("wss://") {
        return Ok((s.to_string(), String::new()));
    }
    let host_port = if s.contains(':') {
        s.to_string()
    } else {
        format!("{s}:{DEFAULT_ROOM_PORT}")
    };
    Ok((format!("ws://{host_port}"), String::new()))
}

pub fn should_seek(local_ms: u64, remote_ms: u64) -> bool {
    local_ms.abs_diff(remote_ms) > SEEK_DRIFT_THRESHOLD_MS
}

fn push_chat(room: &mut SharedRoom, line: ChatLine) {
    if room.chat.len() >= MAX_CHAT_HISTORY {
        room.chat.pop_front();
    }
    room.chat.push_back(line);
}

impl ListenTogether {
    pub fn mode(&self) -> RoomMode {
        self.shared.read().map(|r| r.mode).unwrap_or(RoomMode::Idle)
    }

    pub fn status(&self) -> String {
        self.shared.read().map(|r| r.status.clone()).unwrap_or_default()
    }

    pub fn room_code(&self) -> String {
        self.shared.read().map(|r| r.room_code.clone()).unwrap_or_default()
    }

    pub fn invite_link(&self) -> String {
        self.shared.read().map(|r| r.invite_link.clone()).unwrap_or_default()
    }

    pub fn peers(&self) -> Vec<String> {
        self.shared.read().map(|r| r.peers.clone()).unwrap_or_default()
    }

    pub fn chat(&self) -> Vec<ChatLine> {
        self.shared
            .read()
            .map(|r| r.chat.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn drain_event(&self) -> Option<RoomEvent> {
        self.shared.write().ok()?.events.pop_front()
    }

    pub fn host(&mut self, port: u16, display_name: &str) {
        self.leave();
        let port = if port < 1024 { DEFAULT_ROOM_PORT } else { port };
        let code = generate_room_code();
        let host_name = if display_name.trim().is_empty() {
            "Host".to_string()
        } else {
            display_name.trim().to_string()
        };
        let invite = format!("spotirs://join/127.0.0.1:{port}/{code}");
        let (tx, _) = broadcast::channel::<String>(64);
        {
            if let Ok(mut r) = self.shared.write() {
                r.mode = RoomMode::Hosting;
                r.port = port;
                r.room_code = code.clone();
                r.invite_link = invite.clone();
                r.display_name = host_name.clone();
                r.peers = vec![host_name.clone()];
                r.chat.clear();
                r.status = format!("Hosting {code} on port {port}");
            }
        }
        let shared = self.shared.clone();
        let tx_clone = tx.clone();
        self.tx_bcast = Some(tx);
        self.task = Some(tokio::spawn(async move {
            let addr = format!("0.0.0.0:{port}");
            let listener = match TcpListener::bind(&addr).await {
                Ok(l) => l,
                Err(e) => {
                    if let Ok(mut r) = shared.write() {
                        r.mode = RoomMode::Idle;
                        r.status = format!("Port {port} unavailable: {e}");
                    }
                    return;
                }
            };
            while let Ok((stream, _)) = listener.accept().await {
                let shared_c = shared.clone();
                let tx_c = tx_clone.clone();
                let mut rx_c = tx_clone.subscribe();
                tokio::spawn(async move {
                    let Ok(ws) = accept_async(stream).await else {
                        return;
                    };
                    let (mut sink, mut source) = ws.split();
                    let mut peer_name = String::new();
                    while let Some(Ok(msg)) = source.next().await {
                        let Message::Text(text) = msg else { continue };
                        let Ok(parsed) = serde_json::from_str::<RoomMessage>(&text) else {
                            continue;
                        };
                        match parsed {
                            RoomMessage::Join { name, code } => {
                                let expected = shared_c
                                    .read()
                                    .map(|r| r.room_code.clone())
                                    .unwrap_or_default();
                                if !code.trim().is_empty()
                                    && !code.trim().eq_ignore_ascii_case(&expected)
                                {
                                    let err = serde_json::to_string(&RoomMessage::Error {
                                        message: "Wrong room code.".into(),
                                    })
                                    .unwrap_or_default();
                                    let _ = sink.send(Message::Text(err.into())).await;
                                    return;
                                }
                                peer_name = if name.trim().is_empty() {
                                    "Guest".into()
                                } else {
                                    name.trim().chars().take(24).collect()
                                };
                                let welcome = if let Ok(mut r) = shared_c.write() {
                                    let base = peer_name.clone();
                                    let mut n = 2usize;
                                    while r.peers.contains(&peer_name) {
                                        peer_name = format!("{base}-{n}");
                                        n += 1;
                                    }
                                    r.peers.push(peer_name.clone());
                                    serde_json::to_string(&RoomMessage::Welcome {
                                        room_code: r.room_code.clone(),
                                        host: r.display_name.clone(),
                                        peers: r.peers.clone(),
                                        sync: r.last_sync.clone(),
                                        chat: r.chat.iter().cloned().collect(),
                                    })
                                    .ok()
                                } else {
                                    None
                                };
                                if let Some(w) = welcome {
                                    let _ = sink.send(Message::Text(w.into())).await;
                                }
                                let peers =
                                    shared_c.read().map(|r| r.peers.clone()).unwrap_or_default();
                                if let Ok(p) =
                                    serde_json::to_string(&RoomMessage::PeerList { peers })
                                {
                                    let _ = tx_c.send(p);
                                }
                                break;
                            }
                            _ => {}
                        }
                    }
                    if peer_name.is_empty() {
                        return;
                    }
                    loop {
                        tokio::select! {
                            incoming = source.next() => {
                                match incoming {
                                    Some(Ok(Message::Text(text))) => {
                                        if let Ok(RoomMessage::Chat { sender, text: body, ts_ms }) =
                                            serde_json::from_str::<RoomMessage>(&text)
                                        {
                                            let body = body.trim().chars().take(280).collect::<String>();
                                            if body.is_empty() { continue; }
                                            let line = ChatLine {
                                                sender: if sender.trim().is_empty() { peer_name.clone() } else { sender },
                                                text: body,
                                                ts_ms: if ts_ms == 0 { now_ms() } else { ts_ms },
                                            };
                                            if let Ok(mut r) = shared_c.write() {
                                                push_chat(&mut r, line.clone());
                                            }
                                            if let Ok(raw) = serde_json::to_string(&RoomMessage::Chat {
                                                sender: line.sender,
                                                text: line.text,
                                                ts_ms: line.ts_ms,
                                            }) {
                                                let _ = tx_c.send(raw);
                                            }
                                        }
                                    }
                                    Some(Ok(Message::Ping(p))) => {
                                        let _ = sink.send(Message::Pong(p)).await;
                                    }
                                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                                    _ => {}
                                }
                            }
                            bcast = rx_c.recv() => {
                                match bcast {
                                    Ok(raw) => {
                                        if sink.send(Message::Text(raw.into())).await.is_err() {
                                            break;
                                        }
                                    }
                                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                                    Err(_) => break,
                                }
                            }
                        }
                    }
                    let peers = if let Ok(mut r) = shared_c.write() {
                        r.peers.retain(|p| p != &peer_name);
                        r.peers.clone()
                    } else {
                        Vec::new()
                    };
                    if let Ok(p) = serde_json::to_string(&RoomMessage::PeerList { peers }) {
                        let _ = tx_c.send(p);
                    }
                });
            }
        }));
    }

    pub fn join(&mut self, target: &str, code_override: &str, display_name: &str) -> Result<(), &'static str> {
        let (ws_url, parsed_code) = parse_join_target(target)?;
        let code = if code_override.trim().is_empty() {
            parsed_code
        } else {
            code_override.trim().to_ascii_uppercase()
        };
        let name = if display_name.trim().is_empty() {
            "Guest".to_string()
        } else {
            display_name.trim().chars().take(24).collect()
        };
        self.leave();
        let (tx, mut rx) = mpsc::unbounded_channel::<String>();
        self.tx_guest = Some(tx);
        {
            if let Ok(mut r) = self.shared.write() {
                r.mode = RoomMode::Guest;
                r.room_code = code.clone();
                r.invite_link = target.trim().to_string();
                r.display_name = name.clone();
                r.peers.clear();
                r.chat.clear();
                r.status = format!("Connecting to {ws_url}...");
            }
        }
        let shared = self.shared.clone();
        self.task = Some(tokio::spawn(async move {
            let (ws, _) = match connect_async(&ws_url).await {
                Ok(pair) => pair,
                Err(e) => {
                    if let Ok(mut r) = shared.write() {
                        r.mode = RoomMode::Idle;
                        r.status = format!("Could not connect: {e}");
                    }
                    return;
                }
            };
            let (mut sink, mut source) = ws.split();
            let join = serde_json::to_string(&RoomMessage::Join {
                name: name.clone(),
                code: code.clone(),
            })
            .unwrap_or_default();
            if sink.send(Message::Text(join.into())).await.is_err() {
                if let Ok(mut r) = shared.write() {
                    r.mode = RoomMode::Idle;
                    r.status = "Connection closed.".into();
                }
                return;
            }
            loop {
                tokio::select! {
                    incoming = source.next() => {
                        match incoming {
                            Some(Ok(Message::Text(text))) => {
                                let Ok(msg) = serde_json::from_str::<RoomMessage>(&text) else { continue };
                                if let Ok(mut r) = shared.write() {
                                    match msg {
                                        RoomMessage::Welcome { room_code, host, peers, sync, chat } => {
                                            r.room_code = room_code.clone();
                                            r.peers = peers;
                                            r.chat = chat.into_iter().collect();
                                            r.status = format!("Connected to {host}'s room ({room_code})");
                                            if !sync.uri.is_empty() {
                                                r.last_sync = sync.clone();
                                                r.events.push_back(RoomEvent::ApplySync(sync));
                                            }
                                        }
                                        RoomMessage::PeerList { peers } => r.peers = peers,
                                        RoomMessage::Sync { payload } => {
                                            r.last_sync = payload.clone();
                                            r.events.push_back(RoomEvent::ApplySync(payload));
                                        }
                                        RoomMessage::Chat { sender, text, ts_ms } => {
                                            push_chat(&mut r, ChatLine { sender, text, ts_ms });
                                        }
                                        RoomMessage::Error { message } => {
                                            r.mode = RoomMode::Idle;
                                            r.status = message.clone();
                                            r.events.push_back(RoomEvent::Status(message));
                                            break;
                                        }
                                        RoomMessage::Join { .. } => {}
                                    }
                                }
                            }
                            Some(Ok(Message::Close(_))) | None | Some(Err(_)) => {
                                if let Ok(mut r) = shared.write() {
                                    r.mode = RoomMode::Idle;
                                    r.status = "Disconnected from room.".into();
                                }
                                break;
                            }
                            _ => {}
                        }
                    }
                    outgoing = rx.recv() => {
                        match outgoing {
                            Some(raw) => {
                                if sink.send(Message::Text(raw.into())).await.is_err() {
                                    break;
                                }
                            }
                            None => break,
                        }
                    }
                }
            }
        }));
        Ok(())
    }

    pub fn broadcast_sync(&mut self, mut payload: SyncPayload) {
        if self.mode() != RoomMode::Hosting {
            return;
        }
        self.last_sent_seq = self.last_sent_seq.wrapping_add(1);
        payload.seq = self.last_sent_seq;
        if let Ok(mut r) = self.shared.write() {
            r.last_sync = payload.clone();
        }
        if let Some(tx) = &self.tx_bcast {
            if let Ok(raw) = serde_json::to_string(&RoomMessage::Sync { payload }) {
                let _ = tx.send(raw);
            }
        }
    }

    pub fn send_chat(&self, text: &str) {
        let body: String = text.trim().chars().take(280).collect();
        if body.is_empty() {
            return;
        }
        let sender = self
            .shared
            .read()
            .map(|r| r.display_name.clone())
            .unwrap_or_else(|_| "Listener".into());
        let ts_ms = now_ms();
        let line = ChatLine {
            sender: sender.clone(),
            text: body.clone(),
            ts_ms,
        };
        let Ok(raw) = serde_json::to_string(&RoomMessage::Chat {
            sender,
            text: body,
            ts_ms,
        }) else {
            return;
        };
        match self.mode() {
            RoomMode::Hosting => {
                if let Ok(mut r) = self.shared.write() {
                    push_chat(&mut r, line);
                }
                if let Some(tx) = &self.tx_bcast {
                    let _ = tx.send(raw);
                }
            }
            RoomMode::Guest => {
                if let Some(tx) = &self.tx_guest {
                    let _ = tx.send(raw);
                }
            }
            RoomMode::Idle => {}
        }
    }

    pub fn leave(&mut self) {
        if let Some(t) = self.task.take() {
            t.abort();
        }
        self.tx_bcast = None;
        self.tx_guest = None;
        if let Ok(mut r) = self.shared.write() {
            r.mode = RoomMode::Idle;
            r.peers.clear();
            r.status.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_invite_links_and_addresses() {
        let (ws, code) = parse_join_target("spotirs://join/192.168.1.10:9998/sp-4321").unwrap();
        assert_eq!(ws, "ws://192.168.1.10:9998");
        assert_eq!(code, "SP-4321");

        let (ws2, _) = parse_join_target("10.0.0.5").unwrap();
        assert_eq!(ws2, "ws://10.0.0.5:9998");

        let (ws3, _) = parse_join_target("wss://example.com/room").unwrap();
        assert_eq!(ws3, "wss://example.com/room");

        assert!(parse_join_target("").is_err());
    }

    #[test]
    fn drift_threshold_avoids_micro_seeks() {
        assert!(!should_seek(10_000, 12_000));
        assert!(should_seek(10_000, 13_000));
    }

    #[test]
    fn room_code_format_is_valid() {
        let code = generate_room_code();
        assert!(code.starts_with("SP-"));
        assert_eq!(code.len(), 7);
    }
}
