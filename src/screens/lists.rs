//! The lists of mods, libraries, resource packs, shaders and datapacks: what each shows, its rows by groups or
//! by series, and the bar for what is ticked.

use crate::apply::Fix;
use crate::game::model::{Item, Kind, Report};
use crate::game::scan;
use crate::matching::{self, Query, fold};
use crate::queue::Row;
use crate::ui::find_box;
use crate::ui::*;
use crate::{Tab, in_tab, update_fix};
use eframe::egui::{self, Button, RichText};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;

/// «Мои моды»: which list, how it is grouped, searched, filtered and ordered, and the rows ticked.
pub struct Lists {
    pub tab: Tab, // the list last shown, to come back to
    pub view: View,
    pub filter: String,
    pub show: Show,
    pub sort: Sort,
    pub checked: HashSet<PathBuf>,
}

impl Default for Lists {
    fn default() -> Self {
        Lists { tab: Tab::Mods, view: View::List, filter: String::new(), show: Show::All, sort: Sort::Problems, checked: HashSet::new() }
    }
}

/// How the mod list is grouped.
#[derive(Clone, Copy, PartialEq)]
pub enum View {
    List,
    Series, // families by name, and main mods with their add-ons
    Authors,
    Categories,
    Worlds, // datapacks, by world
}

/// Which rows a list shows.
#[derive(Clone, Copy, PartialEq)]
pub enum Show {
    All,
    Problems,
    Updates,
    Off,
    Unknown,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Sort {
    Problems,
    Name,
    Newest,
    Biggest,
}

impl Sort {
    pub fn label(self) -> &'static str {
        match self {
            Sort::Problems => ts!("pages-sort-problems"),
            Sort::Name => ts!("pages-sort-name"),
            Sort::Newest => ts!("pages-sort-newest"),
            Sort::Biggest => ts!("pages-sort-biggest"),
        }
    }
}

pub fn intro(tab: Tab) -> (&'static str, &'static str) {
    match tab {
        Tab::Mods => (ts!("pages-tab-mods"), ts!("pages-tab-mods-about")),
        Tab::Libraries => (ts!("pages-tab-libraries"), ts!("pages-tab-libraries-about")),
        Tab::Packs => (ts!("pages-tab-packs"), ts!("pages-tab-packs-about")),
        Tab::Shaders => (ts!("pages-tab-shaders"), ts!("pages-tab-shaders-about")),
        Tab::Datapacks => (ts!("pages-tab-datapacks"), ts!("pages-tab-datapacks-about")),
        Tab::Crashes => (ts!("main-nav-crashes"), ts!("pages-tab-crashes-about")),
        Tab::Upgrade => (ts!("pages-tab-upgrade"), ts!("pages-tab-upgrade-about")),
        Tab::Catalog => (ts!("main-nav-catalog"), ""),
        Tab::Home | Tab::More | Tab::Space | Tab::Access | Tab::Settings | Tab::Share | Tab::Quiz | Tab::OwnServer => ("", ""), // these pages have their own headlines
    }
}

/// A list's icon: on its switch, and where it has nothing to show.
pub fn tab_icon(tab: Tab) -> Icon {
    match tab {
        Tab::Packs => Icon::Picture,
        Tab::Shaders => Icon::Sun,
        Tab::Datapacks => Icon::Map,
        _ => Icon::Cube,
    }
}

/// The lists, as their tabs stand.
pub const TABS: [Tab; 4] = [Tab::Mods, Tab::Packs, Tab::Shaders, Tab::Datapacks];

/// What a list holds: the kind the catalog looks for from it.
pub fn kind_of(tab: Tab) -> Kind {
    match tab {
        Tab::Packs => Kind::Pack,
        Tab::Shaders => Kind::Shader,
        Tab::Datapacks => Kind::Datapack,
        _ => Kind::Mod,
    }
}

/// A list, for the texts' choices.
fn key(tab: Tab) -> &'static str {
    match tab {
        Tab::Packs => "packs",
        Tab::Shaders => "shaders",
        Tab::Datapacks => "datapacks",
        _ => "mods",
    }
}

/// The grey words in the search box of list `tab`.
pub fn search_hint(tab: Tab) -> String {
    t!("pages-search-hint", tab = key(tab), keys = shortcut(egui::Modifiers::COMMAND, egui::Key::F))
}

/// What the search box looks through: the name and the file's name.
fn words(it: &Item) -> String {
    fold(&format!("{} {}", it.name(), it.file))
}

/// The words in the search box of list `tab` (with the mods, their helpers too), made ready: as typed, or — when they
/// find nothing there and the same keys in the other keyboard layout do — as meant (then true).
pub fn query(r: &Report, tab: Tab, typed: &str) -> (Query, bool) {
    let page = |it: &Item| in_tab(tab, it) || (tab == Tab::Mods && in_tab(Tab::Libraries, it));
    let q = matching::query(typed, |q| r.items.iter().any(|it| page(it) && q.fits(&words(it))));
    let other = !q.is_empty() && q.words() != Query::new(typed).words();
    (q, other)
}

/// The rows of list `tab` that `show` lets through and the search box finds (as Ctrl+K finds: by the name or the
/// file, with slips), in order `sort`.
pub fn visible_items(r: &Report, tab: Tab, q: &Query, show: Show, sort: Sort) -> Vec<usize> {
    let shown = |i: usize, it: &Item| match show {
        Show::Problems => r.problems(i).next().is_some(),
        Show::All => true,
        Show::Updates => it.enabled && it.update.is_some(),
        Show::Off => !it.enabled,
        Show::Unknown => !it.local.busy && it.current.is_none(),
    };
    let mut ids: Vec<usize> = (0..r.items.len()).filter(|&i| in_tab(tab, &r.items[i]) && shown(i, &r.items[i]) && (q.is_empty() || q.fits(&words(&r.items[i])))).collect();
    match sort {
        // Of the updates, those that go in come first.
        Sort::Problems if show == Show::Updates => ids.sort_by_key(|&i| (r.problems(i).next().is_none(), r.held(&r.items[i]))),
        Sort::Problems => ids.sort_by_key(|&i| r.problems(i).next().is_none()),
        Sort::Name => {} // the report is sorted by name already
        Sort::Newest => ids.sort_by_key(|&i| std::cmp::Reverse(r.items[i].local.mtime)),
        Sort::Biggest => ids.sort_by_key(|&i| std::cmp::Reverse(r.items[i].local.size)),
    }
    ids
}

/// "Shown 2 of 101" while the search box or a filter narrows the list; and, when the words were typed with the other
/// keyboard layout on, what is looked for instead.
pub fn counted(ui: &mut egui::Ui, shown: usize, all: usize, meant: Option<&str>) {
    let text = match meant {
        Some(q) => t!("pages-found-layout", shown = shown, all = all, query = q),
        None => t!("pages-found", shown = shown, all = all),
    };
    ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
}

/// A way out of a list that shows nothing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    All,     // the filter back to «Все»
    Clear,   // the search box emptied
    Catalog, // «Найти новое», for files of this list's kind, with the words typed
}

/// Instead of the rows, when there are none: why, and the ways out. `total`: the rows the list has; `typed`: the words
/// in the search box; `in_all`: the rows they find with the filter «Все».
pub fn empty(ui: &mut egui::Ui, tab: Tab, show: Show, typed: &str, total: usize, in_all: usize) -> Option<Way> {
    let typed = typed.trim();
    let filter = match show {
        Show::All => None,
        Show::Problems => Some(("problems", t!("pages-problems"))),
        Show::Updates => Some(("updates", t!("pages-show-updates"))),
        Show::Off => Some(("off", t!("pages-show-off"))),
        Show::Unknown => Some(("unknown", t!("pages-show-unknown"))),
    };
    let (icon, title, text) = if total == 0 {
        (tab_icon(tab), t!("pages-empty-none", tab = key(tab)), None)
    } else if !typed.is_empty() {
        let title = match &filter {
            Some((_, name)) => t!("pages-empty-found-in", tab = key(tab), filter = name, query = typed),
            None => t!("pages-empty-found", tab = key(tab), query = typed),
        };
        (Icon::Search, title, (in_all == 0).then(|| t!("pages-empty-found.text")))
    } else if show == Show::Problems {
        (Icon::Check, t!("pages-no-problems"), None)
    } else if let Some((show, _)) = &filter {
        (tab_icon(tab), t!("pages-empty-show", show = *show), None)
    } else {
        return None; // «Все», nothing typed, and rows there: they are shown
    };
    let mut way = None;
    ui.add_space(6.0);
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            crate::ui::icons::show(ui, icon, 22.0, ui.visuals().weak_text_color());
            ui.add(egui::Label::new(RichText::new(title).size(17.0).strong()).wrap());
        });
        if let Some(text) = text {
            ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let mut button = |ui: &mut egui::Ui, b: Button, to: Way| {
                if ui.add(b.min_size(egui::vec2(0.0, 32.0))).clicked() {
                    way = Some(to);
                }
            };
            let plus = |text: String| Button::new((crate::ui::icons::atom(Icon::Plus, 15.0), text));
            if total == 0 {
                button(ui, plus(t!("pages-empty-find", tab = key(tab))), Way::Catalog);
            } else if typed.is_empty() {
                button(ui, Button::new(t!("pages-empty-show-all")), Way::All);
            } else {
                if filter.is_some() && in_all > 0 {
                    button(ui, green_button(Icon::Search, 15.0, t!("pages-empty-all", tab = key(tab), n = in_all)), Way::All);
                }
                button(ui, Button::new(t!("pages-empty-clear")), Way::Clear);
                button(ui, plus(t!("pages-empty-catalog", query = typed)), Way::Catalog);
            }
        });
    });
    way
}

/// "Select all" and actions for the ticked rows. The ticks stay until a change goes (`untick`): «Отмена» in its
/// question keeps them, so more can be ticked and asked again. What cannot be done with those ticked has no button.
/// `update`: the button to update them is here; not where the card over the list has it.
pub fn bulk_bar(ui: &mut egui::Ui, r: &Report, visible: &[usize], fixes: &mut Vec<Fix>, checked: &mut HashSet<PathBuf>, update: bool) {
    let picked: Vec<&Item> = visible.iter().map(|&i| &r.items[i]).filter(|it| checked.contains(&it.path)).collect();
    let (mut all, mut flip, mut clear) = (!visible.is_empty() && picked.len() == visible.len(), false, false);
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(10.0).inner_margin(egui::Margin::symmetric(16, 6)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // As high as it was at its highest in a window this wide: the list under it does not move as rows are ticked.
        let key = ui.scope_id().with(("bulk-tall", ui.available_width() as i32));
        let tall = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
        let button = ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y;
        ui.set_min_height(tall.max(button));
        // Wraps in a narrow window: a line wider than the window would widen the whole list past its edge.
        let row = ui.horizontal_wrapped(|ui| {
            flip = tick(ui, &mut all, t!("common-bulk-all")).changed();
            if picked.is_empty() {
                ui.add(egui::Label::new(RichText::new(t!("pages-bulk-hint")).weak()).wrap());
                return;
            }
            ui.label(RichText::new(t!("common-bulk-picked", n = picked.len())).strong());
            let toggle = |on: bool| -> Vec<Fix> {
                picked.iter().filter(|it| it.enabled != on && it.kind != Kind::Datapack).map(|it| Fix::Toggle { kind: it.kind, path: it.path.clone(), on }).collect()
            };
            let (switch_on, switch_off) = (toggle(true), toggle(false));
            let ups: Vec<Fix> = picked.iter().filter(|it| update && !r.held(it)).filter_map(|it| update_fix(it)).collect();
            let many_shaders = switch_on.len() > 1 && picked[0].kind == Kind::Shader;
            if many_shaders {
                ui.add_enabled(false, Button::new(t!("pages-switch-on"))).on_disabled_hover_text(t!("pages-one-shader"));
            } else if !switch_on.is_empty() && ui.button(t!("pages-switch-on")).clicked() {
                fixes.extend(switch_on);
            }
            if !switch_off.is_empty() && ui.button(t!("pages-switch-off")).clicked() {
                fixes.extend(switch_off);
            }
            if !ups.is_empty() && ui.button(t!("pages-bulk-update", n = ups.len())).clicked() {
                fixes.extend(ups);
            }
            if ui.button(t!("pages-remove")).tip(t!("pages-remove-tip", n = picked.len())).clicked() {
                fixes.extend(picked.iter().map(|it| Fix::Backup(it.path.clone())));
            }
            // At the right edge while the row has the room for it.
            let words = t!("common-bulk-clear");
            let wide = ui.painter().layout_no_wrap(words.clone(), egui::TextStyle::Button.resolve(ui.style()), egui::Color32::WHITE).size().x + 4.0;
            ui.add_space((ui.available_size_before_wrap().x - wide - ui.spacing().item_spacing.x).max(0.0));
            clear = link_button(ui, words).clicked();
        });
        ui.data_mut(|d| d.insert_temp(key, row.response.rect.height().max(tall)));
    });
    if flip || clear {
        for &i in visible {
            if flip && all {
                checked.insert(r.items[i].path.clone());
            } else {
                checked.remove(&r.items[i].path);
            }
        }
    }
}

/// The rows a change that goes touches lose their ticks: their files are renamed (switched off, updated) or moved
/// aside. The rest keep theirs.
pub fn untick(checked: &mut HashSet<PathBuf>, fixes: &[Fix]) {
    for f in fixes {
        match f {
            Fix::Toggle { path, .. } | Fix::Update { old: path, .. } | Fix::Backup(path) | Fix::Disable(path) => { checked.remove(path); }
            Fix::Enable(req) => { checked.remove(&req.path); }
            Fix::Rollback(req) => { checked.remove(&req.old); }
            _ => {}
        }
    }
}

/// The series of file `i`, if at least two installed files of its kind share it (found by `scan::relations`).
pub fn series(r: &Report, i: usize) -> Option<&str> {
    r.series.get(i)?.as_deref()
}

/// Item indices split into named groups; a single unnamed group is a plain list.
/// Groups of one go together at the end ("other authors", "on their own").
fn groups(r: &Report, ids: &[usize], view: View) -> Vec<(String, Vec<usize>)> {
    if view == View::List {
        return vec![(String::new(), ids.to_vec())];
    }
    let has_children: HashSet<usize> = r.parent.iter().flatten().copied().collect();
    let mut map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for &i in ids {
        let it = &r.items[i];
        let keys: Vec<String> = match view {
            View::Authors => it
                .project
                .as_ref()
                .map(|p| p.author.clone())
                .filter(|a| !a.is_empty())
                .or_else(|| it.local.authors.first().cloned())
                .into_iter()
                .collect(),
            // Modrinth tags are not ranked, so a mod is listed under each of its categories.
            View::Categories => it.project.iter().flat_map(|p| &p.categories).filter(|c| *c != "library").map(|c| category_ru(c).to_string()).collect(),
            View::Worlds => vec![t!("pages-group-world", name = &it.world)],
            _ => {
                let root = scan::root(r, i);
                match series(r, i) {
                    Some(s) => vec![t!("pages-group-series", name = s)],
                    None if root != i || has_children.contains(&i) => vec![t!("pages-group-addons", name = r.items[root].name())],
                    None => vec![],
                }
            }
        };
        if keys.is_empty() {
            map.entry(String::new()).or_default().push(i);
        }
        for k in keys {
            map.entry(k).or_default().push(i);
        }
    }
    let mut rest = map.remove("").unwrap_or_default();
    let mut out: Vec<(String, Vec<usize>)> = Vec::new();
    for (k, v) in map {
        if v.len() > 1 || matches!(view, View::Categories | View::Worlds) {
            out.push((k, v));
        } else {
            rest.extend(v);
        }
    }
    out.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then_with(|| a.0.cmp(&b.0)));
    if view == View::Series {
        for (_, v) in &mut out {
            v.sort_by_key(|&i| r.parent.get(i).copied().flatten().is_some()); // the main mod first
        }
    }
    let order: HashMap<usize, usize> = ids.iter().enumerate().map(|(n, &i)| (i, n)).collect();
    rest.sort_by_key(|i| order.get(i).copied().unwrap_or(0)); // keep the chosen sort order
    if !rest.is_empty() {
        let other = match view {
            View::Authors => t!("pages-group-other-authors"),
            View::Categories => t!("pages-group-no-category"),
            _ => t!("pages-group-alone"),
        };
        out.push((other, rest));
    }
    out
}

/// What a list keeps between frames: how tall a row is (all of them are: the picture is taller than the words), and
/// the row with the keyboard's focus, counted through all the groups.
#[derive(Clone, Copy, Default)]
struct Kept {
    tall: f32,
    held: Option<(usize, egui::Id, egui::Id)>, // position, stable row, focused control
}

fn grouping(tab: Tab, view: View) -> View {
    match tab {
        Tab::Mods => view,
        Tab::Datapacks => View::Worlds,
        _ => View::List,
    }
}

/// The bulk bar is outside the scroll area. Read the same folding state as its headers, keeping an item
/// shown under several categories if any one of them is open.
pub fn unfolded(ctx: &egui::Context, r: &Report, ids: &[usize], tab: Tab, view: View) -> Vec<usize> {
    let view = grouping(tab, view);
    if view == View::List { return ids.to_vec(); }
    let Some(scope) = ctx.data(|d| d.get_temp::<egui::Id>(egui::Id::unique(("list-scope", tab as u8)))) else {
        return ids.to_vec();
    };
    let mut visible = HashSet::new();
    for (title, members) in groups(r, ids, view) {
        let id = scope.with(format!("group-{}-{title}", view as u8));
        if title.is_empty() || egui::collapsing_header::CollapsingState::load_with_default_open(ctx, id, true).is_open() {
            visible.extend(members);
        }
    }
    ids.iter().copied().filter(|i| visible.contains(i)).collect()
}

/// The list itself, the words searched for (`lit`) lit in the names. Returns the row the user clicked, to open its page.
/// `rows`: the rows with a fix in the queue, by file: their state shows in place of their buttons.
///
/// Only the rows in sight, a couple beyond them and the ones about the focus are drawn (`row`); the rest are places of
/// the same height (`far_row`), so 500 mods cost about as much as 20. While a screen reader listens, all are drawn: it
/// goes through the whole list, not only through what Tab reaches.
#[allow(clippy::too_many_arguments)] // `App`'s fields one by one: a method would borrow the report and the ticks at once
pub fn list(ui: &mut egui::Ui, r: &Report, ids: &[usize], tab: Tab, view: View, lit: &[String], rows: &HashMap<PathBuf, Row>, fixes: &mut Vec<Fix>, checked: &mut HashSet<PathBuf>) -> Option<usize> {
    let view = grouping(tab, view);
    if view != View::List {
        let scope = ui.scope_id();
        ui.data_mut(|d| d.insert_temp(egui::Id::unique(("list-scope", tab as u8)), scope));
    }
    let mut opened = None;
    let key = ui.make_persistent_id(("list", tab as u32));
    let Kept { mut tall, held } = ui.data(|d| d.get_temp::<Kept>(key)).unwrap_or_default();
    let (mut holds, heard) = (None, reader(ui));
    let groups = groups(r, ids, view);
    let count: usize = groups.iter().map(|g| g.1.len()).sum();
    let mut from = 0;
    for (title, members) in groups {
        let mut rows = |ui: &mut egui::Ui| {
            for (n, &i) in (from..).zip(&members) {
                let place = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), tall));
                // The last one too: Shift+Tab from what follows the list comes to its switch.
                // A file may occur in several categories. Sorting, filtering or a
                // rescan must not lend its focused switch to the next file.
                let id = key.with((&title, &r.items[i].path));
                let near = ui.clip_rect().expand(2.0 * tall).intersects(place)
                    || held.is_some_and(|(h, row, _)| h.abs_diff(n) <= 1 || row == id);
                let resp = if tall == 0.0 || heard || near || n + 1 == count {
                    let addon = view == View::Series && r.parent.get(i).copied().flatten().is_some();
                    let resp = row(ui, id, r, i, addon, tab == Tab::Libraries, lit, rows, fixes, checked);
                    if n == 0 && tab == Tab::Mods && !ui.is_enabled() && ui.clip_rect().contains_rect(resp.rect) {
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("tour-mod"),resp.rect));
                    }
                    tall = resp.rect.height();
                    resp
                } else {
                    far_row(ui, id, &r.items[i], place)
                };
                if resp.clicked() || resp.changed() {
                    opened = Some(i);
                }
                // The row the focus is in stays whole when it is scrolled away, and Tab brings it into sight. (A
                // button above the list may lie where a row scrolled away would: its own clip tells it apart.)
                if let Some(f) = ui.memory(|m| m.focused()).and_then(|f| ui.ctx().read_response(f))
                    && f.layer_id == ui.layer_id()
                    // read_response may still be returning last frame's rectangle.
                    && !held.is_some_and(|(_, row, old)| old == f.id && row != id)
                    && resp.rect.contains(f.rect.center())
                    && (!f.interact_rect.is_positive() || ui.clip_rect().expand(1.0).contains_rect(f.interact_rect))
                {
                    holds = Some((n, id, f.id));
                    if (f.gained_focus() || held.is_some_and(|(h, row, _)| row == id && h != n)) && keyboard_used(ui.ctx()) && !ui.clip_rect().contains_rect(resp.rect) {
                        ui.scroll_to_rect(resp.rect, None);
                    }
                }
            }
        };
        if title.is_empty() {
            rows(ui);
        } else {
            egui::CollapsingHeader::new(RichText::new(format!("{title}  ·  {}", members.len())).strong())
                .id_salt(format!("group-{}-{title}", view as u8))
                .default_open(true)
                .show(ui, |ui| rows(ui));
        }
        from += members.len();
    }
    if holds.is_none() && let Some((_, _, old)) = held
        && ui.memory(|m| m.has_focus(old) && m.top_modal_layer().is_none())
    {
        let search = egui::Id::unique("search");
        ui.memory_mut(|m| m.request_focus(search));
        if let Some(r) = ui.ctx().read_response(search) { r.scroll_to_me(None); }
    }
    ui.data_mut(|d| d.insert_temp(key, Kept { tall, held: holds }));
    opened
}

/// The place of a row out of sight: what keeps the list's height, Tab's stop and Enter on it (it is drawn whole once
/// Tab is there), and its picture on the way, so it is there when the row is scrolled to (and in Ctrl+K, which loads
/// none itself).
fn far_row(ui: &mut egui::Ui, id: egui::Id, it: &Item, place: egui::Rect) -> egui::Response {
    if !icon_of(it).is_empty() {
        crate::ui::images::icon(ui.ctx(), icon_of(it));
    }
    ui.advance_cursor_after_rect(place);
    ui.add_space(3.0);
    ui.interact(place, id, egui::Sense::click())
}

/// The updates about to run: once a row shows the new file, its version rolls from the old one to the new (`version`).
pub fn note_updates(ctx: &egui::Context, items: &[Item], fixes: &[Fix]) {
    let now = ctx.input(|i| i.time);
    for f in fixes {
        if let Fix::Update { old, new, .. } = f
            && let (Some(it), Some(dir)) = (items.iter().find(|it| &it.path == old), old.parent())
        {
            ctx.data_mut(|d| d.insert_temp(rolled(&dir.join(&new.file)), (version_of(it).to_string(), now, false)));
        }
    }
}

/// Where an update of the file at `path` is noted: the old version, when, and whether its roll has begun.
fn rolled(path: &std::path::Path) -> egui::Id {
    egui::Id::unique(("version-rolled", path))
}

/// The version on the right of a row. Playful: one just updated rolls from the old version to the new, the first time
/// the row shows it (within a minute of the update); a reader is given the new one at once.
fn version(ui: &mut egui::Ui, it: &Item, color: egui::Color32) {
    let (ctx, key) = (ui.ctx().clone(), rolled(&it.path));
    let mut rolling = None;
    if let Some((old, noted, begun)) = ctx.data(|d| d.get_temp::<(String, f64, bool)>(key)) {
        // A file that keeps its name shows the old version until the update is done: the roll waits for the new one.
        let fresh = ctx.input(|i| i.time) - noted < 60.0;
        if !begun && fresh && version_of(it) != old {
            kick(&ctx, key);
            ctx.data_mut(|d| d.insert_temp(key, (old.clone(), noted, true)));
        }
        match kicked(&ctx, key, play(POP)) {
            Some(k) => rolling = Some((old, k)),
            None if begun || !fresh => ctx.data_mut(|d| d.remove::<(String, f64, bool)>(key)),
            None => {}
        }
    }
    let words = RichText::new(version_of(it)).color(if rolling.is_some() { egui::Color32::TRANSPARENT } else { color });
    let label = ui.add(egui::Label::new(words).truncate().selectable(false));
    if let Some((old, k)) = rolling {
        // A little room to the left: the old version may be longer than the new.
        let place = label.rect.with_min_x(label.rect.left() - 40.0);
        roll(ui.painter(), place, egui::Align2::RIGHT_CENTER, &old, version_of(it), k, &egui::TextStyle::Body.resolve(ui.style()), color);
    }
}

/// The least a row keeps for its tick box, picture and name: some ten letters of it.
const NAME_ROOM: f32 = 230.0;

/// One file: tick box, picture, name and a line about it; on the right its state and version.
/// Returns the row's own response, clicked when the row (not one of its buttons) was.
#[allow(clippy::too_many_arguments)]
fn row(ui: &mut egui::Ui, id: egui::Id, r: &Report, i: usize, addon: bool, library: bool, lit: &[String], rows: &HashMap<PathBuf, Row>, fixes: &mut Vec<Fix>, checked: &mut HashSet<PathBuf>) -> egui::Response {
    let it = &r.items[i];
    let weak = ui.visuals().weak_text_color();
    let spare = r.copy_of.get(i).copied().flatten();
    // A file the game would not load says so under its name, as the first page does.
    let broken = it.kind == Kind::Mod && it.local.loaders.is_empty() && !r.profile.untold(&it.local);
    let issue = r.problems(i).next();
    let mut review = false;
    let sub = if let Some(problem) = issue {
        super::replacement::reason(problem, it, r)
    } else if it.local.busy {
        t!("scan-unread-short")
    } else if let Some(n) = spare {
        t!("pages-row-spare", version = version_of(&r.items[n]))
    } else if broken && it.local.problem.is_empty() {
        t!("pages-row-not-mod")
    } else if broken {
        t!("pages-row-not-mod-why", why = &it.local.problem)
    } else if library {
        let users: Vec<&str> = r.needed_by.get(i).into_iter().flatten().map(|&j| r.items[j].name()).collect();
        if !users.is_empty() {
            t!("pages-row-needed", names = short_list(&users, 8))
        } else if r.busy_mod().is_some() || r.ambiguous_loader() {
            about(it)
        } else {
            t!("pages-row-unused")
        }
    } else {
        about(it)
    };
    let margin = egui::Margin { left: if addon { 36 } else { 10 }, right: 12, top: 6, bottom: 6 };
    let resp = ui
        .scope_builder(egui::UiBuilder::new().scope_id(id).sense(egui::Sense::click()), |ui| {
            let hovered = ui.response().hovered();
            let picked = checked.contains(&it.path);
            let fill = match issue {
                _ if picked => chosen_fill(ui.visuals()).gamma_multiply(if hovered { 0.9 } else { 0.55 }),
                _ if hovered => ui.visuals().widgets.hovered.weak_bg_fill,
                Some(p) => level_color(p.level).gamma_multiply(0.09),
                None => ui.visuals().faint_bg_color,
            };
            let frame = egui::Frame::new().fill(fill).corner_radius(10.0).inner_margin(margin).show(ui, |ui| {
                ui.set_width(ui.available_width());
                // The right side keeps the room it took the pass before. In a narrow window it left the name a letter
                // or two. So the version is cut short there, and the grey «не с Modrinth» goes when the name would
                // have less than `NAME_ROOM` (the filter of that name and the mod's page say it).
                let (whole, gap) = (ui.available_width(), ui.spacing().item_spacing.x);
                let gone = r.gone.iter().any(|g| g.path == it.path);
                let off = !it.enabled && it.kind == Kind::Datapack;
                let unknown = (issue.is_none() && !gone && !off && !it.local.busy && it.current.is_none() && it.kind != Kind::Datapack).then(|| t!("pages-pill-unknown"));
                let pill_width = unknown.as_ref().map_or(0.0, |w| ui.painter().layout_no_wrap(w.clone(), egui::FontId::proportional(12.5), weak).size().x + 14.0 + gap);
                // As wide as the right side was without that pill.
                let key = id.with("right");
                let was = ui.data(|d| d.get_temp::<f32>(key));
                let unknown = unknown.filter(|_| was.is_some_and(|w| whole - w - gap - pill_width >= NAME_ROOM));
                let pill_width = if unknown.is_some() { pill_width } else { 0.0 };
                // Every row is as tall as another: the tick and the buttons stand in the middle of the name and its line.
                let high = egui::Id::unique("list-row-high");
                let tall = ui.data(|d| d.get_temp::<f32>(high)).unwrap_or(38.0);
                let mut named = 0.0f32;
                let width = sides_of(
                    ui,
                    was.unwrap_or(0.0) + pill_width,
                    tall,
                    |ui| {
                        let mut on = checked.contains(&it.path);
                        let ticked = ui.add_enabled_ui(!rows.contains_key(&it.path), |ui| tick(ui, &mut on, "")).inner;
                        name_for_reader(&ticked, || it.name().to_string());
                        if ticked.changed() {
                            if on {
                                checked.insert(it.path.clone());
                            } else {
                                checked.remove(&it.path);
                            }
                        }
                        icon(ui, icon_of(it), it.name(), 38.0);
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            let color = if it.enabled { ui.visuals().strong_text_color() } else { weak };
                            let name: egui::WidgetText = if lit.is_empty() {
                                RichText::new(it.name()).size(16.0).color(color).into()
                            } else {
                                find_box::lit(it.name(), lit, egui::FontId::proportional(16.0), color, find_box::mark(), ui.available_width()).into()
                            };
                            ui.add(egui::Label::new(name).truncate().selectable(false));
                            let color = match issue {
                                Some(p) => *level_color(p.level),
                                None if spare.is_some() || broken => *ORANGE,
                                None => weak,
                            };
                            ui.add(egui::Label::new(RichText::new(&sub).small().color(color)).truncate().selectable(false));
                            named = ui.min_rect().height();
                        });
                    },
                    |ui| {
                        // A fix of this file in the queue: its state stands in for the buttons.
                        let queued = rows.get(&it.path).copied();
                        let pale = ui.visuals().widgets.inactive.weak_bg_fill;
                        if gone {
                            pill(ui, &t!("pages-pill-gone"), ORANGE.gamma_multiply(0.25), ORANGE);
                        } else if off {
                            pill(ui, &t!("pages-pill-off"), pale, weak);
                        } else if let Some(words) = &unknown {
                            pill(ui, words, pale, weak);
                        }
                        if spare.is_some() && queued.is_none() {
                            let b = ui.add(Button::new(t!("pages-remove")));
                            name_for_reader(&b, || t!("pages-row-button", button = t!("pages-remove"), name = it.name()));
                            if b.tip(t!("pages-row-remove-tip")).clicked() {
                                fixes.push(Fix::Backup(it.path.clone()));
                            }
                        }
                        crate::game::care::pin_mark(ui, r, it);
                        if let Some(state) = queued {
                            crate::screens::queue::row_state(ui, state);
                        } else if let Some(issue) = issue {
                            let label = t!("pages-review");
                            let b = if whole < 550.0 {
                                ui.button(crate::ui::icons::atom(Icon::Alert, 16.0))
                            } else {
                                ui.button((crate::ui::icons::atom(Icon::Alert, 15.0), label.as_str()))
                            };
                            name_for_reader(&b, || t!("pages-row-button", button = &label, name = it.name()));
                            review = b.tip(issue.text.as_str()).clicked();
                        } else if let (Some(fix), Some(u), true) = (update_fix(it), &it.update, r.held(it)) {
                            // It does not go in as things are: no button that would do nothing, but it says why.
                            let words = t!("pages-held");
                            let b = if whole < 700.0 { crate::ui::bare_icon(ui, Icon::Up) } else { ui.add(Button::new(RichText::new(words.as_str()).color(weak)).frame(false)) };
                            name_for_reader(&b, || t!("pages-row-button", button = words.as_str(), name = it.name()));
                            if b.tip(t!("pages-held.tip", version = &u.version)).clicked() {
                                fixes.push(fix);
                            }
                        } else if let (Some(fix), Some(u)) = (update_fix(it), &it.update) {
                            let words = t!("pages-update", tag = tag(&u.channel));
                            let b = soft_button(ui, true, Some(Icon::Up), &words, BLUE);
                            name_for_reader(&b, || t!("pages-row-button", button = words.as_str(), name = it.name()));
                            if b.tip(t!("pages-new-version-tip", version = &u.version)).clicked() {
                                fixes.push(fix);
                            }
                        }
                        let most = (whole * 0.2).max(70.0);
                        ui.allocate_ui_with_layout(egui::vec2(most, ui.available_height()), egui::Layout::left_to_right(egui::Align::Center), |ui| version(ui, it, weak));
                        if crate::screens::settings::has(r, i) {
                            let tip = if it.kind == Kind::Shader { t!("pages-settings-shader-tip") } else { t!("pages-settings-mod-tip") };
                            let b = crate::ui::bare_icon(ui, Icon::Sliders);
                            name_for_reader(&b, || t!("pages-row-button", button = t!("page-settings"), name = it.name()));
                            if b.tip(tip).clicked() {
                                crate::screens::settings::ask(ui, it.path.clone());
                            }
                        }
                        // On or off right in the row (datapacks are switched in the game itself).
                        if it.kind != Kind::Datapack {
                            ui.add_space(4.0);
                            let tip = if it.enabled { t!("pages-switch-off.tip") } else { t!("pages-switch-on.tip") };
                            if switch(ui, it.enabled, queued.is_none(), it.name()).tip(tip).clicked() {
                                fixes.push(Fix::Toggle { kind: it.kind, path: it.path.clone(), on: !it.enabled });
                            }
                        }
                    },
                );
                let width = width - pill_width;
                if (tall - named.max(38.0)).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(high, named.max(38.0)));
                    ui.ctx().request_discard("the height of a list's row");
                }
                if was.is_none_or(|w| (w - width).abs() > 0.5) {
                    ui.data_mut(|d| d.insert_temp(key, width));
                    ui.ctx().request_discard("the right side of a list's row");
                }
            });
            if let Some(p) = issue {
                let rect = frame.response.rect.shrink2(egui::vec2(0.0, 6.0));
                ui.painter().line_segment([rect.left_top(), rect.left_bottom()], egui::Stroke::new(3.0, *level_color(p.level)));
            } else if picked {
                let rect = frame.response.rect.shrink2(egui::vec2(0.0, 6.0));
                ui.painter().line_segment([rect.left_top(), rect.left_bottom()], egui::Stroke::new(3.0, *ACCENT_TEXT));
            }
        })
        .response;
    let mut resp = resp;
    if review { resp.mark_changed(); }
    // For a reader the row is a button that opens the mod's page: its name, version and whether it is off; the grey
    // line under the name is said after it.
    let on = if it.enabled || it.kind == Kind::Datapack { "yes" } else { "no" };
    let known = if version_of(it).is_empty() { "no" } else { "yes" };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("pages-row-name", name = it.name(), version = version_of(it), known = known, on = on)));
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(sub.as_str()));
    ui.add_space(3.0);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_are_by_file_and_combine_with_search() {
        let clean = crate::testkit::fabric_mod("a.jar","alpha","1",&[],&[]);
        let needs = crate::testkit::fabric_mod("b.jar","beta","1",&[("absent","*"),("minecraft",">=27")],&[]);
        let other = crate::testkit::fabric_mod("c.jar","gamma","1",&[],&[("beta","*")]);
        let mut r = Report { profile:crate::testkit::fabric_game(),items:vec![clean,needs,other],..Default::default() };
        r.issues = crate::game::checks::check(&r,&Default::default()).0;
        let rows = |show, q| visible_items(&r,Tab::Mods,&query(&r,Tab::Mods,q).0,show,Sort::Problems);
        assert_eq!(rows(Show::Problems, ""), [1,2]);
        assert_eq!(rows(Show::All, ""), [1,2,0]);
        assert_eq!(rows(Show::Problems, "beta"), [1]);
        assert!(rows(Show::Problems, "alpha").is_empty());
        assert!(rows(Show::Updates, "").is_empty());
    }

    /// A row's problem is in its level's colour, as on the first page: «стоит исправить» orange, an error red. The
    /// warning was red in the list and orange on the first page.
    #[test]
    fn a_rows_problem_has_its_levels_colour() {
        use crate::game::model::{Cause, Issue, Level};
        crate::i18n::set("ru");
        let stripes = |level: Level| {
            let root = crate::testkit::game_folder("list-level-colour");
            let ctx = egui::Context::default();
            let mut app = crate::App::before_check(&ctx, root.clone());
            let it = crate::testkit::item("mods/a.jar", crate::testkit::fabric("a", "1"));
            let issue = Issue { level, text: "Лишняя копия".into(), fix: None, link: None, site: None, off: false, cause: Some(Cause::File(0)) };
            app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![it], issues: vec![issue], copy_of: vec![None], online: Some(String::new()), ..Default::default() });
            (app.tab, app.lists.tab) = (crate::Tab::Mods, crate::Tab::Mods);
            let mut frame = eframe::Frame::_new_kittest();
            let mut found = Vec::new();
            for k in 0..6 {
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0));
                let mut out = ctx.run_ui(egui::RawInput { time: Some(k as f64 * 0.1), screen_rect: Some(screen), ..Default::default() }, |ui| eframe::App::ui(&mut app, ui, &mut frame));
                out.textures_delta.clear();
                fn walk(s: &egui::Shape, out: &mut Vec<egui::Color32>) {
                    match s {
                        egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                        egui::Shape::LineSegment { stroke, .. } if stroke.width == 3.0 => out.push(stroke.color),
                        _ => {}
                    }
                }
                found.clear();
                out.shapes.iter().for_each(|c| walk(&c.shape, &mut found));
            }
            let _ = std::fs::remove_dir_all(root);
            found
        };
        let warn = stripes(Level::Warn);
        assert!(warn.contains(&*ORANGE) && !warn.contains(&*RED), "{warn:?}");
        assert!(stripes(Level::Error).contains(&*RED));
    }

    /// The search box finds as Ctrl+K does: by the name or the file, with a slip, in the other keyboard layout.
    #[test]
    fn the_search_box_forgives() {
        crate::i18n::set("ru");
        let items = vec![crate::testkit::item("mods/sodium-0.6.jar", crate::testkit::fabric("sodium", "0.6")), crate::testkit::item("mods/iris-1.9.jar", crate::testkit::fabric("iris", "1.9"))];
        let r = Report { items, ..Default::default() };
        let found = |q: &str| visible_items(&r, Tab::Mods, &query(&r, Tab::Mods, q).0, Show::All, Sort::Name);
        assert_eq!(found(""), [0, 1]);
        assert_eq!(found("sodum"), [0]);
        assert_eq!(found("iris-1"), [1]);
        assert_eq!(found("ыщвшгь"), [0], "typed with the Russian layout on");
        assert!(found("od").is_empty(), "two letters find the beginning of a word only");
    }

    /// The words lit in the names are the ones looked for: as meant when typed in the other layout. The keyboard
    /// layout is chosen for the whole page (a helper found that way counts), and the filter does not change it: so
    /// «Искать во всех» can count what the filter hides.
    #[test]
    fn words_looked_for_and_counted() {
        crate::i18n::set("ru");
        let mut sodium = file("Sodium");
        sodium.update = Some(Remote::default());
        let (mut api, mut iris) = (file("Fabric API"), file("Iris"));
        api.library = true;
        iris.update = Some(Remote::default());
        let r = Report { items: vec![api, iris, sodium], ..Default::default() };
        let (q, other) = query(&r, Tab::Mods, "Sod");
        assert_eq!((q.words(), other), (vec!["sod".to_string()], false));
        let (q, other) = query(&r, Tab::Mods, "ыщв");
        assert_eq!((q.words(), other), (vec!["sod".to_string()], true));
        assert_eq!(query(&r, Tab::Mods, "фзш").0.words(), ["api"], "found among the helpers");
        assert_eq!(query(&r, Tab::Packs, "ыщв").0.words(), ["ыщв"], "nothing in the packs either way: as typed");
        assert!(query(&r, Tab::Mods, "").0.is_empty());
        // "fabric" among the mods with updates: none; among all, the helper.
        let (q, _) = query(&r, Tab::Mods, "fabric");
        let rows = |tab, show| visible_items(&r, tab, &q, show, Sort::Name);
        assert!(rows(Tab::Mods, Show::Updates).is_empty() && rows(Tab::Libraries, Show::Updates).is_empty());
        assert_eq!((rows(Tab::Mods, Show::All), rows(Tab::Libraries, Show::All)), (vec![], vec![0]));
    }
    use crate::game::model::{Local, Project, Remote};

    fn file(name: &str) -> Item {
        let id = name.to_lowercase().replace(' ', "_");
        crate::testkit::item(&format!("{id}.jar"), Local { name: name.into(), ..crate::testkit::fabric(&id, "1.0") })
    }

    #[test]
    fn bulk_actions_only_see_this_list() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut r = Report { items: vec![file("Mod"), file("One"), file("Two")], ..Default::default() };
        for it in &mut r.items[1..] {
            it.kind = Kind::Shader;
            it.enabled = false;
        }
        let mut checked = r.items.iter().map(|i| i.path.clone()).collect();
        let mut out = ctx.run_ui(Default::default(), |ui| bulk_bar(ui, &r, &[1, 2], &mut Vec::new(), &mut checked, true));
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.unwrap();
        assert!(crate::testkit::node(&tree, &t!("common-bulk-picked", n = 2)).is_some());
        assert!(crate::testkit::node(&tree, &t!("pages-switch-on")).unwrap().is_disabled());
        assert!(crate::testkit::node(&tree, &t!("pages-switch-off")).is_none(), "both are off already");
    }

    /// Rows by page, by the words typed (in the name or the file's name), by state, and in the order chosen.
    #[test]
    fn rows_shown() {
        let mut lib = file("Cloth Config");
        lib.library = true;
        let mut off = file("Zoomify");
        off.enabled = false;
        off.update = Some(Remote::default());
        let mut up = file("Sodium");
        (up.current, up.update) = (Some(Remote::default()), Some(Remote::default()));
        (up.local.size, up.local.mtime) = (900, 1);
        let mut pack = file("Fresh Animations");
        pack.kind = Kind::Pack;
        let mut iris = file("Iris");
        iris.current = Some(Remote::default());
        (iris.local.size, iris.local.mtime) = (300, 5);
        let r = Report { items: vec![lib, off, up, pack, iris], ..Default::default() };
        let rows = |tab, filter, show, sort| visible_items(&r, tab, &query(&r, tab, filter).0, show, sort);
        assert_eq!(rows(Tab::Mods, "", Show::All, Sort::Name), vec![1, 2, 4]);
        assert_eq!(rows(Tab::Libraries, "", Show::All, Sort::Name), vec![0]);
        assert_eq!(rows(Tab::Packs, "", Show::All, Sort::Name), vec![3]);
        assert_eq!(rows(Tab::Mods, "SOD", Show::All, Sort::Name), vec![2]);
        assert_eq!(rows(Tab::Mods, "zoomify.jar", Show::All, Sort::Name), vec![1]);
        assert_eq!(rows(Tab::Mods, "", Show::Updates, Sort::Name), vec![2]);
        assert_eq!(rows(Tab::Mods, "", Show::Off, Sort::Name), vec![1]);
        assert_eq!(rows(Tab::Mods, "", Show::Unknown, Sort::Name), vec![1]);
        assert_eq!(rows(Tab::Mods, "", Show::All, Sort::Newest), vec![4, 2, 1]);
        assert_eq!(rows(Tab::Mods, "", Show::All, Sort::Biggest), vec![2, 4, 1]);
    }

    /// A series needs two of its mods of one kind.
    #[test]
    fn series_of_two_or_more() {
        let mut other_kind = file("Macaw's Paintings");
        other_kind.kind = Kind::Pack;
        let mut r = Report { items: vec![file("Macaw's Bridges"), file("Macaw's Doors"), file("Paladins (RPG Series)"), other_kind], ..Default::default() };
        scan::relations(&mut r);
        assert_eq!(series(&r, 0), Some("Macaw's"));
        assert_eq!(series(&r, 1), Some("Macaw's"));
        assert_eq!(series(&r, 2), None, "the only one of its series");
        assert_eq!(series(&r, 3), None, "a pack is not in a series of mods");
    }

    /// Series and add-ons get a group each, the main mod first; groups of one go to "on their own", in the order
    /// chosen. By authors, the ones with one mod go together too.
    #[test]
    fn groups_of_rows() {
        crate::i18n::set("ru");
        let by = |name: &str, author: &str| {
            let mut it = file(name);
            it.project = Some(Project { author: author.into(), ..Default::default() });
            it
        };
        let mut addon = by("Create Addon", "x");
        addon.local.depends = vec![crate::game::model::Dep { id: "create".into(), any: vec!["*".into()] }];
        let items = vec![by("Macaw's Bridges", "Sketch"), by("Create", "simibubi"), by("Sodium", "jellysquid"), by("Macaw's Doors", "Sketch"), addon];
        let mut r = Report { items, ..Default::default() };
        scan::relations(&mut r);
        assert_eq!(r.parent[4], Some(1));
        let ids = [4, 0, 1, 2, 3];
        assert_eq!(groups(&r, &ids, View::List), vec![(String::new(), ids.to_vec())]);
        let g = groups(&r, &ids, View::Series);
        assert_eq!(g[0], (t!("pages-group-addons", name = "Create"), vec![1, 4]), "{g:?}");
        assert_eq!(g[1], (t!("pages-group-series", name = "Macaw's"), vec![0, 3]), "{g:?}");
        assert_eq!(g[2], (t!("pages-group-alone"), vec![2]), "{g:?}");
        assert_eq!(g.len(), 3);
        let ctx = egui::Context::default();
        let scope = egui::Id::unique("sample-list");
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(("list-scope", Tab::Mods as u8)), scope));
        let header = scope.with(format!("group-{}-Sketch", View::Authors as u8));
        let mut folded = egui::collapsing_header::CollapsingState::load_with_default_open(&ctx, header, true);
        folded.set_open(false);
        folded.store(&ctx);
        assert_eq!(unfolded(&ctx, &r, &ids, Tab::Mods, View::Authors), [4, 1, 2]);
        let g = groups(&r, &ids, View::Authors);
        assert_eq!(g, vec![("Sketch".to_string(), vec![0, 3]), (t!("pages-group-other-authors"), vec![4, 1, 2])]);
    }

    /// In a narrow window a row with a long version, an update and no page on Modrinth still shows its mod's name:
    /// the right side, laid out first, left it two letters («So…» in German at 900 points).
    #[test]
    fn a_narrow_row_keeps_the_name() {
        use eframe::egui::accesskit::Role;
        crate::i18n::set("ru");
        let mut it = crate::testkit::item("mods/sodium.jar", crate::testkit::fabric("sodium", "mc26.3-0.6.13-fabric+build.1234567"));
        it.local.name = "Sodium Extra Plus".into();
        it.update = Some(Remote { project: "sodium".into(), version: "0.7".into(), channel: "release".into(), ..Default::default() });
        let r = Report { items: vec![it], copy_of: vec![None], ..Default::default() };
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut checked = HashSet::new();
        let mut name = None;
        for time in 1..4 {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 400.0));
            let input = egui::RawInput { time: Some(time as f64), screen_rect: Some(screen), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| _ = row(ui, egui::Id::unique("row"), &r, 0, false, false, &[], &HashMap::new(), &mut Vec::new(), &mut checked));
            out.textures_delta.clear();
            let tree = out.platform_output.accesskit_update.expect("AccessKit is on");
            name = tree.nodes.iter().find(|(_, n)| n.role() == Role::Label && n.value() == Some("Sodium Extra Plus")).and_then(|(_, n)| n.bounds()).map(|b| b.x1 - b.x0);
        }
        assert!(name.is_some_and(|w| w > 100.0), "the name is {name:?} points wide");
    }

    /// Tab goes through a row as it is read: the row, its tick, «Обновить», the switch; and each is right of the one
    /// before. (The right side was laid out first, from its right end: the switch, «Обновить», then the tick.)
    #[test]
    fn tab_goes_through_a_row_as_it_is_read() {
        use eframe::egui::accesskit::Role;
        crate::i18n::set("ru");
        let mut it = file("Sodium");
        it.current = Some(Remote::default());
        it.update = Some(Remote { project: "sodium".into(), version: "0.7".into(), channel: "release".into(), ..Default::default() });
        let mut other = file("Iris");
        other.current = Some(Remote::default());
        let r = Report { items: vec![it, other], copy_of: vec![None; 2], ..Default::default() };
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut checked = HashSet::new();
        let mut seen = Vec::new();
        for k in 0..9 {
            let tab = egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 400.0));
            let events = if k < 2 { Vec::new() } else { vec![tab] };
            let input = egui::RawInput { time: Some(k as f64), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| _ = list(ui, &r, &[0, 1], Tab::Mods, View::List, &[], &HashMap::new(), &mut Vec::new(), &mut checked));
            out.textures_delta.clear();
            let tree = out.platform_output.accesskit_update.expect("AccessKit is on");
            if let Some((_, n)) = tree.nodes.iter().find(|(id, n)| *id == tree.focus && n.role() != Role::Window) {
                seen.push((n.role(), n.label().unwrap_or_default().to_string(), n.bounds().map_or(0.0, |b| b.x0)));
            }
        }
        let name = |name: &str| t!("pages-row-name", name = name, version = "1.0", known = "yes", on = "yes");
        let update = t!("pages-row-button", button = t!("pages-update", tag = tag("release")), name = "Sodium");
        let want = [(Role::Button, name("Sodium")), (Role::CheckBox, "Sodium".into()), (Role::Button, update), (Role::Switch, "Sodium".into()), (Role::Button, name("Iris")), (Role::CheckBox, "Iris".into()), (Role::Switch, "Iris".into())];
        let said: Vec<(Role, String)> = seen.iter().map(|(role, label, _)| (*role, label.clone())).collect();
        assert_eq!(said, want);
        assert!(seen[..4].is_sorted_by(|a, b| a.2 < b.2), "from left to right: {seen:?}");
    }

    /// A window with a button over a list in a scroll area, drawn a frame at a time.
    struct Page {
        ctx: egui::Context,
        r: Report,
        view: View,
        time: f64,
        offset: f32,
        tall: f32, // of the list
        fixes: Vec<Fix>,
    }

    impl Page {
        fn new(r: Report, view: View, reader: bool) -> Page {
            let ctx = egui::Context::default();
            crate::ui::setup(&ctx);
            if reader {
                ctx.enable_accesskit();
            }
            Page { ctx, r, view, time: 0.0, offset: 0.0, tall: 0.0, fixes: Vec::new() }
        }

        /// One frame (the scroll moves at once): the place of what has the focus, counted from the list's top (the
        /// button above it: -1), and whether it is in sight.
        fn draw(&mut self, events: Vec<egui::Event>) -> Option<((i32, i32), bool)> {
            self.time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 420.0));
            let input = egui::RawInput { time: Some(self.time), screen_rect: Some(screen), events, ..Default::default() };
            let ids: Vec<usize> = (0..self.r.items.len()).collect();
            let ctx = self.ctx.clone();
            let (mut area, mut above) = (egui::Rect::NOTHING, None);
            let mut out = ctx.run_ui(input, |ui| {
                ui.style_mut().scroll_animation = egui::style::ScrollAnimation::none();
                above = Some(ui.button("above").id);
                let s = egui::ScrollArea::vertical().auto_shrink(false).roomy(ui, |ui| list(ui, &self.r, &ids, Tab::Mods, self.view, &[], &HashMap::new(), &mut self.fixes, &mut HashSet::new()));
                (self.offset, self.tall, area) = (s.state.clamped_offset().y, s.content_size.y, s.inner_rect);
            });
            out.textures_delta.clear();
            let f = ctx.memory(|m| m.focused()).and_then(|f| ctx.read_response(f))?;
            if above == Some(f.id) {
                return Some(((-1, -1), true));
            }
            let at = f.rect.min - area.min.to_vec2() + egui::vec2(0.0, self.offset);
            Some(((at.x.round() as i32, at.y.round() as i32), area.expand(1.0).contains_rect(f.rect)))
        }

        fn press(&mut self, modifiers: egui::Modifiers) -> Option<((i32, i32), bool)> {
            let key = egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers };
            self.draw(vec![key]);
            for _ in 0..3 {
                self.draw(Vec::new()); // Shift+Tab takes a frame more, and what it reached is drawn whole in the next
            }
            self.draw(Vec::new())
        }
    }

    /// Mods of every kind a row shows: with an update, off, a spare copy, broken, not from Modrinth, gone from there,
    /// with other letters in its name.
    fn all_kinds(n: usize) -> Report {
        crate::i18n::set("ru");
        let items: Vec<Item> = (0..n)
            .map(|k| {
                let mut it = file(&format!("Mod {k:03}"));
                it.current = (k % 3 > 0).then(Remote::default);
                it.enabled = k % 4 > 0;
                match k % 7 {
                    1 => it.update = Some(Remote { project: "x".into(), version: "2.0".into(), channel: "beta".into(), ..Default::default() }),
                    2 => it.local.name = format!("日本語の名前 {k}"),
                    3 => it.local.loaders.clear(), // broken: not a mod
                    4 => it.local.name = format!("✨ Sparkles ⚡ 🇬🇪 {k}"),
                    5 => it.local.version = "mc26.3-0.6.13-fabric+build.1234567".into(),
                    _ => {}
                }
                it
            })
            .collect();
        let copy_of = (0..n).map(|k| (k % 7 == 6).then_some(0)).collect();
        let gone = items.iter().take(1).map(|it| crate::game::model::Gone { path: it.path.clone(), project_gone: false, other: None }).collect();
        Report { copy_of, gone, parent: vec![None; n], items, ..Default::default() }
    }

    #[test]
    fn a_switch_follows_its_file_and_never_the_next_row() {
        for reader in [false, true] {
            let mut page = Page::new(all_kinds(40), View::List, reader);
            for _ in 0..4 { page.press(egui::Modifiers::NONE); }
            let id = page.ctx.memory(|m| m.focused()).unwrap();
            page.r.items.swap(0, 30);
            for _ in 0..4 { page.draw(vec![]); }
            assert!(page.ctx.memory(|m| m.has_focus(id)));
            let key = || vec![egui::Event::Key { key: egui::Key::Space, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }];
            page.draw(key());
            assert!(matches!(page.fixes.as_slice(), [Fix::Toggle { path, .. }] if path == &page.r.items[30].path));
            page.fixes.clear();
            page.r.items.remove(30);
            page.draw(key());
            assert!(page.fixes.is_empty());
            assert!(!page.ctx.memory(|m| m.has_focus(id)));
        }
    }

    /// The rows out of sight keep the list as tall as it is when all are drawn, at every place it is scrolled to.
    #[test]
    fn rows_out_of_sight_keep_their_place() {
        for view in [View::List, View::Series] {
            let (mut whole, mut part) = (Page::new(all_kinds(60), view, true), Page::new(all_kinds(60), view, false));
            for _ in 0..4 {
                whole.draw(Vec::new());
                part.draw(Vec::new());
            }
            assert!(whole.tall > 60.0 * 50.0);
            assert_eq!(whole.tall, part.tall);
            let wheel = |y: f32| vec![egui::Event::PointerMoved(egui::pos2(400.0, 300.0)), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, y), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() }];
            for k in 0..40 {
                let turn = if k % 2 == 0 { wheel(-140.0) } else { Vec::new() };
                part.draw(turn.clone());
                whole.draw(turn);
                assert_eq!((whole.tall, whole.offset), (part.tall, part.offset), "after {k} turns");
            }
            assert!(part.offset > 1000.0, "it did scroll: {}", part.offset);
        }
    }

    /// Tab and Shift+Tab stop at the same places whether the rows out of sight are drawn or not, and what they reach
    /// comes into sight.
    #[test]
    fn tab_reaches_rows_out_of_sight() {
        let (mut whole, mut part) = (Page::new(all_kinds(15), View::List, true), Page::new(all_kinds(15), View::List, false));
        let shift = egui::Modifiers::SHIFT;
        let mut presses = vec![egui::Modifiers::NONE; 58];
        presses.extend([shift; 58]);
        presses.extend([shift; 12]); // round to the last one, from the button above
        for (k, m) in presses.into_iter().enumerate() {
            let (a, b) = (whole.press(m), part.press(m));
            assert_eq!(a.map(|a| a.0), b.map(|b| b.0), "press {k}");
            if let Some((at, seen)) = b {
                assert!(seen, "press {k}: what has the focus, at {at:?}, is in sight (the list is scrolled by {})", part.offset);
            }
        }
    }

    /// The focus stays in a row scrolled away by the wheel, and Tab goes on from there.
    #[test]
    fn the_focus_stays_in_a_row_scrolled_away() {
        let mut page = Page::new(all_kinds(60), View::List, false);
        for _ in 0..4 {
            page.press(egui::Modifiers::NONE);
        }
        let before = page.draw(Vec::new()).expect("a row's stop has the focus").0;
        for _ in 0..30 {
            page.draw(vec![egui::Event::PointerMoved(egui::pos2(400.0, 300.0)), egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: egui::vec2(0.0, -120.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() }]);
        }
        assert!(page.offset > 1000.0);
        assert_eq!(page.draw(Vec::new()).map(|f| f.0), Some(before), "still there, out of sight");
        let next = page.press(egui::Modifiers::NONE).expect("the next stop");
        assert!(next.1 && next.0.1 - before.1 < 60 && page.offset < 200.0, "Tab goes on from there: {before:?} -> {next:?}");
    }
}
