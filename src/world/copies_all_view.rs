//! «Копии миров» of «Место на диске», unfolded: every copy by worlds, those of worlds the game has no more in a block of
//! their own, picked and deleted for good after a question; and the same question for one copy, from a world's window.

use super::copies_all::{self, All, Group, Kept};
use super::copies_view::{self, DAY, when};
use crate::Msg;
use crate::apply::Fix;
use crate::game::space::GIB;
use crate::screens::space::{Event as Space, text_width};
use crate::ui::icons::{self, Icon};
use crate::ui::{GREEN, ORANGE, RED, Tip, Waiting, ago, hint, link_button, name_for_reader, pill, size_text, soft_button, tick, tinted, turning, undo_icon};
use eframe::egui::{self, Button, RichText};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The list's own state.
#[derive(Default)]
pub(crate) struct Copies {
    open: bool,
    show: bool, // opened from elsewhere: the page scrolls to it
    read: Option<Read>,
    reading: bool,
    stale: bool,   // to be read again
    focused: bool, // the window had the focus: a copy may be deleted in its folder while it had not
    picked: HashSet<PathBuf>,
    back: Option<Back>,
}

/// The question before a world the game has no more is put back.
struct Back {
    world: PathBuf, // where it goes
    name: String,
    copy: PathBuf,
    read: Option<copies_view::Read>,
    stale: bool,   // to be read (again)
    focused: bool, // the window had the focus: the world may appear, or the copy go, while it had not
}

/// What the background read for the list, and for that question.
pub(crate) enum Came {
    List(Read),
    World(PathBuf, copies_view::Read),
}

/// The copies, as read in the background.
pub(crate) struct Read {
    root: PathBuf,
    all: All,
    now: i64, // when, by the clock on the wall
}

fn now() -> i64 {
    let now = crate::time::now();
    now as i64 + crate::os::local_offset(now)
}

impl Copies {
    /// Something may have changed on the disk.
    pub(crate) fn look_again(&mut self) {
        self.stale = true;
    }

    pub(crate) fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open
    }

    /// Once after it was opened from elsewhere, when its row is drawn.
    pub(crate) fn take_show(&mut self) -> bool {
        std::mem::take(&mut self.show)
    }

    pub(crate) fn asking(&self) -> bool {
        self.back.is_some()
    }

    pub(crate) fn arrived(&mut self, came: Came) {
        let read = match came {
            Came::List(read) => read,
            Came::World(world, read) => {
                if let Some(b) = self.back.as_mut().filter(|b| b.world == world) {
                    b.read = Some(read);
                }
                return;
            }
        };
        self.reading = false;
        // What is no more is not picked, nor what may not go without it.
        let there: HashSet<&PathBuf> = read.all.groups.iter().flat_map(|g| &g.copies).map(|c| &c.goes).collect();
        self.picked.retain(|p| there.contains(p));
        read.all.groups.iter().for_each(|g| g.settle(&mut self.picked));
        self.read = Some(read);
    }

    fn wants(&mut self, root: &Path, focused: bool) -> bool {
        let back = !std::mem::replace(&mut self.focused, focused) && focused;
        if self.read.as_ref().is_some_and(|r| r.root != root) {
            (self.read, self.stale) = (None, true); // another game's
            self.picked.clear();
        }
        self.stale |= back || self.read.is_none() && !self.reading;
        let go = self.stale && !self.reading;
        if go {
            (self.stale, self.reading) = (false, true);
        }
        go
    }
}

/// What was pressed in the list.
enum Act {
    Delete,
    Extra,
    Clear,
    Back(Box<Back>),
}

impl crate::App {
    /// Opens the list, on the page «Место на диске».
    pub(crate) fn open_copies(&mut self) {
        (self.space.copies.open, self.space.copies.show) = (true, true);
        self.open_space();
    }

    /// The disk may hold other copies now: what shows them reads them again.
    pub(crate) fn copies_changed(&mut self) {
        self.space.copies.look_again();
        if let Some(w) = self.world.win.as_mut() {
            w.copies.look_again();
        }
    }

    /// The line under «Можно освободить», when the copies take more than a gigabyte.
    pub(crate) fn copies_line(&mut self, ui: &mut egui::Ui, size: u64) {
        if size <= GIB {
            return;
        }
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            icons::show(ui, Icon::Copy, 16.0, ui.visuals().weak_text_color());
            ui.label(RichText::new(t!("copies_all_view-also", size = solid(size))).weak());
            if link_button(ui, t!("copies_all_view-show")).clicked() {
                (self.space.copies.open, self.space.copies.show) = (true, true);
            }
        });
    }

    /// The list itself, under its row.
    pub(crate) fn copies_list(&mut self, ui: &mut egui::Ui) {
        let mut c = std::mem::take(&mut self.space.copies);
        if c.wants(&self.root, ui.input(|i| i.focused)) {
            let root = self.root.clone();
            self.spawn(move || Msg::Space(Space::Copies(Box::new(Came::List(Read { all: copies_all::read(&root), root, now: now() })))));
        }
        let gone = c.read.iter().flat_map(|r| &r.all.groups).filter(|g| !g.here);
        let busy: HashSet<String> = gone.filter(|g| self.world_job(&self.root.join("saves").join(&g.world)).is_some()).map(|g| g.world.clone()).collect();
        let mut act = None;
        ui.add_space(4.0);
        egui::Frame::new().fill(ui.visuals().panel_fill).corner_radius(10.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            match &c.read {
                Some(r) => list(ui, r, &busy, &mut c.picked, &mut act),
                None => crate::ui::waiting(ui, &t!("copies_view-reading")),
            }
        });
        if let (Some(act), Some(r)) = (act, &c.read) {
            match act {
                Act::Extra => c.picked = r.all.extra(),
                Act::Clear => c.picked.clear(),
                Act::Delete => self.copies_ask(&r.all.groups, &c.picked, r.now),
                Act::Back(back) => c.back = Some(*back),
            }
        }
        self.space.copies = c;
    }

    /// The question before a world the game has no more comes back, over the page; the same as in a world's window.
    pub(crate) fn copies_back_window(&mut self, ctx: &egui::Context) {
        let Some(b) = &mut self.space.copies.back else { return };
        let focused = ctx.input(|i| i.focused);
        let back = !std::mem::replace(&mut b.focused, focused) && focused;
        if std::mem::take(&mut b.stale) || back {
            let world = b.world.clone();
            self.spawn(move || {
                let read = copies_view::Read::of(&world);
                Msg::Space(Space::Copies(Box::new(Came::World(world, read))))
            });
        }
        let Some(b) = &self.space.copies.back else { return };
        let mc = self.report.as_ref().map_or("", |r| r.profile.mc.as_str());
        let Some(yes) = copies_view::back_window(ctx, &b.name, b.read.as_ref(), &b.copy, mc, self.play.running) else { return };
        if let Some(b) = self.space.copies.back.take().filter(|b| yes && b.world.starts_with(&self.root)) {
            self.space.again = true; // the disk is counted, and the list read, once more after it
            self.run_at(None, vec![Fix::WorldBack { copy: b.copy, world: crate::game::changes::name(&b.world) }]);
        }
    }

    /// Asks before the copies `picked` go for good.
    pub(super) fn copies_ask(&mut self, groups: &[Group], picked: &HashSet<PathBuf>, now: i64) {
        let q = question(groups, picked, now);
        if !q.fixes.is_empty() {
            self.space_ask(q.title, q.text, q.rows, q.fixes, t!("space-ask-go"), Some(Waiting::Worlds));
            self.space_ask_warn(q.warn, q.last);
        }
    }
}

/// The button that unfolds the list, and folds it.
pub(crate) fn fold(ui: &mut egui::Ui, open: bool) -> egui::Response {
    ui.button((icons::atom(if open { Icon::Up } else { Icon::Down }, 13.0), fold_words(open)))
}

pub(crate) fn fold_words(open: bool) -> String {
    if open { t!("copies_all_view-hide") } else { t!("copies_all_view-show") }
}

/// A size that does not break between its number and its unit.
fn solid(bytes: u64) -> String {
    size_text(bytes).replace(' ', "\u{a0}")
}

/// `left` and `right` on one line of at least `need` points; in a narrower window, or in larger letters, `right` goes
/// under `left`, `indent` points in.
fn sides(ui: &mut egui::Ui, need: f32, indent: f32, left: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui)) {
    if ui.available_width() >= need {
        crate::ui::sides(ui, left, right);
        return;
    }
    ui.horizontal(left);
    ui.horizontal(|ui| {
        ui.add_space(indent);
        ui.horizontal_wrapped(right);
    });
}

/// `busy`: worlds the queue already works on.
fn list(ui: &mut egui::Ui, r: &Read, busy: &HashSet<String>, picked: &mut HashSet<PathBuf>, act: &mut Option<Act>) {
    if r.all.groups.is_empty() {
        hint(ui, &t!("copies_all_view-none"));
    } else {
        hint(ui, &t!("copies_all_view-about"));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            // Nothing to pick: each world has only its newest one.
            if ui.add_enabled(!r.all.extra().is_empty(), Button::new((icons::atom(Icon::Choose, 14.0), t!("copies_all_view-extra")))).clicked() {
                *act = Some(Act::Extra);
            }
            if ui.add_enabled(!picked.is_empty(), Button::new(t!("common-bulk-clear"))).clicked() {
                *act = Some(Act::Clear);
            }
        });
        ui.add_space(2.0);
        let (count, delete) = (t!("common-bulk-picked", n = picked.len()), t!("copies_all_view-delete"));
        let size = r.all.groups.iter().flat_map(|g| &g.copies).filter(|c| picked.contains(&c.goes)).map(|c| c.size).sum();
        let size = if picked.is_empty() { String::new() } else { solid(size) };
        let body = egui::TextStyle::Body.resolve(ui.style());
        let need = [&count, &size, &delete].map(|t| text_width(ui, t, body.clone())).iter().sum::<f32>() + 90.0;
        sides(
            ui,
            need,
            0.0,
            |ui| {
                ui.label(RichText::new(count).strong());
                if !size.is_empty() {
                    ui.label(size);
                }
            },
            |ui| {
                if soft_button(ui, !picked.is_empty(), Some(Icon::Trash), &delete, RED).clicked() {
                    *act = Some(Act::Delete);
                }
            },
        );
        ui.add_space(2.0);
        ui.separator();
        for g in r.all.groups.iter().filter(|g| g.here) {
            group(ui, g, r.now, picked, |_, _, _| ());
        }
        if r.all.groups.iter().any(|g| !g.here) {
            ui.add_space(12.0);
            tinted(ui, *ORANGE, |ui| {
                ui.horizontal_top(|ui| {
                    icons::show(ui, Icon::Alert, 18.0, *ORANGE);
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(RichText::new(t!("copies_all_view-gone")).strong()).wrap());
                        hint(ui, &t!("copies_all_view-gone-text"));
                    });
                });
                for g in r.all.groups.iter().filter(|g| !g.here) {
                    group(ui, g, r.now, picked, |ui, c, when| {
                        if c.found.inside.is_none() {
                            return;
                        }
                        let b = turning(ui, |ui, k| ui.add_enabled(!busy.contains(&g.world), Button::new((undo_icon(14.0, k), t!("copies_view-back")))));
                        name_for_reader(&b, || t!("copies_all_view-back-name", world = &g.name, when = when));
                        if b.clicked() {
                            *act = Some(Act::Back(Box::new(Back { world: r.root.join("saves").join(&g.world), name: g.name.clone(), copy: c.found.path.clone(), read: None, stale: true, focused: true })));
                        }
                    });
                }
            });
        }
    }
    if r.all.rest > 0 {
        ui.add_space(10.0);
        hint(ui, &t!("copies_all_view-rest", size = solid(r.all.rest)));
    }
}

/// A world: its tick, which picks all of its copies that may go, and a row for each. `more`: what stands at a row's end,
/// given when the copy was made in words.
fn group(ui: &mut egui::Ui, g: &Group, now: i64, picked: &mut HashSet<PathBuf>, mut more: impl FnMut(&mut egui::Ui, &Kept, &str)) {
    ui.add_space(8.0);
    ui.push_id(&g.world, |ui| {
        ui.horizontal_wrapped(|ui| {
            let mut all = g.all_picked(picked);
            let mut any = HashSet::new();
            g.pick(&mut any, None);
            let t = ui.add_enabled_ui(!any.is_empty(), |ui| tick(ui, &mut all, RichText::new(&g.name).strong())).inner;
            name_for_reader(&t, || t!("copies_all_view-tick-world", world = &g.name));
            if t.changed() {
                if all { g.pick(picked, None) } else { g.copies.iter().for_each(|c| _ = picked.remove(&c.goes)) }
            }
            ui.label(RichText::new(t!("copies_all_view-head", n = g.copies.len(), size = solid(g.size()))).weak());
        });
        for c in &g.copies {
            row(ui, g, c, now, picked, &mut more);
        }
    });
}

/// One copy: its tick with when it was made, by whom, its marks, how big it is.
fn row(ui: &mut egui::Ui, g: &Group, c: &Kept, now: i64, picked: &mut HashSet<PathBuf>, more: &mut impl FnMut(&mut egui::Ui, &Kept, &str)) {
    let (days, time, date) = when(c.found.time, now);
    let title = t!("copies_view-when", days = days, time = time, when = &date);
    let can = g.may_go(c, picked);
    let (body, size) = (egui::TextStyle::Body.resolve(ui.style()), size_text(c.size));
    // The tick, its words, the size and the folder; «Вернуть…» with its icon and edges.
    let back = if !g.here && c.found.inside.is_some() { text_width(ui, &t!("copies_view-back"), body.clone()) + 50.0 } else { 0.0 };
    let need = 26.0 + 24.0 + text_width(ui, &title, body) + 12.0 + text_width(ui, &size, egui::TextStyle::Monospace.resolve(ui.style())) + 36.0 + back;
    ui.push_id(&c.goes, |ui| {
        sides(
            ui,
            need,
            26.0,
            |ui| {
                ui.add_space(26.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.horizontal_wrapped(|ui| {
                        let mut on = picked.contains(&c.goes);
                        let t = ui.add_enabled_ui(can, |ui| tick(ui, &mut on, RichText::new(&title))).inner;
                        name_for_reader(&t, || t!("copies_all_view-tick-copy", world = &g.name, when = &title));
                        if t.changed() {
                            if on { picked.insert(c.goes.clone()); } else { picked.remove(&c.goes); }
                            g.settle(picked);
                        }
                        let by = c.found.maker.name().map_or_else(|| if c.modivi { "Modivi".into() } else { t!("copies_all_view-game") }, str::to_string);
                        ui.add(egui::Label::new(RichText::new(by).weak()).extend());
                        marks(ui, g, c);
                    });
                    for line in notes(g, c, days) {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().interact_size.y = 0.0;
                            ui.add_space(24.0);
                            ui.add(egui::Label::new(RichText::new(line).small().weak()).wrap());
                        });
                    }
                });
            },
            |ui| {
                ui.label(RichText::new(size).monospace());
                let folder = crate::ui::bare_icon(ui, Icon::Folder).tip(t!("copies_view-folder"));
                name_for_reader(&folder, || t!("copies_all_view-folder-name", world = &g.name, when = &title));
                if folder.clicked() {
                    crate::os::reveal(&c.found.path);
                }
                more(ui, c, &title);
            },
        );
    });
}

fn marks(ui: &mut egui::Ui, g: &Group, c: &Kept) {
    // A pill does not know that it is too wide for the rest of the line.
    let line = |ui: &mut egui::Ui, text: &str| {
        if ui.available_size_before_wrap().x < text_width(ui, text, egui::FontId::proportional(12.5)) + 16.0 {
            ui.end_row();
        }
    };
    let soft = |ui: &mut egui::Ui, text: String, color: egui::Color32| {
        line(ui, &text);
        pill(ui, &text, color.gamma_multiply(0.16), color);
    };
    if c.found.inside.is_none() {
        soft(ui, t!("copies_all_view-broken"), *ORANGE);
    } else if g.newest().is_some_and(|n| n.goes == c.goes) {
        let one = g.copies.iter().filter(|c| c.found.inside.is_some()).count() == 1;
        match (one, g.here) {
            (true, false) => soft(ui, t!("copies_all_view-only"), *ORANGE),
            (true, true) => soft(ui, t!("copies_all_view-only"), *GREEN),
            _ => soft(ui, t!("copies_all_view-newest"), *GREEN),
        }
    }
    if let Some(mc) = &c.before {
        let (fill, ink) = (ui.visuals().widgets.inactive.weak_bg_fill, ui.visuals().text_color());
        let text = t!("copies_all_view-before", mc = mc);
        line(ui, &text);
        ui.scope(|ui| pill(ui, &text, fill, ink)).response.tip(t!("copies_all_view-before.tip", mc = mc));
    }
}

/// The small lines under a copy.
fn notes(g: &Group, c: &Kept, days: i64) -> Vec<String> {
    let mut out = Vec::new();
    if c.found.inside.is_none() {
        out.push(t!("copies_view-broken"));
    }
    let more = (c.more > 0).then(|| t!("copies_all_view-more", n = c.more));
    let old = (days > 300).then(|| ago((days * DAY) as u64)); // the date is said without its year
    let facts: Vec<String> = more.into_iter().chain(old).collect();
    if !facts.is_empty() {
        out.push(facts.join(" · "));
    }
    if g.stuck(c) {
        out.push(t!("copies_all_view-sealed"));
    } else if !g.may_go(c, &HashSet::new()) {
        out.push(t!("copies_all_view-grows"));
    }
    out
}

/// What is asked before copies go for good.
#[derive(Default)]
struct Question {
    title: String,
    text: String,
    warn: Vec<(String, String)>, // a headline, if any, and what it says
    rows: Vec<(String, String, u64)>,
    fixes: Vec<Fix>,
    last: bool, // a world goes for good with them: the wait cannot be switched off
}

fn question(groups: &[Group], picked: &HashSet<PathBuf>, now: i64) -> Question {
    let going: Vec<(&Group, Vec<&Kept>)> = groups.iter().map(|g| (g, g.going(picked))).filter(|(_, c)| !c.is_empty()).collect();
    let all = || going.iter().flat_map(|(_, c)| c);
    let (n, size) = (all().count(), solid(all().map(|c| c.size).sum()));
    let date = |c: &Kept| when(c.found.time, now);
    let left = |g: &Group| g.copies.iter().find(|c| c.found.inside.is_some() && !picked.contains(&c.goes)).map(|c| (date(c), g.newest().is_some_and(|n| n.goes == c.goes)));
    // The last whole copy of a world the game has no more.
    let lost: Vec<&Group> = going.iter().map(|x| x.0).filter(|g| !g.here && g.newest().is_some() && left(g).is_none()).collect();
    let mut q = Question { last: !lost.is_empty(), fixes: all().map(|c| Fix::Clean(c.clean())).collect(), ..Default::default() };
    match (&going[..], &lost[..]) {
        ([(g, copies)], [_]) => {
            q.title = t!("copies_all_view-ask-last", n = n, world = &g.name);
            q.warn.push((t!("copies_all_view-ask-gone"), t!("copies_all_view-ask-gone-text", n = n, when = date(copies[0]).2, size = size)));
        }
        ([(g, copies)], _) if copies.len() == 1 => {
            q.title = t!("copies_all_view-ask-one", world = &g.name, size = size);
            q.text = t!("copies_all_view-ask-text", n = 1);
            if left(g).is_none() && copies[0].found.inside.is_some() {
                q.warn.push((String::new(), t!("copies_all_view-ask-only")));
            }
        }
        _ => {
            q.title = t!("copies_all_view-ask", n = n, size = size);
            q.text = t!("copies_all_view-ask-text", n = n);
            if !lost.is_empty() {
                let names: Vec<String> = lost.iter().map(|g| t!("common-quote", text = &g.name)).collect();
                q.warn.push((String::new(), t!("copies_all_view-ask-gone-many", n = names.len(), names = names.join(&t!("common-list-sep")))));
            }
        }
    }
    for (g, copies) in &going {
        for c in copies.iter().filter(|_| g.here) {
            if let Some(mc) = &c.before {
                q.warn.push((String::new(), t!("copies_all_view-ask-before", world = &g.name, when = date(c).2, mc = mc)));
            }
        }
    }
    if all().any(|c| c.found.maker == super::copies::Maker::Ftb3) {
        q.warn.push((String::new(), t!("copies_all_view-ask-ftb3")));
    }
    if n > 1 && lost.len() != going.len() || going.len() > 1 {
        q.rows = going
            .iter()
            .map(|(g, copies)| {
                let stays = match left(g) {
                    Some(((days, time, when), true)) => t!("copies_all_view-ask-newest", days = days, time = time, when = when),
                    Some(((days, time, when), false)) => t!("copies_all_view-ask-older", days = days, time = time, when = when),
                    None => t!("copies_all_view-ask-nothing"),
                };
                (t!("copies_all_view-ask-row", world = &g.name, n = copies.len()), stays, copies.iter().map(|c| c.size).sum())
            })
            .collect();
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{Window, node};
    use crate::world::copies::{Found, Inside, Maker};
    use crate::world::nbt::write::{V, file, gzip};
    use egui::accesskit::{Action, ActionRequest, TreeId, TreeUpdate};
    use std::fs;

    const NOW: i64 = 1_798_000_000; // 23 December 2026, 04:26

    fn kept(world: &str, days: i64, maker: Maker, whole: bool, before: Option<&str>) -> Kept {
        let path = PathBuf::from(format!("backups/{world}-{days}-{maker:?}.zip"));
        let inside = whole.then_some(Inside { version: None, unpacked: 1, same: false });
        Kept::made(Found { world: world.into(), path: path.clone(), maker, time: NOW - days * DAY, size: 1 << 30, inside }, before)
    }

    fn of(world: &str, here: bool, copies: Vec<Kept>) -> Group {
        Group::made(world, here, copies)
    }

    fn all(groups: &[&Group]) -> HashSet<PathBuf> {
        groups.iter().flat_map(|g| &g.copies).map(|c| c.goes.clone()).collect()
    }

    /// What the question says: of several worlds, of one copy, of the last one, of a world the game has no more.
    #[test]
    fn the_question_in_words() {
        crate::i18n::set("ru");
        let g = |w, m| kept(w, m, Maker::Game, true, None);
        let island = of("Остров", true, vec![g("Остров", 0), g("Остров", 1), kept("Остров", 3, Maker::Game, true, Some("26.4"))]);
        let base = of("База", true, vec![g("База", 1), g("База", 2)]);
        let castle = of("Замок", false, vec![g("Замок", 100)]);
        let worlds = [island.clone(), base.clone(), castle.clone()];
        let ask = |picked: HashSet<PathBuf>| question(&worlds, &picked, NOW);
        let warned = |q: &Question, text: &str| q.warn.iter().any(|w| w.1.contains(text));

        let mut extra = all(&[&island, &base]);
        extra.remove(&island.copies[0].goes);
        extra.remove(&base.copies[0].goes);
        let q = ask(extra.clone());
        assert_eq!(q.title.replace('\u{a0}', " "), "Удалить навсегда 3 копии миров — 3,0 ГБ?");
        assert_eq!(q.rows.iter().map(|r| (r.0.as_str(), r.1.as_str(), r.2 >> 30)).collect::<Vec<_>>(), [("Остров: 2 копии", "Останется самая новая: сегодня, 04:26.", 2), ("База: 1 копия", "Останется самая новая: вчера, 04:26.", 1)]);
        assert!(q.fixes.len() == 3 && !q.last && warned(&q, "до перехода на 26.4") && q.warn.len() == 1);

        // The newest goes, an older one stays: it is not called the newest one of all.
        let q = ask([island.copies[0].goes.clone()].into());
        assert!(q.title.starts_with("Удалить навсегда копию мира «Остров»") && q.rows.is_empty() && q.warn.is_empty());
        let q = ask([island.copies[0].goes.clone(), island.copies[1].goes.clone()].into());
        assert_eq!(q.rows[0].1, "Самая новая из оставшихся: 20 декабря, 04:26.");

        let q = ask(all(&[&castle]));
        assert_eq!((q.title.as_str(), q.last), ("Удалить навсегда последнюю копию мира «Замок»?", true));
        assert!(q.warn[0].0 == "Этого мира в игре уже нет" && warned(&q, "вернуть мир будет неоткуда") && q.rows.is_empty());
        let q = ask(all(&[&castle, &base]));
        assert!(q.last && warned(&q, "Мира «Замок» в игре уже нет") && q.rows.iter().all(|r| r.1 == "Копий этого мира не останется."));

        // The only copy of a world of the game; a broken one says nothing of it, being no copy to go back to.
        let one = |whole| [of("Дом", true, vec![kept("Дом", 4, Maker::Ftb3, whole, None)])];
        let q = question(&one(true), &all(&[&one(true)[0]]), NOW);
        assert!(!q.last && warned(&q, "Других копий этого мира нет") && warned(&q, "FTB Backups 3"));
        let q = question(&one(false), &all(&[&one(false)[0]]), NOW);
        assert!(!warned(&q, "Других копий"));
        let gone = [of("Дом", false, vec![kept("Дом", 4, Maker::Game, false, None)])];
        assert!(!question(&gone, &all(&[&gone[0]]), NOW).last, "nothing to lose in a broken one");
        assert!(question(&worlds, &HashSet::new(), NOW).fixes.is_empty());
    }

    /// The list keeps inside its card at any width, in the longest words too.
    #[test]
    fn the_list_fits() {
        let g = |w, m| kept(w, m, Maker::Textile, true, Some("26.4"));
        let all = All { groups: vec![of("Остров", true, vec![g("Остров", 0), g("Остров", 1)]), of("Замок", false, vec![g("Замок", 100), kept("Замок", 400, Maker::Game, false, None)])], rest: 5 << 30 };
        let r = Read { root: PathBuf::new(), all, now: NOW };
        crate::i18n::set("ru");
        for wide in [230.0, 300.0, 380.0, 460.0, 700.0] {
            let (ctx, mut over) = (egui::Context::default(), 0.0);
            let mut out = ctx.run_ui(Default::default(), |ui| {
                ui.set_max_width(wide);
                let edge = ui.max_rect();
                list(ui, &r, &HashSet::new(), &mut HashSet::new(), &mut None);
                over = (ui.min_rect().right() - edge.right()).max(edge.left() - ui.min_rect().left());
            });
            out.textures_delta.clear();
            assert!(over <= 0.5, "{over} points too wide in {wide}");
        }
    }

    fn press(w: &mut Window, app: &mut crate::App, name: &str) -> TreeUpdate {
        let t = w.settle(app);
        let id = t.nodes.iter().find(|(_, n)| n.label() == Some(name)).unwrap_or_else(|| panic!("no «{name}»")).0;
        w.draw_with(app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]);
        w.settle(app)
    }

    fn copy(root: &Path, day: u32, world: &str) -> PathBuf {
        let level = gzip(&file(V::C(vec![("Data", V::C(vec![("LevelName", V::S(world))]))])));
        let path = root.join(format!("backups/2026-12-{day:02}_10-00-00_{world}.zip"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut z = zip::ZipWriter::new(fs::File::create(&path).unwrap());
        z.start_file(format!("{world}/level.dat"), zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut z, &level).unwrap();
        z.finish().unwrap();
        path
    }

    fn app(name: &str) -> (PathBuf, crate::App, Window) {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder(name);
        let world = crate::testkit::world(&root, "Остров", "26.3", 5, 100);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let p = crate::testkit::fabric_game();
        (app.profiles, app.sel) = (vec![p.clone()], 0);
        app.report = Some(crate::game::model::Report { profile: p, worlds: vec![world], online: Some(String::new()), ..Default::default() });
        app.play.probed = 1e9; // the game is as the test says
        (root, app, Window::new(&ctx, 1000.0, 2400.0))
    }

    fn off(t: &TreeUpdate, name: &str) -> bool {
        node(t, name).unwrap_or_else(|| panic!("no «{name}»")).is_disabled()
    }

    /// The list opens with nothing picked; the quick pick, the question, and what was asked about goes through the queue.
    #[test]
    fn from_the_list_to_the_disk() {
        let (root, mut app, mut w) = app("copies-list");
        let (a, b, gone) = (copy(&root, 1, "Остров"), copy(&root, 2, "Остров"), copy(&root, 3, "Замок"));
        app.space_counted();
        assert!(node(&w.settle(&mut app), &t!("copies_all_view-about")).is_none());
        press(&mut w, &mut app, &t!("copies_all_view-show"));
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_all_view-about")).is_some());
        assert!(off(&t, &t!("copies_all_view-delete")) && app.space.copies.picked.is_empty());
        assert!(node(&t, &t!("copies_all_view-gone")).is_some());
        press(&mut w, &mut app, &t!("copies_all_view-extra"));
        assert_eq!(app.space.copies.picked, [a.clone()].into());
        // The world's tick picks the rest of its copies, and takes them all off.
        let tick = t!("copies_all_view-tick-world", world = "Остров");
        press(&mut w, &mut app, &tick);
        assert_eq!(app.space.copies.picked.len(), 2);
        press(&mut w, &mut app, &tick);
        assert!(app.space.copies.picked.is_empty());
        press(&mut w, &mut app, &t!("copies_all_view-extra"));

        crate::testkit::read_in_order(&mut w, &mut app, &t!("copies_all_view-delete"));

        // While the game is open the question does not let it go.
        app.play.running = true;
        press(&mut w, &mut app, &t!("copies_all_view-delete"));
        w.later(5.0);
        assert!(off(&w.settle(&mut app), &t!("space-ask-go")));
        app.play.running = false;
        press(&mut w, &mut app, &t!("space-ask-go"));
        w.until(&mut app, 20.0, |_| !a.exists());
        assert!(!a.exists() && b.is_file() && gone.is_file());
        // The list is read again: what is gone is not picked.
        let t = w.until(&mut app, 20.0, |t| off(t, &t!("copies_all_view-delete")));
        assert!(off(&t, &t!("copies_all_view-delete")));
        assert!(crate::game::changes::batches(&root).is_empty());

        // The last copy of a world the game has no more: it waits though its kind does not, and has no tick to stop that.
        app.waits.set(Waiting::Worlds, false);
        press(&mut w, &mut app, &t!("copies_all_view-tick-world", world = "Замок"));
        let t = press(&mut w, &mut app, &t!("copies_all_view-delete"));
        assert!(node(&t, &t!("ui-wait-skip")).is_none() && node(&t, &t!("space-ask-go")).is_none_or(|n| n.is_disabled()));
        press(&mut w, &mut app, &t!("common-cancel"));
        assert!(gone.is_file());
        let _ = fs::remove_dir_all(&root);
    }

    /// A world the game has no more is put back from the list, taken out again by «Что менял Modivi», and asked about as
    /// any other once a folder called so has appeared.
    #[test]
    fn a_gone_world_comes_back() {
        let (root, mut app, mut w) = app("copies-gone");
        let (copy, broken) = (copy(&root, 3, "Замок"), root.join("backups/2026-12-04_10-00-00_Замок.zip"));
        fs::write(&broken, b"half a zip").unwrap();
        app.space_counted();
        app.open_copies();
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_all_view-gone")).is_some());
        let backs: Vec<String> = t.nodes.iter().filter_map(|(_, n)| n.label().filter(|l| l.starts_with("Вернуть мир"))).map(str::to_string).collect();
        assert_eq!(backs.len(), 1, "nothing to put back from the broken one: {backs:?}");
        press(&mut w, &mut app, &backs[0]);
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_view-ask-go")).is_some());
        for text in [t!("copies_view-ask", world = "Замок"), t!("copies_view-ask-gone"), t!("copies_view-ask-appears")] {
            assert!(node(&t, &text).is_some(), "{text}");
        }
        assert!(node(&t, &t!("copies_view-ask-backup")).is_none());
        press(&mut w, &mut app, &t!("copies_view-ask-go"));
        let level = root.join("saves/Замок/level.dat");
        let t = w.until(&mut app, 20.0, |t| level.is_file() && node(t, &t!("copies_all_view-gone")).is_none() && node(t, &t!("copies_all_view-about")).is_some());
        assert!(level.is_file() && copy.is_file() && node(&t, &t!("copies_all_view-gone")).is_none(), "among the worlds of the game now");
        assert!(!t.nodes.iter().any(|(_, n)| n.label().is_some_and(|l| l.starts_with("Вернуть мир"))));

        // The history takes it out again, into the backup.
        let b = crate::game::changes::batches(&root);
        assert_eq!(b.len(), 1);
        crate::game::changes::restore(&root, &b[0].path, "undo").unwrap();
        assert!(!level.exists() && copy.is_file());

        // Asked again; the folder appears while the player looks elsewhere.
        app.copies_changed();
        w.until(&mut app, 20.0, |t| node(t, &backs[0]).is_some());
        press(&mut w, &mut app, &backs[0]);
        w.until(&mut app, 20.0, |t| node(t, &t!("copies_view-ask-appears")).is_some());
        crate::testkit::world(&root, "Замок", "26.3", 5, 100);
        app.space.copies.back.as_mut().unwrap().focused = false;
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_view-ask-backup")).is_some());
        assert!(node(&t, &t!("copies_view-ask-backup")).is_some() && node(&t, &t!("copies_view-ask-gone")).is_none());
        press(&mut w, &mut app, &t!("copies_view-ask-go"));
        let region = root.join("saves/Замок/region/r.0.0.mca"); // the one that appeared has it, the copy has not
        let kept = || crate::game::changes::batches(&root).iter().any(|b| b.path.join("saves/Замок/region/r.0.0.mca").is_file());
        let done = || level.is_file() && !region.exists() && kept();
        w.until(&mut app, 20.0, |_| done());
        assert!(done(), "what appeared is whole in the backup: {:?} {:?}", app.log, app.queue.tasks.iter().map(|t| t.done.len()).collect::<Vec<_>>());
        let _ = fs::remove_dir_all(&root);
    }

    /// The bin of the tab «Копии» asks the same; the link there opens the list.
    #[test]
    fn from_the_tab() {
        let (root, mut app, mut w) = app("copies-bin");
        let (a, b) = (copy(&root, 1, "Остров"), copy(&root, 2, "Остров"));
        let odd = root.join("backups/мой мир.zip"); // the player's own: it can be put back, not deleted
        fs::copy(&a, &odd).unwrap();
        app.space_counted();
        app.open_world(&root.join("saves/Остров"));
        press(&mut w, &mut app, &t!("world-tab-copies"));
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_view-note")).is_some());
        let bins: Vec<String> = t.nodes.iter().filter_map(|(_, n)| n.label().filter(|l| l.starts_with("Удалить копию"))).map(str::to_string).collect();
        let backs = t.nodes.iter().filter(|(_, n)| n.label().is_some_and(|l| l.starts_with("Вернуть мир из копии"))).count();
        assert_eq!((bins.len(), backs), (2, 3), "{bins:?}");
        press(&mut w, &mut app, bins.iter().find(|l| l.contains("1 декабря")).unwrap());
        w.later(5.0);
        press(&mut w, &mut app, &t!("space-ask-go"));
        w.until(&mut app, 20.0, |_| !a.exists());
        assert!(!a.exists() && b.is_file() && odd.is_file());
        let t = w.until(&mut app, 20.0, |t| t.nodes.iter().filter(|(_, n)| n.label().is_some_and(|l| l.starts_with("Удалить копию"))).count() == 1);
        assert!(node(&t, &t!("copies_view-note")).is_some(), "the world's window stays");
        press(&mut w, &mut app, &t!("copies_view-note.link"));
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_all_view-about")).is_some());
        assert!(node(&t, &t!("copies_all_view-about")).is_some() && !app.world.is_open());
        let _ = fs::remove_dir_all(&root);
    }
}
