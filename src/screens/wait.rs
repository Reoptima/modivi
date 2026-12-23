//! «Жду новую версию игры» in the window: its card on «Новая версия игры», the window where the mods to wait for are
//! ticked, and the row on the first page. What is kept and how it is counted is `game/wait.rs`.

use crate::apply::Fix;
use crate::game::model::{Item, Kind, Profile, Report};
use crate::game::wait::{self, Answer, Held, Silent, State, Wait};
use crate::game::{changes, model};
use crate::screens::upgrade;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::{App, Tab, world};
use eframe::egui::{self, Color32, RichText, vec2};
use std::path::PathBuf;

/// An answer older than this is said to be old: a day is how often it is asked for.
const OLD: u64 = 2 * 86400;

/// What the app keeps for this part (one field of `App`).
#[derive(Default)]
pub(crate) struct Waiting {
    root: Option<PathBuf>, // the game `kept` is of: another one starts afresh
    era: u64,              // bumped with the game and with every change of the wait: a late answer to the one before is dropped
    pub(crate) kept: Option<Wait>,
    asking: bool,
    state: Option<((u64, u64), State)>, // counted for the report `App::scans` and `era`
    choose: Option<Choose>,
    missing: bool, // the window about the mods waited for to be put in
}

/// An answer from the background.
pub(crate) struct Came(u64, Result<Answer, Silent>);

/// The window where the mods to wait for are ticked.
struct Choose {
    answer: Answer,
    rows: Vec<Row>,
    ready: (usize, usize),
    unknown: Vec<String>,
}

/// A mod in it.
struct Row {
    project: String,
    name: String,
    icon: String,
    sub: String,
    risk: bool, // a world loses things without it: said in orange
    on: bool,
}

/// What was pressed on the card, the row or in the window.
#[derive(Clone, PartialEq)]
pub(crate) enum Act {
    Choose,          // which mods to wait for, by what the page found
    Next,            // wait for the next version, not out yet
    Stop,            // wait no more
    Newer(String),   // wait for this newer version instead, with the same mods
    Put,             // put in the mods that have come out
    Missing,         // the window about the mods that have not
    Open,            // the page «Новая версия игры» with this version, checked anew
}

/// "A, B и C"; of more than `max`, how many more there are.
pub(crate) fn names(all: &[&str], max: usize) -> String {
    match all {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] if all.len() <= max => t!("wait-and", names = first.join(&t!("common-list-sep")), last = last),
        _ => short_list(all, max),
    }
}

/// Whole sentences after each other.
fn sentences(all: Vec<String>) -> String {
    all.into_iter().reduce(|a, b| t!("wait-sentences", first = a, then = b)).unwrap_or_default()
}

/// "сегодня в 14:20": when the answer came.
fn looked(at: u64) -> String {
    let wall = |t: u64| t as i64 + crate::os::local_offset(t);
    let (days, time, date) = crate::world::copies_view::when(wall(at), wall(crate::time::now()));
    t!("wait-looked", days = days, time = time, when = date)
}

/// The row on the first page: its picture, words and buttons.
#[derive(Debug, Default, PartialEq)]
struct Line {
    part: f32,
    icon: Option<Icon>,
    title: String,
    text: String,
    go: bool,
    newer: Option<String>, // a button to wait for this one
    how: bool,             // the button only shows how: another program moves the game
    put: bool,             // about mods to be put in, not about a move
}

/// What the row says of wait `w`, which stands as `s`; `asking`: it is being asked right now.
fn line(p: &Profile, w: &Wait, s: &State, asking: bool, now: u64) -> Line {
    let mc = w.mc.as_str();
    let listed = |l: &[(String, Option<Held>)]| names(&l.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), 4);
    let several = |l: &[String]| names(&l.iter().map(String::as_str).collect::<Vec<_>>(), 3);
    let part = s.ready as f32 / s.all.max(1) as f32;
    if mc.is_empty() {
        return Line { icon: Some(Icon::Clock), title: t!("wait-home-next"), text: t!("wait-home-next.text", version = &p.mc), ..Default::default() };
    }
    if !w.absent.is_empty() {
        let rest = (!s.waits.is_empty()).then(|| listed(&s.waits));
        if s.go(w) {
            let text = rest.map(|names| t!("wait-home-names", names = names)).unwrap_or_default();
            return Line { part, icon: Some(Icon::Check), title: t!("wait-put", version = mc, names = several(&s.came)), text, go: true, put: true, ..Default::default() };
        }
        let text = t!("wait-absent.about", names = rest.unwrap_or_default());
        return Line { part, icon: Some(Icon::Clock), title: t!("wait-absent", n = s.waits.len(), version = mc), text, put: true, ..Default::default() };
    }
    let count = t!("wait-count", n = s.ready, all = s.all);
    if s.go(w) {
        let title = if w.mods.is_empty() { t!("upgrade-ok", version = mc) } else { t!("wait-home-ready", version = mc) };
        let by = upgrade::moved_by(p);
        let how = by.is_some();
        let text = by.unwrap_or_else(|| {
            let off = (!s.off.is_empty()).then(|| t!("wait-home-off", n = s.off.len(), names = several(&s.off)));
            sentences([Some(count), off].into_iter().flatten().collect())
        });
        return Line { part: 1.0, icon: Some(Icon::Check), title, text, go: true, how, ..Default::default() };
    }
    let newer = w.newer().map(String::from);
    let mut text = Vec::new();
    match w.said() {
        None if asking || w.failed.is_empty() => text.push(t!("wait-home-asking")),
        None => text.push(t!("wait-home-silent")),
        Some(a) => {
            if !a.loader {
                text.push(t!("wait-home-loader", loader = model::loader_name(&p.loader)));
            } else if let Some(v) = &newer {
                text.push(t!("wait-home-newer", version = v));
            } else if let [(name, Some((lib, library)))] = &s.waits[..] {
                text.push(t!("wait-home-held", name = name, needs = lib, kind = if *library { "library" } else { "mod" }));
            } else if !s.came.is_empty() {
                text.push(t!("wait-home-part", n = s.came.len(), came = several(&s.came), rest = listed(&s.waits)));
            } else {
                text.push(t!("wait-home-names", names = listed(&s.waits)));
            }
            text.push(count);
            let age = now.saturating_sub(a.at);
            if !w.failed.is_empty() && age >= OLD {
                text.push(t!("wait-home-old", ago = ago(age), site = w.failed.as_str()));
            }
        }
    }
    Line { part, icon: Some(Icon::Up), title: t!("wait-home", version = mc), text: sentences(text), newer, ..Default::default() }
}

/// How many of the mods are ready, as a ring round the picture.
fn ring(ui: &mut egui::Ui, part: f32, color: Color32, icon: Icon) {
    let (r, _) = ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::hover());
    let p = ui.painter();
    p.circle_stroke(r.center(), 15.5, egui::Stroke::new(3.0, ui.visuals().widgets.inactive.bg_fill));
    let steps = (48.0 * part).ceil() as usize;
    let at = |k: usize| {
        let turn = (k as f32 / 48.0).min(part) * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        r.center() + 15.5 * vec2(turn.cos(), turn.sin())
    };
    if steps > 0 {
        p.add(egui::Shape::line((0..=steps).map(at).collect(), egui::Stroke::new(3.0, color)));
    }
    icons::paint(p, egui::Rect::from_center_size(r.center(), vec2(16.0, 16.0)), icon, color);
}

fn words(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) {
    ui.add(egui::Label::new(text).wrap());
}

fn draw(ui: &mut egui::Ui, l: &Line, mc: &str) -> Option<Act> {
    let mut act = None;
    let mut add = |ui: &mut egui::Ui| {
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ring(ui, l.part, if l.go { *GREEN } else { *BLUE }, l.icon.unwrap_or(Icon::Clock));
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    words(ui, RichText::new(&l.title).strong());
                    words(ui, RichText::new(&l.text).small().weak());
                });
            },
            |ui| {
                in_order(ui, |ui| {
                    if let Some(v) = &l.newer
                        && ui.button(t!("wait-newer", version = v)).clicked()
                    {
                        act = Some(Act::Newer(v.clone()));
                    }
                    if l.put {
                        if ui.button(t!("common-more")).clicked() {
                            act = Some(Act::Missing);
                        }
                        if l.go && primary(ui, true, &t!("wait-put.ok"), ACCENT).clicked() {
                            act = Some(Act::Put);
                        }
                        return;
                    }
                    let open = if l.go {
                        primary(ui, true, &if l.how { t!("wait-how") } else { t!("upgrade-go", version = mc) }, ACCENT)
                    } else {
                        ui.button(t!("common-more"))
                    };
                    if open.clicked() {
                        act = Some(Act::Open);
                    }
                })
            },
        );
    };
    if l.go {
        tinted(ui, *GREEN, add);
    } else {
        egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    }
    act
}

/// The card on «Новая версия игры» for version `target` (empty: none newer is out yet). `kept`: the wait there is, and how it
/// stands. `some`: there is something to wait for.
pub(crate) fn page_card(ui: &mut egui::Ui, target: &str, kept: Option<(&Wait, &State)>, some: bool) -> Option<Act> {
    let kept = kept.filter(|(w, _)| w.mc == target);
    if kept.is_none() && !some {
        return None;
    }
    let mut act = None;
    let (title, text) = match kept {
        Some((w, s)) => {
            let title = match s.waits.len() {
                _ if target.is_empty() => t!("wait-home-next"),
                0 => t!("wait-home", version = target),
                n => t!("wait-page-waiting", n = n),
            };
            let who = (!s.waits.is_empty()).then(|| t!("wait-page-names", names = names(&s.waits.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), 6)));
            (title, sentences([who, w.answer.as_ref().map(|a| looked(a.at))].into_iter().flatten().collect()))
        }
        None if target.is_empty() => (t!("wait-page-next"), t!("wait-page-next.about")),
        None => (t!("wait-page"), t!("wait-page.about", version = target)),
    };
    card(ui, |ui| {
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.vertical(|ui| {
                    words(ui, RichText::new(title).strong());
                    words(ui, RichText::new(text).weak());
                });
            },
            |ui| {
                in_order(ui, |ui| {
                    let mut button = |ui: &mut egui::Ui, text: String, what: Act| {
                        if ui.button(text).clicked() {
                            act = Some(what);
                        }
                    };
                    match kept {
                        Some(_) => {
                            if some {
                                button(ui, t!("wait-who"), Act::Choose);
                            }
                            button(ui, t!("wait-stop"), Act::Stop);
                        }
                        None if target.is_empty() => button(ui, t!("wait-page-next.go"), Act::Next),
                        None => button(ui, t!("wait-page.go", version = target), Act::Choose),
                    }
                })
            },
        );
    });
    act
}

/// Why a mod of the window is not ready, in a line; and whether that is about a world losing things.
fn why(it: &Item, c: &wait::Choice, worlds: Option<&Vec<String>>) -> (String, bool) {
    if let Some(w) = worlds {
        return (t!("wait-choose-risk", place = world::mods::place(w)), true);
    }
    let text = match &c.held {
        Some((lib, library)) => t!("wait-choose-held", needs = lib, kind = if *library { "library" } else { "mod" }),
        None if c.stale => t!("wait-choose-stale"),
        None => match it.project.as_ref().map(|p| crate::screens::catalog::changed(&p.updated)).filter(|a| !a.is_empty()) {
            Some(ago) => t!("wait-choose-updated", ago = ago),
            None => t!("wait-choose-not-yet"),
        },
    };
    (text, false)
}

impl Choose {
    /// The mods of `r` not ready by answer `a`. Ticked: as in the wait there is (`kept`), else as `wait::list` has it.
    fn new(r: &Report, a: Answer, kept: Option<&Wait>, now: u64) -> Choose {
        let list = wait::list(r, &a, wait::today(now));
        let risk = world::mods::at_risk(r, &list.iter().map(|c| c.item).collect::<Vec<_>>());
        let rows = list
            .into_iter()
            .map(|c| {
                let it = &r.items[c.item];
                let (sub, risk) = why(it, &c, risk.iter().find(|(n, _)| n == it.name()).map(|(_, w)| w));
                let on = kept.map_or(c.on, |w| w.mods.contains(&c.project));
                Row { project: c.project, name: it.name().to_string(), icon: icon_of(it).to_string(), sub, risk, on }
            })
            .collect();
        Choose { rows, ready: wait::count(r, &a), unknown: wait::unknown(r, &a).into_iter().map(String::from).collect(), answer: a }
    }

    /// Draws the window. Some(true): «Ждать» was pressed; Some(false): it was closed.
    fn draw(&mut self, ctx: &egui::Context, loader: &str) -> Option<bool> {
        let mut done = None;
        let mc = &self.answer.mc;
        let room = (ctx.content_rect().height() - 430.0).max(120.0);
        let closed = dialog(ctx, "wait-choose", 640.0, None, &t!("wait-choose", version = mc), |ui| {
            words(ui, t!("wait-choose.about", version = mc));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                icons::show(ui, Icon::Check, 16.0, *GREEN);
                words(ui, RichText::new(t!("wait-choose-ready", n = self.ready.0, all = self.ready.1)).color(*GREEN));
            });
            ui.add_space(6.0);
            if !self.rows.is_empty() {
                egui::Sides::new().show(
                    ui,
                    |ui| as_heading(&ui.label(RichText::new(t!("wait-choose-list")).strong()), 2),
                    |ui| {
                        in_order(ui, |ui| {
                            for (label, on) in [(t!("windows-tick-all"), true), (t!("windows-untick-all"), false)] {
                                if ui.small_button(label).clicked() {
                                    self.rows.iter_mut().for_each(|r| r.on = on);
                                }
                            }
                        })
                    },
                );
                ui.add_space(2.0);
                let out = egui::ScrollArea::vertical().id_salt("wait-mods").max_height(room).roomy(ui, |ui| self.rows.iter_mut().for_each(|r| r.draw(ui)));
                fade_below(ui, &out);
                ui.add_space(6.0);
                point(ui, *GRAY, t!("wait-choose-libraries"));
            }
            if !self.answer.loader {
                point(ui, *ORANGE, t!("upgrade-go-no-loader", loader = loader, version = mc));
            }
            if !self.unknown.is_empty() {
                let all: Vec<&str> = self.unknown.iter().map(String::as_str).collect();
                point(ui, *GRAY, t!("wait-choose-unknown", n = all.len(), names = names(&all, 4)));
            }
            point(ui, *GRAY, t!("wait-choose-net", loader = loader));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                // With nothing ticked there is only the loader to wait for.
                let some = !self.answer.loader || self.rows.iter().any(|r| r.on);
                if primary(ui, some, &t!("wait-choose.ok"), ACCENT).clicked() {
                    done = Some(true);
                }
                if ui.button(t!("common-cancel")).clicked() {
                    done = Some(false);
                }
            });
        });
        if closed { Some(false) } else { done }
    }
}

impl Row {
    fn draw(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.set_min_height(38.0);
            let t = tick(ui, &mut self.on, "");
            t.ctx.accesskit_node_builder(t.id, |n| n.set_label(self.name.as_str()));
            icon(ui, &self.icon, &self.name, 30.0);
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(egui::Label::new(RichText::new(&self.name).strong()).truncate());
                let sub = RichText::new(&self.sub).small();
                words(ui, if self.risk { sub.color(*ORANGE) } else { sub.weak() });
            });
        });
    }
}

/// The window about the mods a game made beside another one waits for. Stop: wait no more; Missing: it was closed.
fn missing(ctx: &egui::Context, w: &Wait, s: &State) -> Option<Act> {
    let mut act = None;
    let title = if s.waits.is_empty() { t!("wait-home", version = &w.mc) } else { t!("wait-absent", n = s.waits.len(), version = &w.mc) };
    let closed = dialog(ctx, "wait-missing", 560.0, None, &title, |ui| {
        words(ui, t!("wait-missing", version = &w.mc));
        ui.add_space(6.0);
        let room = (ctx.content_rect().height() - 330.0).max(100.0);
        let out = egui::ScrollArea::vertical().id_salt("wait-missing").max_height(room).roomy(ui, |ui| {
            for name in &s.came {
                point(ui, *GREEN, t!("wait-missing-out", name = name));
            }
            for (name, held) in &s.waits {
                match held {
                    Some((lib, library)) => point(ui, *ORANGE, t!("wait-home-held", name = name, needs = lib, kind = if *library { "library" } else { "mod" })),
                    None => point(ui, *GRAY, name.as_str()),
                }
            }
        });
        fade_below(ui, &out);
        ui.add_space(6.0);
        if let Some(a) = &w.answer {
            hint(ui, &sentences(vec![looked(a.at), t!("wait-choose-net", loader = model::loader_name(&w.loader))]));
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if primary(ui, true, &t!("common-close"), ACCENT).clicked() {
                act = Some(Act::Missing);
            }
            if ui.button(t!("wait-stop")).clicked() {
                act = Some(Act::Stop);
            }
        });
    });
    if closed { Some(Act::Missing) } else { act }
}

impl App {
    /// The wait of the game shown, when it is about this version and loader; and how it stands.
    pub(crate) fn wait_state(&mut self) -> Option<(&Wait, &State)> {
        let (r, w) = (self.report.as_ref()?, self.wait.kept.as_ref()?);
        if !w.of(&r.profile) {
            return None;
        }
        let key = (self.scans, self.wait.era);
        if self.wait.state.as_ref().is_none_or(|(k, _)| *k != key) {
            self.wait.state = Some((key, wait::state(r, w)));
        }
        Some((w, &self.wait.state.as_ref()?.1))
    }

    /// Each frame, cheaply: the wait of the game shown read, ended once the game has moved, and asked about once a day.
    pub(crate) fn wait_frame(&mut self) {
        if self.wait.root.as_ref() != Some(&self.root) {
            let kept = wait::load(&self.root);
            self.wait = Waiting { root: Some(self.root.clone()), era: self.wait.era + 1, kept, ..Default::default() };
        }
        // Only a reading that is over: before it the mods are not known on Modrinth.
        let Some(r) = self.report.as_ref().filter(|r| r.online.is_some() && !self.reading && self.tour.is_none()) else { return };
        let Some(w) = self.wait.kept.as_ref().filter(|w| w.of(&r.profile)) else { return };
        if w.over(r) {
            return self.wait_keep(None);
        }
        if self.wait.asking || !w.due(crate::time::now()) {
            return;
        }
        self.wait.asking = true;
        let (era, items, p, mc) = (self.wait.era, wait::files(r, Some(w)), r.profile.clone(), w.mc.clone());
        self.spawn(move || crate::Msg::Wait(Came(era, wait::ask(&items, &p, &mc))));
    }

    /// Keeps wait `w` of the game shown (None: no more), or says why it could not be.
    fn wait_keep(&mut self, w: Option<Wait>) {
        if let Err(e) = wait::save(&self.root, w.as_ref()) {
            self.log.push(t!("main-failed-error", error = changes::busy("wait.json", &e)));
        }
        (self.wait.kept, self.wait.asking) = (w, false);
        self.wait.era += 1;
    }

    pub(crate) fn wait_came(&mut self, Came(era, got): Came) {
        if era != self.wait.era {
            return; // about another game, or the player changed the mods meanwhile
        }
        self.wait_answer(got);
    }

    fn wait_answer(&mut self, got: Result<Answer, Silent>) {
        if let Some(mut w) = self.wait.kept.clone() {
            w.answered(got, self.report.as_ref(), crate::time::now());
            self.wait_keep(Some(w));
        }
    }

    /// What the page «Новая версия игры» just found is as good as the day's answer.
    pub(crate) fn wait_checked(&mut self) {
        if let Some(a) = self.wait_page_answer()
            && self.wait.kept.as_ref().is_some_and(|w| w.mc == a.mc && self.profile().is_some_and(|p| w.of(p)))
        {
            self.wait_answer(Ok(a));
        }
    }

    /// The answer the page has now, for the version picked there.
    pub(crate) fn wait_page_answer(&self) -> Option<Answer> {
        let (mc, found, _) = self.upgrade.ready.as_ref()?;
        let newest = self.upgrade.versions.as_ref()?.as_ref().ok()?.iter().find(|(_, release)| *release).map_or("", |(v, _)| v);
        Some(Answer::new(mc, newest, found, self.upgrade.loader_out, crate::time::now()))
    }

    pub(crate) fn wait_act(&mut self, act: Act) {
        let loader = self.profile().map(|p| p.loader.clone()).unwrap_or_default();
        match act {
            Act::Choose => {
                let kept = self.wait.kept.as_ref().filter(|w| w.loader == loader && w.absent.is_empty());
                if let (Some(r), Some(a)) = (&self.report, self.wait_page_answer()) {
                    self.wait.choose = Some(Choose::new(r, a, kept, crate::time::now()));
                }
            }
            Act::Next => self.wait_keep(Some(Wait { loader, ..Default::default() })),
            Act::Stop => self.wait_keep(None),
            Act::Newer(mc) => {
                let mods = self.wait.kept.take().map(|w| w.mods).unwrap_or_default();
                self.wait_keep(Some(Wait { mc, loader, mods, ..Default::default() })); // asked about in the next frame
            }
            Act::Put => {
                if let (Some(r), Some(w)) = (&self.report, &self.wait.kept) {
                    let put = |project: String| Fix::Install { have: r.have_for_install(&project), project, kind: Kind::Mod, version: None };
                    let fixes = wait::to_put(r, w).into_iter().map(put).collect();
                    self.request_at(None, fixes);
                }
            }
            Act::Missing => self.wait.missing = true,
            Act::Open => {
                let mc = self.wait.kept.as_ref().map(|w| w.mc.clone()).unwrap_or_default();
                self.sub_page(Tab::Upgrade);
                self.upgrade.show(mc);
            }
        }
    }

    /// The row on the first page. `done`: the one for a game that can move already is drawn (under «Что сделать»),
    /// else the calm one.
    pub(crate) fn wait_row(&mut self, ui: &mut egui::Ui, done: bool) {
        let asking = self.wait.asking;
        let Some(p) = self.profile().cloned() else { return };
        let Some((w, s)) = self.wait_state() else { return };
        let (l, mc) = (line(&p, w, s, asking, crate::time::now()), w.mc.clone());
        if l.go == done
            && let Some(act) = draw(ui, &l, &mc)
        {
            self.wait_act(act);
        }
    }

    /// Whether there is a row for the first page: Some(true), when the game can move.
    pub(crate) fn wait_shown(&mut self) -> Option<bool> {
        self.wait_state().map(|(w, s)| s.go(w))
    }

    pub(crate) fn wait_window(&mut self, ctx: &egui::Context) {
        if self.wait.missing {
            let act = self.wait_state().map_or(Some(Act::Missing), |(w, s)| missing(ctx, w, s));
            self.wait.missing = act.is_none();
            if act == Some(Act::Stop) {
                self.wait_act(Act::Stop);
            }
        }
        let Some(c) = &mut self.wait.choose else { return };
        let p = self.report.as_ref().map(|r| r.profile.clone()).unwrap_or_default();
        let Some(yes) = c.draw(ctx, model::loader_name(&p.loader)) else { return };
        let Some(c) = self.wait.choose.take().filter(|_| yes) else { return };
        let mods = c.rows.into_iter().filter(|r| r.on).map(|r| r.project).collect();
        let now = crate::time::now();
        self.wait_keep(Some(Wait { mc: c.answer.mc.clone(), loader: p.loader, mods, answer: Some(c.answer), tried: now, ..Default::default() }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::{Kind, Project, Remote};
    use crate::testkit::{self, node};
    use std::collections::HashMap;

    /// A mod of the test game: on Modrinth, for 26.3 alone.
    fn known(id: &str, name: &str, deps: &[(&str, &str)]) -> Item {
        let mut deps = deps.to_vec();
        deps.push(("minecraft", "~26.3"));
        let mut it = testkit::fabric_mod(&format!("{id}.jar"), id, "1.0", &deps, &[]);
        (it.local.sha1, it.local.name) = (format!("sha-{id}"), name.into());
        it.current = Some(Remote { project: id.into(), version_id: "old".into(), ..Default::default() });
        it.project = Some(Project { title: name.into(), updated: "2026-12-01T00:00:00Z".into(), ..Default::default() });
        it
    }

    fn found(ids: &[&str]) -> HashMap<String, Remote> {
        ids.iter().map(|id| (format!("sha-{id}"), Remote { project: id.to_string(), version_id: "new".into(), file: format!("{id}-2.jar"), ..Default::default() })).collect()
    }

    /// The app with a game of three mods (one of them a library) that nobody but the test answers about.
    fn app(name: &str, ctx: &egui::Context, p: Profile) -> App {
        let root = testkit::game_folder(name);
        let mut app = App::before_check(ctx, root);
        let mut lib = known("core", "Stone Core", &[]);
        lib.local.library = true;
        let mut r = Report { profile: p.clone(), online: Some(String::new()), items: vec![known("caves", "Quiet Caves", &[]), known("shelf", "Cloud Shelf", &[("core", "*")]), lib], ..Default::default() };
        crate::game::scan::relations(&mut r);
        (app.profiles, app.sel, app.report) = (vec![p], 0, Some(r));
        app.scans += 1;
        app
    }

    /// As the page does when its answer comes.
    fn checked(app: &mut App, ids: &[&str], loader: bool) {
        app.upgrade.versions = Some(Ok(vec![("26.4".into(), true)]));
        app.upgrade.show("26.4".into());
        app.upgrade.stop();
        (app.upgrade.ready, app.upgrade.loader_out) = (Some(("26.4".into(), found(ids), loader.then(|| "0.21.0".into()))), loader);
        app.wait_checked();
    }

    /// From the page to the row on the first page, to the button that moves the game, and no more waiting.
    #[test]
    fn from_the_page_to_the_move() {
        let ctx = egui::Context::default();
        let mut app = app("wait-way", &ctx, testkit::fabric_game());
        let mut win = testkit::Window::new(&ctx, 1200.0, 1200.0);
        app.sub_page(Tab::Upgrade);
        checked(&mut app, &["shelf"], true);
        win.press(&mut app, &t!("wait-page.go", version = "26.4"));
        let t = win.settle(&mut app);
        for text in [t!("wait-choose", version = "26.4"), t!("wait-choose-ready", n = 0, all = 3), t!("wait-choose-held", needs = "Stone Core", kind = "library")] {
            assert!(node(&t, &text).is_some(), "{text}");
        }
        win.press(&mut app, &t!("wait-choose.ok"));
        let kept = wait::load(&app.root).expect("kept");
        assert_eq!((kept.mc.as_str(), kept.mods.as_slice()), ("26.4", &["caves".to_string(), "shelf".to_string()][..]));
        let t = win.settle(&mut app);
        assert!(node(&t, &t!("wait-page-waiting", n = 2)).is_some() && node(&t, &t!("wait-page.go", version = "26.4")).is_none());

        app.tab = Tab::Home;
        assert!(node(&win.settle(&mut app), &t!("wait-home", version = "26.4")).is_some());
        // The library came out, and the other mod: the move can go.
        checked(&mut app, &["shelf", "core", "caves"], true);
        let t = win.settle(&mut app);
        assert!(node(&t, &t!("wait-home-ready", version = "26.4")).is_some() && node(&t, &t!("wait-home", version = "26.4")).is_none());
        assert_eq!(app.wait_shown(), Some(true));

        app.wait_act(Act::Stop);
        assert!(wait::load(&app.root).is_none() && app.wait_shown().is_none());
        let _ = std::fs::remove_dir_all(&app.root);
    }

    /// The game has moved: the wait is over by itself. A late answer about it is dropped.
    #[test]
    fn it_ends_by_itself() {
        let ctx = egui::Context::default();
        let mut app = app("wait-over", &ctx, testkit::fabric_game());
        checked(&mut app, &[], true);
        app.wait_frame();
        app.wait_act(Act::Choose);
        assert!(app.wait.choose.is_some());
        let era = app.wait.era;
        app.wait_keep(Some(Wait { mc: "26.4".into(), loader: "fabric".into(), tried: crate::time::now(), ..Default::default() }));
        app.wait_came(Came(era, Ok(Answer { mc: "26.4".into(), loader: true, ..Default::default() })));
        assert!(app.wait.kept.as_ref().is_some_and(|w| w.answer.is_none()), "the answer was about the wait before");
        let r = app.report.as_mut().unwrap();
        (r.profile.mc, app.profiles[0].mc) = ("26.4".into(), "26.4".into());
        app.wait_frame();
        assert!(app.wait.kept.is_none() && wait::load(&app.root).is_none());
        let _ = std::fs::remove_dir_all(&app.root);
    }

    /// The row in every state, and that it never promises a button Modivi does not have.
    #[test]
    fn what_the_row_says() {
        let p = testkit::fabric_game();
        let now = 1_798_000_000;
        let a = Answer { at: now, mc: "26.4".into(), newest: "26.4".into(), loader: true, ..Default::default() };
        let w = Wait { mc: "26.4".into(), loader: "fabric".into(), mods: vec!["x".into()], answer: Some(a.clone()), ..Default::default() };
        let left = |names: &[&str]| names.iter().map(|n| (n.to_string(), None)).collect::<Vec<_>>();
        let s = State { all: 60, ready: 52, waits: left(&["Quiet Caves", "Fox Post", "Tiny Boats", "Cloud Shelf"]), ..Default::default() };
        let text = |w: &Wait, s: &State| line(&p, w, s, false, now).text;
        assert_eq!(text(&w, &s), "Ждём Quiet Caves, Fox Post, Tiny Boats и Cloud Shelf. Готовы 52 мода из 60.");
        let part = State { ready: 54, came: vec!["Fox Post".into(), "Tiny Boats".into()], waits: left(&["Quiet Caves", "Cloud Shelf"]), ..s.clone() };
        assert_eq!(text(&w, &part), "Fox Post и Tiny Boats уже вышли. Ждём ещё Quiet Caves и Cloud Shelf. Готовы 54 мода из 60.");
        let held = State { ready: 55, waits: vec![("Cloud Shelf".into(), Some(("Stone Core".into(), true)))], ..s.clone() };
        assert_eq!(text(&w, &held), "Остался Cloud Shelf: сам он вышел, а его библиотека Stone Core ещё нет. Готовы 55 модов из 60.");
        let bare = Wait { answer: Some(Answer { loader: false, ..a.clone() }), ..w.clone() };
        assert_eq!(text(&bare, &State { ready: 12, ..s.clone() }), "Fabric для неё ещё не вышел, без него моды не работают. Готовы 12 модов из 60.");
        let newer = Wait { answer: Some(Answer { newest: "26.4.1".into(), ..a.clone() }), ..w.clone() };
        let l = line(&p, &newer, &s, false, now);
        assert_eq!((l.text.as_str(), l.newer.as_deref()), ("Уже вышла 26.4.1, и моды могут выходить сразу под неё. Готовы 52 мода из 60.", Some("26.4.1")));
        let old = Wait { answer: Some(Answer { at: now - 5 * 86400, ..a }), failed: "Modrinth".into(), ..w.clone() };
        assert!(text(&old, &s).ends_with("Готовы 52 мода из 60. Так было 5 дней назад: с тех пор Modrinth не отвечает."));
        let next = Wait { loader: "fabric".into(), ..Default::default() };
        assert!(text(&next, &s).starts_with("Самая новая сейчас 26.3"));

        let all = State { ready: 57, waits: Vec::new(), off: vec!["Old Mill".into()], ..s };
        let l = line(&p, &w, &all, false, now);
        assert_eq!((l.go, l.how, l.text.as_str()), (true, false, "Готовы 57 модов из 60. Old Mill ещё не вышел: при переходе он выключится."));
        // A game made beside another one: mods to be put in.
        let absent = Wait { absent: vec![Default::default()], ..w.clone() };
        let s = State { all: 4, waits: left(&["Quiet Caves", "Fox Post", "Tiny Boats", "Cloud Shelf"]), ..Default::default() };
        let l = line(&p, &absent, &s, false, now);
        assert_eq!((l.go, l.title.as_str(), l.text.as_str()), (false, "Ждём ещё 4 мода для 26.4", "Quiet Caves, Fox Post, Tiny Boats и Cloud Shelf. Выйдут — поставишь их отсюда."));
        let l = line(&p, &absent, &State { all: 2, ready: 1, came: vec!["Fox Post".into()], waits: left(&["Quiet Caves"]), ..Default::default() }, false, now);
        assert_eq!((l.go, l.put, l.title.as_str(), l.text.as_str()), (true, true, "Для 26.4 вышли: Fox Post", "Ждём Quiet Caves."));

        let theirs = Profile { launcher: crate::launcher::others::MODRINTH.into(), ..p };
        let l = line(&theirs, &w, &all, false, now);
        assert!(l.go && l.how && l.text.contains("Modrinth App"), "{l:?}");
    }

    /// A move does not put in a new version of a mod whose library would be switched off: both stay for later.
    #[test]
    fn a_move_switches_off_what_lacks_its_library() {
        let ctx = egui::Context::default();
        let app = app("wait-plan", &ctx, testkit::fabric_game());
        let r = app.report.as_ref().unwrap();
        let plan = crate::game::checks::plan_move(r, "26.4", &found(&["caves", "shelf"]));
        let names = |l: Vec<usize>| l.into_iter().map(|i| r.items[i].name()).collect::<Vec<_>>();
        assert_eq!(names(plan.update.iter().map(|(i, _)| *i).collect()), ["Quiet Caves"]);
        assert_eq!((names(plan.off.clone()), plan.held.clone()), (vec!["Stone Core"], vec![(1, 2)]));
        assert!(r.items.iter().all(|it| it.kind == Kind::Mod));
        let _ = std::fs::remove_dir_all(&app.root);
    }
}
