//! «Найти новое»: Modrinth's catalog, only what fits this game. Filters as on Modrinth's site (categories with
//! their pictures, where a mod runs, the order), what is installed left out if one wants, and before a mod goes in,
//! the check that runs before updates: the files' own descriptions are read and the checks run as if they were in.
//! A resource pack and a shader are checked for the mods they bring.

use crate::net::{self, modrinth::{Ask, Hit, Lost, Side}};
use crate::ui::outline::{self, Outline};
use crate::game::scan;
use crate::apply::Fix;
use crate::game::model::{Issue, Item, Kind, Level, Local, Remote, Report};
use crate::ui::*;
use crate::{App, time};
use crate::game::{checks, model, prefs};
use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

#[path = "installflow.rs"]
mod installflow;

/// The catalog: what is searched for and what was found.
#[derive(Default)]
pub(crate) struct Catalog {
    pub(crate) kind: Kind, // `Datapack`: data packs that come as a mod for this game's loader
    pub(crate) query: String,
    sort: usize,
    picked: Vec<(Kind, String)>, // the categories chosen, for each kind of file
    side: Side,                  // mods: where they run
    hide: Option<bool>,          // leave out what is installed (a setting, read when first needed)
    pub(crate) hits: Vec<Hit>,
    total: usize,
    busy: bool,
    error: String,
    pub(crate) started: bool,
    asked: u64,                 // newest search; checking an install must not discard its answer
    check_id: u64,
    typed: Option<f64>,         // when the words last changed: they are looked up after a short pause
    tags: Tags,                 // Modrinth's categories, asked once a session
    filters_open: bool,         // in a narrow window the filters fold away above the results
    check: Option<Check>,       // a mod being checked before it goes in
    deferred: Option<(u64, Result<Look, String>)>,
    question: Option<Question>, // what putting it in would break, asked
    pub(crate) names: HashMap<String, String>, // what «Поставить» was pressed for, and what comes with it: Modrinth's id -> the name there
}

/// What the background work brings back.
pub(crate) enum Msg {
    Found(u64, usize, Result<(Vec<Hit>, usize), String>), // which search, from which hit, the page
    Tags(Result<Vec<Tag>, String>),
    Checked(u64, Result<Look, String>),
}

#[derive(Default)]
enum Tags {
    #[default]
    Unasked,
    Waiting,
    Ready(Vec<Tag>),
    Failed(String),
}

/// One of Modrinth's categories, with its picture made ready to draw.
pub(crate) struct Tag {
    name: String,
    kind: Kind, // data packs use the mods' ones
    header: String,
    icon: Option<Outline>,
}

/// Whose «Поставить» a check is for.
#[derive(Clone, PartialEq)]
pub(crate) enum For {
    One(String), // a project in the catalog or on its page
    Quiz,        // a set of «Подобрать моды»
    Speed,       // one or all that «Игра тормозит?» offers
}

/// Mods being checked before they go in.
struct Check {
    id: u64,
    whose: For,
    title: String,   // of the question, if it finds something
    fixes: Vec<Fix>,
}

/// What putting a project in would do, worked out without downloading it.
pub(crate) struct Look {
    files: Vec<Remote>,
    issues: Vec<Issue>,  // problems there would be that there are not now; `Level::Info`: only to know
    unread: Vec<String>, // files whose description could not be read, mods that could not be found
    names: HashMap<String, String>, // the files' projects: Modrinth's id -> the name there
    keys: Vec<String>,   // by what the problems are known (`checks::key`)
}

/// The question when putting mods in would break something.
struct Question {
    files: Vec<Remote>,
    skipped: bool,
    whose: For,
    title: String,
    fixes: Vec<Fix>,
    issues: Vec<(Issue, bool)>, // each problem; with its fix ticked to go along, when it has one that can
    unread: Vec<String>,
    keys: Vec<String>, // of those problems: a yes takes them
}

/// What was clicked among the results.
#[derive(Default)]
struct Clicked {
    opened: Option<(String, String)>,  // a card: its project and author
    install: Option<(String, String)>, // «Поставить»: the project and its name
    more: bool,                        // «Показать ещё»
    reset: bool,                       // «Сбросить фильтры»
}

/// Modrinth's orders, with our names for them.
const SORTS: [&str; 4] = ["relevance", "downloads", "newest", "updated"];

fn sort_label(i: usize) -> &'static str {
    match i {
        0 => ts!("catalog-relevance"),
        1 => ts!("catalog-downloads"),
        2 => ts!("catalog-newest"),
        _ => ts!("catalog-updated"),
    }
}

/// The kinds of the catalog and their icons, in the order of «Мои моды».
fn kinds(loader: bool) -> Vec<(Kind, Icon, String)> {
    let mut list = vec![(Kind::Mod, Icon::Cube, t!("pages-tab-mods")), (Kind::Pack, Icon::Picture, t!("pages-tab-packs")), (Kind::Shader, Icon::Sun, t!("pages-tab-shaders"))];
    // A data pack lives in one world; only those that also come as a mod are put in, for every world at once.
    if loader {
        list.push((Kind::Datapack, Icon::Map, t!("pages-tab-datapacks")));
    }
    list
}

/// The words for a Modrinth category; one Modivi does not know yet keeps its own name, made readable.
fn tag_label(name: &str) -> String {
    match name {
        "combat" => t!("catalog-tag-combat"),
        "modded" => t!("catalog-tag-modded"),
        "realistic" => t!("catalog-tag-realistic"),
        "simplistic" => t!("catalog-tag-simplistic"),
        "themed" => t!("catalog-tag-themed"),
        "tweaks" => t!("catalog-tag-tweaks"),
        "vanilla-like" => t!("catalog-tag-vanilla-like"),
        "audio" => t!("catalog-tag-audio"),
        "blocks" => t!("catalog-tag-blocks"),
        "core-shaders" => t!("catalog-tag-core-shaders"),
        "entities" => t!("catalog-tag-entities"),
        "environment" => t!("catalog-tag-environment"),
        "fonts" => t!("catalog-tag-fonts"),
        "gui" => t!("catalog-tag-gui"),
        "items" => t!("catalog-tag-items"),
        "locale" => t!("catalog-tag-locale"),
        "models" => t!("catalog-tag-models"),
        "8x-" => t!("catalog-tag-small"),
        "512x+" => t!("catalog-tag-big"),
        "cartoon" => t!("catalog-tag-cartoon"),
        "fantasy" => t!("catalog-tag-fantasy"),
        "semi-realistic" => t!("catalog-tag-semi-realistic"),
        "atmosphere" => t!("catalog-tag-atmosphere"),
        "bloom" => t!("catalog-tag-bloom"),
        "colored-lighting" => t!("catalog-tag-colored-lighting"),
        "foliage" => t!("catalog-tag-foliage"),
        "path-tracing" => t!("catalog-tag-path-tracing"),
        "pbr" => t!("catalog-tag-pbr"),
        "reflections" => t!("catalog-tag-reflections"),
        "shadows" => t!("catalog-tag-shadows"),
        "potato" => t!("catalog-tag-potato"),
        "low" => t!("catalog-tag-low"),
        "medium" => t!("catalog-tag-medium"),
        "high" => t!("catalog-tag-high"),
        "screenshot" => t!("catalog-tag-screenshot"),
        _ => {
            let known = category_ru(name);
            if known != name || name.ends_with('x') {
                return known.to_string(); // the mods' categories, and "16x", "32x"…
            }
            let mut s = name.replace('-', " ");
            if let Some(c) = s.get(..1) {
                s.replace_range(..1, &c.to_uppercase());
            }
            s
        }
    }
}

/// A group of categories, in words.
fn header_label(header: &str) -> String {
    match header {
        "features" => t!("catalog-head-features"),
        "resolutions" => t!("catalog-head-resolutions"),
        "performance impact" => t!("catalog-head-performance"),
        _ => t!("catalog-head-categories"),
    }
}

/// A hint under a group, where its words need one.
fn header_tip(header: &str) -> Option<String> {
    match header {
        "resolutions" => Some(t!("catalog-head-resolutions.tip")),
        "performance impact" => Some(t!("catalog-head-performance.tip")),
        _ => None,
    }
}

/// The Modrinth projects installed in this game.
fn installed(r: &Report) -> HashSet<&str> {
    r.items.iter().filter_map(|it| it.current.as_ref().map(|c| c.project.as_str())).collect()
}

/// The installed projects a search of `kind` would find, to leave out: a data pack may be in as a mod or in a world.
fn installed_of(r: &Report, kind: Kind) -> Vec<String> {
    let of = |k: Kind| match kind {
        Kind::Datapack => matches!(k, Kind::Mod | Kind::Datapack),
        kind => k == kind,
    };
    let mut v: Vec<String> = r.items.iter().filter(|it| of(it.kind)).filter_map(|it| Some(it.current.as_ref()?.project.clone())).collect();
    v.sort();
    v.dedup();
    v
}

/// "4 days ago", "3 months ago": when a project last changed.
pub(crate) fn changed(date: &str) -> String {
    let Some(then) = time::secs_of(date) else { return String::new() };
    let secs = (time::now() as i64 - then).max(0) as u64;
    match secs / 86400 {
        0..60 => ago(secs),
        d @ 60..730 => t!("catalog-ago-months", n = d / 30),
        d => t!("catalog-ago-years", n = d / 365),
    }
}

/// A filter to pick: a picture, a name; the picked one is filled and its picture green. `row`: as wide as the
/// column, else as wide as its words (filters folded above the results).
fn facet(ui: &mut egui::Ui, picked: bool, icon: Option<&Outline>, label: &str, row: bool) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, Color32::WHITE);
    let pad = if icon.is_some() { 10.0 + 16.0 + 8.0 } else { 12.0 };
    let width = if row { ui.available_width() } else { pad + galley.size().x + 12.0 + if picked { 20.0 } else { 0.0 } };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 30.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    // Drawn by hand: a reader hears its name and whether it is on, as a chip (`ui::chip_icon`).
    resp.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Button, ui.is_enabled(), picked, label));
    if resp.clicked() {
        kick(ui.ctx(), resp.id);
    }
    // Playful: one just picked snaps on from a little bigger, and its tick pops out as the frame settles.
    let grow = snap(ui.ctx(), resp.id, picked).unwrap_or(0.0);
    let v = ui.visuals();
    let hot = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), anim(0.12));
    let fill = if picked { chosen_fill(v) } else { mix(Color32::TRANSPARENT, v.widgets.hovered.weak_bg_fill, hot * 0.7) };
    ui.painter().rect_filled(rect.expand(grow), 9.0, fill);
    if !row {
        let line = if picked { soft(ACCENT, 0.7) } else { v.widgets.inactive.weak_bg_fill };
        ui.painter().rect_stroke(rect.expand(grow), 9.0, egui::Stroke::new(1.0, line), egui::StrokeKind::Inside);
    }
    let mark = if picked { *GREEN } else { soft(v.text_color(), 0.85) };
    if let Some(o) = icon {
        o.paint(ui.painter(), egui::Rect::from_center_size(rect.left_center() + vec2(10.0 + 8.0, 0.0), vec2(16.0, 16.0)), mark);
    }
    let color = if picked { v.strong_text_color() } else { v.text_color() };
    ui.painter().galley_with_override_text_color(egui::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley, color);
    if picked {
        let size = 14.0 * (1.0 - grow / 10.0); // 0.6 of it while the frame is 4 points bigger
        crate::ui::icons::paint(ui.painter(), egui::Rect::from_center_size(rect.right_center() - vec2(16.0, 0.0), vec2(size, size)), Icon::Check, GREEN);
    }
    resp
}

/// A category on a card: its picture and its name on a pale pill.
fn badge(ui: &mut egui::Ui, icon: Option<&Outline>, label: &str) {
    let font = egui::TextStyle::Small.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, ui.visuals().text_color());
    let pad = if icon.is_some() { 7.0 + 13.0 + 5.0 } else { 8.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(pad + galley.size().x + 8.0, 20.0), Sense::hover());
    let v = ui.visuals();
    ui.painter().rect_filled(rect, 10.0, v.widgets.inactive.weak_bg_fill);
    if let Some(o) = icon {
        o.paint(ui.painter(), egui::Rect::from_center_size(rect.left_center() + vec2(7.0 + 6.5, 0.0), vec2(13.0, 13.0)), soft(v.text_color(), 0.85));
    }
    ui.painter().galley(egui::pos2(rect.left() + pad, rect.center().y - galley.size().y / 2.0), galley, Color32::PLACEHOLDER);
}

impl Catalog {
    /// Fresh offline results for the tour. Neither tasks nor answers are shared with the actual search.
    pub(crate) fn example(about: String) -> Self {
        let hits = ["Luma Trails", "Cloud Atlas", "Amber Leaves"].into_iter().map(|name| Hit {
            title: name.into(), description: about.clone(), id: name.into(), author: "Modivi".into(),
            downloads: 0, icon: String::new(), categories: vec![], updated: String::new(),
        }).collect();
        Self { started: true, tags: Tags::Ready(vec![]), hide: Some(false), hits, total: 3, ..Default::default() }
    }

    /// The name of a project the catalog has shown or was asked to put in.
    pub(crate) fn name_of(&self, project: &str) -> Option<String> {
        self.names.get(project).or_else(|| self.hits.iter().find(|h| h.id == project).map(|h| &h.title)).cloned()
    }

    /// Data packs go in as the mod they come as.
    pub(crate) fn installs_as(&self) -> Kind {
        if self.kind == Kind::Datapack { Kind::Mod } else { self.kind }
    }

    /// The «Поставить» of a project (here and on its page); while what it would break is worked out, a spinner; while
    /// it is in the queue (`queued`), how far it is.
    pub(crate) fn install_button(&self, ui: &mut egui::Ui, queued: Option<crate::queue::Row>, project: &str) -> bool {
        if let Some(row) = queued {
            crate::screens::queue::row_state(ui, row);
            return false;
        }
        if self.check.as_ref().is_some_and(|c| matches!(&c.whose, For::One(p) if p == project)) {
            ui.label(RichText::new(t!("catalog-checking")).weak());
            crate::ui::spinner(ui);
            return false;
        }
        let label = format!("{}…", t!("catalog-install"));
        ui.add_enabled(self.check.is_none(), filled(egui::Button::new((icons::atom(Icon::Down, 15.0), RichText::new(label).strong().color(Color32::WHITE))), ACCENT)).clicked()
    }

    /// A new installation needs its own results, even if the old search or check is still in flight.
    pub(crate) fn game_changed(&mut self) {
        self.asked += 1;
        self.hits.clear();
        self.total = 0;
        self.started = false;
        self.busy = false;
        self.error.clear();
        self.typed = None;
        self.check = None;
        self.question = None;
        self.deferred = None;
    }

    fn start_check(&mut self, whose: For, title: String, fixes: Vec<Fix>) -> u64 {
        self.check_id += 1;
        let id = self.check_id;
        self.check = Some(Check { id, whose, title, fixes });
        id
    }

    fn picked_of(&self, kind: Kind) -> Vec<String> {
        self.picked.iter().filter(|(k, _)| *k == kind).map(|(_, n)| n.clone()).collect()
    }

    /// Filters chosen besides the words: categories, and for mods where they run.
    fn filtered(&self) -> usize {
        self.picked.iter().filter(|(k, _)| *k == self.kind).count() + (self.kind == Kind::Mod && self.side != Side::Any) as usize
    }
}

impl App {
    /// "Найти новое": Modrinth's catalog, only what fits this game. Returns a project to open (id, author).
    pub(crate) fn catalog(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) -> Option<(String, String)> {
        let r = self.report.as_ref()?;
        let profile = r.profile.clone();
        if self.no_game() {
            // Modrinth is not asked: there is no version to look for.
            page_title(ui, &t!("main-nav-catalog"), "");
            self.no_game_card(ui);
            return None;
        }
        let loader = !profile.loader.is_empty();
        if self.catalog.kind == Kind::Datapack && !loader {
            self.catalog.kind = Kind::Mod;
        }
        let hide = *self.catalog.hide.get_or_insert_with(|| prefs::setting(&self.root, prefs::CATALOG_HIDE).as_bool().unwrap_or(false));
        if ui.is_enabled() && matches!(self.catalog.tags, Tags::Unasked) {
            self.catalog.tags = Tags::Waiting;
            self.spawn(|| crate::Msg::Search(Msg::Tags(net::modrinth::tags().map(|v| v.into_iter().map(made).collect()))));
        }
        page_title(ui, &t!("main-nav-catalog"), &t!("catalog-about", game = profile.label()));
        let mut quiz = false;
        let mut go = !self.catalog.started;
        let now = ui.input(|i| i.time);

        // What kind of files.
        ui.horizontal_wrapped(|ui| {
            for (k, icon, label) in kinds(loader) {
                if chip_icon(ui, self.catalog.kind == k, Some(icon), label).clicked() && self.catalog.kind != k {
                    self.catalog.kind = k;
                    go = true;
                }
            }
            let label = t!("catalog-quiz.link");
            let text = ui.painter().layout_no_wrap(label.clone(), egui::TextStyle::Body.resolve(ui.style()), Color32::WHITE);
            let room = ui.available_size_before_wrap().x - text.size().x - 20.0;
            if room > 0.0 { ui.add_space(room); }
            quiz = link_button(ui, label).tip(t!("catalog-quiz")).clicked();
        });
        if quiz {
            self.open_quiz(false);
            return None;
        }
        if self.catalog.kind == Kind::Datapack {
            hint(ui, &t!("catalog-datapacks-about", loader = model::loader_name(&profile.loader)));
        }
        ui.add_space(6.0);

        // The words, the order, and «Скрыть установленное».
        let wide = ui.available_width() >= 760.0;
        ui.horizontal_wrapped(|ui| {
            let room = (ui.available_width() - if wide { 470.0 } else { 300.0 }).clamp(200.0, 520.0);
            let edit = crate::ui::find_box::show(ui, &mut self.catalog.query, egui::Id::unique("search"), &t!("catalog-hint"), room);
            if !ui.is_enabled() { self.spots.insert("catalog-search", edit.rect); }
            if edit.changed() {
                self.catalog.typed = Some(now);
            }
            if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                go = true;
            }
            let sort = egui::ComboBox::from_id_salt("cat-sort").selected_text(sort_label(self.catalog.sort)).roomy(ui, |ui| {
                for n in 0..SORTS.len() {
                    if ui.selectable_value(&mut self.catalog.sort, n, sort_label(n)).clicked() {
                        go = true;
                    }
                }
            });
            name_for_reader(&sort.response, || t!("common-sort"));
            if !wide {
                let n = self.catalog.filtered();
                let label = if n > 0 { t!("catalog-filters-n", n = n) } else { t!("catalog-filters") };
                if chip_icon(ui, self.catalog.filters_open, Some(Icon::Sliders), label).clicked() {
                    self.catalog.filters_open = !self.catalog.filters_open;
                }
            }
            ui.add_space(6.0);
            let label = t!("catalog-hide");
            let sw = switch(ui, hide, true, &label);
            // The words switch it too, for the mouse; Tab stops on the switch alone (wrapped, the words were a stop per row).
            let words = ui.add(egui::Label::new(label).sense(Sense::CLICK)).on_hover_cursor(egui::CursorIcon::PointingHand);
            if sw.clicked() || words.clicked() {
                self.catalog.hide = Some(!hide);
                prefs::save_setting(&self.root, prefs::CATALOG_HIDE, (!hide).into());
                go = true;
            }
            sw.union(words).tip(t!("catalog-hide.tip"));
            if self.catalog.busy {
                crate::ui::spinner(ui);
            }
        });
        // Words typed: looked up once they stop for a moment, not at every letter.
        if let Some(at) = self.catalog.typed {
            let wait = 0.6 - (now - at);
            if wait <= 0.0 {
                go = true;
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait));
            }
        }
        if !self.catalog.error.is_empty() {
            let words = t!("catalog-error", error = crate::net::say(&self.catalog.error, "Modrinth"));
            go |= crate::ui::failure(ui, &words, &self.catalog.error.clone(), true);
        }
        ui.add_space(8.0);

        self.learning.inline(ui, super::tour::Advice::Install);
        let mut out = Clicked::default();
        if wide {
            let h = ui.available_height();
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(212.0, h), Layout::top_down(Align::Min), |ui| {
                    egui::ScrollArea::vertical().id_salt("cat-filters").auto_shrink([false, false]).roomy(ui, |ui| {
                        ui.set_width(200.0);
                        go |= self.filters(ui, &profile, true);
                    });
                });
                ui.add_space(14.0);
                ui.allocate_ui_with_layout(vec2(ui.available_width(), h), Layout::top_down(Align::Min), |ui| {
                    out = self.results(ui, hide);
                });
            });
        } else {
            if self.catalog.filters_open {
                // At most about half the height: the results stay in sight under the filters.
                let room = (ui.available_height() * 0.45).max(120.0);
                egui::ScrollArea::vertical().id_salt("cat-filters").max_height(room).roomy(ui, |ui| go |= self.filters(ui, &profile, false));
                ui.add_space(6.0);
            }
            out = self.results(ui, hide);
        }
        if !ui.is_enabled() { return None; }
        if out.reset {
            let c = &mut self.catalog;
            c.picked.retain(|(k, _)| *k != c.kind);
            c.side = Side::Any;
            go = true;
        }
        if go {
            self.search(0);
        } else if out.more {
            self.search(self.catalog.hits.len());
        }
        if let Some((project, name)) = out.install {
            let kind = self.catalog.installs_as();
            self.install_checked(project, kind, name, None, fixes);
        }
        out.opened
    }

    /// The filters: the game they fit, the categories with their pictures, and for mods where they run. Returns
    /// whether one changed. `column`: in the column at the left, else folded out above the results.
    fn filters(&mut self, ui: &mut egui::Ui, p: &model::Profile, column: bool) -> bool {
        let mut changed = false;
        let c = &mut self.catalog;
        let group = |ui: &mut egui::Ui, title: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
            ui.add_space(4.0);
            caption(ui, title);
            if column {
                ui.spacing_mut().item_spacing.y = 2.0;
                add(ui);
            } else {
                ui.horizontal_wrapped(|ui| add(ui));
            }
            ui.add_space(6.0);
        };
        // What the game itself decides: shown, not chosen.
        group(ui, &t!("catalog-game"), &mut |ui| {
            let (pale, text) = (ui.visuals().widgets.inactive.weak_bg_fill, ui.visuals().text_color());
            ui.horizontal_wrapped(|ui| {
                pill(ui, &p.mc, pale, text);
                if matches!(c.kind, Kind::Mod | Kind::Datapack) && !p.loader.is_empty() {
                    pill(ui, model::loader_name(&p.loader), pale, text);
                }
            })
            .response
            .tip(t!("catalog-game.tip"));
        });
        if c.kind == Kind::Mod {
            let mut side = c.side;
            group(ui, &t!("catalog-side"), &mut |ui| {
                for (s, label, tip) in [
                    (Side::Any, t!("catalog-side-any"), None),
                    (Side::Client, t!("catalog-side-client"), Some(t!("catalog-side-client.tip"))),
                    (Side::Server, t!("catalog-side-server"), Some(t!("catalog-side-server.tip"))),
                ] {
                    let resp = facet(ui, side == s, None, &label, column);
                    let clicked = resp.clicked();
                    if let Some(tip) = tip {
                        resp.tip(tip);
                    }
                    if clicked {
                        side = s;
                    }
                }
            });
            if side != c.side {
                c.side = side;
                changed = true;
            }
        }
        match &c.tags {
            Tags::Ready(tags) => {
                let of = if c.kind == Kind::Datapack { Kind::Mod } else { c.kind };
                let mut headers: Vec<&str> = Vec::new();
                for t in tags.iter().filter(|t| t.kind == of) {
                    if !headers.contains(&t.header.as_str()) {
                        headers.push(&t.header);
                    }
                }
                // As on Modrinth: categories first, then what a pack changes, its resolution, its weight.
                headers.sort_by_key(|h| ["categories", "features", "resolutions", "performance impact"].iter().position(|x| x == h).unwrap_or(9));
                let mut flip = None;
                for h in headers {
                    group(ui, &header_label(h), &mut |ui| {
                        if let Some(tip) = header_tip(h) {
                            ui.label(RichText::new(tip).small().weak());
                        }
                        for t in tags.iter().filter(|t| t.kind == of && t.header == h && t.name != "library") {
                            let on = c.picked.iter().any(|(k, n)| *k == c.kind && *n == t.name);
                            if facet(ui, on, t.icon.as_ref(), &tag_label(&t.name), column).clicked() {
                                flip = Some(t.name.clone());
                            }
                        }
                    });
                }
                if let Some(name) = flip {
                    let kind = c.kind;
                    match c.picked.iter().position(|(k, n)| *k == kind && *n == name) {
                        Some(i) => drop(c.picked.remove(i)),
                        None => c.picked.push((kind, name)),
                    }
                    changed = true;
                }
            }
            Tags::Waiting | Tags::Unasked => {
                ui.horizontal(|ui| {
                    crate::ui::spinner(ui);
                    ui.label(RichText::new(t!("catalog-tags-waiting")).weak());
                });
            }
            Tags::Failed(e) => {
                ui.label(RichText::new(t!("catalog-tags-failed")).weak()).tip(e.as_str());
                if ui.small_button(t!("catalog-tags-again")).clicked() {
                    c.tags = Tags::Unasked;
                }
            }
        }
        changed
    }

    /// The cards found, and «Показать ещё».
    fn results(&self, ui: &mut egui::Ui, hide: bool) -> Clicked {
        let mut out = Clicked::default();
        let Some(r) = self.report.as_ref() else { return out };
        let have = installed(r);
        let c = &self.catalog;
        let filtered = c.filtered() > 0;
        ui.horizontal(|ui| {
            if c.started && (c.total > 0 || !c.hits.is_empty()) {
                let n = count_ru(c.total as u64);
                ui.label(RichText::new(if hide { t!("catalog-found-new", count = n) } else { t!("catalog-found", count = n) }).weak());
            }
            if filtered {
                out.reset = ui.link(t!("catalog-reset")).clicked();
            }
            if ui.available_width() > 160.0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| { ui.weak("Modrinth"); });
            }
        });
        ui.add_space(2.0);
        page_scroll(ui, "catalog", |ui| {
            if c.hits.is_empty() && c.busy {
                ui.add_space(30.0);
                ui.vertical_centered(crate::ui::spinner);
            }
            if c.hits.iter().all(|h| hide && have.contains(h.id.as_str())) && c.started && !c.busy && c.error.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new(if c.filtered() > 0 || hide { t!("catalog-nothing-filters") } else { t!("catalog-nothing") }).weak());
                if hide {
                    hint(ui, &t!("catalog-hide.tip"));
                }
            }
            let tags: HashMap<&str, &Tag> = match &c.tags {
                Tags::Ready(v) => v.iter().filter(|t| t.kind == if c.kind == Kind::Datapack { Kind::Mod } else { c.kind }).map(|t| (t.name.as_str(), t)).collect(),
                _ => HashMap::new(),
            };
            // Only page entry starts the cascade. Typing or receiving a rescan does not.
            let entered = ui.ctx().data(|d| d.get_temp::<(u32, f64)>(egui::Id::unique("page-in")));
            let age = entered.map_or(f32::MAX, |(_, start)| (ui.input(|i| i.time) - start) as f32);
            let duration = anim(0.23);
            for (index, hit) in c.hits.iter().filter(|h| !(hide && have.contains(h.id.as_str()))).enumerate() {
                let got = have.contains(hit.id.as_str());
                let delay = 0.032 * index.min(6) as f32;
                let opacity = if duration > 0.0 && age < duration + delay && c.typed.is_none() {
                    ui.ctx().request_repaint();
                    ease((age - delay) / duration)
                } else { 1.0 };
                let (card, put) = self.card(ui, hit, got, &tags, opacity);
                if index == 0 && !ui.is_enabled() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("tour-result"), card.rect.intersect(ui.clip_rect())));
                }
                if put {
                    out.install = Some((hit.id.clone(), hit.title.clone()));
                } else if card.clicked() {
                    out.opened = Some((hit.id.clone(), hit.author.clone()));
                }
            }
            if c.hits.len() < c.total && !c.busy && !c.hits.is_empty() {
                ui.add_space(4.0);
                ui.vertical_centered(|ui| out.more = ui.button(t!("catalog-more")).clicked());
            } else if c.busy && !c.hits.is_empty() {
                ui.vertical_centered(crate::ui::spinner);
            }
        });
        out
    }

    /// One project as on Modrinth: picture, name and author, what it is, its categories; on the right «Поставить»
    /// (or «Уже стоит»), how many downloaded it and when it last changed. The card lights up under the pointer.
    fn card(&self, ui: &mut egui::Ui, hit: &Hit, got: bool, tags: &HashMap<&str, &Tag>, opacity: f32) -> (egui::Response, bool) {
        let mut put = false;
        let resp = ui.scope_builder(egui::UiBuilder::new().id_salt(("hit", &hit.id)).sense(Sense::click()), |ui| {
            ui.multiply_opacity(opacity);
            let hot = ui.ctx().animate_bool_with_time(ui.scope_id().with("hot"), ui.response().hovered(), anim(0.15));
            let v = ui.visuals();
            let fill = mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, hot * 0.8);
            let line = mix(v.widgets.noninteractive.bg_stroke.color, soft(ACCENT, 0.6), hot);
            egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, line)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let right = 160.0; // the column with the button and the numbers
                ui.horizontal_top(|ui| {
                    icon(ui, &hit.icon, &hit.title, 56.0);
                    ui.add_space(8.0);
                    let w = (ui.available_width() - right - 12.0).max(140.0);
                    ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(w);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::Label::new(RichText::new(&hit.title).strong().size(17.0)).selectable(false));
                            if !hit.author.is_empty() {
                                ui.add(egui::Label::new(RichText::new(t!("page-author", name = &hit.author)).weak()).selectable(false));
                            }
                        });
                        // Two lines at most, as on the site; the whole text is on its page.
                        let mut job = egui::text::LayoutJob::simple(hit.description.trim().to_string(), egui::TextStyle::Body.resolve(ui.style()), ui.visuals().text_color(), w);
                        job.wrap.max_rows = 2;
                        job.wrap.overflow_character = Some('…');
                        ui.add(egui::Label::new(ui.fonts_mut(|f| f.layout_job(job))).selectable(false));
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for name in hit.categories.iter().filter(|n| *n != "library").take(4) {
                                badge(ui, tags.get(name.as_str()).and_then(|t| t.icon.as_ref()), &tag_label(name));
                            }
                        });
                    });
                    // Rows of a fixed height: a right-to-left row would otherwise centre itself in all the height left.
                    let row = |ui: &mut egui::Ui, h: f32, add: &mut dyn FnMut(&mut egui::Ui)| {
                        ui.allocate_ui_with_layout(vec2(ui.available_width(), h), Layout::right_to_left(Align::Center), |ui| add(ui));
                    };
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), Layout::top_down(Align::Max), |ui| {
                        // Playful: put in while the card shows, its tick pops out.
                        let have = egui::Id::unique(("catalog-have", &hit.id));
                        if crate::ui::changed(ui.ctx(), have, &got) == Some(false) {
                            kick(ui.ctx(), have);
                        }
                        let pop = kicked(ui.ctx(), have, play(POP)).map_or(1.0, |k| 0.6 + 0.4 * spring(k));
                        row(ui, 30.0, &mut |ui| {
                            if got {
                                pill(ui, &t!("catalog-have"), mix(ui.visuals().faint_bg_color, *GREEN, 0.12), GREEN);
                                let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                crate::ui::icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(16.0, 16.0) * pop), Icon::Check, GREEN);
                            } else {
                                put = self.catalog.install_button(ui, self.queue.row(&self.root, &crate::queue::Key::Project(hit.id.clone())), &hit.id);
                            }
                        });
                        ui.add_space(4.0);
                        let small = |ui: &mut egui::Ui, icon: Icon, text: String| {
                            row(ui, 18.0, &mut |ui| {
                                ui.label(RichText::new(text.as_str()).small().weak());
                                crate::ui::icons::show(ui, icon, 13.0, ui.visuals().weak_text_color());
                            });
                        };
                        small(ui, Icon::Down, count_ru(hit.downloads));
                        let when = changed(&hit.updated);
                        if !when.is_empty() {
                            small(ui, Icon::Clock, when);
                        }
                    });
                });
            });
        });
        ui.add_space(6.0);
        let card = resp.response.on_hover_cursor(egui::CursorIcon::PointingHand);
        name_for_reader(&card, || hit.title.clone());
        (card, put)
    }

    fn search(&mut self, offset: usize) {
        let Some(r) = self.report.as_ref() else { return };
        let c = &mut self.catalog;
        let hide = if c.hide.unwrap_or(false) { installed_of(r, c.kind) } else { Vec::new() };
        let side = if c.kind == Kind::Mod { c.side } else { Side::Any };
        let ask = Ask { text: c.query.clone(), kind: c.kind, sort: SORTS[c.sort], categories: c.picked_of(c.kind), side, hide, offset };
        let p = r.profile.clone();
        c.asked += 1;
        let id = c.asked;
        (c.started, c.busy, c.typed) = (true, true, None);
        c.error.clear();
        self.spawn(move || crate::Msg::Search(Msg::Found(id, offset, net::modrinth::search(&ask, &p))));
    }

    /// News from the background: a page of the search, the categories, a check done.
    pub(crate) fn catalog_msg(&mut self, m: Msg) {
        match m {
            Msg::Found(id, offset, found) => {
                let c = &mut self.catalog;
                if id != c.asked {
                    return; // a search asked before the newest one
                }
                c.busy = false;
                match found {
                    Ok((hits, total)) => {
                        if offset == 0 {
                            c.hits = hits;
                        } else {
                            // A project that moved between pages while they came is shown once.
                            let shown: HashSet<String> = c.hits.iter().map(|h| h.id.clone()).collect();
                            c.hits.extend(hits.into_iter().filter(|h| !shown.contains(&h.id)));
                        }
                        c.total = total;
                    }
                    Err(e) => c.error = e,
                }
            }
            Msg::Tags(found) => {
                self.catalog.tags = match found {
                    Ok(v) => Tags::Ready(v),
                    Err(e) => Tags::Failed(e),
                }
            }
            Msg::Checked(id, look) => {
                if self.ask.open.is_some() && self.catalog.check.as_ref().is_some_and(|c| c.id == id) {
                    self.catalog.deferred = Some((id, look));
                    return;
                }
                let Some(c) = self.catalog.check.take_if(|c| c.id == id) else { return };
                let look = look.unwrap_or_else(|why| Look { files: Vec::new(), issues: Vec::new(), unread: vec![why], names: HashMap::new(), keys: Vec::new() });
                self.catalog.names.extend(look.names); // the queue shows them too
                if !matches!(c.whose, For::One(_)) && look.issues.is_empty() && look.unread.is_empty() {
                    if c.whose == For::Quiz {
                        self.quiz_accepted();
                    }
                    self.run(c.fixes);
                    return;
                }
                let mut fixes = c.fixes;
                // Keep the version selected by the preview when the project was not pinned.
                for fix in &mut fixes {
                    if let Fix::Install { project, version, .. } = fix && version.is_none()
                        && let Some(file) = look.files.iter().find(|f| f.project == *project && !f.version_id.is_empty()) {
                        *version = Some(file.version_id.clone());
                    }
                }
                let mut issues: Vec<(Issue, bool)> = Vec::new();
                for issue in look.issues {
                    // One toggle for one operation, even if multiple mods need it.
                    if let Some((_, fix)) = &issue.fix
                        && let Some((previous, _)) = issues.iter_mut().find(|(i, _)| i.fix.as_ref().is_some_and(|(_, f)| f == fix)) {
                        previous.text.push('\n');
                        previous.text.push_str(&issue.text);
                    } else {
                        let on = issue.fix.is_some();
                        issues.push((issue, on));
                    }
                }
                self.catalog.question = Some(Question { whose: c.whose, title: c.title, fixes, issues, unread: look.unread, keys: look.keys, files: look.files, skipped: false });
            }
        }
    }

    /// «Поставить» in the catalog or on a mod's page (`version`: the one picked in the versions window, else the
    /// newest offered). A mod is checked first, as an update is: its file and the mods it needs are read from
    /// Modrinth (a small part of each). Even without the metadata check the player confirms first.
    pub(crate) fn install_checked(&mut self, project: String, kind: Kind, name: String, version: Option<String>, fixes: &mut Vec<Fix>) {
        let Some(r) = self.report.as_ref() else { return };
        // No mod runs without a loader: that first. An installation not read for sure may have one.
        if kind == Kind::Mod && r.profile.loader.is_empty() && !r.profile.unconfirmed && !r.profile.server() {
            return self.quiz_before_mod(name);
        }
        // A data pack from its page goes in as the mod it comes as (a lone data pack belongs in one world).
        let kind = if kind == Kind::Datapack && !r.profile.loader.is_empty() { Kind::Mod } else { kind };
        let have: Vec<String> = installed(r).into_iter().map(String::from).collect();
        let fix = Fix::Install { project: project.clone(), kind, have: have.clone(), version: version.clone() };
        if self.catalog.check.is_some() || self.catalog.question.is_some() { return; }
        self.catalog.names.insert(project.clone(), name.clone());
        let title = name;
        // Nothing is known of what runs in a game whose loader is not known. A game without one takes a resource pack
        // and a shader, but none of the mods they ask for.
        let known = !r.profile.loader.is_empty() || kind != Kind::Mod && r.profile.plain();
        let check = self.ask.precheck && known && kind != Kind::Plugin;
        let here: Vec<String> = if r.profile.loader.is_empty() {
            r.items.iter().filter(|it| it.kind != Kind::Mod).filter_map(|it| Some(it.current.as_ref()?.project.clone())).collect()
        } else {
            have
        };
        // The versions window already confirmed an exact variant: only what a mod breaks or a pack brings is asked.
        if let Some(v) = &version
            && (!check || kind != Kind::Mod && self.page.required(v).is_some_and(|list| list.iter().all(|p| here.contains(p)))) {
            fixes.push(fix);
            return;
        }
        if !check {
            self.catalog.check_id += 1;
            self.catalog.question = Some(Question {
                title, whose: For::One(project), fixes: vec![fix], issues: vec![], unread: vec![], keys: vec![], files: vec![], skipped: true,
            });
            return;
        }
        self.check_first(For::One(project.clone()), title, vec![(project, version)], here, vec![fix]);
    }

    /// The mods `projects` (or a pack, a shader) checked as if they were in (`look`), off the window's thread, with
    /// what is here already (`have`: Modrinth's projects, none of them brought again); then the question titled
    /// `title`, or straight in.
    pub(crate) fn check_first(&mut self, whose: For, title: String, projects: Vec<(String, Option<String>)>, have: Vec<String>, fixes: Vec<Fix>) {
        let Some(r) = self.report.as_ref() else { return };
        let (report, root, name) = (r.clone(), self.root.clone(), title.clone());
        // Of one kind: a pack or a shader goes in alone, a set is of mods.
        let kind = fixes.iter().find_map(|f| match f { Fix::Install { kind, .. } => Some(*kind), _ => None }).unwrap_or(Kind::Mod);
        let id = self.catalog.start_check(whose, title, fixes);
        self.spawn(move || crate::Msg::Search(Msg::Checked(id, look(&root, &report, (kind, &name), &projects, &have))));
    }

    /// Whether mods are being checked before they go in: one «Поставить» at a time.
    pub(crate) fn checking(&self) -> bool {
        self.catalog.check.is_some()
    }

    /// The installation preview is open, including when there were no problems.
    pub(crate) fn catalog_asks(&self) -> bool {
        self.catalog.question.is_some()
    }

    /// The proposed files, optional repairs and any remaining risks.
    pub(crate) fn catalog_window(&mut self, ctx: &egui::Context) {
        if self.ask.open.is_some() {
            return;
        }
        if let Some((id, look)) = self.catalog.deferred.take() {
            self.catalog_msg(Msg::Checked(id, look));
        }
        let Some(q) = &mut self.catalog.question else { return };
        let Some(report) = self.report.as_ref() else { return };
        let answer = installflow::show(ctx, q, report, (&self.catalog.hits, &self.catalog.names), self.play.running, self.catalog.check_id);
        match answer {
            Some(true) => {
                let Some(q) = self.catalog.question.take() else { return };
                let mut fixes = q.fixes;
                fixes.extend(q.issues.into_iter().filter(|(_, on)| *on).filter_map(|(i, _)| i.fix.map(|(_, f)| f)));
                crate::each_once(&mut fixes); // two problems may have one fix (both «Обновить Fabric API»)
                // A new loader asks its own question (the launcher must be closed), and so does a mod taken out that
                // others need or that worlds have things of: this question did not say so. The rest was asked here.
                let warned = self.report.as_ref().is_some_and(|r| !crate::warnings(r, &fixes).1.is_empty());
                if warned || fixes.iter().any(|f| matches!(f, Fix::Loader { .. } | Fix::Rollback(_))
                    || matches!(f, Fix::Update { old, new, .. } if report.items.iter().any(|it| it.path == *old && it.current.as_ref().is_some_and(|v| v.date > new.date && v.version != new.version)))) {
                    self.request(fixes);
                    if let Some(c) = self.ask.open.as_mut() {
                        c.agreed.extend(q.keys);
                        if q.whose == For::Quiz { c.from = crate::screens::dialogs::Asker::Quiz; }
                    }
                } else {
                    if q.whose == For::Quiz {
                        self.quiz_accepted();
                    }
                    self.agreeing(q.keys, |app| app.run(fixes));
                }
            }
            Some(false) => self.catalog.question = None,
            None => {}
        }
    }
}

/// A problem's own fix that may go along with putting the project in: one that touches only files already there
/// (`added`: the ones that would come), or brings something from Modrinth.
fn goes_along(fix: &Fix, added: &[PathBuf]) -> bool {
    match fix {
        Fix::Update { old, .. } | Fix::Toggle { path: old, on: true, .. } | Fix::Backup(old) => !added.contains(old),
        Fix::Install { .. } | Fix::Get { .. } | Fix::Loader { .. } => true,
        _ => false,
    }
}

/// A category from Modrinth, with its picture read (off the UI thread).
fn made(t: net::modrinth::Tag) -> Tag {
    Tag { icon: outline::read(&t.icon), name: t.name, kind: t.kind, header: t.header }
}

/// A file Modrinth would give, as the item it would be in `mods`, with what it says inside.
fn item(root: &Path, r: &Remote, mut local: Local) -> Item {
    (local.sha1, local.size) = (r.sha1.clone(), r.size);
    Item { kind: Kind::Mod, path: root.join("mods").join(&r.file), file: r.file.clone(), enabled: true, local, current: Some(r.clone()), ..Default::default() }
}

/// Problems the game would have with these files in as well, that it does not have now (notes left out), and the
/// mod ids none of them has. The same checks as for the game itself, as `checks::after_update` runs them.
pub(crate) fn after_install(r: &Report, adds: &[Item], found: &HashMap<String, (String, String)>) -> (Vec<Issue>, Vec<String>) {
    let mut sim = r.clone();
    sim.crashes.clear();
    sim.online = None; // no "could not ask Modrinth": nobody asked
    sim.items.extend(adds.iter().cloned());
    crate::game::amend::apply(&mut sim);
    scan::relations(&mut sim);
    let (list, missing) = checks::check(&sim, found);
    (checks::brought(r, &sim.items, list), missing)
}

/// What putting `projects` in would do: the files `Fix::Install` would take for each (each leaves the others to
/// their own lines, as the batch does), read without downloading (about 100 KB each), then the checks for all of
/// them at once. Off the UI thread: it asks Modrinth.
fn look(root: &Path, r: &Report, (kind, title): (Kind, &str), projects: &[(String, Option<String>)], have: &[String]) -> Result<Look, String> {
    let (mut files, mut unread): (Vec<Remote>, Vec<String>) = (Vec::new(), Vec::new());
    let mut plan = Vec::<Remote>::new();
    let mut lost = Vec::new();
    for (project, version) in projects {
        let mut have = have.to_vec();
        have.extend(projects.iter().filter(|(p, _)| p != project).map(|(p, _)| p.clone()));
        let (got, failed) = net::modrinth::install_plan(project, kind, &r.profile, &have, &r.channel, version.as_deref())?;
        for (kind, f) in got {
            // A mod two of them need comes once. A resource pack one of them asks for cannot stop the game: not read.
            if !plan.iter().any(|x| x.project == f.project) { plan.push(f.clone()); }
            if kind == Kind::Mod && !files.iter().any(|x| x.project == f.project) {
                files.push(f);
            }
        }
        lost.extend(failed);
    }
    // What each is called: the window shows the names. One mod that comes alone is named already.
    let ids: Vec<&str> = plan.iter().map(|f| f.project.as_str()).chain(lost.iter().map(|l| l.project.as_str())).collect();
    let told = net::modrinth::titles(if ids.len() > 1 { &ids } else { &[] });
    let (without, untold) = lacks(title, &lost, &told, &r.profile);
    let mut names: HashMap<String, String> = told.into_iter().map(|(id, (name, _))| (id, name)).collect();
    if let [(project, _)] = projects { names.insert(project.clone(), title.to_string()); }
    unread.extend(untold);
    // Nothing but a pack or a shader: it has no description to read, and breaks no mod.
    if files.is_empty() {
        return Ok(Look { issues: without.into_iter().collect(), unread, files: plan, names, keys: Vec::new() });
    }
    let mut adds = Vec::new();
    for (f, read) in files.iter().zip(net::each(&files, 6, |f| net::modrinth::peek(f, r.profile.reader()))) {
        match read {
            Ok((l, _)) => {
                // Of what lies in the parts not read, nothing is promised.
                if !l.unread.is_empty() {
                    unread.push(format!("{} — {}", names.get(&f.project).unwrap_or(&f.file), t!("updating-parts")));
                }
                adds.push(item(root, f, l));
            }
            Err(e) => unread.push(format!("{} — {}", names.get(&f.project).unwrap_or(&f.file), net::say(&e, "Modrinth"))),
        }
    }
    let (mut issues, missing) = after_install(r, &adds, &HashMap::new());
    // A mod needed that none of them brings: if Modrinth has it, the problem gets a button to get it too.
    if !issues.is_empty() && !missing.is_empty() {
        let found = net::modrinth::resolve(&missing);
        if !found.is_empty() {
            issues = after_install(r, &adds, &found).0;
        }
    }
    let added: Vec<PathBuf> = adds.iter().map(|a| a.path.clone()).collect();
    // A fix that would touch the coming files themselves cannot go along: the window shows it as said only.
    for i in &mut issues {
        if i.fix.as_ref().is_some_and(|(_, f)| !goes_along(f, &added)) {
            i.fix = None;
        }
    }
    let who = |k: usize| r.items.iter().chain(&adds).nth(k).map(|it| it.id()).unwrap_or_default();
    let keys = issues.iter().map(|i| checks::key(i, who)).collect();
    let mut with = r.clone();
    with.items.extend(adds);
    let mut issues = crate::game::causes::merged(&with, &issues);
    issues.extend(without);
    Ok(Look { issues, unread, files: plan, names, keys })
}

/// The required projects that would not come (`names`: `modrinth::titles`), in words: what the resource pack or the
/// shader `title` goes in without, which the game starts with all the same; and the rest, which are a risk.
fn lacks(title: &str, lost: &[Lost], names: &HashMap<String, (String, bool)>, p: &model::Profile) -> (Option<Issue>, Vec<String>) {
    let (mut lines, mut mods, mut untold) = (Vec::new(), Vec::new(), Vec::new());
    for l in lost {
        match names.get(&l.project) {
            Some((name, true)) if l.none && l.by != Kind::Mod => {
                lines.push(t!("scan-dep-missing", name = title, mod = name, count = 0, rule = "", search = "none"));
                mods.push(name.as_str());
            }
            Some((name, _)) if l.none && l.by != Kind::Mod => lines.push(format!("{name} — {}", l.why)),
            Some((name, _)) => untold.push(format!("{name} — {}", l.why)),
            None => untold.push(l.why.clone()),
        }
    }
    if !mods.is_empty() {
        lines.push(if p.loader.is_empty() { t!("speed-no-loader") } else { format!("{} — {}", mods.join(&t!("common-list-sep")), net::modrinth::no_version(Some(Kind::Mod), p)) });
    }
    let issue = |text| Issue { cause: None, level: Level::Info, text, fix: None, link: None, site: None, off: false };
    ((!lines.is_empty()).then(|| issue(lines.join("\n"))), untold)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::{Dep, Profile};

    fn game() -> Report {
        let p = Profile { id: "fabric-loader-0.17.2-26.3".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.17.2".into(), ..Default::default() };
        let fapi = Local { id: "fabric-api".into(), name: "Fabric API".into(), version: "0.110.0".into(), loaders: vec!["fabric".into()], provides: vec![("fabric-api".into(), "0.110.0".into())], ..Default::default() };
        let sodium = Local { id: "sodium".into(), name: "Sodium".into(), version: "0.6.13".into(), loaders: vec!["fabric".into()], provides: vec![("sodium".into(), "0.6.13".into())], ..Default::default() };
        let mk = |file: &str, l: Local, project: &str| Item {
            kind: Kind::Mod,
            path: PathBuf::from("/game/mods").join(file),
            file: file.into(),
            enabled: true,
            local: l,
            current: Some(Remote { project: project.into(), ..Default::default() }),
            ..Default::default()
        };
        let mut r = Report { profile: p, items: vec![mk("fabric-api.jar", fapi, "P7dR8mSH"), mk("sodium.jar", sodium, "AANobbMI")], ..Default::default() };
        scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::new()).0;
        r
    }

    fn coming(id: &str, needs: Vec<Dep>, breaks: Vec<Dep>) -> Item {
        let l = Local { id: id.into(), name: id.into(), version: "1.0".into(), loaders: vec!["fabric".into()], provides: vec![(id.into(), "1.0".into())], depends: needs, breaks, ..Default::default() };
        let r = Remote { project: format!("p-{id}"), file: format!("{id}.jar"), ..Default::default() };
        item(Path::new("/game"), &r, l)
    }

    /// A mod that asks only for what is there brings no problem; one that needs a newer Fabric API, or breaks
    /// Sodium, or needs a mod nobody has, does, and only the new problem is told.
    #[test]
    fn what_a_new_mod_would_break() {
        let r = game();
        let dep = |id: &str, any: &[&str]| Dep { id: id.into(), any: any.iter().map(|s| s.to_string()).collect() };
        let fine = coming("fine", vec![dep("fabric-api", &[">=0.100.0"]), dep("minecraft", &["26.3"])], vec![]);
        assert!(after_install(&r, &[fine], &HashMap::new()).0.is_empty());

        let newer = coming("newer", vec![dep("fabric-api", &[">=0.119.0"])], vec![]);
        let (issues, _) = after_install(&r, &[newer], &HashMap::new());
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].text.contains("Fabric API"), "{}", issues[0].text);

        let rival = coming("rival", vec![], vec![dep("sodium", &["*"])]);
        let (issues, _) = after_install(&r, &[rival], &HashMap::new());
        assert!(issues.iter().any(|i| i.text.contains("Sodium")), "{issues:?}");

        let lonely = coming("lonely", vec![dep("cloth-config", &[])], vec![]);
        let (issues, missing) = after_install(&r, std::slice::from_ref(&lonely), &HashMap::new());
        assert!(!issues.is_empty() && missing.contains(&"cloth-config".to_string()), "{issues:?} {missing:?}");
        // Found on Modrinth: the problem gets a button to put it in, and that may go along.
        let found = HashMap::from([("cloth-config".to_string(), ("9s6osm5g".to_string(), "Cloth Config API".to_string()))]);
        let (issues, _) = after_install(&r, std::slice::from_ref(&lonely), &found);
        let fix = issues.iter().find_map(|i| i.fix.as_ref()).map(|(_, f)| f.clone()).expect("a fix to get it");
        assert!(matches!(&fix, Fix::Install { project, .. } if project == "9s6osm5g") && goes_along(&fix, std::slice::from_ref(&lonely.path)));
        // A fix that would take away the very file coming cannot go along.
        assert!(!goes_along(&Fix::Backup(lonely.path.clone()), &[lonely.path]));
        assert!(goes_along(&Fix::Backup(PathBuf::from("/game/mods/sodium.jar")), &[]));
    }

    #[test]
    fn clean_unread_and_skipped_plans_require_a_decision() {
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder("install-preview");
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(game());
        app.queue.pause();
        let fix = Fix::Install { project: "demo".into(), kind: Kind::Mod, have: vec![], version: None };
        let file = Remote { project: "demo".into(), file: "demo.jar".into(), version: "2".into(), version_id: "id-2".into(), ..Default::default() };
        for result in [
            Ok(Look { issues: vec![], files: vec![file.clone()], unread: vec![], names: HashMap::new(), keys: Vec::new() }),
            Ok(Look { issues: vec![], files: vec![file.clone()], unread: vec!["demo.jar".into()], names: HashMap::new(), keys: Vec::new() }),
            Err("offline".into()),
        ] {
            let risk = !result.as_ref().is_ok_and(|look| look.unread.is_empty());
            let id = app.catalog.start_check(For::One("demo".into()), "Demo".into(), vec![fix.clone()]);
            app.catalog_msg(Msg::Checked(id, result));
            let question = app.catalog.question.take().unwrap();
            assert_eq!(question.risk(), risk);
            if !question.files.is_empty() {
                assert!(matches!(&question.fixes[0], Fix::Install { version: Some(v), .. } if v == "id-2"));
            }
            assert!(app.queue.tasks.is_empty());
        }
        app.ask.precheck = false;
        let mut fixes = vec![];
        app.install_checked("demo".into(), Kind::Mod, "Demo".into(), None, &mut fixes);
        assert!(fixes.is_empty() && app.catalog.question.as_ref().unwrap().skipped);
        app.catalog.game_changed();
        assert!(!app.catalog_asks() && app.queue.tasks.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    /// A resource pack or a shader asks its question without a card where nothing was read; with a mod coming along the
    /// card tells of the check; what it goes in without is told, and stops nothing. Not checked: a warning, as for a mod.
    #[test]
    fn a_pack_says_what_comes_with_it() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let root = crate::testkit::game_folder("install-pack");
        let mut app = App::before_check(&ctx, root.clone());
        let r = game();
        (app.profiles, app.sel) = (vec![r.profile.clone()], 0);
        app.report = Some(r);
        app.queue.pause();
        let mut w = crate::testkit::Window::new(&ctx, 1000.0, 800.0);
        let fix = Fix::Install { project: "patrix".into(), kind: Kind::Pack, have: vec![], version: None };
        let file = |project: &str, file: &str| Remote { project: project.into(), file: file.into(), version: "1".into(), ..Default::default() };
        let pack = file("patrix", "Patrix.zip");
        let lost = |by, none| Lost { project: "etf".into(), by, none, why: "нет".into() };
        let names = HashMap::from([("etf".to_string(), ("ETF".to_string(), true))]);
        let plain = model::Profile { mc: "26.3".into(), no_loader: true, ..Default::default() };
        let (without, untold) = lacks("Patrix", &[lost(Kind::Pack, true)], &names, &plain);
        assert!(untold.is_empty());
        let without = without.unwrap();
        assert_eq!(without.text, format!("Для «Patrix» нужен ещё один мод — «ETF», а его нет.\n{}", t!("speed-no-loader")));
        // With a loader it is Modrinth that has none. A mod's own need, and what Modrinth did not tell, stay a risk.
        let fabric = crate::testkit::fabric_game();
        assert!(lacks("Patrix", &[lost(Kind::Pack, true)], &names, &fabric).0.unwrap().text.ends_with("\nETF — на Modrinth нет версии под Fabric 26.3"));
        for l in [lost(Kind::Mod, true), lost(Kind::Pack, false)] {
            let (without, untold) = lacks("Patrix", &[l], &names, &fabric);
            assert!(without.is_none() && untold == ["ETF — нет"], "{untold:?}");
        }

        let (checked, not_checked) = (t!("installflow-checked"), t!("installflow-skipped"));
        let alone = Look { files: vec![pack.clone()], issues: vec![], unread: vec![], names: HashMap::new(), keys: Vec::new() };
        let with = Look { files: vec![pack.clone(), file("etf", "etf.jar")], issues: vec![], unread: vec![], names: HashMap::new(), keys: Vec::new() };
        let bare = Look { files: vec![pack], issues: vec![without.clone()], unread: vec![], names: HashMap::new(), keys: Vec::new() };
        for (look, card, note) in [(alone, false, false), (with, true, false), (bare, false, true)] {
            let id = app.catalog.start_check(For::One("patrix".into()), "Patrix".into(), vec![fix.clone()]);
            app.catalog_msg(Msg::Checked(id, Ok(look)));
            let t = w.settle(&mut app);
            let q = app.catalog.question.as_ref().unwrap();
            assert!(!q.risk() && !q.skipped);
            assert!(crate::testkit::node(&t, &t!("catalog-install")).is_some());
            assert_eq!(crate::testkit::node(&t, &checked).is_some(), card);
            assert_eq!(crate::testkit::node(&t, &without.text).is_some(), note);
            assert!(crate::testkit::node(&t, &not_checked).is_none());
            app.catalog.question = None;
        }
        app.ask.precheck = false;
        app.install_checked("patrix".into(), Kind::Pack, "Patrix".into(), None, &mut vec![]);
        let t = w.settle(&mut app);
        assert!(app.catalog.question.as_ref().unwrap().risk() && crate::testkit::node(&t, &not_checked).is_some());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    #[ignore] // global language
    fn installation_in_every_language() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let ctx = egui::Context::default();
            let root = crate::testkit::game_folder(&format!("install-{}", lang.code));
            let mut app = App::before_check(&ctx, root.clone());
            let r = game();
            app.profiles = vec![r.profile.clone()];
            app.sel = 0;
            app.report = Some(r);
            app.queue.pause();
            let fix = Fix::Install { project: "demo".into(), kind: Kind::Mod, have: vec![], version: None };
            let update = Fix::Update { kind: Kind::Mod, old: "/game/mods/sodium.jar".into(), new: Remote { version: "1.7".into(), ..Default::default() } };
            let problem = Issue { cause: None, level: Level::Error, text: "Demo → Sodium 1.7".into(), fix: Some(("Sodium".into(), update)), link: None, site: None, off: false };
            let start = |app: &mut App| {
                let id = app.catalog.start_check(For::One("demo".into()), "Demo ".repeat(20), vec![fix.clone()]);
                app.catalog_msg(Msg::Checked(id, Ok(Look { files: vec![], issues: vec![problem.clone(), problem.clone()], unread: vec![], names: HashMap::new(), keys: Vec::new() })));
                assert_eq!(app.catalog.question.as_ref().unwrap().issues.len(), 1);
            };
            let click = |tree: &egui::accesskit::TreeUpdate, name: &str| {
                let (id, n) = tree.nodes.iter().find(|(_, n)| matches!(n.role(), Role::Button | Role::CheckBox) && n.label() == Some(name)).unwrap_or_else(|| panic!("{} {name}", lang.code));
                let b = n.bounds().unwrap();
                assert!(b.x1 <= 900.0 && b.y1 <= 560.0, "{} {name} {b:?}", lang.code);
                vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
            };
            let mut window = crate::testkit::Window::new(&ctx, 900.0, 560.0);
            start(&mut app);
            let tree = window.settle(&mut app);
            assert!(ctx.memory(|m| m.focused().is_some()));
            let _ = click(&tree, &t!("installflow-update"));
            window.draw_with(&mut app, click(&tree, "Sodium"));
            let tree = window.settle(&mut app);
            assert!(app.catalog.question.as_ref().unwrap().risk());
            let _ = click(&tree, &t!("installflow-without"));
            let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
            window.draw_with(&mut app, vec![key(egui::Key::Tab)]);
            window.draw_with(&mut app, vec![key(egui::Key::Escape)]);
            assert!(!app.catalog_asks() && app.queue.tasks.is_empty());
            start(&mut app);
            let tree = window.settle(&mut app);
            window.draw_with(&mut app, click(&tree, "Sodium"));
            let tree = window.settle(&mut app);
            window.draw_with(&mut app, click(&tree, &t!("installflow-without")));
            assert_eq!(app.queue.tasks[0].fixes, [fix]);
            let _ = std::fs::remove_dir_all(root);
        }
        crate::i18n::set("ru");
    }

    #[test]
    fn search_and_install_answers_belong_to_their_game() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("catalog-answers"));
        app.queue.pause();
        app.catalog.busy = true;
        let search = app.catalog.asked;
        let old = app.catalog.start_check(For::One("one".into()), String::new(), vec![Fix::Backup("a.jar".into())]);
        app.catalog_msg(Msg::Found(search, 0, Ok((vec![], 5))));
        assert!(!app.catalog.busy && app.catalog.total == 5 && app.checking());
        app.catalog.game_changed();
        assert!(!app.checking() && !app.catalog.started && app.catalog.total == 0);
        let new = app.catalog.start_check(For::One("two".into()), String::new(), vec![]);
        app.catalog_msg(Msg::Found(search, 0, Err("old".into())));
        app.catalog_msg(Msg::Checked(old, Err("old".into())));
        assert!(app.catalog.error.is_empty() && app.queue.tasks.is_empty());
        assert_eq!(app.catalog.check.as_ref().unwrap().id, new);
    }

    #[test]
    fn confirmed_quiz_waits_for_other_questions_without_asking_twice() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("quiz-one-question"));
        app.queue.pause();
        app.report = Some(game());
        let fixes = ["a", "b"].map(|p| Fix::Install { project: p.into(), kind: Kind::Mod, have: vec![], version: None }).to_vec();
        app.ask.open = Some(Default::default());
        let id = app.catalog.start_check(For::Quiz, "Set".into(), fixes.clone());
        app.catalog_msg(Msg::Checked(id, Ok(Look { files: vec![], issues: vec![], unread: vec![], names: HashMap::new(), keys: Vec::new() })));
        assert!(app.ask.open.is_some() && app.queue.tasks.is_empty());
        app.ask.open = None;
        app.catalog_window(&ctx);
        assert!(app.ask.open.is_none());
        assert_eq!(app.queue.tasks[0].fixes, fixes);
    }

    /// What «Игра тормозит?» puts in goes straight in when it goes with the mods here, and is asked about when it does
    /// not; «Подобрать моды» is a page of its own, and its offer stays.
    #[test]
    fn mods_for_speed_are_checked_too() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder("speed-check");
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(game());
        app.queue.pause();
        let fixes = vec![Fix::Install { project: "a".into(), kind: Kind::Mod, have: vec![], version: None }];
        let offer = |app: &App| crate::game::prefs::setting(&app.root, crate::game::prefs::QUIZ);
        let before = offer(&app);
        let mut answer = |issues: Vec<Issue>| {
            let id = app.catalog.start_check(For::Speed, "Не пойдёт".into(), fixes.clone());
            app.catalog_msg(Msg::Checked(id, Ok(Look { files: vec![], issues, unread: vec![], names: HashMap::new(), keys: Vec::new() })));
            (app.queue.tasks.len(), app.catalog.question.as_ref().map(|q| q.title.clone()))
        };
        assert_eq!(answer(vec![]), (1, None));
        let bad = Issue { cause: None, level: Level::Error, text: "Не вместе".into(), fix: None, link: None, site: None, off: false };
        assert_eq!(answer(vec![bad]), (1, Some("Не пойдёт".into())));
        assert_eq!(offer(&app), before);
        let _ = std::fs::remove_dir_all(root);
    }

    /// «Поставить и исправить» takes away a mod another one needs: its warning comes first, as everywhere (it went with
    /// no word of it, and nothing asked later). Two problems with one fix: it goes once (two downloads of one file
    /// shared its `.part`). The game closed: the question says only the way back, not that the game is open.
    #[test]
    fn a_fix_that_takes_a_needed_mod_says_so() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("catalog-fix-warns");
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut r = game();
        let user = Item { local: Local { depends: vec![Dep { id: "sodium".into(), any: vec!["*".into()] }], ..r.items[1].local.clone() }, ..r.items[1].clone() };
        r.items.push(Item { path: PathBuf::from("/game/mods/extra.jar"), file: "extra.jar".into(), local: Local { id: "extra".into(), provides: vec![("extra".into(), "1".into())], ..user.local }, ..user });
        scan::relations(&mut r);
        app.report = Some(r);
        app.queue.pause(); // what goes in waits: nothing is asked of Modrinth
        let install = Fix::Install { project: "p-rival".into(), kind: Kind::Mod, have: Vec::new(), version: None };
        let issue = |fix: Fix| (Issue { cause: None, level: crate::game::model::Level::Error, text: "x".into(), fix: Some(("y".into(), fix)), link: None, site: None, off: false }, true);
        let out = Fix::Backup(PathBuf::from("/game/mods/sodium.jar"));
        app.catalog.question = Some(Question { files: vec![], skipped: false, whose: For::One(String::new()), title: "Поставить?".into(), fixes: vec![install.clone()], issues: vec![issue(out)], unread: Vec::new(), keys: Vec::new() });
        let mut w = crate::testkit::Window::new(&ctx, 1707.0, 996.0);
        let t = w.settle(&mut app);
        assert!(crate::testkit::node(&t, &t!("windows-back-anytime")).is_some(), "the game is closed: not «Игра сейчас открыта»");
        let ok = t.nodes.iter().find(|(_, n)| n.label() == Some(t!("installflow-ask-mend").as_str())).map(|(id, _)| *id).unwrap();
        let click = |id| vec![egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Click, target_tree: egui::accesskit::TreeId::ROOT, target_node: id, data: None })];
        w.draw_with(&mut app, click(ok));
        assert!(app.queue.tasks.is_empty(), "not straight in");
        assert!(app.ask.open.as_ref().is_some_and(|c| c.warn.iter().any(|l| l.contains("Sodium"))), "its warning, asked about");

        // Nothing taken away, one fix twice: in at once, once.
        app.ask.open = None;
        let update = Fix::Install { project: "P7dR8mSH".into(), kind: Kind::Mod, have: Vec::new(), version: None };
        app.catalog.question = Some(Question { files: vec![], skipped: false, whose: For::One(String::new()), title: "Поставить?".into(), fixes: vec![install], issues: vec![issue(update.clone()), issue(update)], unread: Vec::new(), keys: Vec::new() });
        let t = w.settle(&mut app);
        let ok = t.nodes.iter().find(|(_, n)| n.label() == Some(t!("installflow-ask-mend").as_str())).map(|(id, _)| *id).unwrap();
        w.draw_with(&mut app, click(ok));
        let fixes: Vec<&Fix> = app.queue.tasks.iter().flat_map(|t| &t.fixes).collect();
        assert_eq!(fixes.len(), 2, "the mod and the fix, once: {fixes:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// What comes along with a mod is shown by its title, the file under it; the queue calls it so as well.
    #[test]
    fn what_comes_along_is_named() {
        let root = crate::testkit::game_folder("catalog-along");
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.report = Some(game());
        app.queue.pause();
        let file = |project: &str, file: &str| Remote { project: project.into(), file: file.into(), version: "15.0".into(), ..Default::default() };
        let fix = Fix::Install { project: "demo".into(), kind: Kind::Mod, have: vec![], version: None };
        let id = app.catalog.start_check(For::One("demo".into()), "Demo".into(), vec![fix]);
        let names = HashMap::from([("9s6osm5g".to_string(), "Cloth Config API".to_string())]);
        let files = vec![file("demo", "demo.jar"), file("9s6osm5g", "cloth-config-15.jar"), file("QqQq1111", "unnamed.jar")];
        app.catalog_msg(Msg::Checked(id, Ok(Look { issues: vec![], files, unread: vec![], names, keys: Vec::new() })));
        let mut w = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        let t = w.settle(&mut app);
        for s in ["Demo", "Cloth Config API", "15.0 · cloth-config-15.jar", "unnamed.jar"] {
            assert!(crate::testkit::node(&t, s).is_some(), "{s}");
        }
        assert!(crate::testkit::node(&t, "cloth-config-15.jar").is_none(), "the file is only the second line");
        assert!(!t.nodes.iter().any(|(_, n)| n.label().is_some_and(|l| l.contains("QqQq1111"))), "no code");
        assert_eq!(app.catalog.name_of("9s6osm5g").as_deref(), Some("Cloth Config API"));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A filter drawn by hand (where it works, a category) says its name and whether it is on to a screen reader, as a
    /// chip does: Tab reached it, and the reader said nothing.
    #[test]
    fn a_filter_is_named() {
        use eframe::egui::accesskit::{Role, Toggled};
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 300.0))), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            facet(ui, true, None, "Любые", true);
            facet(ui, false, None, "Магия", false);
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.expect("AccessKit is on");
        let said = |name: &str| tree.nodes.iter().find(|(_, n)| n.label() == Some(name)).map(|(_, n)| (n.role(), n.toggled()));
        assert_eq!(said("Любые"), Some((Role::Button, Some(Toggled::True))));
        assert_eq!(said("Магия"), Some((Role::Button, Some(Toggled::False))));
    }

    /// In a narrow window the words of «Скрыть установленное» and «Подобрать моды» go over two rows: each row of them
    /// was a stop of Tab of its own, the second with no name. Now the switch is the one stop, and the link one too.
    #[test]
    fn wrapped_words_are_one_stop() {
        use eframe::egui::accesskit::Action;
        crate::i18n::set("ru");
        let root = crate::testkit::temp("catalog-narrow");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.report = Some(Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        (app.catalog.started, app.catalog.tags) = (true, Tags::Ready(Vec::new())); // nothing asked of Modrinth
        app.tab = crate::Tab::Catalog;
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut tree = None;
        for time in 1..5 {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(560.0, 418.0));
            let input = egui::RawInput { time: Some(time as f64), screen_rect: Some(screen), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(&mut app, ui, &mut frame));
            out.textures_delta.clear();
            tree = out.platform_output.accesskit_update.take();
        }
        let tree = tree.expect("AccessKit is on");
        let stops: Vec<Option<&str>> = tree.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus)).map(|(_, n)| n.label()).collect();
        assert!(stops.iter().all(|l| l.is_some_and(|l| !l.trim().is_empty())), "a stop with no name: {stops:?}");
        for words in [t!("catalog-hide"), t!("catalog-quiz.link")] {
            assert_eq!(stops.iter().filter(|l| **l == Some(words.as_str())).count(), 1, "«{words}»: {stops:?}");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Facets as Modrinth takes them: the game, the loader, every category chosen, where it runs, what is hidden.
    #[test]
    fn facets_for_a_search() {
        let p = Profile { mc: "26.3".into(), loader: "quilt".into(), ..Default::default() };
        let a = Ask { kind: Kind::Mod, categories: vec!["magic".into(), "storage".into()], side: Side::Client, hide: vec!["AANobbMI".into()], ..Default::default() };
        let f = net::modrinth::facets(&a, &p).to_string();
        for part in [
            r#"["project_type:mod"]"#,
            r#"["versions:26.3"]"#,
            r#"["categories:quilt","categories:fabric"]"#,
            r#"["categories:magic"],["categories:storage"]"#,
            r#"["client_side:required","client_side:optional"],["server_side:optional","server_side:unsupported"]"#,
            r#"["project_id!=AANobbMI"]"#,
        ] {
            assert!(f.contains(part), "{part} in {f}");
        }
        // Data packs: those that also come as a mod, found by their mod version; packs: no loader, no side.
        let d = net::modrinth::facets(&Ask { kind: Kind::Datapack, side: Side::Server, ..Default::default() }, &p).to_string();
        assert!(d.contains("all_project_types:datapack") && d.contains("categories:quilt") && !d.contains("server_side"), "{d}");
        let pack = net::modrinth::facets(&Ask { kind: Kind::Pack, ..Default::default() }, &p).to_string();
        assert!(pack.contains("project_type:resourcepack") && !pack.contains("categories:"), "{pack}");
    }

    /// Real network: Iris for Fabric 26.3 brings Sodium, both read without downloading; on a game with nothing
    /// else that breaks nothing (it takes the Sodium Iris names: the newest one, a beta, says it breaks this Iris).
    /// With a very old Sodium already in, Iris would not start: that is told.
    #[test]
    #[ignore]
    fn checks_before_install() {
        let p = Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.99.0".into(), ..Default::default() };
        let empty = Report { profile: p.clone(), ..Default::default() };
        let (files, failed) = net::modrinth::install_plan("iris", Kind::Mod, &p, &[], "release", None).unwrap();
        assert!(files.len() >= 2 && failed.is_empty(), "{files:?} {failed:?}");
        let fine = look(Path::new("/game"), &empty, (Kind::Mod, "Iris"), &[("iris".into(), None)], &[]).unwrap();
        assert!(fine.issues.is_empty() && fine.unread.is_empty(), "{:?} {:?}", fine.issues, fine.unread);

        let old = Local { id: "sodium".into(), name: "Sodium".into(), version: "0.1.0".into(), loaders: vec!["fabric".into()], provides: vec![("sodium".into(), "0.1.0".into())], ..Default::default() };
        let sodium = Item { kind: Kind::Mod, path: "/game/mods/sodium.jar".into(), file: "sodium.jar".into(), enabled: true, local: old, current: Some(Remote { project: "AANobbMI".into(), ..Default::default() }), ..Default::default() };
        let mut r = Report { profile: p, items: vec![sodium], ..Default::default() };
        scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::new()).0;
        let bad = look(Path::new("/game"), &r, (Kind::Mod, "Iris"), &[("iris".into(), None)], &["AANobbMI".into()]).unwrap();
        assert!(bad.issues.iter().any(|i| i.text.contains("Sodium")), "{:?}", bad.issues);
    }

    /// Real network: Patrix 32x brings its three mods to a Fabric game, and none to a game without a loader, which is told.
    #[test]
    #[ignore]
    fn a_pack_with_mods_on_modrinth() {
        let fabric = Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.99.0".into(), ..Default::default() };
        let plain = Profile { mc: "26.3".into(), no_loader: true, ..Default::default() };
        let ask = |p: &Profile| look(Path::new("/game"), &Report { profile: p.clone(), ..Default::default() }, (Kind::Pack, "Patrix"), &[("patrix-32x".into(), None)], &[]).unwrap();
        let (with, without) = (ask(&fabric), ask(&plain));
        assert!(with.files.iter().filter(|f| f.file.ends_with(".jar")).count() >= 3 && with.unread.is_empty(), "{:?} {:?}", with.files, with.unread);
        assert!(without.files.len() == 1 && without.unread.is_empty(), "{:?} {:?}", without.files, without.unread);
        assert!(without.issues[0].text.lines().count() == 4 && without.issues[0].text.contains("Entity Texture Features"), "{:?}", without.issues);
    }

    #[test]
    fn words_for_categories() {
        crate::i18n::set("ru");
        assert_eq!(tag_label("magic"), "Магия");
        assert_eq!(tag_label("16x"), "16x");
        assert_eq!(tag_label("kitchen-sink"), "Kitchen sink");
        assert_ne!(tag_label("potato"), "potato");
        assert_eq!(changed("not a date"), "");
    }
}
