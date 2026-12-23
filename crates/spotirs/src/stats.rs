//! Local listening statistics ("Instant Wrapped") and Last.fm / ListenBrainz scrobbling.
use crate::model::Extras;
use spotirs_core::{catalog::Track, user_data};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_RECORDS: usize = 50_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayRecord {
    pub ts_secs: u64,
    pub uri: String,
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub artist_uri: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub art_url: String,
    pub duration_ms: u64,
    pub played_ms: u64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StatsStore {
    pub records: Vec<PlayRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeRange {
    Daily,
    Weekly,
    Monthly,
    Yearly,
    AllTime,
}

impl TimeRange {
    pub const ALL: [Self; 5] = [
        Self::Daily,
        Self::Weekly,
        Self::Monthly,
        Self::Yearly,
        Self::AllTime,
    ];

    pub fn from_index(i: usize) -> Self {
        Self::ALL.get(i).copied().unwrap_or(Self::Monthly)
    }

    pub fn cutoff_secs(self, now: u64) -> u64 {
        match self {
            Self::Daily => now.saturating_sub(86_400),
            Self::Weekly => now.saturating_sub(86_400 * 7),
            Self::Monthly => now.saturating_sub(86_400 * 30),
            Self::Yearly => now.saturating_sub(86_400 * 365),
            Self::AllTime => 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ArtistStat {
    pub name: String,
    pub uri: String,
    pub plays: u32,
    pub total_ms: u64,
}

#[derive(Clone, Debug)]
pub struct TrackStat {
    pub uri: String,
    pub title: String,
    pub artist: String,
    pub art_url: String,
    pub plays: u32,
    pub total_ms: u64,
}

#[derive(Clone, Debug, Default)]
pub struct StatsSummary {
    pub total_plays: usize,
    pub total_ms: u64,
    pub unique_tracks: usize,
    pub unique_artists: usize,
    pub streak_days: u32,
    pub avg_daily_ms: u64,
    pub top_artists: Vec<ArtistStat>,
    pub top_tracks: Vec<TrackStat>,
    pub hourly_counts: [u32; 24],
}

#[derive(Clone, Debug, Default)]
pub struct ScrobbleConfig {
    pub lastfm_enabled: bool,
    pub lastfm_api_key: String,
    pub lastfm_api_secret: String,
    pub lastfm_session_key: String,
    pub lb_enabled: bool,
    pub lb_token: String,
}

impl ScrobbleConfig {
    pub fn from_extras(e: &Extras) -> Self {
        Self {
            lastfm_enabled: e.lastfm_enabled,
            lastfm_api_key: e.lastfm_api_key.trim().to_string(),
            lastfm_api_secret: e.lastfm_api_secret.trim().to_string(),
            lastfm_session_key: e.lastfm_session_key.trim().to_string(),
            lb_enabled: e.listenbrainz_enabled,
            lb_token: e.listenbrainz_token.trim().to_string(),
        }
    }

    pub fn lastfm_ready(&self) -> bool {
        self.lastfm_enabled
            && !self.lastfm_api_key.is_empty()
            && !self.lastfm_api_secret.is_empty()
            && !self.lastfm_session_key.is_empty()
    }

    pub fn lb_ready(&self) -> bool {
        self.lb_enabled && !self.lb_token.is_empty()
    }
}

pub struct StatsTracker {
    pub store: StatsStore,
    active_uri: String,
    active_start_ts: u64,
    last_pos_ms: u64,
    accum_ms: u64,
    scrobbled: bool,
    pub scrobble_status: Arc<Mutex<String>>,
}

impl StatsTracker {
    pub fn load() -> Self {
        let store = fs::read(stats_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            store,
            active_uri: String::new(),
            active_start_ts: 0,
            last_pos_ms: 0,
            accum_ms: 0,
            scrobbled: false,
            scrobble_status: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn save(&self) {
        let path = stats_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(bytes) = serde_json::to_vec(&self.store) {
            let tmp = path.with_extension("json.tmp");
            if fs::write(&tmp, bytes).is_ok() && fs::rename(&tmp, &path).is_err() {
                let _ = fs::remove_file(&tmp);
            }
        }
    }

    pub fn status(&self) -> String {
        self.scrobble_status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_default()
    }

    /// Called on each playback tick. Logs local play & triggers Last.fm/ListenBrainz scrobbling
    /// once the track passes >= 50% of duration or >= 30s (capped at 4 min).
    pub fn tick(
        &mut self,
        track: Option<&Track>,
        playing: bool,
        position_ms: u64,
        cfg: &ScrobbleConfig,
    ) {
        let Some(track) = track else {
            return;
        };
        let now = now_secs();
        if track.uri != self.active_uri {
            self.active_uri = track.uri.clone();
            self.active_start_ts = now;
            self.last_pos_ms = position_ms;
            self.accum_ms = 0;
            self.scrobbled = false;
            if playing {
                send_now_playing(track, cfg, self.scrobble_status.clone());
            }
            return;
        }
        // Detect replay of the same track (looped back near 0 after already scrobbling)
        if self.scrobbled && playing && self.last_pos_ms > 15_000 && position_ms < 3_000 {
            self.active_start_ts = now;
            self.accum_ms = 0;
            self.scrobbled = false;
            send_now_playing(track, cfg, self.scrobble_status.clone());
        }
        if playing && position_ms > self.last_pos_ms {
            let delta = position_ms - self.last_pos_ms;
            // Ignore manual seek jumps > 4s
            if delta <= 4_000 {
                self.accum_ms = self.accum_ms.saturating_add(delta);
            }
        }
        self.last_pos_ms = position_ms;

        let threshold = if track.duration_ms > 0 {
            (track.duration_ms / 2).min(240_000).max(15_000)
        } else {
            30_000
        };
        if !self.scrobbled && self.accum_ms >= threshold {
            self.scrobbled = true;
            let rec = PlayRecord {
                ts_secs: self.active_start_ts.max(now.saturating_sub(self.accum_ms / 1000)),
                uri: track.uri.clone(),
                title: track.title.clone(),
                artist: track.artist_names.clone(),
                artist_uri: track
                    .artists
                    .first()
                    .map(|a| a.uri.clone())
                    .unwrap_or_default(),
                album: track
                    .album
                    .as_ref()
                    .map(|a| a.name.clone())
                    .unwrap_or_default(),
                art_url: track
                    .art
                    .pick(250)
                    .unwrap_or_default(),
                duration_ms: track.duration_ms,
                played_ms: self.accum_ms.max(track.duration_ms / 2),
            };
            self.store.records.push(rec.clone());
            if self.store.records.len() > MAX_RECORDS {
                let drop_n = self.store.records.len() - MAX_RECORDS;
                self.store.records.drain(..drop_n);
            }
            self.save();
            send_scrobble(&rec, cfg, self.scrobble_status.clone());
        }
    }

    pub fn summarize(&self, range: TimeRange) -> StatsSummary {
        summarize_records_tz(&self.store.records, range, now_secs(), local_utc_offset_secs())
    }
}

#[cfg(windows)]
fn local_utc_offset_secs() -> i64 {
    #[repr(C)]
    struct SystemTimeWin {
        year: u16,
        month: u16,
        dow: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millis: u16,
    }
    #[repr(C)]
    struct TimeZoneInfo {
        bias: i32,
        std_name: [u16; 32],
        std_date: SystemTimeWin,
        std_bias: i32,
        dl_name: [u16; 32],
        dl_date: SystemTimeWin,
        dl_bias: i32,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTimeZoneInformation(lp_tzi: *mut TimeZoneInfo) -> u32;
    }
    let mut tzi: TimeZoneInfo = unsafe { std::mem::zeroed() };
    let mode = unsafe { GetTimeZoneInformation(&mut tzi) };
    let bias_mins = match mode {
        2 => tzi.bias + tzi.dl_bias,
        1 => tzi.bias + tzi.std_bias,
        _ => tzi.bias,
    };
    -(bias_mins as i64) * 60
}

#[cfg(not(windows))]
fn local_utc_offset_secs() -> i64 {
    0
}

#[cfg(test)]
pub fn summarize_records(records: &[PlayRecord], range: TimeRange, now: u64) -> StatsSummary {
    summarize_records_tz(records, range, now, 0)
}

pub fn summarize_records_tz(
    records: &[PlayRecord],
    range: TimeRange,
    now: u64,
    tz_offset_secs: i64,
) -> StatsSummary {
    let cutoff = range.cutoff_secs(now);
    let mut sum = StatsSummary::default();
    let mut artists: HashMap<String, ArtistStat> = HashMap::new();
    let mut tracks: HashMap<String, TrackStat> = HashMap::new();
    let mut active_days: HashSet<i64> = HashSet::new();
    let mut earliest = u64::MAX;

    for r in records {
        if r.ts_secs < cutoff {
            continue;
        }
        sum.total_plays += 1;
        let ms = r.played_ms.max(r.duration_ms);
        sum.total_ms = sum.total_ms.saturating_add(ms);
        earliest = earliest.min(r.ts_secs);
        let local_ts = (r.ts_secs as i64).saturating_add(tz_offset_secs);
        active_days.insert(local_ts.div_euclid(86_400));
        let hour = (local_ts.rem_euclid(86_400) / 3600) as usize;
        if hour < 24 {
            sum.hourly_counts[hour] += 1;
        }

        let artist_key = r
            .artist
            .split(',')
            .next()
            .unwrap_or(&r.artist)
            .trim()
            .to_string();
        if !artist_key.is_empty() {
            let entry = artists
                .entry(artist_key.to_ascii_lowercase())
                .or_insert_with(|| ArtistStat {
                    name: artist_key.clone(),
                    uri: r.artist_uri.clone(),
                    plays: 0,
                    total_ms: 0,
                });
            entry.plays += 1;
            entry.total_ms = entry.total_ms.saturating_add(ms);
            if entry.uri.is_empty() && !r.artist_uri.is_empty() {
                entry.uri = r.artist_uri.clone();
            }
        }

        let t_entry = tracks.entry(r.uri.clone()).or_insert_with(|| TrackStat {
            uri: r.uri.clone(),
            title: r.title.clone(),
            artist: r.artist.clone(),
            art_url: r.art_url.clone(),
            plays: 0,
            total_ms: 0,
        });
        t_entry.plays += 1;
        t_entry.total_ms = t_entry.total_ms.saturating_add(ms);
        if t_entry.art_url.is_empty() && !r.art_url.is_empty() {
            t_entry.art_url = r.art_url.clone();
        }
    }

    sum.unique_artists = artists.len();
    sum.unique_tracks = tracks.len();

    let mut top_a: Vec<_> = artists.into_values().collect();
    top_a.sort_by(|a, b| b.plays.cmp(&a.plays).then_with(|| b.total_ms.cmp(&a.total_ms)));
    top_a.truncate(10);
    sum.top_artists = top_a;

    let mut top_t: Vec<_> = tracks.into_values().collect();
    top_t.sort_by(|a, b| b.plays.cmp(&a.plays).then_with(|| b.total_ms.cmp(&a.total_ms)));
    top_t.truncate(15);
    sum.top_tracks = top_t;

    // Listening streak ending today or yesterday (in local time)
    let today = (now as i64).saturating_add(tz_offset_secs).div_euclid(86_400);
    let mut day = if active_days.contains(&today) {
        Some(today)
    } else if active_days.contains(&(today - 1)) {
        Some(today - 1)
    } else {
        None
    };
    while let Some(d) = day {
        if !active_days.contains(&d) {
            break;
        }
        sum.streak_days += 1;
        day = Some(d - 1);
    }

    if sum.total_plays > 0 {
        let span_days = match range {
            TimeRange::Daily => 1,
            TimeRange::Weekly => 7,
            TimeRange::Monthly => 30,
            TimeRange::Yearly => 365,
            TimeRange::AllTime => ((now.saturating_sub(earliest)) / 86_400).max(1),
        };
        sum.avg_daily_ms = sum.total_ms / span_days;
    }

    sum
}

fn stats_path() -> PathBuf {
    user_data::data_dir().join("listening_stats.json")
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn send_now_playing(track: &Track, cfg: &ScrobbleConfig, status: Arc<Mutex<String>>) {
    if !cfg.lastfm_ready() && !cfg.lb_ready() {
        return;
    }
    let artist = track.artist_names.clone();
    let title = track.title.clone();
    let album = track
        .album
        .as_ref()
        .map(|a| a.name.clone())
        .unwrap_or_default();
    let dur_secs = track.duration_ms / 1000;
    let cfg = cfg.clone();

    tokio::spawn(async move {
        let Ok(client) = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
        else {
            return;
        };
        if cfg.lb_ready() {
            let body = serde_json::json!({
                "listen_type": "playing_now",
                "payload": [{
                    "track_metadata": {
                        "artist_name": artist,
                        "track_name": title,
                        "release_name": album,
                    }
                }]
            });
            let _ = client
                .post("https://api.listenbrainz.org/1/submit-listens")
                .header("Authorization", format!("Token {}", cfg.lb_token))
                .json(&body)
                .send()
                .await;
        }
        if cfg.lastfm_ready() {
            let mut params = vec![
                ("api_key".to_string(), cfg.lastfm_api_key.clone()),
                ("artist".to_string(), artist),
                ("method".to_string(), "track.updateNowPlaying".to_string()),
                ("sk".to_string(), cfg.lastfm_session_key.clone()),
                ("track".to_string(), title),
            ];
            if !album.is_empty() {
                params.push(("album".to_string(), album));
            }
            if dur_secs > 0 {
                params.push(("duration".to_string(), dur_secs.to_string()));
            }
            let sig = lastfm_sig(&mut params, &cfg.lastfm_api_secret);
            params.push(("api_sig".to_string(), sig));
            params.push(("format".to_string(), "json".to_string()));
            let _ = client
                .post("https://ws.audioscrobbler.com/2.0/")
                .form(&params)
                .send()
                .await;
        }
        let _ = status;
    });
}

fn send_scrobble(rec: &PlayRecord, cfg: &ScrobbleConfig, status: Arc<Mutex<String>>) {
    if !cfg.lastfm_ready() && !cfg.lb_ready() {
        return;
    }
    let rec = rec.clone();
    let cfg = cfg.clone();

    tokio::spawn(async move {
        let Ok(client) = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .build()
        else {
            return;
        };
        let mut notes = Vec::new();
        if cfg.lb_ready() {
            let body = serde_json::json!({
                "listen_type": "single",
                "payload": [{
                    "listened_at": rec.ts_secs,
                    "track_metadata": {
                        "artist_name": rec.artist,
                        "track_name": rec.title,
                        "release_name": rec.album,
                        "additional_info": {
                            "media_player": "Spotirs",
                            "duration_ms": rec.duration_ms,
                        }
                    }
                }]
            });
            match client
                .post("https://api.listenbrainz.org/1/submit-listens")
                .header("Authorization", format!("Token {}", cfg.lb_token))
                .json(&body)
                .send()
                .await
            {
                Ok(r) if r.status().is_success() => notes.push("ListenBrainz OK".to_string()),
                Ok(r) => notes.push(format!("ListenBrainz HTTP {}", r.status().as_u16())),
                Err(_) => notes.push("ListenBrainz offline".to_string()),
            }
        }
        if cfg.lastfm_ready() {
            let mut params = vec![
                ("api_key".to_string(), cfg.lastfm_api_key.clone()),
                ("artist".to_string(), rec.artist.clone()),
                ("method".to_string(), "track.scrobble".to_string()),
                ("sk".to_string(), cfg.lastfm_session_key.clone()),
                ("timestamp".to_string(), rec.ts_secs.to_string()),
                ("track".to_string(), rec.title.clone()),
            ];
            if !rec.album.is_empty() {
                params.push(("album".to_string(), rec.album.clone()));
            }
            if rec.duration_ms >= 1000 {
                params.push(("duration".to_string(), (rec.duration_ms / 1000).to_string()));
            }
            let sig = lastfm_sig(&mut params, &cfg.lastfm_api_secret);
            params.push(("api_sig".to_string(), sig));
            params.push(("format".to_string(), "json".to_string()));
            match client
                .post("https://ws.audioscrobbler.com/2.0/")
                .form(&params)
                .send()
                .await
            {
                Ok(r) if r.status().is_success() => notes.push("Last.fm OK".to_string()),
                Ok(r) => notes.push(format!("Last.fm HTTP {}", r.status().as_u16())),
                Err(_) => notes.push("Last.fm offline".to_string()),
            }
        }
        if !notes.is_empty() {
            if let Ok(mut s) = status.lock() {
                *s = format!("{} — {}", notes.join(" · "), rec.title);
            }
        }
    });
}

fn lastfm_sig(params: &mut [(String, String)], secret: &str) -> String {
    params.sort_by(|a, b| a.0.cmp(&b.0));
    let mut raw = String::new();
    for (k, v) in params.iter() {
        raw.push_str(k);
        raw.push_str(v);
    }
    raw.push_str(secret);
    md5_hex(raw.as_bytes())
}

/// Pure-Rust RFC 1321 MD5 for Last.fm API request signatures (zero extra dependencies).
pub fn md5_hex(input: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5,  9, 14, 20, 5,  9, 14, 20, 5,  9, 14, 20, 5,  9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
        0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
        0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
        0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
        0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];
    let mut msg = input.to_vec();
    let bit_len = (input.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let (mut a0, mut b0, mut c0, mut d0): (u32, u32, u32, u32) =
        (0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476);

    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for (i, w) in m.iter_mut().enumerate() {
            *w = u32::from_le_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | ((!b) & d), i),
                16..=31 => ((d & b) | ((!d) & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | (!d)), (7 * i) % 16),
            };
            let temp = d;
            d = c;
            c = b;
            let x = a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]);
            b = b.wrapping_add(x.rotate_left(S[i]));
            a = temp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }

    let mut out = String::with_capacity(32);
    for w in [a0, b0, c0, d0] {
        for byte in w.to_le_bytes() {
            use std::fmt::Write;
            let _ = write!(&mut out, "{byte:02x}");
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_matches_rfc1321_vectors() {
        assert_eq!(md5_hex(b""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(md5_hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(
            md5_hex(b"message digest"),
            "f96b697d7cb7938d525a2f31aaf161d0"
        );
    }

    #[test]
    fn summarize_computes_top_artists_tracks_and_streak() {
        let now = 1_800_000_000u64;
        let recs = vec![
            PlayRecord {
                ts_secs: now - 300,
                uri: "spotify:track:1".into(),
                title: "Song A".into(),
                artist: "Artist X".into(),
                artist_uri: "spotify:artist:x".into(),
                album: "Alb".into(),
                art_url: String::new(),
                duration_ms: 200_000,
                played_ms: 180_000,
            },
            PlayRecord {
                ts_secs: now - 86_400,
                uri: "spotify:track:1".into(),
                title: "Song A".into(),
                artist: "Artist X, Artist Y".into(),
                artist_uri: "spotify:artist:x".into(),
                album: "Alb".into(),
                art_url: String::new(),
                duration_ms: 200_000,
                played_ms: 190_000,
            },
            PlayRecord {
                ts_secs: now - 86_400 * 40,
                uri: "spotify:track:2".into(),
                title: "Old Song".into(),
                artist: "Artist Z".into(),
                artist_uri: String::new(),
                album: String::new(),
                art_url: String::new(),
                duration_ms: 120_000,
                played_ms: 120_000,
            },
        ];
        let m = summarize_records(&recs, TimeRange::Monthly, now);
        assert_eq!(m.total_plays, 2);
        assert_eq!(m.unique_tracks, 1);
        assert_eq!(m.unique_artists, 1);
        assert_eq!(m.streak_days, 2);
        assert_eq!(m.top_artists[0].name, "Artist X");
        assert_eq!(m.top_tracks[0].plays, 2);

        let all = summarize_records(&recs, TimeRange::AllTime, now);
        assert_eq!(all.total_plays, 3);
        assert_eq!(all.unique_tracks, 2);
    }

    #[test]
    fn summarize_applies_local_timezone_offset_to_hours_and_days() {
        // 23:30 UTC -> 02:30 local in UTC+3 (+10800s)
        let utc_ts = 1_800_055_800u64;
        assert_eq!((utc_ts % 86_400) / 3600, 23);
        let rec = PlayRecord {
            ts_secs: utc_ts,
            uri: "spotify:track:tz".into(),
            title: "Night".into(),
            artist: "DJ".into(),
            artist_uri: String::new(),
            album: String::new(),
            art_url: String::new(),
            duration_ms: 180_000,
            played_ms: 180_000,
        };
        let sum = summarize_records_tz(&[rec], TimeRange::Daily, utc_ts + 60, 3 * 3600);
        assert_eq!(sum.hourly_counts[2], 1);
        assert_eq!(sum.hourly_counts[23], 0);
        assert_eq!(sum.streak_days, 1);
    }
}
