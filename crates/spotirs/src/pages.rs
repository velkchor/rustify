use super::*;
use changes::Change;
use menus::Menu;
const SEARCH_FILTERS: &[&str] = &[
    "All",
    "Tracks",
    "Albums",
    "Playlists",
    "Profiles",
    "Artists",
    "Podcasts & Shows",
    "Audiobooks",
    "Authors",
];
impl Desk {
    fn search_filters(&mut self, ui: &mut Ui) {
        let full = ui.available_width();
        let gap = 8.;
        let mut lines: Vec<Vec<(usize, f32)>> = Vec::new();
        let mut line = Vec::new();
        let mut used = 0.;
        for (i, key) in SEARCH_FILTERS.iter().enumerate() {
            let label = i18n::tr(key);
            let w = ui.ctx.measure(label, 13.5, Weight::Semibold).x + 26.;
            if !line.is_empty() && used + w > full {
                lines.push(std::mem::take(&mut line));
                used = 0.;
            }
            used += w + gap;
            line.push((i, w));
        }
        if !line.is_empty() {
            lines.push(line);
        }
        for line in lines {
            let r = row(ui, 34.);
            let mut x = r.left();
            for (i, w) in line {
                let b = rect(x, r.top() + 1., w, 32.);
                if pill(
                    ui,
                    ("search-filter", i),
                    b,
                    i18n::tr(SEARCH_FILTERS[i]),
                    None,
                    self.v.search_filter == i,
                ) {
                    self.v.search_filter = i;
                }
                x += w + gap;
            }
        }
        ui.space(2.);
    }
    pub fn page(&mut self, ui: &mut Ui, p: Option<&Page>) {
        if self.route == Route::Settings {
            self.settings(ui);
            return;
        }
        if self.route == Route::Stats {
            self.stats_page(ui);
            return;
        }
        let Some(p) = p else {
            if let Some(err) = self.errors.get(&self.route) {
                empty(ui, Icon::Wifi, i18n::tr("Couldn’t open this page"), err);
                if action(ui, i18n::tr("Try again"), Icon::Repeat, true) {
                    self.reload(self.route.clone())
                }
            } else if matches!(self.route, Route::Home(_)) {
                if let Some(prev) = self.v.home_prev.clone() {
                    self.home_header(ui, &prev);
                    let area = row(ui, 420.);
                    spinner(ui, area.center(), 1.);
                } else {
                    loading(ui)
                }
            } else {
                loading(ui)
            }
            return;
        };
        match p {
            Page::Home(h) => self.home(ui, h),
            Page::Podcasts(hub) => self.podcasts_page(ui, hub),
            Page::Browse(cards) => {
                title(ui, i18n::tr("Search"));
                heading(ui, i18n::tr("Browse all"));
                let cols = (ui.available_width() / 220.).floor().max(2.) as usize;
                for chunk in cards.chunks(cols) {
                    let a = row(ui, 104.);
                    if !a.intersects(&ui.clip) {
                        continue;
                    }
                    let w = (a.width() + 12.) / cols as f32 - 12.;
                    for (i, c) in chunk.iter().enumerate() {
                        let b = sub(a, i as f32 * (w + 12.), 0., w, 104.);
                        let (r, h) = hit(ui, (&c.uri, &c.title), b, &c.title);
                        let col = Color::hex(c.color);
                        ui.painter().gradient(
                            b,
                            20.,
                            col.lerp(WHITE, 0.12 * h),
                            col.lerp(INK, 0.65),
                            vec2(0.6, 1.),
                        );
                        self.cover(
                            ui,
                            sub(b, w - 79., 19., 66., 66.),
                            &c.art,
                            false,
                            Icon::Music,
                        );
                        text(
                            ui,
                            sub(b, 14., 8., w - 96., 44.),
                            &c.title,
                            18.,
                            Weight::Bold,
                            WHITE,
                        );
                        if r.clicked() {
                            self.go(Route::Search(c.title.clone()))
                        }
                    }
                }
            }
            Page::Search(s, _spoken) => {
                self.search_filters(ui);
                let filter = self.v.search_filter.min(SEARCH_FILTERS.len() - 1);
                let mut any = false;
                match filter {
                    0 => {
                        if let Some(top) = &s.top {
                            any = true;
                            heading(ui, i18n::tr("Top result"));
                            let a = row(ui, 94.);
                            match top {
                                TopResult::Card(c) => self.quick(ui, a, c),
                                TopResult::Track(t) => self.quick(ui, a, &as_card(t)),
                            }
                        }
                        if !s.tracks.is_empty() {
                            any = true;
                            heading(ui, i18n::tr("Songs"));
                            self.tracks(ui, "Search", "", &s.tracks, None, Some(5))
                        }
                        for (n, (label, cards)) in [
                            (i18n::tr("Podcasts & Shows"), &s.podcasts),
                            (i18n::tr("Episodes"), &s.episodes),
                            (i18n::tr("Audiobooks"), &s.audiobooks),
                            (i18n::tr("Artists"), &s.artists),
                            (i18n::tr("Albums"), &s.albums),
                            (i18n::tr("Playlists"), &s.playlists),
                            (i18n::tr("Profiles"), &s.profiles),
                            (i18n::tr("Authors"), &s.authors),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            if !cards.is_empty() {
                                any = true;
                                self.shelf(ui, label, cards, n + 1)
                            }
                        }
                        if s.tracks.len() > 5 {
                            heading(ui, i18n::tr("All songs"));
                            self.tracks(ui, "Search", "", &s.tracks, None, None)
                        }
                    }
                    1 => {
                        if s.tracks.is_empty() {
                            empty(
                                ui,
                                Icon::Search,
                                "No tracks found",
                                "Try another filter or query.",
                            )
                        } else {
                            any = true;
                            heading(ui, &format!("{}  ·  {}", i18n::tr("Tracks"), s.tracks.len()));
                            self.tracks(ui, "Search", "", &s.tracks, None, None)
                        }
                    }
                    2 => {
                        any = !s.albums.is_empty();
                        self.shelf(ui, &format!("{}  ·  {}", i18n::tr("Albums"), s.albums.len()), &s.albums, 1)
                    }
                    3 => {
                        any = !s.playlists.is_empty();
                        self.shelf(ui, "Playlists", &s.playlists, 2)
                    }
                    4 => {
                        any = !s.profiles.is_empty();
                        self.shelf(ui, "Profiles", &s.profiles, 3)
                    }
                    5 => {
                        any = !s.artists.is_empty();
                        self.shelf(ui, "Artists", &s.artists, 4)
                    }
                    6 => {
                        any = !s.podcasts.is_empty() || !s.episodes.is_empty();
                        self.shelf(ui, "Podcasts & shows", &s.podcasts, 5);
                        self.shelf(ui, "Episodes", &s.episodes, 6)
                    }
                    7 => {
                        any = !s.audiobooks.is_empty();
                        self.shelf(ui, "Audiobooks", &s.audiobooks, 7)
                    }
                    _ => {
                        any = !s.authors.is_empty();
                        self.shelf(ui, "Authors", &s.authors, 8)
                    }
                }
                if !any && filter != 0 {
                    if filter == 2
                        || filter == 3
                        || filter == 4
                        || filter == 5
                        || filter == 6
                        || filter == 7
                        || filter == 8
                    {
                        let label = SEARCH_FILTERS[filter];
                        empty(
                            ui,
                            Icon::Search,
                            &format!("No results in {label}"),
                            "Try another filter or query.",
                        )
                    }
                }
                if filter == 0
                    && !any
                    && s.top.is_none()
                    && s.tracks.is_empty()
                    && s.artists.is_empty()
                    && s.albums.is_empty()
                    && s.playlists.is_empty()
                    && s.profiles.is_empty()
                    && s.podcasts.is_empty()
                    && s.audiobooks.is_empty()
                    && s.episodes.is_empty()
                    && s.authors.is_empty()
                {
                    empty(
                        ui,
                        Icon::Search,
                        "No results",
                        "Try another title or paste a Spotify link.",
                    )
                }
            }
            Page::Library(l) => self.library_page(ui, l),
            Page::List(l) => {
                let liked = l.uri == LIKED || self.route.uri() == LIKED;
                let owner_lbl = if l.owner == "You" {
                    i18n::tr("You")
                } else {
                    l.owner.as_str()
                };
                let meta = format!(
                    "{}   ·   {} {}   ·   {}",
                    owner_lbl,
                    l.total_tracks,
                    i18n::tr("songs"),
                    i18n::fmt_duration_long(l.total_ms)
                );
                self.hero(
                    ui,
                    if liked { "Collection" } else { "Playlist" },
                    if liked {
                        i18n::tr("Liked Songs")
                    } else {
                        &l.title
                    },
                    &meta,
                    &l.art,
                    false,
                    false,
                    liked,
                );
                if !liked {
                    self.description(ui, &l.description)
                }
                self.controls(
                    ui,
                    &l.title,
                    &l.uri,
                    &l.tracks,
                    if liked {
                        None
                    } else {
                        Some(LibraryKind::Playlist)
                    },
                    &l.art,
                    l.owner == "You",
                );
                self.playlist_tools_bar(ui, l, liked);
                if !liked
                    && l.owner != "You"
                    && !l.owner.is_empty()
                    && l.owner != "Unknown"
                    && ui
                        .link(&format!("{}  ·  {}", i18n::tr("View owner"), l.owner))
                        .clicked()
                {
                    self.go(Route::User(format!("spotify:user:{}", l.owner)))
                }
                self.tracks(
                    ui,
                    &l.title,
                    &l.uri,
                    &l.tracks,
                    (!liked && l.owner == "You").then_some(l),
                    None,
                )
            }
            Page::Album(a) => {
                self.hero(
                    ui,
                    "Album",
                    &a.title,
                    &format!(
                        "{}   ·   {}   ·   {} {}   ·   {}",
                        a.artist_names,
                        a.year,
                        a.tracks.len(),
                        i18n::tr("songs"),
                        i18n::fmt_duration_long(a.total_ms)
                    ),
                    &a.art,
                    false,
                    false,
                    false,
                );
                self.controls(
                    ui,
                    &a.title,
                    &a.uri,
                    &a.tracks,
                    Some(LibraryKind::Album),
                    &a.art,
                    false,
                );
                if !a.artists.is_empty() {
                    let ar = row(ui, 24.);
                    let mut targets = Vec::new();
                    let hit = artist_links(
                        ui,
                        ui.make_id(("album-artists", &a.uri)),
                        ar,
                        &a.artists,
                        &a.artist_names,
                        14.,
                        Weight::Medium,
                        MUTED,
                        &mut targets,
                    );
                    for (rect, artist) in targets {
                        self.v
                            .right_targets
                            .push((rect, Menu::artist(artist)));
                    }
                    if let Some(hit) = hit {
                        if hit.secondary {
                            self.popup(ui.ctx, Menu::artist(hit.artist));
                        } else {
                            self.open(ui.ctx, &hit.artist.uri);
                        }
                    }
                }
                self.tracks(ui, &a.title, &a.uri, &a.tracks, None, None);
                para(ui, &a.copyright)
            }
            Page::Artist(a) => {
                self.hero(
                    ui,
                    "Artist",
                    &a.name,
                    &format!(
                        "{} {}   ·   {} {}",
                        format_count(a.monthly_listeners),
                        i18n::tr("monthly listeners"),
                        format_count(a.followers),
                        i18n::tr("followers"),
                    ),
                    &a.art,
                    true,
                    a.verified,
                    false,
                );
                self.controls(
                    ui,
                    &a.name,
                    &a.uri,
                    &a.top_tracks,
                    Some(LibraryKind::Artist),
                    &a.art,
                    false,
                );
                heading(ui, i18n::tr("Popular"));
                self.tracks(ui, &a.name, &a.uri, &a.top_tracks, None, None);
                self.shelf(ui, i18n::tr("Albums"), &a.albums, 0);
                self.shelf(ui, "Singles & EPs", &a.singles, 1);
                if !a.bio.is_empty() {
                    heading(ui, i18n::tr("About"));
                    para(ui, &strip_html(&a.bio))
                }
            }
            Page::Track(t) => {
                self.hero(
                    ui,
                    "Song",
                    &t.title,
                    &t.artist_names,
                    &t.art,
                    false,
                    false,
                    false,
                );
                self.controls(
                    ui,
                    &t.title,
                    &t.uri,
                    std::slice::from_ref(t),
                    None,
                    &t.art,
                    false,
                );
                self.tracks(ui, &t.title, &t.uri, std::slice::from_ref(t), None, None)
            }
            Page::Show(s, tracks) => {
                let a = &s.show;
                let book = a.is_audiobook;
                self.hero(
                    ui,
                    if book { "Audiobook" } else { "Podcast" },
                    &a.name,
                    &a.publisher,
                    &a.art,
                    false,
                    false,
                    false,
                );
                self.description(ui, &a.description);
                self.media_mode(ui);
                if self.v.video == 0 {
                    self.controls(
                        ui,
                        &a.name,
                        &a.uri,
                        tracks,
                        Some(if book {
                            LibraryKind::Audiobook
                        } else {
                            LibraryKind::Show
                        }),
                        &a.art,
                        false,
                    )
                }
                heading(
                    ui,
                    &format!(
                        "{}  ·  {}",
                        if book { "Chapters" } else { "Episodes" },
                        s.total_episodes
                    ),
                );
                for (i, e) in s.episodes.iter().enumerate() {
                    let b = row(ui, 82.);
                    if !ui.clip.intersects(&b) {
                        continue;
                    }
                    if let Some(track) = tracks.get(i) {
                        self.v
                            .right_targets
                            .push((b, Menu::track(track.clone(), None)));
                    }
                    let (r, h) = hit(ui, &e.uri, b, &e.name);
                    surface(ui, b, 18., h);
                    self.cover(ui, sub(b, 9., 9., 64., 64.), &e.art, false, Icon::Mic);
                    text(
                        ui,
                        sub(b, 90., 10., b.width() - 162., 29.),
                        &e.name,
                        16.,
                        Weight::Semibold,
                        WHITE,
                    );
                    text(
                        ui,
                        sub(b, 90., 42., b.width() - 162., 24.),
                        &format!(
                            "{}   ·   {}   {}",
                            e.release_date.split('T').next().unwrap_or(""),
                            format_duration_long(e.duration_ms),
                            if e.is_video { "Audio + video" } else { "" }
                        ),
                        13.,
                        Weight::Regular,
                        MUTED,
                    );
                    if self.v.video == 0
                        && play(
                            ui,
                            ("play", i),
                            sub(b, b.width() - 57., 21., 40., 40.),
                            self.playing(&e.uri),
                            false,
                        )
                    {
                        self.play_index(&a.name, &a.uri, tracks, i)
                    }
                    if r.clicked() {
                        self.open(ui.ctx, &e.uri)
                    }
                    if r.secondary_clicked {
                        self.popup(ui.ctx, Menu::track(tracks[i].clone(), None))
                    }
                }
                self.paging(ui, s.next_offset, 40);
            }
            Page::Episode(e) => {
                self.hero(
                    ui,
                    "Episode / Chapter",
                    &e.name,
                    &format!(
                        "{}   ·   {}",
                        e.show_name,
                        format_duration_long(e.duration_ms)
                    ),
                    &e.art,
                    false,
                    false,
                    false,
                );
                if ui.link(&e.show_name).clicked() {
                    self.open(ui.ctx, &e.show_uri)
                }
                self.media_mode(ui);
                if self.v.video == 0 {
                    let t = e.as_track();
                    ui.horizontal(|ui| {
                        if action(
                            ui,
                            if self.playing(&e.uri) {
                                "Pause"
                            } else {
                                "Play audio"
                            },
                            if self.playing(&e.uri) {
                                Icon::Pause
                            } else {
                                Icon::Play
                            },
                            true,
                        ) {
                            if self.current(&e.uri) {
                                self.toggle()
                            } else {
                                self.single(&t)
                            }
                        }
                        if action(ui, "Add to queue", Icon::Queue, false) {
                            self.queue_track_active(&t, false);
                            ui.ctx.toast(Some(Icon::Check), "Added to queue")
                        }
                    });
                    if self.current(&e.uri) {
                        let b = row(ui, 36.);
                        self.progress(ui, b)
                    }
                    if !e.playable {
                        para(
                            ui,
                            "Access to this title may require a separate purchase or subscription.",
                        )
                    }
                }
                para(ui, &strip_html(&e.description))
            }
            Page::Recent(s) => {
                title(ui, i18n::tr("Recents"));
                for (n, item) in s.items.iter().enumerate() {
                    let a = row(ui, 63.);
                    if !a.intersects(&ui.clip) {
                        continue;
                    }
                    let menu = if item.kind == EntityKind::Artist
                        || item.uri.starts_with("spotify:artist:")
                    {
                        Menu::artist(ArtistRef {
                            uri: item.uri.clone(),
                            name: item.title.clone(),
                        })
                    } else {
                        Menu::Details(item.uri.clone(), item.title.clone(), false)
                    };
                    self.v.right_targets.push((a, menu.clone()));
                    let (r, h) = hit(ui, ("recent", n), a, &item.title);
                    ui.painter().fill(a, 14., Color::white(0.08 * h));
                    self.cover(
                        ui,
                        sub(a, 6., 6., 51., 51.),
                        &item.art,
                        item.kind == EntityKind::Artist,
                        Icon::Music,
                    );
                    text(
                        ui,
                        sub(a, 72., 4., a.width() - 260., 28.),
                        &item.title,
                        16.,
                        Weight::Semibold,
                        WHITE,
                    );
                    text(
                        ui,
                        sub(a, 72., 32., a.width() - 260., 22.),
                        &item.subtitle,
                        14.,
                        Weight::Regular,
                        MUTED,
                    );
                    text(
                        ui,
                        sub(a, a.width() - 171., 0., 106., 63.),
                        item.added_at.split('T').next().unwrap_or(""),
                        13.,
                        Weight::Medium,
                        MUTED,
                    );
                    if play(
                        ui,
                        ("recent-play", n),
                        sub(a, a.width() - 47., 12., 38., 38.),
                        self.playing(&item.uri),
                        false,
                    ) {
                        self.play_route(ui.ctx, Route::item(&item.uri))
                    }
                    if r.clicked() {
                        self.open(ui.ctx, &item.uri)
                    }
                    if r.secondary_clicked {
                        self.popup(ui.ctx, menu)
                    }
                }
                self.paging(ui, s.next_offset, 50)
            }
            Page::Downloads(idx) => self.downloads_page(ui, idx),
            Page::Files(ts) => self.files(ui, ts),
            Page::Profile(user) => {
                let uri = if !user.uri.is_empty() && user.uri.starts_with("spotify:user:") {
                    user.uri.clone()
                } else if !user.username.is_empty() {
                    format!("spotify:user:{}", user.username)
                } else {
                    String::new()
                };
                if !uri.is_empty() {
                    self.go(Route::User(uri));
                } else {
                    loading(ui);
                }
            }
            Page::User(p) => self.user_page(ui, p),
            _ => (),
        }
    }
    fn user_page(&mut self, ui: &mut Ui, p: &UserProfileView) {
        let w = ui.available_width();
        let z = (w * 0.17).clamp(118., 178.);
        let hero = row(ui, z + 16.);
        if hero.intersects(&ui.clip) {
            let pic = rect(hero.left() + 3., hero.top() + 4., z, z);
            self.cover(ui, pic, &p.image, true, Icon::User);
            let x = pic.right() + 26.;
            let iw = (hero.right() - x).max(120.);
            text(
                ui,
                rect(x, pic.top(), iw, 22.),
                &i18n::tr_str("PROFILE"),
                12.,
                Weight::Bold,
                ACCENT,
            );
            let name = if p.display_name.is_empty() {
                p.username.as_str()
            } else {
                p.display_name.as_str()
            };
            text(
                ui,
                rect(x, pic.top() + 23., iw, 54.),
                name,
                38.,
                Weight::Bold,
                WHITE,
            );
            text(
                ui,
                rect(x, pic.top() + 80., iw, 24.),
                &format!(
                    "{} {}   ·   {} {}   ·   {} {}",
                    format_count(
                        p.total_public_playlists
                            .max(p.public_playlists.len() as u64)
                    ),
                    i18n::tr("public playlists"),
                    format_count(p.followers),
                    i18n::tr("followers"),
                    format_count(p.following),
                    i18n::tr("following"),
                ),
                14.5,
                Weight::Medium,
                MUTED,
            );
            let mut extra = String::new();
            if !p.pronouns.is_empty() {
                extra.push_str(&p.pronouns);
            }
            if !p.location.is_empty() {
                if !extra.is_empty() {
                    extra.push_str("   ·   ");
                }
                extra.push_str(&p.location);
            }
            if !extra.is_empty() {
                text(
                    ui,
                    rect(x, pic.top() + 108., iw, 22.),
                    &extra,
                    13.5,
                    Weight::Regular,
                    MUTED,
                );
            }
            if p.is_current_user {
                let mut bx = x;
                let set_lbl = i18n::tr("Settings");
                let set_w = (ui.ctx.measure(set_lbl, 14., Weight::Semibold).x + 56.).clamp(118., 220.);
                if pill(
                    ui,
                    "my-profile-settings",
                    rect(bx, pic.top() + 136., set_w, 38.),
                    set_lbl,
                    Some(Icon::Gear),
                    false,
                ) {
                    self.go(Route::Settings);
                }
                bx += set_w + 10.;
                let copy_lbl = i18n::tr("Copy link");
                let copy_w =
                    (ui.ctx.measure(copy_lbl, 14., Weight::Semibold).x + 56.).clamp(132., 240.);
                if !p.uri.is_empty()
                    && pill(
                        ui,
                        "my-profile-copy",
                        rect(bx, pic.top() + 136., copy_w, 38.),
                        copy_lbl,
                        Some(Icon::Copy),
                        false,
                    )
                {
                    let link = p.uri.strip_prefix("spotify:").map_or_else(
                        || p.uri.clone(),
                        |s| format!("https://open.spotify.com/{}", s.replace(':', "/")),
                    );
                    ui.ctx.copy_text(link);
                    ui.ctx.toast(Some(Icon::Copy), "Link copied");
                }
            } else {
                let on = p.is_following;
                let fol_lbl = if on {
                    i18n::tr("Following")
                } else {
                    i18n::tr("Follow")
                };
                let fol_w = (ui.ctx.measure(fol_lbl, 14., Weight::Semibold).x + 56.).clamp(118., 210.);
                if pill(
                    ui,
                    ("user-follow", &p.uri),
                    rect(x, pic.top() + 136., fol_w, 38.),
                    fol_lbl,
                    Some(if on { Icon::Check } else { Icon::Plus }),
                    on,
                ) {
                    let uri = if !p.uri.is_empty() {
                        p.uri.clone()
                    } else if let Route::User(u) = &self.route {
                        u.clone()
                    } else {
                        String::new()
                    };
                    if !uri.is_empty() {
                        self.change(ui.ctx, Change::Follow(uri, !on));
                    }
                }
            }
        }
        let bio = strip_html(&p.bio);
        if !bio.is_empty() {
            ui.styled_text(&bio, TextStyle::new(14.).wrap(w.min(860.)), MUTED);
            ui.space(4.);
        }
        if p.public_playlists.is_empty() {
            heading(ui, i18n::tr("Public playlists"));
            para(ui, i18n::tr("No public playlists to show."));
        } else {
            self.shelf(
                ui,
                &format!(
                    "{}  ·  {}",
                    i18n::tr("Public playlists"),
                    p.total_public_playlists
                        .max(p.public_playlists.len() as u64)
                ),
                &p.public_playlists,
                0,
            );
        }
        if !p.followers_list.is_empty() {
            self.shelf(ui, i18n::tr("Followers"), &p.followers_list, 1);
        }
        if !p.following_list.is_empty() {
            self.shelf(ui, i18n::tr("Following"), &p.following_list, 2);
        }
        if !p.recent_artists.is_empty() {
            self.shelf(ui, i18n::tr("Recently played"), &p.recent_artists, 3);
        }
    }
    fn paging(&mut self, ui: &mut Ui, next: Option<u64>, size: u64) {
        let (u, n) = match &self.route {
            Route::Item(u, n) => (u.clone(), *n),
            Route::Recents(n) => (String::new(), *n),
            _ => return,
        };
        let route = |i| {
            if u.is_empty() {
                Route::Recents(i)
            } else {
                Route::Item(u.clone(), i)
            }
        };
        ui.horizontal(|ui| {
            if n > 0 && action(ui, i18n::tr("Previous"), Icon::ChevronLeft, false) {
                self.go(route(n.saturating_sub(size)))
            }
            if let Some(k) = next.filter(|k| *k > n) {
                if action(ui, i18n::tr("Next page"), Icon::ChevronRight, true) {
                    self.go(route(k))
                }
            }
        });
    }
    fn media_mode(&mut self, ui: &mut Ui) {
        ui.add(Segmented::new(&mut self.v.video, &["Audio", "Video"]).width(216.));
        if self.v.video == 1 {
            empty(
                ui,
                Icon::Camera,
                "Video stream unavailable",
                "Widevine video isn’t supported. Choose Audio to listen.",
            )
        }
    }
    fn description(&mut self, ui: &mut Ui, html: &str) {
        if html.is_empty() {
            return;
        }
        let id = ui.make_id("details");
        let desc = strip_html(html);
        let open = self.v.descriptions.contains(&id);
        let long = desc.chars().count() > 174;
        para(ui, &if open { desc } else { ellipsize(&desc, 174) });
        if long
            && ui
                .link(if open {
                    i18n::tr("Show less")
                } else {
                    i18n::tr("Read more")
                })
                .clicked()
        {
            if open {
                self.v.descriptions.remove(&id);
            } else {
                self.v.descriptions.insert(id);
            }
        }
    }
    fn hero(
        &mut self,
        ui: &mut Ui,
        kind: &str,
        name: &str,
        meta: &str,
        art: &ImageSet,
        round: bool,
        verified: bool,
        liked: bool,
    ) {
        let z = (ui.available_width() * 0.22).clamp(136., 213.);
        let a = row(ui, z + 16.);
        if !ui.clip.intersects(&a) {
            return;
        }
        self.cover(
            ui,
            sub(a, 3., 6., z, z),
            art,
            round,
            if liked { Icon::Heart } else { Icon::Music },
        );
        let b = sub(
            a,
            z + 30.,
            a.height() * 0.5 - 62.,
            a.width() - z - 42.,
            124.,
        );
        text(
            ui,
            sub(b, 0., 0., b.width(), 22.),
            &i18n::to_upper(&i18n::tr_str(kind)),
            12.,
            Weight::Bold,
            ACCENT,
        );
        let fs = (b.width() / 13.)
            .clamp(26., 50.)
            .min((b.width() / ui.ctx.measure(name, 40., Weight::Bold).x * 40.).max(26.));
        text(
            ui,
            sub(b, 0., 23., b.width(), 68.),
            name,
            fs,
            Weight::Bold,
            WHITE,
        );
        if verified {
            let name_w = ui.ctx.measure(name, fs, Weight::Bold).x;
            if name_w + fs * 1.3 <= b.width() {
                verified_badge(
                    ui,
                    vec2(b.left() + name_w + fs * 0.55, b.top() + 23. + 34.),
                    fs * 0.86,
                );
            }
        }
        text(
            ui,
            sub(b, 0., 94., b.width(), 26.),
            meta,
            15.,
            Weight::Medium,
            MUTED,
        )
    }
    fn controls(
        &mut self,
        ui: &mut Ui,
        name: &str,
        u: &str,
        ts: &[Track],
        kind: Option<LibraryKind>,
        art: &ImageSet,
        own: bool,
    ) {
        let on = self.audio.is_context_active(u);
        let a = row(ui, 58.);
        if !ts.is_empty() {
            if play(
                ui,
                "context",
                sub(a, 0., 4., 50., 50.),
                on && self.audio.is_playing(),
                on && self.audio.audio_loading,
            ) {
                if on {
                    self.toggle()
                } else {
                    self.start(name, u, ts, 0)
                }
            }
            if icon(
                ui,
                "random",
                sub(a, 62., 7., 44., 44.),
                Icon::Shuffle,
                "Shuffle",
                self.audio.shuffle,
            ) {
                if on {
                    self.toggle_shuffle_active()
                } else {
                    self.player.set_shuffle(true);
                    self.start(name, u, ts, ui.ctx.frame as usize % ts.len())
                }
            }
        }
        let mut next_x = 118.;
        if let Some(k) = kind {
            if !own {
                let saved = self.saved(u);
                let follow = matches!(k, LibraryKind::Artist | LibraryKind::Show);
                let label = match (follow, saved) {
                    (true, true) => i18n::tr("Following"),
                    (true, false) => i18n::tr("Follow"),
                    (false, true) => i18n::tr("Saved"),
                    (false, false) => i18n::tr("Save"),
                };
                if pill(
                    ui,
                    "save",
                    sub(a, next_x, 10., 132., 38.),
                    label,
                    Some(if saved { Icon::Check } else { Icon::Plus }),
                    saved,
                ) {
                    self.change(
                        ui.ctx,
                        Change::Save(
                            LibraryItem {
                                name: name.into(),
                                uri: u.into(),
                                kind: k,
                                art: art.clone(),
                                ..Default::default()
                            },
                            !saved,
                        ),
                    )
                }
                next_x += 142.;
            }
        }
        let downloadable = !ts.is_empty()
            && !u.is_empty()
            && u != LOCAL
            && matches!(
                kind,
                None | Some(LibraryKind::Playlist) | Some(LibraryKind::Album)
            );
        if downloadable {
            let dl_prog = self.v.downloading.get(u).copied();
            let downloaded = self.is_collection_downloaded(u);
            let label = if let Some((done, total)) = dl_prog {
                format!("{done}/{total}")
            } else if downloaded {
                i18n::tr("Downloaded").to_string()
            } else {
                i18n::tr("Download").to_string()
            };
            let w_btn = (ui.ctx.measure(&label, 14., Weight::Semibold).x + 54.).clamp(124., 184.);
            if pill(
                ui,
                ("dl-col", u),
                sub(a, next_x, 10., w_btn, 38.),
                &label,
                Some(if downloaded {
                    Icon::Check
                } else {
                    Icon::Download
                }),
                downloaded || dl_prog.is_some(),
            ) && dl_prog.is_none()
            {
                if downloaded {
                    self.remove_downloaded_collection(ui.ctx, u);
                } else {
                    self.download_collection(
                        ui.ctx,
                        u,
                        name,
                        "",
                        matches!(kind, Some(LibraryKind::Album)),
                        art,
                        ts,
                    );
                }
            }
        }
        if icon(
            ui,
            "more",
            sub(a, a.width() - 46., 7., 44., 44.),
            Icon::Ellipsis,
            "More options",
            false,
        ) {
            self.popup(ui.ctx, Menu::Details(u.into(), name.into(), own))
        }
    }
    fn home_header(&mut self, ui: &mut Ui, h: &HomeData) {
        let a = row(ui, 52.);
        let titlew = ui.ctx.measure(&h.greeting, 35., Weight::Bold).x;
        let compact = titlew + 390. > a.width();
        text(ui, a, &h.greeting, 35., Weight::Bold, WHITE);
        let b = if compact { row(ui, 36.) } else { a };
        let mut right = b.right();
        let active = match &self.route {
            Route::Home(f) => f.clone(),
            _ => String::new(),
        };
        let mut chips: Vec<_> = h
            .chips
            .iter()
            .map(|c| (c.id.as_str(), c.label.as_str()))
            .collect();
        if !chips
            .iter()
            .any(|(id, label)| id.is_empty() || label.eq_ignore_ascii_case("All"))
        {
            chips.insert(0, ("", "All"))
        }
        if !chips
            .iter()
            .any(|(id, label)| id.contains("podcast") || label.eq_ignore_ascii_case("Podcasts"))
        {
            chips.push(("__podcasts_hub", "Podcasts"));
        }
        let old_idx = chips
            .iter()
            .position(|(id, label)| *id == active || (active.is_empty() && *label == "All"));
        let mut pick: Option<(String, f32)> = None;
        for (idx, (id, label)) in chips.iter().enumerate().rev() {
            let shown = match *label {
                "All" => i18n::tr("All"),
                "Music" => i18n::tr("Music"),
                "Podcasts" => i18n::tr("Podcasts"),
                "Audiobooks" => i18n::tr("Audiobooks"),
                other => other,
            };
            let w = ui.ctx.measure(shown, 14., Weight::Semibold).x + 32.;
            if right - w < b.left() + if compact { 0. } else { titlew + 15. } {
                break;
            }
            let on = active == *id || (active.is_empty() && *label == "All");
            if pill(
                ui,
                ("chip", *id),
                rect(right - w, b.center().y - 17., w, 34.),
                shown,
                None,
                on,
            ) && !on
            {
                let dir = if old_idx.is_none_or(|old| idx >= old) {
                    1.
                } else {
                    -1.
                };
                pick = Some(((*id).to_string(), dir));
            }
            right -= w + 8.;
        }
        if let Some((id, dir)) = pick {
            if id == "__podcasts_hub" {
                self.go(Route::Podcasts);
                return;
            }
            self.v.home_prev = Some(h.clone());
            self.v.home_dir = dir;
            // Start at zero progress for the rest of this frame, otherwise the
            // old body keeps drawing with ease=1 and clears `home_prev` before
            // the new facet ever gets its transition frame.
            self.v.home_at = ui.ctx.time;
            self.v.home_pending = true;
            self.v.next_transition = Some(Transition::None);
            self.go(Route::Home(id));
        }
    }
    fn is_similar_shelf(title: &str) -> bool {
        let t = title.to_lowercase();
        t.contains("ile benzer")
            || t.contains("benzer diğer")
            || t.contains("more like")
            || t.contains("similar to")
            || t.contains("because you listened")
            || t.contains("dinlediğin için")
    }
    fn home_sections(&mut self, ui: &mut Ui, h: &HomeData) {
        let filtered: Vec<&HomeSection> = h
            .sections
            .iter()
            .filter(|s| !s.cards.is_empty() && !Self::is_similar_shelf(&s.title))
            .collect();
        let sections: Vec<&HomeSection> = if filtered.is_empty() {
            h.sections.iter().filter(|s| !s.cards.is_empty()).collect()
        } else {
            filtered
        };
        if sections.is_empty() {
            return;
        }
        let width = ui.available_width();
        let first = sections[0];
        let cols = (width / 285.).floor().clamp(2., 5.) as usize;
        let cols = cols.min(first.cards.len().max(1));
        let n = if first.cards.len() <= cols * 3 {
            first.cards.len()
        } else {
            cols * 2
        };
        let w = (width + 12.) / cols as f32 - 12.;
        for chunk in first.cards[..n].chunks(cols) {
            let b = row(ui, 65.);
            if ui.clip.intersects(&b) {
                for (i, c) in chunk.iter().enumerate() {
                    self.quick(ui, sub(b, i as f32 * (w + 12.), 0., w, 65.), c)
                }
            }
        }
        ui.space(5.);
        for (i, s) in sections.iter().enumerate() {
            self.shelf(ui, &s.title, &s.cards[if i == 0 { n } else { 0 }..], i)
        }
    }
    fn home_layer(
        &mut self,
        ui: &mut Ui,
        h: &HomeData,
        off: Vec2,
        alpha: f32,
        top: f32,
        w: f32,
        tag: u8,
    ) -> f32 {
        let (layer, id, clip, mask, opacity, surface) =
            (ui.layer, ui.id, ui.clip, ui.mask, ui.opacity, ui.surface);
        let mut dui = Ui::new(
            ui.ctx,
            layer,
            id.with(("home-layer", tag)),
            rect(ui.max_rect.min.x + off.x, top + off.y, w, 6000.),
        );
        dui.clip = clip;
        dui.mask = mask;
        dui.opacity = opacity * alpha;
        dui.surface = surface;
        dui.spacing = ui.spacing;
        dui.enabled = tag == 1;
        // The outgoing body only crossfades/slides; a fresh-facet page-load
        // reveal must not re-hide the old cards while they fade out.
        let entered = self.v.entered;
        if tag == 0 {
            self.v.entered = f64::NEG_INFINITY;
        }
        if !h.sections.is_empty() {
            self.home_sections(&mut dui, h);
        }
        self.v.entered = entered;
        dui.used().height()
    }
    fn home(&mut self, ui: &mut Ui, h: &HomeData) {
        if self.v.home_pending {
            self.v.home_at = ui.ctx.time;
            self.v.home_pending = false;
        }
        self.home_header(ui, h);
        if h.sections.is_empty() {
            self.v.home_prev = None;
            empty(
                ui,
                Icon::Music,
                i18n::tr("Nothing here yet"),
                "Explore Search or refresh Home.",
            );
            return;
        }
        let w = ui.available_width();
        let top = ui.next_pos().y;
        let reduce = self.extra.reduce;
        let ease = if self.v.home_prev.is_some() && !reduce {
            stage::phase(ui.ctx.time, self.v.home_at, 0.32)
        } else {
            1.
        };
        if ease < 1. {
            ui.ctx.request_repaint();
        }
        let prev = if ease < 1. {
            self.v.home_prev.clone()
        } else {
            None
        };
        let dir = if self.v.home_dir == 0. {
            1.
        } else {
            self.v.home_dir
        };
        let mut max_h = 0f32;
        if let Some(old) = &prev {
            let old_h = self.home_layer(ui, old, vec2(-dir * 36. * ease, 0.), 1. - ease, top, w, 0);
            max_h = max_h.max(old_h);
        }
        let new_alpha = if prev.is_some() { ease } else { 1. };
        let new_h = self.home_layer(
            ui,
            h,
            vec2(dir * 36. * (1. - ease), 0.),
            new_alpha,
            top,
            w,
            1,
        );
        max_h = max_h.max(new_h);
        ui.allocate(vec2(w, max_h));
        if ease >= 1. {
            self.v.home_prev = None;
        }
    }
    fn podcasts_page(&mut self, ui: &mut Ui, hub: &PodcastsHub) {
        const PODCAST_CATS: &[(&str, &str)] = &[
            ("Comedy", "comedy podcast"),
            ("News", "news podcast"),
            ("Technology", "technology podcast"),
            ("True Crime", "true crime podcast"),
            ("Science", "science podcast"),
            ("History", "history podcast"),
            ("Business", "business podcast"),
            ("Sports", "sports podcast"),
            ("Health", "health podcast"),
            ("Music", "music podcast"),
            ("Society", "society culture podcast"),
            ("Stories", "storytelling podcast"),
        ];
        title(ui, i18n::tr("Podcasts"));
        let tabs = [
            i18n::tr("All"),
            i18n::tr("Following"),
            i18n::tr("Discover"),
            i18n::tr("Audiobooks"),
        ];
        ui.add(
            Segmented::new(&mut self.v.podcasts_tab, &tabs)
                .fit()
                .width(460.),
        );
        ui.space(6.);

        let to_card = |item: &LibraryItem| Card {
            uri: item.uri.clone(),
            kind: EntityKind::Other,
            title: item.name.clone(),
            subtitle: item.subtitle.clone(),
            art: item.art.clone(),
            color: None,
            round: false,
            track: None,
        };

        let tab = self.v.podcasts_tab.min(3);

        // Category pills strip (shown on All & Discover)
        if tab == 0 || tab == 2 {
            heading(ui, i18n::tr("Categories"));
            let full = ui.available_width();
            let gap = 8.;
            let mut lines: Vec<Vec<(usize, f32)>> = Vec::new();
            let mut line = Vec::new();
            let mut used = 0.;
            for (i, (label, _)) in PODCAST_CATS.iter().enumerate() {
                let text_lbl = i18n::tr(label);
                let w = ui.ctx.measure(text_lbl, 13.5, Weight::Semibold).x + 28.;
                if !line.is_empty() && used + w > full {
                    lines.push(std::mem::take(&mut line));
                    used = 0.;
                }
                used += w + gap;
                line.push((i, w));
            }
            if !line.is_empty() {
                lines.push(line);
            }
            for line in lines {
                let r = row(ui, 36.);
                let mut x = r.left();
                for (i, w) in line {
                    let b = rect(x, r.top() + 2., w, 32.);
                    let text_lbl = i18n::tr(PODCAST_CATS[i].0);
                    if pill(ui, ("pod-cat", i), b, text_lbl, None, false) {
                        let q = PODCAST_CATS[i].1.to_string();
                        self.v.query = q.clone();
                        self.v.search_filter = 6; // Podcasts & Shows
                        self.go(Route::Search(q));
                    }
                    x += w + gap;
                }
            }
            ui.space(4.);
        }

        // Followed podcasts
        if tab == 0 || tab == 1 {
            if !hub.followed.is_empty() {
                let cards: Vec<Card> = hub.followed.iter().map(to_card).collect();
                if tab == 1 {
                    heading(ui, i18n::tr("Your Podcasts"));
                    let width = ui.available_width();
                    let cols = (width / 285.).floor().clamp(2., 4.) as usize;
                    let w = (width + 12.) / cols as f32 - 12.;
                    for chunk in cards.chunks(cols) {
                        let b = row(ui, 65.);
                        if ui.clip.intersects(&b) {
                            for (i, c) in chunk.iter().enumerate() {
                                self.quick(ui, sub(b, i as f32 * (w + 12.), 0., w, 65.), c);
                            }
                        }
                    }
                } else {
                    self.shelf(ui, i18n::tr("Your Podcasts"), &cards, 100);
                }
            } else if tab == 1 {
                empty(
                    ui,
                    Icon::Mic,
                    i18n::tr("No followed podcasts yet"),
                    i18n::tr("Explore categories below or switch to Discover."),
                );
            }
        }

        // Spotify podcasts home shelves + discovery shows & episodes
        if tab == 0 || tab == 2 {
            let mut any_discover = false;
            if let Some(h) = &hub.home {
                for (i, s) in h.sections.iter().enumerate() {
                    if !s.cards.is_empty() {
                        any_discover = true;
                        let title = if s.title.is_empty() {
                            i18n::tr("Popular Podcasts")
                        } else {
                            s.title.as_str()
                        };
                        self.shelf(ui, title, &s.cards, 200 + i);
                    }
                }
            }
            if !hub.discover_shows.is_empty() {
                any_discover = true;
                self.shelf(ui, i18n::tr("Popular Podcasts"), &hub.discover_shows, 300);
            }
            if !hub.discover_episodes.is_empty() {
                any_discover = true;
                self.shelf(ui, i18n::tr("Latest Episodes"), &hub.discover_episodes, 301);
            }
            if !any_discover && hub.followed.is_empty() {
                empty(
                    ui,
                    Icon::Mic,
                    i18n::tr("Nothing here yet"),
                    i18n::tr("Explore categories below or switch to Discover."),
                );
            }
        }

        // Audiobooks tab
        if tab == 3 {
            if hub.audiobooks.is_empty() {
                empty(
                    ui,
                    Icon::Library,
                    i18n::tr("Nothing here yet"),
                    i18n::tr("Explore categories below or switch to Discover."),
                );
            } else {
                let cards: Vec<Card> = hub.audiobooks.iter().map(to_card).collect();
                self.shelf(ui, i18n::tr("Audiobooks"), &cards, 400);
            }
        }
    }
    fn downloads_page(&mut self, ui: &mut Ui, idx: &spotirs_core::offline::OfflineIndex) {
        let mb = spotirs_core::offline::total_bytes() as f64 / (1024. * 1024.);
        let head = row(ui, 52.);
        text(
            ui,
            sub(head, 0., 0., head.width() - 160., 52.),
            i18n::tr("Downloads"),
            34.,
            Weight::Bold,
            WHITE,
        );
        text(
            ui,
            sub(head, head.width() - 150., 10., 150., 34.),
            &format!("{:.1} MB", mb),
            14.,
            Weight::Semibold,
            MUTED,
        );
        if idx.collections.is_empty() && idx.tracks.is_empty() {
            empty(
                ui,
                Icon::Download,
                i18n::tr("No downloads yet"),
                i18n::tr("Download tracks or playlists to listen without internet."),
            );
            return;
        }
        if !idx.collections.is_empty() {
            let mut cols: Vec<Card> = idx
                .collections
                .values()
                .map(|c| Card {
                    uri: c.uri.clone(),
                    kind: if c.is_album {
                        EntityKind::Album
                    } else {
                        EntityKind::Playlist
                    },
                    title: c.title.clone(),
                    subtitle: format!("{} {}", c.track_uris.len(), i18n::tr("Songs")),
                    art: c.art.clone(),
                    color: None,
                    round: false,
                    track: None,
                })
                .collect();
            cols.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
            self.shelf(ui, i18n::tr("Playlists"), &cols, 500);
        }
        if !idx.tracks.is_empty() {
            let mut tracks: Vec<Track> = idx.tracks.values().cloned().collect();
            tracks.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
            heading(
                ui,
                &format!("{}  ·  {}", i18n::tr("Songs"), tracks.len()),
            );
            self.tracks(ui, i18n::tr("Downloads"), "spotirs:downloads", &tracks, None, None);
        }
    }
    fn choose(&mut self, ctx: &mut Context, c: &Card, autoplay: bool) {
        if let Route::Search(q) = &self.route {
            let q = q.clone();
            self.extra.remember(&q);
            self.remember_history(recent_item_from_card(c));
        }
        if let Some(t) = &c.track {
            if self.current(&t.uri) {
                self.toggle()
            } else if self.track_blocked(t) {
                ctx.toast(Some(Icon::Warning), "This artist is blocked.");
            } else {
                let page = self.pages.get(&self.route).cloned();
                let context =
                    page.as_deref()
                        .and_then(Page::playback)
                        .and_then(|(label, uri, tracks)| {
                            let idx = tracks.iter().position(|x| x.uri == t.uri)?;
                            (tracks.len() > 1)
                                .then(|| (label.to_string(), uri.to_string(), tracks.to_vec(), idx))
                        });
                if let Some((label, uri, ts, idx)) = context {
                    self.start(&label, &uri, &ts, idx);
                } else {
                    self.single(t);
                }
            }
        } else if autoplay {
            if let Some(r) = Route::link(&c.uri) {
                self.play_route(ctx, r)
            } else if c.uri.starts_with("spotify:author:") || c.uri.starts_with("spotify:genre:") {
                self.go(Route::Search(c.title.clone()))
            } else {
                self.open(ctx, &c.uri)
            }
        } else if c.uri.starts_with("spotify:author:") || c.uri.starts_with("spotify:genre:") {
            self.go(Route::Search(c.title.clone()));
        } else {
            self.open(ctx, &c.uri)
        }
    }
    fn card_menu(&mut self, ctx: &mut Context, c: &Card) {
        let menu = self.card_target(c);
        self.popup(ctx, menu)
    }
    fn reveal(&self, ui: &mut Ui, a: Rect) -> f32 {
        if self.extra.reduce {
            return 1.;
        }
        let age = (ui.ctx.time - self.v.entered) as f32;
        let dx = ((a.center().x - ui.clip.center().x) / ui.clip.width().max(1.)).abs();
        let dy = ((a.center().y - ui.clip.top()) / ui.clip.height().max(1.)).clamp(0., 1.);
        let f = 1. - (1. - ((age - dx * 0.18 - dy * 0.10) / 0.31).clamp(0., 1.)).powi(3);
        if f < 1. {
            ui.ctx.request_repaint();
            ui.opacity *= f
        }
        f
    }
    fn card_play(&self, ui: &mut Ui, id: Id, b: Rect, c: &Card, h: f32) -> bool {
        // Register the same target on every frame, even when the overlay is transparent.
        let u = if c.uri == LIKED_SONGS_URI {
            LIKED
        } else {
            &c.uri
        };
        let on = self.playing(u);
        let busy = self.v.pending_play.as_ref().is_some_and(|r| r.uri() == u);
        let old = ui.opacity;
        let key = id.with("play-overlay");
        if !busy && !on && !ui.ctx.shows_focus(ui.make_id(key)) {
            ui.opacity *= h
        }
        let clicked = play(ui, key, b, on, busy);
        ui.opacity = old;
        clicked
    }
    fn card_target(&self, c: &Card) -> Menu {
        if let Some(t) = &c.track {
            Menu::track(t.clone(), None)
        } else if c.kind == EntityKind::Artist || c.uri.starts_with("spotify:artist:") {
            Menu::artist(ArtistRef {
                uri: c.uri.clone(),
                name: c.title.clone(),
            })
        } else {
            Menu::Details(c.uri.clone(), c.title.clone(), false)
        }
    }

    fn quick(&mut self, ui: &mut Ui, a: Rect, c: &Card) {
        let menu = self.card_target(c);
        self.v.right_targets.push((a, menu));
        let (r, _) = hit(ui, ("quick", &c.uri), a, &c.title);
        let h = card_hover(ui, &r);
        let d = press(ui, &r);
        let opacity = ui.opacity;
        let reveal = self.reveal(ui, a);
        let b = a.translate(vec2(0., d - 2. * h + 8. * (1. - reveal)));
        surface(ui, b, 17., h);
        let z = b.height() - 10.;
        self.cover(ui, sub(b, 5., 5., z, z), &c.art, c.round, Icon::Music);
        let width = b.width() - z - 34. - 35.;
        text(
            ui,
            sub(b, z + 17., b.height() * 0.5 - 22., width, 25.),
            &c.title,
            15.5,
            Weight::Semibold,
            WHITE,
        );
        let subtitle = if c.subtitle.is_empty() {
            i18n::tr_str(&format!("{:?}", c.kind))
        } else {
            let raw = strip_html(&c.subtitle);
            i18n::tr_str(&raw)
        };
        text(
            ui,
            sub(b, z + 17., b.height() * 0.5 + 3., width, 20.),
            &subtitle,
            13.,
            Weight::Regular,
            MUTED,
        );
        if self.card_play(
            ui,
            r.id,
            sub(a, a.width() - 43., a.height() * 0.5 - 17., 34., 34.),
            c,
            h.max(0.82),
        ) {
            self.choose(ui.ctx, c, true)
        }
        ui.opacity = opacity;
        if r.clicked() {
            self.choose(ui.ctx, c, false)
        }
        if r.secondary_clicked {
            self.card_menu(ui.ctx, c)
        }
    }
    fn shelf<C: std::borrow::Borrow<Card>>(
        &mut self,
        ui: &mut Ui,
        label: &str,
        cards: &[C],
        number: usize,
    ) {
        if cards.is_empty() {
            return;
        }
        let header = row(ui, 41.);
        let count = (header.width() / 166.).floor().clamp(3., 10.) as usize;
        let gap = 18.;
        let w = (header.width() + gap) / count as f32 - gap;
        let a = row(ui, w + 59.);
        if !header.union(a).intersects(&ui.clip) {
            return;
        }
        let id = ui.make_id(("shelf", number));
        let label = i18n::tr_str(label);
        text(
            ui,
            sub(header, 0., 0., header.width() - 96., 41.),
            &label,
            23.,
            Weight::Bold,
            WHITE,
        );
        let index = self.v.shelves.entry(id).or_default();
        let max = cards.len().saturating_sub(count);
        *index = (*index).min(max);
        if max > 0 {
            for (i, ic) in [Icon::ChevronLeft, Icon::ChevronRight]
                .into_iter()
                .enumerate()
            {
                let b = sub(header, header.width() - 76. + i as f32 * 41., 3., 34., 34.);
                surface(ui, b, 17., 0.);
                if icon(
                    ui,
                    (id, i),
                    b,
                    ic,
                    if i == 0 { i18n::tr("Previous") } else { i18n::tr("Next") },
                    false,
                ) {
                    *index = if i == 0 {
                        index.saturating_sub(count)
                    } else {
                        (*index + count).min(max)
                    }
                }
            }
        }
        let scroll = ui
            .ctx
            .animate(id.with("swipe"), *index as f32, Tuning::new(0.42, 0.96))
            .clamp(0., max as f32);
        let clip = ui.clip;
        ui.clip = clip.intersect(a.expand2(vec2(34., 30.)));
        for (i, c) in cards
            .iter()
            .enumerate()
            .skip(scroll.floor() as usize)
            .take(count + 1)
        {
            let c: &Card = c.borrow();
            let b = sub(a, (i as f32 - scroll) * (w + gap), 0., w, a.height());
            if !b.intersects(&a.shrink(1.)) {
                continue;
            }
            let menu = self.card_target(c);
            self.v.right_targets.push((b, menu));
            let (r, _) = hit(ui, (id, "card", i), b, &c.title);
            let h = card_hover(ui, &r);
            let d = press(ui, &r);
            let opacity = ui.opacity;
            let reveal = self.reveal(ui, b);
            let cover = sub(b, 0., -4. * h, w, w).shrink(d * 2. + (1. - reveal) * w * 0.044);
            self.cover(ui, cover, &c.art, c.round, Icon::Music);
            text(
                ui,
                sub(b, 1., w + 9., w - 3., 23.),
                &c.title,
                15.5,
                Weight::Semibold,
                WHITE,
            );
            let subtitle = if c.subtitle.is_empty() {
                i18n::tr_str(&format!("{:?}", c.kind))
            } else {
                let raw = strip_html(&c.subtitle);
                i18n::tr_str(&raw)
            };
            text(
                ui,
                sub(b, 1., w + 32., w - 3., 20.),
                &subtitle,
                13.5,
                Weight::Medium,
                MUTED,
            );
            if self.card_play(ui, r.id, sub(b, w - 55., w - 57., 42., 42.), c, h) {
                self.choose(ui.ctx, c, true)
            }
            ui.opacity = opacity;
            if r.clicked() {
                self.choose(ui.ctx, c, false)
            }
            if r.secondary_clicked {
                self.card_menu(ui.ctx, c)
            }
        }
        ui.clip = clip
    }
    fn playlist_tools_bar(&mut self, ui: &mut Ui, l: &PlaylistPage, liked: bool) {
        let dupes = if !liked && l.owner == "You" {
            playlist_tools::find_duplicates(&l.tracks, &l.uids)
        } else {
            Vec::new()
        };
        // Full-width flow layout so buttons never clip/truncate in any language (fixes screenshot 7).
        let mut r = row(ui, 36.);
        let mut x = r.left();
        let gap = 8.;
        let mut place = |ui: &mut Ui, label: &str, extra: f32| -> Rect {
            let w = ui.ctx.measure(label, 13., Weight::Semibold).x + extra;
            if x > r.left() && x + w > r.right() {
                r = row(ui, 36.);
                x = r.left();
            }
            let b = rect(x, r.top() + 2., w.min(r.width()), 32.);
            x += w + gap;
            b
        };
        if !liked && l.owner == "You" {
            let label = if self.v.dedup_busy {
                i18n::tr("Cleaning duplicates").to_string()
            } else if dupes.is_empty() {
                i18n::tr("0 duplicates").to_string()
            } else {
                format!("{} ({})", i18n::tr("Clean duplicates"), dupes.len())
            };
            let b = place(ui, &label, 42.);
            if pill(
                ui,
                ("dedup", &l.uri),
                b,
                &label,
                Some(if dupes.is_empty() { Icon::Check } else { Icon::Trash }),
                !dupes.is_empty() && !self.v.dedup_busy,
            ) && !dupes.is_empty()
            {
                self.deduplicate_playlist_now(ui.ctx, l.uri.clone(), dupes);
            }
        }
        let title_str = if liked {
            i18n::tr("Liked Songs")
        } else {
            &l.title
        };
        for (tag, fmt) in [
            ("JSON", playlist_tools::ExportFormat::Json),
            ("M3U8", playlist_tools::ExportFormat::M3u8),
            ("CSV", playlist_tools::ExportFormat::Csv),
        ] {
            let label = format!("{} {tag}", i18n::tr("Export"));
            let b = place(ui, &label, 28.);
            if pill(ui, ("export-pl", &l.uri, tag), b, &label, None, false) {
                self.export_playlist_now(ui.ctx, title_str, &l.uri, &l.tracks, fmt);
            }
        }
        let restore_lbl = i18n::tr("Restore");
        let rb = place(ui, restore_lbl, 40.);
        if pill(ui, ("restore-pl", &l.uri), rb, restore_lbl, Some(Icon::Plus), false) {
            self.jobs.pick_backup_file();
        }
        let folder_lbl = i18n::tr("Backups");
        let fb = place(ui, folder_lbl, 40.);
        if pill(
            ui,
            ("open-backups", &l.uri),
            fb,
            folder_lbl,
            Some(Icon::Folder),
            false,
        ) {
            let dir = playlist_tools::backups_dir();
            let _ = std::fs::create_dir_all(&dir);
            native::open_folder(&dir);
        }
        let curve_lbl = i18n::tr("Energy Curve");
        let cb = place(ui, curve_lbl, 38.);
        if pill(ui, ("energy-curve", &l.uri), cb, curve_lbl, Some(Icon::Sliders), false) {
            let ordered = taste_match::sort_energy_curve(&l.tracks);
            self.start(title_str, &l.uri, &ordered, 0);
            ui.ctx.toast(Some(Icon::Check), i18n::tr("Energy Curve"));
        }
    }
    fn stats_page(&mut self, ui: &mut Ui) {
        title(ui, i18n::tr("Wrapped"));
        let ranges = [
            i18n::tr("Daily"),
            i18n::tr("Weekly"),
            i18n::tr("Monthly"),
            i18n::tr("Yearly"),
            i18n::tr("All time"),
        ];
        let seg_r = row(ui, 40.);
        let mut idx = self.v.stats_range.min(4);
        if ui
            .in_rect(
                "stats-range",
                sub(seg_r, 0., 2., seg_r.width().min(540.), 36.),
                |ui| ui.add(Segmented::new(&mut idx, &ranges).width(seg_r.width().min(540.))),
            )
            .changed()
        {
            self.v.stats_range = idx;
        }
        let summary = self.stats.summarize(stats::TimeRange::from_index(idx));
        let st = theme::live();

        // 4 KPI Hero Cards (wraps to 2x2 on narrow widths so no card is ever dropped)
        let cols = if ui.available_width() >= 620. { 4 } else { 2 };
        let gap = 12.;
        let kpis = [
            (
                i18n::tr("Listening time"),
                i18n::fmt_duration_long(summary.total_ms),
                format!("{} {}", summary.total_plays, i18n::tr("plays")),
            ),
            (
                i18n::tr("Unique artists"),
                summary.unique_artists.to_string(),
                format!("{} {}", summary.unique_tracks, i18n::tr("tracks")),
            ),
            (
                i18n::tr("Day streak"),
                format!("{} d", summary.streak_days),
                format!(
                    "{} / {}",
                    i18n::fmt_duration_long(summary.avg_daily_ms),
                    i18n::tr("day")
                ),
            ),
            (
                i18n::tr("Scrobbling"),
                if self.extra.lastfm_enabled || self.extra.listenbrainz_enabled {
                    i18n::tr("Active").to_string()
                } else {
                    i18n::tr("Off").to_string()
                },
                {
                    let live = self.stats.status();
                    if live.is_empty() {
                        "Last.fm · ListenBrainz".to_string()
                    } else {
                        live
                    }
                },
            ),
        ];
        for (row_idx, chunk) in kpis.chunks(cols).enumerate() {
            let cards_r = row(ui, 106.);
            let cw = (cards_r.width() - gap * (cols as f32 - 1.)) / cols as f32;
            for (col, (k_label, k_val, k_sub)) in chunk.iter().enumerate() {
                let i = row_idx * cols + col;
                let b = sub(cards_r, col as f32 * (cw + gap), 4., cw, 98.);
                surface(ui, b, 18., 0.36);
                if i == 0 {
                    ui.painter().fill(b, theme::corner(18.), st.accent.fade(0.12));
                }
                text(
                    ui,
                    sub(b, 16., 12., cw - 32., 18.),
                    k_label,
                    12.5,
                    Weight::Semibold,
                    MUTED,
                );
                text(
                    ui,
                    sub(b, 16., 34., cw - 32., 32.),
                    k_val,
                    23.,
                    Weight::Bold,
                    if i == 0 { st.accent } else { WHITE },
                );
                text(
                    ui,
                    sub(b, 16., 70., cw - 32., 18.),
                    k_sub,
                    12.,
                    Weight::Medium,
                    MUTED,
                );
            }
        }

        if summary.total_plays == 0 {
            empty(
                ui,
                Icon::Star,
                i18n::tr("No listening data yet"),
                i18n::tr("Play songs in Spotirs to build your instant Wrapped and scrobble to Last.fm or ListenBrainz."),
            );
            if action(ui, i18n::tr("Scrobbling settings"), Icon::Gear, false) {
                self.go(Route::Settings);
            }
            return;
        }

        // 24-Hour Listening Rhythm Bar Chart
        heading(ui, i18n::tr("Listening rhythm (24h)"));
        let chart = row(ui, 118.);
        surface(ui, chart, 18., 0.28);
        let max_h = summary.hourly_counts.iter().copied().max().unwrap_or(1).max(1) as f32;
        let pad_x = 18.;
        let inner_w = (chart.width() - pad_x * 2.).max(48.);
        let bar_step = inner_w / 24.;
        let bar_w = (bar_step - 4.).max(3.);
        let mut p = ui.painter();
        for (h, &count) in summary.hourly_counts.iter().enumerate() {
            let ratio = count as f32 / max_h;
            let bh = (ratio * 66.).max(if count > 0 { 4. } else { 2. });
            let bx = chart.left() + pad_x + h as f32 * bar_step + (bar_step - bar_w) * 0.5;
            let by = chart.bottom() - 28. - bh;
            let col = if count > 0 {
                st.accent.fade(0.32 + ratio * 0.68)
            } else {
                st.border_tint.fade(0.18)
            };
            p.fill(rect(bx, by, bar_w, bh), theme::corner(4.), col);
        }
        drop(p);
        for h in [0usize, 6, 12, 18, 23] {
            let lx = chart.left() + pad_x + h as f32 * bar_step;
            text(
                ui,
                rect(lx - 6., chart.bottom() - 24., 36., 18.),
                &format!("{h:02}h"),
                11.,
                Weight::Medium,
                MUTED,
            );
        }

        // Top Artists
        if !summary.top_artists.is_empty() {
            heading(ui, i18n::tr("Top artists"));
            let peak = summary
                .top_artists
                .first()
                .map(|a| a.plays.max(1))
                .unwrap_or(1) as f32;
            for (rank, artist) in summary.top_artists.iter().take(10).enumerate() {
                let r = row(ui, 46.);
                let (resp, h) = hit(ui, ("stat-artist", rank, &artist.name), r, &artist.name);
                let cr = theme::corner(12.);
                surface(ui, r, 12., 0.16 + h * 0.18);
                let fill_w = (r.width() * (artist.plays as f32 / peak)).clamp(8., r.width());
                ui.painter().fill(
                    rect(r.left(), r.top(), fill_w, r.height()),
                    cr,
                    st.accent.fade(0.10 + h * 0.08),
                );
                text(
                    ui,
                    sub(r, 14., 0., 28., 46.),
                    &format!("#{}", rank + 1),
                    13.5,
                    Weight::Bold,
                    if rank < 3 { st.accent } else { MUTED },
                );
                text(
                    ui,
                    sub(r, 48., 0., r.width() - 210., 46.),
                    &artist.name,
                    15.,
                    Weight::Semibold,
                    WHITE,
                );
                let stat_lbl = format!(
                    "{} {}  ·  {}",
                    artist.plays,
                    i18n::tr("plays"),
                    i18n::fmt_duration_long(artist.total_ms)
                );
                text(
                    ui,
                    sub(r, r.width() - 160., 0., 146., 46.),
                    &stat_lbl,
                    12.5,
                    Weight::Medium,
                    MUTED,
                );
                if resp.clicked() && !artist.uri.is_empty() {
                    self.open(ui.ctx, &artist.uri);
                }
            }
        }

        // Top Tracks
        if !summary.top_tracks.is_empty() {
            heading(ui, i18n::tr("Top tracks"));
            for (rank, trk) in summary.top_tracks.iter().take(15).enumerate() {
                let r = row(ui, 50.);
                let (resp, h) = hit(ui, ("stat-track", rank, &trk.uri), r, &trk.title);
                surface(ui, r, 12., 0.14 + h * 0.22);
                text(
                    ui,
                    sub(r, 14., 0., 28., 50.),
                    &format!("#{}", rank + 1),
                    13.5,
                    Weight::Bold,
                    if rank < 3 { st.accent } else { MUTED },
                );
                text(
                    ui,
                    sub(r, 48., 6., r.width() - 210., 20.),
                    &trk.title,
                    14.5,
                    Weight::Semibold,
                    WHITE,
                );
                text(
                    ui,
                    sub(r, 48., 26., r.width() - 210., 18.),
                    &trk.artist,
                    12.5,
                    Weight::Medium,
                    MUTED,
                );
                let meta = format!(
                    "{}×  ·  {}",
                    trk.plays,
                    i18n::fmt_duration_long(trk.total_ms)
                );
                text(
                    ui,
                    sub(r, r.width() - 156., 0., 142., 50.),
                    &meta,
                    12.5,
                    Weight::Medium,
                    MUTED,
                );
                if resp.clicked() && !trk.uri.is_empty() {
                    self.open(ui.ctx, &trk.uri);
                }
            }
        }

        ui.space(8.);
        ui.horizontal(|ui| {
            if action(ui, i18n::tr("Scrobbling settings"), Icon::Gear, false) {
                self.go(Route::Settings);
            }
            if action(ui, i18n::tr("Backup all playlists"), Icon::Download, false) {
                self.backup_all_playlists_now(ui.ctx);
            }
        });
    }
}
fn card_hover(ui: &mut Ui, r: &Response) -> f32 {
    let inside = ui
        .ctx
        .input
        .pointer
        .is_some_and(|p| r.rect.contains(p) && ui.clip.contains(p));
    ui.ctx
        .animate_bool(
            r.id.with("inside"),
            inside || r.held,
            Tuning::new(0.28, 0.83),
        )
        .clamp(0., 1.)
}
#[test]
fn play_target_survives_hover_and_press() {
    use rust_glass::input::Event::*;
    let mut ctx = Context::new();
    let mut clicks = 0;
    for n in 0..90 {
        let events = match n {
            1 => vec![PointerMoved(vec2(60., 50.))],
            21 => vec![PointerMoved(vec2(170., 50.))],
            60 => vec![PointerDown],
            70 => vec![PointerUp],
            _ => vec![],
        };
        ctx.begin_frame(vec2(400., 200.), 1., n as f64 / 60., &events);
        let a = rect(20., 20., 180., 60.);
        region(&mut ctx, "page", a, |ui| {
            let (r, _) = hit(ui, "song", a, "Song");
            let h = card_hover(ui, &r);
            assert!(!r.clicked());
            if n > 22 {
                assert!(h > 0.95)
            }
            if play(
                ui,
                r.id.with("play-overlay"),
                rect(150., 30., 40., 40.),
                false,
                false,
            ) {
                clicks += 1
            }
        });
        ctx.end_frame()
    }
    assert_eq!(clicks, 1)
}
