//! Updating Modivi, in the window: GitHub asked once a day (or from the settings), the quiet note in the side menu,
//! the window with what is new and «Обновить», the question before a beta goes back to the stable version, and the
//! settings' part. Asking GitHub, the download and the swap of the programs are `update.rs`.

use super::update::{CURRENT, DAY, Found, NEWS, Release, built, check, clear, fetch, news_text, repo, restart, side, swap, tidy};
use crate::game::prefs;
use crate::game::version::pre_release;
use crate::time::now;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::screens::setup::Part;
use crate::{App, Msg};
use eframe::egui::{self, Button, RichText};
use std::cmp::Ordering;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// Which window is open.
#[derive(Clone, Copy, PartialEq)]
enum Showing {
    Release, // the new version on GitHub: its notes, «Обновить»
    Back,    // the question before the beta goes back to the stable version
    News,    // the article about this version, built in: after an update, or from the settings
}

/// What the open window shows, made when it opens and let go of when it closes: the article, its pictures.
struct Reading {
    showing: Showing,
    article: crate::ui::markdown::Article,
    shelf: crate::ui::images::Shelf,
}

/// Updating Modivi: what GitHub said and how far an update has got. One field of `App`.
#[derive(Default)]
pub struct Update {
    found: Option<Release>,
    stable: Option<Release>,          // for a beta, betas switched off: the finished version it can go back to
    back: bool,                       // `stage` is about that one, not about `found`
    back_asked: bool,                 // its button was pressed before GitHub had told which one it is
    stage: Stage,
    open: Option<Showing>,            // the window open
    reading: Option<Reading>,         // what it shows
    news_due: bool,                   // the article about this version opens by itself, once the window is ready
    said: Option<Result<(), String>>, // for the settings: what «Проверить сейчас» found (Ok: this is the newest)
    next: Option<Instant>,            // when to ask GitHub again; None before the first frame
    auto: bool,                       // the setting: ask once a day by itself
    betas: bool,                      // the setting: betas are offered too
    looked: bool,                     // `betas` as it was at the last look: `found` and `said` are its answer
    asked: bool,                      // «Проверить сейчас» was pressed
    switched: bool,                   // a setting was changed, to be saved
    began: bool,                      // the first frame was begun
    let_go: bool,                     // the old program (after an update) was let go: once the first frame was drawn
    seek: bool,                       // the settings' part is to be scrolled to: opened by the version (`App::open_updates`)
}

#[derive(Default)]
enum Stage {
    #[default]
    Idle,
    Checking,
    Getting { done: Arc<AtomicU64>, total: u64, stop: Arc<AtomicBool> },
    Ready, // the new version is in place: it opens on the next start
    Restarting,
    Failed(String),
}

/// What came back from the background.
pub enum Event {
    Checked(Result<Box<Found>, String>, bool), // bool: asked for in the settings
    Got(Result<(), String>),                   // downloaded, checked and put in place
    Restarted(Result<(), String>),
}

impl Update {
    /// Before the first frame: whether the article is due must be known before the tour, which marks itself seen and
    /// lets no `update_frame` run under it (a small folder is read before the first frame, and the tour starts in it).
    pub(crate) fn start(root: &std::path::Path) -> Self {
        Update { news_due: news_new(root), ..Default::default() }
    }

    /// The release `stage` is about.
    fn going(&self) -> Option<&Release> {
        if self.back { self.stable.as_ref() } else { self.found.as_ref() }
    }

    pub(crate) fn under_way(&self) -> bool {
        matches!(self.stage, Stage::Getting { .. } | Stage::Ready | Stage::Restarting)
    }

    /// Opens the window of the new version, or (`back`) of the stable one to go back to. While one of them is under way, it
    /// is that one's; and what went wrong with one is not said of the other.
    fn show(&mut self, back: bool) {
        if self.back != back && !self.under_way() {
            (self.back, self.stage) = (back, Stage::Idle);
        }
        self.open = Some(if self.back { Showing::Back } else { Showing::Release });
    }
}

/// Whether the built-in article is news here: Modivi was used before (the tour was seen) with a version older
/// than the article. On a first start it is not, and it is marked as read: the tour shows the way around, and the
/// article waits in the settings.
fn news_new(root: &std::path::Path) -> bool {
    if built::VERSION.is_empty() {
        return false;
    }
    let seen = prefs::setting(root, prefs::NEWS_SEEN);
    if seen.as_str().is_some_and(|v| crate::game::version::cmp_ver(v, built::VERSION) != Ordering::Less) {
        return false;
    }
    if prefs::setting(root, prefs::TOUR).is_null() {
        prefs::save_setting(root, prefs::NEWS_SEEN, built::VERSION.into());
        return false;
    }
    true
}

impl App {
    /// Each frame but the tour's. The first one reads the settings; the next, once the first was drawn, tidies up after
    /// an update (and says it went well). Then GitHub is asked once a day, or when «Проверить сейчас» was pressed. After an
    /// update, the article about the new version opens once, as soon as the window is ready.
    pub(crate) fn update_frame(&mut self) {
        if self.update.next.is_none() {
            self.update.auto = prefs::setting(&self.root, prefs::UPDATE_AUTO).as_bool().unwrap_or(true);
            self.update.betas = prefs::setting(&self.root, prefs::UPDATE_BETAS).as_bool().unwrap_or(false);
            self.update.looked = self.update.betas;
            let last = prefs::setting(&self.root, prefs::UPDATE_CHECKED).as_u64().unwrap_or(0);
            self.update.next = Some(Instant::now() + Duration::from_secs((last + DAY).saturating_sub(now()).min(DAY)));
        }
        self.frame_drawn();
        let ready = self.report.is_some() && !self.busy() && self.tour.is_none() && self.ask.open.is_none() && !self.access.welcoming();
        if self.update.news_due && ready && self.update.open.is_none() {
            self.update.news_due = false;
            self.update.open = Some(Showing::News);
        }
        let u = &mut self.update;
        if u.switched {
            u.switched = false;
            prefs::save_setting(&self.root, prefs::UPDATE_AUTO, u.auto.into());
            prefs::save_setting(&self.root, prefs::UPDATE_BETAS, u.betas.into());
        }
        // Betas were switched on or off: what was found is forgotten and looked for anew (by itself only where Modivi may
        // ask by itself). Not from under a download, nor a version already in place: those go on. Nor from under the open
        // window, which may be telling why the update failed.
        if u.looked != u.betas && matches!(u.stage, Stage::Idle | Stage::Failed(_)) && matches!(u.open, None | Some(Showing::News)) {
            (u.looked, u.stage, u.found, u.stable, u.said, u.back_asked) = (u.betas, Stage::Idle, None, None, None, false);
            u.asked |= u.auto;
        }
        let due = u.auto && u.next.is_some_and(|n| Instant::now() >= n);
        if (due || u.asked) && matches!(u.stage, Stage::Idle | Stage::Failed(_)) && repo().is_some() {
            let asked = std::mem::take(&mut u.asked);
            (u.stage, u.said, u.next) = (Stage::Checking, None, Some(Instant::now() + Duration::from_secs(DAY)));
            prefs::save_setting(&self.root, prefs::UPDATE_CHECKED, now().into());
            let betas = u.betas;
            self.spawn(move || Msg::Update(Event::Checked(check(betas).map(Box::new), asked)));
        }
        if matches!(self.update.stage, Stage::Getting { .. }) {
            self.ctx.request_repaint_after(Duration::from_millis(150)); // how far the download is
        }
    }

    /// Each frame, the tour's too: from the second one on, the first was drawn.
    pub(crate) fn frame_drawn(&mut self) {
        if !std::mem::replace(&mut self.update.began, true) {
            return;
        }
        // The first frame was drawn: the graphics card chosen can.
        static DREW: std::sync::Once = std::sync::Once::new();
        DREW.call_once(|| {
            crate::own_crash::drawn();
            prefs::card_drew(&self.root);
        });
        // And the new version runs: only now is the old program let go. Let go before, a new one that fell in its
        // first frame had nothing to go back to (`update::restart_with` gives the old one its name back).
        if !std::mem::replace(&mut self.update.let_go, true)
            && let Ok(exe) = std::env::current_exe()
        {
            if !self.place.came() && (side(&exe, "old").exists() || side(&exe, "del").exists()) {
                self.log.push(t!("update-done", version = CURRENT));
            }
            #[cfg(windows)]
            let root = self.root.clone();
            std::thread::spawn(move || {
                #[cfg(windows)]
                crate::os::direct3d::tidy(&root);
                tidy(&exe);
            });
            self.place_settle();
        }
    }

    /// Only dismiss the article opened by Help, never the separate release prompt.
    pub(crate) fn close_help_news(&mut self) {
        if self.reading_news() {
            self.update.open = None;
            self.update_forget();
        }
    }

    /// Only the bundled article may be drawn in front of Help.
    pub(crate) fn reading_news(&self) -> bool {
        self.update.open == Some(Showing::News)
    }

    /// The article about this version, also available from Help and More.
    pub(crate) fn open_news(&mut self) {
        if !built::VERSION.is_empty() {
            self.update.open = Some(Showing::News);
        }
    }

    pub(crate) fn update_event(&mut self, e: Event) {
        match e {
            Event::Checked(found, asked) => {
                // Only the look ends: a download begun meanwhile («Обновить» was there) goes on, and is shown.
                if matches!(self.update.stage, Stage::Checking) {
                    self.update.stage = Stage::Idle;
                }
                // Betas were switched on or off meanwhile: this answers the question before that. «Проверить сейчас» still
                // waits for its answer, so GitHub is asked again.
                if self.update.looked != self.update.betas {
                    self.update.asked |= asked;
                    return;
                }
                let back = std::mem::take(&mut self.update.back_asked);
                if let Ok(f) = &found
                    && !(self.update.back && self.update.under_way())
                {
                    self.update.stable = f.stable.clone();
                    if back && f.stable.is_some() {
                        self.update.show(true);
                    }
                }
                match found.map(|f| f.newer) {
                    Ok(Some(r)) => {
                        if self.update.found.as_ref() != Some(&r) {
                            if self.update.open == Some(Showing::Release) {
                                self.update_forget(); // made again from the new notes
                            }
                            self.update.found = Some(r);
                        }
                    }
                    Ok(None) => {
                        self.update.found = None;
                        self.update.said = asked.then_some(Ok(()));
                    }
                    // A look on its own that failed says nothing: it is tried again tomorrow.
                    Err(e) => self.update.said = asked.then_some(Err(e)),
                }
            }
            Event::Got(Ok(())) => self.update.stage = Stage::Ready,
            Event::Got(Err(e)) => self.update.stage = if e.is_empty() { Stage::Idle } else { Stage::Failed(e) },
            Event::Restarted(Ok(())) => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Event::Restarted(Err(e)) => {
                self.update.show(self.update.back);
                self.update.stage = Stage::Failed(e);
            }
        }
    }

    /// Lets go of what the window showed: its article, the textures of its pictures, and the pictures' bytes in
    /// egui's loaders (they load again if the window opens again).
    fn update_forget(&mut self) {
        if let Some(r) = self.update.reading.take() {
            for url in &r.article.pictures {
                self.ctx.forget_image(url);
                self.ctx.forget_image(&format!("{url}#thumb"));
            }
        }
    }

    /// The article for the window that opens: the new version's notes, or the article about this version (its
    /// pictures handed to egui's loaders as they are in the program: nothing is copied).
    fn update_read(&self, showing: Showing) -> Reading {
        let glyph = |c| self.ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::default(), c));
        let article = match showing {
            Showing::Release | Showing::Back => crate::ui::markdown::article(self.update.found.as_ref().map_or("", |r| &r.notes), glyph, None),
            Showing::News => {
                for (name, bytes) in built::PICTURES {
                    self.ctx.include_bytes(format!("{NEWS}{name}"), *bytes);
                }
                prefs::save_setting(&self.root, prefs::NEWS_SEEN, built::VERSION.into());
                crate::ui::markdown::article(news_text(crate::i18n::current()), glyph, Some(NEWS))
            }
        };
        Reading { showing, article, shelf: Default::default() }
    }

    /// «Обновить» (or «Вернуть»): that version is downloaded, checked and put in place, in the background.
    fn update_get(&mut self) {
        // Once: a second download would write into the same file.
        if self.update.under_way() {
            return;
        }
        let Some(a) = self.update.going().and_then(|r| r.file.clone()) else { return };
        let Ok(exe) = std::env::current_exe() else {
            self.update.stage = Stage::Failed(t!("update-error-folder"));
            return;
        };
        let (done, stop) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicBool::new(false)));
        self.update.stage = Stage::Getting { done: done.clone(), total: a.size, stop: stop.clone() };
        self.spawn(move || Msg::Update(Event::Got(fetch(&a, &exe, &done, &stop).and_then(|new| finish_download(&exe, &new, &stop)))));
    }

    /// «Перезапустить»: the new version opens; this one closes once it has.
    fn update_restart(&mut self) {
        let Ok(exe) = std::env::current_exe() else { return };
        self.update.stage = Stage::Restarting;
        let root = prefs::main_root();
        self.spawn(move || {
            crate::start::let_go(); // the new one opens while this one runs
            let started = restart(&exe);
            if started.is_err() {
                crate::start::hold_again(&root);
            }
            Msg::Update(Event::Restarted(started))
        });
    }

    /// A quiet note at the bottom of the side menu while there is a newer version, or one is being put in. The stable
    /// version a beta can go back to has none till then.
    pub(crate) fn update_note(&mut self, ui: &mut egui::Ui) {
        let u = &self.update;
        let Some(r) = (if u.under_way() { u.going() } else { u.found.as_ref() }) else { return };
        let (text, button) = match &u.stage {
            Stage::Getting { done, total, .. } => {
                let percent = (done.load(Relaxed) * 100 / (*total).max(1)).min(100);
                (t!("update-note-getting", version = &r.version, percent = percent), Some(if u.back { t!("common-more") } else { t!("update-note-open") }))
            }
            Stage::Ready => (t!("update-note-ready", version = &r.version), Some(t!("update-restart"))),
            Stage::Restarting => (t!("update-restarting", version = &r.version), None),
            _ => (t!("update-note", version = &r.version, beta = r.beta as u8), Some(t!("update-note-open"))),
        };
        // Only a restart waits for the changes to end; reading about the new version does not.
        let free = !self.busy() || !matches!(self.update.stage, Stage::Ready);
        let mut clicked = false;
        ui.add_space(6.0);
        if crate::ui::compact(ui.available_width()) {
            // The compact menu: the icon alone, what the note says in its tip; pressed, it does what its button does.
            let words = button.as_ref().map_or_else(|| text.clone(), |b| t!("update-note-compact", note = text.as_str(), button = b.as_str()));
            let b = Button::new(icons::atom(Icon::Down, 18.0)).min_size(egui::vec2(ui.available_width(), 36.0));
            let b = ui.add_enabled(free, b).tip(words.as_str()).on_disabled_hover_text(t!("update-restart.busy"));
            crate::ui::name_for_reader(&b, || words.clone());
            clicked = b.clicked() && button.is_some();
        } else {
            let frame = egui::Frame::new().fill(ACCENT.gamma_multiply(0.12)).stroke(egui::Stroke::new(1.0, ACCENT.gamma_multiply(0.45))).corner_radius(12.0);
            frame.inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    icons::show(ui, Icon::Down, 16.0, GREEN);
                    ui.add(egui::Label::new(RichText::new(text).small()).wrap());
                });
                if let Some(b) = button {
                    ui.add_space(2.0);
                    clicked = ui.add_enabled(free, Button::new(RichText::new(b).small())).on_disabled_hover_text(t!("update-restart.busy")).clicked();
                }
            });
        }
        if clicked {
            match self.update.stage {
                Stage::Ready => self.update_restart(),
                _ => self.update.show(false),
            }
        }
    }

    /// The window: an article, laid out like a magazine page (`markdown::show_article`). For a new version on
    /// GitHub, its notes, «Обновить», and then how it goes; for this version, what is new in it.
    pub(crate) fn update_window(&mut self, ctx: &egui::Context) {
        let Some(showing) = self.update.open else { return };
        if showing != Showing::News && self.update.going().is_none() {
            self.update.open = None;
            self.update_forget();
            return;
        }
        if showing == Showing::Back {
            return self.back_window(ctx);
        }
        if self.update.reading.as_ref().is_none_or(|r| r.showing != showing) {
            self.update_forget();
            self.update.reading = Some(self.update_read(showing));
        }
        let busy = self.busy();
        let Update { found, stage, reading: Some(reading), .. } = &mut self.update else { return };
        let (kicker, title, sub) = match (showing, found.as_ref()) {
            (Showing::Release, Some(r)) => {
                let beta = r.beta as u8;
                (t!("update-kicker", version = &r.version, beta = beta), t!("update-window", version = &r.version, beta = beta), Some(t!("update-window-have", version = CURRENT)))
            }
            _ => (t!("update-news-kicker", version = built::VERSION), t!("update-news-title"), None),
        };
        let head = crate::ui::markdown::Head { kicker: &kicker, title: &title, sub: sub.as_deref() };
        let screen = ctx.content_rect();
        let wide = (screen.width() - 64.0).clamp(360.0, 720.0);
        let tall = (screen.height() - 56.0).max(240.0);
        let v = ctx.global_style().visuals.clone();
        let frame = egui::Frame::new().fill(v.window_fill).stroke(v.window_stroke).shadow(v.window_shadow).corner_radius(16.0);
        let foot_key = egui::Id::unique("update-foot");
        let foot = ctx.data(|d| d.get_temp::<f32>(foot_key)).unwrap_or(72.0);
        let empty = found.as_ref().is_some_and(|r| r.notes.trim().is_empty()) && showing == Showing::Release;
        let mut press = None;
        let resp = egui::Modal::new(egui::Id::unique("update")).area(crate::ui::modal_area(ctx, "update", &title)).frame(frame).show(ctx, |ui| {
            ui.set_width(wide);
            // The article's own margin is room enough for the bar, and its cover goes from edge to edge.
            ui.spacing_mut().scroll.floating_allocated_width = 0.0;
            let scroll = egui::ScrollArea::vertical().max_height((tall - foot).max(160.0)).auto_shrink([false, true]).roomy(ui, |ui| {
                crate::ui::markdown::show_article(ui, &mut reading.article, &mut reading.shelf, 32.0, &head);
                if empty || reading.article.is_empty() {
                    egui::Frame::new().inner_margin(egui::Margin::symmetric(32, 12)).show(ui, |ui| hint(ui, &t!("update-news-none")));
                }
                ui.add_space(24.0);
            });
            // A line over the buttons while the text goes on under them.
            let more = scroll.content_size.y - scroll.inner_rect.height() - scroll.state.clamped_offset().y > 1.0;
            let top = ui.cursor().top();
            if more {
                ui.painter().hline(ui.max_rect().x_range(), top, ui.visuals().widgets.noninteractive.bg_stroke);
            }
            egui::Frame::new().inner_margin(egui::Margin { left: 32, right: 32, top: 14, bottom: 18 }).show(ui, |ui| {
                ui.set_width(ui.available_width());
                press = buttons(ui, showing, stage, found.as_ref(), busy, true);
            });
            ctx.data_mut(|d| d.insert_temp(foot_key, ui.cursor().top() - top));
            if cross(ui, reading.article.has_cover() && scroll.state.clamped_offset().y < 160.0) {
                press = Some(Press::Close);
            }
        });
        self.update_pressed(press, resp.should_close());
    }

    /// The question before the beta goes back to the stable version, and then how it goes: what stays, what the older
    /// version does not have, and that the queue is to be empty (it may hold what the older one cannot read, and that one
    /// would drop it).
    fn back_window(&mut self, ctx: &egui::Context) {
        let Some(r) = self.update.going() else { return };
        let (busy, queue) = (self.busy(), self.queue.busy() || self.queue.left.is_some());
        let mut press = None;
        let title = t!("update-back-title", version = &r.version);
        let closed = dialog(ctx, "update-back", 520.0, Some((Icon::Undo, ACCENT)), &title, |ui| {
            if matches!(self.update.stage, Stage::Idle | Stage::Failed(_) | Stage::Checking) {
                hint(ui, &t!("update-window-have", version = CURRENT));
                ui.add_space(8.0);
                for text in [t!("update-back-stays", version = &r.version), t!("update-back-not", version = &r.version)] {
                    ui.add(egui::Label::new(text).wrap());
                    ui.add_space(8.0);
                }
                if queue {
                    ui.horizontal(|ui| {
                        icons::show(ui, Icon::Info, 16.0, *ORANGE);
                        ui.add(egui::Label::new(t!("update-back-queue", version = &r.version)).wrap());
                    });
                    ui.add_space(8.0);
                }
                ui.add_space(4.0);
            }
            press = buttons(ui, Showing::Back, &self.update.stage, Some(r), busy, !queue);
        });
        self.update_pressed(press, closed);
    }

    /// What a button of these windows does; `closed`: by Esc or a click outside.
    fn update_pressed(&mut self, press: Option<Press>, closed: bool) {
        match press {
            Some(Press::Stop) => {
                if let Stage::Getting { stop, .. } = &self.update.stage {
                    stop.store(true, Relaxed);
                }
            }
            Some(Press::Page) => {
                if let Some(r) = self.update.going() {
                    crate::os::open(&r.page);
                }
            }
            Some(Press::Go) => self.update_get(),
            Some(Press::Restart) => self.update_restart(),
            Some(Press::Close) | None => {}
        }
        // Closed while downloading, it goes on: the note in the menu shows how far it is.
        if press == Some(Press::Close) || closed {
            self.update.open = None;
            self.update_forget();
        }
    }
}

/// What a button of the update window asked for.
#[derive(Clone, Copy, PartialEq)]
enum Press {
    Go,      // «Обновить»
    Stop,    // the download
    Restart, // into the new version
    Close,
    Page, // the release on GitHub
}

/// The buttons of the update window (under the article) and of the question before going back: as far as it has got.
/// `may`: whether it may begin now.
fn buttons(ui: &mut egui::Ui, showing: Showing, stage: &Stage, found: Option<&Release>, busy: bool, may: bool) -> Option<Press> {
    let (mut press, mut again) = (None, false);
    let version = found.map_or("", |r| &r.version);
    let mut on = |r: egui::Response, p: Press| {
        if r.clicked() {
            press = Some(p);
        }
    };
    match (showing, stage) {
        (Showing::News, _) => {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                on(primary(ui, true, &t!("update-news-ok"), ACCENT), Press::Close);
                ui.add_space(8.0);
                ui.add(egui::Label::new(RichText::new(t!("update-news-again")).small().weak()).wrap());
            });
        }
        (_, Stage::Getting { done, total, .. }) => {
            let d = done.load(Relaxed);
            let part = if *total > 0 { (d as f32 / *total as f32).min(1.0) } else { 0.0 };
            ui.add(egui::ProgressBar::new(part).fill(ACCENT).text(t!("update-getting", done = size_text(d), total = size_text(*total))));
            ui.add_space(6.0);
            on(ui.button(t!("update-cancel")), Press::Stop);
        }
        (_, Stage::Ready) => {
            ui.add(egui::Label::new(t!("update-ready", version = version)).wrap());
            hint(ui, &t!("update-ready-later"));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                on(primary(ui, !busy, &t!("update-restart"), ACCENT).on_disabled_hover_text(t!("update-restart.busy")), Press::Restart);
                on(ui.button(t!("update-not-now")), Press::Close);
            });
        }
        (_, Stage::Restarting) => {
            ui.horizontal(|ui| {
                crate::ui::spinner(ui);
                ui.label(t!("update-restarting", version = version));
            });
        }
        (_, other) => {
            let file = found.is_some_and(|r| r.file.is_some());
            // After a failure «Повторить» under its words does what «Обновить» did, so that button is not there twice.
            let failed = matches!(other, Stage::Failed(_)) && file;
            if let Stage::Failed(e) = other {
                again = crate::ui::failure(ui, &t!("main-failed-error", error = crate::net::say(e, "GitHub")), e, file && may);
                ui.add_space(6.0);
            }
            if found.is_some_and(|r| r.beta) {
                hint(ui, &t!("update-beta"));
                ui.add_space(6.0);
            }
            if !file {
                hint(ui, &t!("update-no-file"));
                ui.add_space(6.0);
            }
            let back = showing == Showing::Back;
            let (go, tip) = if back { (t!("update-back-go", version = version), t!("update-back-go.tip")) } else { (t!("update-go"), t!("update-go.tip")) };
            let later = if back { t!("common-cancel") } else { t!("update-later") };
            ui.horizontal(|ui| {
                // No file for this system: the page is the one way, so it is the green button.
                if file {
                    if !failed {
                        on(primary(ui, may, &go, ACCENT).tip(tip), Press::Go);
                    }
                    on(ui.button(later), Press::Close);
                    on(ui.add(Button::new(RichText::new(t!("update-page")).weak()).frame(false)).tip(t!("update-page.tip")), Press::Page);
                } else {
                    on(primary(ui, true, &t!("update-page"), ACCENT).tip(t!("update-page.tip")), Press::Page);
                    on(ui.button(later), Press::Close);
                }
            });
        }
    }
    if again {
        press = Some(Press::Go);
    }
    press
}

fn finish_download(exe: &std::path::Path, new: &std::path::Path, stop: &AtomicBool) -> Result<(), String> {
    if stop.load(Relaxed) {
        let _ = clear(new);
        return Err(String::new());
    }
    swap(exe, new)
}

#[test]
fn cancellation_after_hashing_keeps_the_program() {
    let root = crate::testkit::temp("update-cancel-after-hash");
    let exe = root.join("old.txt");
    let new = root.join("new.txt");
    std::fs::write(&exe, "old").unwrap();
    std::fs::write(&new, "new").unwrap();
    assert_eq!(finish_download(&exe, &new, &AtomicBool::new(true)), Err(String::new()));
    assert_eq!(std::fs::read_to_string(exe).unwrap(), "old");
    assert!(!new.exists());
}

/// The cross in the corner: white on a dark circle over the cover, quiet over the page. True when clicked.
fn cross(ui: &mut egui::Ui, on_cover: bool) -> bool {
    let corner = egui::Rect::from_center_size(ui.min_rect().right_top() + egui::vec2(-28.0, 28.0), egui::vec2(34.0, 34.0));
    let x = ui.interact(corner, egui::Id::unique("update-close"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    x.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("common-close")));
    let (fill, ink) = if on_cover {
        (egui::Color32::from_black_alpha(if x.hovered() { 170 } else { 110 }), egui::Color32::WHITE)
    } else {
        (if x.hovered() { ui.visuals().widgets.hovered.weak_bg_fill } else { ui.visuals().faint_bg_color }, ui.visuals().text_color())
    };
    ui.painter().circle_filled(corner.center(), 16.0, fill);
    for d in [egui::vec2(5.0, 5.0), egui::vec2(5.0, -5.0)] {
        ui.painter().line_segment([corner.center() - d, corner.center() + d], egui::Stroke::new(2.0, ink));
    }
    x.clicked()
}

/// The settings' part about updating Modivi: the switch, «Проверить сейчас», what that found, and the article
/// about this version.
pub(crate) fn settings_part(ui: &mut egui::Ui, u: &mut Update) {
    let seek = std::mem::take(&mut u.seek);
    if repo().is_none() {
        return;
    }
    let mut check = None;
    // A card, as the other parts of «Настройки» are.
    let part = ui.scope(|ui| card(ui, |ui| {
        section(ui, Icon::Down, &t!("update-section"));
        u.switched |= tick(ui, &mut u.auto, t!("update-auto")).changed();
        hint(ui, &t!("update-auto-hint"));
        ui.add_space(4.0);
        u.switched |= tick(ui, &mut u.betas, t!("update-betas")).changed();
        hint(ui, &t!("update-betas-hint"));
        if is_beta(CURRENT) && !u.betas {
            hint(ui, &t!("update-betas-stays"));
            back_button(ui, u);
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(t!("update-version", version = CURRENT, beta = is_beta(CURRENT) as u8));
            let free = matches!(u.stage, Stage::Idle | Stage::Failed(_));
            let ask = ui.add_enabled(free, Button::new((icons::atom(Icon::Refresh, 15.0), t!("update-check")))).tip(t!("update-check.tip"));
            u.asked |= ask.clicked();
            check = Some(ask);
            if matches!(u.stage, Stage::Checking) {
                crate::ui::spinner(ui);
            }
        });
        match (&u.found, &u.said) {
            (Some(r), _) => {
                if ui.link(t!("update-found", version = &r.version, beta = r.beta as u8)).clicked() {
                    u.show(false);
                }
            }
            (None, Some(Ok(()))) => {
                // A beta may have a newer one: only the finished versions were asked for.
                let words = if pre_release(CURRENT) && !u.betas { t!("update-latest-stable") } else { t!("update-latest") };
                ui.label(RichText::new(words).color(GREEN));
            }
            (None, Some(Err(e))) => {
                let free = matches!(u.stage, Stage::Idle | Stage::Failed(_));
                u.asked |= crate::ui::failure(ui, &t!("update-check-failed", error = crate::net::say(e, "GitHub")), e, free);
            }
            _ => {}
        }
        if !built::VERSION.is_empty() && ui.link(t!("update-news-open", version = built::VERSION)).clicked() {
            u.open = Some(Showing::News);
        }
    }));
    if seek {
        part.response.scroll_to_me(Some(egui::Align::Center));
        check.inspect(|b| b.request_focus());
    }
    ui.add_space(6.0);
}

/// Whether a version is called a beta. What is built between releases ("0.1.1-alpha") is none: its number alone says it.
fn is_beta(version: &str) -> bool {
    pre_release(version) && version.contains("beta")
}

/// This Modivi's version in words, for a button: "Версия Modivi: 0.1.1-beta.1 (бета)".
fn version_line() -> String {
    t!("update-line", version = CURRENT, beta = is_beta(CURRENT) as u8)
}

/// The version, quiet, among the buttons under the menu's name: the number alone, in words in its tip and for a screen
/// reader. True when pressed.
pub(crate) fn menu_version(ui: &mut egui::Ui) -> bool {
    let line = version_line();
    let number = Button::new(RichText::new(CURRENT).small().weak()).frame_when_inactive(false);
    // At the right end of the row.
    let b = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| ui.add(number)).inner;
    name_for_reader(&b, || line.clone());
    b.tip(format!("{line}\n{}", t!("update-line.tip"))).clicked()
}

/// The version at the end of «Ещё», where the compact menu has none. True when pressed.
pub(crate) fn more_version(ui: &mut egui::Ui) -> bool {
    ui.vertical_centered(|ui| ui.add(Button::new(RichText::new(version_line()).weak()).frame_when_inactive(false)).tip(t!("update-line.tip")).clicked()).inner
}

impl App {
    /// Opens «Настройки» at «Обновления Modivi» (the version in the menu and in «Ещё», Ctrl+K).
    pub(crate) fn open_updates(&mut self) {
        self.open_settings_at(Part::Game);
        self.update.seek = true;
    }
}

/// For a beta with betas switched off: back to the stable version, never offered by itself. GitHub tells which one that
/// is; not asked yet, it is asked at the press. None: there is a newer one (offered as an update), or none at all.
fn back_button(ui: &mut egui::Ui, u: &mut Update) {
    if u.found.is_some() || u.stable.is_none() && matches!(u.said, Some(Ok(()))) {
        return;
    }
    let text = match &u.stable {
        Some(r) => t!("update-back", version = &r.version),
        None => t!("update-back-any"),
    };
    let free = !matches!(u.stage, Stage::Checking | Stage::Restarting) && u.looked == u.betas;
    if ui.add_enabled(free, Button::new((icons::atom(Icon::Undo, 15.0), text))).tip(t!("update-back.tip")).clicked() {
        match &u.stable {
            Some(_) => u.show(true),
            None => (u.asked, u.back_asked) = (true, true),
        }
    }
}

#[cfg(test)]
mod tests {
    /// A beta's way back: found with the ordinary look, it opens nothing and shows no note; its button opens the question,
    /// also when it was pressed before GitHub had answered. While changes wait, «Вернуть» cannot be pressed: the older
    /// version may not read them, and would drop them. What went wrong with one release is not said of the other.
    #[test]
    fn a_beta_goes_back_only_when_asked() {
        use super::*;
        use crate::testkit::node;
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder("update-back");
        let mut app = App::before_check(&ctx, root.clone());
        let mut w = crate::testkit::Window::new(&ctx, 1000.0, 800.0);
        let stable = || Box::new(Found { newer: None, stable: Some(Release { version: "0.1.0".into(), beta: false, notes: String::new(), page: String::new(), file: Some(Default::default()) }) });
        let title = t!("update-back-title", version = "0.1.0");
        w.settle(&mut app);
        app.update_event(Event::Checked(Ok(stable()), false));
        let t = w.settle(&mut app);
        assert!(app.update.open.is_none() && node(&t, &title).is_none(), "it is not offered");
        assert!(node(&t, &t!("update-note", version = "0.1.0", beta = 0)).is_none());

        // Pressed while it was not known yet.
        app.update.stable = None;
        app.update.back_asked = true;
        app.update_event(Event::Checked(Err("no network".into()), true));
        assert!(app.update.open.is_none(), "GitHub did not answer: that is said in the settings");
        app.update.back_asked = true;
        app.update_event(Event::Checked(Ok(stable()), true));
        let t = w.settle(&mut app);
        assert!(node(&t, &title).is_some());
        let go = |t: &egui::accesskit::TreeUpdate| t.nodes.iter().find(|(_, n)| n.role() == egui::accesskit::Role::Button && n.label() == Some(&t!("update-back-go", version = "0.1.0"))).map(|(_, n)| !n.is_disabled());
        assert_eq!(go(&t), Some(true));
        assert!(node(&t, &t!("update-back-queue", version = "0.1.0")).is_none());

        let left = crate::queue::Saved { title: String::new(), profile: String::new(), fixes: vec![crate::apply::Fix::CopyWorld { world: "Остров".into() }] };
        app.queue.left = Some(crate::queue::Left { root: root.clone(), batch: None, tasks: vec![left] });
        let t = w.settle(&mut app);
        assert_eq!(go(&t), Some(false));
        assert!(node(&t, &t!("update-back-queue", version = "0.1.0")).is_some());
        app.queue.left = None;

        // A failure is told in its own window only.
        app.update.stage = Stage::Failed("no network".into());
        app.update.show(true);
        assert!(matches!(app.update.stage, Stage::Failed(_)));
        app.update.show(false);
        assert!(matches!(app.update.stage, Stage::Idle));
        // Under way, the window is that one's, and the menu says so; the look of the next day does not take it away.
        app.update.show(true);
        app.update.stage = Stage::Ready;
        app.update.show(false);
        assert!(app.update.open == Some(Showing::Back));
        app.update_event(Event::Checked(Ok(Box::default()), false));
        app.update.open = None;
        let t = w.settle(&mut app);
        assert!(node(&t, &t!("update-note-ready", version = "0.1.0")).is_some());
        let _ = std::fs::remove_dir_all(&root);
    }

    /// After an update the old program is let go only once the new one has drawn its first frame: had the new one
    /// fallen in it, the old one, still there, would have taken its name back (it was let go in the frame's very start).
    #[test]
    fn the_old_program_goes_after_the_first_frame() {
        let mut app = crate::App::before_check(&eframe::egui::Context::default(), crate::testkit::game_folder("update-let-go"));
        app.update_frame();
        assert!(!app.update.let_go, "the first frame is not drawn yet");
        app.update_frame();
        assert!(app.update.let_go, "drawn: let go");
    }

    /// The version is in the side menu, at the end of «Ещё» and in the search; each leads to «Обновления Modivi» in the
    /// settings, in sight with the focus on it. A beta is called one.
    #[test]
    fn the_version_is_at_hand() {
        use super::*;
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("version-at-hand");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(crate::game::model::Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 1000.0, 640.0);
        for tab in [crate::Tab::Home, crate::Tab::More] {
            app.tab = tab;
            win.press(&mut app, &version_line());
            win.later(1.0);
            let t = win.settle(&mut app);
            assert!(app.tab == crate::Tab::Settings);
            let b = crate::testkit::node(&t, &t!("update-check")).and_then(|n| n.bounds()).expect("«Проверить сейчас»");
            assert!(b.y0 > 0.0 && b.y1 < 640.0 && ctx.memory(|m| m.focused()).is_some(), "in sight: {b:?}");
        }
        assert!(version_line().contains(CURRENT));
        assert_eq!(["0.1.1-beta.1", "0.1.1-alpha", "0.1.1"].map(is_beta), [true, false, false]);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A first start: no article after the tour, even where the folder is read before the first frame (the tour then starts
    /// in it), nor at the second start, the tour skipped or left. After an update the article opens once.
    #[test]
    fn the_article_is_news_only_after_an_update() {
        use super::*;
        let ctx = eframe::egui::Context::default();
        let root = crate::testkit::temp("update-news");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        let write = |s: &str| std::fs::write(root.join("modivi/settings.json"), s).unwrap();
        let shown = |settled: &dyn Fn(&mut App)| {
            let mut app = App::before_check(&ctx, root.clone());
            app.report = Some(Default::default());
            settled(&mut app);
            app.update_frame();
            app.update_frame();
            app.reading_news()
        };
        write(r#"{"game":"-","update_auto":false,"access":{"welcomed":true}}"#);
        let skip = |app: &mut App| {
            assert!(app.tour.is_some(), "a first start");
            let mut w = crate::testkit::Window::new(&ctx, 1000.0, 800.0);
            w.draw(app);
            assert!(app.update.next.is_none(), "the tour is up in the very first frame");
            w.draw(app);
            assert!(app.update.let_go, "a frame drawn is noted under the tour too");
            app.end_tour();
        };
        assert!(!shown(&skip), "right after the tour");
        assert!(!shown(&|_| ()), "at the second start");

        write(r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"0.0.1","access":{"welcomed":true}}"#);
        assert!(shown(&|_| ()), "after an update");
        let _ = std::fs::remove_dir_all(root);
    }

    /// A look for a new version that ends while the download it offered is under way leaves the download shown, with its
    /// bar and «Отменить» (it was hidden, and «Обновить» came back to start a second one into the same file).
    #[test]
    fn a_look_ending_leaves_the_download() {
        use super::*;
        let mut app = crate::App::before_check(&eframe::egui::Context::default(), crate::testkit::game_folder("update-look-ends"));
        app.update.stage = Stage::Getting { done: Arc::default(), total: 10, stop: Arc::default() };
        app.update_event(Event::Checked(Ok(Box::default()), false));
        assert!(matches!(app.update.stage, Stage::Getting { .. }), "still downloading");
        app.update.stage = Stage::Checking;
        app.update_event(Event::Checked(Ok(Box::default()), true));
        assert!(matches!(app.update.stage, Stage::Idle), "the look alone ends");
    }

    /// Betas switched on or off: what was found is forgotten and looked for anew, and an answer to the look before that
    /// is not taken. A download under way and a version already in place stay.
    #[test]
    fn betas_switched() {
        use super::*;
        let root = crate::testkit::game_folder("update-betas");
        let release = |v: &str| Release { version: v.into(), beta: pre_release(v), notes: String::new(), page: String::new(), file: None };
        let mut app = crate::App::before_check(&eframe::egui::Context::default(), root.clone());
        app.update_frame(); // the settings are read
        assert!(!app.update.betas, "off until chosen");
        let switch = |app: &mut crate::App, on: bool| (app.update.betas, app.update.switched) = (on, true);

        app.update.found = Some(release("0.2.0"));
        switch(&mut app, true);
        app.update_frame();
        assert!(app.update.found.is_none() && app.update.looked);
        assert!(matches!(app.update.stage, Stage::Idle), "with the daily look off, only «Проверить сейчас» asks");
        assert_eq!(prefs::setting(&root, prefs::UPDATE_BETAS), true);
        assert_eq!(prefs::setting(&root, prefs::UPDATE_AUTO), false, "the other setting stays");

        // Switched off while GitHub was asked about betas: its answer is not taken. If «Проверить сейчас» asked, it is
        // to be asked again (the wish is taken here, so the test asks nobody).
        for pressed in [false, true] {
            (app.update.stage, app.update.looked) = (Stage::Checking, true);
            switch(&mut app, false);
            app.update_frame();
            app.update_event(Event::Checked(Ok(Box::new(Found { newer: Some(release("0.2.0-beta.1")), stable: None })), pressed));
            assert!(app.update.found.is_none() && matches!(app.update.stage, Stage::Idle));
            assert_eq!(std::mem::take(&mut app.update.asked), pressed);
            app.update_frame();
            assert!(!app.update.looked);
        }

        // Not from under a download, nor a version in place. Once the download failed, it is forgotten, but not before the
        // window that tells of it is closed.
        app.update.found = Some(release("0.2.0"));
        for stage in [Stage::Ready, Stage::Getting { done: Arc::default(), total: 10, stop: Arc::default() }] {
            app.update.stage = stage;
            switch(&mut app, true);
            app.update_frame();
            assert!(app.update.found.is_some() && !matches!(app.update.stage, Stage::Idle));
        }
        app.update.open = Some(Showing::Release);
        app.update_event(Event::Got(Err("timeout: global".into())));
        app.update_frame();
        assert!(app.update.found.is_some() && matches!(app.update.stage, Stage::Failed(_)));
        app.update.open = None;
        app.update_frame();
        assert!(app.update.found.is_none() && matches!(app.update.stage, Stage::Idle));
    }
}
