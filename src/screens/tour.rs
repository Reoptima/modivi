//! Two optional, non-interactive tours, searchable help and a separate, fictional exercise.
//! A tour owns its navigation. Never leave a player's page or run commands to make a step visible.
#[path = "tour_help.rs"]
mod help;

use crate::game::prefs;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::{App, Tab};
use eframe::egui::{self, Align2, Button, Color32, FontId, Id, LayerId, Order, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, vec2};

/// A small drawing on a step's card.
#[derive(Clone, Copy, PartialEq)]
enum Art {
    None,
    Hello, // the name falls into place block by block
    Profile,
    Switch,
    Search,
    Server,
    Map,
    Choose,  // ticks come into a list one by one
    Crash,   // a magnifier finds the mod behind a crash
    Buttons, // the four buttons at the top of the menu, each with its word: still
    Speed,   // a mod drops in and the needle goes up
    Share,   // a pack flies from one player to another
    Undo,    // a file goes into the backup and comes back
}

/// The two parts of the tour.
#[derive(Clone, Copy, PartialEq, Debug, Eq)]
pub enum Part {
    Main,
    Tips,
}

struct Step {
    spot: &'static str,
    icon: Option<Icon>,
    title: fn() -> String,
    text: fn() -> String,
    art: Art,
    page: Tab,
}

const fn step(spot: &'static str, icon: Option<Icon>, title: fn() -> String, text: fn() -> String, art: Art, page: Tab) -> Step {
    Step { spot, icon, title, text, art, page }
}

// Welcome and the two endings are not counted as steps.
const MAIN: &[Step] = &[
    step("", None, || t!("tour-hello"), || t!("tour-hello.text"), Art::Hello, Tab::Home),
    step("game", Some(Icon::Home), || t!("tour-home"), || t!("tour-home.text"), Art::Profile, Tab::Home),
    step("home", Some(Icon::Check), || t!("tour-result"), || t!("tour-result.text"), Art::Choose, Tab::Home),
    step("list-tabs", Some(Icon::Cube), || t!("tour-build"), || t!("tour-build.text"), Art::Switch, Tab::Mods),
    step("catalog-search", Some(Icon::Search), || t!("tour-catalog"), || t!("tour-catalog.text"), Art::Search, Tab::Catalog),
    step("crash-list", Some(Icon::Bolt), || t!("tour-crashes"), || t!("tour-crashes.text"), Art::Crash, Tab::Crashes),
    step("group-network", Some(Icon::Dots), || t!("tour-more"), || t!("tour-more.text"), Art::Share, Tab::More),
    step("tools", None, || t!("tour-tools"), || t!("tour-tools.text", keys = search_keys()), Art::Buttons, Tab::Home),
    step("", None, || t!("tour-done"), || t!("tour-done.text"), Art::None, Tab::Home),
];

const TIPS: &[Step] = &[
    step("group-game", Some(Icon::Choose), || t!("tour-game"), || t!("tour-game.text"), Art::Speed, Tab::More),
    step("methods", Some(Icon::Share), || t!("tour-share"), || t!("tour-share.text"), Art::Share, Tab::Share),
    step("status", Some(Icon::Friends), || t!("tour-server"), || t!("tour-server.text"), Art::Server, Tab::More),
    step("map", Some(Icon::Map), || t!("tour-worlds"), || t!("tour-worlds.text"), Art::Map, Tab::Home),
    step("records", Some(Icon::Clock), || t!("tour-history"), || t!("tour-history.text"), Art::Undo, Tab::More),
    step("setup-tabs", Some(Icon::Gear), || t!("tour-settings"), || t!("tour-settings.text"), Art::Profile, Tab::Settings),
    step("", None, || t!("tour-end"), || t!("tour-end.text"), Art::None, Tab::Settings),
];

/// The places the groups of «Ещё» are lit by, in the page's order.
pub const GROUPS: [&str; 4] = ["group-game", "group-network", "group-files", "group-modivi"];

/// The search's keys, as the search window names them: Ctrl+K, or Cmd+K on a Mac.
fn search_keys() -> String {
    crate::ui::shortcut(egui::Modifiers::COMMAND, egui::Key::K)
}

fn steps(part: Part) -> &'static [Step] {
    match part {
        Part::Main => MAIN,
        Part::Tips => TIPS,
    }
}

/// Where the light points on the side menu for a page. Never "": that is the card in the middle, and a menu row
/// under it would be lit instead. "nav-home": "home" is the card at the top of the first page.
pub fn spot(tab: Tab) -> &'static str {
    match tab {
        Tab::Home => "nav-home",
        Tab::Mods => "mods",
        Tab::Crashes => "crashes",
        Tab::Catalog => "catalog",
        Tab::More => "more",
        _ => "nav-other",
    }
}

/// The place of a step's thing on screen. "tools" is the four buttons at the top of the menu: language, search, «?»
/// and the settings.
fn find(spots: &std::collections::HashMap<&'static str, Rect>, key: &str) -> Option<Rect> {
    let shown = |k: &str| spots.get(k).copied().filter(|r| r.width() > 0.0);
    if key == "tools" {
        return ["lang", "search", "help", "setup"].into_iter().filter_map(shown).reduce(|a, b| a.union(b));
    }
    shown(key)
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
enum Mode {
    #[default]
    Walk,
    Help,
    News,
    Access,
    Practice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Walk(Part, usize),
    Practice(usize),
}

#[derive(Default)]
pub(crate) struct Learning {
    mark: Option<Mark>,
    hidden: bool,
    muted: u32,
    return_focus: Option<Id>,
}

impl Learning {
    pub(crate) fn load(root: &std::path::Path) -> Self {
        let v = prefs::setting(root, prefs::LEARNING);
        let mark = v["step"].as_u64().and_then(|n| match (v["part"].as_str(), n) {
            (Some("main"), 1..=7) => Some(Mark::Walk(Part::Main, n as usize)),
            (Some("tips"), 0..=5) => Some(Mark::Walk(Part::Tips, n as usize)),
            (Some("practice"), 0..=2) => Some(Mark::Practice(n as usize)),
            _ => None,
        });
        Self { mark, return_focus: None, hidden: v["hidden"] == true, muted: v["muted"].as_u64().unwrap_or_default() as u32 }
    }

    pub(crate) fn paused(&self) -> bool {
        self.mark.is_some()
    }

    fn keep(&self, root: &std::path::Path) {
        let (part, step) = match self.mark {
            Some(Mark::Walk(Part::Main, n)) => ("main", n),
            Some(Mark::Walk(Part::Tips, n)) => ("tips", n),
            Some(Mark::Practice(n)) => ("practice", n),
            None => ("", 0),
        };
        prefs::save_setting(
            root,
            prefs::LEARNING,
            serde_json::json!({
                "part": part, "step": step, "hidden": self.hidden, "muted": self.muted
            }),
        );
    }
}

pub struct Tour {
    part: Part,
    step: usize,
    since: f64,
    from: Option<Rect>,
    hole: Option<Rect>,
    tall: f32,
    drawn: Option<f64>,
    scroll: bool,
    sized: bool,
    focus: bool,
    back: Option<Option<Id>>,
    mode: Mode,
    desk: help::Desk,
    exercise: help::Exercise,
    auto: bool,
    from_help: bool,
}

impl Tour {
    pub fn new() -> Self {
        Tour {
            part: Part::Main,
            step: 0,
            since: -1.0,
            from: None,
            hole: None,
            tall: 280.0,
            drawn: None,
            scroll: true,
            sized: false,
            focus: true,
            back: None,
            mode: Mode::Walk,
            desk: Default::default(),
            exercise: Default::default(),
            auto: true,
            from_help: false,
        }
    }

    fn current(&self) -> &'static Step {
        &steps(self.part)[self.step]
    }
    pub(crate) fn page(&self) -> Tab {
        self.current().page
    }
    fn reset(&mut self) {
        self.since = -1.0;
        self.focus = true;
        self.sized = false;
        self.scroll = true;
        self.from = self.hole.take();
        self.drawn = None;
    }
    fn resume(&mut self, mark: Mark) {
        match mark {
            Mark::Walk(p, n) => {
                self.mode = Mode::Walk;
                self.part = p;
                self.step = n;
            }
            Mark::Practice(n) => {
                self.mode = Mode::Practice;
                self.exercise = help::Exercise::at(n);
            }
        }
        self.reset();
    }
    fn bookmark(&self) -> Option<Mark> {
        match self.mode {
            Mode::Walk if !self.current().spot.is_empty() => Some(Mark::Walk(self.part, self.step)),
            Mode::Practice => self.exercise.bookmark(),
            _ => None,
        }
    }
}

const CARD: f32 = 402.0;
const GLIDE: f32 = 0.35;
const ART_AT: f32 = 0.25; // a drawing starts once the card is in
const ART_END: f32 = 1.8; // and is still by then

/// Where the card of height `tall` goes, its top left: beside the light if there is room (right, else left), under
/// or over it if not. None: in the middle — nothing is lit, or nothing of that fits (big text in a small window).
fn card_at(screen: Rect, hole: Option<Rect>, tall: f32) -> Option<Pos2> {
    let h = hole?;
    let width = CARD.min(screen.width() - 32.0);
    let lowest = (screen.bottom() - tall - 16.0).max(screen.top() + 16.0);
    let fits = tall + 32.0 <= screen.height();
    let corner = egui::pos2(screen.right() - width - 20.0, lowest);
    if fits && !Rect::from_min_size(corner, vec2(width, tall)).intersects(h.expand(14.0)) {
        return Some(corner);
    }
    let beside = (h.top() - 28.0).clamp(screen.top() + 16.0, lowest);
    let under_over = (h.right() - width).max(screen.left() + 16.0);
    if fits && h.right() + 24.0 + width < screen.right() {
        Some(egui::pos2(h.right() + 24.0, beside))
    } else if fits && h.left() - 24.0 - width > screen.left() {
        Some(egui::pos2(h.left() - 24.0 - width, beside))
    } else if h.bottom() + 20.0 + tall <= screen.bottom() - 16.0 {
        Some(egui::pos2(under_over, h.bottom() + 20.0))
    } else if h.top() - 20.0 - tall >= screen.top() + 16.0 {
        Some(egui::pos2(under_over, h.top() - 20.0 - tall))
    } else {
        None
    }
}

fn mix_rect(a: Rect, b: Rect, t: f32) -> Rect {
    Rect::from_min_max(a.min + (b.min - a.min) * t, a.max + (b.max - a.max) * t)
}

/// What the row about the tour on «Ещё» asked for.
pub enum Row {
    Part(Part),
    News,
    Help,
}

/// The row about the tour at the bottom of «Ещё»: the main things, more tips, and what Modivi can do.
pub fn more_row(ui: &mut egui::Ui) -> Option<Row> {
    let mut pick = None;
    let main = t!("tour-row-main");
    let tips = t!("tour-tips");
    let help = t!("tour-news");
    let news = t!("update-news-title");
    let labels = [main.as_str(), tips.as_str(), help.as_str(), news.as_str()];
    super::more::footer_row(ui, Icon::Help, &t!("tour-help"), &t!("tour-row"), &labels, |ui| {
        if ui.button((icons::atom(Icon::Home, 15.0), main.as_str())).clicked() {
            pick = Some(Row::Part(Part::Main));
        }
        if ui.button((icons::atom(Icon::Dots, 15.0), tips.as_str())).tip(t!("tour-tips.tip")).clicked() {
            pick = Some(Row::Part(Part::Tips));
        }
        if ui.button((icons::atom(Icon::Books, 15.0), help.as_str())).tip(t!("tour-news.tip")).clicked() {
            pick = Some(Row::Help);
        }
        if ui.button((icons::atom(Icon::Picture, 15.0), news.as_str())).clicked() {
            pick = Some(Row::News);
        }
    });
    pick
}

#[derive(Default)]
enum Action {
    #[default]
    None,
    Move(isize),
    Later,
    Close,
    Resume(Mark),
    Help,
    News,
    Access,
    Return,
    Open(super::search::Place),
}

impl App {
    pub(crate) fn start_tour(&mut self) {
        self.start_part(Part::Main);
    }

    pub(crate) fn start_part(&mut self, part: Part) {
        self.tour = Some(Tour { part, auto: false, back: Some(self.ctx.memory(|m| m.focused())), ..Tour::new() });
        self.ctx.request_repaint();
    }

    pub(crate) fn open_help(&mut self) {
        self.tour = Some(Tour { mode: Mode::Help, auto: false, back: Some(self.ctx.memory(|m| m.focused())), ..Tour::new() });
        self.ctx.request_repaint();
    }

    pub(crate) fn learning_frame(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(tour) = &self.tour else {
            // The normal page is absent from the help frame. A focus request
            // there is discarded by egui before the button is drawn again.
            if let Some(id) = self.learning.return_focus {
                let modal = self.ctx.memory(|m| m.top_modal_layer());
                if modal.is_some_and(|layer| layer.id == Id::unique("learning-desk") || layer.id == Id::unique("tour-card")) {
                    // The preceding modal layer still disables the page on this pass.
                    self.ctx.request_repaint();
                } else {
                    self.learning.return_focus = None;
                    if modal.is_none() { self.ctx.memory_mut(|m| m.request_focus(id)); }
                }
            }
            return false;
        };
        if self.access.welcoming()
            || (tour.auto && (self.report.is_none() || self.ask.open.is_some() || self.queue.open || self.history.shown() || self.space.asking()))
        {
            return false;
        }
        let ctx = ui.ctx().clone();
        if tour.mode == Mode::News {
            // Keep the topic, filter and input focus. Esc belongs to the article alone.
            self.update_window(&ctx);
            if !self.reading_news() {
                self.learn_act(Action::Help);
            }
            return true;
        }
        if tour.mode == Mode::Walk {
            let key = Id::unique("tour-offline");
            ctx.data_mut(|d| d.insert_temp(key, true));
            ui.push_id("learning-background", |ui| {
                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| node.set_hidden());
                ui.visuals_mut().disabled_alpha = 1.0;
                ui.disable();
                self.panels(ui, &mut vec![]);
            });
            ctx.data_mut(|d| d.remove::<bool>(key));
            self.tour_ui(&ctx);
        } else {
            self.learning_dialog(ui);
        }
        true
    }

    /// Only inert views reach this branch. Page-local filters, ongoing requests, queue choices,
    /// setup drafts and navigation belong to the user and are never used as sample data.
    pub(crate) fn learning_page(&mut self, ui: &mut egui::Ui) {
        let Some(t) = &self.tour else { return };
        let step = t.current();
        let mut ignored = Vec::new();
        match step.spot {
            "status" | "records" | "map" => {
                let title = (step.title)();
                page_title(ui, &title, &t!("tour-example"));
                let content = ui.scope(|ui| match step.spot {
                    "status" => {
                        let p = crate::game::model::Profile { mc: "26.3".into(), ..Default::default() };
                        section_card(ui, Icon::Friends, "Evergreen", "", |ui| super::server::example(ui, &p));
                    }
                    "records" => super::history::example(ui),
                    _ => world_sample(ui),
                });
                let rect = content.response.rect;
                self.spots.insert(step.spot, rect.with_max_y(rect.top() + rect.height().min(140.0)));
            }
            _ => match step.page {
                Tab::Home => {
                    page_scroll(ui, "lesson-home", |ui| self.home(ui, &mut ignored));
                }
                Tab::More => {
                    page_scroll(ui, "lesson-more", |ui| self.more(ui));
                }
                Tab::Mods => {
                    let tab = std::mem::replace(&mut self.tab, Tab::Mods);
                    let lists = std::mem::take(&mut self.lists);
                    let id = Id::unique("tour-mod");
                    ui.ctx().data_mut(|d| d.remove::<Rect>(id));
                    self.build(ui, &mut ignored);
                    if let Some(rect) = ui.ctx().data(|d| d.get_temp::<Rect>(id)) {
                        self.spots.insert("first-mod", rect);
                    }
                    self.lists = lists;
                    self.tab = tab;
                }
                Tab::Catalog => {
                    let sample = super::catalog::Catalog::example(t!("tour-example"));
                    let saved = std::mem::replace(&mut self.catalog, sample);
                    ui.ctx().data_mut(|d| d.remove::<Rect>(Id::unique("tour-result")));
                    self.catalog(ui, &mut ignored);
                    self.catalog = saved;
                    if let Some(r) = ui.ctx().data(|d| d.get_temp::<Rect>(Id::unique("tour-result"))) {
                        self.spots.insert("result", r);
                    }
                }
                Tab::Crashes => self.crashes_page(ui, &mut ignored),
                Tab::Share => {
                    ui.ctx().data_mut(|d| d.remove::<Rect>(Id::unique("tour-methods")));
                    let saved = std::mem::take(&mut self.sharing);
                    page_scroll(ui, "lesson-sharing", |ui| self.share_page(ui));
                    self.sharing = saved;
                    if let Some(r) = ui.ctx().data(|d| d.get_temp::<Rect>(Id::unique("tour-methods"))) {
                        self.spots.insert("methods", r);
                    }
                }
                Tab::Settings => {
                    let saved = std::mem::take(&mut self.setup);
                    page_scroll(ui, "lesson-settings", |ui| self.settings_page(ui, &mut ignored));
                    self.setup = saved;
                }
                _ => {}
            },
        }
    }

    pub(crate) fn tour_view(&self, ctx: &egui::Context, spot: &str, at: Rect) -> Option<Rect> {
        let t = self.tour.as_ref().filter(|t| t.scroll && t.sized && t.current().spot == spot)?;
        let (screen, hole) = (ctx.content_rect(), at.expand(5.0));
        Some(if card_at(screen, Some(hole), t.tall).is_some() { hole } else { hole.with_max_y(hole.bottom() + 36.0 + t.tall) })
    }

    /// A system close with an editor draft must reveal the editor even when a walk was
    /// entered from Help. Use the normal bookmark path; leave unrelated dialogs intact.
    pub(crate) fn pause_learning_for_editor(&mut self) {
        let Some(t) = &mut self.tour else { return };
        t.from_help = false;
        if t.mode == Mode::News { self.close_help_news(); }
        self.learn_act(Action::Later);
    }

    pub(crate) fn end_tour(&mut self) {
        if let Some(Some(back)) = self.tour.take().and_then(|t| t.back) {
            self.learning.return_focus = Some(back);
            self.ctx.request_repaint();
        }
        if prefs::setting(&self.root, prefs::TOUR).is_null() {
            prefs::save_setting(&self.root, prefs::TOUR, 1.into());
            self.quiz_after_tour();
        }
        self.ctx.request_repaint();
    }

    fn learn_act(&mut self, a: Action) {
        let Some(t) = &mut self.tour else { return };
        if matches!(a, Action::None) {
            return;
        }
        t.auto = false;
        self.ctx.request_repaint();
        match a {
            Action::Move(d) => {
                let n = t.step as isize + d;
                if n < 0 {
                    return self.learn_act(Action::Help);
                }
                if n >= steps(t.part).len() as isize {
                    return self.learn_act(Action::Close);
                }
                t.step = n as usize;
                t.reset();
            }
            Action::Resume(mark) => {
                t.from_help = t.mode == Mode::Help;
                t.resume(mark);
            }
            Action::Access => {
                t.mode = Mode::Access;
                t.reset();
            }
            Action::Return => {
                t.mode = Mode::Walk;
                t.reset();
            }
            Action::Help => {
                if t.mode == Mode::Walk && t.step + 1 == steps(t.part).len() && self.learning.mark.take().is_some() {
                    self.learning.keep(&self.root);
                }
                t.mode = Mode::Help;
                t.reset();
            }
            Action::News => {
                t.mode = Mode::News;
                self.open_news();
            }
            Action::Open(place) => {
                self.end_tour();
                self.learning.return_focus = None;
                self.go_place(place);
            }
            Action::Later | Action::Close => {
                if let Some(mark) = t.bookmark().filter(|_| matches!(a, Action::Later)) {
                    self.learning.mark = Some(mark);
                    self.learning.hidden = false;
                    self.learning.keep(&self.root);
                } else if matches!(t.mode, Mode::Walk | Mode::Practice) && self.learning.mark.take().is_some() {
                    self.learning.keep(&self.root);
                }
                if t.from_help && matches!(a, Action::Later) && t.mode != Mode::Help {
                    t.from_help = false;
                    t.mode = Mode::Help;
                    t.reset();
                } else {
                    self.end_tour();
                }
            }
            Action::None => {}
        }
    }

    fn tour_ui(&mut self, ctx: &egui::Context) {
        let missing = self.profile().is_none() && self.report.as_ref().is_none_or(|r| r.profile.mc.is_empty());
        let empty = self.report.as_ref().is_none_or(|r| !r.items.iter().any(|i| i.kind == crate::game::model::Kind::Mod));
        let plain = self.report.as_ref().is_none_or(|r| r.profile.loader.is_empty());
        let Some(tour) = &mut self.tour else { return };
        let now = ctx.input(|i| i.time);
        let listing = egui::Popup::is_any_open(ctx);
        if tour.since < 0.0 {
            tour.since = now;
        }
        if tour.back.is_none() {
            tour.back = Some(ctx.memory(|m| m.focused()));
        }
        let step = tour.current();
        let (first, last) = (step.art == Art::Hello, tour.step + 1 == steps(tour.part).len());
        let main = tour.part == Part::Main;
        let total = steps(tour.part).len() - 1 - usize::from(main);
        let n = (tour.step + usize::from(!main)).clamp(1, total);
        let title = match step.spot {
            "home" if missing => t!("games-title"),
            "home" if empty => t!("tour-starter"),
            _ => (step.title)(),
        };
        let text = match step.spot {
            "game" if missing => t!("tour-missing"),
            "home" if missing => t!("tour-install"),
            "home" if empty && plain => t!("tour-starter.text"),
            "home" if empty => t!("tour-empty"),
            "list-tabs" if empty => t!("tour-list-empty"),
            _ => (step.text)(),
        };
        let mut action = Action::None;
        let age = (now - tour.since) as f32;
        let calm = calm();
        let went = |secs: f32| if calm { 1.0 } else { ease(age / secs) };
        let screen = ctx.content_rect();
        let extra = match step.spot {
            "home" if empty => "starter",
            "list-tabs" => "first-mod",
            "catalog-search" => "result",
            _ => "",
        };
        let target = find(&self.spots, extra)
            .filter(|r| r.height() > 12.0 && screen.contains_rect(*r) && (r.bottom() + 250.0 < screen.bottom() || r.top() > screen.top() + 245.0))
            .or_else(|| find(&self.spots, step.spot))
            .map(|r| {
                // For large groups keep the title and first row together. On short screens even
                // two full rows can occupy all of the space reserved for the explanation.
                if step.spot.starts_with("group-") && r.height() > screen.height() * 0.36 { r.with_max_y(r.top() + 135.0) } else { r }
            })
            .map(|r| r.expand(5.0).intersect(screen.shrink(6.0)))
            .filter(|r| r.is_positive());
        if target.is_some() && tour.sized {
            tour.scroll = false;
        }
        let hole = match (tour.from, target) {
            (Some(a), Some(b)) => Some(mix_rect(a, b, went(GLIDE))),
            (_, b) => b,
        };
        tour.hole = hole;
        let shown = went(0.22);
        // All panes, including the hole, are inert.
        let panes: Vec<Rect> = match hole {
            Some(h) => vec![
                Rect::from_min_max(screen.min, egui::pos2(screen.max.x, h.top())),
                Rect::from_min_max(egui::pos2(screen.min.x, h.bottom()), screen.max),
                Rect::from_min_max(egui::pos2(screen.min.x, h.top()), egui::pos2(h.left(), h.bottom())),
                Rect::from_min_max(egui::pos2(h.right(), h.top()), egui::pos2(screen.max.x, h.bottom())),
            ],
            None => vec![screen],
        };
        for (k, r) in panes.iter().enumerate() {
            pane(ctx, ("tour-pane", k), *r, Color32::from_black_alpha((shown * 138.0) as u8));
        }
        if let Some(h) = hole {
            pane(ctx, ("tour-pane", 9), h, Color32::TRANSPARENT);
        }
        // In the contrast mode the ring and the card's edge are plain white (black on the light theme): 7 : 1 and more.
        let dark = ctx.global_style().visuals.dark_mode;
        let edge = if contrast() { if dark { Color32::WHITE } else { Color32::BLACK } } else { ACCENT };
        if let Some(h) = hole {
            // A ring around the light, with one soft wave when it arrives.
            let p = ctx.layer_painter(LayerId::new(Order::Middle, Id::unique("tour-ring")));
            let wave = if calm { 1.0 } else { (age / 0.6).clamp(0.0, 1.0) };
            if wave < 1.0 {
                p.rect_stroke(
                    h.expand(2.0 + ease(wave) * 14.0),
                    12.0,
                    Stroke::new(2.0, edge.gamma_multiply(0.6 * (1.0 - wave))),
                    StrokeKind::Outside,
                );
            }
            if !contrast() {
                p.rect_stroke(h.expand(3.0), 10.0, Stroke::new(2.0, ACCENT.gamma_multiply(0.3)), StrokeKind::Outside);
            }
            p.rect_stroke(h, 9.0, Stroke::new(2.0, edge), StrokeKind::Outside);
        }

        let large = first || last;
        let width = (if large { 494.0 } else { CARD }).min(screen.width() - 32.0);
        let short = !large && screen.height() < 680.0;
        let art_t = if calm || (!playful() && first) { ART_END } else { (now - tour.drawn.unwrap_or(tour.since)) as f32 - ART_AT };
        let focus = std::mem::take(&mut tour.focus);
        let count = t!("tour-step", n = n, total = total);
        let group = if main { t!("tour-row-main") } else { t!("tour-tips") };
        let sample = matches!(step.spot, "catalog-search" | "status" | "records" | "map" | "crash-list");
        let about = if first {
            format!("{} {}", text, t!("tour-intro"))
        } else if last {
            text.clone()
        } else if sample {
            format!("{group}. {}. {text} {count}", t!("tour-example"))
        } else {
            format!("{group}. {text} {count}")
        };
        let margin = if short { 13 } else { 18 };
        let mut lang = None;
        let (root, chosen) = (&self.root, &mut self.setup.chosen);
        let (pivot, pos) = if let Some(h) = hole {
            let corner = screen.right_bottom() - vec2(18.0, 16.0);
            let fits = !Rect::from_min_size(corner - vec2(width, tour.tall), vec2(width, tour.tall)).intersects(h.expand(10.0));
            if fits {
                (Align2::RIGHT_BOTTOM, corner)
            } else if let Some(pos) = card_at(screen, Some(h), tour.tall) {
                (Align2::LEFT_TOP, pos)
            } else if h.center().y > screen.center().y {
                (Align2::RIGHT_TOP, screen.right_top() + vec2(-18.0, 14.0))
            } else {
                (Align2::RIGHT_BOTTOM, corner)
            }
        } else {
            (Align2::CENTER_CENTER, screen.center())
        };
        let area = egui::Area::new(Id::unique("tour-card"))
            .order(Order::Foreground)
            .pivot(pivot)
            .fixed_pos(pos + vec2(0.0, (1.0 - shown) * 8.0))
            .role(egui::accesskit::Role::Dialog)
            .accessible_name(title.as_str());
        let layer = area.layer();
        ctx.memory_mut(|m| m.set_modal_layer(layer));
        let card = area.show(ctx, |ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| node.set_description(about.as_str()));
            ui.set_opacity(shown);
            egui::Frame::new()
                .fill(ui.visuals().window_fill)
                .stroke(Stroke::new(if contrast() { 2.0 } else { 1.0 }, if contrast() { edge } else { ACCENT.gamma_multiply(0.6) }))
                .corner_radius(16.0)
                .shadow(egui::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(110) })
                .inner_margin(egui::Margin::same(margin))
                .show(ui, |ui| {
                    ui.set_width(width - 2.0 * margin as f32);
                    if !large {
                        ui.horizontal_wrapped(|ui| {
                            ui.small(format!("{group}  ·  {n} / {total}"));
                            if sample {
                                ui.colored_label(*BLUE, RichText::new(t!("tour-example")).small());
                            }
                            if ui.link(t!("tour-later")).clicked() {
                                action = Action::Later;
                            }
                        });
                        ui.add_space(6.0);
                    }
                    let mut room = (screen.height() - if large { 125.0 } else { 154.0 }).max(60.0);
                    if let Some(h) = target
                        && h.right() > screen.right() - width - 35.0
                    {
                        let free = (screen.bottom() - h.bottom()).max(h.top() - screen.top());
                        room = room.min((free - 161.0).max(64.0));
                    }
                    egui::ScrollArea::vertical()
                        .id_salt(("tour-text", main, tour.step))
                        .max_height(room)
                        .min_scrolled_height(room)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            if step.art != Art::None && !short && (large || room >= 240.0) {
                                let replay = !calm && (!first || playful());
                                let h = if first {
                                    118.0
                                } else if matches!(step.art, Art::Buttons | Art::Choose | Art::Undo | Art::Share | Art::Speed | Art::Crash) {
                                    123.0
                                } else {
                                    80.0
                                };
                                let (r, resp) =
                                    ui.allocate_exact_size(vec2(ui.available_width(), h), if replay { Sense::click() } else { Sense::hover() });
                                ui.painter().rect_filled(r, 10.0, ui.visuals().extreme_bg_color);
                                art(&ui.painter_at(r), r, step.art, art_t, ui.visuals().dark_mode);
                                if replay {
                                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("tour-art-again")));
                                    if resp.tip(t!("tour-art-again")).clicked() {
                                        tour.drawn = Some(now - ART_AT as f64);
                                    }
                                }
                                ui.add_space(7.0);
                            }
                            ui.horizontal_top(|ui| {
                                if let Some(icon) = step.icon {
                                    icons::show(ui, icon, 21.0, GREEN);
                                }
                                ui.add(egui::Label::new(RichText::new(&title).size(21.0).strong()).wrap());
                            });
                            ui.add(egui::Label::new(&text).wrap());
                            if first {
                                ui.add_space(6.0);
                                ui.label(t!("tour-intro"));
                                ui.add_space(7.0);
                                ui.horizontal_wrapped(|ui| {
                                    lang = language(ui, root, chosen);
                                    if ui.button((icons::atom(Icon::Access, 16.0), t!("access-title"))).clicked() {
                                        action = Action::Access;
                                    }
                                });
                            }
                            if last {
                                ui.add_space(9.0);
                                if main && tile(ui, Icon::Dots, &t!("tour-tips"), &t!("tour-tips.tip")) {
                                    action = Action::Resume(Mark::Walk(Part::Tips, 0));
                                }
                                if tile(ui, Icon::Help, &t!("tour-news"), &t!("tour-news.tip")) {
                                    action = Action::Help;
                                }
                                ui.add_space(9.0);
                                ui.separator();
                                ui.strong(t!("tour-optional"));
                                ui.label(t!("tour-practice.text"));
                                if ui.link(t!("tour-practice")).clicked() {
                                    action = Action::Resume(Mark::Practice(0));
                                }
                            }
                        });
                    ui.add_space(if short { 6.0 } else { 12.0 });
                    ui.horizontal_wrapped(|ui| {
                        if first {
                            if ui.button((icons::atom(Icon::Close, 14.0), t!("tour-skip"))).tip(t!("tour-skip.tip")).clicked() {
                                action = Action::Close;
                            }
                        } else {
                            if ui.button((icons::atom(Icon::Left, 15.0), t!("tour-back"))).clicked() {
                                action = Action::Move(-1);
                            }
                            if !last && ui.available_width() > 243.0 {
                                dots(ui, n - 1, total);
                            }
                        }
                        let label = if first {
                            t!("tour-start")
                        } else if last {
                            t!("tour-go")
                        } else if n == total {
                            t!("tour-art-done")
                        } else {
                            t!("tour-next")
                        };
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary(ui, &label, focus) {
                                action = Action::Move(1);
                            }
                        });
                    });
                });
        });
        let tall = card.response.rect.height();
        if (tour.tall - tall).abs() > 1.0 {
            ctx.request_discard("place measured learning card");
        }
        tour.tall = tall;
        tour.sized = true;
        if !listing && !egui::Popup::is_any_open(ctx) {
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                    action = Action::Later;
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                    action = Action::Move(1);
                } else if !first && i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                    action = Action::Move(-1);
                }
            });
        }
        if !calm && (age < 0.7 || (!short && step.art != Art::None && art_t < ART_END)) {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
        if let Some(code) = lang {
            self.set_language(ctx, code);
            ctx.request_repaint();
        }
        self.learn_act(action);
    }
}

fn primary(ui: &mut egui::Ui, label: &str, focus: bool) -> bool {
    let button = Button::new((RichText::new(label).strong().color(Color32::WHITE), icons::atom_white(Icon::Next, 15.0)));
    let response = ui.add(filled(button, ACCENT).min_size(vec2(90.0, 34.0)));
    if focus {
        response.request_focus();
    }
    response.clicked()
}

fn tile(ui: &mut egui::Ui, icon: Icon, title: &str, text: &str) -> bool {
    let r = ui.add(Button::new((icons::atom(icon, 20.0), format!("{title}\n{text}"))).min_size(vec2(ui.available_width(), 52.0)).wrap());
    r.ctx.accesskit_node_builder(r.id, |node| {
        node.set_label(title);
        node.set_description(text);
    });
    r.clicked()
}

fn world_sample(ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        for (icon, text) in [(Icon::Map, t!("world-tab-map")), (Icon::Trash, t!("world-tab-trim")), (Icon::Copy, t!("world-tab-copies")), (Icon::Folder, t!("world-tab-space"))] {
            chip_icon(ui, matches!(icon, Icon::Map), Some(icon), text);
        }
    });
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ui.available_height().clamp(130.0, 425.0)), Sense::hover());
    let p = ui.painter_at(rect);
    for y in 0..48 {
        for x in 0..96 {
            let shore = 27.0 + 10.0 * (y as f32 * 0.21).sin() + 2.0 * (y as f32 * 0.51).cos();
            let z = (x as f32 * 0.17).sin() + (y as f32 * 0.31).cos() + ((x + y) as f32 * 0.23).sin() * 0.38;
            let c = if (x as f32) < shore {
                0x295977
            } else if (x as f32) < shore + 2.0 {
                0xb4aa79
            } else if z > 0.0 && (x * 17 + y * 3) % 19 < 3 {
                0x325b43
            } else if z > 0.0 {
                0x50804d
            } else {
                0x658f50
            };
            let size = vec2(rect.width() / 96.0, rect.height() / 48.0);
            p.rect_filled(Rect::from_min_size(rect.min + vec2(size.x * x as f32, size.y * y as f32), size + vec2(0.5, 0.5)), 0.0, rgb(c));
        }
    }
    let at = rect.min + vec2(rect.width() * 0.23, rect.height() * 0.5);
    for k in 0..17 {
        p.rect_filled(Rect::from_min_size(at + vec2(k as f32 * 6.0, 0.0), vec2(5.5, 19.0)), 1.0, rgb(0xb98a58));
    }
    icons::paint(&p, Rect::from_center_size(at + vec2(34.0, -15.0), vec2(23.0, 23.0)), Icon::Map, Color32::WHITE);
}

fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn dots(ui: &mut egui::Ui, n: usize, total: usize) {
    for k in 0..total {
        let (r, _) = ui.allocate_exact_size(vec2(if k == n { 18.0 } else { 7.0 }, 7.0), Sense::hover());
        let c = if k <= n { ACCENT } else { ui.visuals().widgets.inactive.weak_bg_fill };
        ui.painter().rect_filled(r, 3.5, c);
    }
}

/// The language on the first card: its globe and the list of languages, each named in itself.
fn language(ui: &mut egui::Ui, root: &std::path::Path, chosen: &mut Option<crate::screens::setup::Chosen>) -> Option<Option<&'static str>> {
    let mut pick = None;
    ui.scope(|ui| {
        icons::show(ui, Icon::Globe, 18.0, ui.visuals().text_color());
        let here = crate::i18n::current();
        let name = crate::i18n::LANGS.iter().find(|l| l.code == here).map_or(here, |l| l.name);
        let list = egui::ComboBox::from_id_salt("tour-lang")
            .width(150.0)
            .selected_text(name)
            .show_ui(ui, |ui| pick = crate::screens::setup::language_list(ui, root, chosen));
        name_for_reader(&list.response, || t!("tour-language"));
    });
    pick
}

fn buttons_words() -> [(Icon, String); 4] {
    [
        (Icon::Globe, t!("tour-tools-lang")),
        (Icon::Search, format!("{} ({})", t!("tour-tools-search"), search_keys())),
        (Icon::Help, t!("tour-tools-help")),
        (Icon::Gear, t!("tour-tools-setup")),
    ]
}

/// A dark pane of the tour that also takes the clicks that land on it — but not the keyboard's focus: Tab would stop
/// on a nameless dark rectangle.
fn pane(ctx: &egui::Context, id: (&str, usize), r: Rect, fill: Color32) {
    if r.width() <= 0.0 || r.height() <= 0.0 {
        return;
    }
    egui::Area::new(Id::unique(id)).order(Order::Middle).fixed_pos(r.min).constrain(false).show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(r.size(), Sense::CLICK | Sense::DRAG);
        ui.painter().rect_filled(rect, 0.0, fill);
    });
}

// ---------- the drawings ----------
// Each one is a short story that plays once: `t` is the time since it began, in seconds. Every single move is
// at most ~0.6 s; after `ART_END` the drawing stands still on its last frame (also at once, when the system asks
// for calm). Text is drawn in sizes the window already uses, so no new letters go into the font texture.

/// How far a move is at `t`: it begins at `at` and lasts `len` seconds.
fn moved(t: f32, at: f32, len: f32) -> f32 {
    ease((t - at) / len)
}

/// One line of a diagram.
fn bar(p: &egui::Painter, r: Rect, c: Color32) {
    p.rect_filled(r, r.height() / 2.0, c);
}

fn art(p: &egui::Painter, r: Rect, art: Art, t: f32, dark: bool) {
    let t = t.clamp(0.0, ART_END);
    let c = r.center();
    let fg = if dark { Color32::from_gray(210) } else { Color32::from_gray(60) };
    let soft = fg.gamma_multiply(0.25);
    let card = if dark { Color32::from_rgb(40, 44, 52) } else { Color32::WHITE };
    match art {
        Art::None => {}
        Art::Hello => {
            // Dusk, reflections and the pixel wordmark. One finite animation, no timer after it settles.
            let px = r.width() / 224.0;
            let tile = |x: f32, y: f32, w: f32, h: f32, color: u32| {
                p.rect_filled(Rect::from_min_size(r.min + vec2(x * px, y * px), vec2(w * px + 0.3, h * px + 0.3)), 0.0, rgb(color));
            };
            for y in 0..64 {
                let color = mix(rgb(0x102339), rgb(0x498572), y as f32 / 52.0);
                p.rect_filled(Rect::from_min_size(r.min + vec2(0.0, y as f32 * px), vec2(r.width(), px + 0.6)), 0.0, color);
            }
            for i in 1..50 {
                tile(((i * 31) % 224) as f32, ((i * 17) % 27) as f32, 1.0, 1.0, 0x86bcaa);
            }
            for i in -6..=6 {
                for j in -6..=6 {
                    if i * i + j * j < 36 && (i - 3) * (i - 3) + (j + 2) * (j + 2) > 24 {
                        tile((189 + i) as f32, (13 + j) as f32, 1.0, 1.0, 0xffe5a2);
                    }
                }
            }
            for i in 0..224 {
                let x = i as f32;
                let y = 37.0 + (x * 0.055).sin() * 6.0 + (x * 0.19).cos() * 1.5;
                tile(x, y.round(), 1.0, 30.0, 0x204d4d);
            }
            tile(0.0, 45.0, 224.0, 20.0, 0x33716b);
            for i in 0..54 {
                tile(((i * 73) % 222) as f32, (46 + i * 7 % 15) as f32, 4.0, 1.0, 0x55a18a);
            }
            for x in (0..224).step_by(4) {
                let d = x.min(224 - x);
                let y = 41 + d / 5;
                tile(x as f32, y as f32, 4.0, 26.0, 0x122830);
                if d < 54 && x % 8 == 0 {
                    let h = 11 + (x * 7) % 21;
                    for j in 0..h {
                        let f = j / 5;
                        tile((x - f) as f32, (y - h + j) as f32, (f * 2 + 1) as f32, 1.0, 0x153536);
                    }
                }
            }
            let (cells, (w, h)) = logo_cells();
            let px = ((r.width() - 136.0) / w as f32).clamp(3.0, 7.0).floor();
            let origin = c - vec2(w as f32 * px, h as f32 * px) / 2.0;
            for (x, y) in cells {
                let k = moved(t, x as f32 * 0.006, 0.36);
                logo_cell(p, origin + vec2(x as f32 * px, y as f32 * px + (1.0 - k) * 9.0), px, y, k);
            }
        }
        Art::Profile | Art::Switch | Art::Search | Art::Map | Art::Server => {
            let (left, right) = match art {
                Art::Search => (Icon::Search, Icon::Cube),
                Art::Server => (Icon::Friends, Icon::Check),
                Art::Map => (Icon::Folder, Icon::Map),
                _ => (Icon::Folder, Icon::Cube),
            };
            let k = moved(t, 0.05, 0.45);
            let icon = |i, dx, size, color: Color32| icons::paint(p, Rect::from_center_size(c + vec2(dx, 0.0), vec2(size, size)), i, color);
            if art == Art::Switch {
                icon(Icon::Cube, -84.0, 27.0, *BLUE);
                p.text(c - vec2(15.0, 0.0), Align2::CENTER_CENTER, "Cloud Atlas", FontId::proportional(15.0), fg);
                p.rect_filled(Rect::from_center_size(c + vec2(73.0, 0.0), vec2(44.0, 22.0)), 11.0, mix(soft, ACCENT, k));
                p.circle_filled(c + vec2(62.0 + 22.0 * k, 0.0), 8.0, Color32::WHITE);
            } else {
                icon(left, -66.0, 32.0, *BLUE);
                icon(Icon::Next, -9.0 * (1.0 - k), 19.0, fg);
                icon(right, 66.0, 32.0, ACCENT.gamma_multiply(k));
            }
        }
        Art::Choose => {
            // Three answers: their boxes are ticked one after another.
            for k in 0..3 {
                let y = c.y - 36.0 + k as f32 * 36.0;
                let row = Rect::from_center_size(egui::pos2(c.x, y), vec2(250.0, 28.0));
                p.rect_filled(row, 8.0, card);
                let tick = Rect::from_center_size(row.left_center() + vec2(18.0, 0.0), vec2(16.0, 16.0));
                let on = t > 0.3 + k as f32 * 0.3;
                if on {
                    p.rect_filled(tick, 4.0, ACCENT);
                    icons::paint(p, tick.shrink(3.0), Icon::Check, Color32::WHITE);
                } else {
                    p.rect_stroke(tick, 4.0, Stroke::new(1.5, soft), StrokeKind::Inside);
                }
                bar(
                    p,
                    Rect::from_min_size(row.left_top() + vec2(36.0, 10.0), vec2(120.0 - k as f32 * 22.0, 8.0)),
                    if on { fg.gamma_multiply(0.6) } else { soft },
                );
            }
        }
        Art::Crash => {
            // A block that sparks, then a magnifier looks over three mods and stops on one.
            let block = Rect::from_center_size(c - vec2(110.0, 0.0), vec2(56.0, 56.0));
            let shake = if t < 0.35 { (t * 60.0).sin() * 3.0 } else { 0.0 };
            icons::paint(p, block.translate(vec2(shake, 0.0)), Icon::Cube, fg);
            if t < 0.45 {
                icons::paint(p, Rect::from_center_size(block.right_top() + vec2(-4.0, 6.0), vec2(26.0, 26.0)), Icon::Bolt, ORANGE);
            }
            let colors = [*BLUE, *ORANGE, Color32::from_rgb(150, 90, 200)];
            let spots: Vec<Pos2> = (0..3).map(|k| c + vec2(-10.0 + k as f32 * 58.0, 0.0)).collect();
            for (k, at) in spots.iter().enumerate() {
                p.rect_filled(Rect::from_center_size(*at, vec2(40.0, 40.0)), 9.0, colors[k]);
            }
            // Over all three, then back to the middle one.
            let start = spots[0] + vec2(-30.0, 0.0);
            let far = spots[2] + vec2(10.0, 0.0);
            let lens = if t < 0.95 {
                let k = moved(t, 0.35, 0.6);
                start + (far - start) * k - vec2(0.0, (k * 9.0).sin() * 4.0)
            } else {
                far + (spots[1] - far) * moved(t, 0.95, 0.35)
            };
            if t > 1.3 {
                p.rect_stroke(Rect::from_center_size(spots[1], vec2(48.0, 48.0)), 11.0, Stroke::new(3.0, *RED), StrokeKind::Outside);
            }
            icons::paint(p, Rect::from_center_size(lens + vec2(8.0, 8.0), vec2(46.0, 46.0)), Icon::Search, fg);
        }
        Art::Buttons => {
            // Two by two: each button as the menu draws it, and its word beside it — read even in a strange language
            // by the icons.
            let cell = vec2((r.width() - 24.0) / 2.0, (r.height() - 24.0) / 2.0);
            for (k, (icon, word)) in buttons_words().into_iter().enumerate() {
                let at = r.left_top() + vec2(12.0 + (k % 2) as f32 * cell.x, 12.0 + (k / 2) as f32 * cell.y);
                let square = Rect::from_min_size(at + vec2(0.0, (cell.y - 34.0) / 2.0), vec2(34.0, 34.0));
                p.rect_filled(square, 8.0, card);
                icons::paint(p, square.shrink(8.0), icon, fg);
                let galley = p.layout(word, FontId::proportional(14.0), fg, cell.x - 48.0);
                p.galley(egui::pos2(square.right() + 8.0, square.center().y - galley.size().y / 2.0), galley, fg);
            }
        }
        Art::Speed => {
            // A speed mod drops in, and the needle swings from slow to fast.
            let mod_at = c + vec2(-92.0, 6.0);
            let fall = moved(t, 0.0, 0.45);
            let cube = Rect::from_center_size(mod_at - vec2(0.0, (1.0 - fall) * 70.0), vec2(42.0, 42.0));
            if fall > 0.0 {
                p.rect_filled(cube.expand(6.0), 10.0, ACCENT.gamma_multiply(0.25 * fall));
                icons::paint(p, cube, Icon::Cube, ACCENT.gamma_multiply(fall));
            }
            let center = c + vec2(56.0, 34.0);
            let radius = 52.0;
            let arc = |from: f32, to: f32| -> Vec<Pos2> {
                (0..=12).map(|i| from + (to - from) * i as f32 / 12.0).map(|a| center + vec2(a.cos(), a.sin()) * radius).collect()
            };
            let pi = std::f32::consts::PI;
            for (from, to, color) in [(1.0, 1.36, *RED), (1.36, 1.68, *ORANGE), (1.68, 2.0, *GREEN)] {
                p.add(Shape::line(arc(from * pi, to * pi), Stroke::new(7.0, color.gamma_multiply(0.85))));
            }
            let angle = pi * (1.12 + 0.72 * moved(t, 0.55, 0.6));
            p.line_segment([center, center + vec2(angle.cos(), angle.sin()) * (radius - 12.0)], Stroke::new(4.0, fg));
            p.circle_filled(center, 6.0, fg);
        }
        Art::Share => {
            // Two players; a pack flies from one to the other, and lands.
            let (a, b) = (c - vec2(120.0, 0.0), c + vec2(120.0, 0.0));
            for (at, col) in [(a, *BLUE), (b, Color32::from_rgb(150, 90, 200))] {
                let head = Rect::from_center_size(at, vec2(46.0, 46.0));
                p.rect_filled(head, 8.0, col);
                for dx in [-9.0, 9.0] {
                    p.rect_filled(Rect::from_center_size(at + vec2(dx, -2.0), vec2(7.0, 7.0)), 1.0, Color32::WHITE);
                }
                p.rect_filled(Rect::from_center_size(at + vec2(0.0, 12.0), vec2(16.0, 4.0)), 1.0, Color32::from_black_alpha(90));
            }
            let k = moved(t, 0.2, 0.6);
            let rest = b + vec2(-44.0, -30.0);
            let at = a + vec2(44.0, -30.0) + (rest - a - vec2(44.0, -30.0)) * k - vec2(0.0, (k * std::f32::consts::PI).sin() * 30.0);
            icons::paint(p, Rect::from_center_size(at, vec2(28.0, 28.0)), Icon::Cube, ACCENT);
            if t > 0.8 {
                let burst = ((t - 0.8) / 0.5).clamp(0.0, 1.0);
                for n in 0..8 {
                    let ang = n as f32 * std::f32::consts::TAU / 8.0;
                    let d = vec2(ang.cos(), ang.sin()) * (18.0 + burst * 20.0);
                    p.rect_filled(Rect::from_center_size(rest + d, vec2(5.0, 5.0)), 0.0, ACCENT.gamma_multiply(1.0 - burst));
                }
            }
        }
        Art::Undo => {
            // A file goes into the backup box; «Вернуть как было» brings it back.
            let boxr = Rect::from_center_size(c + vec2(90.0, 6.0), vec2(80.0, 52.0));
            let home = c - vec2(90.0, 8.0);
            let into = boxr.center() - vec2(0.0, 6.0);
            let at = if t < 0.8 { home + (into - home) * moved(t, 0.2, 0.55) } else { into + (home - into) * moved(t, 1.15, 0.55) };
            let hidden = (0.7..1.2).contains(&t);
            let file = Rect::from_center_size(at - vec2(0.0, if hidden { 14.0 } else { 0.0 }), vec2(44.0, 56.0));
            if !hidden {
                p.rect_filled(file, 6.0, card);
                p.rect_stroke(file, 6.0, Stroke::new(1.5, fg.gamma_multiply(0.6)), StrokeKind::Inside);
                for k in 0..3 {
                    bar(p, Rect::from_min_size(file.left_top() + vec2(8.0, 12.0 + k as f32 * 11.0), vec2(28.0 - k as f32 * 6.0, 5.0)), soft);
                }
            }
            // The box: open on top.
            let lid = boxr.top() - if hidden { 0.0 } else { 6.0 };
            p.add(Shape::line(vec![boxr.left_top(), boxr.left_bottom(), boxr.right_bottom(), boxr.right_top()], Stroke::new(3.0, *ORANGE)));
            p.line_segment([egui::pos2(boxr.left() - 4.0, lid), egui::pos2(boxr.right() + 4.0, lid)], Stroke::new(3.0, *ORANGE));
            p.text(
                boxr.center() + vec2(0.0, 6.0),
                Align2::CENTER_CENTER,
                t!("tour-art-backup"),
                FontId::proportional(12.5),
                fg.gamma_multiply(0.7),
            );
            if t > 0.9 {
                let b = Rect::from_center_size(c + vec2(0.0, 48.0), vec2(130.0, 24.0));
                let pressed = (1.0..1.15).contains(&t);
                p.rect_filled(b, 6.0, if pressed { ACCENT.gamma_multiply(0.7) } else { ACCENT });
                p.text(b.center(), Align2::CENTER_CENTER, t!("tour-art-undo"), FontId::proportional(12.5), Color32::WHITE);
            }
        }
    }
}

/// Extra explanations can be dismissed. The actual warnings and reasons a command is
/// unavailable stay on the page independently of these preferences. Bit numbers are persistent.
#[derive(Clone, Copy)]
#[repr(u32)]
pub(crate) enum Advice {
    Install = 0,
    Retry = 1,
    GitHub = 2,
    Share = 3,
    Server = 4,
    Undo = 5,
    Channel = 6,
    Files = 7,
}

impl Learning {
    pub(crate) fn inline(&self, ui: &mut egui::Ui, tip: Advice) {
        let mask = 1u32 << tip as u32;
        if self.muted & mask != 0 || !ui.is_enabled() {
            return;
        }
        let (title, words) = match tip {
            Advice::Install => (t!("catalog-install"), t!("tour-catalog.text")),
            Advice::Retry => (t!("queue-title"), t!("tour-retry")),
            Advice::GitHub => (t!("crashflow-authors"), t!("tour-crashes.github")),
            Advice::Share => (t!("sharing-pick-title"), t!("sharing-pick-hint")),
            Advice::Server => (t!("server-title"), t!("server-no-mods")),
            Advice::Undo => (t!("history-undo"), t!("tour-history.text")),
            Advice::Channel => (t!("setup-channel-title"), t!("tour-settings.text")),
            Advice::Files => (t!("pages-tab-libraries"), t!("pages-tab-libraries-about")),
        };
        let id = ui.make_persistent_id(("learn-detail", mask));
        let open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            let name = format!("{} · {title}", t!("common-more"));
            let show = ui.add(Button::new((icons::atom(Icon::Help, 14.0), RichText::new(&name).small().color(BLUE))).frame(false));
            show.ctx.accesskit_node_builder(show.id, |node| {
                node.set_expanded(open);
                node.set_description(words.as_str());
            });
            if show.clicked() {
                ui.data_mut(|d| d.insert_temp(id, !open));
                ui.ctx().request_repaint();
            }
            if open {
                let hide = icon_button(ui, Icon::Close).tip(t!("tour-hide"));
                name_for_reader(&hide, || t!("tour-hide"));
                if hide.clicked() {
                    ui.data_mut(|d| {
                        d.remove::<bool>(id);
                        d.insert_temp(Id::unique("mute-learning"), mask);
                    });
                    ui.ctx().request_repaint();
                }
            }
        });
        if open {
            hint(ui, &words);
        }
    }

    pub(crate) fn save_dismissals(&mut self, ctx: &egui::Context, root: &std::path::Path) {
        if let Some(mask) = ctx.data_mut(|d| d.remove_temp::<u32>(Id::unique("mute-learning"))) {
            self.muted |= mask;
            self.keep(root);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every step of both parts has its words in Russian, the place's icon unless it is a card in the middle, and
    /// the drawings stand still by `ART_END`.
    #[test]
    fn steps_have_words() {
        for part in [Part::Main, Part::Tips] {
            for s in steps(part) {
                assert!(!(s.title)().is_empty() && !(s.text)().is_empty());
                assert_eq!(s.icon.is_some(), !s.spot.is_empty() && s.spot != "tools", "{}", s.spot);
            }
        }
        assert_eq!((MAIN.len() - 2, TIPS.len() - 1), (7, 6));
    }

    /// No menu row is noted as "" or "home": those are the card in the middle and the card on the first page.
    #[test]
    fn menu_rows_keep_out_of_the_steps_spots() {
        let tabs =
            [Tab::Home, Tab::Mods, Tab::Libraries, Tab::Packs, Tab::Shaders, Tab::Datapacks, Tab::Crashes, Tab::Upgrade, Tab::Catalog, Tab::More];
        assert!(tabs.iter().all(|&t| !["", "home"].contains(&spot(t))));
    }

    /// Welcome is announced before step one. Each numbered step has a real, named target.
    #[test]
    fn the_tour_is_a_dialog_and_finds_its_places() {
        use crate::game::model::Report;
        use eframe::egui::accesskit::{Role, TreeUpdate};
        crate::i18n::set("ru");
        let root = crate::testkit::temp("tour-dialog");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(
            root.join("modivi/settings.json"),
            r#"{"game":"-","update_auto":false,"news_seen":"99.0","access":{"welcomed":true},"quiz":{"ask":false}}"#,
        )
        .unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        assert!(app.tour.is_some(), "a first start opens «Привет»");
        let world = crate::world::mods::World { name: "Мир".into(), known: true, played: 1, ..Default::default() };
        let sodium = crate::testkit::item("mods/sodium-0.6.jar", crate::testkit::fabric("sodium", "0.6"));
        app.report = Some(Report {
            profile: crate::testkit::fabric_game(),
            items: vec![sodium],
            worlds: vec![world],
            online: Some(String::new()),
            ..Default::default()
        });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.5;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 820.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        for _ in 0..3 {
            draw(&mut app, Vec::new());
        }
        let tree = draw(&mut app, Vec::new());
        let dialog = tree.nodes.iter().find(|(_, n)| n.role() == Role::Dialog).map(|(_, n)| n.clone()).expect("the card is a dialog");
        assert_eq!(dialog.label(), Some(t!("tour-hello").as_str()));
        assert!(dialog.description().is_some_and(|d| d.contains(&t!("tour-hello.text"))), "{:?}", dialog.description());
        let focused = tree.focus;
        assert!(tree.nodes.iter().any(|(id, n)| *id == focused && n.label() == Some(t!("tour-start").as_str())), "the focus is on «Показать»");
        let unnamed = |t: &TreeUpdate| -> Vec<String> {
            t.nodes
                .iter()
                .filter(|(_, n)| n.supports_action(egui::accesskit::Action::Focus) && n.label().is_none_or(|l| l.trim().is_empty()))
                .map(|(_, n)| format!("{:?} {:?}", n.role(), n.bounds()))
                .collect()
        };
        assert_eq!(unnamed(&tree), Vec::<String>::new(), "every stop of «Привет» has a name");

        let right = || {
            vec![egui::Event::Key { key: egui::Key::ArrowRight, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]
        };
        for part in [Part::Main, Part::Tips] {
            if part == Part::Tips {
                app.start_part(Part::Tips);
            }
            for (k, s) in steps(part).iter().enumerate() {
                for _ in 0..3 {
                    draw(&mut app, Vec::new());
                }
                let tree = draw(&mut app, Vec::new());
                let t = app.tour.as_ref().expect("the tour goes on");
                assert_eq!((t.part, t.step), (part, k));
                assert_eq!(unnamed(&tree), Vec::<String>::new(), "{part:?} step {k}: every stop has a name");
                if !s.spot.is_empty() {
                    assert!(find(&app.spots, s.spot).is_some(), "{part:?} step {k}: «{}» is on screen", s.spot);
                }
                draw(&mut app, right());
            }
            for _ in 0..2 {
                draw(&mut app, Vec::new());
            }
            assert!(app.tour.is_none(), "the end of {part:?} ends the tour");
        }
        assert_eq!(crate::game::prefs::setting(&root, crate::game::prefs::TOUR), serde_json::json!(1));
    }

    /// The tips keep the selected area clear at both desktop sizes.
    #[test]
    fn the_tips_leave_the_target_visible() {
        use crate::game::model::Report;
        crate::i18n::set("ru");
        for size in [vec2(1280.0, 820.0), vec2(1707.0, 996.0)] {
            let root = crate::testkit::temp("tour-tips-room");
            std::fs::create_dir_all(root.join("modivi")).unwrap();
            std::fs::write(
                root.join("modivi/settings.json"),
                r#"{"game":"-","update_auto":false,"news_seen":"99.0","tour":1,"access":{"welcomed":true},"quiz":{"ask":false}}"#,
            )
            .unwrap();
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
            let mut frame = eframe::Frame::_new_kittest();
            let mut time = 0.0;
            let mut draw = |app: &mut App, events: Vec<egui::Event>| {
                time += 0.5;
                let input =
                    egui::RawInput { time: Some(time), screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), events, ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
                out.textures_delta.clear();
                ctx.memory(|m| m.area_rect(Id::unique("tour-card")))
            };
            app.start_part(Part::Tips);

            for (k, group) in TIPS[..6].iter().map(|step| step.spot).enumerate() {
                let mut card = None;
                for _ in 0..4 {
                    card = draw(&mut app, Vec::new());
                }
                let t = app.tour.as_ref().expect("the tips go on");
                assert_eq!(t.step, k);
                let hole = t.hole.expect("the group is lit");
                let card = card.expect("the card is drawn");
                assert!(!card.intersects(hole), "{size:?}, {}: the card {card:?} covers the group {hole:?}", group);

                draw(
                    &mut app,
                    vec![egui::Event::Key {
                        key: egui::Key::ArrowRight,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Default::default(),
                    }],
                );
            }
        }
    }

    /// On «Привет» the language list is open: Esc and the arrows are the list's (Esc closes it), not the tour's. Esc
    /// closed the list and skipped the whole tour, which does not open by itself again.
    #[test]
    fn keys_in_the_language_list_stay_there() {
        use crate::game::model::Report;
        use eframe::egui::accesskit::{Action, ActionRequest, TreeId, TreeUpdate};
        crate::i18n::set("ru");
        let root = crate::testkit::temp("tour-language-keys");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(
            root.join("modivi/settings.json"),
            r#"{"game":"-","update_auto":false,"news_seen":"99.0","access":{"welcomed":true},"quiz":{"ask":false}}"#,
        )
        .unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.5;
            let input = egui::RawInput {
                time: Some(time),
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 820.0))),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let key = |key: egui::Key| vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
        for k in [egui::Key::Escape, egui::Key::ArrowRight] {
            draw(&mut app, Vec::new());
            let tree = draw(&mut app, Vec::new());
            let list =
                tree.nodes.iter().find(|(_, n)| n.label() == Some(t!("tour-language").as_str())).map(|(id, _)| *id).expect("the language list");
            draw(
                &mut app,
                vec![egui::Event::AccessKitActionRequest(ActionRequest {
                    action: Action::Click,
                    target_tree: TreeId::ROOT,
                    target_node: list,
                    data: None,
                })],
            );
            draw(&mut app, Vec::new());
            assert!(egui::Popup::is_any_open(&ctx), "the list is open");
            draw(&mut app, key(k));
            draw(&mut app, Vec::new());
            egui::Popup::close_all(&ctx);
            let t = app.tour.as_ref().map(|t| t.step);
            assert_eq!(t, Some(0), "{k:?} in the list: still «Привет»");
        }
        draw(&mut app, key(egui::Key::Escape));
        assert!(app.tour.is_none(), "with the list closed, Esc ends the tour");
        let _ = std::fs::remove_dir_all(&root);
    }

    fn key(key: egui::Key) -> Vec<egui::Event> {
        vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]
    }

    #[test]
    fn skip_pause_and_resume_after_restarting_in_another_game() {
        let root = crate::testkit::game_folder("learning-resume");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        assert!(app.tour.is_none()); // legacy TOUR=1
        app.report = Some(Default::default());
        app.start_tour();
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        w.settle(&mut app);
        w.draw_with(&mut app, key(egui::Key::Escape));
        assert!(!app.learning.paused() && app.tour.is_none());
        app.start_tour();
        w.settle(&mut app);
        w.draw_with(&mut app, key(egui::Key::ArrowRight));
        let tree = w.settle(&mut app);
        assert!(tree.nodes.iter().any(|(_, n)| n.description().is_some_and(|s| s.contains(&t!("tour-missing")))));
        w.draw_with(&mut app, key(egui::Key::Escape));
        assert_eq!(app.learning.mark, Some(Mark::Walk(Part::Main, 1)));
        drop(app);
        let ctx = egui::Context::default();
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        let mut app = App::before_check(&ctx, root.clone());
        assert!(app.tour.is_none());
        app.profiles = vec![crate::testkit::fabric_game()];
        app.report = Some(crate::game::model::Report { profile: app.profiles[0].clone(), ..Default::default() });
        app.open_help();
        app.learn_act(Action::Resume(app.learning.mark.unwrap()));
        let tree = w.settle(&mut app);
        assert!(tree.nodes.iter().any(|(_, n)| n.description().is_some_and(|s| s.contains(&t!("tour-home.text")))));
        app.learn_act(Action::Close);
        assert!(!Learning::load(&root).paused());
        for value in [serde_json::json!({"part":"main","step":99}), serde_json::json!({"part":"practice","step":-1}), serde_json::json!(1)] {
            prefs::save_setting(&root, prefs::LEARNING, value);
            assert!(!Learning::load(&root).paused());
        }
    }

    #[test]
    fn preview_keeps_the_nested_page_confirmation_filters_and_queue() {
        use crate::game::model::{Kind, Report};
        let root = crate::testkit::game_folder("tour-inert");
        let ctx = egui::Context::default();
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        let mut app = App::before_check(&ctx, root.clone());
        app.tab = Tab::Packs;
        app.lists.filter = "wip".into();
        app.catalog.query = "abc".into();
        app.catalog.started = false;
        app.report = Some(Report { profile: crate::testkit::fabric_game(), ..Default::default() });
        let page = |from| crate::screens::mod_page::Page {
            item: None,
            project: "kept".into(),
            kind: Kind::Mod,
            author: String::new(),
            back: Tab::Mods,
            from,
        };
        app.page.shown = Some(page(Some(Box::new(page(None)))));
        app.ask.open = Some(crate::screens::dialogs::Confirm { title: "pending".into(), ..Default::default() });
        let before = std::fs::read(prefs::settings_path(&root)).unwrap();
        let probed = app.play.probed;
        for p in [Part::Main, Part::Tips] {
            app.start_part(p);
            for n in 0..steps(p).len() {
                app.learn_act(Action::Resume(Mark::Walk(p, n)));
                let tree = w.settle(&mut app);
                if steps(p)[n].spot == "crash-list" {
                    assert!(tree.nodes.iter().any(|(_, n)| n.description().is_some_and(|s| s.contains(&t!("tour-example")))));
                }
                assert!(app.queue.tasks.is_empty() && !app.reading);
                assert_eq!(probed, app.play.probed);
                assert!(app.rx.try_recv().is_err());
                assert!(app.catalog.hits.is_empty() && !app.catalog.started && app.catalog.query == "abc");
                assert_eq!(app.lists.filter, "wip");
                assert!(app.tab == Tab::Packs);
                assert_eq!(app.page.shown.as_ref().unwrap().from.as_ref().unwrap().project, "kept");
                assert_eq!(app.ask.open.as_ref().unwrap().title, "pending");
                assert_eq!(before, std::fs::read(prefs::settings_path(&root)).unwrap());
            }
        }
        app.learn_act(Action::Close);
        assert!(app.page.shown.is_some() && app.ask.open.is_some() && app.tour.is_none());
    }

    #[test]
    fn waiting_for_a_report_does_not_spin() {
        let root = crate::testkit::game_folder("tour-idle");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root);
        app.tour = Some(Tour::new());
        app.report = None;
        app.reading = false;
        app.play.probed = 1000.0;
        let mut frame = eframe::Frame::_new_kittest();
        for ask in [false, true] {
            if ask {
                app.report = Some(Default::default());
                app.ask.open = Some(crate::screens::dialogs::Confirm { title: "wait".into(), ok: "ok".into(), ..Default::default() });
            }
            let mut next = std::time::Duration::ZERO;
            for k in 0..12 {
                let input = egui::RawInput { time: Some(k as f64 + if ask { 20.0 } else { 0.0 }), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| eframe::App::ui(&mut app, ui, &mut frame));
                next = out.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
                out.textures_delta.clear();
            }
            assert!(next >= std::time::Duration::from_millis(80), "blocked {ask}, next {next:?}");
            assert!(app.tour.as_ref().unwrap().since < 0.0);
        }
    }

    #[test]
    #[ignore] // changes the process language
    fn learning_in_every_language() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("tour-locales"));
        app.report = Some(Default::default());
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        app.start_tour();
        for lang in crate::i18n::LANGS {
            app.set_language(&ctx, Some(lang.code));
            assert!(!app.reading);
            for part in [Part::Main, Part::Tips] {
                for (k, step) in steps(part).iter().enumerate() {
                    let text = (step.text)();
                    assert!(!text.is_empty() && !text.starts_with("tour-") && !text.contains("{$"), "{} {k}: {text}", lang.code);
                    app.learn_act(Action::Resume(Mark::Walk(part, k)));
                    for _ in 0..4 {
                        w.draw(&mut app);
                    }
                    let card = ctx.memory(|m| m.area_rect(Id::unique("tour-card"))).unwrap();
                    assert!(ctx.content_rect().expand(1.0).contains_rect(card), "{} {part:?} {k}: {card:?}", lang.code);
                    if let Some(h) = app.tour.as_ref().unwrap().hole {
                        assert!(!h.intersects(card), "{} {part:?} {k}: {card:?} over {h:?}", lang.code);
                    }
                }
            }
            app.open_help();
            w.settle(&mut app);
            app.learn_act(Action::Resume(Mark::Practice(2)));
            w.settle(&mut app);
        }
        crate::i18n::set("ru");
    }
    #[test]
    fn tools_spot_is_all_four() {
        let mut spots = std::collections::HashMap::new();
        for (k, name) in ["lang", "search", "help", "setup"].into_iter().enumerate() {
            spots.insert(name, Rect::from_min_size(egui::pos2(100.0 + k as f32 * 25.0, 10.0), vec2(20.0, 20.0)));
        }
        let r = find(&spots, "tools").unwrap();
        assert_eq!((r.left(), r.right()), (100.0, 195.0));
        assert!(find(&spots, "game").is_none());
    }
}
