//! Network and blocking work live outside the render loop. Each signed-in
//! session owns a separate channel, so a late reply cannot reach a new account.
use super::*;
use native::decode_canvas;

pub enum Event {
    Outputs(Vec<(String, String)>),
    Account(String, String),
    Saved(String, u64, bool),
    Page(Route, u64, Result<Arc<Page>, &'static str>),
    Art(String, Option<(u32, u32, Vec<u8>, u32, Vec<u8>)>),
    Canvas(String, u64, Result<Option<canvas::CanvasInfo>, ()>),
    Movie(String, u64, Vec<Arc<Vec<u8>>>),
    History(Option<Vec<RecentItem>>),
    Changed(Result<Option<String>, &'static str>),
    Picked(Option<String>),
    Scanned(bool),
    Cache(Option<u64>),
    ArtistYear(String, Option<u32>),
    DjAccess(Option<bool>),
    Radio(String, String, Result<Vec<Track>, &'static str>),
    LibraryFolder(String, u64, Result<Vec<LibraryItem>, &'static str>),
    Credits(String, Result<TrackCredits, &'static str>),
    ConnectTracks(Vec<String>, Vec<Track>),
    DownloadProgress {
        key: String,
        done: usize,
        total: usize,
    },
    DownloadDone {
        key: String,
        ok: usize,
        failed: usize,
    },
    PlaylistTracks {
        uri: String,
        title: String,
        tracks: Vec<String>,
    },
    PickedBackup(Option<PathBuf>),
    PlaylistToolsDone {
        reload_uri: Option<String>,
        open_uri: Option<String>,
        ok: bool,
        message: String,
    },
    LyricsTranslated(
        String,
        String,
        Result<crate::lyrics_translate::TranslatedLyrics, String>,
    ),
}
#[derive(Clone)]
pub struct Jobs {
    pub api: ApiClient,
    pub user: String,
    pub tx: mpsc::Sender<Event>,
    pub limit: Arc<tokio::sync::Semaphore>,
    pub tracks: Arc<std::sync::Mutex<HashMap<String, Track>>>,
}
impl Jobs {
    pub fn send(&self, event: Event) {
        let _ = self.tx.send(event);
    }
    pub fn dj_access(&self) {
        let j = self.clone();
        tokio::spawn(async move {
            let available = spotirs_core::dj::available(&j.api).await;
            j.send(Event::DjAccess(available))
        });
    }
    pub fn artist_year(&self, uri: String, total: u64) {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let year = spotirs_core::catalog::load_artist_first_year(&pf, &uri, total).await;
            j.send(Event::ArtistYear(uri, year));
        });
    }
    pub fn load(&self, r: Route, id: u64) {
        let j = self.clone();
        if r == Route::Profile {
            let profile = self.clone();
            tokio::spawn(async move {
                if let Ok((plan, market)) = actions::account_summary(&profile.api).await {
                    profile.send(Event::Account(plan, market))
                }
            });
        }
        tokio::spawn(async move {
            let data = tokio::time::timeout(Duration::from_secs(40), j.fetch(&r))
                .await
                .map_err(|_| "Request timed out. Try again.")
                .and_then(|x| x.map(Arc::new).map_err(|e| friendly(&e.to_string())));
            j.send(Event::Page(r, id, data));
        });
    }
    pub(crate) async fn fetch(&self, r: &Route) -> Result<Page, SpotifyError> {
        let api = &self.api;
        let pf = Pathfinder::new(api.clone());
        let sp = SpClient::new(api.clone());
        let user = (!self.user.is_empty()).then_some(self.user.as_str());
        Ok(match r {
            Route::Home(f) => Page::Home(load_home(&pf, f).await?),
            Route::Search(q) if q.is_empty() => Page::Browse(load_browse(&pf).await?),
            Route::Search(q) => {
                let (s, shows) = load_search_with_shows(&pf, q).await?;
                Page::Search(s, shows)
            }
            Route::Podcasts => {
                let (lib_res, home_res, search_res) = tokio::join!(
                    load_library_v3(&pf, user),
                    load_home(&pf, "podcasts-chip"),
                    load_search_with_shows(&pf, "podcast"),
                );
                let mut hub = PodcastsHub::default();
                if let Ok(lib) = lib_res {
                    for item in lib.items {
                        match item.kind {
                            LibraryKind::Show | LibraryKind::YourEpisodes => {
                                hub.followed.push(item)
                            }
                            LibraryKind::Audiobook => hub.audiobooks.push(item),
                            _ => {}
                        }
                    }
                }
                if let Ok(home) = home_res {
                    if !home.sections.is_empty() {
                        hub.home = Some(home);
                    }
                }
                if let Ok((s, _)) = search_res {
                    hub.discover_shows = s.podcasts;
                    hub.discover_episodes = s.episodes;
                }
                Page::Podcasts(hub)
            }
            Route::Library(f) => Page::Library(if f.is_empty() {
                load_library_v3(&pf, user).await?
            } else {
                load_library_folder(&pf, user, Some(f)).await?
            }),
            Route::Item(u, offset) => match u.split(':').nth(1) {
                Some("album") => Page::Album(load_album(&pf, u).await?),
                Some("artist") => Page::Artist(load_artist(&pf, u).await?),
                Some("show") => {
                    let p = podcast::load_show(&pf, u, *offset, 40).await?;
                    let tracks = p.episodes.iter().map(|e| e.as_track()).collect();
                    Page::Show(p, tracks)
                }
                Some("episode") => Page::Episode(podcast::load_episode(&pf, u).await?),
                Some("track") => Page::Track(load_track(&pf, u).await?),
                Some("collection") if u == LIKED => {
                    match load_liked_songs_for(&sp, api, user).await {
                        Ok(list) => Page::List(list),
                        Err(err) => offline_collection_page(u).ok_or(err)?,
                    }
                }
                _ => match load_playlist_for(&sp, api, u, user).await {
                    Ok(list) => Page::List(list),
                    Err(err) => offline_collection_page(u).ok_or(err)?,
                },
            },
            Route::User(u) => {
                let target_user = u.strip_prefix("spotify:user:").unwrap_or(u);
                let is_self = !self.user.is_empty() && target_user.eq_ignore_ascii_case(&self.user);
                let (profile_res, follow_res) = tokio::join!(
                    load_user_profile(&sp, u),
                    actions::is_following_users(api, std::slice::from_ref(u))
                );
                let mut profile = match profile_res {
                    Ok(p) => p,
                    Err(err) if is_self => {
                        let me = actions::load_profile(api).await.map_err(|_| err)?;
                        UserProfileView {
                            uri: if me.uri.is_empty() {
                                format!("spotify:user:{}", me.username)
                            } else {
                                me.uri
                            },
                            username: me.username,
                            display_name: me.display_name,
                            image: me.avatar,
                            color: me.avatar_color,
                            is_current_user: true,
                            ..Default::default()
                        }
                    }
                    Err(err) => return Err(err),
                };
                if is_self {
                    profile.is_current_user = true;
                    if profile.display_name.is_empty() || profile.image.sources.is_empty() {
                        if let Ok(me) = actions::load_profile(api).await {
                            if profile.display_name.is_empty() {
                                profile.display_name = me.display_name;
                            }
                            if profile.image.sources.is_empty() {
                                profile.image = me.avatar;
                            }
                            if profile.color.is_none() {
                                profile.color = me.avatar_color;
                            }
                        }
                    }
                    if profile.public_playlists.is_empty() {
                        if let Ok(lib) = load_library_v3(&pf, user).await {
                            let owned: Vec<Card> = lib
                                .items
                                .into_iter()
                                .filter(|it| it.kind == LibraryKind::Playlist)
                                .map(|it| Card {
                                    uri: it.uri,
                                    kind: EntityKind::Playlist,
                                    title: it.name,
                                    subtitle: it.subtitle,
                                    art: it.art,
                                    color: None,
                                    round: false,
                                    track: None,
                                })
                                .collect();
                            if !owned.is_empty() {
                                profile.total_public_playlists =
                                    profile.total_public_playlists.max(owned.len() as u64);
                                profile.public_playlists = owned;
                            }
                        }
                    }
                } else if let Ok(f) = follow_res {
                    if let Some((_, on)) = f.first() {
                        profile.is_following = *on;
                    }
                }
                Page::User(profile)
            }
            Route::Recents(n) => Page::Recent(load_recents(&pf, *n, 50).await?),
            Route::Downloads => Page::Downloads(
                tokio::task::spawn_blocking(spotirs_core::offline::load_index)
                    .await
                    .unwrap_or_default(),
            ),
            Route::Profile | Route::Settings | Route::Stats => {
                Page::Profile(actions::load_profile(api).await?)
            }
            Route::Files => Page::Files(
                tokio::task::spawn_blocking(local_files::all_tracks)
                    .await
                    .unwrap_or_default(),
            ),
            Route::Lyrics(u) => Page::Lyrics(crate::lyrics_fallback::load_with_fallback(api, u).await?),
        })
    }
    pub fn image(&self, url: String, avatar: bool) {
        let j = self.clone();
        tokio::spawn(async move {
            // The profile photo has its own slot, even while Home is fetching covers.
            let _slot = if avatar {
                None
            } else {
                let Ok(slot) = j.limit.acquire().await else {
                    return;
                };
                Some(slot)
            };
            let data = tokio::time::timeout(
                Duration::from_secs(14),
                j.api
                    .get_public_bytes(&url, &[("User-Agent", "Spotify/1.3.14.3042")]),
            )
            .await
            .ok()
            .and_then(Result::ok);
            let img = tokio::task::spawn_blocking(move || {
                let data = data?;
                let img = image::load_from_memory(&data).ok()?;
                drop(data);
                let avg = img.thumbnail_exact(1, 1).to_rgb8().get_pixel(0, 0).0;
                let mut backdrop = img.thumbnail_exact(80, 80).blur(3.2).to_rgba8().into_raw();
                // Lift dark covers and preserve the original hue under the contrast scrim.
                for px in backdrop.chunks_exact_mut(4) {
                    let l = (px[0] as f32 + px[1] as f32 + px[2] as f32) / 3.;
                    for c in &mut px[..3] {
                        *c = (l * 1.12 + (*c as f32 - l) * 1.62).clamp(0., 255.) as u8
                    }
                }
                let (w, h, rgba) = if img.width().max(img.height()) > 600 {
                    let thumb = img.thumbnail(600, 600);
                    drop(img);
                    (thumb.width(), thumb.height(), thumb.into_rgba8().into_raw())
                } else {
                    (img.width(), img.height(), img.into_rgba8().into_raw())
                };
                Some((
                    w,
                    h,
                    rgba,
                    u32::from_be_bytes([0, avg[0], avg[1], avg[2]]),
                    backdrop,
                ))
            })
            .await
            .ok()
            .flatten();
            j.send(Event::Art(url, img));
        });
    }
    pub fn outputs(&self) {
        let j = self.clone();
        tokio::task::spawn_blocking(move || j.send(Event::Outputs(Player::outputs())));
    }
    pub fn scan(&self, dirs: Vec<String>) {
        let j = self.clone();
        tokio::task::spawn_blocking(move || {
            let paths: Vec<_> = dirs.into_iter().map(PathBuf::from).collect();
            j.send(Event::Scanned(
                local_files::scan_and_register(&paths).is_ok(),
            ));
        });
    }
    pub fn pick_folder(&self) {
        let j = self.clone();
        tokio::task::spawn_blocking(move || j.send(Event::Picked(native::pick_folder())));
    }
    pub fn cache(&self, clear: bool) {
        let j = self.clone();
        tokio::task::spawn_blocking(move || {
            let cache = AudioCache::default_dir();
            let res = (|| -> std::io::Result<u64> {
                let mut bytes = 0;
                if cache.dir().is_dir() {
                    for entry in std::fs::read_dir(cache.dir())? {
                        let entry = entry?;
                        let p = entry.path();
                        if !entry.file_type()?.is_file()
                            || p.extension().and_then(|x| x.to_str()) != Some("ogg")
                            || !p.with_extension("fmt").is_file()
                        {
                            continue;
                        }
                        if clear {
                            std::fs::remove_file(&p)?;
                            std::fs::remove_file(p.with_extension("fmt"))?
                        } else {
                            bytes += entry.metadata()?.len()
                        }
                    }
                }
                Ok(bytes)
            })();
            j.send(Event::Cache(res.ok()))
        });
    }
    pub fn history(&self) {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let searches = load_recent_searches(&pf).await.ok();
            j.send(Event::History(searches));
        });
    }
    pub fn remove_recent_searches(&self, uris: Vec<String>) {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let _ = remove_recent_searches(&pf, &uris).await;
        });
    }
    pub fn save_recent_search(&self, uri: String) {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let _ = save_recent_searches(&pf, &[uri]).await;
        });
    }
    pub fn radio(&self, label: String, context: String, seed: String) {
        let j = self.clone();
        tokio::spawn(async move {
            let sp = SpClient::new(j.api.clone());
            let pf = Pathfinder::new(j.api.clone());
            let mut seed = seed;
            if seed.is_empty() && context.starts_with("spotify:artist:") {
                if let Ok(artist) = load_artist(&pf, &context).await {
                    seed = artist
                        .top_tracks
                        .first()
                        .map(|t| t.uri.clone())
                        .unwrap_or_default();
                }
            }
            if seed.is_empty() {
                seed = context.clone();
            }
            let result = load_autoplay(&sp, &j.api, &context, &seed)
                .await
                .map_err(|_| "Couldn't start radio. Try again.");
            j.send(Event::Radio(label, context, result));
        });
    }
    pub fn library_folder(&self, folder: String, request: u64) {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let user = (!j.user.is_empty()).then_some(j.user.as_str());
            let result = load_library_folder(&pf, user, Some(&folder))
                .await
                .map(|library| library.items)
                .map_err(|_| "Couldn't load this folder.");
            j.send(Event::LibraryFolder(folder, request, result));
        });
    }
    pub fn credits(&self, uri: String) {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let result = load_track_credits(&pf, &uri)
                .await
                .map_err(|_| "Couldn't load credits.");
            j.send(Event::Credits(uri, result));
        });
    }
    pub fn connect_tracks(&self, uris: Vec<String>) {
        let j = self.clone();
        tokio::spawn(async move {
            let mut out = Vec::new();
            let tracks: Vec<String> = uris
                .iter()
                .filter(|u| u.starts_with("spotify:track:"))
                .cloned()
                .collect();
            if !tracks.is_empty() {
                out.extend(
                    load_tracks(&j.api, &tracks)
                        .await
                        .into_iter()
                        .filter(|t| t.playable && t.title != "Unavailable track"),
                );
            }
            let pf = Pathfinder::new(j.api.clone());
            for uri in uris.iter().filter(|u| u.starts_with("spotify:episode:")) {
                if let Ok(ep) = podcast::load_episode(&pf, uri).await {
                    out.push(ep.as_track());
                }
            }
            if let Ok(mut cache) = j.tracks.lock() {
                for track in &out {
                    cache.insert(track.uri.clone(), track.clone());
                }
            }
            j.send(Event::ConnectTracks(uris, out));
        });
    }
    pub fn canvas_meta(&self, u: String, token: u64) -> tokio::task::JoinHandle<()> {
        let j = self.clone();
        tokio::spawn(async move {
            let pf = Pathfinder::new(j.api.clone());
            let result = canvas::load_canvas(&pf, &u).await.map_err(|_| ());
            j.send(Event::Canvas(u, token, result));
        })
    }
    pub fn movie(
        &self,
        u: String,
        info: canvas::CanvasInfo,
        token: u64,
    ) -> tokio::task::JoinHandle<()> {
        let j = self.clone();
        tokio::spawn(async move {
            let frames = async {
                let bytes = canvas::download_canvas(&j.api, &info).await.ok()?;
                if bytes.len() > 24 * 1024 * 1024 {
                    return None;
                }
                tokio::task::spawn_blocking(move || decode_canvas(bytes))
                    .await
                    .ok()?
            }
            .await
            .unwrap_or_default();
            j.send(Event::Movie(u, token, frames));
        })
    }
    pub fn download_tracks(
        &self,
        key: String,
        collection: Option<spotirs_core::offline::OfflineCollection>,
        tracks: Vec<Track>,
    ) {
        let j = self.clone();
        tokio::spawn(async move {
            let sp = SpClient::new(j.api.clone());
            let total = tracks.len();
            let standalone = collection.is_none();
            let mut ok = 0usize;
            let mut failed = 0usize;
            for (idx, track) in tracks.iter().enumerate() {
                if spotirs_core::local_files::is_local_uri(&track.uri) || track.uri.is_empty() {
                    continue;
                }
                let res = if spotirs_core::offline::has_track(&track.uri) {
                    if let Some((fmt, mut file)) = spotirs_core::offline::open_audio(&track.uri) {
                        use std::io::Read;
                        let mut data = Vec::new();
                        if file.read_to_end(&mut data).is_ok() {
                            spotirs_core::offline::save_track(track, fmt, &data, standalone).is_ok()
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                } else {
                    match sp.fetch_decrypted_ogg_cached(&track.uri, None).await {
                        Ok((fmt, bytes)) => {
                            spotirs_core::offline::save_track(track, fmt, &bytes, standalone).is_ok()
                        }
                        Err(_) => false,
                    }
                };
                if res {
                    ok += 1;
                } else {
                    failed += 1;
                }
                j.send(Event::DownloadProgress {
                    key: key.clone(),
                    done: idx + 1,
                    total,
                });
            }
            if let Some(col) = collection {
                if ok > 0 {
                    let _ = spotirs_core::offline::save_collection(col);
                }
            }
            j.send(Event::DownloadDone { key, ok, failed });
        });
    }
    pub fn index_playlists(&self, playlists: Vec<(String, String)>) {
        let j = self.clone();
        tokio::spawn(async move {
            let sp = SpClient::new(j.api.clone());
            let user = (!j.user.is_empty()).then_some(j.user.as_str());
            for (uri, fallback_title) in playlists {
                if let Ok(list) = load_playlist_for(&sp, &j.api, &uri, user).await {
                    let title = if list.title.is_empty() {
                        fallback_title
                    } else {
                        list.title
                    };
                    let tracks: Vec<String> = list.tracks.into_iter().map(|t| t.uri).collect();
                    j.send(Event::PlaylistTracks { uri, title, tracks });
                }
            }
        });
    }
    pub fn pick_backup_file(&self) {
        let j = self.clone();
        tokio::task::spawn_blocking(move || {
            j.send(Event::PickedBackup(
                native::pick_playlist_file().map(PathBuf::from),
            ))
        });
    }
    pub fn deduplicate_playlist(
        &self,
        playlist_uri: String,
        dupes: Vec<crate::playlist_tools::DuplicateRow>,
    ) {
        let j = self.clone();
        tokio::spawn(async move {
            let mut uids: Vec<String> = dupes.iter().filter_map(|d| d.uid.clone()).collect();
            if uids.is_empty() {
                // Reload playlist once to resolve row UIDs if missing
                let sp = SpClient::new(j.api.clone());
                let user = (!j.user.is_empty()).then_some(j.user.as_str());
                if let Ok(page) = load_playlist_for(&sp, &j.api, &playlist_uri, user).await {
                    uids = crate::playlist_tools::find_duplicates(&page.tracks, &page.uids)
                        .into_iter()
                        .filter_map(|d| d.uid)
                        .collect();
                }
            }
            if uids.is_empty() {
                j.send(Event::PlaylistToolsDone {
                    reload_uri: None,
                    open_uri: None,
                    ok: true,
                    message: "No removable duplicate entries found".into(),
                });
                return;
            }
            let mut removed = 0usize;
            for chunk in uids.chunks(100) {
                match actions::remove_from_playlist(&j.api, &playlist_uri, chunk).await {
                    Ok(()) => removed += chunk.len(),
                    Err(e) => {
                        j.send(Event::PlaylistToolsDone {
                            reload_uri: Some(playlist_uri),
                            open_uri: None,
                            ok: false,
                            message: format!("Removed {removed}, failed: {e}"),
                        });
                        return;
                    }
                }
            }
            j.send(Event::PlaylistToolsDone {
                reload_uri: Some(playlist_uri),
                open_uri: None,
                ok: true,
                message: format!("Removed {removed} duplicate tracks"),
            });
        });
    }
    pub fn import_playlist_backup(&self, path: PathBuf) {
        let j = self.clone();
        tokio::spawn(async move {
            let parsed = tokio::task::spawn_blocking(move || {
                crate::playlist_tools::parse_backup_file(&path)
            })
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
            let (name, uris) = match parsed {
                Ok(v) => v,
                Err(e) => {
                    j.send(Event::PlaylistToolsDone {
                        reload_uri: None,
                        open_uri: None,
                        ok: false,
                        message: e,
                    });
                    return;
                }
            };
            if uris.is_empty() {
                j.send(Event::PlaylistToolsDone {
                    reload_uri: None,
                    open_uri: None,
                    ok: false,
                    message: "Backup file contains no Spotify tracks".into(),
                });
                return;
            }
            let user = if !j.user.is_empty() {
                j.user.clone()
            } else {
                match actions::load_profile(&j.api).await {
                    Ok(p) => p.username,
                    Err(e) => {
                        j.send(Event::PlaylistToolsDone {
                            reload_uri: None,
                            open_uri: None,
                            ok: false,
                            message: format!("Account lookup failed: {e}"),
                        });
                        return;
                    }
                }
            };
            let created = match actions::create_playlist(
                &j.api,
                &user,
                &name,
                actions::RootlistPosition::Top,
            )
            .await
            {
                Ok(uri) => uri,
                Err(e) => {
                    j.send(Event::PlaylistToolsDone {
                        reload_uri: None,
                        open_uri: None,
                        ok: false,
                        message: format!("Couldn't create playlist: {e}"),
                    });
                    return;
                }
            };
            let mut added = 0usize;
            for chunk in uris.chunks(100) {
                match actions::add_to_playlist(
                    &j.api,
                    &created,
                    chunk,
                    actions::PlaylistPosition::Bottom,
                    None,
                )
                .await
                {
                    Ok(()) => added += chunk.len(),
                    Err(e) => {
                        j.send(Event::PlaylistToolsDone {
                            reload_uri: Some(created.clone()),
                            open_uri: Some(created),
                            ok: false,
                            message: format!("Restored {added}/{} tracks: {e}", uris.len()),
                        });
                        return;
                    }
                }
            }
            j.send(Event::PlaylistToolsDone {
                reload_uri: Some(created.clone()),
                open_uri: Some(created),
                ok: true,
                message: format!("Restored \"{name}\" ({added} tracks)"),
            });
        });
    }
    pub fn backup_all_playlists(&self, playlists: Vec<(String, String)>) {
        let j = self.clone();
        tokio::spawn(async move {
            let sp = SpClient::new(j.api.clone());
            let user = (!j.user.is_empty()).then_some(j.user.as_str());
            let mut saved = 0usize;
            for (uri, fallback) in playlists {
                if let Ok(list) = load_playlist_for(&sp, &j.api, &uri, user).await {
                    let title = if list.title.trim().is_empty() {
                        fallback
                    } else {
                        list.title
                    };
                    if crate::playlist_tools::export_playlist(
                        &title,
                        &list.uri,
                        &list.tracks,
                        crate::playlist_tools::ExportFormat::Json,
                    )
                    .is_ok()
                    {
                        saved += 1;
                    }
                }
            }
            j.send(Event::PlaylistToolsDone {
                reload_uri: None,
                open_uri: None,
                ok: saved > 0,
                message: if saved > 0 {
                    format!("Backed up {saved} playlists to backups folder")
                } else {
                    "No playlists available to back up".into()
                },
            });
        });
    }
    pub fn translate_lyrics(
        &self,
        track_uri: String,
        target_lang: String,
        originals: Vec<String>,
    ) {
        let j = self.clone();
        tokio::spawn(async move {
            let res = crate::lyrics_translate::translate_song_lyrics(
                track_uri.clone(),
                target_lang.clone(),
                originals,
            )
            .await;
            j.send(Event::LyricsTranslated(track_uri, target_lang, res));
        });
    }
}

fn offline_collection_page(uri: &str) -> Option<Page> {
    let idx = spotirs_core::offline::load_index();
    let col = idx.collections.get(uri)?;
    let tracks: Vec<Track> = col
        .track_uris
        .iter()
        .filter_map(|u| idx.tracks.get(u).cloned())
        .collect();
    let total_ms: u64 = tracks.iter().map(|t| t.duration_ms).sum();
    let total_tracks = tracks.len() as u64;
    Some(Page::List(PlaylistPage {
        uri: col.uri.clone(),
        title: col.title.clone(),
        description: String::new(),
        owner: col.subtitle.clone(),
        art: col.art.clone(),
        color: None,
        tracks,
        uids: Vec::new(),
        total_ms,
        total_tracks,
    }))
}

// Only short public Canvas clips. No audio, network protocols or persistent files.
// Native NV12 uploads reuse one GPU texture for the whole loop.
pub const VW: u32 = 288;
pub const VH: u32 = 512;
pub const FPS: f64 = 20.;
