#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(target_os = "android")]
mod android_bridge;
mod app_icon;
mod artist_modal;
mod audio_enhance;
mod chrome;
mod connect;
mod cover_upscale;
mod credits;
mod diagnostics;
mod discord_bot;
mod dj;
mod equalizer;
mod hotkeys;
mod i18n;
mod i18n_world;
mod instance;
mod library;
mod listen_together;
mod local_ai;
mod lyric_card;
mod media;
mod metadata_fetch;
mod model;
mod playlist_import;
mod profile_sync;
mod smart_lights;
mod stage;
mod tag_editor;
mod taskbar;
mod taste_match;
mod theme;
mod track_notes;
mod verse;
use rust_glass::winit::window::{Fullscreen, Window};
mod changes;
mod lyrics_fallback;
mod lyrics_translate;
mod menus;
mod native;
mod obs_overlay;
mod pages;
mod playback;
mod playlist_tools;
mod session;
#[cfg(windows)]
mod setup;
mod shell;
#[cfg(test)]
mod smoke;
mod stats;
mod tray;
mod ui_kit;
mod updater;
mod worker;

use model::*;
use rust_glass::{input::Key, prelude::*};
use spotirs_core::{
    actions, canvas,
    catalog::*,
    discord, local_files, login, lyrics,
    podcast::{self, ShowPage},
    user_data::{self, Preferences},
    ApiClient, AudioCache, AuthSession, Pathfinder, SpClient, SpotifyError,
};
use spotirs_player::{Player, PlayerCommand, PlayerState, RepeatMode, EQ_BANDS, EQ_MAX_DB};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use ui_kit::*;
use worker::{Event, Jobs};

enum Auth {
    Checking,
    Start(&'static str),
    Waiting {
        code: String,
        url: String,
        base: String,
        end: Instant,
    },
    Ready(AuthSession),
    Approved(login::StoredSession),
}
struct Spotirs {
    window: Option<Arc<Window>>,
    auth: Auth,
    rx: mpsc::Receiver<Auth>,
    task: Option<tokio::task::JoinHandle<()>>,
    desk: Option<Desk>,
    glow: Option<ImageId>,
    login_since: Option<f64>,
    saved_accounts: Vec<login::SavedAccount>,
    last_icon: u8,
}
fn signed_out() -> PathBuf {
    user_data::data_dir().join("signed-out")
}
impl Spotirs {
    fn pump_tray(&mut self, mut ctx: Option<&mut Context>) {
        #[cfg(target_os = "android")]
        while let Some(cmd) = android_bridge::next_media_command() {
            let Some(d) = self.desk.as_mut() else { continue };
            match cmd {
                android_bridge::MediaCommand::Play => {
                    if !d.audio.is_playing() {
                        d.toggle();
                    }
                }
                android_bridge::MediaCommand::Pause => {
                    if d.audio.is_playing() {
                        d.toggle();
                    }
                }
                android_bridge::MediaCommand::Toggle => d.toggle(),
                android_bridge::MediaCommand::Next => d.skip(1),
                android_bridge::MediaCommand::Previous => d.skip(-1),
                android_bridge::MediaCommand::Stop => {
                    if d.audio.is_playing() {
                        d.toggle();
                    }
                }
                android_bridge::MediaCommand::SeekTo(ms) => {
                    d.player.send(PlayerCommand::SeekMs(ms as u64));
                }
            }
        }
        while let Some(command) = tray::next() {
            let Some(d) = self.desk.as_mut() else { continue };
            match command {
                tray::Command::Toggle => d.toggle(),
                tray::Command::Next => d.skip(1),
                tray::Command::Previous => d.skip(-1),
                tray::Command::VolumeUp => d.nudge_volume(0.08),
                tray::Command::VolumeDown => d.nudge_volume(-0.08),
                tray::Command::ToggleMute => d.toggle_mute(),
                tray::Command::ToggleLike => {
                    if let Some(c) = ctx.as_deref_mut() {
                        d.toggle_current_like(c);
                    }
                }
            }
        }
        while let Some(cmd) = taskbar::next() {
            let Some(d) = self.desk.as_mut() else { continue };
            match cmd {
                taskbar::ThumbCommand::Previous => d.skip(-1),
                taskbar::ThumbCommand::Toggle => d.toggle(),
                taskbar::ThumbCommand::Next => d.skip(1),
            }
        }
        while let Some(action) = hotkeys::next() {
            if action == hotkeys::HotkeyAction::ShowHide {
                tray::toggle_visibility();
                continue;
            }
            let Some(d) = self.desk.as_mut() else { continue };
            match action {
                hotkeys::HotkeyAction::TogglePlay => d.toggle(),
                hotkeys::HotkeyAction::NextTrack => d.skip(1),
                hotkeys::HotkeyAction::PrevTrack => d.skip(-1),
                hotkeys::HotkeyAction::VolumeUp => d.nudge_volume(0.08),
                hotkeys::HotkeyAction::VolumeDown => d.nudge_volume(-0.08),
                hotkeys::HotkeyAction::ToggleMute => d.toggle_mute(),
                hotkeys::HotkeyAction::ToggleLike => {
                    if let Some(c) = ctx.as_deref_mut() {
                        d.toggle_current_like(c);
                    }
                }
                hotkeys::HotkeyAction::ShowHide => {}
            }
        }
    }
    fn shutdown(&mut self) {
        if let Some(d) = self.desk.as_mut() {
            d.save();
            d.stats.save();
            d.obs.stop();
            d.room.leave();
            d.connect.close();
            d.player.stop();
            if let Some(r) = &d.presence {
                r.clear()
            }
        }
        hotkeys::shutdown();
        taskbar::shutdown();
        tray::shutdown();
    }
    fn connect(&mut self, device: bool) {
        if let Some(t) = self.task.take() {
            t.abort()
        }
        let (tx, rx) = mpsc::channel();
        self.rx = rx;
        self.auth = Auth::Checking;
        self.task = Some(tokio::spawn(async move {
            let event = if !device {
                match AuthSession::from_default().await {
                    Ok(s) => Auth::Ready(s),
                    Err(_) => {
                        if spotirs_core::offline::has_any_downloads() {
                            if let Some(s) = AuthSession::offline_fallback() {
                                Auth::Ready(s)
                            } else {
                                Auth::Start("Connect your Spotify account to get started.")
                            }
                        } else {
                            Auth::Start("Connect your Spotify account to get started.")
                        }
                    }
                }
            } else {
                Self::pair(&tx).await
            };
            let _ = tx.send(event);
        }));
    }
    async fn pair(tx: &mpsc::Sender<Auth>) -> Auth {
        let Ok(d) = login::start_device_login(login::DEFAULT_SCOPES).await else {
            return Auth::Start("Couldn’t request a code. Try again.");
        };
        let end = Instant::now() + Duration::from_secs(d.expires_in.min(3600));
        let _ = tx.send(Auth::Waiting {
            code: d.user_code,
            url: if d.verification_uri_complete.is_empty() {
                d.verification_uri.clone()
            } else {
                d.verification_uri_complete
            },
            base: d.verification_uri,
            end,
        });
        loop {
            tokio::time::sleep(Duration::from_secs(d.interval.clamp(1, 60))).await;
            if Instant::now() >= end {
                break;
            }
            match login::poll_device_token(&d.device_code).await {
                Ok(login::DevicePoll::Pending) => (),
                Ok(login::DevicePoll::Denied) => {
                    return Auth::Start("Request declined. You can try again.")
                }
                Ok(login::DevicePoll::Expired) => break,
                Ok(login::DevicePoll::Approved(mut session)) => {
                    session.username = login::fetch_current_username(&session.access_token).await;
                    return Auth::Approved(session);
                }
                Err(_) => return Auth::Start("Couldn’t verify this code. Check your connection."),
            }
        }
        Auth::Start("Your code expired. Request a new one.")
    }
    fn login_screen(&mut self, ctx: &mut Context) {
        use updater::{update_primary, update_secondary};
        let t = if ctx.theme.reduce_motion {
            1.
        } else {
            stage::phase(ctx.time, *self.login_since.get_or_insert(ctx.time), 0.36)
        };
        if t < 1. {
            ctx.request_repaint();
        }
        welcome_panel("sign", ctx.screen, t, 0.).show(ctx, |ui| {
            let a = ui.available();
            let w = a.width();
            let sec_w = if w < 380. { 104. } else { 130. };
            let gap = 12.;
            let primary = sub(a, sec_w + gap, 306., (w - sec_w - gap).max(120.), 58.);
            let secondary = sub(a, 0., 306., sec_w, 58.);
            match &self.auth {
                Auth::Waiting {
                    code,
                    url,
                    base,
                    end,
                } => {
                    welcome_header(
                        ui,
                        "Connect Spotify",
                        "Enter this code on the Spotify pairing page.",
                        t,
                        false,
                    );
                    let code_pad = if w < 380. { 16. } else { 80. };
                    let code_box = sub(a, code_pad, 147., (w - code_pad * 2.).max(140.), 68.);
                    surface(ui, code_box, 21., 0.25);
                    center(ui, code_box.shrink(8.), code, 36., Weight::Bold, ACCENT);
                    center(
                        ui,
                        sub(a, 0., 222., w, 26.),
                        base,
                        14.,
                        Weight::Medium,
                        WHITE,
                    );
                    if update_primary(ui, primary, "Open in browser", false, 0., false)
                        && url.starts_with("https://")
                    {
                        ui.ctx
                            .host_commands
                            .push(rust_glass::context::HostCommand::OpenUrl(url.clone()))
                    }
                    let secs = end.saturating_duration_since(Instant::now()).as_secs();
                    center(
                        ui,
                        sub(a, 0., 249., w, 28.),
                        &format!("Waiting for approval  ·  {}:{:02}", secs / 60, secs % 60),
                        14.,
                        Weight::Medium,
                        MUTED,
                    );
                    ui.ctx.request_repaint_after(Duration::from_millis(250));
                    if update_secondary(ui, secondary, "Cancel")
                        || ui.ctx.input.take_key(Key::Escape)
                    {
                        if let Some(task) = self.task.take() {
                            task.abort()
                        }
                        self.rx = mpsc::channel().1;
                        self.saved_accounts = login::list_accounts();
                        self.auth = Auth::Start("Sign in when you’re ready.");
                    }
                }
                Auth::Start(msg) => {
                    welcome_header(ui, i18n::tr("Welcome to Spotirs"), msg, t, false);
                    let retry = !signed_out().exists();
                    center(
                        ui,
                        sub(a, 0., 178., w, 32.),
                        "Sign in through your browser",
                        18.,
                        Weight::Semibold,
                        WHITE,
                    );
                    center(
                        ui,
                        sub(a, 0., 213., w, 28.),
                        "Use a one-time code to link this device to Spotify.",
                        14.,
                        Weight::Regular,
                        MUTED,
                    );
                    let slot = if retry {
                        primary
                    } else {
                        sub(a, 0., 306., w, 58.)
                    };
                    if update_primary(
                        ui,
                        slot,
                        i18n::tr("Sign in with Spotify"),
                        false,
                        0.,
                        false,
                    ) {
                        self.connect(true)
                    } else if retry && update_secondary(ui, secondary, "Retry") {
                        self.connect(false)
                    }
                    let mut pick_acc: Option<String> = None;
                    if !self.saved_accounts.is_empty() {
                        let shown = self.saved_accounts.len().min(3);
                        let gap = 8.;
                        let pw = (w - gap * (shown as f32 - 1.)) / shown as f32;
                        for (idx, acc) in self.saved_accounts.iter().take(shown).enumerate() {
                            let label = if acc.display_name.trim().is_empty() {
                                &acc.username
                            } else {
                                &acc.display_name
                            };
                            let b = sub(a, idx as f32 * (pw + gap), 260., pw, 34.);
                            if pill(ui, ("login-saved-acc", &acc.id), b, label, Some(Icon::User), false)
                            {
                                pick_acc = Some(acc.id.clone());
                            }
                        }
                    }
                    if let Some(acc_id) = pick_acc {
                        if login::switch_account(&acc_id).is_ok() {
                            let _ = std::fs::remove_file(signed_out());
                            self.connect(false);
                        }
                    }
                }
                _ => {
                    welcome_header(ui, "Spotirs", "Connecting to Spotify…", t, true);
                    ui.in_rect("busy", sub(a, w * 0.5 - 14., 210., 28., 28.), |ui| {
                        ui.spinner();
                    });
                    ui.ctx.request_repaint_after(Duration::from_millis(100));
                }
            }
        });
    }
}
impl App for Spotirs {
    fn decorations(&self) -> bool {
        // Windows uses the custom traffic-light title strip; other desktops
        // get their native window decorations for moving/closing the window.
        !cfg!(windows)
    }
    fn minimized_interval(&self) -> Option<Duration> {
        Some(Duration::from_millis(400))
    }
    fn minimized_update(&mut self) {
        self.pump_tray(None);
        if let Some(d) = &mut self.desk {
            let a = d.player.snapshot();
            if let Some(media) = &mut d.media {
                d.v.media_error = media.sync(&a).is_err();
            }
            if d.v.connect_remote.is_empty() {
                d.audio = a;
            }
            d.sleep_poll(None);
            d.sync_discord();
            d.sync_obs();
            d.sync_room(None);
            d.sync_tray();
        }
    }
    fn frame_limit(&self) -> Option<Duration> {
        let Some(d) = self.desk.as_ref() else {
            return Some(Duration::from_micros(16666));
        };
        if d.extra.eco || (d.extra.game_mode_auto && d.v.game_mode_active) {
            return Some(Duration::from_micros(33333));
        }
        match d.extra.fps_mode {
            0 => Some(Duration::from_micros(33333)),  // 30 FPS
            1 => Some(Duration::from_micros(16666)),  // 60 FPS
            2 => Some(Duration::from_micros(6944)),   // 144 FPS
            _ => None,                                 // Unlimited
        }
    }
    fn host_window(&mut self, w: Arc<Window>) {
        chrome::native_frame(&w, true);
        tray::init(&w);
        hotkeys::init(&w);
        taskbar::init(&w);
        let saved_icon = self
            .desk
            .as_ref()
            .map(|d| d.extra.app_icon)
            .unwrap_or_else(app_icon::load_saved_index);
        if saved_icon != 0 {
            app_icon::apply_runtime(Some(&w), saved_icon);
        }
        if let Some(d) = self.desk.as_mut() {
            d.v.hotkey_errors = hotkeys::apply(d.extra.global_hotkeys_enabled, &d.extra.global_hotkeys);
        }
        self.window = Some(w)
    }

    fn setup(&mut self, ctx: &mut Context) {
        i18n::resolve_and_apply("auto", "");
        ctx.theme.dark = true;
        ctx.theme.accent = ACCENT;
        ctx.theme.focus_ring = false;
        ctx.theme.body_size = 15.;
        ctx.theme.glass_tint = 0.22;
        ctx.theme.thick.blur = 32.;
        ctx.theme.regular.blur = 24.;
        ctx.quality = Quality::Reduced;
        self.glow = Some(glow(ctx));
        self.saved_accounts = login::list_accounts();
        if !signed_out().exists() {
            self.connect(false)
        }
    }
    fn update(&mut self, ctx: &mut Context, _info: &FrameInfo) {
        self.pump_tray(Some(ctx));
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Auth::Ready(s) => {
                    self.desk = Some(Desk::new(s));
                    self.login_since = None;
                    self.auth = Auth::Checking;
                }
                Auth::Approved(s) => {
                    if login::save_stored_session(&s).is_ok() {
                        let _ = std::fs::remove_file(signed_out());
                        self.connect(false);
                    } else {
                        self.auth = Auth::Start("Can’t save the session. Check disk permissions.")
                    }
                }
                e => self.auth = e,
            }
        }
        if let Some(d) = self.desk.as_mut() {
            let cover_color = d
                .audio
                .now_playing
                .as_ref()
                .and_then(|t| t.color.or_else(|| d.art.color(&t.art)));
            theme::sync(&d.extra, &d.v.market, cover_color, ctx);
            d.tick(ctx);
            if d.extra.app_icon != self.last_icon {
                self.last_icon = d.extra.app_icon;
                app_icon::apply_runtime(self.window.as_deref(), self.last_icon);
            }
            d.shell(ctx, self.glow.unwrap());
            d.windows(self.window.as_deref());
            if let Some(target_id) = d.v.switch_account.take() {
                if login::switch_account(&target_id).is_ok() {
                    let _ = std::fs::remove_file(signed_out());
                    d.obs.stop();
                    d.shutdown(ctx);
                    self.desk = None;
                    self.saved_accounts = login::list_accounts();
                    self.connect(false);
                } else {
                    ctx.toast(Some(Icon::Warning), "Couldn't switch account.");
                }
            } else if d.v.add_account {
                d.v.add_account = false;
                d.obs.stop();
                d.shutdown(ctx);
                self.desk = None;
                self.saved_accounts = login::list_accounts();
                self.connect(true);
            } else if d.v.logout {
                if std::fs::write(signed_out(), b"").is_ok() && login::logout().is_ok() {
                    d.obs.stop();
                    d.shutdown(ctx);
                    self.desk = None;
                    self.saved_accounts = login::list_accounts();
                    self.auth = Auth::Start("Sign in to listen on this device.");
                } else {
                    d.v.logout = false;
                    let _ = std::fs::remove_file(signed_out());
                    ctx.toast(Some(Icon::Warning), "Couldn’t sign out. Try again.")
                }
            }
        } else {
            background(ctx, self.glow.unwrap(), 0x2ee89b);
            self.login_screen(ctx)
        }
        if let Some(w) = &self.window {
            chrome::controls(ctx, w)
        }
    }
    fn file_dropped(&mut self, _: &mut Context, p: &std::path::Path) {
        if let Some(d) = self.desk.as_mut() {
            if p.is_dir() {
                d.add_folder(p.to_string_lossy().into_owned());
                d.go(Route::Files)
            }
        }
    }
    fn close_requested(&mut self, ctx: &mut Context) -> bool {
        let hide = self
            .desk
            .as_ref()
            .map(|d| d.extra.close_to_tray)
            .unwrap_or(true);
        if hide && tray::enabled() && !tray::exiting() {
            ctx.hide_window();
            return false;
        }
        self.shutdown();
        true
    }
}
#[cfg(not(target_os = "android"))]
fn main() -> Result<(), String> {
    #[cfg(windows)]
    if let Some(result) = setup::startup() {
        return result;
    }
    let handoff = std::env::args_os()
        .skip(1)
        .any(|arg| arg.to_str() == Some("--replace-instance"));
    let instance = match instance::acquire(handoff) {
        instance::Start::First(guard) => guard,
        instance::Start::Existing => return Ok(()),
    };
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let _enter = rt.enter();
    let app = Spotirs {
        window: None,
        auth: Auth::Start("Sign in to listen on this device."),
        rx: mpsc::channel().1,
        task: None,
        desk: None,
        glow: None,
        login_since: None,
        saved_accounts: Vec::new(),
        last_icon: app_icon::load_saved_index(),
    };
    let saved_icon = app_icon::load_saved_index();
    let result = run(
        Options {
            title: app_icon::window_title(saved_icon).into(),
            icon: Some(app_icon::startup_window_icon(saved_icon)),
            size: (1340., 844.),
            min_size: (760., 540.),
            ..Default::default()
        },
        app,
    );
    drop(instance);
    result
}

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(android_app: rust_glass::winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("Spotirs"),
    );
    android_bridge::init(&android_app);
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            log::error!("tokio runtime init failed: {e}");
            return;
        }
    };
    let _enter = rt.enter();
    let app = Spotirs {
        window: None,
        auth: Auth::Start("Sign in to listen on this device."),
        rx: mpsc::channel().1,
        task: None,
        desk: None,
        glow: None,
        login_since: None,
        saved_accounts: Vec::new(),
        last_icon: app_icon::load_saved_index(),
    };
    let saved_icon = app_icon::load_saved_index();
    let options = Options {
        title: app_icon::window_title(saved_icon).into(),
        icon: None,
        size: (1340., 844.),
        min_size: (320., 480.),
        ..Default::default()
    };
    if let Err(e) = rust_glass::run_android(options, app, android_app) {
        log::error!("Spotirs android exit error: {e}");
    }
    android_bridge::stop_media_service();
}

struct Desk {
    #[cfg(windows)]
    setup_child: Option<std::process::Child>,
    dj: dj::PanelState,
    dj_access: Option<bool>,
    connect: connect::Receiver,
    media: Option<media::Media>,
    jobs: Jobs,
    rx: mpsc::Receiver<Event>,
    player: Player,
    audio: Arc<PlayerState>,
    local: Arc<PlayerState>,
    prefs: Preferences,
    extra: Extras,
    presence: Option<discord::DiscordPresence>,
    route: Route,
    pages: Pages,
    loading: HashMap<Route, u64>,
    errors: HashMap<Route, &'static str>,
    serial: u64,
    likes: HashSet<String>,
    pending: Option<changes::Undo>,
    art: Art,
    movie: playback::Movie,
    updater: updater::Updater,
    news: Option<updater::News>,
    stats: stats::StatsTracker,
    obs: obs_overlay::ObsServer,
    room: listen_together::ListenTogether,
    v: View,
}
