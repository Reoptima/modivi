//! «Копии» of a world's window: a copy made now, the copies there are, and the question before the world goes back to one.

use super::Win;
use crate::apply::Fix;
use crate::game::changes;
use crate::queue::{Sort, State, Task, Wait};
use crate::ui::icons::{self, Icon};
use crate::ui::{ACCENT, BLUE, GRAY, GREEN, ORANGE, Tip, card, dialog, green_button, hint, icon_button, in_order, link_button, name_for_reader, pill, point, primary, size_text, tinted, turning, undo_icon};
use crate::world::copies::{self, Found, Here, Inside};
use crate::world::copies_all::{self, Group};
use eframe::egui::{self, Button, Color32, RichText, vec2};
use std::path::{Path, PathBuf};

pub(super) const DAY: i64 = 86_400;

/// The tab's own state.
#[derive(Default)]
pub(super) struct Copies {
    read: Option<Read>, // none: not read yet
    reading: bool,
    stale: bool, // to be read (again)
    ask: Option<PathBuf>, // the copy the question is about
    focused: bool, // the window had the focus: a copy may be deleted in its folder while it had not
    busy: bool, // the queue worked on this world
}

/// The world, its copies and the room for one more, as read in the background.
pub struct Read {
    here: Here,
    gone: bool, // the game has no such world: only its copies are left
    found: Vec<Found>,
    kept: Option<Group>, // the same copies, those that can be deleted here
    free: Option<u64>,
    now: i64, // when, by the clock on the wall
}

impl Read {
    pub(super) fn of(world: &Path) -> Read {
        let name = crate::game::changes::name(world);
        let root = world.parent().and_then(Path::parent).unwrap_or(world);
        let now = crate::time::now();
        Read {
            gone: !world.join("level.dat").is_file(),
            here: copies::here(root, &name),
            kept: copies_all::read(root).groups.into_iter().find(|g| g.world == name),
            found: copies::list(root, &[name]),
            free: crate::os::free_space(root),
            now: now as i64 + crate::os::local_offset(now),
        }
    }

    /// How much is lacking for `need` bytes.
    fn lack(&self, need: u64) -> Option<u64> {
        copies::lack(self.free, need)
    }
}

impl Copies {
    /// Something may have changed on the disk.
    pub fn look_again(&mut self) {
        self.stale = true;
    }

    pub fn arrived(&mut self, read: Read) {
        (self.read, self.reading) = (Some(read), false);
    }

    /// Whether the copies are to be read now; asked each frame while the tab is shown. `busy`: the queue works on this
    /// world, which ends with another copy or another world.
    pub fn wants(&mut self, focused: bool, busy: bool) -> bool {
        let back = !std::mem::replace(&mut self.focused, focused) && focused;
        let ended = std::mem::replace(&mut self.busy, busy) && !busy;
        self.stale |= back || ended || self.read.is_none() && !self.reading;
        let go = self.stale && !self.reading;
        if go {
            (self.stale, self.reading) = (false, true);
        }
        go
    }

    pub fn asking(&self) -> bool {
        self.ask.is_some()
    }
}

/// What the queue does with this world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Job {
    Waits,          // for the tasks before it
    Paused,         // the queue is: it goes on from the page behind this window
    Game,           // for the game to close
    Starts,         // how much there is to do is being counted
    Copy(u64, u64), // bytes done, of all
    Back(u64, u64),
}

pub(super) enum Act {
    Copy,
    Back(PathBuf),
    Drop(Group, PathBuf, i64), // delete this copy of the group for good; when they were read
    List,          // the list of all worlds' copies
    Stop,
    Space, // «Место на диске»
}

pub(super) fn tab(ui: &mut egui::Ui, w: &mut Win, job: Option<Job>, running: bool) -> Option<Act> {
    if !w.own {
        // The backup and the history are the game shown's.
        hint(ui, &t!("copies_view-elsewhere"));
        return None;
    }
    let mut act = None;
    match job {
        Some(job) => working(ui, job, &mut act),
        None => offer(ui, w.copies.read.as_ref(), running, &mut act),
    }
    ui.add_space(8.0);
    let Some(read) = &w.copies.read else {
        crate::ui::waiting(ui, &t!("copies_view-reading"));
        return act;
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(t!("copies_view-list")).strong());
        if !read.found.is_empty() {
            ui.label(RichText::new(read.found.len().to_string()).weak());
        }
    });
    if read.found.is_empty() {
        hint(ui, &t!("copies_view-none"));
        return act;
    }
    for f in &read.found {
        match row(ui, f, read, job.is_none()) {
            Some(Act::Back(copy)) => w.copies.ask = Some(copy),
            other => act = other.or(act),
        }
    }
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        hint(ui, &t!("copies_view-note"));
        if link_button(ui, t!("copies_view-note.link")).clicked() {
            act = Some(Act::List);
        }
    });
    act
}

impl crate::App {
    /// The task that copies `world` or puts it back, not done yet; with it, whether it is put back.
    fn world_task(&self, world: &Path) -> Option<(&Task, bool)> {
        let (root, name) = (world.parent()?.parent()?, changes::name(world));
        self.queue.tasks.iter().filter(|t| t.active() && t.game.at.is_none() && t.game.root == root).find_map(|t| {
            let of = t.fixes.iter().find(|f| matches!(f, Fix::CopyWorld { world } | Fix::WorldBack { world, .. } if *world == name))?;
            (!t.done.iter().any(|(f, _)| f == of)).then_some((t, matches!(of, Fix::WorldBack { .. })))
        })
    }

    /// What the queue does with `world` now.
    pub(super) fn world_job(&self, world: &Path) -> Option<Job> {
        let ((t, back), name) = (self.world_task(world)?, changes::name(world));
        Some(match t.files.iter().find(|f| f.file == name && f.sort != Sort::File) {
            _ if t.state != State::Runs => if self.queue.paused { Job::Paused } else { Job::Waits },
            _ if t.wait == Wait::Game => Job::Game,
            Some(f) if f.got > 0 => if back { Job::Back(f.got, f.size) } else { Job::Copy(f.got, f.size) },
            _ if t.fixes.len() > 1 => Job::Waits, // the other worlds of a move go first
            _ => Job::Starts,
        })
    }

    /// Does what was pressed in the tab. True: the world's window closes.
    pub(super) fn world_copies(&mut self, world: &Path, act: Option<Act>) -> bool {
        let name = changes::name(world);
        match act {
            Some(Act::Copy) => self.run_at(None, vec![Fix::CopyWorld { world: name }]),
            Some(Act::Back(copy)) => self.run_at(None, vec![Fix::WorldBack { copy, world: name }]),
            Some(Act::Drop(group, copy, now)) => self.copies_ask(&[group], &[copy].into(), now),
            Some(Act::List) => {
                self.open_copies();
                return true;
            }
            Some(Act::Stop) => {
                if let Some(id) = self.world_task(world).map(|(t, _)| t.id) {
                    self.queue.stop(id);
                    self.queue_forget();
                }
            }
            Some(Act::Space) => {
                self.open_space();
                return true;
            }
            None => {}
        }
        false
    }
}

/// The head of the tab's card: an icon, a line in bold, grey lines under it, a button on the right.
fn head(ui: &mut egui::Ui, icon: (Icon, Color32), title: &str, lines: impl FnOnce(&mut egui::Ui), button: impl FnOnce(&mut egui::Ui)) {
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            icons::show(ui, icon.0, 24.0, icon.1);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(egui::Label::new(RichText::new(title).strong().size(17.0)).wrap());
                lines(ui);
            });
        },
        button,
    );
}

/// «Скопировать мир сейчас».
fn offer(ui: &mut egui::Ui, read: Option<&Read>, running: bool, act: &mut Option<Act>) {
    let need = read.and_then(|r| r.here.size.as_ref().ok()).copied();
    let lack = need.and_then(|n| read?.lack(n));
    let line = |ui: &mut egui::Ui, text: String, bad: bool| {
        let text = RichText::new(text);
        ui.add(egui::Label::new(if bad { text.color(*ORANGE) } else { text.weak() }).wrap());
    };
    card(ui, |ui| {
        head(
            ui,
            (Icon::Copy, *GREEN),
            &t!("copies_view-make"),
            |ui| {
                line(ui, t!("copies_view-make-where"), false);
                match (read, need) {
                    _ if running => line(ui, t!("copies_view-make-game"), true),
                    (Some(Read { here: Here { size: Err(e), .. }, .. }), _) => line(ui, t!("copies_view-make-cannot", error = crate::fault::told(e)), true),
                    (Some(r), Some(need)) => match (lack, r.free) {
                        (Some(lack), Some(free)) => line(ui, t!("copies_view-short", need = size_text(need), free = size_text(free), lack = size_text(lack)), true),
                        (_, Some(free)) => line(ui, t!("copies_view-make-room", need = size_text(need), free = size_text(free)), false),
                        _ => line(ui, t!("copies_view-make-need", need = size_text(need)), false),
                    },
                    _ => line(ui, t!("space-counting"), false),
                }
            },
            |ui| {
                if lack.is_some() && !running {
                    if ui.add(Button::new((icons::atom(Icon::Disk, 15.0), t!("world-tab-space"))).min_size(vec2(0.0, 34.0))).clicked() {
                        *act = Some(Act::Space);
                    }
                } else if ui.add_enabled(need.is_some() && !running, green_button(Icon::Copy, 15.0, t!("copies_view-make-go")).min_size(vec2(0.0, 34.0))).clicked() {
                    *act = Some(Act::Copy);
                }
            },
        );
    });
}

/// A copy being made, or the world being put back.
fn working(ui: &mut egui::Ui, job: Job, act: &mut Option<Act>) {
    let (title, note, part) = match job {
        Job::Waits => (t!("copies_view-waits"), String::new(), None),
        Job::Paused => (t!("copies_view-paused"), t!("copies_view-paused-note"), None),
        Job::Starts => (t!("copies_view-starts"), String::new(), None),
        Job::Game => (t!("copies_view-waits-game"), String::new(), None),
        // The last tenth of the bytes is the check of the copy (`copies::make`).
        Job::Copy(got, all) if all > 0 && got >= all / 10 * 9 => (t!("copies_view-checking"), t!("copies_view-copying-note"), Some((got, all))),
        Job::Copy(got, all) => (t!("copies_view-copying", got = size_text(got), all = size_text(all)), t!("copies_view-copying-note"), Some((got, all))),
        Job::Back(got, all) => (t!("copies_view-putting", got = size_text(got), all = size_text(all)), t!("copies_view-putting-note"), Some((got, all))),
    };
    let color = if job == Job::Game { *ORANGE } else { *BLUE };
    let icon = if matches!(job, Job::Back(..)) { Icon::Undo } else { Icon::Copy };
    tinted(ui, color, |ui| {
        head(
            ui,
            (icon, color),
            &title,
            |ui| {
                if !note.is_empty() {
                    ui.add(egui::Label::new(RichText::new(note).weak()).wrap());
                }
            },
            |ui| {
                if ui.add(Button::new(t!("common-stop")).min_size(vec2(0.0, 34.0))).clicked() {
                    *act = Some(Act::Stop);
                }
            },
        );
        if let Some((got, all)) = part {
            ui.add_space(6.0);
            let id = ui.scope_id().with("copying");
            crate::screens::queue::progress(ui, id, got as f32 / all.max(1) as f32, color, &title, false);
        }
    });
}

/// How many days ago `time` was, the day and the time in words: today and yesterday are said so.
pub(super) fn when(time: i64, now: i64) -> (i64, String, String) {
    let text = crate::game::crash::time_text(time);
    let clock = text.get(11..16).unwrap_or_default().to_string();
    (now.div_euclid(DAY) - time.div_euclid(DAY), clock, crate::game::crash::when(&text))
}

/// "Minecraft 26.3 · 1,1 ГБ": what is known of it.
fn facts(version: Option<&str>, size: Option<u64>) -> String {
    [version.map(|v| format!("Minecraft {v}")), size.map(size_text)].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// A copy in the list, and what was pressed in it.
fn row(ui: &mut egui::Ui, f: &Found, read: &Read, free: bool) -> Option<Act> {
    let mut act = None;
    let (days, time, date) = when(f.time, read.now);
    let title = t!("copies_view-when", days = days, time = time, when = &date);
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 9)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                let weak = ui.visuals().weak_text_color();
                let (icon, color) = if f.inside.is_some() { (Icon::Clock, weak) } else { (Icon::Alert, *ORANGE) };
                icons::show(ui, icon, 19.0, color);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&title).strong());
                        if let Some(by) = f.maker.name() {
                            pill(ui, by, ui.visuals().widgets.inactive.weak_bg_fill, ui.visuals().text_color());
                        }
                    });
                    let mut sub = match &f.inside {
                        Some(i) => facts(i.version.as_deref(), Some(f.size)),
                        None => t!("copies_view-broken"),
                    };
                    if days > 300 {
                        // The date is said without its year.
                        sub = format!("{sub} · {}", crate::ui::ago((days * DAY) as u64));
                    }
                    ui.add(egui::Label::new(RichText::new(sub).small().color(color)).wrap());
                });
            },
            |ui| {
                in_order(ui, |ui| {
                    let folder = icon_button(ui, Icon::Folder).tip(t!("copies_view-folder"));
                    name_for_reader(&folder, || t!("copies_view-folder-name", when = &date));
                    if folder.clicked() {
                        crate::os::reveal(&f.path);
                    }
                    // A zip the player keeps there under a name of its own is not deleted here.
                    if let Some((g, c)) = read.kept.as_ref().and_then(|g| Some((g, g.copies.iter().find(|c| c.found.path == f.path)?))) {
                        let can = g.may_go(c, &Default::default());
                        let bin = ui.add_enabled_ui(can, |ui| icon_button(ui, Icon::Trash)).inner;
                        name_for_reader(&bin, || t!("copies_view-drop-name", when = &date));
                        let bin = if can { bin.tip(t!("copies_view-drop")) } else { bin.on_disabled_hover_text(if g.stuck(c) { t!("copies_all_view-sealed") } else { t!("copies_all_view-grows") }) };
                        if bin.clicked() {
                            act = Some(Act::Drop(g.clone(), c.goes.clone(), read.now));
                        }
                    }
                    if f.inside.is_some() {
                        let b = turning(ui, |ui, k| ui.add_enabled(free, Button::new((undo_icon(15.0, k), t!("copies_view-back"))).min_size(vec2(0.0, 32.0))));
                        name_for_reader(&b, || t!("copies_view-back-name", when = &date));
                        if b.clicked() {
                            act = Some(Act::Back(f.path.clone()));
                        }
                    }
                });
            },
        );
    });
    act
}

/// The question before the world goes back to the copy picked, over the world's window.
pub(super) fn ask(ctx: &egui::Context, w: &mut Win, running: bool) -> Option<Act> {
    let (path, read) = (w.copies.ask.as_ref()?, w.copies.read.as_ref()?);
    match back_window(ctx, &w.name, Some(read), path, "", running)? {
        true => w.copies.ask.take().map(Act::Back),
        false => {
            w.copies.ask = None;
            None
        }
    }
}

/// That question about the copy at `path` of the world called `name`; no `read` yet: it is being read. `mc`: the game's
/// version, said beside another one of a world the game has no more. The answer; «no» too when the copy is gone.
pub(super) fn back_window(ctx: &egui::Context, name: &str, read: Option<&Read>, path: &Path, mc: &str, running: bool) -> Option<bool> {
    let found = read.map(|r| Some((r, r.found.iter().find(|f| f.path == path)?))).map(|x| x.and_then(|(r, f)| Some((r, f, f.inside.as_ref()?))));
    if found.as_ref().is_some_and(|f| f.is_none()) {
        return Some(false); // deleted meanwhile
    }
    let mut answer = None;
    let closed = dialog(ctx, "world-back", 620.0, None, &t!("copies_view-ask", world = name), |ui| match found.flatten() {
        Some((read, f, inside)) => question(ui, read, f, inside, mc, running, &mut answer),
        None => crate::ui::waiting(ui, &t!("copies_view-reading")),
    });
    answer.or(closed.then_some(false))
}

/// What is to know of a world that comes back into the game `mc` from a copy the game `was` made. Only finished versions
/// are told apart by their numbers.
fn other_version(was: Option<&str>, mc: &str) -> Option<(bool, String)> {
    let was = was.filter(|w| [*w, mc].iter().all(|v| v.starts_with(|c: char| c.is_ascii_digit()) && v.chars().all(|c| c == '.' || c.is_ascii_digit())))?;
    match crate::game::version::cmp_ver(was, mc) {
        std::cmp::Ordering::Greater => Some((true, t!("copies_view-ask-newer", mc = was, now = mc))),
        std::cmp::Ordering::Less => Some((false, t!("copies_view-ask-older", mc = was, now = mc))),
        std::cmp::Ordering::Equal => None,
    }
}

fn question(ui: &mut egui::Ui, read: &Read, f: &Found, inside: &Inside, mc: &str, running: bool, answer: &mut Option<bool>) {
    let (days, time, date) = when(f.time, read.now);
    ui.columns(2, |c| {
        let h = &read.here;
        let (played, clock, day) = when(h.time, read.now);
        if read.gone {
            side(&mut c[0], &t!("copies_view-ask-now"), &t!("copies_view-ask-gone"), "", *GRAY);
        } else {
            side(&mut c[0], &t!("copies_view-ask-now"), &t!("copies_view-ask-played", days = played, time = clock, when = day), &facts(h.version.as_deref(), h.size.as_ref().ok().copied()), *GRAY);
        }
        side(&mut c[1], &t!("copies_view-ask-then"), &t!("copies_view-ask-as", days = days, time = time, when = &date), &facts(inside.version.as_deref(), Some(inside.unpacked)), *GREEN);
    });
    ui.add_space(8.0);
    if read.gone {
        if let Some((newer, text)) = other_version(inside.version.as_deref(), mc) {
            point(ui, if newer { *ORANGE } else { *GRAY }, text);
        }
        point(ui, *GREEN, t!("copies_view-ask-appears"));
    } else {
        if inside.same {
            point(ui, *GRAY, t!("copies_view-ask-same"));
        } else {
            point(ui, *ORANGE, t!("copies_view-ask-lost", when = &date));
        }
        point(ui, *GREEN, t!("copies_view-ask-backup"));
    }
    point(ui, *GRAY, t!("copies_view-ask-stays"));
    let lack = read.lack(inside.unpacked);
    if let Some(free) = read.free {
        let (need, free) = (size_text(inside.unpacked), size_text(free));
        match lack {
            Some(lack) => point(ui, *ORANGE, t!("copies_view-short", need = need, free = free, lack = size_text(lack))),
            None => point(ui, *GRAY, t!("copies_view-ask-room", need = need, free = free)),
        }
    }
    ui.add_space(4.0);
    if running {
        ui.add(egui::Label::new(RichText::new(t!("copies_view-ask-close")).color(*ORANGE)).wrap());
    } else {
        hint(ui, &t!("copies_view-ask-close"));
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if primary(ui, lack.is_none() && !running, &t!("copies_view-ask-go"), ACCENT).clicked() {
            *answer = Some(true);
        }
        if ui.button(t!("common-cancel")).clicked() {
            *answer = Some(false);
        }
    });
}

/// One side of «Сейчас — Станет».
fn side(ui: &mut egui::Ui, head: &str, big: &str, sub: &str, color: Color32) {
    egui::Frame::new().fill(color.gamma_multiply(0.1)).stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.35))).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(head).small().weak());
        ui.add(egui::Label::new(RichText::new(big).strong().size(17.0)).wrap());
        ui.label(RichText::new(sub).small().weak());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{Window, node};
    use crate::world::nbt::write::{V, file, gzip};
    use egui::accesskit::{Action, ActionRequest, TreeId, TreeUpdate};
    use std::fs;

    /// Another version is told of only when both are finished ones, and by the direction.
    #[test]
    fn a_copy_of_another_version() {
        crate::i18n::set("ru");
        let is = |was, mc| other_version(Some(was), mc).map(|v| v.0);
        assert_eq!([is("26.4", "26.3"), is("1.21.4", "26.3"), is("26.3", "26.3"), is("26w14a", "26.3"), is("26.4", "")], [Some(true), Some(false), None, None, None]);
        assert!(other_version(None, "26.3").is_none());
    }

    /// Presses the button a screen reader knows by `name`.
    fn press(w: &mut Window, app: &mut crate::App, t: &TreeUpdate, name: &str) -> TreeUpdate {
        let id = t.nodes.iter().find(|(_, n)| n.label() == Some(name)).unwrap_or_else(|| panic!("no «{name}»")).0;
        w.draw_with(app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]);
        w.settle(app)
    }

    /// Read when the tab opens, when the queue is done with the world and when the player comes back to the window: once
    /// each.
    #[test]
    fn when_the_copies_are_read() {
        let mut c = Copies::default();
        let read = || Read { here: Here { version: None, time: 0, size: Ok(0) }, found: vec![], kept: None, free: None, now: 0, gone: false };
        assert!(c.wants(true, false) && !c.wants(true, false), "one reading at a time");
        c.arrived(read());
        assert!(!c.wants(true, false) && !c.wants(true, true), "a copy began");
        assert!(c.wants(true, false), "and ended");
        c.look_again(); // while it is read
        assert!(!c.wants(true, false));
        c.arrived(read());
        assert!(c.wants(false, false));
        c.arrived(read());
        assert!(!c.wants(false, false) && c.wants(true, false), "back from the copy's folder");
    }

    /// The tab over a world with a good copy and a broken one: only the good one can be put back, nothing while the game
    /// is open, and «Отмена» of the question leaves the world's window open.
    #[test]
    fn the_tab_and_its_question() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("copies-tab");
        let world = root.join("saves/Дом");
        fs::create_dir_all(world.join("region")).unwrap();
        fs::write(world.join("level.dat"), gzip(&file(V::C(vec![("Data", V::C(vec![("Version", V::C(vec![("Name", V::S("26.3"))]))]))])))).unwrap();
        copies::keep(&root, &Default::default(), "Дом", &()).unwrap();
        fs::write(root.join("backups/2026-12-01_10-00-00_Дом.zip"), "PK").unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut w = Window::new(&ctx, 1000.0, 700.0);
        app.play.probed = 1e9; // the game is as the test says
        app.open_world(&world);
        let t = w.settle(&mut app);
        press(&mut w, &mut app, &t, &t!("world-tab-copies"));
        let t = w.until(&mut app, 20.0, |t| node(t, &t!("copies_view-note")).is_some());
        let backs = |t: &TreeUpdate| t.nodes.iter().filter_map(|(_, n)| n.label().filter(|l| l.starts_with("Вернуть мир из копии"))).map(str::to_string).collect::<Vec<_>>();
        assert!(backs(&t).len() == 1 && node(&t, &t!("copies_view-broken")).is_some());
        let off = |t: &TreeUpdate, name: &str| node(t, name).unwrap_or_else(|| panic!("no «{name}»")).is_disabled();
        assert!(!off(&t, &t!("copies_view-make-go")));

        let asked = press(&mut w, &mut app, &t, &backs(&t)[0]);
        assert!(node(&asked, &t!("copies_view-ask-same")).is_some() && !off(&asked, &t!("copies_view-ask-go")));
        app.play.running = true;
        let asked = w.settle(&mut app);
        assert!(off(&asked, &t!("copies_view-ask-go")));
        let t = press(&mut w, &mut app, &asked, &t!("common-cancel"));
        assert!(node(&t, &t!("copies_view-ask-go")).is_none() && app.world.is_open());
        assert!(node(&t, &t!("copies_view-make-game")).is_some() && off(&t, &t!("copies_view-make-go")));
        drop(app);
        let _ = fs::remove_dir_all(root);
    }

    /// The tab's buttons go through the queue, and the tab says how far it is there.
    #[test]
    fn the_queue_does_it() {
        let root = crate::testkit::game_folder("copy-queued");
        let mut app = crate::App::before_check(&egui::Context::default(), root.clone());
        let at = |w: &str| root.join("saves").join(w);
        app.queue.pause(); // nothing runs here
        let zip = root.join("backups/a.zip");
        for (act, fix, back) in [(Act::Copy, Fix::CopyWorld { world: "Дом".into() }, false), (Act::Back(zip.clone()), Fix::WorldBack { copy: zip.clone(), world: "Дом".into() }, true)] {
            assert!(!app.world_copies(&at("Дом"), Some(act)));
            let id = app.queue.tasks[0].id;
            assert_eq!((app.queue.tasks.len(), &app.queue.tasks[0].fixes[..]), (1, &[fix.clone()][..]));
            assert!(app.world_job(&at("Дом")) == Some(Job::Paused) && app.world_job(&at("Остров")).is_none());
            app.queue.paused = false;
            assert!(app.world_job(&at("Дом")) == Some(Job::Waits));
            app.queue.get(id).unwrap().state = State::Runs;
            assert!(app.world_job(&at("Дом")) == Some(Job::Starts));
            app.queue.get(id).unwrap().wait = Wait::Game;
            assert!(app.world_job(&at("Дом")) == Some(Job::Game));
            app.queue.get(id).unwrap().wait = Wait::Nothing;
            app.queue.on(crate::queue::Event::Coming(id, vec![("Дом".into(), "Дом у озера".into(), 5, 100)]));
            assert!(app.world_job(&at("Дом")) == Some(if back { Job::Back(5, 100) } else { Job::Copy(5, 100) }));
            app.world_copies(&at("Дом"), Some(Act::Stop));
            assert!(app.queue.get(id).unwrap().stopped());
            app.queue.on(crate::queue::Event::Tried(id, Box::new(fix), true));
            assert!(app.world_job(&at("Дом")).is_none(), "done");
            app.queue.tasks.clear();
            app.queue.pause();
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// From the button to the copy on the disk and back, through the queue as it runs in the window.
    #[test]
    fn copied_and_put_back_from_the_window() {
        let root = crate::testkit::game_folder("copy-window");
        let ctx = egui::Context::default();
        let w = crate::testkit::world(&root, "Дом", "26.3", 5, 4000);
        let mut app = crate::App::before_check(&ctx, root.clone());
        let p = crate::testkit::fabric_game();
        (app.profiles, app.sel) = (vec![p.clone()], 0);
        app.report = Some(crate::game::model::Report { profile: p, worlds: vec![w], online: Some(String::new()), ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 1000.0, 700.0);
        let dir = root.join("saves/Дом");
        let mut wait = |app: &mut crate::App| {
            for _ in 0..3000 {
                win.draw(app);
                if app.queue.tasks.iter().all(|t| t.state == State::Done) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("{:?}", app.queue.tasks[0].state);
        };
        app.world_copies(&dir, Some(Act::Copy));
        wait(&mut app);
        let zips = || std::fs::read_dir(root.join("backups")).unwrap().flatten().map(|e| e.path()).collect::<Vec<_>>();
        assert!(app.queue.tasks[0].failed() == 0 && zips().len() == 1, "{:?}", app.queue.tasks[0].files);
        std::fs::write(dir.join("region/r.0.0.mca"), b"later").unwrap();
        app.world_copies(&dir, Some(Act::Back(zips().remove(0))));
        wait(&mut app);
        assert_eq!(std::fs::read(dir.join("region/r.0.0.mca")).unwrap(), vec![7; 4000]);
        let batches = crate::game::changes::batches(&root);
        assert_eq!((batches.len(), zips().len()), (1, 1), "the copy makes no entry, the return makes one, the copy stays");
        app.run_at(None, vec![Fix::Restore(batches[0].path.clone())]);
        wait(&mut app);
        assert_eq!(std::fs::read(dir.join("region/r.0.0.mca")).unwrap(), b"later");
        let _ = std::fs::remove_dir_all(&root);
    }
}
