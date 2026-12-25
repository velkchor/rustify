use super::*;

pub const LIKED: &str = COLLECTION_TRACKS_URI;
pub const LOCAL: &str = "spotirs:files";
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Home(String),
    Search(String),
    Podcasts,
    Library(String),
    Item(String, u64),
    Recents(u64),
    Downloads,
    Files,
    Stats,
    Settings,
    Profile,
    Lyrics(String),
    User(String),
}
impl Route {
    pub fn home() -> Self {
        Self::Home(String::new())
    }
    pub fn library() -> Self {
        Self::Library(String::new())
    }
    pub fn item(u: &str) -> Self {
        Self::Item(if u == LIKED_SONGS_URI { LIKED } else { u }.into(), 0)
    }
    pub fn uri(&self) -> &str {
        match self {
            Self::Item(u, _) | Self::Library(u) => u,
            Self::Files => LOCAL,
            _ => "",
        }
    }
    pub fn link(raw: &str) -> Option<Self> {
        let raw = raw.trim();
        let uri = if let Some(link) = raw.strip_prefix("https://open.spotify.com/") {
            let mut parts = link
                .split(['?', '#'])
                .next()?
                .trim_matches('/')
                .split('/')
                .rev();
            let id = parts.next()?;
            format!("spotify:{}:{id}", parts.next()?)
        } else {
            raw.to_owned()
        };
        let mut parts = uri.split(':');
        if parts.next() != Some("spotify") {
            return None;
        }
        let k = parts.next()?;
        let id = parts.next()?;
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        {
            return None;
        }
        if k == "user" && parts.next() == Some("folder") {
            return Some(Self::Library(uri));
        }
        if k == "user" {
            return Some(Self::User(uri));
        }
        matches!(
            k,
            "track"
                | "playlist"
                | "artist"
                | "album"
                | "episode"
                | "show"
                | "collection"
                | "audiobook"
                | "chapter"
        )
        .then(|| {
            Self::item(
                &uri.replace("spotify:audiobook:", "spotify:show:")
                    .replace("spotify:chapter:", "spotify:episode:"),
            )
        })
    }
}

#[derive(Clone, Default)]
pub struct PodcastsHub {
    pub followed: Vec<LibraryItem>,
    pub audiobooks: Vec<LibraryItem>,
    pub home: Option<HomeData>,
    pub discover_shows: Vec<Card>,
    pub discover_episodes: Vec<Card>,
}

#[derive(Clone)]
pub enum Page {
    Home(HomeData),
    Browse(Vec<BrowseCard>),
    Search(SearchData, Vec<Card>),
    Podcasts(PodcastsHub),
    Library(LibraryV3),
    List(PlaylistPage),
    Album(AlbumPage),
    Artist(ArtistPage),
    Show(ShowPage, Vec<Track>),
    Episode(podcast::Episode),
    Track(Track),
    Recent(RecentsPage),
    Downloads(spotirs_core::offline::OfflineIndex),
    Files(Vec<Track>),
    Profile(actions::UserProfile),
    Lyrics(lyrics::Lyrics),
    User(UserProfileView),
}
impl Page {
    pub fn playback(&self) -> Option<(&str, &str, &[Track])> {
        Some(match self {
            Self::List(p) => (&p.title, &p.uri, &p.tracks),
            Self::Album(p) => (&p.title, &p.uri, &p.tracks),
            Self::Artist(p) => (&p.name, &p.uri, &p.top_tracks),
            Self::Show(p, ts) => (&p.show.name, &p.show.uri, ts),
            Self::Track(t) => (&t.title, &t.uri, std::slice::from_ref(t)),
            Self::Files(ts) => ("Local Files", LOCAL, ts),
            Self::Search(s, _) => ("Search", "", &s.tracks),
            _ => return None,
        })
    }
    pub fn color(&self) -> Option<u32> {
        match self {
            Self::List(p) => p.color,
            Self::Album(p) => p.color,
            Self::Artist(p) => p.color,
            Self::Show(p, _) => p.show.color,
            Self::Episode(e) => e.color,
            Self::Track(t) => t.color,
            Self::User(p) => p.color,
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Pane {
    #[default]
    None,
    Queue,
    Lyrics,
    Connect,
    AudioOutput,
    Details,
}
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Transition {
    #[default]
    None,
    Reveal,
    Slide(f32),
}
#[derive(Clone)]
pub struct ArtistModal {
    pub uri: String,
    pub gallery: usize,
    pub pending: Option<usize>,
    pub dir: f32,
    pub at: f64,
    pub opened: f64,
    pub closing_at: Option<f64>,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Extras {
    pub last_volume: Option<f32>,
    pub history: Vec<String>,
    pub discord: bool,
    pub discord_migrated: bool,
    pub canvas: bool,
    pub reduce: bool,
    pub compact: bool,
    pub eco: bool,
    pub plain: bool,
    pub output: Option<String>,
    pub no_keys: bool,
    pub no_connect: bool,
    pub skip_dj_speech: bool,
    #[serde(default)]
    pub dj_access: Option<bool>,
    pub connect_id: String,
    #[serde(default = "normal_size")]
    pub lyric_size: usize,
    pub offset: i32,
    pub no_sweep: bool,
    /// Offline cache of search-history entities; listening history is separate.
    #[serde(default)]
    pub local_recent: Vec<RecentItem>,
    #[serde(default)]
    pub search_history_v2: bool,
    #[serde(default)]
    pub hidden_recent: Vec<String>,
    #[serde(default)]
    pub blocked_artists: Vec<String>,
    pub eq_enabled: bool,
    #[serde(default = "flat_eq")]
    pub eq_gains: [f32; EQ_BANDS],
    pub eq_preset: usize,
    pub eq_pro: bool,
    pub eq_detail: [f32; 6],
    pub eq_preamp: Option<f32>,
    pub eq_no_spectrum: bool,
    #[serde(
        default,
        alias = "eq_underwater",
        deserialize_with = "crate::equalizer::deserialize_effect_index"
    )]
    pub eq_effect: u8,
    pub eq_saved: Vec<(String, equalizer::Curve)>,
    pub eq_devices: HashMap<String, equalizer::Profile>,
    pub eq_name: Option<String>,
    // --- Localization & Full UI Customization ---
    #[serde(default = "default_lang")]
    pub lang: String,
    /// 0 = macOS (Right), 1 = macOS (Left), 2 = Windows (Right)
    #[serde(default)]
    pub window_style: u8,
    /// 0..29 = Aeri (ytm-rs) theme preset, 30 = custom RGB
    #[serde(default)]
    pub theme_preset: u8,
    /// 0 = Auto (theme), 1..8 = accent preset, 9 = custom RGB
    #[serde(default)]
    pub accent_preset: u8,
    #[serde(default = "default_custom_accent")]
    pub custom_accent: u32,
    #[serde(default = "default_custom_bg_top")]
    pub custom_bg_top: u32,
    #[serde(default = "default_custom_bg_bottom")]
    pub custom_bg_bottom: u32,
    /// 0 = Liquid Glass, 1 = Frosted, 2 = Flat, 3 = High Contrast
    #[serde(default)]
    pub surface_style: u8,
    #[serde(default = "default_glass_opacity")]
    pub glass_opacity: f32,
    #[serde(default = "default_blur_strength")]
    pub blur_strength: f32,
    #[serde(default = "default_glow_intensity")]
    pub glow_intensity: f32,
    #[serde(default = "default_wallpaper_dim")]
    pub wallpaper_dim: f32,
    /// 0 = Sharp, 1 = Balanced, 2 = Round, 3 = Dock
    #[serde(default = "default_balanced")]
    pub corner_style: u8,
    /// 0 = Compact, 1 = Normal, 2 = Large
    #[serde(default = "default_balanced")]
    pub font_scale: u8,
    /// 0 = Left, 1 = Right
    #[serde(default)]
    pub sidebar_side: u8,
    /// 0 = Floating, 1 = Docked, 2 = Compact
    #[serde(default)]
    pub player_style: u8,
    #[serde(default = "default_true")]
    pub show_titlebar_name: bool,
    // --- Scrobbling (Last.fm & ListenBrainz) ---
    #[serde(default)]
    pub lastfm_enabled: bool,
    #[serde(default)]
    pub lastfm_api_key: String,
    #[serde(default)]
    pub lastfm_api_secret: String,
    #[serde(default)]
    pub lastfm_session_key: String,
    #[serde(default)]
    pub listenbrainz_enabled: bool,
    #[serde(default)]
    pub listenbrainz_token: String,
    // --- Dual-Language Lyrics Translation ---
    #[serde(default)]
    pub lyrics_translate: bool,
    #[serde(default = "default_true")]
    pub lyrics_romanize: bool,
    #[serde(default = "default_lang")]
    pub lyrics_target_lang: String,
    // --- Lyrics Sources ---
    #[serde(default = "default_true")]
    pub lyrics_src_spotify: bool,
    #[serde(default = "default_true")]
    pub lyrics_src_lrclib: bool,
    #[serde(default = "default_true")]
    pub lyrics_src_netease: bool,
    #[serde(default = "default_all_lyrics_sources")]
    pub lyrics_sources_mask: u8,
    // --- OBS / Stream Overlay (localhost:9999) ---
    #[serde(default)]
    pub obs_enabled: bool,
    #[serde(default = "default_obs_port")]
    pub obs_port: u16,
    /// 0 = Glass, 1 = Minimal, 2 = Vinyl, 3 = Pill
    #[serde(default)]
    pub obs_style: u8,
    // --- Performance & FPS ---
    /// 0 = 30 FPS, 1 = 60 FPS, 2 = 144 FPS, 3 = Unlimited (default)
    #[serde(default = "default_fps_unlimited")]
    pub fps_mode: u8,
    #[serde(default = "default_true")]
    pub game_mode_auto: bool,
    // --- Audio Enhancements ---
    /// Crossfade duration in seconds (0..=12, 0 = off)
    #[serde(default)]
    pub crossfade_secs: u8,
    #[serde(default = "default_true")]
    pub gapless: bool,
    #[serde(default)]
    pub normalize_loudness: bool,
    /// Target LUFS (-16 quiet, -14 normal, -11 loud)
    #[serde(default = "default_target_lufs")]
    pub target_lufs: i8,
    #[serde(default = "default_true")]
    pub auto_eq_enabled: bool,
    // --- Sleep Timer Action ---
    /// 0 = Pause, 1 = Fade out & Pause, 2 = Close Spotirs, 3 = Sleep PC
    #[serde(default = "default_sleep_fade")]
    pub sleep_action: u8,
    // --- Twitch / Kick Song Request Bot ---
    #[serde(default)]
    pub sr_enabled: bool,
    #[serde(default)]
    pub sr_blacklist: String,
    // --- Concerts & Taste Match ---
    #[serde(default)]
    pub concert_city: String,
    // --- System Tray & Global Hotkeys ---
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub global_hotkeys_enabled: bool,
    #[serde(default = "default_global_hotkeys")]
    pub global_hotkeys: HashMap<String, String>,
    // --- Listen Together ---
    #[serde(default = "default_room_port")]
    pub room_port: u16,
    // --- App Icon (persists across updates) ---
    #[serde(default)]
    pub app_icon: u8,
    // --- Discord Rich Presence Options ---
    #[serde(default = "default_true")]
    pub discord_show_paused: bool,
    #[serde(default)]
    pub discord_hide_details: bool,
    // --- OBS / Stream Deck / Chat Template ---
    #[serde(default = "default_song_tpl")]
    pub obs_song_template: String,
    // --- Smart Lights (WLED / Home Assistant / Hue) ---
    #[serde(default)]
    pub smart_light_enabled: bool,
    #[serde(default)]
    pub smart_light_url: String,
    // --- Now Playing Cover Customization ---
    /// 0 = Square, 1 = Vinyl, 2 = CD, 3 = Circle, 4 = Cassette
    #[serde(default)]
    pub cover_style: u8,
    #[serde(default = "default_true")]
    pub cover_spin: bool,
    #[serde(default = "default_true")]
    pub parallax_cover: bool,
    /// 0 = Slow, 1 = Normal, 2 = Fast
    #[serde(default = "default_balanced")]
    pub cover_spin_speed: u8,
    // --- Dynamic Bass Boost & Dual Output ---
    /// 0 = Off, 1 = Soft (+2.5 dB), 2 = Punchy (+5 dB), 3 = Deep (+7.5 dB)
    #[serde(default)]
    pub bass_boost: u8,
    #[serde(default)]
    pub dual_output_enabled: bool,
    #[serde(default)]
    pub secondary_output: String,
    // --- Language Learning Mode ---
    #[serde(default)]
    pub lyrics_learn_mode: bool,
    // --- Discord Voice Channel "Spotirs Bot" Bridge ---
    #[serde(default)]
    pub discord_bot_url: String,
    #[serde(default)]
    pub discord_bot_channel: String,
}
fn default_song_tpl() -> String {
    "Now playing: {title} — {artist}".into()
}
fn default_global_hotkeys() -> HashMap<String, String> {
    crate::hotkeys::default_bindings()
}
fn default_room_port() -> u16 {
    crate::listen_together::DEFAULT_ROOM_PORT
}
fn default_fps_unlimited() -> u8 {
    3
}
fn default_target_lufs() -> i8 {
    -14
}
fn default_all_lyrics_sources() -> u8 {
    0xFF
}
fn default_sleep_fade() -> u8 {
    1
}
fn default_obs_port() -> u16 {
    crate::obs_overlay::DEFAULT_OBS_PORT
}
fn default_lang() -> String {
    "auto".into()
}
fn default_custom_accent() -> u32 {
    0xc0adff
}
fn default_custom_bg_top() -> u32 {
    0x211c38
}
fn default_custom_bg_bottom() -> u32 {
    0x090911
}
fn default_glass_opacity() -> f32 {
    0.22
}
fn default_blur_strength() -> f32 {
    1.0
}
fn default_glow_intensity() -> f32 {
    0.46
}
fn default_wallpaper_dim() -> f32 {
    0.62
}
fn default_balanced() -> u8 {
    1
}
fn default_true() -> bool {
    true
}
impl Default for Extras {
    fn default() -> Self {
        Self {
            last_volume: None,
            history: Vec::new(),
            discord: false,
            discord_migrated: false,
            canvas: false,
            reduce: false,
            compact: false,
            eco: false,
            plain: false,
            output: None,
            no_keys: false,
            no_connect: false,
            skip_dj_speech: false,
            dj_access: None,
            connect_id: String::new(),
            lyric_size: normal_size(),
            offset: 0,
            no_sweep: false,
            local_recent: Vec::new(),
            search_history_v2: false,
            hidden_recent: Vec::new(),
            blocked_artists: Vec::new(),
            eq_enabled: false,
            eq_gains: flat_eq(),
            eq_preset: 0,
            eq_pro: false,
            eq_detail: [0.0; 6],
            eq_preamp: None,
            eq_no_spectrum: false,
            eq_effect: 0,
            eq_saved: Vec::new(),
            eq_devices: HashMap::new(),
            eq_name: None,
            lang: default_lang(),
            window_style: 0,
            theme_preset: 0,
            accent_preset: 0,
            custom_accent: default_custom_accent(),
            custom_bg_top: default_custom_bg_top(),
            custom_bg_bottom: default_custom_bg_bottom(),
            surface_style: 0,
            glass_opacity: default_glass_opacity(),
            blur_strength: default_blur_strength(),
            glow_intensity: default_glow_intensity(),
            wallpaper_dim: default_wallpaper_dim(),
            corner_style: default_balanced(),
            font_scale: default_balanced(),
            sidebar_side: 0,
            player_style: 0,
            show_titlebar_name: default_true(),
            lastfm_enabled: false,
            lastfm_api_key: String::new(),
            lastfm_api_secret: String::new(),
            lastfm_session_key: String::new(),
            listenbrainz_enabled: false,
            listenbrainz_token: String::new(),
            lyrics_translate: false,
            lyrics_romanize: true,
            lyrics_target_lang: default_lang(),
            lyrics_src_spotify: true,
            lyrics_src_lrclib: true,
            lyrics_src_netease: true,
            lyrics_sources_mask: default_all_lyrics_sources(),
            obs_enabled: false,
            obs_port: default_obs_port(),
            obs_style: 0,
            fps_mode: default_fps_unlimited(),
            game_mode_auto: true,
            crossfade_secs: 0,
            gapless: true,
            normalize_loudness: false,
            target_lufs: default_target_lufs(),
            auto_eq_enabled: true,
            sleep_action: default_sleep_fade(),
            sr_enabled: false,
            sr_blacklist: String::new(),
            concert_city: String::new(),
            close_to_tray: false,
            global_hotkeys_enabled: true,
            global_hotkeys: default_global_hotkeys(),
            room_port: default_room_port(),
            app_icon: 0,
            discord_show_paused: true,
            discord_hide_details: false,
            obs_song_template: default_song_tpl(),
            smart_light_enabled: false,
            smart_light_url: String::new(),
            cover_style: 0,
            cover_spin: true,
            parallax_cover: true,
            cover_spin_speed: 1,
            bass_boost: 0,
            dual_output_enabled: false,
            secondary_output: String::new(),
            lyrics_learn_mode: false,
            discord_bot_url: String::new(),
            discord_bot_channel: String::new(),
        }
    }
}
impl Extras {
    pub fn reset_appearance(&mut self) {
        self.window_style = 0;
        self.theme_preset = 0;
        self.accent_preset = 0;
        self.custom_accent = default_custom_accent();
        self.custom_bg_top = default_custom_bg_top();
        self.custom_bg_bottom = default_custom_bg_bottom();
        self.surface_style = 0;
        self.glass_opacity = default_glass_opacity();
        self.blur_strength = default_blur_strength();
        self.glow_intensity = default_glow_intensity();
        self.wallpaper_dim = default_wallpaper_dim();
        self.corner_style = default_balanced();
        self.font_scale = default_balanced();
        self.sidebar_side = 0;
        self.player_style = 0;
        self.show_titlebar_name = true;
        self.plain = false;
        self.compact = false;
        self.eco = false;
        self.reduce = false;
    }
}
fn normal_size() -> usize {
    1
}
fn flat_eq() -> [f32; EQ_BANDS] {
    [0.0; EQ_BANDS]
}
pub const EQ_CUSTOM: usize = EQ_PRESETS.len();
pub const EQ_PRESETS: &[(&str, [f32; EQ_BANDS])] = &[
    ("Flat", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ("Acoustic", [4.0, 3.0, 1.0, 1.5, 2.5, 2.0]),
    ("Bass Booster", [5.0, 4.0, 3.0, 1.0, 0.0, 0.0]),
    ("Bass Reducer", [-3.0, -3.0, -1.0, 0.0, 0.0, 0.0]),
    ("Classical", [4.0, 3.0, 0.0, 0.0, 0.0, 3.0]),
    ("Dance", [5.0, 3.0, 0.0, 1.0, 3.0, 4.0]),
    ("Deep", [4.0, 2.0, 0.0, 1.0, 3.0, 2.0]),
    ("Electronic", [4.0, 2.0, 0.0, 0.0, 3.0, 5.0]),
    ("Hip-Hop", [5.0, 3.0, 0.0, 1.0, 2.0, 1.0]),
    ("Jazz", [3.0, 1.0, 0.0, 1.0, 2.0, 3.0]),
    ("Latin", [3.0, 0.0, 0.0, 1.0, 3.0, 4.0]),
    ("Loudness", [5.0, 3.0, 0.0, 0.0, 3.0, 4.0]),
    ("Lounge", [3.0, 0.0, 0.0, 0.0, 2.0, 3.0]),
    ("Piano", [3.0, 1.0, 0.0, 1.0, 2.0, 3.0]),
    ("Pop", [-1.0, -1.0, 2.0, 3.0, 2.0, 0.0]),
    ("R&B", [4.0, 2.0, 0.0, 1.0, 2.0, 1.0]),
    ("Rock", [4.0, 2.0, 0.0, 1.0, 3.0, 4.0]),
    ("Small Speakers", [4.0, 2.0, 0.0, -1.0, -2.0, -2.0]),
    ("Spoken Word", [-2.0, -1.0, 0.0, 2.0, 3.0, 1.0]),
    ("Treble Booster", [0.0, 0.0, 0.0, 1.0, 3.0, 5.0]),
    ("Treble Reducer", [0.0, 0.0, 0.0, -2.0, -3.0, -3.0]),
    ("Vocal Booster", [-1.0, -2.0, 0.0, 3.0, 3.0, 2.0]),
];
impl Extras {
    /// Rich Presence is on by default now that Spotirs ships a built-in Discord
    /// application. Existing configs predate the marker and migrate once;
    /// turning the toggle off afterwards is preserved.
    pub fn migrate_discord_default(&mut self) -> bool {
        if self.discord_migrated {
            return false;
        }
        self.discord_migrated = true;
        self.discord = true;
        true
    }
    pub fn toggle_mute(&mut self, current: f32) -> f32 {
        if current > 0.0 {
            self.last_volume = Some(current);
            0.0
        } else {
            self.last_volume.unwrap_or(0.3)
        }
    }

    pub fn remember(&mut self, q: &str) {
        if q.trim().is_empty() {
            return;
        }
        self.history.retain(|s| !s.eq_ignore_ascii_case(q));
        self.history.insert(0, q.into());
        self.history.truncate(10)
    }
}
pub type Pages = HashMap<Route, Arc<Page>>;
#[derive(Default)]
pub struct View {
    pub eq: equalizer::Editor,
    pub plan: String,
    pub market: String,
    pub edit_when_ready: Option<String>,
    pub membership: HashMap<String, bool>,
    pub revision: u64,
    pub past: Vec<Route>,
    pub forward: Vec<Route>,
    pub entered: f64,
    pub query: String,
    pub search_at: Option<f64>,
    pub focus_search: bool,
    pub editing: bool,
    pub filter: usize,
    pub local_filter: String,
    pub pane: Pane,
    pub last_pane: Pane,
    pub expanded: bool,
    pub video: usize,
    pub seek: Option<f32>,
    pub menu: Option<menus::Menu>,
    pub menu_pos: Vec2,
    pub menu_time: f64,
    pub menu_focus: bool,
    pub menu_exit: Option<menus::MenuExit>,
    pub submenu: Option<menus::Submenu>,
    pub submenu_pos: Vec2,
    pub submenu_time: f64,
    pub right_targets: Vec<(Rect, menus::Menu)>,
    pub create_add_track: Option<Track>,
    pub sleep: Option<SleepTimer>,
    pub credits: Option<credits::Modal>,
    pub logout: bool,
    pub shelves: HashMap<Id, usize>,
    pub descriptions: HashSet<Id>,
    pub cache_bytes: Option<u64>,
    pub scanning: bool,
    pub rescan: bool,
    pub error_serial: u64,
    pub empty_next_serial: u64,
    pub finished: u64,
    pub saved_at: f64,
    pub snapshot_ready: bool,
    pub last_presence: Option<(String, bool, i64)>,
    pub pending_play: Option<Route>,
    pub restore: Option<Route>,
    pub started: bool,
    pub outputs: Option<Vec<(String, String)>>,
    pub history_tab: usize,
    pub fullscreen: bool,
    pub media_tried: bool,
    pub media_error: bool,
    pub stage: stage::Stage,
    pub loading_done: Option<f64>,
    pub search_history_open: bool,
    pub search_rect: Rect,
    pub history_searches: Vec<RecentItem>,
    pub history_loading: bool,
    pub history_at: f64,
    pub search_filter: usize,
    pub transition: Transition,
    pub transition_at: f64,
    pub next_transition: Option<Transition>,
    pub side_index: usize,
    pub prev_route: Option<Route>,
    pub prev_page: Option<Arc<Page>>,
    pub lib_pos: HashMap<String, f32>,
    pub home_prev: Option<HomeData>,
    pub home_dir: f32,
    pub home_at: f64,
    pub home_pending: bool,
    pub artist_modal: Option<ArtistModal>,
    pub artist_years: HashMap<String, Option<u32>>,
    pub bar_old: Option<Track>,
    pub bar_since: f64,
    pub bar_sign: f32,
    pub connect: connect::ConnectState,
    pub remote_tracks: HashMap<String, Track>,
    pub connect_fetching: HashSet<String>,
    pub connect_skipped: HashSet<String>,
    pub connect_fetch_at: f64,
    pub connect_remote: String,
    pub connect_prefetched: String,
    pub connect_pending: Option<(String, f64)>,
    pub connect_volume: Option<RemoteVolume>,
    pub connect_active: Option<connect::DeviceView>,
    pub connect_prev_active: Option<connect::DeviceView>,
    pub connect_switch_at: f64,
    pub podcasts_tab: usize,
    pub lang_open: bool,
    pub lang_query: String,
    pub saved_accounts: Vec<login::SavedAccount>,
    pub switch_account: Option<String>,
    pub add_account: bool,
    pub obs_port_buf: String,
    pub room_port_buf: String,
    pub room_target_buf: String,
    pub room_code_buf: String,
    pub room_name_buf: String,
    pub room_chat_buf: String,
    pub room_sync_at: f64,
    pub room_last_uri: String,
    pub room_last_playing: bool,
    pub hotkey_errors: Vec<String>,
    pub track_notes: crate::track_notes::TrackNotesStore,
    pub note_uri_loaded: String,
    pub note_buf: String,
    pub note_tags_buf: String,
    pub import_text_buf: String,
    pub import_status: String,
    pub last_light_hex: u32,
    pub last_light_playing: bool,
    pub audio_hotswap_tried: bool,
    pub icon_previews: Vec<ImageId>,
    pub ai_discovery_buf: String,
    pub ai_discovery_status: String,
    pub tag_editor: tag_editor::TagEditorState,
    pub game_mode_active: bool,
    pub game_check_at: f64,
    pub last_auto_eq_device: String,
    pub sleep_fade_restore_vol: Option<f32>,
    pub private_session_until: Option<std::time::Instant>,
    pub private_menu_open: bool,
    pub ai_memory: local_ai::AiMemory,
    pub lyrics_translations: lyrics_translate::TranslationCache,
    pub offline_tracks: HashSet<String>,
    pub offline_collections: HashSet<String>,
    pub downloading: HashMap<String, (usize, usize)>,
    pub track_playlists: HashMap<String, Vec<(String, String)>>,
    pub playlist_scan_started: bool,
    pub stats_range: usize,
    pub dedup_busy: bool,
    pub import_busy: bool,
}
#[derive(Clone)]
pub struct RemoteVolume {
    pub target: String,
    pub value: f32,
    pub changed_at: f64,
    pub sent_at: f64,
}
pub enum SleepTimer {
    Minutes { until: std::time::Instant, minutes: u64 },
    EndOfTrack { uri: String },
}

pub fn friendly(e: &str) -> &'static str {
    let low = e.to_ascii_lowercase();
    if low.contains("429") || low.contains("rate limit") {
        "Spotify rate limit reached. Wait a minute and try again."
    } else if low.contains("xmeta: no audio files")
        || low.contains("no supported ogg")
        || low.contains("no playable ogg")
    {
        "No playable stream for this track (region-locked or removed)."
    } else if low.contains("no cdn url") {
        "Audio server unavailable for this track. Try again in a moment."
    } else if low.contains("decode error") {
        "Could not decode audio stream (corrupted or unsupported format)."
    } else if low.contains("403") || low.contains("forbidden") {
        if low.contains("clienttoken") || low.contains("storage-resolve") {
            "Spotify rejected this request (403). Try again or re-sign in."
        } else {
            "Playback restricted for this track or region (403)."
        }
    } else if low.contains("401") || low.contains("unauthorized") {
        "Session expired. Sign in again from Settings."
    } else if low.contains("404") || low.contains("not found") {
        "This track or item was not found on Spotify."
    } else if low.contains("500")
        || low.contains("502")
        || low.contains("503")
        || low.contains("504")
    {
        "Spotify server error. Try again in a moment."
    } else if low.contains("output")
        || low.contains("cpal")
        || low.contains("audio device")
        || low.contains("wasapi")
    {
        "Check your audio output device and try again."
    } else if low.contains("local file") {
        "File unavailable. Rescan your music folders."
    } else if low.contains("timed out") || low.contains("timeout") {
        "Request timed out. Check your connection and try again."
    } else if low.contains("playplay")
        || low.contains("audio key")
        || low.contains("decrypt")
        || low.contains("drm")
    {
        "Could not unlock audio stream. Skip to the next track or restart Spotirs."
    } else if low.contains("dns")
        || low.contains("connection")
        || low.contains("network")
        || low.contains("offline")
        || low.contains("connect")
    {
        "Network error. Check your internet connection and try again."
    } else {
        "Couldn’t load this item. Try again or skip to the next track."
    }
}
pub fn sidebar_index(route: &Route) -> Option<usize> {
    match route {
        Route::Home(_) => Some(0),
        Route::Search(_) => Some(1),
        Route::Podcasts => Some(2),
        Route::Library(_) => Some(3),
        Route::Item(u, _) if u == LIKED => Some(4),
        Route::Recents(_) => Some(5),
        Route::Downloads => Some(6),
        Route::Files => Some(7),
        Route::Stats => Some(8),
        Route::Settings => Some(10),
        _ => None,
    }
}
pub fn as_card(t: &Track) -> Card {
    Card {
        uri: t.uri.clone(),
        kind: EntityKind::Track,
        title: t.title.clone(),
        subtitle: t.artist_names.clone(),
        art: t.art.clone(),
        color: t.color,
        round: false,
        track: Some(t.clone()),
    }
}
pub fn recent_item_from_card(c: &Card) -> RecentItem {
    RecentItem {
        uri: c.uri.clone(),
        kind: c.kind,
        title: c.title.clone(),
        subtitle: strip_html(&c.subtitle),
        art: c.art.clone(),
        color: c.color,
        added_at: String::new(),
    }
}
pub fn recent_item_from_track(t: &Track) -> RecentItem {
    RecentItem {
        uri: t.uri.clone(),
        kind: if t.uri.starts_with("spotify:episode:") {
            EntityKind::Other
        } else {
            EntityKind::Track
        },
        title: t.title.clone(),
        subtitle: t.artist_names.clone(),
        art: t.art.clone(),
        color: t.color,
        added_at: String::new(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mute_preserves_quiet_volume_across_restart() {
        let mut prefs: Extras = serde_json::from_str("{}").unwrap();
        assert_eq!(prefs.toggle_mute(0.0), 0.3);
        assert_eq!(prefs.toggle_mute(0.02), 0.0);
        let mut restored: Extras =
            serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
        assert_eq!(restored.toggle_mute(0.0), 0.02);
    }
    #[test]
    fn equalizer_prefs_roundtrip_and_defaults() {
        let mut prefs = Extras::default();
        assert!(!prefs.eq_enabled);
        assert_eq!(prefs.eq_gains, [0.0; EQ_BANDS]);
        assert_eq!(prefs.eq_preset, 0);
        prefs.eq_enabled = true;
        prefs.eq_gains = EQ_PRESETS[2].1;
        prefs.eq_preset = 2;
        let restored: Extras =
            serde_json::from_slice(&serde_json::to_vec(&prefs).unwrap()).unwrap();
        assert!(restored.eq_enabled);
        assert_eq!(restored.eq_gains, prefs.eq_gains);
        assert_eq!(restored.eq_preset, 2);
        let legacy: Extras = serde_json::from_str("{\"history\":[]}").unwrap();
        assert!(!legacy.eq_enabled);
        assert_eq!(legacy.eq_gains, [0.0; EQ_BANDS]);
        assert_eq!(legacy.eq_preset, 0);
        for (name, gains) in EQ_PRESETS {
            assert!(
                gains.iter().all(|g| g.abs() <= EQ_MAX_DB),
                "preset {name} out of range"
            );
        }
    }
    #[test]
    fn discord_defaults_on_with_one_time_opt_out() {
        let mut fresh = Extras::default();
        assert!(!fresh.discord_migrated);
        assert!(fresh.migrate_discord_default());
        assert!(fresh.discord);
        assert!(!fresh.migrate_discord_default());
        fresh.discord = false;
        let mut restored: Extras =
            serde_json::from_slice(&serde_json::to_vec(&fresh).unwrap()).unwrap();
        assert!(!restored.migrate_discord_default());
        assert!(!restored.discord);
        let mut legacy: Extras = serde_json::from_str("{\"discord\":false}").unwrap();
        assert!(legacy.migrate_discord_default());
        assert!(legacy.discord);
    }
    #[test]
    fn links() {
        assert_eq!(
            Route::link("https://open.spotify.com/intl-de/album/abcdef?si=x"),
            Some(Route::item("spotify:album:abcdef"))
        );
        assert_eq!(
            Route::link("spotify:playlist:37i9dQZF1F5p3rmiWPIYgZ"),
            Some(Route::item(LIKED))
        );
        assert_eq!(Route::link("other:track:abc"), None);
        assert_eq!(
            Route::link("spotify:user:a:folder:b"),
            Some(Route::Library("spotify:user:a:folder:b".into()))
        );
    }
    #[test]
    fn history() {
        let mut x = Extras::default();
        for n in 0..15 {
            x.remember(&n.to_string())
        }
        x.remember("12");
        assert_eq!(x.history.len(), 10);
        assert_eq!(x.history[0], "12");
    }
}
