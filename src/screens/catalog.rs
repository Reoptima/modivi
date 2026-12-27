//! «Найти новое»: Modrinth's catalog, only what fits this game. Filters as on Modrinth's site (categories with
//! their pictures, where a mod runs, the order), what is installed left out if one wants, and before a mod goes in,
//! the check that runs before updates: the files' own descriptions are read and the checks run as if they were in.
//! A resource pack and a shader are checked for the mods they bring.

use crate::net::{self, modrinth::{Ask, Hit, Side}};
use crate::ui::outline::{self, Outline};
use crate::apply::Fix;
use crate::game::model::{Kind, Report};
use crate::ui::*;
use crate::{App, time};
use crate::game::{model, prefs};
use super::installing::{Another, Found, Installing};
use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, vec2};
use std::collections::{HashMap, HashSet};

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
    typed: Option<f64>,         // when the words last changed: they are looked up after a short pause
    tags: Tags,                 // Modrinth's categories, asked once a session
    filters_open: bool,         // in a narrow window the filters fold away above the results
    pub(super) installing: Installing, // «Поставить» pressed: what it would do is being looked into
    pub(crate) names: HashMap<String, String>, // what «Поставить» was pressed for, and what comes with it: Modrinth's id -> the name there
}

/// What the background work brings back.
pub(crate) enum Msg {
    Found(u64, usize, Result<(Vec<Hit>, usize), String>), // which search, from which hit, the page
    Tags(Result<Vec<Tag>, String>),
    Checked(u64, Result<Box<Found>, String>),
    Other(u64, Box<Another>),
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
pub(super) fn installed(r: &Report) -> HashSet<&str> {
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
        if self.installing.busy_with(project) {
            ui.label(RichText::new(t!("catalog-checking")).weak());
            crate::ui::spinner(ui);
            return false;
        }
        let label = format!("{}…", t!("catalog-install"));
        let b = filled(egui::Button::new((icons::atom_white(Icon::Down, 15.0), RichText::new(&label).strong().color(Color32::WHITE))), ACCENT);
        let b = ui.add_enabled(!self.installing.busy(), b);
        if let Some(name) = self.name_of(project) {
            crate::ui::whose_for_reader(&b, &label, &name);
        }
        b.clicked()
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
        self.installing.forget();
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
            let room = ui.available_size_before_wrap().x - text.size().x - 5.0; // the link's own edges and a point to spare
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
                if crate::ui::small_button(ui, t!("catalog-tags-again")).clicked() {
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
            Msg::Checked(id, found) => self.install_checked_came(id, found.map(|f| *f)),
            Msg::Other(id, found) => self.other_came(id, *found),
        }
    }
}

/// A category from Modrinth, with its picture read (off the UI thread).
fn made(t: net::modrinth::Tag) -> Tag {
    Tag { icon: outline::read(&t.icon), name: t.name, kind: t.kind, header: t.header }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Profile;

    /// The icon of «Поставить» is as white as its words: in the light theme it was dark on the green.
    #[test]
    fn the_icon_is_as_white_as_the_words() {
        use egui::Shape;
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        let mut out = ctx.run_ui(Default::default(), |ui| _ = Catalog::default().install_button(ui, None, "fox"));
        out.textures_delta.clear();
        fn dark(s: &Shape) -> bool {
            let deep = |c: Color32| c.a() > 0 && c.r() < 100 && c.g() < 90;
            match s {
                Shape::Vec(all) => all.iter().any(dark),
                Shape::LineSegment { stroke, .. } => deep(stroke.color),
                Shape::Path(p) => matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if deep(c)),
                _ => false,
            }
        }
        let lines = out.shapes.iter().filter(|c| matches!(c.shape, Shape::Vec(_) | Shape::LineSegment { .. } | Shape::Path(_))).count();
        assert!(lines > 0 && !out.shapes.iter().any(|c| dark(&c.shape)), "{:?}", out.shapes);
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
