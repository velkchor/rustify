use super::*;
use menus::Menu;
impl Desk {
    fn keys(&mut self, ctx: &mut Context) {
        if !ctx.input.keys.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
        if ctx.input.take_key(Key::F11) {
            self.v.fullscreen ^= true;
            if self.v.fullscreen {
                if self.v.pane == Pane::Lyrics {
                    self.show_mode(1, ctx.time)
                }
                self.v.pane = Pane::None;
                self.v.expanded = true;
                self.v.stage.reset = true;
                self.v.stage.jump = false;
            }
        }
        if ctx.input.take_back() {
            self.history_back();
            return;
        }
        if ctx.input.take_forward() {
            self.history_forward();
            return;
        }
        if ctx.input.take_key(Key::Escape) {
            if self.updater.visible() {
                let now = ctx.time;
                self.updater.dismiss(now);
                ctx.set_focus(None)
            } else if self.v.artist_modal.is_some() {
                if self
                    .v
                    .artist_modal
                    .as_ref()
                    .is_some_and(|m| m.closing_at.is_none())
                {
                    let now = ctx.time;
                    self.close_artist_modal(now);
                }
                ctx.set_focus(None)
            } else if self.dj.open {
                self.dj_escape(ctx);
            } else if self.v.search_history_open {
                self.v.search_history_open = false;
                self.v.editing = false;
                ctx.set_focus(None)
            } else if self.v.editing {
                ctx.set_focus(None);
                self.v.editing = false
            } else if self.v.fullscreen {
                self.v.fullscreen = false
            } else if self.v.pane != Pane::None {
                self.v.pane = Pane::None
            } else {
                self.v.expanded = false
            }
            return;
        }
        if self.updater.visible() || self.dj.editing {
            return;
        }
        if self.v.artist_modal.is_some() {
            return;
        }
        let command = |ctx: &mut Context, k: Key| {
            let keys = &mut ctx.input.keys;
            let count = keys.len();
            keys.retain(|(key, m)| !(*key == k && m.command));
            keys.len() != count
        };
        if command(ctx, Key::Char('f')) || command(ctx, Key::Char('k')) {
            self.v.focus_search = true;
            self.v.expanded = false;
            if !matches!(self.route, Route::Search(_)) {
                self.go(Route::Search(String::new()))
            }
        }
        if self.v.editing {
            return;
        }
        if ctx.input.take_key(Key::Space) {
            self.toggle()
        }
        if ctx.input.take_key(Key::Char('l')) {
            if self.v.expanded {
                self.show_mode(if self.v.stage.mode == 1 { 0 } else { 1 }, ctx.time)
            } else {
                self.v.pane = if self.v.pane == Pane::Lyrics {
                    Pane::None
                } else {
                    Pane::Lyrics
                }
            }
        }
        if ctx.input.take_key(Key::Char('q')) {
            self.v.pane = if self.v.pane == Pane::Queue {
                Pane::None
            } else {
                Pane::Queue
            }
        }
        if command(ctx, Key::Left) {
            self.skip(-1)
        }
        if command(ctx, Key::Right) {
            self.skip(1)
        }
        if command(ctx, Key::Up) {
            self.set_volume_active((self.audio.volume + 0.05).min(1.))
        }
        if command(ctx, Key::Down) {
            self.set_volume_active((self.audio.volume - 0.05).max(0.))
        }
        if ctx.input.take_key(Key::Char('m')) {
            self.mute()
        }
    }
    pub fn shell(&mut self, ctx: &mut Context, g: ImageId) {
        self.v.right_targets.clear();
        let show_news = self.news.as_ref().is_some_and(|news| {
            news.visible()
                || (matches!(self.route, Route::Home(_))
                    && self.pages.contains_key(&self.route)
                    && self.v.loading_done.is_none()
                    && !self.v.expanded
                    && !self.v.editing
                    && !self.dj.open
                    && self.v.menu.is_none()
                    && !self.updater.visible()
                    && !ctx.any_active())
        });
        if show_news {
            ctx.set_focus(None);
        } else if self.v.menu.is_none() {
            self.keys(ctx);
        }
        self.v.editing = false;
        let a = ctx.screen;
        let w = a.width();
        let h = a.height();
        let p = self.pages.get(&self.route).cloned();
        let color = self
            .audio
            .now_playing
            .as_ref()
            .and_then(|t| t.color.or_else(|| self.art.color(&t.art)));
        let hint = p.as_deref().and_then(Page::color);
        let wall = self
            .audio
            .now_playing
            .as_ref()
            .map(|t| &t.art)
            .filter(|a| !a.sources.is_empty())
            .or_else(|| match p.as_deref() {
                Some(Page::Home(h)) => h
                    .sections
                    .iter()
                    .flat_map(|s| &s.cards)
                    .find(|c| !c.art.sources.is_empty())
                    .map(|c| &c.art),
                Some(Page::Artist(a)) => Some(&a.art),
                Some(Page::Album(a)) => Some(&a.art),
                Some(Page::List(a)) => Some(&a.art),
                Some(Page::User(p)) if !p.image.sources.is_empty() => Some(&p.image),
                _ => None,
            });
        self.art.wallpaper(
            ctx,
            wall.filter(|_| !self.extra.plain),
            g,
            hint.or(color).unwrap_or_else(|| theme::color_to_u32(theme::accent())),
        );
        let style = theme::live();
        let [sa_top, sa_right, sa_bottom, sa_left] = rust_glass::safe_area();
        #[cfg(target_os = "android")]
        let tv_mode = crate::android_bridge::is_tv_mode();
        #[cfg(not(target_os = "android"))]
        let tv_mode = false;
        let (ov_x, ov_y) = if tv_mode { (20., 14.) } else { (0., 0.) };
        let pad_l = sa_left + ov_x;
        let pad_r = sa_right + ov_x;
        let pad_b = sa_bottom + ov_y;
        let is_mobile_portrait = w < 640.;
        let top = if self.v.fullscreen {
            12. + sa_top + ov_y
        } else if cfg!(target_os = "android") {
            10. + sa_top + ov_y
        } else {
            42.
        };
        let compact_target = w < 1010. || self.extra.compact;
        let fold = ctx
            .animate_bool(Id::new("side-fold"), compact_target, Tuning::new(0.22, 1.0))
            .clamp(0., 1.);
        let wide_sw = (w * 0.184).clamp(216., 284.);
        let sw = wide_sw + (68. - wide_sw) * fold;
        let narrow = fold > 0.5;
        let bar_corner = if is_mobile_portrait {
            match style.corner_style {
                0 => 10.0,
                2 => 26.0,
                3 => 32.0,
                _ => theme::bar_corner(0).min(22.0),
            }
        } else {
            theme::bar_corner(style.player_style)
        };
        let nav_bar = if is_mobile_portrait {
            let nw = if style.corner_style == 3 {
                (w - pad_l - pad_r - 48.).max(260.)
            } else {
                (w - pad_l - pad_r - 20.).max(260.)
            };
            Some(rect(pad_l + (w - pad_l - pad_r - nw) * 0.5, h - pad_b - 66., nw, 58.))
        } else {
            None
        };
        let bar = if let Some(nav) = nav_bar {
            if style.corner_style == 3 {
                // True centered macOS-style floating Dock pill on mobile
                let bw = (w - pad_l - pad_r - 68.).max(240.);
                rect(pad_l + (w - pad_l - pad_r - bw) * 0.5, nav.top() - 72., bw, 62.)
            } else {
                rect(pad_l + 10., nav.top() - 72., (w - pad_l - pad_r - 20.).max(260.), 64.)
            }
        } else if style.corner_style == 3 && style.player_style != 1 {
            // True compact centered macOS-style floating Dock bar
            let bw = (w * 0.70).clamp(580., 920.).min(w - pad_l - pad_r - 48.);
            rect(pad_l + (w - pad_l - pad_r - bw) * 0.5, h - pad_b - 92., bw, 76.)
        } else {
            match style.player_style {
                // Docked edge-to-edge bottom bar
                1 => rect(0., h - pad_b - 90., w, 90. + pad_b),
                // Compact floating capsule bar
                2 => {
                    let bw = (w - pad_l - pad_r - 136.).clamp(600., 1080.).min(w - pad_l - pad_r - 32.);
                    rect(pad_l + (w - pad_l - pad_r - bw) * 0.5, h - pad_b - 94., bw, 78.)
                }
                // Floating Glass dock (default)
                _ => {
                    let bw = (w - pad_l - pad_r - 32.).min(1610.);
                    rect(pad_l + (w - pad_l - pad_r - bw) * 0.5, h - pad_b - 108., bw, 94.)
                }
            }
        };
        let pane = ctx
            .animate_bool(Id::new("drawer"), self.v.pane != Pane::None, Tuning::SMOOTH)
            .clamp(0., 1.);
        let pw = if is_mobile_portrait {
            (w - pad_l - pad_r - 20.).max(260.)
        } else {
            (w * 0.28).clamp(314., 460.)
        };
        let (side, left, main_w) = if is_mobile_portrait {
            let s = rect(0., top, 0., (bar.top() - top - 14.).max(100.));
            let l = pad_l + 10.;
            (s, l, (w - pad_l - pad_r - 20.).max(200.))
        } else if style.sidebar_right {
            let s = rect(w - pad_r - 16. - sw, top, sw, bar.top() - top - 14.);
            let l = pad_l + 24.;
            (s, l, (s.left() - l - 24.).max(200.))
        } else {
            let s = rect(pad_l + 16., top, sw, bar.top() - top - 14.);
            let l = s.right() + 24.;
            (s, l, (w - pad_r - l - 26.).max(200.))
        };
        let main = rect(left, top + 59., main_w, (bar.top() - top - 68.).max(100.));
        let body = rect(left, main.top(), main.width(), main.height());
        let transition = self.v.transition;
        let reveal = matches!(transition, Transition::Reveal);
        if reveal && self.v.entered < 0. {
            self.v.entered = ctx.time;
        }
        let t = if ctx.theme.reduce_motion || !reveal {
            0.
        } else {
            (1. - ((ctx.time - self.v.entered) as f32 / 0.29).clamp(0., 1.)).powi(3)
        };
        let slide = match transition {
            Transition::Slide(sign) if !ctx.theme.reduce_motion => {
                if self.v.transition_at < 0. {
                    self.v.transition_at = ctx.time;
                }
                let x = ((ctx.time - self.v.transition_at).max(0.) as f32 / 0.22).clamp(0., 1.);
                let ease = 1. - (1. - x).powi(3);
                if x < 1. {
                    ctx.request_repaint();
                }
                Some((sign, ease))
            }
            _ => None,
        };
        let (slide_y, slide_a) = match slide {
            Some((sign, ease)) => (sign * 24. * (1. - ease), ease),
            None => (0., 1.),
        };
        if t > 0. {
            ctx.request_repaint()
        }
        let expand = ctx
            .animate_bool(
                Id::new("full"),
                self.v.expanded,
                Tuning::new(if self.v.expanded { 0.53 } else { 0.31 }, 1.),
            )
            .clamp(0., 1.);
        let chrome = (1. - expand * 2.15).max(0.);
        if chrome > 0.001 {
            region(ctx, "content", body, |ui| {
                let clip = body.expand(42.);
                ui.clip = if reveal {
                    clip.scale_from_center(1. - 0.13 * t, 1. - 0.31 * t)
                } else {
                    clip
                };
                if let Some((sign, ease)) = slide {
                    if ease < 1. {
                        if let (Some(old_route), Some(old_page)) =
                            (self.v.prev_route.clone(), self.v.prev_page.clone())
                        {
                            let base_opacity = (1. - t) * chrome;
                            ui.add_enabled(false, |ui| {
                                ui.opacity = base_opacity * (1. - ease) / 0.4;
                                ui.in_rect(
                                    &old_route,
                                    body.translate(vec2(0., -sign * 24. * ease)),
                                    |ui| {
                                        ScrollArea::new()
                                            .id("page-old")
                                            .height(body.height())
                                            .fade(14., 36.)
                                            .insets(26., 40.)
                                            .show(ui, |ui| {
                                                ui.spacing = 10.;
                                                self.page(ui, Some(old_page.as_ref()))
                                            })
                                    },
                                )
                            });
                        }
                    }
                    if ease >= 1. {
                        self.v.prev_page = None;
                        self.v.prev_route = None;
                    }
                }
                ui.opacity = (1. - t) * chrome * slide_a;
                ui.in_rect(
                    &self.route.clone(),
                    body.translate(vec2(19. * t, slide_y)),
                    |ui| {
                        ScrollArea::new()
                            .id("page")
                            .height(body.height())
                            .fade(14., 36.)
                            .insets(26., 40.)
                            .show(ui, |ui| {
                                ui.spacing = 10.;
                                self.page(ui, p.as_deref())
                            })
                    },
                )
            });
            if let Some(done) = self.v.loading_done {
                let k = ((ctx.time - done) * 5.5) as f32;
                if k < 1. && !ctx.theme.reduce_motion {
                    region(ctx, "leaving", body, |ui| {
                        spinner(ui, body.center(), 1. - k)
                    })
                } else {
                    self.v.loading_done = None
                }
            }
            let side_corner = theme::panel_corner(22.);
            if !is_mobile_portrait {
                Panel::new("sidebar", side)
                    .presence(chrome)
                    .padding(11.)
                    .corner(side_corner)
                    .show(ctx, |ui| {
                        let a = theme::sidebar_fill_alpha();
                        let border_mul = if style.surface_style == 3 { 2.0 } else { 1.0 };
                        let mut p = ui.painter();
                        p.fill(side, side_corner, style.sidebar_tint.fade(a));
                        p.stroke(
                            side,
                            side_corner,
                            1.,
                            style
                                .border_tint
                                .fade((style.border_alpha * border_mul).clamp(0.08, 0.55)),
                        );
                        drop(p);
                        self.side(ui, narrow)
                    });
            }
            self.toolbar(ctx, rect(left, top, main.width(), 52.), chrome);
        }
        if expand > 0.001 {
            let full = rect(16., top, w - 32., side.height());
            self.full(ctx, full, expand);
        }
        if pane > 0.001 {
            let y = if expand > 0.5 { top } else { main.top() };
            let drawer_x = if style.sidebar_right && expand <= 0.5 {
                (side.left() - 14. - pw).max(16.) + (1. - pane) * 44.
            } else {
                w - 16. - pw + (1. - pane) * 44.
            };
            let area = rect(drawer_x, y, pw, side.bottom() - y);
            self.drawer(ctx, area, pane)
        }
        self.search_history(ctx, bar.top());
        if let Some(nav) = nav_bar {
            let nav_corner = match style.corner_style {
                0 => 10.0,
                2 => 24.0,
                3 => 29.0,
                _ => theme::panel_corner(22.),
            };
            Panel::new("mobile-nav", nav)
                .presence(chrome)
                .padding(0.)
                .corner(nav_corner)
                .show(ctx, |ui| {
                    let a = theme::sidebar_fill_alpha();
                    let border_mul = if style.surface_style == 3 { 2.0 } else { 1.0 };
                    let mut p = ui.painter();
                    p.fill(nav, nav_corner, style.sidebar_tint.fade(a));
                    p.stroke(
                        nav,
                        nav_corner,
                        1.,
                        style
                            .border_tint
                            .fade((style.border_alpha * border_mul).clamp(0.08, 0.55)),
                    );
                    drop(p);
                    self.mobile_nav(ui, nav);
                });
        }
        Panel::new("player", bar)
            .padding(0.)
            .corner(bar_corner)
            .show(ctx, |ui| {
                let tint = style.bar_color.unwrap_or(style.surface_tint);
                let fill_a = theme::bar_fill_alpha();
                let border_mul = if style.surface_style == 3 { 2.0 } else { 1.1 };
                let border_col = style
                    .border_tint
                    .fade((style.border_alpha * border_mul).clamp(0.10, 0.58));
                let mut p = ui.painter();
                p.fill(bar, bar_corner, tint.fade(fill_a));
                if style.player_style == 1 && !is_mobile_portrait {
                    // Docked bar: crisp top hairline only (no off-screen side/bottom borders).
                    p.fill(rect(bar.left(), bar.top(), bar.width(), 1.), 0., border_col);
                } else {
                    p.stroke(bar, bar_corner, 1., border_col);
                }
                drop(p);
                if is_mobile_portrait {
                    self.mobile_mini_player(ui, bar)
                } else {
                    self.bar(ui, bar)
                }
            });
        self.dj_panel(ctx);
        self.menu(ctx);
        self.credits_modal(ctx);
        self.artist_modal(ctx);
        if show_news {
            if self.news.as_mut().is_some_and(|news| news.show(ctx)) {
                self.news = None;
                ctx.request_repaint();
            }
        } else {
            self.updater.show(ctx, self.extra.reduce);
        }
        self.dj_dismiss(ctx);
    }
    fn search_history(&mut self, ctx: &mut Context, bottom: f32) {
        let mut allowed = self.v.search_history_open
            && !self.v.expanded
            && !self.v.fullscreen
            && self.v.pane == Pane::None
            && self.v.search_rect.width() > 1.;
        if self.v.search_history_open && !allowed {
            self.v.search_history_open = false;
        }
        let screen_w = ctx.screen.width();
        let search = self.v.search_rect;
        let items = self.history_items();
        let row_h = 64.;
        let pad = 14.;
        let pw = search.width().max(540.).min((screen_w - 32.).max(320.));
        let px = (search.center().x - pw * 0.5).clamp(16., (screen_w - 16. - pw).max(16.));
        let py = search.bottom() + 8.;
        let max_bottom = (bottom - 10.).max(py + 120.);
        let max_h = (max_bottom - py).max(150.);
        let natural = if items.is_empty() {
            pad * 2. + 28. + 6. + 48.
        } else {
            pad * 2. + 28. + 6. + items.len() as f32 * row_h + 6. + 36.
        };
        let ph = natural.min(max_h);
        let prect = rect(px, py, pw, ph);
        if allowed {
            let pointer_out = ctx
                .input
                .pointer
                .is_some_and(|p| ctx.input.pressed && !prect.contains(p) && !search.contains(p));
            let keyboard_blur =
                !self.v.editing && !ctx.input.down && !ctx.input.pressed && !ctx.input.released;
            if pointer_out || !ctx.input.focused || keyboard_blur {
                self.v.search_history_open = false;
                allowed = false;
                if pointer_out || keyboard_blur {
                    ctx.set_focus(None);
                }
            }
        }
        let open = allowed;
        let t = ctx.animate_bool(Id::new("search-history-open"), open, Tuning::SMOOTH);
        if t <= 0.001 {
            return;
        }
        let mut remove: Option<String> = None;
        let mut clear = false;
        let mut opened: Option<RecentItem> = None;
        let loading = self.v.history_loading;
        Panel::new("search-history", prect)
            .presence(t)
            .order(Order::Window)
            .padding(pad)
            .corner(theme::panel_corner(26.))
            .show(ctx, |ui| {
                ui.opacity *= t;
                ui.spacing = 6.;
                let h = row(ui, 28.);
                text(ui, h, i18n::tr("Search history"), 17., Weight::Bold, WHITE);
                if items.is_empty() {
                    let a = row(ui, 48.);
                    text(
                        ui,
                        a,
                        if loading {
                            "…"
                        } else {
                            i18n::tr("No recent searches yet.")
                        },
                        14.,
                        Weight::Regular,
                        MUTED,
                    );
                } else {
                    let list_h = (ui.available_height() - 48.).max(30.);
                    ScrollArea::new()
                        .id("search-history-list")
                        .height(list_h)
                        .fade(4., 14.)
                        .show(ui, |ui| {
                            ui.spacing = 0.;
                            for (i, item) in items.iter().enumerate() {
                                let b = row(ui, row_h);
                                if !b.intersects(&ui.clip) {
                                    continue;
                                }
                                let (r, hover) =
                                    hit(ui, ("history-row", i, &item.uri), b, &item.title);
                                let inside = ui
                                    .ctx
                                    .input
                                    .pointer
                                    .is_some_and(|p| r.rect.contains(p) && ui.clip.contains(p));
                                ui.painter().fill(
                                    b,
                                    14.,
                                    Color::white(if inside { 1. } else { hover } * 0.09),
                                );
                                let round = item.kind == EntityKind::Artist
                                    || item.uri.starts_with("spotify:user:")
                                    || item.uri.starts_with("spotify:author:");
                                self.cover(
                                    ui,
                                    sub(b, 4., 6., 52., 52.),
                                    &item.art,
                                    round,
                                    Icon::Music,
                                );
                                text(
                                    ui,
                                    sub(b, 66., 9., (b.width() - 112.).max(80.), 25.),
                                    &item.title,
                                    15.5,
                                    Weight::Semibold,
                                    WHITE,
                                );
                                text(
                                    ui,
                                    sub(b, 66., 34., (b.width() - 112.).max(80.), 21.),
                                    &item.subtitle,
                                    13.,
                                    Weight::Regular,
                                    MUTED,
                                );
                                let xa = ui.ctx.animate_bool(
                                    ui.make_id(("history-x", i, &item.uri)),
                                    inside && open,
                                    Tuning::SNAP,
                                );
                                if open && (inside || xa > 0.01) {
                                    let old = ui.opacity;
                                    ui.opacity *= xa.clamp(0., 1.);
                                    if icon(
                                        ui,
                                        ("history-remove", i, &item.uri),
                                        sub(b, b.width() - 44., 14., 36., 36.),
                                        Icon::Close,
                                        "Remove from search history",
                                        false,
                                    ) {
                                        remove = Some(item.uri.clone());
                                    }
                                    ui.opacity = old;
                                }
                                if open && r.clicked() {
                                    opened = Some(item.clone());
                                }
                            }
                        });
                    let f = row(ui, 36.);
                    let clear_label = i18n::tr("Clear search history");
                    let (fr, fh) = hit(ui, "clear-search-history", f, clear_label);
                    ui.painter().fill(f, 12., Color::white(fh * 0.06));
                    ui.painter().icon(
                        vec2(f.left() + 15., f.center().y),
                        16.,
                        Icon::Trash,
                        theme::text_muted().lerp(theme::text_primary(), fh),
                    );
                    text(
                        ui,
                        sub(f, 30., 0., f.width() - 34., 36.),
                        clear_label,
                        13.5,
                        Weight::Semibold,
                        MUTED.lerp(WHITE, fh),
                    );
                    if open && fr.clicked() {
                        clear = true;
                    }
                }
            });
        if let Some(uri) = remove {
            self.remove_history_item(&uri);
        }
        if clear {
            self.clear_history();
        }
        if let Some(item) = opened {
            self.v.search_history_open = false;
            self.v.editing = false;
            self.v.query.clear();
            ctx.set_focus(None);
            if Route::link(&item.uri).is_some() {
                self.open(ctx, &item.uri);
            } else {
                self.go(Route::Search(item.title));
            }
        }
    }

    fn toolbar(&mut self, ctx: &mut Context, a: Rect, chrome: f32) {
        let y = a.center().y;
        let x = a.left();
        Panel::new("history", rect(x, y - 21., 86., 42.))
            .presence(chrome)
            .corner(Corner::Capsule)
            .padding(0.)
            .show(ctx, |ui| {
                for (i, ic, label, enabled) in [
                    (0, Icon::ChevronLeft, i18n::tr("Back"), !self.v.past.is_empty()),
                    (1, Icon::ChevronRight, i18n::tr("Forward"), !self.v.forward.is_empty()),
                ] {
                    let b = rect(x + 3. + i as f32 * 40., y - 19., 38., 38.);
                    if !enabled {
                        ui.painter().icon(b.center(), 20., ic, theme::text_muted().fade(0.35))
                    } else if icon(ui, ("hist", i), b, ic, label, false) {
                        if i == 0 {
                            self.history_back()
                        } else {
                            self.history_forward()
                        }
                    }
                }
            });
        let (search_x, width) = if a.width() < 520. {
            let sx = x + 86. + 8.;
            let sw = (a.right() - 50. - 8. - sx).max(110.);
            (sx, sw)
        } else {
            let sw = (a.width() - 230.).clamp(220., 500.);
            (a.center().x - sw * 0.5, sw)
        };
        let search = rect(search_x, y - 21., width, 42.);
        let has_query = !self.v.query.is_empty();
        self.v.search_rect = search;
        Panel::new("search", search)
            .presence(chrome)
            .padding(3.)
            .corner(Corner::Capsule)
            .show(ctx, |ui| {
                let submit = ui.ctx.input.key(Key::Enter)
                    && !self.dj.editing
                    && matches!(self.route, Route::Search(_))
                    && self.v.menu.is_none();
                let edit_w = (width - 6. - if has_query { 34. } else { 0. }).max(60.);
                let r = ui.add(
                    TextEdit::new(&mut self.v.query)
                        .search()
                        .hint(if width < 365. {
                            i18n::tr("Search or paste a link")
                        } else {
                            i18n::tr("Search songs, artists, podcasts or paste a link")
                        })
                        .width(edit_w),
                );
                if has_query {
                    let clr = rect(search.right() - 36., y - 16., 32., 32.);
                    if icon(ui, "search-clear", clr, Icon::Close, i18n::tr("Clear search"), false) {
                        self.v.query.clear();
                        self.v.search_at = None;
                        self.v.search_history_open = true;
                        self.refresh_history(ui.ctx.time, false);
                        ui.ctx.set_focus(Some(r.id));
                        ui.ctx.request_repaint();
                    }
                }
                if self.v.focus_search {
                    ui.ctx.set_focus(Some(r.id));
                    self.v.focus_search = false;
                    ui.ctx.request_repaint()
                }
                self.v.editing = r.focused;
                if r.focused {
                    if self.v.query.trim().is_empty() {
                        if !self.v.search_history_open {
                            self.v.search_history_open = true;
                            self.refresh_history(ui.ctx.time, false);
                        }
                    } else if r.changed {
                        self.v.search_history_open = false;
                    }
                }
                if r.changed {
                    self.v.search_at = Some(ui.ctx.time + 0.31)
                }
                if submit || self.v.search_at.is_some_and(|at| ui.ctx.time >= at) {
                    let q = self.v.query.trim().to_owned();
                    self.v.search_at = None;
                    self.v.search_history_open = false;
                    if let Some(route) = Route::link(&q) {
                        self.go(route);
                        ui.ctx.set_focus(None)
                    } else {
                        let r = Route::Search(q.clone());
                        if matches!(self.route, Route::Search(_)) {
                            self.route = r.clone();
                            self.v.transition = Transition::Reveal;
                            self.v.transition_at = -1.;
                            self.v.entered = -1.;
                            self.ensure(&r);
                        } else {
                            self.go(r)
                        }
                        if submit {
                            self.extra.remember(&q);
                            ui.ctx.set_focus(None)
                        }
                    }
                }
            });
        let b = rect(a.right() - 42., y - 21., 42., 42.);
        region(ctx, "tools", a, |ui| {
            ui.opacity = chrome;
            let (r, t) = hit(ui, "me", b, i18n::tr("Profile and settings"));
            let priv_on = self
                .v
                .private_session_until
                .is_some_and(|u| std::time::Instant::now() < u);
            ui.painter().stroke(
                b.expand(2.),
                Corner::Capsule,
                if priv_on { 2. } else { 1. },
                if priv_on {
                    theme::accent()
                } else {
                    Color::white(0.3 + t * 0.6)
                },
            );
            if let Some(p) = self.pages.get(&Route::Profile).cloned() {
                if let Page::Profile(user) = p.as_ref() {
                    self.cover(ui, b, &user.avatar, true, Icon::User)
                }
            } else {
                ui.painter().icon(b.center(), 23., Icon::User, WHITE)
            }
            if r.secondary_clicked {
                self.v.private_menu_open ^= true;
            } else if r.clicked() {
                if let Some(uri) = self.current_user_uri() {
                    self.go(Route::User(uri));
                } else {
                    self.reload(Route::Profile);
                    self.go(Route::Profile);
                }
            }
        });
        if self.v.private_menu_open {
            let pop = rect(b.right() - 210., b.bottom() + 8., 210., 178.);
            region(ctx, "priv-menu", pop, |ui| {
                surface(ui, pop, 16., 0.92);
                text(
                    ui,
                    sub(pop, 14., 8., pop.width() - 28., 22.),
                    i18n::tr("Private Session"),
                    13.5,
                    Weight::Bold,
                    theme::accent(),
                );
                let opts: &[(&str, Option<u64>)] = &[
                    (i18n::tr("Off"), None),
                    ("30 min", Some(30 * 60)),
                    ("1 hr", Some(60 * 60)),
                    ("2 hr", Some(120 * 60)),
                ];
                for (i, (lbl, secs)) in opts.iter().enumerate() {
                    let row_b = sub(pop, 10., 34. + i as f32 * 34., pop.width() - 20., 30.);
                    let on = match secs {
                        None => self.v.private_session_until.is_none(),
                        Some(_) => false,
                    };
                    if pill(ui, ("priv-opt", i), row_b, lbl, None, on) {
                        self.v.private_session_until =
                            secs.map(|s| std::time::Instant::now() + std::time::Duration::from_secs(s));
                        if self.v.private_session_until.is_some() {
                            if let Some(p) = &self.presence {
                                p.clear();
                            }
                            ui.ctx.toast(Some(Icon::Moon), i18n::tr("Private Session"));
                        } else {
                            self.v.last_presence = None;
                            ui.ctx.toast(Some(Icon::Check), i18n::tr("Private Session"));
                        }
                        self.v.private_menu_open = false;
                    }
                }
            });
        }
    }
    fn side(&mut self, ui: &mut Ui, narrow: bool) {
        let a = ui.available();
        ui.clip = ui.clip.intersect(a);
        let x = a.left();
        let w = a.width();
        let y = a.top();
        if narrow {
            logo(ui, rect(x + 8., y + 10., 30., 30.))
        }
        if !narrow {
            text(
                ui,
                rect(x + 12., y + 4., (w - 48.).max(0.), 40.),
                i18n::tr("Library"),
                22.,
                Weight::Bold,
                WHITE,
            );
            if !self.extra.compact
                && icon(
                    ui,
                    "collapse",
                    rect(a.right() - 35., y + 9., 32., 32.),
                    if theme::live().sidebar_right {
                        Icon::ChevronRight
                    } else {
                        Icon::ChevronLeft
                    },
                    i18n::tr("Collapse sidebar"),
                    false,
                )
            {
                self.extra.compact = true
            }
        } else if hit(ui, "expand-side", rect(x, y, w, 48.), i18n::tr("Expand sidebar"))
            .0
            .clicked()
        {
            self.extra.compact = false
        }
        let links = [
            (
                Icon::Home,
                i18n::tr("Home"),
                Route::home(),
                matches!(self.route, Route::Home(_)),
            ),
            (
                Icon::Search,
                i18n::tr("Search"),
                Route::Search(String::new()),
                matches!(self.route, Route::Search(_)),
            ),
            (
                Icon::Mic,
                i18n::tr("Podcasts"),
                Route::Podcasts,
                self.route == Route::Podcasts,
            ),
            (
                Icon::Library,
                i18n::tr("Your Library"),
                Route::library(),
                matches!(self.route, Route::Library(_)),
            ),
            (
                Icon::Heart,
                i18n::tr("Liked Songs"),
                Route::item(LIKED),
                self.route.uri() == LIKED,
            ),
            (
                Icon::Clock,
                i18n::tr("Recents"),
                Route::Recents(0),
                matches!(self.route, Route::Recents(_)),
            ),
            (
                Icon::Download,
                i18n::tr("Downloads"),
                Route::Downloads,
                self.route == Route::Downloads,
            ),
            (
                Icon::Folder,
                i18n::tr("Local Files"),
                Route::Files,
                self.route == Route::Files,
            ),
            (
                Icon::Star,
                i18n::tr("Wrapped"),
                Route::Stats,
                self.route == Route::Stats,
            ),
        ];
        let step = if a.height() < 580. { 35. } else { 40. };
        let top = y + 58.;
        let active = links.iter().position(|v| v.3);
        let pos = ui.ctx.animate(
            ui.make_id("nav"),
            active.unwrap_or(0) as f32,
            Tuning::SMOOTH,
        );
        if active.is_some() {
            let b = rect(x, top + pos * step, w, step - 3.);
            surface(ui, b, 16., 0.8);
            ui.painter()
                .fill(b, theme::corner(16.), theme::accent().fade(0.14))
        }
        for (i, (ic, label, route, on)) in links.into_iter().enumerate() {
            let b = rect(x, top + i as f32 * step, w, step - 3.);
            if nav(ui, i, b, label, ic, on, narrow) {
                self.navigate_side(route, i);
                if ic == Icon::Search {
                    self.v.focus_search = true
                }
            }
        }
        let b = rect(x, a.bottom() - 42., w, 42.);
        if nav(
            ui,
            99,
            b,
            i18n::tr("Settings"),
            Icon::Gear,
            self.route == Route::Settings,
            narrow,
        ) {
            self.navigate_side(Route::Settings, 10)
        }
        let y = top + step * 9. + 12.;
        if b.top() - y < 45. {
            return;
        }
        ui.painter().fill(
            rect(x + 7., y, w - 14., 1.),
            0.,
            if theme::live().light {
                Color::black(0.10)
            } else {
                Color::white(0.10)
            },
        );
        if !narrow {
            text(
                ui,
                rect(x + 12., y + 12., w - 54., 32.),
                &i18n::tr_str("SAVED"),
                11.5,
                Weight::Bold,
                FAINT,
            )
        }
        if icon(
            ui,
            "create",
            rect(a.right() - 38., y + 10., 36., 36.),
            Icon::Plus,
            i18n::tr("Create"),
            false,
        ) {
            self.popup(ui.ctx, Menu::Create)
        }
        if b.top() - y < 88. {
            return;
        }
        if let Some(p) = self.pages.get(&Route::library()).cloned() {
            if let Page::Library(lib) = p.as_ref() {
                ui.in_rect("playlists", rect(x, y + 50., w, b.top() - y - 54.), |ui| {
                    ScrollArea::new().fade(7., 20.).show(ui, |ui| {
                        ui.spacing = 2.;
                        for item in lib
                            .items
                            .iter()
                            .filter(|i| i.uri != LIKED && i.uri != LIKED_SONGS_URI)
                        {
                            let b = row(ui, 46.);
                            if !ui.clip.intersects(&b) {
                                continue;
                            }
                            let menu = Menu::library_item(item);
                            self.v.right_targets.push((b, menu.clone()));
                            let (r, h) = hit(ui, &item.uri, b, &item.name);
                            let on = self.route.uri() == item.uri;
                            ui.painter().fill(
                                b,
                                13.,
                                Color::white(if on { 0.14 } else { h * 0.08 }),
                            );
                            let cover = sub(b, 6., 6., 34., 34.);
                            if item.kind == LibraryKind::Folder {
                                ui.painter().icon(cover.center(), 24., Icon::Folder, theme::accent())
                            } else {
                                self.cover(
                                    ui,
                                    cover,
                                    &item.art,
                                    item.kind == LibraryKind::Artist,
                                    Icon::Music,
                                )
                            }
                            if !narrow {
                                text(
                                    ui,
                                    sub(b, 50., 0., w - 59., 46.),
                                    &item.name,
                                    14.,
                                    Weight::Medium,
                                    if on { WHITE } else { MUTED },
                                )
                            }
                            if r.clicked() {
                                let route = if item.kind == LibraryKind::YourEpisodes {
                                    Some(Route::item(&format!(
                                        "spotify:playlist:{YOUR_EPISODES_PLAYLIST_ID}"
                                    )))
                                } else {
                                    Route::link(&item.uri)
                                };
                                if let Some(route) = route {
                                    self.navigate_side(route, 6);
                                } else {
                                    self.open(ui.ctx, &item.uri)
                                }
                            }
                            if r.secondary_clicked {
                                let menu = Menu::library_item(item);
                                self.popup(ui.ctx, menu)
                            }
                        }
                    })
                })
            }
        }
    }
    fn mobile_nav(&mut self, ui: &mut Ui, a: Rect) {
        let items = [
            (Icon::Home, i18n::tr("Home"), Route::home(), matches!(self.route, Route::Home(_))),
            (Icon::Search, i18n::tr("Search"), Route::Search(String::new()), matches!(self.route, Route::Search(_))),
            (Icon::Library, i18n::tr("Library"), Route::library(), matches!(self.route, Route::Library(_))),
            (Icon::Heart, i18n::tr("Likes"), Route::item(LIKED), self.route.uri() == LIKED),
            (Icon::Gear, i18n::tr("Settings"), Route::Settings, self.route == Route::Settings),
        ];
        let style = theme::live();
        let slot_w = a.width() / items.len() as f32;
        for (idx, (ic, label, route, on)) in items.into_iter().enumerate() {
            let b = rect(a.left() + idx as f32 * slot_w, a.top(), slot_w, a.height());
            let (r, h) = hit(ui, ("mnav", idx), b, label);
            let col = if on {
                if ic == Icon::Heart { PINK } else { style.accent }
            } else {
                MUTED.lerp(WHITE, h)
            };
            ui.painter().icon(vec2(b.center().x, b.top() + 22.), 21., ic, col);
            center(
                ui,
                rect(b.left() + 2., b.top() + 36., b.width() - 4., 18.),
                label,
                10.5,
                if on { Weight::Semibold } else { Weight::Regular },
                if on { WHITE } else { MUTED },
            );
            if r.clicked() {
                self.v.expanded = false;
                self.go(route);
            }
        }
    }

    fn mobile_mini_player(&mut self, ui: &mut Ui, a: Rect) {
        let audio = self.audio.clone();
        let style = theme::live();
        let cov_sz = 44.;
        let cover = rect(a.left() + 10., a.center().y - cov_sz * 0.5, cov_sz, cov_sz);
        let right_pad = 104.;
        let tx = cover.right() + 10.;
        let tw = (a.right() - right_pad - tx).max(40.);
        if let Some(t) = &audio.now_playing {
            let eff = self.extra.cover_style;
            let spin_mul = match self.extra.cover_spin_speed {
                0 => 0.55,
                2 => 2.40,
                _ => 1.25,
            };
            let spin = if audio.is_playing() && self.extra.cover_spin && !self.extra.reduce && matches!(eff, 2 | 3) {
                ui.ctx.request_repaint_after(Duration::from_millis(if self.extra.eco { 40 } else { 20 }));
                (ui.ctx.time * spin_mul) as f32
            } else {
                0.
            };
            match eff {
                1 => {
                    self.cover(ui, cover, &t.art, false, Icon::Music);
                    let top = vec2(cover.center().x, cover.min.y + 1.);
                    let bl = vec2(cover.min.x + 1., cover.max.y - 1.);
                    let br = vec2(cover.max.x - 1., cover.max.y - 1.);
                    let prev_clip = ui.clip;
                    ui.clip = prev_clip.intersect(cover);
                    {
                        let mut p = ui.painter();
                        let mask = Color::hex(0x0b0b0f).fade(0.92);
                        p.line(vec2(cover.min.x, cover.min.y), (top + bl) * 0.5 - vec2(6., 3.), 12., mask);
                        p.line(vec2(cover.max.x, cover.min.y), (top + br) * 0.5 + vec2(6., -3.), 12., mask);
                        let edge = theme::accent().fade(0.9);
                        p.line(top, bl, 1.5, edge);
                        p.line(bl, br, 1.5, edge);
                        p.line(br, top, 1.5, edge);
                    }
                    ui.clip = prev_clip;
                }
                2 => {
                    self.cover(ui, cover, &t.art, true, Icon::Music);
                    let mut p = ui.painter();
                    p.gradient(cover, Corner::Capsule, Color::hex(0x88f7ff).fade(0.24), Color::hex(0xff7ce5).fade(0.18), vec2(spin.cos(), spin.sin()));
                    p.stroke(cover, Corner::Capsule, 1.4, Color::white(0.38));
                    let hole = Rect::from_center_size(cover.center(), vec2(cover.width() * 0.16, cover.width() * 0.16));
                    p.fill(hole, Corner::Capsule, Color::hex(0x08080b).fade(0.92));
                }
                3 => {
                    self.cover(ui, cover, &t.art, true, Icon::Music);
                    let mut p = ui.painter();
                    p.gradient(cover, Corner::Capsule, Color::white(0.16), Color::black(0.12), vec2(spin.cos(), spin.sin()));
                    p.stroke(cover, Corner::Capsule, 1.5, theme::accent().fade(0.65));
                }
                _ => {
                    self.cover(ui, cover, &t.art, false, Icon::Music);
                }
            }
            text(ui, rect(tx, a.top() + 12., tw, 22.), &t.title, 13.5, Weight::Semibold, WHITE);
            text(ui, rect(tx, a.top() + 33., tw, 18.), &t.artist_names, 11.5, Weight::Regular, MUTED);
            if a.duration_bar_eligible(&audio) {
                let frac = (audio.position_ms as f32 / audio.duration_ms.max(1) as f32).clamp(0., 1.);
                let track_r = rect(a.left() + 12., a.bottom() - 4., a.width() - 24., 2.5);
                let mut p = ui.painter();
                p.fill(track_r, 2., Color::white(0.16));
                p.fill(rect(track_r.left(), track_r.top(), track_r.width() * frac, 2.5), 2., style.accent);
            }
        } else {
            ui.painter().fill(cover, theme::corner(10.), Color::white(0.08));
            text(ui, rect(tx, a.top() + 20., tw, 22.), i18n::tr("Not playing"), 13.5, Weight::Medium, MUTED);
        }
        let expand_area = rect(a.left(), a.top(), (a.width() - right_pad).max(80.), a.height());
        if hit(ui, "mini-expand", expand_area, i18n::tr("Now Playing")).0.clicked() && audio.now_playing.is_some() {
            self.v.expanded = true;
            self.v.stage.reset = true;
        }
        let play_r = rect(a.right() - 92., a.center().y - 20., 40., 40.);
        if icon(
            ui,
            "mini-play",
            play_r,
            if audio.is_playing() { Icon::Pause } else { Icon::Play },
            i18n::tr("Play / Pause"),
            true,
        ) {
            self.toggle();
        }
        let next_r = rect(a.right() - 48., a.center().y - 20., 40., 40.);
        if icon(ui, "mini-next", next_r, Icon::Forward, i18n::tr("Next"), false) {
            self.skip(1);
        }
    }
}
trait DurationBarExt {
    fn duration_bar_eligible(&self, state: &PlayerState) -> bool;
}
impl DurationBarExt for Rect {
    fn duration_bar_eligible(&self, state: &PlayerState) -> bool {
        state.duration_ms > 0
    }
}
fn nav(ui: &mut Ui, key: usize, b: Rect, label: &str, i: Icon, on: bool, narrow: bool) -> bool {
    let (r, h) = hit(ui, ("nav-btn", key), b, label);
    let d = press(ui, &r);
    let c = if on { WHITE } else { MUTED.lerp(WHITE, h) };
    let style = theme::live();
    let mut p = ui.painter();
    p.fill(
        b.shrink(d * 2.),
        theme::corner(15.),
        if style.light {
            Color::black(h * 0.06)
        } else {
            Color::white(h * 0.08)
        },
    );
    p.icon(
        vec2(b.left() + 23., b.center().y),
        21. - d * 2.,
        i,
        if i == Icon::Heart {
            PINK
        } else if on {
            style.accent
        } else if style.light {
            theme::text_muted().lerp(theme::text_primary(), h)
        } else {
            c
        },
    );
    if narrow {
        if r.hovered {
            tooltip(ui.ctx, r.id, b, label)
        }
    } else {
        text(
            ui,
            sub(b, 46., 0., b.width() - 50., b.height()),
            label,
            15.5,
            Weight::Semibold,
            c,
        )
    }
    r.clicked()
}
