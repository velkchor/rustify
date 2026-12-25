use super::*;
use menus::Menu;
use rust_glass::animation::Spring;
impl Desk {
    pub fn library_page(&mut self, ui: &mut Ui, l: &LibraryV3) {
        let route = self.route.clone();
        let folder = route.uri();
        let label = self
            .library()
            .iter()
            .find(|x| x.uri == folder)
            .map_or(i18n::tr("Your Library"), |x| x.name.as_str());
        let a = row(ui, 54.);
        text(
            ui,
            sub(a, 0., 0., a.width() - 150., 54.),
            label,
            33.,
            Weight::Bold,
            WHITE,
        );
        if pill(
            ui,
            "new",
            sub(a, a.width() - 122., 7., 122., 40.),
            i18n::tr("Create"),
            Some(Icon::Plus),
            true,
        ) {
            self.popup(ui.ctx, Menu::Create)
        }
        let lib_tabs = [
            i18n::tr("All"),
            i18n::tr("Playlists"),
            i18n::tr("Albums"),
            i18n::tr("Artists"),
            i18n::tr("Podcasts"),
            i18n::tr("Books"),
            i18n::tr("Folders"),
        ];
        if ui.available_width() < 560. {
            // Responsive 2-row pill grid on narrow phones so tab labels never overlap
            let gap = 6.;
            for chunk in [(0usize, 4usize), (4usize, 7usize)] {
                let count = chunk.1 - chunk.0;
                let r = row(ui, 36.);
                let pw = ((r.width() - gap * (count as f32 - 1.)) / count as f32).max(52.);
                for (col, idx) in (chunk.0..chunk.1).enumerate() {
                    let b = sub(r, col as f32 * (pw + gap), 2., pw, 32.);
                    if pill(ui, ("lib-tab", idx), b, lib_tabs[idx], None, self.v.filter == idx) {
                        self.v.filter = idx;
                    }
                }
            }
        } else {
            ui.add(
                Segmented::new(&mut self.v.filter, &lib_tabs)
                    .fit()
                    .width(ui.available_width().min(650.)),
            );
        }
        ui.space(4.);
        let filter = self.v.filter;
        let w = ui.available_width();
        let stride = 73.;
        let mut next_slot = 0usize;
        let mut max_h = 0f32;
        let mut rows: Vec<(usize, f32, f32, bool)> = Vec::new();
        for (i, item) in l.items.iter().enumerate() {
            use LibraryKind::*;
            let k = match item.kind {
                Playlist | LikedSongs => 1,
                Album => 2,
                Artist => 3,
                Show | YourEpisodes => 4,
                Audiobook => 5,
                Folder => 6,
                _ => 0,
            };
            let visible = filter == 0 || filter == k;
            let prev = self.v.lib_pos.get(&item.uri).copied();
            if !visible && prev.is_none() {
                continue;
            }
            let target_y = if visible {
                let y = next_slot as f32 * stride;
                next_slot += 1;
                self.v.lib_pos.insert(item.uri.clone(), y);
                y
            } else {
                prev.unwrap_or(0.)
            };
            let id = ui.make_id(("librow", &item.uri));
            if visible && prev.is_none() {
                ui.ctx.set(id.with("vis"), Spring::new(0.0));
            }
            let y = ui
                .ctx
                .animate(id.with("y"), target_y, Tuning::new(0.36, 0.9));
            let vis = ui
                .ctx
                .animate_bool(id.with("vis"), visible, Tuning::new(0.24, 1.0));
            if visible || vis > 0.01 {
                max_h = max_h.max(y.max(target_y) + 69.);
            }
            if vis > 0.01 || visible {
                rows.push((i, y, vis, visible));
            }
        }
        ui.spacing = 0.;
        let area = ui.allocate(vec2(w, max_h.max(if next_slot > 0 { 69. } else { 0. })));
        let base_alpha = ui.opacity;
        for &(i, y, vis, visible) in &rows {
            let item = &l.items[i];
            use LibraryKind::*;
            let (label, ic) = match item.kind {
                Playlist => (i18n::tr("Playlist"), Icon::Music),
                Album => (i18n::tr("Album"), Icon::Music),
                Artist => (i18n::tr("Artist"), Icon::User),
                Show => (i18n::tr("Podcast"), Icon::Mic),
                Audiobook => (i18n::tr("Audiobook"), Icon::Library),
                Folder => (i18n::tr("Folder"), Icon::Folder),
                LikedSongs => (i18n::tr("Collection"), Icon::Heart),
                YourEpisodes => (i18n::tr("Episodes"), Icon::Mic),
                _ => (i18n::tr("Saved"), Icon::Star),
            };
            let b = rect(area.left(), area.top() + y, w, 69.);
            if !b.intersects(&ui.clip) || vis <= 0.01 {
                continue;
            }
            ui.opacity = base_alpha * vis.clamp(0., 1.);
            let interactive = visible && vis > 0.04;
            let (clicked, secondary, h) = if interactive {
                let (r, h) = hit(ui, ("lib", &item.uri), b, &item.name);
                (r.clicked(), r.secondary_clicked, h)
            } else {
                (false, false, 0.)
            };
            if interactive {
                let menu = Menu::library_item(item);
                self.v.right_targets.push((b, menu));
            }
            ui.painter().fill(b, 14., Color::white(0.035 + h * 0.075));
            self.cover(
                ui,
                sub(b, 9., 8., 53., 53.),
                &item.art,
                item.kind == Artist,
                ic,
            );
            let row_text_w = if w < 520. { (w - 116.).max(80.) } else { (w - 232.).max(80.) };
            text(
                ui,
                sub(b, 74., 8., row_text_w, 27.),
                &item.name,
                16.,
                Weight::Semibold,
                WHITE,
            );
            let subtitle = if item.subtitle.is_empty() {
                label.into()
            } else {
                format!("{label}   ·   {}", i18n::tr_str(&item.subtitle))
            };
            text(
                ui,
                sub(b, 74., 35., row_text_w, 24.),
                &subtitle,
                14.,
                Weight::Regular,
                MUTED,
            );
            if item.pinned {
                ui.painter()
                    .icon(vec2(b.right() - 134., b.center().y), 18., Icon::Pin, theme::accent())
            }
            let u = match item.kind {
                LikedSongs => LIKED,
                YourEpisodes => "spotify:playlist:37i9dQZF1FgnTBfUlzkeKt",
                _ => &item.uri,
            };
            if item.kind != Folder {
                let pb = sub(b, w - 100., 16., 37., 37.);
                if interactive {
                    if play(ui, ("libplay", &item.uri), pb, self.playing(u), false) {
                        self.play_route(ui.ctx, Route::item(u))
                    }
                } else {
                    ui.painter().fill(pb, Corner::Capsule, Color::white(0.13));
                    ui.painter().icon(pb.center(), 18., Icon::Play, INK);
                }
            }
            if interactive {
                if secondary
                    || icon(
                        ui,
                        ("libmore", &item.uri),
                        sub(b, w - 53., 14., 41., 41.),
                        Icon::Ellipsis,
                        "Options",
                        false,
                    )
                {
                    self.popup(ui.ctx, Menu::library_item(item))
                }
                if clicked {
                    if item.kind == Folder {
                        self.go(Route::Library(u.into()))
                    } else {
                        self.open(ui.ctx, u)
                    }
                }
            } else {
                ui.painter().icon(
                    sub(b, w - 53., 14., 41., 41.).center(),
                    20.,
                    Icon::Ellipsis,
                    MUTED,
                );
            }
            ui.opacity = base_alpha;
        }
        let any_visible = next_slot > 0 || rows.iter().any(|(_, _, vis, _)| *vis > 0.01);
        if !any_visible {
            empty(
                ui,
                Icon::Library,
                "Nothing saved here yet",
                "Find something you like in Search.",
            )
        }
    }
    pub fn current(&self, u: &str) -> bool {
        self.audio.now_playing.as_ref().is_some_and(|t| t.uri == u)
    }
    pub fn playing(&self, u: &str) -> bool {
        self.audio.is_playing() && (self.current(u) || self.audio.is_context_active(u))
    }
    pub fn play_index(&mut self, name: &str, u: &str, ts: &[Track], idx: usize) {
        if ts.get(idx).is_some_and(|t| self.track_blocked(t)) {
            return;
        }
        if self.current(&ts[idx].uri)
            && self.audio.context_uri == u
            && self.audio.context_index == idx
        {
            self.toggle()
        } else {
            self.start(name, u, ts, idx)
        }
    }
    pub fn tracks(
        &mut self,
        ui: &mut Ui,
        name: &str,
        u: &str,
        ts: &[Track],
        editable: Option<&PlaylistPage>,
        limit: Option<usize>,
    ) {
        if ts.is_empty() {
            empty(
                ui,
                Icon::Music,
                "No tracks yet",
                "Open a song’s menu to add it to a playlist.",
            );
            return;
        }
        let w = ui.available_width();
        let album = w > 680.
            && !u.starts_with("spotify:album:")
            && ts
                .iter()
                .take(30)
                .any(|t| t.album.as_ref().is_some_and(|al| !al.name.is_empty()));
        let has_plays = ts.iter().any(|t| t.playcount.is_some());
        let plays = has_plays && if album { w >= 900. } else { w >= 700. };
        let title_w = if album {
            (w * 0.43 - 36.).max(120.)
        } else {
            w - 267. - if plays { 151. } else { 0. }
        };
        let head = row(ui, 28.);
        text(
            ui,
            sub(head, 14., 0., 20., 28.),
            "#",
            13.,
            Weight::Medium,
            FAINT,
        );
        text(
            ui,
            sub(head, 46., 0., 160., 28.),
            i18n::tr("Title"),
            13.,
            Weight::Medium,
            FAINT,
        );
        if album {
            text(
                ui,
                sub(head, title_w + 119., 0., 120., 28.),
                i18n::tr("Album"),
                13.,
                Weight::Medium,
                FAINT,
            )
        }
        if plays {
            center(
                ui,
                sub(head, w - 302., 0., 126., 28.),
                i18n::tr("Plays"),
                13.,
                Weight::Medium,
                FAINT,
            );
        }
        ui.painter().icon(
            vec2(head.right() - 84., head.center().y),
            16.,
            Icon::Clock,
            FAINT,
        );
        ui.painter().fill(
            rect(head.left(), head.bottom(), w, 1.),
            0.,
            Color::white(0.1),
        );
        let n = limit.unwrap_or(ts.len()).min(ts.len());
        let area = row(ui, 60. * n as f32);
        let first = ((ui.clip.top() - area.top()) / 60.).floor().max(0.) as usize;
        let last = (((ui.clip.bottom() - area.top()) / 60.).ceil().max(0.) as usize).min(n);
        for i in first..last {
            let t = &ts[i];
            let b = sub(area, 0., 60. * i as f32, w, 58.);
            let id = ui.make_id(("track", limit, i, &t.uri));
            let source = editable.and_then(|l| {
                l.uids
                    .get(i)
                    .filter(|x| !x.is_empty())
                    .map(|x| (u.to_owned(), x.clone()))
            });
            self.v
                .right_targets
                .push((b, Menu::track(t.clone(), source.clone())));
            let (r, _) = hit(ui, id, b, &t.title);
            let on = self.current(&t.uri);
            let inside = r.hovered
                || ui
                    .ctx
                    .input
                    .pointer
                    .is_some_and(|p| b.contains(p) && ui.clip.contains(p));
            let hover = ui
                .ctx
                .animate_bool(id.with("row-hover"), inside, Tuning::new(0.26, 1.0));
            let active = ui
                .ctx
                .animate_bool(id.with("row-active"), on, Tuning::new(0.34, 1.0));
            ui.painter().fill(
                b,
                13.,
                Color::white(0.075 * hover).lerp(ACCENT.fade(0.115), active),
            );
            let index = sub(b, 0., 0., 39., 58.);
            let vis = hover.max(active).clamp(0., 1.);
            if vis > 0.01 {
                ui.painter().icon(
                    index.center(),
                    18.,
                    if on && self.audio.is_playing() {
                        Icon::Pause
                    } else {
                        Icon::Play
                    },
                    ACCENT.fade(vis),
                );
            }
            if vis < 0.99 {
                center(
                    ui,
                    index,
                    &(i + 1).to_string(),
                    13.,
                    Weight::Regular,
                    FAINT.fade(1. - vis),
                );
            }
            self.cover(ui, sub(b, 44., 7., 44., 44.), &t.art, false, Icon::Music);
            text(
                ui,
                sub(b, 102., 4., title_w, 26.),
                &t.title,
                15.5,
                Weight::Semibold,
                WHITE.lerp(ACCENT, active),
            );
            let artists = sub(b, 102., 29., title_w, 22.);
            let mut artist_targets = Vec::new();
            let artist_hit = artist_links(
                ui,
                id.with("artists"),
                artists,
                &t.artists,
                &t.artist_names,
                13.5,
                Weight::Regular,
                MUTED,
                &mut artist_targets,
            );
            for (rect, artist) in artist_targets {
                self.v
                    .right_targets
                    .push((rect, Menu::artist(artist)));
            }
            let mut artist_menu = false;
            if let Some(hit) = artist_hit {
                if hit.secondary {
                    self.popup(ui.ctx, Menu::artist(hit.artist));
                    artist_menu = true;
                } else {
                    self.open(ui.ctx, &hit.artist.uri);
                }
            }
            if let Some(al) = t.album.as_ref().filter(|_| album) {
                let album_w = (w - title_w - 295. - if plays { 140. } else { 0. }).max(60.);
                let a = sub(b, title_w + 119., 0., album_w, 58.);
                let (link, h) = hit(ui, id.with("album"), a, &al.name);
                text(ui, a, &al.name, 14., Weight::Regular, MUTED.lerp(WHITE, h));
                if link.clicked() && !al.uri.is_empty() {
                    self.open(ui.ctx, &al.uri)
                }
            }
            if plays {
                if let Some(n) = t.playcount {
                    center(
                        ui,
                        sub(b, w - 302., 0., 126., 58.),
                        &format_count(n),
                        13.,
                        Weight::Regular,
                        MUTED,
                    );
                }
            }
            if !local_files::is_local_uri(&t.uri) {
                let dl = self.is_track_downloaded(&t.uri);
                let dl_busy = self.v.downloading.contains_key(&t.uri);
                if dl || dl_busy || inside {
                    let old_op = ui.opacity;
                    if !dl && !dl_busy {
                        ui.opacity = old_op * hover;
                    }
                    let dl_clicked = icon(
                        ui,
                        id.with("dl"),
                        sub(b, w - 202., 11., 34., 36.),
                        if dl { Icon::Check } else { Icon::Download },
                        if dl {
                            i18n::tr("Downloaded")
                        } else {
                            i18n::tr("Download")
                        },
                        dl || dl_busy,
                    );
                    ui.opacity = old_op;
                    if dl_clicked && !dl_busy {
                        if dl {
                            self.remove_downloaded_track(ui.ctx, &t.uri);
                        } else {
                            self.download_track(ui.ctx, t.clone());
                        }
                    }
                }
                if icon(
                    ui,
                    id.with("like"),
                    sub(b, w - 164., 11., 36., 36.),
                    Icon::Heart,
                    "Save",
                    self.saved(&t.uri),
                ) {
                    self.like(ui.ctx, t)
                }
            }
            center(
                ui,
                sub(b, w - 123., 0., 75., 58.),
                &format_ms(t.duration_ms),
                13.,
                Weight::Regular,
                MUTED,
            );
            let menu_open = matches!(
                &self.v.menu,
                Some(menus::Menu::Song(song, _)) if song.uri == t.uri
            );
            let dots_vis = ui
                .ctx
                .animate_bool(id.with("dots-vis"), inside || menu_open, Tuning::new(0.22, 1.0))
                .clamp(0., 1.);
            let old_opacity = ui.opacity;
            ui.opacity = old_opacity * dots_vis;
            let dots_clicked = icon(
                ui,
                id.with("dots"),
                sub(b, w - 42., 11., 36., 36.),
                Icon::Ellipsis,
                "Song options",
                false,
            );
            ui.opacity = old_opacity;
            if dots_clicked || (r.secondary_clicked && !artist_menu) {
                self.popup(ui.ctx, Menu::track(t.clone(), source))
            }
            if r.clicked() {
                if let Route::Search(q) = &self.route {
                    let q = q.clone();
                    self.extra.remember(&q);
                    self.remember_history(recent_item_from_track(t));
                }
                if self.track_blocked(t) {
                    ui.ctx.toast(Some(Icon::Warning), "This artist is blocked.");
                } else {
                    self.play_index(name, u, ts, i)
                }
            }
        }
    }
    pub fn files(&mut self, ui: &mut Ui, ts: &[Track]) {
        title(ui, i18n::tr("Local Files"));
        para(
            ui,
            "MP3, M4A, AAC, FLAC, Ogg and WAV. Drop a folder here or choose one below.",
        );
        ui.horizontal(|ui| {
            if action(ui, i18n::tr("Add folder"), Icon::Plus, true) {
                self.jobs.pick_folder()
            }
            if action(
                ui,
                if self.v.scanning {
                    "Scanning…"
                } else {
                    "Rescan"
                },
                Icon::Repeat,
                false,
            ) {
                self.scan()
            }
            if let Some(first) = ts.first() {
                if action(ui, "Edit tags", Icon::Sliders, false) {
                    let target = self
                        .audio
                        .now_playing
                        .as_ref()
                        .filter(|t| local_files::is_local_uri(&t.uri))
                        .unwrap_or(first);
                    self.v.tag_editor.open(target);
                }
            }
        });
        if self.v.tag_editor.editing_uri.is_some() {
            ui.space(6.);
            para(ui, "Local File Tag & Cover Editor (ID3 / FLAC / OGG — non-destructive)");
            let b = self.setting(ui, "Title");
            let r = ui.in_rect("tag-title", b, |ui| {
                ui.add(TextEdit::new(&mut self.v.tag_editor.title).width(b.width()))
            });
            self.v.editing |= r.focused;
            let b = self.setting(ui, "Artist");
            let r = ui.in_rect("tag-artist", b, |ui| {
                ui.add(TextEdit::new(&mut self.v.tag_editor.artist).width(b.width()))
            });
            self.v.editing |= r.focused;
            let b = self.setting(ui, "Album");
            let r = ui.in_rect("tag-album", b, |ui| {
                ui.add(TextEdit::new(&mut self.v.tag_editor.album).width(b.width()))
            });
            self.v.editing |= r.focused;
            let b = self.setting(ui, "Cover image path");
            let r = ui.in_rect("tag-cover", b, |ui| {
                ui.add(TextEdit::new(&mut self.v.tag_editor.cover_path).hint("C:/path/to/cover.png").width(b.width()))
            });
            self.v.editing |= r.focused;
            ui.horizontal(|ui| {
                if action(ui, "Save tags", Icon::Check, true) {
                    match self.v.tag_editor.save_current() {
                        Ok(()) => {
                            if let Some(Page::Files(existing)) = self.pages.get(&Route::Files).map(AsRef::as_ref) {
                                let mut updated = existing.clone();
                                for trk in &mut updated {
                                    self.v.tag_editor.apply_to(trk);
                                }
                                self.pages.insert(Route::Files, Arc::new(Page::Files(updated)));
                            }
                            ui.ctx.toast(Some(Icon::Check), "Tags saved");
                        }
                        Err(e) => ui.ctx.toast(Some(Icon::Warning), &e),
                    }
                }
                if action(ui, "Cancel", Icon::Close, false) {
                    self.v.tag_editor.cancel();
                }
            });
            ui.space(6.);
        }
        for (i, path) in self.prefs.local_folders.clone().iter().enumerate() {
            let a = row(ui, 36.);
            text(
                ui,
                sub(a, 0., 0., a.width() - 47., 36.),
                path,
                14.,
                Weight::Medium,
                MUTED,
            );
            if !self.v.scanning
                && icon(
                    ui,
                    ("remove", i),
                    sub(a, a.width() - 34., 1., 34., 34.),
                    Icon::Close,
                    "Remove folder from library",
                    false,
                )
            {
                self.prefs.local_folders.retain(|p| p != path);
                self.save();
                let root = PathBuf::from(path);
                let jobs = self.jobs.clone();
                self.v.scanning = true;
                let keep: Vec<_> = self.prefs.local_folders.iter().map(PathBuf::from).collect();
                tokio::task::spawn_blocking(move || {
                    let mut files = local_files::load_registry();
                    files.retain(|f| {
                        !f.path.starts_with(&root) || keep.iter().any(|k| f.path.starts_with(k))
                    });
                    jobs.send(Event::Scanned(local_files::save_registry(&files).is_ok()))
                });
            }
        }
        self.v.editing |= ui
            .search_field(&mut self.v.local_filter, "Filter local files")
            .focused;
        let q = self.v.local_filter.trim().to_lowercase();
        let filter: Vec<Track> = if q.is_empty() {
            vec![]
        } else {
            ts.iter()
                .filter(|t| {
                    t.title.to_lowercase().contains(&q)
                        || t.artist_names.to_lowercase().contains(&q)
                })
                .cloned()
                .collect()
        };
        let songs = if q.is_empty() { ts } else { &filter };
        if songs.is_empty() {
            empty(
                ui,
                Icon::Folder,
                "No matching files",
                "Add a music folder or adjust your search.",
            )
        } else {
            self.tracks(ui, "Local Files", LOCAL, songs, None, None)
        }
    }
    pub fn settings(&mut self, ui: &mut Ui) {
        title(ui, i18n::tr("Settings"));
        let a = row(ui, 94.);
        surface(ui, a, 23., 0.);
        if let Some(p) = self.pages.get(&Route::Profile).cloned() {
            if let Page::Profile(user) = p.as_ref() {
                self.cover(
                    ui,
                    sub(a, 15., 14., 66., 66.),
                    &user.avatar,
                    true,
                    Icon::User,
                );
                text(
                    ui,
                    sub(a, 98., 14., a.width() - 255., 36.),
                    &user.display_name,
                    22.,
                    Weight::Bold,
                    WHITE,
                );
                let status = if self.v.plan.is_empty() {
                    i18n::tr("Signed in with Spotify").into()
                } else {
                    format!(
                        "Spotify   ·   {}   ·   {}",
                        self.v.plan.to_uppercase(),
                        self.v.market
                    )
                };
                text(
                    ui,
                    sub(a, 98., 49., a.width() - 255., 25.),
                    &status,
                    14.,
                    Weight::Regular,
                    MUTED,
                );
                let prof_hit = sub(a, 10., 10., a.width() - 160., 74.);
                if hit(ui, "settings-open-profile", prof_hit, &user.display_name)
                    .0
                    .clicked()
                {
                    if let Some(uri) = self.current_user_uri() {
                        self.go(Route::User(uri));
                    }
                }
            }
        } else {
            text(
                ui,
                a.shrink(18.),
                i18n::tr("Spotify account"),
                19.,
                Weight::Semibold,
                WHITE,
            )
        }
        if pill(
            ui,
            "exit",
            sub(a, a.width() - 137., 28., 118., 38.),
            i18n::tr("Sign out"),
            None,
            false,
        ) {
            self.popup(ui.ctx, Menu::Logout)
        }

        // --- Multi-Account Switcher ---
        let accounts = self.v.saved_accounts.clone();
        let active_user = self.jobs.user.clone();
        let acc_head = row(ui, 36.);
        text(
            ui,
            sub(acc_head, 4., 0., acc_head.width() - 170., 36.),
            &format!("{} ({})", i18n::tr("Saved accounts"), accounts.len().max(1)),
            15.,
            Weight::Semibold,
            MUTED,
        );
        if pill(
            ui,
            "add-account",
            sub(acc_head, acc_head.width() - 156., 2., 156., 32.),
            i18n::tr("Add account"),
            Some(Icon::Plus),
            false,
        ) {
            self.v.add_account = true;
        }
        for acc in &accounts {
            let is_active = !active_user.is_empty()
                && (acc.username.eq_ignore_ascii_case(&active_user)
                    || acc.id.eq_ignore_ascii_case(&active_user));
            let ar = row(ui, 50.);
            surface(ui, ar, 13., if is_active { 0.42 } else { 0.22 });
            if is_active {
                ui.painter()
                    .fill(ar, theme::corner(13.), theme::accent().fade(0.10));
            }
            let name_lbl = if acc.display_name.trim().is_empty() {
                &acc.username
            } else {
                &acc.display_name
            };
            let sub_lbl = if is_active {
                format!("@{}  ·  {}", acc.username, i18n::tr("Active"))
            } else {
                format!("@{}", acc.username)
            };
            text(
                ui,
                sub(ar, 16., 6., (ar.width() - 200.).max(60.), 20.),
                name_lbl,
                14.5,
                Weight::Semibold,
                WHITE,
            );
            text(
                ui,
                sub(ar, 16., 26., (ar.width() - 200.).max(60.), 18.),
                &sub_lbl,
                12.,
                Weight::Medium,
                if is_active { theme::accent() } else { MUTED },
            );
            if !is_active {
                if pill(
                    ui,
                    ("switch-acc", &acc.id),
                    sub(ar, ar.width() - 152., 9., 104., 32.),
                    i18n::tr("Switch"),
                    Some(Icon::User),
                    false,
                ) {
                    self.v.switch_account = Some(acc.id.clone());
                }
                if icon(
                    ui,
                    ("rm-acc", &acc.id),
                    sub(ar, ar.width() - 42., 9., 32., 32.),
                    Icon::Trash,
                    i18n::tr("Remove"),
                    false,
                ) {
                    let _ = login::remove_account(&acc.id);
                    self.v.saved_accounts = login::list_accounts();
                }
            }
        }

        // --- Language (Auto + All World Languages) ---
        heading(ui, i18n::tr("Language"));
        let cur_lang = i18n::current();
        let is_auto = self.extra.lang.is_empty() || self.extra.lang.eq_ignore_ascii_case("auto");
        let lb = self.setting(ui, i18n::tr("Interface language"));
        let lang_label = if is_auto {
            format!("Auto · {} ({})", cur_lang.native, i18n::LANGUAGES.len())
        } else {
            format!("{} ({})", cur_lang.native, cur_lang.code.to_uppercase())
        };
        if pill(
            ui,
            "lang-toggle",
            lb,
            &lang_label,
            Some(if self.v.lang_open {
                Icon::ChevronUp
            } else {
                Icon::ChevronDown
            }),
            self.v.lang_open,
        ) {
            self.v.lang_open ^= true;
        }
        if self.v.lang_open {
            let auto_row = row(ui, 40.);
            let auto_w = auto_row.width().min(260.);
            if pill(
                ui,
                "lang-pick-auto",
                sub(auto_row, 0., 3., auto_w, 34.),
                i18n::tr("Auto (Device / Spotify)"),
                Some(Icon::Check).filter(|_| is_auto),
                is_auto,
            ) {
                self.apply_language("auto");
            }
            let search_w = (auto_row.width() - auto_w - 12.).max(140.);
            let lr = ui.in_rect(
                "lang-search",
                sub(auto_row, auto_w + 12., 3., search_w, 34.),
                |ui| {
                    ui.add(
                        TextEdit::new(&mut self.v.lang_query)
                            .search()
                            .hint(i18n::tr("Filter languages…"))
                            .width(search_w),
                    )
                },
            );
            if lr.focused {
                self.v.editing = true;
            }
            let q = self.v.lang_query.trim().to_ascii_lowercase();
            let filtered: Vec<&i18n::LangMeta> = i18n::LANGUAGES
                .iter()
                .filter(|l| {
                    q.is_empty()
                        || l.native.to_ascii_lowercase().contains(&q)
                        || l.english.to_ascii_lowercase().contains(&q)
                        || l.code.to_ascii_lowercase().contains(&q)
                })
                .collect();
            let cols = (ui.available_width() / 168.).floor().clamp(2., 5.) as usize;
            let gap = 8.;
            for chunk in filtered.chunks(cols) {
                let r = row(ui, 38.);
                let cw = (r.width() + gap) / cols as f32 - gap;
                for (i, lang) in chunk.iter().enumerate() {
                    let b = sub(r, i as f32 * (cw + gap), 2., cw, 34.);
                    let on = !is_auto && self.extra.lang.eq_ignore_ascii_case(lang.code);
                    if pill(ui, ("lang-pick", lang.code), b, lang.native, None, on) {
                        self.apply_language(lang.code);
                    }
                }
            }
            ui.space(4.);
        }

        // --- Full UI Customization & Appearance (collapsible) ---
        let custom_id = Id::new("custom-appearance-open");
        let default_open = !(cfg!(target_os = "android") && ui.ctx.screen.width() < 640.);
        let mut custom_open = ui.ctx.try_get::<bool>(custom_id).unwrap_or(default_open);
        let hdr = row(ui, 44.);
        let hdr_cr = theme::corner(12.);
        let (hdr_r, hdr_h) = hit(ui, "custom-toggle", hdr, i18n::tr("Customization & Appearance"));
        let st = theme::live();
        ui.painter().fill(
            hdr,
            hdr_cr,
            st.surface_tint
                .lerp(Color::WHITE, 0.08 + hdr_h * 0.06)
                .fade((st.surface_alpha * 0.45).clamp(0.10, 0.55)),
        );
        ui.painter().stroke(hdr, hdr_cr, 0.8, st.border_tint.fade((st.border_alpha * 0.7).clamp(0.06, 0.35)));
        text(
            ui,
            sub(hdr, 14., 0., hdr.width() - 52., 44.),
            i18n::tr("Customization & Appearance"),
            16.,
            Weight::Bold,
            WHITE,
        );
        ui.painter().icon(
            vec2(hdr.right() - 24., hdr.center().y),
            18.,
            if custom_open { Icon::ChevronDown } else { Icon::ChevronRight },
            MUTED.lerp(WHITE, hdr_h),
        );
        if hdr_r.clicked() {
            custom_open = !custom_open;
            ui.ctx.set(custom_id, custom_open);
        }
        if custom_open {
        #[cfg(not(target_os = "android"))]
        {
            let b = self.setting(ui, i18n::tr("Window controls"));
            let mut ws = (self.extra.window_style as usize).min(2);
            let ws_labels = ["macOS (R)", "macOS (L)", "Windows"];
            if ui
                .in_rect("win-style", b, |ui| {
                    ui.add(Segmented::new(&mut ws, &ws_labels).width(b.width()))
                })
                .changed()
            {
                self.extra.window_style = ws as u8;
                self.save();
            }
            if self.setting_switch(
                ui,
                i18n::tr("Show title in top bar"),
                self.extra.show_titlebar_name,
            ) {
                self.extra.show_titlebar_name ^= true;
                self.save();
            }
        }

        // Aeri (ytm-rs) 30 Official Themes Live Miniature Preview Grid + Custom
        ui.space(6.);
        let lbl_row = row(ui, 24.);
        let active_blurb = theme::active_preset(&self.extra)
            .map(|p| {
                format!(
                    "{} ({})  ·  {} — {}",
                    i18n::tr("Theme preset"),
                    theme::THEME_PRESETS.len(),
                    p.name,
                    p.blurb
                )
            })
            .unwrap_or_else(|| format!("{} — {}", i18n::tr("Theme preset"), i18n::tr("Custom background")));
        text(
            ui,
            lbl_row,
            &active_blurb,
            13.5,
            Weight::Semibold,
            MUTED,
        );
        let swatch_cols = (ui.available_width() / 196.).floor().clamp(2., 5.) as usize;
        let gap = 10.;
        let total_themes = theme::THEME_PRESETS.len() + 1;
        for row_idx in 0..total_themes.div_ceil(swatch_cols) {
            let r = row(ui, 72.);
            let cw = (r.width() + gap) / swatch_cols as f32 - gap;
            for col in 0..swatch_cols {
                let idx = row_idx * swatch_cols + col;
                if idx >= total_themes {
                    break;
                }
                let b = sub(r, col as f32 * (cw + gap), 2., cw, 66.);
                let on = self.extra.theme_preset as usize == idx;
                let (id_key, top_c, bot_c, surf_c, border_c, accent_c, side_c, name, tag, vinyl, card_r) =
                    if idx < theme::THEME_PRESETS.len() {
                        let p = theme::THEME_PRESETS[idx];
                        let ac = p.accent.map(Color::hex).unwrap_or_else(theme::accent);
                        (
                            p.id,
                            Color::hex(p.top),
                            Color::hex(p.bottom),
                            Color::hex(p.surface_tint),
                            Color::hex(p.border_tint),
                            ac,
                            Color::hex(p.sidebar_tint),
                            p.name,
                            p.tag,
                            p.vinyl_record,
                            (p.card_radius * 0.55).clamp(4., 14.),
                        )
                    } else {
                        (
                            "custom",
                            theme::color_from_u32(self.extra.custom_bg_top),
                            theme::color_from_u32(self.extra.custom_bg_bottom),
                            theme::color_from_u32(self.extra.custom_bg_top).lerp(Color::WHITE, 0.12),
                            Color::WHITE,
                            theme::accent(),
                            theme::color_from_u32(self.extra.custom_bg_bottom),
                            "Custom",
                            "RGB",
                            false,
                            10.,
                        )
                    };
                let (res, h) = hit(ui, ("bg-theme", id_key), b, name);
                let mut p = ui.painter();
                // Outer card backdrop
                p.gradient(b, card_r, top_c, bot_c, vec2(0.25, 1.));
                // Miniature live UI preview on left (52x46 window mockup)
                let mini = sub(b, 10., 10., 54., 46.);
                p.fill(mini, 6., bot_c.fade(0.85));
                // Mini sidebar
                let m_side = sub(mini, 3., 3., 12., 31.);
                p.fill(m_side, 3., side_c.fade(0.85));
                // Mini cover (circle if vinyl_record)
                let m_cov = sub(mini, 19., 6., 18., 18.);
                p.gradient(
                    m_cov,
                    if vinyl { Corner::Capsule } else { Corner::Radius(3.5) },
                    accent_c,
                    surf_c.lerp(top_c, 0.4),
                    vec2(0.3, 1.),
                );
                if vinyl {
                    p.fill(Rect::from_center_size(m_cov.center(), vec2(4., 4.)), Corner::Capsule, bot_c);
                }
                // Mini lyric / title lines
                p.fill(sub(mini, 40., 9., 10., 3.), Corner::Capsule, accent_c.fade(0.9));
                p.fill(sub(mini, 40., 15., 8., 2.5), Corner::Capsule, Color::white(0.45));
                p.fill(sub(mini, 40., 20., 11., 2.5), Corner::Capsule, Color::white(0.28));
                // Mini player bar at bottom
                let m_bar = sub(mini, 3., 37., 48., 6.);
                p.fill(m_bar, 3., surf_c.fade(0.85));
                p.fill(sub(m_bar, 3., 2., 20., 2.), Corner::Capsule, accent_c);
                p.stroke(mini, 6., 0.8, border_c.fade(0.28));

                p.stroke(
                    b,
                    card_r,
                    if on { 2.2 } else { 1.0 },
                    if on {
                        accent_c
                    } else {
                        border_c.fade(0.18 + h * 0.28)
                    },
                );
                drop(p);
                let tx = 72.;
                let tw = (b.width() - tx - 10.).max(30.);
                text(
                    ui,
                    sub(b, tx, 12., tw, 22.),
                    &ellipsize(name, 20),
                    13.5,
                    if on { Weight::Bold } else { Weight::Semibold },
                    Color::hex(0xfaf9ff),
                );
                text(
                    ui,
                    sub(b, tx, 35., tw, 18.),
                    tag,
                    11.0,
                    Weight::Medium,
                    accent_c.lerp(Color::hex(0xd8d6e4), 0.35),
                );
                if res.clicked() {
                    self.extra.theme_preset = idx as u8;
                    self.save();
                }
            }
        }
        if self.extra.theme_preset as usize >= theme::THEME_PRESETS.len() {
            let b = self.setting(ui, i18n::tr("Custom background"));
            let mut c_top = theme::color_from_u32(self.extra.custom_bg_top);
            let mut c_bot = theme::color_from_u32(self.extra.custom_bg_bottom);
            let changed_top = ui
                .in_rect("bg-top-pick", sub(b, b.width() - 104., 2., 48., 30.), |ui| {
                    ui.add(rust_glass::widgets::color_picker::ColorPicker::new(&mut c_top))
                })
                .changed();
            let changed_bot = ui
                .in_rect("bg-bot-pick", sub(b, b.width() - 48., 2., 48., 30.), |ui| {
                    ui.add(rust_glass::widgets::color_picker::ColorPicker::new(&mut c_bot))
                })
                .changed();
            if changed_top {
                self.extra.custom_bg_top = theme::color_to_u32(c_top);
                self.save();
            }
            if changed_bot {
                self.extra.custom_bg_bottom = theme::color_to_u32(c_bot);
                self.save();
            }
        }

        // Accent Color Swatches (Auto + 8 Presets) + Custom ColorPicker
        let b = self.setting(ui, i18n::tr("Accent color"));
        let dot_n = theme::ACCENT_PRESETS.len();
        let dot_step = ((b.width() - 48.) / dot_n as f32).clamp(16., 30.);
        for (idx, preset) in theme::ACCENT_PRESETS.iter().enumerate() {
            let d = sub(b, idx as f32 * dot_step, 4., 24., 24.);
            let on = self.extra.accent_preset as usize == idx;
            let (res, h) = hit(ui, ("accent-dot", idx), d, preset.name);
            let mut p = ui.painter();
            let dot_r = d.shrink(if on { 1. } else { 3. - h });
            if let Some(hex) = preset.hex {
                p.fill(dot_r, Corner::Capsule, Color::hex(hex));
            } else {
                // Auto dot: splits current theme accent and white to indicate automatic theme accent
                p.gradient(
                    dot_r,
                    Corner::Capsule,
                    theme::accent(),
                    Color::hex(0xfaf9ff),
                    vec2(1., 1.),
                );
            }
            if on {
                p.stroke(d.expand(1.5), Corner::Capsule, 2., theme::text_primary());
            }
            if res.clicked() {
                self.extra.accent_preset = idx as u8;
                self.save();
            }
        }
        let mut custom_acc = theme::color_from_u32(self.extra.custom_accent);
        if ui
            .in_rect("accent-pick", sub(b, b.width() - 48., 2., 48., 30.), |ui| {
                ui.add(rust_glass::widgets::color_picker::ColorPicker::new(&mut custom_acc))
            })
            .changed()
        {
            self.extra.custom_accent = theme::color_to_u32(custom_acc);
            self.extra.accent_preset = theme::ACCENT_PRESETS.len() as u8;
            self.save();
        }

        // Surface Style (Liquid Glass / Frosted / Flat / High Contrast)
        let b = self.setting(ui, i18n::tr("Surface style"));
        let mut ss = (self.extra.surface_style as usize).min(3);
        let ss_labels = [
            i18n::tr("Liquid Glass"),
            i18n::tr("Frosted"),
            i18n::tr("Flat"),
            i18n::tr("High Contrast"),
        ];
        if ui
            .in_rect("surf-style", b, |ui| {
                ui.add(Segmented::new(&mut ss, &ss_labels).width(b.width()))
            })
            .changed()
        {
            self.extra.surface_style = ss as u8;
            self.save();
        }

        // Sliders: Glass Opacity, Blur Intensity, Ambient Glow, Wallpaper Darkness
        let b = self.setting(ui, i18n::tr("Glass opacity"));
        if ui
            .in_rect("glass-op", b, |ui| {
                ui.add(Slider::new(&mut self.extra.glass_opacity, 0.04..=0.65).width(b.width()))
            })
            .changed()
        {
            self.save();
        }
        let b = self.setting(ui, i18n::tr("Blur intensity"));
        if ui
            .in_rect("blur-str", b, |ui| {
                ui.add(Slider::new(&mut self.extra.blur_strength, 0.0..=1.5).width(b.width()))
            })
            .changed()
        {
            self.save();
        }
        let b = self.setting(ui, i18n::tr("Ambient glow"));
        if ui
            .in_rect("glow-str", b, |ui| {
                ui.add(Slider::new(&mut self.extra.glow_intensity, 0.0..=1.0).width(b.width()))
            })
            .changed()
        {
            self.save();
        }
        let b = self.setting(ui, i18n::tr("Wallpaper darkness"));
        if ui
            .in_rect("wall-dim", b, |ui| {
                ui.add(Slider::new(&mut self.extra.wallpaper_dim, 0.20..=0.92).width(b.width()))
            })
            .changed()
        {
            self.save();
        }

        // Corner roundness, Album cover style, Font size, Sidebar position, Player bar style
        let b = self.setting(ui, i18n::tr("Corner roundness"));
        let mut cs = (self.extra.corner_style as usize).min(3);
        let cs_labels = [
            i18n::tr("Sharp"),
            i18n::tr("Balanced"),
            i18n::tr("Round"),
            "Dock",
        ];
        if ui
            .in_rect("corner-style", b, |ui| {
                ui.add(Segmented::new(&mut cs, &cs_labels).width(b.width()))
            })
            .changed()
        {
            self.extra.corner_style = cs as u8;
            self.save();
        }
        let b = self.setting(ui, i18n::tr("Album cover style"));
        let mut cv = (self.extra.cover_style as usize).min(4);
        let cv_labels = ["Square", "Triangle", "CD", "Circle", "Cassette"];
        if ui
            .in_rect("cover-style", b, |ui| {
                ui.add(Segmented::new(&mut cv, &cv_labels).width(b.width()))
            })
            .changed()
        {
            self.extra.cover_style = cv as u8;
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Parallax live cover (static art)"), self.extra.parallax_cover) {
            self.extra.parallax_cover ^= true;
            self.save();
        }
        if cv == 2 || cv == 3 {
            if self.setting_switch(ui, i18n::tr("Spin cover while playing"), self.extra.cover_spin) {
                self.extra.cover_spin ^= true;
                self.save();
            }
            if self.extra.cover_spin {
                let b = self.setting(ui, i18n::tr("Spin speed"));
                let mut sp = (self.extra.cover_spin_speed as usize).min(2);
                if ui
                    .in_rect("cover-spin-speed", b, |ui| {
                        ui.add(Segmented::new(&mut sp, &["Slow", "Normal", "Fast"]).width(b.width()))
                    })
                    .changed()
                {
                    self.extra.cover_spin_speed = sp as u8;
                    self.save();
                }
            }
        }
        let b = self.setting(ui, i18n::tr("Font size"));
        let mut fs = (self.extra.font_scale as usize).min(2);
        let fs_labels = [i18n::tr("Compact"), i18n::tr("Normal"), i18n::tr("Large")];
        if ui
            .in_rect("font-scale", b, |ui| {
                ui.add(Segmented::new(&mut fs, &fs_labels).width(b.width()))
            })
            .changed()
        {
            self.extra.font_scale = fs as u8;
            self.save();
        }
        let show_desktop_layout = !(cfg!(target_os = "android") && ui.ctx.screen.width() < 640.);
        if show_desktop_layout {
            let b = self.setting(ui, i18n::tr("Sidebar position"));
            let mut sp = (self.extra.sidebar_side as usize).min(1);
            let sp_labels = [i18n::tr("Left"), i18n::tr("Right")];
            if ui
                .in_rect("side-pos", b, |ui| {
                    ui.add(Segmented::new(&mut sp, &sp_labels).width(b.width()))
                })
                .changed()
            {
                self.extra.sidebar_side = sp as u8;
                self.save();
            }
            let b = self.setting(ui, i18n::tr("Player bar style"));
            let mut ps = (self.extra.player_style as usize).min(2);
            let ps_labels = [i18n::tr("Floating"), i18n::tr("Docked"), i18n::tr("Compact")];
            if ui
                .in_rect("player-style", b, |ui| {
                    ui.add(Segmented::new(&mut ps, &ps_labels).width(b.width()))
                })
                .changed()
            {
                self.extra.player_style = ps as u8;
                self.save();
            }
        }

        if self.setting_switch(ui, i18n::tr("Blurred artwork"), !self.extra.plain) {
            self.extra.plain ^= true;
            self.save();
        }
        let fb = self.setting(ui, i18n::tr("FPS Limit"));
        let mut fm = (self.extra.fps_mode as usize).min(3);
        let fps_labels = ["30", "60", "144", i18n::tr("Unlimited")];
        if ui
            .in_rect("fps-mode", fb, |ui| {
                ui.add(Segmented::new(&mut fm, &fps_labels).width(fb.width()))
            })
            .changed()
        {
            self.extra.fps_mode = fm as u8;
            self.save();
        }
        #[cfg(not(target_os = "android"))]
        if self.setting_switch(
            ui,
            i18n::tr("Auto Game Mode (Eco 30 FPS in fullscreen)"),
            self.extra.game_mode_auto,
        ) {
            self.extra.game_mode_auto ^= true;
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Energy saver · 30 fps"), self.extra.eco) {
            self.extra.eco ^= true;
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Reduce motion"), self.extra.reduce) {
            self.extra.reduce ^= true;
            self.save();
        }
        if show_desktop_layout && self.setting_switch(ui, i18n::tr("Compact sidebar"), self.extra.compact) {
            self.extra.compact ^= true;
            self.save();
        }
        if action(ui, i18n::tr("Reset appearance"), Icon::Repeat, false) {
            self.extra.reset_appearance();
            self.save();
        }
        } // end if custom_open

        heading(ui, i18n::tr("Playback"));
        let a = self.setting(ui, i18n::tr("Volume"));
        self.volume(ui, a);
        let b = self.setting(ui, i18n::tr("Audio output"));
        if pill(ui, "output", b, i18n::tr("Choose device"), Some(Icon::Devices), false) {
            self.v.pane = Pane::AudioOutput;
            self.jobs.outputs()
        }
        self.equalizer(ui);
        if self.setting_switch(ui, i18n::tr("AutoEQ headphone profiles"), self.extra.auto_eq_enabled) {
            self.extra.auto_eq_enabled ^= true;
            self.save();
        }
        let cfb = self.setting(ui, &format!("{} ({}s)", i18n::tr("Crossfade"), self.extra.crossfade_secs));
        let mut cf_idx = match self.extra.crossfade_secs {
            0 => 0,
            1..=3 => 1,
            4..=6 => 2,
            7..=9 => 3,
            _ => 4,
        };
        let cf_labels = [i18n::tr("Off"), "3s", "6s", "9s", "12s"];
        if ui
            .in_rect("crossfade", cfb, |ui| {
                ui.add(Segmented::new(&mut cf_idx, &cf_labels).width(cfb.width()))
            })
            .changed()
        {
            self.extra.crossfade_secs = [0, 3, 6, 9, 12][cf_idx];
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Gapless playback"), self.extra.gapless) {
            self.extra.gapless ^= true;
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Loudness normalization (EBU R128)"), self.extra.normalize_loudness) {
            self.extra.normalize_loudness ^= true;
            self.save();
        }
        if self.extra.normalize_loudness {
            let lb = self.setting(ui, i18n::tr("Target loudness"));
            let mut l_idx = match self.extra.target_lufs {
                ..=-15 => 0,
                -14..=-12 => 1,
                _ => 2,
            };
            let l_labels = [i18n::tr("Quiet (-16)"), i18n::tr("Normal (-14)"), i18n::tr("Loud (-11)")];
            if ui
                .in_rect("target-lufs", lb, |ui| {
                    ui.add(Segmented::new(&mut l_idx, &l_labels).width(lb.width()))
                })
                .changed()
            {
                self.extra.target_lufs = [-16, -14, -11][l_idx];
                self.save();
            }
        }
        let sab = self.setting(ui, i18n::tr("Sleep timer action"));
        let mut sa_idx = (self.extra.sleep_action as usize).min(3);
        let sa_labels = [
            i18n::tr("Pause"),
            i18n::tr("Fade out"),
            i18n::tr("Close app"),
            i18n::tr("Sleep PC"),
        ];
        if ui
            .in_rect("sleep-action", sab, |ui| {
                ui.add(Segmented::new(&mut sa_idx, &sa_labels).width(sab.width()))
            })
            .changed()
        {
            self.extra.sleep_action = sa_idx as u8;
            self.save();
        }
        let enabled = ui.enabled;
        if self.audio.context_uri == spotirs_core::dj::URI {
            para(ui, "DJ controls the order of this set. Your playback settings return when you play something else.");
            ui.enabled = false;
        }
        let mut mode = match self.audio.repeat {
            RepeatMode::Off => 0,
            RepeatMode::Context => 1,
            RepeatMode::Track => 2,
        };
        let b = self.setting(ui, i18n::tr("Repeat"));
        let rep_labels = [i18n::tr("Off"), i18n::tr("All"), i18n::tr("One")];
        if ui
            .in_rect("rep", b, |ui| {
                ui.add(Segmented::new(&mut mode, &rep_labels).width(b.width()))
            })
            .changed()
        {
            self.set_repeat_active(
                [RepeatMode::Off, RepeatMode::Context, RepeatMode::Track][mode],
            )
        }
        if self.setting_switch(ui, i18n::tr("Shuffle"), self.audio.shuffle) {
            self.toggle_shuffle_active()
        }
        if self.setting_switch(ui, i18n::tr("Auto-advance"), self.audio.auto_advance) {
            self.player.set_auto_advance(!self.audio.auto_advance)
        }
        ui.enabled = enabled;
        if self.setting_switch(ui, i18n::tr("Canvas in Now Playing"), self.extra.canvas) {
            self.extra.canvas ^= true
        }
        if self.setting_switch(ui, i18n::tr("Media keys"), !self.extra.no_keys) {
            self.extra.no_keys ^= true
        }
        if !self.extra.no_keys {
            para(
                ui,
                if self.media.is_some() && !self.v.media_error {
                    "Media session ready"
                } else {
                    "Media session unavailable. Toggle to retry."
                },
            )
        }
        if self.setting_switch(ui, "Spotify Connect (beta)", !self.extra.no_connect) {
            self.extra.no_connect ^= true;
            self.connect.enable(!self.extra.no_connect);
            self.save();
        }
        if !self.extra.no_connect {
            para(ui, &self.connect.status());
            para(
                ui,
                "Connect uses a private Spotify session, so Discord shows only Spotirs.",
            );
        }
        heading(ui, i18n::tr("Lyrics"));
        let b = self.setting(ui, i18n::tr("Text size"));
        let lyric_sizes = [i18n::tr("Small"), i18n::tr("Normal"), i18n::tr("Large")];
        ui.in_rect("text-size", b, |ui| {
            ui.add(Segmented::new(&mut self.extra.lyric_size, &lyric_sizes).width(b.width()))
        });
        if self.setting_switch(
            ui,
            i18n::tr("Progressive highlight"),
            !self.extra.no_sweep,
        ) {
            self.extra.no_sweep ^= true;
            self.save();
        }
        if self.setting_switch(
            ui,
            i18n::tr("Dual-language lyrics translation"),
            self.extra.lyrics_translate,
        ) {
            self.extra.lyrics_translate ^= true;
            self.save();
        }
        if self.extra.lyrics_translate {
            if self.setting_switch(
                ui,
                i18n::tr("Show romanization (Romaji / Pinyin / Cyrillic)"),
                self.extra.lyrics_romanize,
            ) {
                self.extra.lyrics_romanize ^= true;
                self.save();
            }
            let tb = self.setting(ui, i18n::tr("Translation language"));
            let tr_targets: &[(&str, &str)] = &[
                ("auto", "Auto"),
                ("en", "EN"),
                ("tr", "TR"),
                ("es", "ES"),
                ("de", "DE"),
                ("fr", "FR"),
                ("ja", "JA"),
                ("ko", "KO"),
                ("ru", "RU"),
            ];
            let mut tr_sel = tr_targets
                .iter()
                .position(|(c, _)| self.extra.lyrics_target_lang.eq_ignore_ascii_case(c))
                .unwrap_or(0);
            let tr_labels: Vec<&str> = tr_targets.iter().map(|(_, l)| *l).collect();
            if ui
                .in_rect("lyrics-tr-lang", tb, |ui| {
                    ui.add(Segmented::new(&mut tr_sel, &tr_labels).width(tb.width()))
                })
                .changed()
            {
                self.extra.lyrics_target_lang = tr_targets[tr_sel].0.to_string();
                self.save();
            }
        }
        let b = self.setting(ui, i18n::tr("Timing adjustment"));
        if icon(
            ui,
            "earlier",
            sub(b, 0., 0., 34., 34.),
            Icon::Minus,
            "Delay by 100 ms",
            false,
        ) {
            self.extra.offset = (self.extra.offset - 100).max(-5000)
        }
        if icon(
            ui,
            "later",
            sub(b, b.width() - 34., 0., 34., 34.),
            Icon::Plus,
            "Advance by 100 ms",
            false,
        ) {
            self.extra.offset = (self.extra.offset + 100).min(5000)
        }
        if pill(
            ui,
            "offset-reset",
            b.shrink2(vec2(42., 0.)),
            &format!("{:+} ms", self.extra.offset),
            None,
            false,
        ) {
            self.extra.offset = 0
        }
        heading(ui, i18n::tr("Lyrics sources"));
        para(
            ui,
            "Tried in order when a track has no lyrics. Changes apply on the next load or retry.",
        );
        for &(bit, label) in crate::lyrics_fallback::ALL_SOURCES {
            let on = (self.extra.lyrics_sources_mask & bit) != 0;
            if self.setting_switch(ui, label, on) {
                self.extra.lyrics_sources_mask ^= bit;
                self.extra.lyrics_src_spotify =
                    (self.extra.lyrics_sources_mask & crate::lyrics_fallback::SRC_SPOTIFY) != 0;
                self.extra.lyrics_src_lrclib =
                    (self.extra.lyrics_sources_mask & crate::lyrics_fallback::SRC_LRCLIB) != 0;
                self.extra.lyrics_src_netease =
                    (self.extra.lyrics_sources_mask & crate::lyrics_fallback::SRC_NETEASE) != 0;
                crate::lyrics_fallback::set_sources_mask(self.extra.lyrics_sources_mask);
                self.save();
            }
        }
        heading(ui, i18n::tr("App Icon"));
        para(ui, "Changes the icon on the window, taskbar, and system tray. Your choice is preserved across updates.");
        if self.v.icon_previews.len() != app_icon::APP_ICONS.len() {
            self.v.icon_previews.clear();
            for choice in app_icon::APP_ICONS {
                let (w, h, rgba) = app_icon::render_rgba(choice.index, 64);
                self.v.icon_previews.push(ui.ctx.add_image(w, h, rgba));
            }
        }
        let icon_cols = 5usize;
        let icon_gap = 10.;
        for row_idx in 0..app_icon::APP_ICONS.len().div_ceil(icon_cols) {
            let r = row(ui, 82.);
            let cw = (r.width() + icon_gap) / icon_cols as f32 - icon_gap;
            for col in 0..icon_cols {
                let idx = row_idx * icon_cols + col;
                if idx >= app_icon::APP_ICONS.len() {
                    break;
                }
                let choice = app_icon::APP_ICONS[idx];
                let b = sub(r, col as f32 * (cw + icon_gap), 2., cw, 76.);
                let on = self.extra.app_icon == choice.index;
                let (res, h) = hit(ui, ("app-icon", choice.id), b, choice.label);
                let mut p = ui.painter();
                p.fill(b, 14., Color::white(if on { 0.14 } else { 0.05 + h * 0.05 }));
                p.stroke(
                    b,
                    14.,
                    if on { 2.0 } else { 1.0 },
                    if on { Color::hex(0xfaf9ff) } else { Color::white(0.12) },
                );
                drop(p);
                if let Some(&img_id) = self.v.icon_previews.get(idx) {
                    let ib = Rect::from_center_size(vec2(b.center().x, b.min.y + 30.), vec2(40., 40.));
                    ui.painter().image(
                        ib,
                        Corner::Radius(10.),
                        img_id,
                        Rect::from_min_size(vec2(0., 0.), vec2(1., 1.)),
                        Color::WHITE,
                    );
                }
                text(
                    ui,
                    sub(b, 4., 54., b.width() - 8., 18.),
                    choice.label,
                    12.0,
                    if on { Weight::Bold } else { Weight::Medium },
                    Color::hex(0xfaf9ff),
                );
                if res.clicked() && self.extra.app_icon != choice.index {
                    self.extra.app_icon = choice.index;
                    self.save();
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = std::process::Command::new(exe).spawn();
                        std::process::exit(0);
                    }
                }
            }
        }
        let prev_row = row(ui, 42.);
        let mut pp = ui.painter();
        pp.fill(prev_row, 12., Color::white(0.05));
        pp.stroke(prev_row, 12., 1.0, Color::white(0.10));
        drop(pp);
        text(
            ui,
            sub(prev_row, 14., 10., 220., 22.),
            i18n::tr("Taskbar & tray preview"),
            12.5,
            Weight::Medium,
            MUTED,
        );
        if let Some(&img_id) = self.v.icon_previews.get(self.extra.app_icon as usize) {
            let rx = prev_row.min.x + prev_row.width() - 96.;
            let uv = Rect::from_min_size(vec2(0., 0.), vec2(1., 1.));
            ui.painter().image(rect(rx, prev_row.min.y + 7., 28., 28.), Corner::Radius(7.), img_id, uv, Color::WHITE);
            ui.painter().image(rect(rx + 38., prev_row.min.y + 11., 20., 20.), Corner::Radius(5.), img_id, uv, Color::WHITE);
        }
        heading(ui, "Discord");
        if self.setting_switch(ui, "Rich Presence", self.extra.discord) {
            self.extra.discord ^= true;
            if self.extra.discord {
                self.presence = discord::spawn()
            } else if let Some(p) = self.presence.take() {
                p.clear()
            }
            self.v.last_presence = None;
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Show when paused"), self.extra.discord_show_paused) {
            self.extra.discord_show_paused ^= true;
            self.v.last_presence = None;
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Hide details"), self.extra.discord_hide_details) {
            self.extra.discord_hide_details ^= true;
            self.v.last_presence = None;
            self.save();
        }
        // Live Discord Rich Presence Preview card (Profil kartı + Üye listesi)
        let d_card = row(ui, 134.);
        let mut dp = ui.painter();
        dp.fill(d_card, 14., Color::white(0.05));
        dp.stroke(d_card, 14., 1.0, Color::white(0.10));
        let half = (d_card.width() - 36.) * 0.56;
        let left_box = rect(d_card.min.x + 12., d_card.min.y + 12., half, d_card.height() - 24.);
        let right_box = rect(left_box.min.x + half + 12., d_card.min.y + 12., d_card.width() - half - 36., 58.);
        dp.fill(left_box, 10., Color::hex(0x18191c));
        dp.fill(right_box, 10., Color::hex(0x18191c));
        drop(dp);
        let np_title = if self.extra.discord_hide_details {
            "Spotify".to_string()
        } else {
            self.audio
                .now_playing
                .as_ref()
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "Nothing playing".into())
        };
        let np_artist = if self.extra.discord_hide_details {
            "Listening on Spotirs".to_string()
        } else {
            self.audio
                .now_playing
                .as_ref()
                .map(|t| t.artist_names.clone())
                .unwrap_or_default()
        };
        text(ui, sub(left_box, 12., 8., left_box.width() - 24., 16.), "Listening to Spotify", 11.0, Weight::Bold, MUTED);
        text(ui, sub(left_box, 12., 28., left_box.width() - 24., 20.), &ellipsize(&np_title, 28), 13.5, Weight::Bold, Color::hex(0xfaf9ff));
        text(ui, sub(left_box, 12., 48., left_box.width() - 24., 18.), &ellipsize(&np_artist, 32), 12.0, Weight::Regular, MUTED);
        let btn_r = sub(left_box, 12., left_box.height() - 34., left_box.width() - 24., 24.);
        ui.painter().fill(btn_r, 6., Color::white(0.10));
        text(ui, sub(btn_r, 10., 4., btn_r.width() - 20., 16.), "Listen on Spotify", 11.5, Weight::Semibold, Color::hex(0xfaf9ff));
        text(ui, sub(right_box, 12., 10., right_box.width() - 24., 18.), "Spotirs User", 13.0, Weight::Bold, Color::hex(0xfaf9ff));
        text(ui, sub(right_box, 12., 30., right_box.width() - 24., 16.), &ellipsize(&np_title, 22), 11.5, Weight::Medium, Color::hex(0x2ee89b));
        para(
            ui,
            if let Some(p) = &self.presence {
                if self.v.last_presence.is_none() {
                    "Ready to share when you play music."
                } else if p.connected() {
                    "Discord accepted your listening activity."
                } else {
                    "Waiting for the Discord desktop app."
                }
            } else if self.extra.discord {
                "Waiting for the Discord desktop app."
            } else {
                "Sharing is off."
            },
        );
        para(
            ui,
            "Uses the Spotirs Discord application. The GitHub button is visible to other viewers; Discord hides it from your own profile.",
        );
        heading(ui, "Discord Voice Bot (Spotirs Bot)");
        let b = self.setting(ui, "Bridge webhook URL");
        let r = ui.in_rect("discord-bot-url", b, |ui| {
            ui.add(TextEdit::new(&mut self.extra.discord_bot_url).hint("http://127.0.0.1:8765/voice").width(b.width()))
        });
        if r.focused { self.v.editing = true; }
        if r.changed { self.save(); }
        let b = self.setting(ui, "Voice channel ID");
        let r = ui.in_rect("discord-bot-ch", b, |ui| {
            ui.add(TextEdit::new(&mut self.extra.discord_bot_channel).hint("123456789012345678").width(b.width()))
        });
        if r.focused { self.v.editing = true; }
        if r.changed { self.save(); }
        ui.horizontal(|ui| {
            if action(ui, "Join & stream current", Icon::Play, false) {
                let uri = self.audio.now_playing.as_ref().map(|t| t.uri.as_str()).unwrap_or("");
                discord_bot::send_bot_command(&self.extra.discord_bot_url, &self.extra.discord_bot_channel, "join_play", uri);
                ui.ctx.toast(Some(Icon::Check), "Sent join_play to Spotirs Bot");
            }
            if action(ui, "Leave voice", Icon::Close, false) {
                discord_bot::send_bot_command(&self.extra.discord_bot_url, &self.extra.discord_bot_channel, "leave", "");
                ui.ctx.toast(Some(Icon::Check), "Sent leave to Spotirs Bot");
            }
        });
        heading(ui, i18n::tr("Dynamic Bass Boost & Dual Output"));
        let b = self.setting(ui, i18n::tr("Dynamic bass boost"));
        let mut bb = (self.extra.bass_boost as usize).min(3);
        if ui
            .in_rect("bass-boost", b, |ui| {
                ui.add(Segmented::new(&mut bb, &["Off", "Soft", "Punchy", "Deep"]).width(b.width()))
            })
            .changed()
        {
            self.extra.bass_boost = bb as u8;
            let boost = match bb { 1 => 2.5, 2 => 5.0, 3 => 7.5, _ => 0.0 };
            self.extra.eq_gains[0] = boost;
            self.extra.eq_gains[1] = boost * 0.7;
            self.extra.eq_enabled = bb > 0 || self.extra.eq_enabled;
            self.player.equalizer().configure(self.extra.eq_config());
            self.save();
        }
        if self.setting_switch(ui, i18n::tr("Dual output device mirror"), self.extra.dual_output_enabled) {
            self.extra.dual_output_enabled ^= true;
            self.save();
        }
        if self.extra.dual_output_enabled {
            let b = self.setting(ui, "Secondary output device");
            let r = ui.in_rect("secondary-output", b, |ui| {
                ui.add(TextEdit::new(&mut self.extra.secondary_output).hint("Bluetooth speaker / Virtual Cable").width(b.width()))
            });
            if r.focused { self.v.editing = true; }
            if r.changed { self.save(); }
        }
        if self.setting_switch(ui, i18n::tr("Language learning mode (lyrics vocab)"), self.extra.lyrics_learn_mode) {
            self.extra.lyrics_learn_mode ^= true;
            self.save();
        }
        heading(ui, i18n::tr("AI Smart Discovery"));
        let b = self.setting(ui, "Mood / activity prompt");
        let r = ui.in_rect("ai-discovery-in", b, |ui| {
            ui.add(TextEdit::new(&mut self.v.ai_discovery_buf).hint("late night rainy drive turkish rock").width(b.width()))
        });
        if r.focused { self.v.editing = true; }
        if action(ui, i18n::tr("Discover & play"), Icon::Play, true) {
            let q = discord_bot::discovery_query(&self.v.ai_discovery_buf);
            self.v.ai_discovery_status = format!("Searching: {q}");
            let api = self.jobs.api.clone();
            let player = self.player.clone();
            tokio::spawn(async move {
                let pf = Pathfinder::new(api);
                if let Ok(raw) = pf.search_desktop(&q).await {
                    let data = spotirs_core::catalog::parse_search(&raw, &q);
                    if let Some(t) = data.tracks.into_iter().next() {
                        player.send(PlayerCommand::PlayTrack(t));
                    }
                }
            });
            ui.ctx.toast(Some(Icon::Check), &self.v.ai_discovery_status);
        }
        if !self.v.ai_discovery_status.is_empty() {
            para(ui, &self.v.ai_discovery_status);
        }
        heading(ui, i18n::tr("Scrobbling (Last.fm & ListenBrainz)"));
        if self.setting_switch(ui, "ListenBrainz", self.extra.listenbrainz_enabled) {
            self.extra.listenbrainz_enabled ^= true;
            self.save();
        }
        if self.extra.listenbrainz_enabled {
            let b = self.setting(ui, "ListenBrainz User Token");
            let r = ui.in_rect("lb-token", b, |ui| {
                ui.add(
                    TextEdit::new(&mut self.extra.listenbrainz_token)
                        .hint("Paste ListenBrainz token")
                        .width(b.width()),
                )
            });
            if r.focused {
                self.v.editing = true;
            }
            if r.changed {
                self.save();
            }
        }
        if self.setting_switch(ui, "Last.fm", self.extra.lastfm_enabled) {
            self.extra.lastfm_enabled ^= true;
            self.save();
        }
        if self.extra.lastfm_enabled {
            let b = self.setting(ui, "Last.fm API Key");
            let r = ui.in_rect("lfm-key", b, |ui| {
                ui.add(
                    TextEdit::new(&mut self.extra.lastfm_api_key)
                        .hint("API key")
                        .width(b.width()),
                )
            });
            if r.focused {
                self.v.editing = true;
            }
            if r.changed {
                self.save();
            }
            let b = self.setting(ui, "Last.fm API Secret");
            let r = ui.in_rect("lfm-sec", b, |ui| {
                ui.add(
                    TextEdit::new(&mut self.extra.lastfm_api_secret)
                        .hint("Shared secret")
                        .width(b.width()),
                )
            });
            if r.focused {
                self.v.editing = true;
            }
            if r.changed {
                self.save();
            }
            let b = self.setting(ui, "Last.fm Session Key");
            let r = ui.in_rect("lfm-sk", b, |ui| {
                ui.add(
                    TextEdit::new(&mut self.extra.lastfm_session_key)
                        .hint("Session key (sk)")
                        .width(b.width()),
                )
            });
            if r.focused {
                self.v.editing = true;
            }
            if r.changed {
                self.save();
            }
        }
        let scrobble_msg = self.stats.status();
        para(
            ui,
            if !scrobble_msg.is_empty() {
                &scrobble_msg
            } else if self.extra.lastfm_enabled || self.extra.listenbrainz_enabled {
                "Scrobbling active — tracks submit after 50% or 4 minutes."
            } else {
                "Enable Last.fm or ListenBrainz to sync your listening history in real time."
            },
        );
        heading(ui, i18n::tr("OBS / Stream Overlay"));
        if self.setting_switch(
            ui,
            &format!("{} (localhost:{})", i18n::tr("Enable OBS overlay"), self.extra.obs_port),
            self.extra.obs_enabled,
        ) {
            self.extra.obs_enabled ^= true;
            self.obs.sync_config(self.extra.obs_enabled, self.extra.obs_port);
            self.save();
        }
        let b = self.setting(ui, i18n::tr("Overlay port"));
        let pr = ui.in_rect("obs-port", b, |ui| {
            ui.add(
                TextEdit::new(&mut self.v.obs_port_buf)
                    .hint("9999")
                    .width(b.width()),
            )
        });
        if pr.focused {
            self.v.editing = true;
        }
        if pr.changed {
            if let Ok(port) = self.v.obs_port_buf.trim().parse::<u16>() {
                if port >= 1024 {
                    self.extra.obs_port = port;
                    self.obs.sync_config(self.extra.obs_enabled, self.extra.obs_port);
                    self.save();
                }
            }
        }
        let b = self.setting(ui, i18n::tr("Overlay style"));
        let mut os = (self.extra.obs_style as usize).min(3);
        let os_labels = ["Glass", "Minimal", "Vinyl", "Pill"];
        if ui
            .in_rect("obs-style", b, |ui| {
                ui.add(Segmented::new(&mut os, &os_labels).width(b.width()))
            })
            .changed()
        {
            self.extra.obs_style = os as u8;
            self.save();
        }
        let obs_url = self.obs.overlay_url();
        let obs_st = self.obs.status();
        para(
            ui,
            if !obs_st.is_empty() {
                &obs_st
            } else {
                "Add the URL below as an OBS Browser Source (496x180, transparent background)."
            },
        );
        ui.horizontal(|ui| {
            if action(ui, i18n::tr("Copy OBS URL"), Icon::Copy, false) {
                ui.ctx.copy_text(obs_url.clone());
                ui.ctx.toast(Some(Icon::Check), &obs_url);
            }
            if action(ui, i18n::tr("Open overlay preview"), Icon::Link, false) {
                ui.ctx
                    .host_commands
                    .push(rust_glass::context::HostCommand::OpenUrl(obs_url));
            }
        });
        if self.setting_switch(
            ui,
            &format!("Twitch / Kick Song Request Bot (!sr) · queue {}", self.obs.sr_queue_len()),
            self.extra.sr_enabled,
        ) {
            self.extra.sr_enabled ^= true;
            self.obs.sync_sr(self.extra.sr_enabled, &self.extra.sr_blacklist);
            self.save();
        }
        if self.extra.sr_enabled {
            let blb = self.setting(ui, "SR Blacklist (comma-separated)");
            let blr = ui.in_rect("sr-blacklist", blb, |ui| {
                ui.add(
                    TextEdit::new(&mut self.extra.sr_blacklist)
                        .hint("rickroll, artist name, word")
                        .width(blb.width()),
                )
            });
            if blr.focused {
                self.v.editing = true;
            }
            if blr.changed {
                self.obs.sync_sr(self.extra.sr_enabled, &self.extra.sr_blacklist);
                self.save();
            }
            para(
                ui,
                &format!(
                    "Bot command URLs: http://localhost:{}/api/song   ·   http://localhost:{}/api/sr?q=...&user=...",
                    self.extra.obs_port, self.extra.obs_port
                ),
            );
        }
        heading(ui, i18n::tr("System Tray & Global Hotkeys"));
        if self.setting_switch(ui, i18n::tr("Minimize to tray on close"), self.extra.close_to_tray) {
            self.extra.close_to_tray ^= true;
            self.save();
        }
        ui.horizontal(|ui| {
            if action(ui, i18n::tr("Minimize to tray"), Icon::ChevronDown, false) {
                tray::hide_to_tray();
            }
        });
        if self.setting_switch(
            ui,
            i18n::tr("Enable global hotkeys"),
            self.extra.global_hotkeys_enabled,
        ) {
            self.extra.global_hotkeys_enabled ^= true;
            self.v.hotkey_errors =
                hotkeys::apply(self.extra.global_hotkeys_enabled, &self.extra.global_hotkeys);
            self.save();
        }
        if self.extra.global_hotkeys_enabled {
            for hk in hotkeys::HotkeyAction::ALL {
                let key = hk.key();
                let hb = self.setting(ui, i18n::tr(hk.label()));
                let entry = self
                    .extra
                    .global_hotkeys
                    .entry(key.to_string())
                    .or_insert_with(|| hk.default_combo().to_string());
                let hr = ui.in_rect(format!("hk-{key}"), hb, |ui| {
                    ui.add(
                        TextEdit::new(entry)
                            .hint(hk.default_combo())
                            .width(hb.width()),
                    )
                });
                if hr.focused {
                    self.v.editing = true;
                }
            }
            ui.horizontal(|ui| {
                if action(ui, i18n::tr("Apply hotkeys"), Icon::Check, false) {
                    self.v.hotkey_errors =
                        hotkeys::apply(self.extra.global_hotkeys_enabled, &self.extra.global_hotkeys);
                    self.save();
                    if self.v.hotkey_errors.is_empty() {
                        ui.ctx.toast(Some(Icon::Check), i18n::tr("Hotkeys updated"));
                    } else {
                        ui.ctx.toast(Some(Icon::Warning), &self.v.hotkey_errors[0]);
                    }
                }
                if action(ui, i18n::tr("Reset defaults"), Icon::Repeat, false) {
                    self.extra.global_hotkeys = hotkeys::default_bindings();
                    self.v.hotkey_errors =
                        hotkeys::apply(self.extra.global_hotkeys_enabled, &self.extra.global_hotkeys);
                    self.save();
                    ui.ctx.toast(Some(Icon::Check), i18n::tr("Hotkeys reset"));
                }
            });
            for err in &self.v.hotkey_errors {
                para(ui, err);
            }
        }
        heading(ui, i18n::tr("Listen Together"));
        let room_mode = self.room.mode();
        let nb = self.setting(ui, i18n::tr("Display name"));
        let nr = ui.in_rect("room-name", nb, |ui| {
            ui.add(
                TextEdit::new(&mut self.v.room_name_buf)
                    .hint("Listener")
                    .width(nb.width()),
            )
        });
        if nr.focused {
            self.v.editing = true;
        }
        let rpb = self.setting(ui, i18n::tr("Room port"));
        let rpr = ui.in_rect("room-port", rpb, |ui| {
            ui.add(
                TextEdit::new(&mut self.v.room_port_buf)
                    .hint("9998")
                    .width(rpb.width()),
            )
        });
        if rpr.focused {
            self.v.editing = true;
        }
        if rpr.changed {
            if let Ok(port) = self.v.room_port_buf.trim().parse::<u16>() {
                if port >= 1024 {
                    self.extra.room_port = port;
                    self.save();
                }
            }
        }
        if room_mode == listen_together::RoomMode::Idle {
            let tb = self.setting(ui, i18n::tr("Room link or host:port"));
            let tr = ui.in_rect("room-target", tb, |ui| {
                ui.add(
                    TextEdit::new(&mut self.v.room_target_buf)
                        .hint("spotirs://join/192.168.1.10:9998/SP-1234")
                        .width(tb.width()),
                )
            });
            if tr.focused {
                self.v.editing = true;
            }
            let rcb = self.setting(ui, i18n::tr("Room code"));
            let rcr = ui.in_rect("room-code", rcb, |ui| {
                ui.add(
                    TextEdit::new(&mut self.v.room_code_buf)
                        .hint("SP-1234")
                        .width(rcb.width()),
                )
            });
            if rcr.focused {
                self.v.editing = true;
            }
            ui.horizontal(|ui| {
                if action(ui, i18n::tr("Host room"), Icon::Devices, true) {
                    let display = if self.v.room_name_buf.trim().is_empty() {
                        "Host"
                    } else {
                        self.v.room_name_buf.trim()
                    };
                    self.room.host(self.extra.room_port, display);
                    ui.ctx.toast(
                        Some(Icon::Check),
                        &format!("Room {} started", self.room.room_code()),
                    );
                }
                if action(ui, i18n::tr("Join room"), Icon::Link, false) {
                    let target = self.v.room_target_buf.clone();
                    let code = self.v.room_code_buf.clone();
                    let name = self.v.room_name_buf.clone();
                    if let Err(err) = self.room.join(&target, &code, &name) {
                        ui.ctx.toast(Some(Icon::Warning), err);
                    }
                }
            });
        } else {
            let status = self.room.status();
            let invite = self.room.invite_link();
            let peers = self.room.peers();
            para(
                ui,
                &format!(
                    "{status}  ·  {} ({})",
                    i18n::tr("Peers"),
                    peers.join(", ")
                ),
            );
            ui.horizontal(|ui| {
                if action(ui, i18n::tr("Copy invite link"), Icon::Copy, false) {
                    ui.ctx.copy_text(invite.clone());
                    ui.ctx.toast(Some(Icon::Check), &invite);
                }
                if action(ui, i18n::tr("Leave room"), Icon::Close, false) {
                    self.room.leave();
                    ui.ctx.toast(Some(Icon::Check), i18n::tr("Left room"));
                }
            });
            let chat_lines = self.room.chat();
            let start = chat_lines.len().saturating_sub(6);
            for line in &chat_lines[start..] {
                para(ui, &format!("{}: {}", line.sender, line.text));
            }
            let cb = self.setting(ui, i18n::tr("Chat message"));
            let cr = ui.in_rect("room-chat", cb, |ui| {
                ui.add(
                    TextEdit::new(&mut self.v.room_chat_buf)
                        .hint(i18n::tr("Say something..."))
                        .width(cb.width()),
                )
            });
            if cr.focused {
                self.v.editing = true;
            }
            if action(ui, i18n::tr("Send"), Icon::Play, false) {
                let text = std::mem::take(&mut self.v.room_chat_buf);
                self.room.send_chat(&text);
            }
        }
        heading(ui, i18n::tr("Track Notes & Ratings"));
        if let Some(cur) = self.audio.now_playing.clone() {
            if self.v.note_uri_loaded != cur.uri {
                let meta = self.v.track_notes.get(&cur.uri);
                self.v.note_uri_loaded = cur.uri.clone();
                self.v.note_buf = meta.note;
                self.v.note_tags_buf = meta.tags.join(", ");
            }
            let cur_rating = self.v.track_notes.get(&cur.uri).rating;
            let rb = self.setting(ui, &format!("{} — {cur_rating}/5", cur.title));
            let star_w = 32.;
            let star_gap = 4.;
            let total_sw = 5. * star_w + 4. * star_gap;
            let sx0 = rb.right() - total_sw;
            for s in 1u8..=5 {
                let sb = rect(sx0 + (s as f32 - 1.) * (star_w + star_gap), rb.center().y - 15., star_w, 30.);
                let filled = s <= cur_rating;
                let (sr, sh) = hit(ui, ("track-star", s), sb, &format!("{s}/5"));
                let mut sp = ui.painter();
                sp.fill(sb, 8., Color::white(if filled { 0.14 } else { 0.04 + sh * 0.06 }));
                sp.stroke(sb, 8., 1.0, if filled { Color::hex(0xfbbf24).fade(0.55) } else { Color::white(0.10) });
                drop(sp);
                text(
                    ui,
                    sub(sb, 9., 6., 18., 18.),
                    if filled { "★" } else { "☆" },
                    16.0,
                    Weight::Bold,
                    if filled { Color::hex(0xfbbf24) } else { MUTED },
                );
                if sr.clicked() {
                    let next = if cur_rating == s { 0 } else { s };
                    self.v.track_notes.set_rating(&cur.uri, next);
                    self.v.track_notes.save();
                }
            }
            let nb = self.setting(ui, i18n::tr("Personal note"));
            let nr = ui.in_rect("track-note", nb, |ui| {
                ui.add(TextEdit::new(&mut self.v.note_buf).hint("Memory, mood, timestamp...").width(nb.width()))
            });
            if nr.focused { self.v.editing = true; }
            if nr.changed {
                self.v.track_notes.set_note(&cur.uri, &self.v.note_buf);
                self.v.track_notes.save();
            }
            let tb = self.setting(ui, i18n::tr("Tags (comma-separated)"));
            let tr = ui.in_rect("track-tags", tb, |ui| {
                ui.add(TextEdit::new(&mut self.v.note_tags_buf).hint("chill, workout, 90s").width(tb.width()))
            });
            if tr.focused { self.v.editing = true; }
            if tr.changed {
                self.v.track_notes.set_tags_csv(&cur.uri, &self.v.note_tags_buf);
                self.v.track_notes.save();
            }
        } else {
            para(ui, "Play any track to add a 1–5 star rating, personal note, or tags.");
        }
        heading(ui, i18n::tr("Playlist Import (M3U / PLS / XSPF / YTM / Apple)"));
        let ib = self.setting(ui, i18n::tr("Paste playlist content"));
        let ir = ui.in_rect("playlist-import-buf", ib, |ui| {
            ui.add(TextEdit::new(&mut self.v.import_text_buf).hint("#EXTINF:... or JSON / TSV").width(ib.width()))
        });
        if ir.focused { self.v.editing = true; }
        ui.horizontal(|ui| {
            if action(ui, i18n::tr("Parse playlist"), Icon::Plus, false) {
                let entries = playlist_import::parse_playlist_text("import", &self.v.import_text_buf);
                self.v.import_status = format!("Parsed {} track entries.", entries.len());
                ui.ctx.toast(Some(Icon::Check), &self.v.import_status);
            }
            if action(ui, i18n::tr("Fetch MusicBrainz metadata"), Icon::Link, false) {
                if let Some(t) = self.audio.now_playing.clone() {
                    let artist = t.artist_names.clone();
                    let title = t.title.clone();
                    std::thread::spawn(move || {
                        let _ = metadata_fetch::fetch_metadata(&artist, &title);
                    });
                    ui.ctx.toast(Some(Icon::Check), "Querying MusicBrainz / Cover Art Archive...");
                }
            }
        });
        if !self.v.import_status.is_empty() {
            para(ui, &self.v.import_status);
        }
        heading(ui, i18n::tr("Smart Lights & Integrations"));
        if self.setting_switch(ui, "WLED / Home Assistant / Hue color sync", self.extra.smart_light_enabled) {
            self.extra.smart_light_enabled ^= true;
            self.save();
        }
        if self.extra.smart_light_enabled {
            let lb = self.setting(ui, "Endpoint URL");
            let lr = ui.in_rect("smart-light-url", lb, |ui| {
                ui.add(TextEdit::new(&mut self.extra.smart_light_url).hint("http://wled.local/json/state").width(lb.width()))
            });
            if lr.focused { self.v.editing = true; }
            if lr.changed { self.save(); }
        }
        para(
            ui,
            &format!(
                "Stream Deck API: http://localhost:{}/api/control?cmd=toggle  ·  Waybar JSON: http://localhost:{}/api/waybar",
                self.extra.obs_port, self.extra.obs_port
            ),
        );
        if action(ui, i18n::tr("Export anonymized debug bundle"), Icon::Download, false) {
            let summary = format!(
                "theme={}\nicon={}\nobs_enabled={}\nroom_mode={:?}\nlang={}\n",
                self.extra.theme_preset,
                self.extra.app_icon,
                self.extra.obs_enabled,
                self.room.mode(),
                self.extra.lang
            );
            match diagnostics::export_debug_bundle(&summary) {
                Ok(p) => ui.ctx.toast(Some(Icon::Check), &format!("Saved {}", p.file_name().and_then(|s| s.to_str()).unwrap_or("debug.txt"))),
                Err(e) => ui.ctx.toast(Some(Icon::Warning), &e),
            }
        }
        heading(ui, i18n::tr("Concerts & Events"));
        let cb = self.setting(ui, i18n::tr("Your city"));
        let cr = ui.in_rect("concert-city", cb, |ui| {
            ui.add(
                TextEdit::new(&mut self.extra.concert_city)
                    .hint("Istanbul")
                    .width(cb.width()),
            )
        });
        if cr.focused {
            self.v.editing = true;
        }
        if cr.changed {
            self.save();
        }
        if action(ui, i18n::tr("Find artist concerts"), Icon::Link, false) {
            let artist = self
                .audio
                .now_playing
                .as_ref()
                .map(|t| t.artist_names.as_str())
                .unwrap_or("music");
            let url = taste_match::concert_search_url(artist, &self.extra.concert_city);
            ui.ctx
                .host_commands
                .push(rust_glass::context::HostCommand::OpenUrl(url));
        }
        heading(ui, i18n::tr("Playlist Backups"));
        ui.horizontal(|ui| {
            if action(ui, i18n::tr("Backup all playlists"), Icon::Download, false) {
                self.backup_all_playlists_now(ui.ctx);
            }
            if action(ui, i18n::tr("Restore backup"), Icon::Plus, false) {
                self.jobs.pick_backup_file();
            }
            if action(ui, i18n::tr("Backups"), Icon::Folder, false) {
                let dir = playlist_tools::backups_dir();
                let _ = std::fs::create_dir_all(&dir);
                native::open_folder(&dir);
            }
        });
        ui.horizontal(|ui| {
            if action(ui, "Export .spotirs-profile", Icon::Download, false) {
                let stats_p = spotirs_core::user_data::data_dir().join("stats.json");
                match profile_sync::export_profile(&self.extra, Some(stats_p)) {
                    Ok(p) => {
                        let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("profile");
                        ui.ctx.toast(Some(Icon::Check), &format!("Exported {name}"));
                    }
                    Err(e) => ui.ctx.toast(Some(Icon::Warning), &e),
                }
            }
            if action(ui, "Import latest .spotirs-profile", Icon::Plus, false) {
                match profile_sync::import_latest_profile() {
                    Ok(pkg) => {
                        self.extra = pkg.extras;
                        self.player.equalizer().configure(self.extra.eq_config());
                        self.obs.sync_config(self.extra.obs_enabled, self.extra.obs_port);
                        self.save();
                        ui.ctx.toast(Some(Icon::Check), "Profile restored");
                    }
                    Err(e) => ui.ctx.toast(Some(Icon::Warning), &e),
                }
            }
            if action(ui, "Profiles folder", Icon::Folder, false) {
                let dir = profile_sync::profiles_dir();
                let _ = std::fs::create_dir_all(&dir);
                native::open_folder(&dir);
            }
        });
        heading(ui, i18n::tr("Storage"));
        let a = self.setting(ui, i18n::tr("Cache limit after restart"));
        let limits = [128, 256, 512, 1024, 2048];
        let mut i = limits
            .iter()
            .position(|v| *v == self.prefs.audio_cache_limit_mb)
            .unwrap_or(2);
        if ui
            .in_rect("limit", a, |ui| {
                ui.add(Segmented::new(&mut i, &["128", "256", "512", "1G", "2G"]).width(a.width()))
            })
            .changed()
        {
            self.prefs.audio_cache_limit_mb = limits[i]
        }
        ui.horizontal(|ui| {
            if action(
                ui,
                &format!(
                    "{}  ·  {} MB",
                    i18n::tr("Clear cache"),
                    self.v.cache_bytes.unwrap_or(0) / 1048576
                ),
                Icon::Trash,
                false,
            ) {
                self.popup(ui.ctx, Menu::Clear)
            }
            if action(ui, i18n::tr("Local Files"), Icon::Folder, false) {
                self.go(Route::Files)
            }
        });
        heading(ui, i18n::tr("About Spotirs"));
        para(ui,"Space   Play / pause        Ctrl + ← / →   Previous / next        Ctrl + F   Search        L   Lyrics        Q   Queue        F11   Full screen        Esc   Close");
        let about = format!(
            "Spotirs {} is independent of Spotify AB. PlayPlay resources by SpotiRip-Lossless, CC BY-NC-SA 4.0.",
            updater::CURRENT_VERSION
        );
        para(ui, &about);
        let u = row(ui, 42.);
        text(
            ui,
            sub(u, 2., 0., u.width() - 180., 42.),
            &self.updater.summary(),
            14.,
            Weight::Medium,
            MUTED,
        );
        if pill(
            ui,
            "check-update",
            sub(u, u.width() - 176., 2., 176., 38.),
            i18n::tr("Check for updates"),
            Some(Icon::Download),
            false,
        ) {
            self.updater.check_now();
        }
        #[cfg(windows)]
        crate::setup::portable_action(ui, &mut self.setup_child);
        ui.hyperlink(
            "View license",
            "https://creativecommons.org/licenses/by-nc-sa/4.0/",
        );
    }
    fn setting(&self, ui: &mut Ui, label: &str) -> Rect {
        let stacked = ui.available().width() < 500.;
        let h = if stacked { 82. } else { 48. };
        let a = row(ui, h);
        let w = a.width();
        let size = (w * 0.47).min(266.);
        let st = theme::live();
        let cr = theme::corner(13.);
        let mut p = ui.painter();
        p.fill(
            a,
            cr,
            if st.light {
                Color::black(0.05)
            } else {
                st.surface_tint
                    .lerp(Color::WHITE, 0.06)
                    .fade((st.surface_alpha * 0.42).clamp(0.08, 0.55))
            },
        );
        p.stroke(a, cr, 0.8, st.border_tint.fade((st.border_alpha * 0.65).clamp(0.05, 0.30)));
        drop(p);
        if stacked {
            text(
                ui,
                sub(a, 14., 8., (w - 28.).max(80.), 28.),
                label,
                14.5,
                Weight::Medium,
                WHITE,
            );
            sub(a, 14., 40., (w - 28.).max(100.), 34.)
        } else {
            text(
                ui,
                sub(a, 15., 0., w - size - 35., 48.),
                label,
                15.,
                Weight::Medium,
                WHITE,
            );
            sub(a, w - size - 14., 7., size, 34.)
        }
    }
    fn setting_switch(&self, ui: &mut Ui, label: &str, mut value: bool) -> bool {
        let a = self.setting(ui, label);
        ui.in_rect(label, sub(a, a.width() - 56., 1., 56., 32.), |ui| {
            ui.add(Toggle::new(&mut value).scale(0.86))
        })
        .changed()
    }
}
