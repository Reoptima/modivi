//! «Просто к сведению» on the first page: the notes (`Level::Info`), nothing in them to mend. One calm card; opened, it
//! has them in groups, with ticks where there is something to take out and one bar for all that is ticked.

use super::home::{fix_button, site};
use crate::apply::Fix;
use crate::game::model::{self, Cause, Issue, Item, Kind, Level, Note, Report};
use crate::os::open;
use crate::queue::Row;
use crate::ui::*;
use eframe::egui::{self, Button, Id, LayerId, RichText, Sense, UiBuilder, vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What the card keeps while its game is shown.
#[derive(Default)]
pub(crate) struct Notes {
    pub(crate) open: bool,
    pub(crate) ticked: HashSet<PathBuf>, // the files (a folder inside `mods` too) ticked to be taken out
    laid: HashMap<Id, Laid>,             // the rows as they were laid out, for `look`
    look: (f32, f32, &'static str),      // the card's width, the size of its letters, the language
    bar: f32,                            // the bar's height
    tick: f32,                           // how wide a tick box is: a row without one leaves its room
    deep: f32,                           // from the bar's own place to the card's end
    stops: Vec<Id>,                      // where Tab stopped in the card the pass before
    held: Option<Id>,                    // the row the keyboard's focus is in
    acts: Vec<Id>,                       // the bar's buttons, there only while something is ticked
}

/// A row as it was laid out: its height, and how wide its buttons are.
#[derive(Clone, Copy, Default, PartialEq)]
struct Laid {
    tall: f32,
    right: f32,
}

/// Room above and below what a row says.
const PAD: f32 = 4.0;
/// The least a row's picture and buttons are high.
const LEAST: f32 = 30.0;
/// Narrower than this, a row's button is its icon alone: its words would leave the name no room.
const NARROW: f32 = 430.0;

/// A note in its group.
struct Told<'a> {
    issue: &'a Issue,
    note: Option<Note>,
    item: Option<usize>, // the file it is about
    id: Id,
}

/// The groups in their order: the libraries no mod needs, the mods not from Modrinth, the ones long without a change,
/// the rest. Ids follow the file, not its place: a row keeps the keyboard's focus as others go.
fn groups<'a>(r: &'a Report, key: Id) -> [Vec<Told<'a>>; 4] {
    let mut out: [Vec<(u8, Told)>; 4] = Default::default();
    for issue in r.issues.iter().filter(|i| i.level == Level::Info) {
        let (note, at) = match issue.cause {
            Some(Cause::Note(note, at)) => (Some(note), at),
            _ => (None, usize::MAX),
        };
        let (group, order) = match note {
            Some(Note::Unused) => (0, 0),
            Some(Note::Unknown) => (1, 0),
            Some(Note::Old(_)) => (2, 0),
            Some(Note::Archived) => (2, 1),
            Some(Note::Folder) => (3, 0),
            Some(Note::Loader) => (3, 1),
            Some(Note::Format) => (3, 2),
            Some(Note::Over(..)) => (3, 3),
            Some(Note::Server) => (3, 4),
            None => (3, 5),
        };
        let item = (!matches!(note, None | Some(Note::Folder | Note::Loader))).then_some(at).filter(|&i| i < r.items.len());
        let id = key.with((group, order)).with(match note {
            None => (Path::new(issue.text.as_str()), None),
            Some(Note::Folder) => (r.nested.get(at).map(|n| n.0.as_path()).unwrap_or(Path::new("")), None),
            Some(Note::Over(_, other)) => (item.map_or(Path::new(""), |i| r.items[i].path.as_path()), r.items.get(other).map(|it| it.path.as_path())),
            _ => (item.map_or(Path::new(""), |i| r.items[i].path.as_path()), None),
        } as (&Path, Option<&Path>));
        out[group].push((order, Told { issue, note, item, id }));
    }
    out.map(|mut g| {
        g.sort_by_key(|t| t.0);
        g.into_iter().map(|t| t.1).collect()
    })
}

/// What a note can take out: its file, or the folder inside `mods`.
fn leaves(i: &Issue) -> Option<&PathBuf> {
    match &i.fix {
        Some((_, Fix::Backup(path))) => Some(path),
        _ => None,
    }
}

/// How many notes of each kind, in a line: «3 лишние библиотеки · 2 мода не с Modrinth · и ещё 5».
fn counts(groups: &[Vec<Told>; 4]) -> String {
    let [unused, unknown, old, rest] = groups.each_ref().map(Vec::len);
    let alone = if unused + unknown + old == 0 { "yes" } else { "no" };
    let all = [
        (unused, t!("pages-notes-unused.count", n = unused)),
        (unknown, t!("pages-notes-unknown.count", n = unknown)),
        (old, t!("pages-notes-old.count", n = old)),
        (rest, t!("pages-notes-rest.count", n = rest, alone = alone)),
    ];
    all.into_iter().filter(|(n, _)| *n > 0).map(|(_, words)| words).collect::<Vec<_>>().join(" · ")
}

/// What a row says: its name, and the small line under it.
fn words(r: &Report, t: &Told) -> (String, String) {
    let name = |i: usize| r.items[i].name().to_string();
    match (t.note, t.item) {
        (Some(Note::Folder), _) => {
            let Some(Cause::Note(_, k)) = t.issue.cause else { return Default::default() };
            let Some((path, n)) = r.nested.get(k) else { return (t.issue.text.clone(), String::new()) };
            let folder = path.file_name().unwrap_or_default().to_string_lossy();
            (t!("pages-notes-folder", folder = &folder, mods = t!("scan-folder-mods")), t!("pages-notes-folder.why", n = *n))
        }
        (Some(Note::Loader), _) => {
            let launcher = crate::launcher::others::title(&r.profile.launcher);
            let how = if t.issue.fix.is_none() && crate::net::loaders::made_by_hand(&r.profile) { "own" } else if launcher.is_empty() || r.profile.official() { "here" } else { "launcher" };
            let version = r.loader_latest.as_deref().unwrap_or_default();
            (t!("pages-notes-loader", loader = model::loader_title(&r.profile.loader), version = version), t!("pages-notes-loader.why", have = &r.profile.loader_ver, how = how, launcher = launcher))
        }
        (Some(note), Some(i)) => {
            let it = &r.items[i];
            let sub = match note {
                Note::Unused => version_of(it).to_string(),
                Note::Unknown => it.file.clone(),
                Note::Old(years) => t!("pages-notes-years", years = years),
                Note::Archived => t!("pages-notes-archived"),
                Note::Format => t!("pages-notes-format", kind = if it.kind == Kind::Datapack { "data" } else { "pack" }, world = &it.world),
                Note::Over(n, other) => t!("pages-notes-over", n = n, other = r.items.get(other).map_or("", Item::name)),
                Note::Server => t!("pages-notes-server"),
                Note::Folder | Note::Loader => String::new(),
            };
            (name(i), sub)
        }
        _ => (t.issue.text.clone(), String::new()),
    }
}

/// The card. `rows`, `queued`: what is in the queue already. What is asked for goes into `fixes`; the file whose page is
/// to open comes back.
pub(crate) fn card(ui: &mut egui::Ui, r: &Report, s: &mut Notes, rows: &HashMap<PathBuf, Row>, queued: &[Fix], fixes: &mut Vec<Fix>) -> Option<usize> {
    // Names of its own: cards come and go above it, and egui numbers what is drawn by its place. (The tour shows the
    // page too, not enabled.)
    let live = ui.is_enabled();
    let was = ui.memory(|m| m.focused());
    let key = Id::unique(if live { "home-notes" } else { "home-notes-preview" });
    let groups = groups(r, key);
    let (mut out, mut stops) = (None, Vec::new());
    let frame = egui::Frame::new().fill(ui.visuals().faint_bg_color).stroke(egui::Stroke::new(1.0, ui.visuals().widgets.inactive.weak_bg_fill));
    ui.scope_builder(UiBuilder::new().scope_id(key), |ui| {
        frame.corner_radius(14.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let head = head(ui, &counts(&groups), s.open);
            stops.push(head.id);
            if head.clicked() && !held_down(ui) {
                s.open = !s.open;
            }
            let shown = ui.ctx().animate_bool_with_time(key.with("shown"), s.open, if s.open { anim(0.2) } else { 0.0 });
            if s.open {
                let mut inside = |ui: &mut egui::Ui| {
                    ui.multiply_opacity(ease(shown));
                    body(ui, r, s, &groups, (rows, queued), fixes, &mut stops)
                };
                out = ui.scope_builder(UiBuilder::new().scope_id(key.with("body")), &mut inside).inner;
            }
        });
    });
    if !live {
        return None;
    }
    // What had the keyboard is gone or switched off (its row went, «Убрать» with the last tick): it would be nowhere, and
    // Tab would begin at the window's top. It goes to the bar, or what is first after it. (A question gives it back to
    // «Убрать» after that has gone.)
    let focus = ui.memory(|m| m.focused()).or(was);
    if focus.is_some_and(|f| (s.stops.contains(&f) || s.acts.contains(&f)) && !stops.contains(&f)) {
        let to = stops.get(1).or(stops.first()).copied();
        ui.memory_mut(|m| to.into_iter().for_each(|id| m.request_focus(id)));
    }
    s.stops = stops;
    out
}

/// Enter or Space held down: it does a thing once, not again and again.
pub(crate) fn held_down(ui: &egui::Ui) -> bool {
    ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Enter | egui::Key::Space, repeat: true, .. })))
}

/// The card's own row: what it is, how many notes of each kind, and the button that opens it.
fn head(ui: &mut egui::Ui, counts: &str, open: bool) -> egui::Response {
    let title = t!("pages-notes");
    let left = |ui: &mut egui::Ui| {
        icons::show(ui, Icon::Info, 22.0, ui.visuals().weak_text_color());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let words = ui.add(egui::Label::new(RichText::new(&title).strong()).wrap());
            as_heading(&words, 2);
            ui.add(egui::Label::new(RichText::new(counts).small().weak()).wrap());
        });
    };
    let button = |ui: &mut egui::Ui| {
        let words = if open { t!("pages-libraries-fold.hide") } else { t!("pages-libraries-fold.show") };
        let b = ui.add(Button::new(words.as_str()).min_size(vec2(0.0, 34.0)));
        name_for_reader(&b, || t!("pages-row-button", button = words.as_str(), name = title.as_str()));
        b.ctx.accesskit_node_builder(b.id, |n| n.set_expanded(open));
        if b.gained_focus() && keyboard_used(ui.ctx()) && !ui.clip_rect().contains_rect(b.rect) {
            b.scroll_to_me(None);
        }
        b
    };
    egui::Sides::new().shrink_left().show(ui, left, button).1
}

/// The bar and the groups under the card's own row.
fn body(ui: &mut egui::Ui, r: &Report, s: &mut Notes, groups: &[Vec<Told>; 4], (rows, queued): (&HashMap<PathBuf, Row>, &[Fix]), fixes: &mut Vec<Fix>, stops: &mut Vec<Id>) -> Option<usize> {
    // Another width, letters or language: the heights kept are not right any more.
    let look = (ui.available_width(), egui::TextStyle::Body.resolve(ui.style()).size, crate::i18n::current());
    if s.look != look {
        s.laid.clear();
        s.look = look;
    }
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    let mut can: Vec<&PathBuf> = Vec::new();
    for path in groups.iter().flatten().filter_map(|t| leaves(t.issue)).filter(|p| !rows.contains_key(*p)) {
        if !can.contains(&path) {
            can.push(path); // a library not from Modrinth is in two groups
        }
    }
    s.ticked.retain(|p| can.contains(&p));
    // How far down the page's top edge is covered: a row the keyboard comes to is brought out from under the bar.
    let (top, mut covered) = (ui.cursor().top(), 0.0);
    if groups.iter().flatten().any(|t| leaves(t.issue).is_some()) {
        covered = bar(ui, s, &can, fixes, stops);
    } else {
        s.tick = 0.0;
    }
    let count: usize = groups.iter().map(Vec::len).sum();
    let at = s.held.and_then(|h| groups.iter().flatten().position(|t| t.id == h));
    let heard = reader(ui);
    let (mut out, mut n) = (None, 0);
    s.held = None;
    for (g, notes) in groups.iter().enumerate().filter(|(_, g)| !g.is_empty()) {
        ui.add_space(10.0);
        group(ui, g, notes.len());
        for t in notes {
            // Rows out of sight are only their place, so a hundred notes cost as little as ten. The ones by the keyboard's
            // focus and at both ends are drawn: Tab stops in them.
            let laid = s.laid.get(&t.id).copied();
            let place = egui::Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), laid.map_or(0.0, |l| l.tall + 2.0 * PAD)));
            let near = ui.clip_rect().expand(120.0).intersects(place) || n < 2 || n + 2 >= count || at.is_some_and(|a| a.abs_diff(n) <= 2);
            n += 1;
            if laid.is_some() && !heard && !near {
                ui.advance_cursor_after_rect(place);
                continue;
            }
            let from = stops.len();
            let (rect, to) = row(ui, r, t, s, (rows, queued), fixes, stops);
            out = out.or(to);
            if let Some(f) = ui.memory(|m| m.focused()).filter(|f| stops[from..].contains(f)) {
                s.held = Some(t.id);
                let clip = ui.clip_rect();
                let seen = clip.with_min_y(clip.top() + covered);
                if ui.ctx().read_response(f).is_some_and(|f| f.gained_focus()) && keyboard_used(ui.ctx()) && !seen.contains_rect(rect) {
                    ui.scroll_to_rect(rect.with_min_y(rect.top() - covered), None);
                }
            }
        }
    }
    s.deep = ui.min_rect().bottom() - top;
    out
}

/// A group's name with how many it has, and what they are.
fn group(ui: &mut egui::Ui, g: usize, n: usize) {
    let (title, why) = match g {
        0 => (t!("pages-notes-unused"), t!("pages-notes-unused.why")),
        1 => (t!("pages-notes-unknown"), t!("pages-notes-unknown.why")),
        2 => (t!("pages-notes-old"), t!("pages-notes-old.why")),
        _ => (t!("pages-notes-rest"), String::new()), // each row says its own
    };
    egui::Frame::new().inner_margin(egui::Margin { left: 14, right: 8, top: 0, bottom: 2 }).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        let mut job = egui::text::LayoutJob::default();
        let font = egui::TextStyle::Body.resolve(ui.style());
        job.append(&title, 0.0, egui::TextFormat::simple(font.clone(), ui.visuals().strong_text_color()));
        job.append(&n.to_string(), 8.0, egui::TextFormat::simple(font, ui.visuals().weak_text_color()));
        let words = ui.label(job);
        as_heading(&words, 3);
        name_for_reader(&words, || format!("{title}: {n}"));
        if !why.is_empty() {
            ui.add(egui::Label::new(RichText::new(why).small().weak()).wrap());
        }
    });
}

/// «Выбрать все» and what to do with the ticked. It stays at the page's top edge while the card is in sight: for the
/// lower rows «Убрать» would be far above. How much of that edge it covers when it is there.
fn bar(ui: &mut egui::Ui, s: &mut Notes, can: &[&PathBuf], fixes: &mut Vec<Fix>, stops: &mut Vec<Id>) -> f32 {
    let tall = if s.bar > 0.0 { s.bar } else { ui.spacing().interact_size.y };
    let (place, _) = ui.allocate_exact_size(vec2(ui.available_width(), tall), Sense::hover());
    // Over the rows, so in a layer of its own above the page's; the tour's picture of the page has none.
    let floats = ui.is_enabled() && ui.layer_id().order == egui::Order::Background;
    let edge = ui.clip_rect().top() + 4.0;
    let down = if floats { (edge - place.top()).clamp(0.0, (s.deep - tall).max(0.0)) } else { 0.0 };
    let place = place.translate(vec2(0.0, down));
    let id = ui.unique_id().with("bar");
    // Its tick stands over the rows' ticks; what does not fit in a line goes on under it.
    let mut b = UiBuilder::new().scope_id(id).max_rect(place.with_min_x(place.left() + 14.0)).layout(egui::Layout::top_down(egui::Align::Min));
    if floats {
        b = b.layer_id(LayerId::new(egui::Order::Middle, id));
    }
    let mut top = ui.new_child(b);
    if down > 0.0 {
        let v = top.visuals();
        // As wide as the card inside its edge, and not seen through.
        let under = egui::Rect::from_min_max(egui::pos2(place.left() - 13.0, ui.clip_rect().top()), egui::pos2(place.right() + 13.0, place.bottom() + 4.0));
        let line = v.widgets.noninteractive.bg_stroke;
        top.painter().rect_filled(under, 0.0, v.panel_fill);
        top.painter().rect_filled(under, 0.0, v.faint_bg_color);
        top.painter().hline(under.x_range(), under.bottom(), line);
        top.interact(under, id.with("under"), Sense::CLICK); // a click beside its buttons is not for the row under it
    }
    let once = !held_down(&top);
    let row = top.horizontal_wrapped(|ui| {
        let mut all = !can.is_empty() && can.iter().all(|p| s.ticked.contains(*p));
        let t = ui.add_enabled_ui(!can.is_empty(), |ui| tick(ui, &mut all, t!("common-bulk-all"))).inner;
        stops.extend(t.enabled().then_some(t.id));
        if t.changed() && once {
            s.ticked = if all { can.iter().map(|p| p.to_path_buf()).collect() } else { HashSet::new() };
        }
        if s.ticked.is_empty() {
            ui.add(egui::Label::new(RichText::new(t!("pages-notes-hint")).weak()).wrap());
            return;
        }
        ui.label(RichText::new(t!("common-bulk-picked", n = s.ticked.len())).strong());
        let remove = ui.button(t!("pages-remove")).tip(t!("pages-remove-tip", n = s.ticked.len()));
        let clear = ui.button(t!("common-bulk-clear"));
        s.acts = vec![remove.id, clear.id];
        stops.extend(&s.acts);
        // The ticks stay until the change goes (`lists::untick`): «Отмена» in its question keeps them.
        if remove.clicked() && once {
            fixes.extend(can.iter().filter(|p| s.ticked.contains(**p)).map(|p| Fix::Backup(p.to_path_buf())));
        }
        if clear.clicked() && once {
            s.ticked.clear();
        }
    });
    let now = row.response.rect.height();
    if (now - tall).abs() > 0.5 {
        s.bar = now;
        ui.ctx().request_discard("the notes' bar: its height");
    }
    tall + 8.0
}

/// One note: a tick where there is something to take out, the picture, the name and a line about it, its button and the
/// way to the file's page (a click on the row is the same). Its place, and the page to open.
fn row(ui: &mut egui::Ui, r: &Report, t: &Told, s: &mut Notes, (rows, queued): (&HashMap<PathBuf, Row>, &[Fix]), fixes: &mut Vec<Fix>, stops: &mut Vec<Id>) -> (egui::Rect, Option<usize>) {
    let laid = s.laid.get(&t.id).copied().unwrap_or_default();
    let (name, sub) = words(r, t);
    let path = leaves(t.issue);
    let waits = path.or(t.item.map(|i| &r.items[i].path)).and_then(|p| rows.get(p)).copied();
    let on = path.is_some_and(|p| s.ticked.contains(p));
    let (once, narrow) = (!held_down(ui), ui.available_width() < NARROW);
    let weak = ui.visuals().weak_text_color();
    let (mut to, mut text, mut now) = (None, 0.0, laid);
    let (left_stops, right_stops) = (&mut Vec::new(), &mut Vec::new());
    // Not a stop for Tab: the arrow at its end is.
    let sense = if t.item.is_some() { Sense::CLICK } else { Sense::hover() };
    let resp = ui.scope_builder(UiBuilder::new().scope_id(t.id).sense(sense), |ui| {
        let fill = if on {
            ACCENT.gamma_multiply(0.13)
        } else if t.item.is_some() && ui.response().hovered() {
            ui.visuals().widgets.hovered.weak_bg_fill
        } else {
            egui::Color32::TRANSPARENT
        };
        let edge = if on && contrast() { egui::Stroke::new(1.0, *GREEN) } else { egui::Stroke::NONE };
        let margin = egui::Margin { left: 8, right: 6, top: PAD as i8, bottom: PAD as i8 };
        let frame = egui::Frame::new().fill(fill).stroke(edge).corner_radius(10.0).inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let left = |ui: &mut egui::Ui| {
                if let Some(p) = path {
                    let mut v = on;
                    let b = ui.add_enabled_ui(waits.is_none(), |ui| tick(ui, &mut v, "")).inner;
                    name_for_reader(&b, || name.clone());
                    b.ctx.accesskit_node_builder(b.id, |n| n.set_description(sub.as_str()));
                    left_stops.extend(b.enabled().then_some(b.id));
                    if (b.rect.width() - s.tick).abs() > 0.5 {
                        s.tick = b.rect.width();
                        ui.ctx().request_discard("the notes' rows without a tick: its room");
                    }
                    if b.changed() && once {
                        if v { s.ticked.insert(p.clone()); } else { s.ticked.remove(p); }
                    }
                } else if s.tick > 0.0 {
                    ui.allocate_exact_size(vec2(s.tick, LEAST), Sense::hover());
                }
                match (t.note, t.item) {
                    (_, Some(i)) => { icon(ui, icon_of(&r.items[i]), &name, LEAST); }
                    (Some(Note::Folder), _) => { icons::show(ui, Icon::Folder, LEAST, weak); }
                    (Some(Note::Loader), _) => { icons::show(ui, Icon::Up, LEAST, weak); }
                    _ => { icons::show(ui, Icon::Info, LEAST, weak); }
                }
                ui.add_space(2.0);
                text = ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(RichText::new(&name).color(ui.visuals().strong_text_color())).wrap().selectable(false));
                    if !sub.is_empty() {
                        let sub = egui::Label::new(RichText::new(&sub).small().weak()).selectable(false);
                        ui.add(if t.note == Some(Note::Unknown) { sub.truncate() } else { sub.wrap() }); // a file's name has nowhere to break
                    }
                }).response.rect.height();
            };
            let right = |ui: &mut egui::Ui| {
                if let Some(state) = waits {
                    super::queue::row_state(ui, state);
                } else {
                    to = action(ui, t, &name, narrow, queued, fixes, right_stops);
                }
                if let Some(i) = t.item {
                    let b = ui.add(Button::new(icons::atom(Icon::Next, 15.0)).min_size(vec2(LEAST, LEAST)).frame(false));
                    name_for_reader(&b, || t!("pages-row-button", button = t!("common-more"), name = name.as_str()));
                    right_stops.push(b.id);
                    if b.tip(t!("common-more")).clicked() {
                        to = Some(i);
                    }
                } else {
                    ui.add_space(LEAST);
                }
            };
            now.right = sides_of(ui, laid.right, laid.tall.max(LEAST), left, right);
        });
        now.tall = text.max(LEAST);
        frame.response.rect
    });
    stops.append(left_stops);
    stops.append(right_stops);
    if (now.tall - laid.tall).abs() > 0.5 || (now.right - laid.right).abs() > 0.5 {
        s.laid.insert(t.id, now);
        ui.ctx().request_discard("a note's row: its height and the width of its buttons");
    }
    let rect = resp.inner;
    if let Some(i) = t.item {
        if resp.response.clicked() {
            to = to.or(Some(i));
        }
        resp.response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    (rect, to)
}

/// A note's own button: the update, the mod's site, or the similar mods (they are on the mod's page, above its description).
fn action(ui: &mut egui::Ui, t: &Told, name: &str, narrow: bool, queued: &[Fix], fixes: &mut Vec<Fix>, stops: &mut Vec<Id>) -> Option<usize> {
    let mut add = |ui: &mut egui::Ui, icon: Icon, words: &str, tip: &str| {
        let b = if narrow { Button::new(icons::atom(icon, 15.0)) } else { Button::new((icons::atom(icon, 14.0), words)) };
        let b = ui.add(b.min_size(vec2(0.0, LEAST)));
        name_for_reader(&b, || t!("pages-row-button", button = words, name = name));
        stops.push(b.id);
        b.tip(if narrow { format!("{words}\n{tip}") } else { tip.to_string() }).clicked()
    };
    if let (Some(Note::Old(_) | Note::Archived), Some(i)) = (t.note, t.item) {
        return add(ui, Icon::Search, &t!("care-similar"), &t!("pages-notes-similar-tip")).then_some(i);
    }
    if let Some((label, tip, url)) = site(t.issue) {
        if add(ui, Icon::Out, &label, &tip) {
            open(url);
        }
    } else if let Some((label, fix)) = t.issue.fix.as_ref().filter(|_| leaves(t.issue).is_none()) {
        let words = match fix {
            Fix::Update { new, .. } => t!("pages-update", tag = tag(&new.channel)),
            Fix::Loader { .. } => t!("pages-update", tag = ""),
            _ => label.clone(),
        };
        let (id, free) = (ui.next_auto_id(), !queued.contains(fix));
        stops.extend(free.then_some(id));
        let b = if narrow { Button::new(icons::atom(Icon::Up, 15.0)) } else { Button::new(words.as_str()) };
        if fix_button(ui, b.min_size(vec2(0.0, LEAST)), free, narrow.then(|| words.clone()), &t.issue.text) {
            fixes.push(fix.clone());
        }
        ui.ctx().accesskit_node_builder(id, |n| n.set_label(t!("pages-row-button", button = words.as_str(), name = name)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{self, Window, fabric, node};
    use crate::{App, Tab};
    use eframe::egui::accesskit::{Action, ActionRequest, Node, Role, Toggled, TreeId, TreeUpdate};
    use eframe::egui::{Context, Event, Key, Modifiers, pos2};

    /// A game whose files have these notes: the words before «:» say which («lib:Alib», «odd:Wind», «old:Bees»…).
    fn report(notes: &[&str]) -> Report {
        let mut r = Report { profile: testkit::fabric_game(), loader_latest: Some("0.21.0".into()), online: Some(String::new()), ..Default::default() };
        for n in notes {
            let (kind, name) = n.split_once(':').unwrap();
            let i = r.items.len();
            let path = PathBuf::from(format!("mods/{name}.jar"));
            let out = |p: &Path| Some((t!("scan-fix-remove"), Fix::Backup(p.to_path_buf())));
            let (note, at, fix) = match kind {
                "lib" => (Note::Unused, i, out(&path)),
                "odd" => (Note::Unknown, i, out(&path)),
                "old" => (Note::Old(2), i, None),
                "gone" => (Note::Archived, i, None),
                "server" => (Note::Server, i, None),
                "loader" => (Note::Loader, 0, Some(("up".into(), Fix::Loader { version: "0.21.0".into(), mc: "26.3".into() }))),
                "folder" => {
                    r.nested.push((Path::new("mods").join(name), 2));
                    (Note::Folder, r.nested.len() - 1, out(&Path::new("mods").join(name)))
                }
                _ => panic!("{kind}"),
            };
            if !matches!(note, Note::Folder | Note::Loader) {
                r.items.push(testkit::item(&path.to_string_lossy(), fabric(name, "1.0")));
                r.copy_of.push(None);
            }
            r.issues.push(Issue { cause: Some(Cause::Note(note, at)), level: Level::Info, text: format!("note {n}"), fix, link: None, site: None, off: false });
        }
        r
    }

    /// The first page with these notes, the card open; nothing asked for is done (the queue is paused).
    fn page(name: &str, notes: &[&str], height: f32) -> (PathBuf, App, Window) {
        crate::i18n::set("ru");
        let root = testkit::game_folder(name);
        let ctx = Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause();
        app.report = Some(report(notes));
        app.home.notes.open = true;
        (root, app, Window::new(&ctx, 1100.0, height))
    }

    fn key(key: Key, repeat: bool, modifiers: Modifiers) -> Vec<Event> {
        let e = |pressed, repeat| Event::Key { key, physical_key: None, pressed, repeat, modifiers };
        if repeat { vec![e(true, true)] } else { vec![e(true, false), e(false, false)] }
    }

    fn focused(t: &TreeUpdate) -> Option<&Node> {
        t.nodes.iter().find(|(id, _)| *id == t.focus).map(|(_, n)| n)
    }

    /// The name of what has the focus.
    fn on(t: &TreeUpdate) -> &str {
        focused(t).and_then(|n| n.label()).unwrap_or("")
    }

    fn of_role<'a>(t: &'a TreeUpdate, role: Role, name: &str) -> &'a (egui::accesskit::NodeId, Node) {
        t.nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(name)).unwrap_or_else(|| panic!("«{name}»"))
    }

    fn click(w: &mut Window, app: &mut App, role: Role, name: &str) -> TreeUpdate {
        let t = w.settle(app);
        press_node(w, app, of_role(&t, role, name).0)
    }

    /// «Убрать» in the question: the one beside its «Отмена» (the bar under it has one too).
    fn agree(w: &mut Window, app: &mut App) -> TreeUpdate {
        let t = w.settle(app);
        let y = of_role(&t, Role::Button, &t!("common-cancel")).1.bounds().unwrap().y0;
        let ok = t.nodes.iter().find(|(_, n)| n.label() == Some(&t!("main-remove-files.ok")) && n.bounds().is_some_and(|b| (b.y0 - y).abs() < 8.0)).expect("the question's «Убрать»").0;
        press_node(w, app, ok)
    }

    fn press_node(w: &mut Window, app: &mut App, target_node: egui::accesskit::NodeId) -> TreeUpdate {
        w.draw_with(app, vec![Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node, data: None })]);
        w.settle(app)
    }

    fn button(t: String, name: &str) -> String {
        t!("pages-row-button", button = t, name = name)
    }

    /// Why the new loader has no button there, only its site: said on the first page too, in its own short words.
    #[test]
    fn the_loader_of_a_version_made_by_hand() {
        let ctx = egui::Context::default();
        let root = testkit::game_folder("notes-by-hand");
        let mut app = App::before_check(&ctx, root.clone());
        app.home.notes.open = true;
        for (id, own) in [("fabric-loader-0.20.1-26.3", false), ("With friends", true)] {
            let p = crate::game::model::Profile { id: id.into(), ..testkit::fabric_game() };
            let mut r = Report { profile: p.clone(), online: Some(String::new()), loader_latest: Some("0.21.0".into()), ..Default::default() };
            r.issues = crate::game::checks::check(&r, &Default::default()).0;
            (app.profiles, app.sel, app.report) = (vec![p], 0, Some(r));
            let tree = testkit::Window::new(&ctx, 1000.0, 900.0).settle(&mut app);
            let why = |how: &str| t!("pages-notes-loader.why", have = "0.20.1", how = how, launcher = "");
            let name = t!("pages-notes-loader", loader = "Fabric Loader", version = "0.21.0");
            for (text, there) in [(why("own"), own), (why("here"), !own), (button(t!("pages-issue-loader-site", loader = "Fabric Loader"), &name), own)] {
                assert_eq!(testkit::node(&tree, &text).is_some(), there, "{id}: {text}");
            }
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// The card says how many of each kind there are; opened, it has them in groups, with ticks only where there is
    /// something to take out, and nothing ticked.
    #[test]
    fn notes_come_in_groups() {
        let all = ["server:Guard", "gone:Trains", "folder:old", "old:Bees", "lib:Alib", "loader:x", "odd:Wind", "lib:Blib", "lib:Clib"];
        let (root, mut app, mut w) = page("notes-groups", &all, 1000.0);
        app.home.notes.open = false;
        let line = "3 лишние библиотеки · 1 мод не с Modrinth · 2 давно не обновлялись · и ещё 3";
        let t = w.settle(&mut app);
        assert!(node(&t, line).is_some() && node(&t, "Alib").is_none());
        let t = click(&mut w, &mut app, Role::Button, &button(t!("pages-libraries-fold.show"), &t!("pages-notes")));
        // From the top down.
        let names = |of: &dyn Fn(&Node) -> bool| -> Vec<String> {
            let mut all: Vec<&Node> = t.nodes.iter().map(|(_, n)| n).filter(|n| of(n)).collect();
            all.sort_by_key(|n| n.bounds().unwrap().y0 as i64);
            all.iter().filter_map(|n| n.label()).map(String::from).collect()
        };
        assert_eq!(names(&|n| n.role() == Role::Heading && n.level() == Some(3)), ["Лишние библиотеки: 3", "Моды не с Modrinth: 1", "Давно не обновлялись: 2", "Остальное: 3"]);
        let mut rows: Vec<(f64, String)> = Vec::new();
        assert!(names(&|n| n.role() == Role::CheckBox && n.toggled() != Some(Toggled::False)).is_empty());
        assert_eq!(names(&|n| n.role() == Role::CheckBox), ["Выбрать все", "Alib", "Blib", "Clib", "Wind", "Папка «old» внутри папки «моды»"]);
        for name in ["Alib", "Blib", "Clib", "Wind", "Bees", "Trains", "Папка «old» внутри папки «моды»", "Вышел Fabric Loader 0.21.0", "Guard"] {
            // The row's own words (not its tick or button, which are named after it).
            let n = t.nodes.iter().map(|(_, n)| n).find(|n| n.value() == Some(name)).unwrap_or_else(|| panic!("«{name}»"));
            rows.push((n.bounds().unwrap().x0.round(), name.into()));
        }
        assert!(rows.iter().all(|r| r.0 == rows[0].0), "the names stand in line: {rows:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    /// The ticked go as one change, asked about once; «Отмена» keeps the ticks. After it the card is open, and what else
    /// is ticked stays so.
    #[test]
    fn the_ticked_go_as_one_change() {
        let all = ["lib:Alib", "lib:Blib", "odd:Wind", "folder:old", "old:Bees"];
        let (root, mut app, mut w) = page("notes-ticked", &all, 1000.0);
        let folder = t!("pages-notes-folder", folder = "old", mods = "моды");
        for name in ["Alib", "Wind", folder.as_str()] {
            click(&mut w, &mut app, Role::CheckBox, name);
        }
        let t = click(&mut w, &mut app, Role::Button, &t!("pages-remove"));
        let ask = app.ask.open.as_ref().expect("a question");
        // A folder is no file: the title does not say so, and it is named beside the mods.
        assert_eq!(ask.title, t!("main-remove-some", n = 3));
        let faces: Vec<&str> = ask.faces.iter().map(|(_, f)| f.title.as_str()).collect();
        assert_eq!(faces, ["Alib", "Wind", folder.as_str()]);
        assert!(node(&t, &t!("main-remove-some", n = 3)).is_some());
        let t = click(&mut w, &mut app, Role::Button, &t!("common-cancel"));
        assert!(app.ask.open.is_none() && app.queue.tasks.is_empty());
        assert!(node(&t, &t!("common-bulk-picked", n = 3)).is_some(), "the ticks stay");
        // The folder is let go of; without it they are files.
        click(&mut w, &mut app, Role::CheckBox, &folder);
        click(&mut w, &mut app, Role::Button, &t!("pages-remove"));
        assert_eq!(app.ask.open.as_ref().map(|a| a.title.clone()), Some(t!("main-remove-files", n = 2)));
        let t = agree(&mut w, &mut app);
        assert_eq!(app.queue.tasks.iter().map(|t| t.fixes.clone()).collect::<Vec<_>>(), [["Alib", "Wind"].map(|m| Fix::Backup(format!("mods/{m}.jar").into()))]);
        // In the queue: their ticks wait, the others do not.
        assert!(of_role(&t, Role::CheckBox, "Alib").1.is_disabled() && !of_role(&t, Role::CheckBox, "Blib").1.is_disabled());
        assert_eq!(t.nodes.iter().filter(|(_, n)| n.role() == Role::Label && n.value() == Some(&t!("queue-in-queue"))).count(), 2);
        click(&mut w, &mut app, Role::CheckBox, "Blib");
        app.queue.tasks.clear();
        app.report = Some(report(&["lib:Blib", "folder:old", "old:Bees"]));
        let t = w.settle(&mut app);
        assert!(app.home.notes.open);
        assert_eq!(of_role(&t, Role::CheckBox, "Blib").1.toggled(), Some(Toggled::True));
        // «Выбрать все» takes what can go, and lets it go again.
        click(&mut w, &mut app, Role::CheckBox, &t!("common-bulk-all"));
        assert_eq!(app.home.notes.ticked, ["mods/Blib.jar", "mods/old"].map(PathBuf::from).into());
        click(&mut w, &mut app, Role::Button, &t!("common-bulk-clear"));
        assert!(app.home.notes.ticked.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    /// Tab goes through a row from its tick to its arrow, Space ticks, and what has the focus is in sight, not under the
    /// bar. The focus stays with its mod as others go, and is never nowhere: not when its row goes, nor when «Убрать»
    /// goes with the last tick. A key held down acts once.
    #[test]
    fn notes_keep_the_keyboard() {
        let all = ["lib:alib", "lib:blib", "lib:clib", "odd:dmod", "old:emod", "old:fmod", "old:gmod", "loader:x"];
        let tall = 560.0; // the window's least
        let (root, mut app, mut w) = page("notes-keys", &all, tall);
        w.settle(&mut app);
        let mut press = |app: &mut App, k: Key, m: Modifiers| {
            w.draw_with(app, key(k, false, m));
            let t = w.settle(app);
            if app.home.notes.stops.iter().any(|s| s.accesskit_id() == t.focus)
                && let Some(b) = focused(&t).and_then(|n| n.bounds())
            {
                assert!(b.y0 >= 0.0 && b.y1 <= f64::from(tall), "«{}» is in sight: {b:?}", on(&t));
                // Under the bar only what is in it.
                let bar = of_role(&t, Role::CheckBox, &t!("common-bulk-all")).1.bounds().unwrap();
                assert!(b.y0 >= bar.y1 || b.y1 <= bar.y0 || (b.y0 - bar.y0).abs() < 20.0 && b.x0 < 900.0, "«{}» at {b:?}, the bar at {bar:?}", on(&t));
            }
            t
        };
        let (none, shift) = (Modifiers::NONE, Modifiers::SHIFT);
        let mut stops = Vec::new();
        for _ in 0..60 {
            let t = press(&mut app, Key::Tab, none);
            if stops.first().is_some_and(|s: &String| s == on(&t)) {
                break;
            }
            if on(&t) == t!("common-bulk-all") || !stops.is_empty() {
                stops.push(on(&t).to_string());
            }
        }
        let (more, like) = (|m: &str| button(t!("common-more"), m), |m: &str| button(t!("care-similar"), m));
        let want = [t!("common-bulk-all"), "alib".into(), more("alib"), "blib".into(), more("blib"), "clib".into(), more("clib"), "dmod".into(), more("dmod"), like("emod"), more("emod"), like("fmod"), more("fmod"), like("gmod"), more("gmod"), button(t!("pages-update", tag = ""), "Вышел Fabric Loader 0.21.0")];
        assert_eq!(stops[..want.len()], want);
        // Back up from the last one to «clib», and tick it.
        for _ in 0..80 {
            if on(&press(&mut app, Key::Tab, shift)) == "clib" {
                break;
            }
        }
        let t = press(&mut app, Key::Space, none);
        assert_eq!((on(&t), focused(&t).unwrap().toggled()), ("clib", Some(Toggled::True)));
        for mods in [&["lib:blib", "lib:clib", "odd:dmod"][..], &["lib:clib", "odd:dmod"], &["odd:amod", "lib:clib", "odd:dmod"]] {
            app.report = Some(report(mods));
            let t = w.settle(&mut app);
            assert_eq!((on(&t), focused(&t).unwrap().toggled()), ("clib", Some(Toggled::True)), "{mods:?}");
        }
        // Its row goes: to the bar.
        app.report = Some(report(&["odd:amod", "odd:dmod"]));
        assert_eq!(on(&w.settle(&mut app)), t!("common-bulk-all"));
        // One is ticked and «Убрать» pressed for long: no question about one, and it goes once.
        click(&mut w, &mut app, Role::CheckBox, "dmod");
        let tab = |w: &mut Window, app: &mut App, to: String| {
            for _ in 0..60 {
                w.draw_with(app, key(Key::Tab, false, Modifiers::NONE));
                if on(&w.settle(app)) == to {
                    return;
                }
            }
            panic!("Tab does not come to «{to}»");
        };
        tab(&mut w, &mut app, t!("pages-remove"));
        w.draw_with(&mut app, vec![key(Key::Enter, false, none).remove(0)]);
        for _ in 0..6 {
            w.draw_with(&mut app, key(Key::Enter, true, none));
        }
        assert_eq!(app.queue.tasks.iter().map(|t| t.fixes.clone()).collect::<Vec<_>>(), [[Fix::Backup("mods/dmod.jar".into())]]);
        assert!(app.home.notes.ticked.is_empty(), "«Выбрать все» got the focus, not the key");
        let t = w.draw_with(&mut app, vec![key(Key::Enter, false, none).remove(1)]);
        assert_eq!(on(&t), t!("common-bulk-all"));
        // Two are asked about: the question gives the focus back to «Убрать», which is gone by then.
        app.queue.tasks.clear();
        click(&mut w, &mut app, Role::CheckBox, &t!("common-bulk-all"));
        tab(&mut w, &mut app, t!("pages-remove"));
        w.draw_with(&mut app, key(Key::Enter, false, none));
        w.settle(&mut app);
        assert!(app.ask.open.is_some());
        let t = agree(&mut w, &mut app);
        assert_eq!(app.queue.tasks.len(), 1);
        // All that can go is in the queue: nothing is left to tick, so to what comes first after the bar.
        assert_eq!(on(&t), more("amod"));
        let _ = std::fs::remove_dir_all(root);
    }

    /// The bar stays at the page's top edge while the card is in sight, and a click on it is not for the row under it.
    #[test]
    fn the_bar_stays_in_sight() {
        let names: Vec<String> = (0..30).map(|k| format!("lib:lib{k:02}")).collect();
        let (root, mut app, mut w) = page("notes-bar", &names.iter().map(String::as_str).collect::<Vec<_>>(), 560.0);
        app.home.notes.ticked.insert("mods/lib00.jar".into());
        let y = |t: &TreeUpdate| of_role(t, Role::Button, &t!("pages-remove")).1.bounds().unwrap();
        let first = y(&w.settle(&mut app)).y0;
        let wheel = |by: f32| {
            let turn = Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -by), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() };
            vec![Event::PointerMoved(pos2(700.0, 400.0)), turn]
        };
        let mut seen = Vec::new();
        for _ in 0..8 {
            w.draw_with(&mut app, wheel(150.0));
            seen.push(y(&w.settle(&mut app)));
        }
        let at = seen[4];
        assert!(first > 150.0 && at.y0 >= 0.0 && at.y0 < 60.0, "{first} -> {at:?}");
        assert!(seen[3..7].iter().all(|b| b.y0 == at.y0), "it stands still: {seen:?}");
        // Beside its buttons, over a row: nothing opens and nothing is ticked.
        let press = |w: &mut Window, app: &mut App, p: egui::Pos2| {
            let b = |pressed| Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            w.draw_with(app, vec![Event::PointerMoved(p)]);
            w.draw_with(app, vec![b(true)]);
            w.draw_with(app, vec![b(false)]);
            w.settle(app)
        };
        press(&mut w, &mut app, pos2(960.0, (at.y0 + at.y1) as f32 / 2.0));
        assert!(app.page.shown.is_none() && app.home.notes.ticked.len() == 1);
        // Its button does take the click.
        press(&mut w, &mut app, pos2((at.x0 + at.x1) as f32 / 2.0, (at.y0 + at.y1) as f32 / 2.0));
        assert_eq!(app.queue.tasks.iter().map(|t| t.fixes.len()).collect::<Vec<_>>(), [1]);
        // A click on a row opens its page.
        press(&mut w, &mut app, pos2(700.0, 400.0));
        assert!(app.page.shown.as_ref().is_some_and(|p| p.back == Tab::Home), "a row opens its page");
        let _ = std::fs::remove_dir_all(root);
    }

    /// Rows out of sight keep their place without being drawn, and Tab still stops in each: the page is as tall as with
    /// all of them drawn (a screen reader listens).
    #[test]
    fn a_hundred_notes_are_not_drawn_at_once() {
        crate::i18n::set("ru");
        let names: Vec<String> = (0..120).map(|k| format!("{}:mod{k:03}", ["lib", "odd", "old"][k / 40])).collect();
        let r = report(&names.iter().map(String::as_str).collect::<Vec<_>>());
        let draw = |ctx: &Context, s: &mut Notes, time: f64, events: Vec<Event>| {
            let input = egui::RawInput { time: Some(time), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0))), events, ..Default::default() };
            let (mut tall, mut stops) = (0.0, 0);
            let mut out = ctx.run_ui(input, |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    tall = page_scroll(ui, "test", |ui| card(ui, &r, s, &HashMap::new(), &[], &mut Vec::new())).content_size.y;
                });
                stops = s.stops.len();
            });
            out.textures_delta.clear();
            (tall, stops)
        };
        let ready = |reads: bool| {
            let ctx = Context::default();
            setup(&ctx);
            if reads {
                ctx.enable_accesskit();
            }
            (ctx, Notes { open: true, ..Default::default() })
        };
        let ((all, mut whole), (part, mut some)) = (ready(true), ready(false));
        let (mut a, mut b) = ((0.0, 0), (0.0, 0));
        for k in 0..5 {
            (a, b) = (draw(&all, &mut whole, k as f64, Vec::new()), draw(&part, &mut some, k as f64, Vec::new()));
        }
        assert_eq!(a.0, b.0, "as tall");
        assert!(a.0 > 4000.0 && b.1 * 3 < a.1, "{} stops of {} drawn", b.1, a.1);
        // Tab from the first to the last, and back: a tick and an arrow in 80 rows, a button and an arrow in 40, before
        // them the card's button and the bar.
        let step = |ctx: &Context, s: &mut Notes, at: f64, m: Modifiers| {
            draw(ctx, s, at, key(Key::Tab, false, m));
            draw(ctx, s, at + 0.5, Vec::new());
            ctx.memory(|m| m.focused())
        };
        for (n, m) in [(242, Modifiers::NONE), (241, Modifiers::SHIFT)] {
            let mut last = None;
            for k in 0..n {
                let (x, y) = (step(&all, &mut whole, 10.0 + k as f64, m), step(&part, &mut some, 10.0 + k as f64, m));
                assert!(x.is_some() && x == y && x != last, "press {k}: {x:?}, {y:?}");
                last = x;
            }
        }
    }

    /// «Похожие моды» opens the mod's page, and they are in sight there at once, in the smallest window too.
    #[test]
    fn similar_mods_are_in_sight() {
        let (root, mut app, _) = page("notes-similar", &["old:Bees", "old:Ants"], 560.0);
        let mut w = Window::new(&app.ctx.clone(), 900.0, 560.0);
        let r = app.report.as_mut().unwrap();
        for (it, id) in r.items.iter_mut().zip(["p-bees", "p-ants"]) {
            it.current = Some(model::Remote { project: id.into(), version: "1.0".into(), ..Default::default() });
            it.project = Some(model::Project { title: it.local.name.clone(), archived: true, ..Default::default() });
        }
        // Nothing is asked of Modrinth.
        app.care_sync();
        for id in ["p-bees", "p-ants"] {
            app.page_msg(crate::screens::mod_page::Msg::Info(id.into(), Ok(Box::new(crate::net::modrinth::PageInfo { id: id.into(), title: id.into(), body: "A line.\n\n".repeat(60), ..Default::default() }))));
            app.care_msg(crate::game::care::Msg::Similar(app.care.era, id.into(), Ok((0..5).map(|k| crate::net::modrinth::Hit { id: format!("h{k}"), title: format!("Hit {k}"), ..Default::default() }).collect())));
        }
        let t = click(&mut w, &mut app, Role::Button, &button(t!("care-similar"), "Bees"));
        assert!(app.page.shown.as_ref().is_some_and(|p| p.project == "p-bees" && p.back == Tab::Home));
        for name in [t!("care-similar"), "Hit 0".into(), "Hit 2".into()] {
            let b = node(&t, &name).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("«{name}»"));
            assert!(b.y0 >= 0.0 && b.y1 <= 560.0, "«{name}» is in sight: {b:?}");
        }
        app.close_page();
        click(&mut w, &mut app, Role::Button, &button(t!("common-more"), "Ants"));
        assert!(app.page.shown.as_ref().is_some_and(|p| p.project == "p-ants"));
        let _ = std::fs::remove_dir_all(root);
    }
}
