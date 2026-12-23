//! Primary login via Spotify's OAuth 2.0 device authorization flow, plus local
//! session persistence. Access/refresh tokens stay under `%LOCALAPPDATA%`,
//! never in the repository or logs.

use crate::client::SPOTIFY_USER_AGENT;
use crate::error::SpotifyError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";
const DEVICE_AUTHORIZE_URL: &str = "https://accounts.spotify.com/oauth2/device/authorize";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";

pub const DEFAULT_SCOPES: &str = "streaming playlist-read-private playlist-modify-private playlist-modify-public ugc-image-upload user-read-private user-read-email user-library-read user-follow-read user-follow-modify user-read-playback-state user-modify-playback-state app-remote-control";

#[derive(Clone, Debug)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub verification_uri_complete: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct StoredSession {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at_ms: u64,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
}

impl Default for StoredSession {
    fn default() -> Self {
        Self {
            access_token: String::new(),
            refresh_token: String::new(),
            expires_at_ms: 0,
            scope: None,
            username: None,
        }
    }
}

impl std::fmt::Debug for StoredSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "StoredSession(<redacted access_len={} refresh_len={} expires_at_ms={} username={:?}>)",
            self.access_token.len(),
            self.refresh_token.len(),
            self.expires_at_ms,
            self.username.as_ref().map(|u| u.len())
        )
    }
}

pub fn session_path() -> PathBuf {
    crate::user_data::data_dir().join("session.json")
}

pub fn load_stored_session() -> Option<StoredSession> {
    let bytes = fs::read(session_path()).ok()?;
    let session: StoredSession = serde_json::from_slice(&bytes).ok()?;
    if session.refresh_token.is_empty() {
        None
    } else {
        Some(session)
    }
}

static SESSION_WRITER: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn save_stored_session(session: &StoredSession) -> Result<(), SpotifyError> {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    write_session(session)?;
    let _ = upsert_account_locked(session, None, None);
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedAccount {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub avatar_url: String,
    pub session: StoredSession,
}

pub fn accounts_path() -> PathBuf {
    crate::user_data::data_dir().join("accounts.json")
}

fn account_id_for(session: &StoredSession) -> String {
    if let Some(u) = session.username.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        return u.to_ascii_lowercase();
    }
    // Stable fallback key derived from refresh_token prefix (never exposes full token).
    let mut h: u64 = 0xcbf29ce484222325;
    for b in session.refresh_token.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("account-{h:016x}")
}

fn load_accounts_from(path: &std::path::Path) -> Vec<SavedAccount> {
    fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Vec<SavedAccount>>(&b).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|a| !a.session.refresh_token.is_empty())
        .collect()
}

fn write_accounts_to(path: &std::path::Path, accounts: &[SavedAccount]) -> Result<(), SpotifyError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(accounts)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn upsert_account_in(
    path: &std::path::Path,
    session: &StoredSession,
    display_name: Option<&str>,
    avatar_url: Option<&str>,
) -> Result<(), SpotifyError> {
    if session.refresh_token.is_empty() {
        return Ok(());
    }
    let id = account_id_for(session);
    let username = session
        .username
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&id)
        .to_string();
    let mut list = load_accounts_from(path);
    if let Some(existing) = list.iter_mut().find(|a| {
        a.id.eq_ignore_ascii_case(&id)
            || (!username.is_empty() && a.username.eq_ignore_ascii_case(&username))
            || a.session.refresh_token == session.refresh_token
    }) {
        if !username.is_empty() && !username.starts_with("account-") {
            existing.id = username.to_ascii_lowercase();
            existing.username = username;
        }
        existing.session = session.clone();
        if let Some(dn) = display_name.map(str::trim).filter(|s| !s.is_empty()) {
            existing.display_name = dn.to_string();
        }
        if let Some(av) = avatar_url.map(str::trim).filter(|s| !s.is_empty()) {
            existing.avatar_url = av.to_string();
        }
    } else {
        list.push(SavedAccount {
            id,
            username: username.clone(),
            display_name: display_name
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&username)
                .to_string(),
            avatar_url: avatar_url.unwrap_or_default().to_string(),
            session: session.clone(),
        });
    }
    write_accounts_to(path, &list)
}

fn upsert_account_locked(
    session: &StoredSession,
    display_name: Option<&str>,
    avatar_url: Option<&str>,
) -> Result<(), SpotifyError> {
    upsert_account_in(&accounts_path(), session, display_name, avatar_url)
}

/// Lists all locally saved Spotify accounts (auto-seeding the active `session.json` if needed).
pub fn list_accounts() -> Vec<SavedAccount> {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    let path = accounts_path();
    let mut list = load_accounts_from(&path);
    if let Some(active) = load_stored_session() {
        let id = account_id_for(&active);
        let known = list.iter().any(|a| {
            a.id.eq_ignore_ascii_case(&id)
                || a.session.refresh_token == active.refresh_token
        });
        if !known {
            let _ = upsert_account_in(&path, &active, None, None);
            list = load_accounts_from(&path);
        }
    }
    list
}

/// Updates metadata (display name, avatar, username) for the currently active account in `accounts.json`.
pub fn update_active_account_meta(username: &str, display_name: &str, avatar_url: &str) {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut active) = load_stored_session() else {
        return;
    };
    if !username.trim().is_empty() {
        active.username = Some(username.trim().to_string());
        let _ = write_session(&active);
    }
    let _ = upsert_account_locked(&active, Some(display_name), Some(avatar_url));
}

/// Switches the active `session.json` to the saved account with `id`.
pub fn switch_account(id: &str) -> Result<SavedAccount, SpotifyError> {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    let list = load_accounts_from(&accounts_path());
    let target = list
        .into_iter()
        .find(|a| a.id.eq_ignore_ascii_case(id) || a.username.eq_ignore_ascii_case(id))
        .ok_or(SpotifyError::MissingToken)?;
    write_session(&target.session)?;
    Ok(target)
}

/// Removes a saved account from `accounts.json`.
pub fn remove_account(id: &str) -> Result<(), SpotifyError> {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    let path = accounts_path();
    let mut list = load_accounts_from(&path);
    list.retain(|a| !a.id.eq_ignore_ascii_case(id) && !a.username.eq_ignore_ascii_case(id));
    write_accounts_to(&path, &list)
}

fn write_session(session: &StoredSession) -> Result<(), SpotifyError> {
    let path = session_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec_pretty(session)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, &path)?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct StoredRefreshInfo {
    pub expires_in: u64,
    pub rotated: bool,
}

/// Refreshes the stored standard OAuth session and immediately persists the
/// (possibly rotated) refresh token + new access token. Use this instead of
/// calling `auth::refresh_plain` directly, otherwise a rotated refresh token
/// is lost and the stored session becomes unusable.
pub async fn refresh_stored_session() -> Result<StoredRefreshInfo, SpotifyError> {
    let mut session = load_stored_session().ok_or(SpotifyError::MissingToken)?;
    let refreshed = crate::auth::refresh_plain(&session.refresh_token).await?;
    let rotated = refreshed
        .new_refresh_token
        .as_deref()
        .map(|t| !t.is_empty())
        .unwrap_or(false);
    if let Some(new_refresh) = refreshed.new_refresh_token {
        if !new_refresh.is_empty() {
            session.refresh_token = new_refresh;
        }
    }
    session.access_token = refreshed.access_token;
    let lifetime_ms = refreshed.expires_in.saturating_mul(1000).max(60_000);
    session.expires_at_ms = now_ms().saturating_add(lifetime_ms);
    save_stored_session(&session)?;
    Ok(StoredRefreshInfo {
        expires_in: refreshed.expires_in,
        rotated,
    })
}

/// Removes the stored device-login session (logout). Does not touch the
/// official desktop `dbrts` credentials.
pub fn logout() -> Result<(), SpotifyError> {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    let path = session_path();
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(SpotifyError::Io(e)),
    }
}

/// Updates the persisted session after a refresh, preserving username/scope.
pub fn update_stored_tokens(refresh_token: &str, access_token: &str, expires_at_ms: u64) {
    let mut session = load_stored_session().unwrap_or_default();
    session.refresh_token = refresh_token.to_string();
    session.access_token = access_token.to_string();
    session.expires_at_ms = expires_at_ms;
    let _ = save_stored_session(&session);
}

/// Ignore late refresh replies after sign-out or switching accounts.
pub(crate) fn persist_rotation(previous: &str, refresh: &str, access: &str, expiry: u64) -> Result<(), SpotifyError> {
    let _writer = SESSION_WRITER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(mut current) = load_stored_session().filter(|s| s.refresh_token == previous) else {
        return Ok(());
    };
    current.refresh_token = refresh.into();
    current.access_token = access.into();
    current.expires_at_ms = expiry;
    write_session(&current)?;
    let _ = upsert_account_locked(&current, None, None);
    Ok(())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Starts a device authorization flow. The returned code must be approved by
/// the user at `verification_uri_complete` before polling the token endpoint.
pub async fn start_device_login(scope: &str) -> Result<DeviceCode, SpotifyError> {
    let client = reqwest::Client::builder()
        .user_agent(SPOTIFY_USER_AGENT)
        .build()?;
    let body = format!(
        "client_id={}&scope={}",
        CLIENT_ID,
        form_encode(scope)
    );
    let resp = client
        .post(DEVICE_AUTHORIZE_URL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await?;
    let status = resp.status().as_u16();
    let bytes = resp.bytes().await?;
    if status != 200 {
        return Err(SpotifyError::Status {
            status,
            body: String::from_utf8_lossy(&bytes).to_string(),
        });
    }
    let v: Value = serde_json::from_slice(&bytes)?;
    Ok(DeviceCode {
        device_code: v
            .get("device_code")
            .and_then(|x| x.as_str())
            .ok_or_else(|| SpotifyError::Status {
                status,
                body: "device authorize: missing device_code".into(),
            })?
            .to_string(),
        user_code: v
            .get("user_code")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        verification_uri: v
            .get("verification_uri")
            .and_then(|x| x.as_str())
            .unwrap_or("https://spotify.com/pair")
            .to_string(),
        verification_uri_complete: v
            .get("verification_uri_complete")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        expires_in: v.get("expires_in").and_then(|x| x.as_u64()).unwrap_or(300),
        interval: v.get("interval").and_then(|x| x.as_u64()).unwrap_or(5),
    })
}

#[derive(Debug)]
pub enum DevicePoll {
    Pending,
    Approved(StoredSession),
    Expired,
    Denied,
}

/// Polls the token endpoint for a pending device code.
pub async fn poll_device_token(device_code: &str) -> Result<DevicePoll, SpotifyError> {
    let client = reqwest::Client::builder()
        .user_agent(SPOTIFY_USER_AGENT)
        .build()?;
    let body = format!(
        "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code&device_code={}&client_id={}",
        form_encode(device_code),
        CLIENT_ID
    );
    let resp = client
        .post(TOKEN_URL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await?;
    let status = resp.status().as_u16();
    let bytes = resp.bytes().await?;
    let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    if status != 200 {
        match v.get("error").and_then(|e| e.as_str()) {
            Some("authorization_pending") => Ok(DevicePoll::Pending),
            Some("slow_down") => Ok(DevicePoll::Pending),
            Some("expired_token") => Ok(DevicePoll::Expired),
            Some("access_denied") => Ok(DevicePoll::Denied),
            _ => Err(SpotifyError::Status {
                status,
                body: String::from_utf8_lossy(&bytes).to_string(),
            }),
        }
    } else {
        let access_token = v
            .get("access_token")
            .and_then(|x| x.as_str())
            .ok_or_else(|| SpotifyError::Status {
                status,
                body: "device token: missing access_token".into(),
            })?
            .to_string();
        let refresh_token = v
            .get("refresh_token")
            .and_then(|x| x.as_str())
            .ok_or_else(|| SpotifyError::Status {
                status,
                body: "device token: missing refresh_token".into(),
            })?
            .to_string();
        let expires_in = v.get("expires_in").and_then(|x| x.as_u64()).unwrap_or(3600);
        let scope = v.get("scope").and_then(|x| x.as_str()).map(|s| s.to_string());
        Ok(DevicePoll::Approved(StoredSession {
            access_token,
            refresh_token,
            expires_at_ms: now_ms().saturating_add(expires_in.saturating_mul(1000)),
            scope,
            username: None,
        }))
    }
}

/// Runs the full device login: waits for user approval and persists the
/// resulting session. `notify` is called once with the code/URL to show, and
/// again on status changes.
pub async fn await_device_login(
    scope: &str,
    notify: impl Fn(&DeviceCode, &str),
) -> Result<StoredSession, SpotifyError> {
    let code = start_device_login(scope).await?;
    notify(&code, "pending");
    let interval = code.interval.max(1).min(60);
    let deadline = now_ms().saturating_add(code.expires_in.saturating_mul(1000));
    let wait = interval;
    loop {
        if now_ms() >= deadline {
            return Err(SpotifyError::Status {
                status: 0,
                body: "device login expired".into(),
            });
        }
        tokio::time::sleep(Duration::from_secs(wait)).await;
        match poll_device_token(&code.device_code).await? {
            DevicePoll::Pending => {
                notify(&code, "pending");
            }
            DevicePoll::Approved(mut session) => {
                if let Some(username) = fetch_current_username(&session.access_token).await {
                    session.username = Some(username);
                }
                save_stored_session(&session)?;
                notify(&code, "approved");
                return Ok(session);
            }
            DevicePoll::Expired => {
                return Err(SpotifyError::Status {
                    status: 0,
                    body: "device login expired".into(),
                })
            }
            DevicePoll::Denied => {
                return Err(SpotifyError::Status {
                    status: 0,
                    body: "device login denied".into(),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_encode_escapes_reserved_chars() {
        assert_eq!(form_encode("a b&c=d"), "a%20b%26c%3Dd");
        assert_eq!(form_encode("AZaz09-_.~"), "AZaz09-_.~");
    }

    #[test]
    fn stored_session_debug_redacts_tokens() {
        let s = StoredSession {
            access_token: "SECRET_ACCESS".into(),
            refresh_token: "SECRET_REFRESH".into(),
            expires_at_ms: 123,
            scope: Some("streaming".into()),
            username: Some("user".into()),
        };
        let dbg = format!("{s:?}");
        assert!(!dbg.contains("SECRET"));
        assert!(dbg.contains("redacted"));
    }

    #[test]
    fn multi_account_upsert_switch_and_remove_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "spotirs-accounts-test-{}",
            now_ms()
        ));
        let path = dir.join("accounts.json");
        let s1 = StoredSession {
            access_token: "a1".into(),
            refresh_token: "r1".into(),
            expires_at_ms: 100,
            scope: None,
            username: Some("alice".into()),
        };
        let s2 = StoredSession {
            access_token: "a2".into(),
            refresh_token: "r2".into(),
            expires_at_ms: 200,
            scope: None,
            username: Some("bob".into()),
        };
        upsert_account_in(&path, &s1, Some("Alice A"), Some("https://img/a.jpg")).unwrap();
        upsert_account_in(&path, &s2, Some("Bob B"), None).unwrap();
        let list = load_accounts_from(&path);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].display_name, "Alice A");
        assert_eq!(list[1].username, "bob");

        // Rotating s1's refresh token updates alice in place without duplicating
        let s1_rot = StoredSession {
            refresh_token: "r1_new".into(),
            ..s1.clone()
        };
        upsert_account_in(&path, &s1_rot, None, None).unwrap();
        let list2 = load_accounts_from(&path);
        assert_eq!(list2.len(), 2);
        assert_eq!(list2[0].session.refresh_token, "r1_new");
        assert_eq!(list2[0].display_name, "Alice A");

        let _ = fs::remove_dir_all(&dir);
    }
}

/// Best-effort lookup of the current account id (username).
///
/// Tries the Web API `/v1/me` first, then falls back to the desktop spclient
/// Liked Songs virtual playlist, whose `ownerUsername` is the signed-in account.
/// The fallback keeps library loading working with desktop/device tokens even
/// when `api.spotify.com` rate-limits this client.
pub async fn fetch_current_username(access_token: &str) -> Option<String> {
    let client = reqwest::Client::builder()
        .user_agent(SPOTIFY_USER_AGENT)
        .build()
        .ok()?;
    if let Ok(resp) = client
        .get("https://api.spotify.com/v1/me")
        .bearer_auth(access_token)
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(v) = resp.json::<Value>().await {
                if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                    if !id.is_empty() {
                        return Some(id.to_string());
                    }
                }
            }
        }
    }
    let resp = client
        .get("https://spclient.wg.spotify.com/playlist/v2/playlist/37i9dQZF1F5p3rmiWPIYgZ?format=json")
        .bearer_auth(access_token)
        .header("Accept", "application/json")
        .header("App-Platform", "Win32")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let v: Value = resp.json().await.ok()?;
    v.get("ownerUsername")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn form_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{:02X}", b),
        })
        .collect()
}
