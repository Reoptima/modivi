//! «Новая версия игры»: which mods are already out for a newer Minecraft, and the move to it in one batch.

use crate::screens::lists::intro;
use crate::apply::Fix;
use crate::game::model::{Choice, Item, Kind};
use crate::ui::*;
use crate::screens::dialogs::Confirm;
use crate::{App, Tab, net, world};
use crate::game::moving::{self, Why};
use crate::game::{checks, model};
use eframe::egui::{self, Color32, RichText, vec2};
use std::collections::HashMap;

/// The page's state: the game versions to pick from, the one picked, and what was found for it.
#[derive(Default)]
pub(crate) struct Upgrade {
    pub(crate) versions: Option<Result<Vec<(String, bool)>, String>>,
    generation: u64,
    fetching: bool,
    snapshots: bool,
    target: String,
    pub(crate) ready: Option<(String, HashMap<String, model::Remote>, Option<String>)>,
    ready_at: f64, // when that came, for the bar to grow in
    pub(crate) plan: checks::Move, // with it: what moving there does, by the new files themselves
    pub(crate) loader_out: bool, // with it: the loader is out for that version (one Modivi does not put in itself, too)
    wanted: bool,                // opened from «Моя игра» for `target`: checked at once
    checking: bool,
    error: Option<(String, String)>,
}

impl Upgrade {
    /// Shows version `mc` and checks it anew.
    pub(crate) fn show(&mut self, mc: String) {
        (self.wanted, self.target) = (!mc.is_empty(), mc);
    }

    /// Not checked at once, in a test: nobody is asked.
    #[cfg(test)]
    pub(crate) fn stop(&mut self) {
        self.wanted = false;
    }

    /// An answer for game `r`, in a test: the new versions of the mods `ids` need what the ones here do.
    #[cfg(test)]
    pub(crate) fn found(&mut self, mc: &str, found: HashMap<String, model::Remote>, loader: Option<&str>, r: &model::Report) {
        let read = |list: Vec<(std::path::PathBuf, model::Remote)>| {
            let of = |p: &std::path::Path| {
                let mut l = r.items.iter().find(|it| it.path == p).unwrap().local.clone();
                l.depends.retain(|d| d.id != "minecraft");
                l
            };
            (list.into_iter().map(|(p, _)| (p.clone(), of(&p))).collect(), Vec::new())
        };
        self.plan = moving::by_files(r, mc, loader.unwrap_or_default(), &found, read, |_| Vec::new());
        (self.ready, self.loader_out) = (Some((mc.into(), found, loader.map(String::from))), loader.is_some());
    }
}

/// What the background work brings back.
pub(crate) enum Msg {
    Versions(u64, Result<Vec<(String, bool)>, String>),
    Failed(u64, String, String),
    // A newer game: its versions of the files, its Fabric Loader to move with, whether its loader is out at all, and what
    // moving there does.
    Ready(u64, String, HashMap<String, model::Remote>, Option<String>, bool, Box<checks::Move>),
}

/// What a game switch's window shows besides a question: an orange line under the title, how it will go (icon,
/// words, more on hover), the cards of mods each with its list, and when it opened (for the drawings to come in).
pub(crate) struct Switch {
    pub(crate) sub: String,
    notes: Vec<String>, // over the cards: what is not known, or not right
    steps: Vec<(Icon, String, String)>,
    lots: Vec<Lot>,
    opened: f64,
    from: String, // the game's versions, now and then: for the two ways («Поставить рядом»)
    to: String,
}

/// A card in a game switch's window and the list under it: the choices of group `name`, or (no choices
/// of that group) what stays as it is.
pub(crate) struct Lot {
    name: &'static str,
    card: &'static str,  // the same word on the card
    short: &'static str, // under the number
    about: String,       // over the list
    color: Color32,
    icon: Icon,
    keeps: bool, // this card is what stays as it is (`Confirm::kept`), not ticks
}

/// Who moves this game to another version, when Modivi does not: said where its button would be.
pub(crate) fn moved_by(p: &model::Profile) -> Option<String> {
    let loader = model::loader_name(&p.loader);
    if net::loaders::moves(p) {
        None
    } else if !p.official() {
        Some(t!("upgrade-go-theirs", launcher = crate::launcher::others::title(&p.launcher)))
    } else if net::loaders::made_by_hand(p) {
        Some(t!("upgrade-go-own", loader = loader))
    } else {
        Some(t!("upgrade-go-only-fabric-quilt"))
    }
}

impl App {
    /// Forget both pending requests as well as the answers. The next profile can ask immediately.
    pub(crate) fn reset_upgrade(&mut self) {
        let u = &mut self.upgrade;
        u.generation += 1;
        u.versions = None;
        u.ready = None;
        u.fetching = false;
        u.checking = false;
        u.error = None;
        self.setup.memory.forget();
    }

    /// The "new game version" page: which mods are already out for the version you want to move to.
    pub(crate) fn upgrade(&mut self, ui: &mut egui::Ui) {
        let (title, about) = intro(Tab::Upgrade);
        if sub_page_head(ui, Icon::Up, title, about) {
            self.sub_back();
        }
        page_width(ui, PAGE_MAX);
        if self.no_game_card(ui) {
            return;
        }
        let generation = self.upgrade.generation;
        let mc = self.profile().map(|p| p.mc.clone()).unwrap_or_default();
        if self.upgrade.versions.is_none() && !self.upgrade.fetching {
            self.upgrade.fetching = true;
            let mc = mc.clone();
            self.spawn(move || crate::Msg::Upgrade(Msg::Versions(generation, net::loaders::game_versions(&mc))));
        }
        let list = match &self.upgrade.versions {
            None => {
                ui.horizontal(|ui| {
                    crate::ui::spinner(ui);
                    ui.label(t!("upgrade-loading"));
                });
                return;
            }
            Some(Err(e)) => {
                let e = e.clone();
                if crate::ui::failure(ui, &t!("upgrade-error", error = crate::net::say(&e, "Fabric")), &e, true) {
                    self.upgrade.versions = None;
                }
                return;
            }
            Some(Ok(list)) => list.clone(),
        };
        let shown: Vec<&(String, bool)> = list.iter().filter(|(_, release)| *release || self.upgrade.snapshots).collect();
        ui.horizontal(|ui| {
            if shown.is_empty() {
                ui.label(t!("upgrade-newest", version = &mc));
            } else {
                // The one waited for, else the newest.
                if !shown.iter().any(|(v, _)| *v == self.upgrade.target) {
                    let waited = self.wait.kept.as_ref().filter(|w| shown.iter().any(|(v, _)| *v == w.mc));
                    self.upgrade.target = waited.map_or_else(|| shown[0].0.clone(), |w| w.mc.clone());
                }
                ui.label(t!("upgrade-target"));
                let list = egui::ComboBox::from_id_salt("target").width(170.0).selected_text(&self.upgrade.target).roomy(ui, |ui| {
                    for (v, _) in &shown {
                        ui.selectable_value(&mut self.upgrade.target, v.clone(), v.as_str());
                    }
                });
                name_for_reader(&list.response, || t!("upgrade-target"));
                if let Some(r) = &self.report
                    && (primary(ui, !self.upgrade.checking, &t!("upgrade-check"), ACCENT).clicked() | std::mem::take(&mut self.upgrade.wanted))
                    && !self.upgrade.checking
                {
                    self.upgrade.checking = true;
                    self.upgrade.ready = None;
                    self.upgrade.error = None;
                    let (r, t) = (r.clone(), self.upgrade.target.clone());
                    self.spawn(move || {
                        // The mods, and the Fabric or Quilt Loader to move with: both at once. Then the new files themselves.
                        let p = &r.profile;
                        let (ready, loader) = std::thread::scope(|s| {
                            let loader = s.spawn(|| {
                                if crate::screens::beside::can(p) {
                                    return net::loaders::installer_version(&p.loader, &t).map(|v| (v.is_some(), v));
                                }
                                net::loaders::loader_out(&p.loader, &t).map(|out| (out, None))
                            });
                            (net::modrinth::readiness(&r.items, p, &t), loader.join().unwrap_or_else(|_| Err(t!("net-failed"))))
                        });
                        crate::Msg::Upgrade(match (ready, loader) {
                            (Ok(ready), Ok((out, loader))) => {
                                let plan = moving::plan(&r, &t, loader.as_deref().unwrap_or_default(), &ready);
                                Msg::Ready(generation, t, ready, loader, out, Box::new(plan))
                            }
                            (Err(e), _) => Msg::Failed(generation, "Modrinth".into(), e),
                            (_, Err(e)) => Msg::Failed(generation, model::loader_name(&p.loader).into(), e),
                        })
                    });
                }
                if self.upgrade.checking {
                    crate::ui::spinner(ui);
                }
            }
        });
        // A line of its own: beside the picker it went past the right edge in a narrow window.
        tick(ui, &mut self.upgrade.snapshots, t!("upgrade-snapshots")).tip(t!("upgrade-snapshots-tip"));
        ui.add_space(10.0);

        if let Some((site, error)) = &self.upgrade.error {
            crate::ui::failure(ui, &net::say(error, site), error, false);
        }
        // The next version is not out yet, or the one waited for is not checked now: the wait has its card all the same.
        let target = if shown.is_empty() { "" } else { &self.upgrade.target };
        if shown.is_empty() || self.upgrade.ready.is_none() {
            let (target, mods) = (target.to_string(), self.report.as_ref().is_some_and(|r| r.items.iter().any(|it| it.kind == Kind::Mod && it.enabled)));
            let act = crate::screens::wait::page_card(ui, &target, self.wait_state(), target.is_empty() && mods);
            act.into_iter().for_each(|a| self.wait_act(a));
            return;
        }
        // What the card about waiting needs from the wait, before the report is held.
        let waited = self.wait_state().map(|(w, s)| (w.clone(), s.clone()));
        let answer = self.wait_page_answer();
        let (Some(r), Some((t, ready, loader))) = (&self.report, &self.upgrade.ready) else { return };
        let some = !self.upgrade.loader_out || answer.is_some_and(|a| !crate::game::wait::list(r, &a, 0).is_empty());
        // The bar grows in once the answer comes, then everything stands still (no repainting).
        let grow = ((ui.input(|i| i.time) - self.upgrade.ready_at) / 0.9) as f32;
        if grow < 1.0 {
            ui.ctx().request_repaint();
        }
        // One whose library is not out is not ready either, whatever it says itself.
        let plan = &self.upgrade.plan;
        let mods: Vec<(&Item, checks::Ready, Option<Why>)> = r
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| it.kind == Kind::Mod && it.enabled)
            .map(|(i, it)| (it, plan.why(r, i)))
            .map(|(it, why)| (it, if why.is_some() { checks::Ready::NotYet } else { checks::ready_for(it, t, ready) }, why))
            .collect();
        let count = |s: checks::Ready| mods.iter().filter(|(_, x, _)| *x == s).count();
        let (out, likely, not_yet, unknown) = (count(checks::Ready::Out), count(checks::Ready::Likely), count(checks::Ready::NotYet), count(checks::Ready::Unknown));
        if mods.is_empty() {
            banner(ui, GREEN, &t!("upgrade-ok", version = t), &t!("upgrade-ok-none"));
        } else if not_yet + unknown == 0 {
            banner(ui, GREEN, &t!("upgrade-ok", version = t), &t!("upgrade-ok-text", out = out, likely = likely));
        } else {
            let wait = not_yet;
            banner(
                ui,
                ORANGE,
                &t!("upgrade-wait", version = t),
                &if wait == 0 { t!("upgrade-ready-unknown.about") } else { t!("upgrade-wait-text", out = out, all = mods.len(), likely = likely, wait = wait) },
            );
        }
        for note in plan.adds.iter().map(added).chain(notes(r, plan)) {
            hint(ui, &note);
        }
        // Moving there in one go (Fabric only: that is what the launcher's installer is for).
        let (mut go, mut beside) = (None, false);
        let prism = !net::loaders::moves(&r.profile) && crate::screens::beside::can(&r.profile); // it moves the game itself
        card(ui, |ui| {
            egui::Sides::new().shrink_left().show(
                ui,
                |ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t!("upgrade-go-title", version = t)).strong());
                        let own = net::loaders::moves(&r.profile);
                        let about = match (own, loader) {
                            (false, Some(_)) if prism => t!("upgrade-go-prism", launcher = crate::launcher::others::title(&r.profile.launcher), version = t),
                            (true, Some(_)) => t!("upgrade-go-about"),
                            (true, None) => t!("upgrade-go-no-loader", loader = model::loader_name(&r.profile.loader), version = t),
                            _ if r.profile.plain() && r.profile.official() => t!("upgrade-go-plain", version = t),
                            _ => moved_by(&r.profile).unwrap_or_default(),
                        };
                        ui.add(egui::Label::new(RichText::new(about).weak()).wrap());
                    });
                },
                |ui| {
                    if prism && loader.is_some() {
                        beside = primary(ui, !self.queue.busy_with(&self.root), &t!("upgrade-go-beside"), ACCENT).clicked();
                    }
                    if let (Some(l), true) = (loader, net::loaders::moves(&r.profile))
                        && primary(ui, !self.queue.busy_with(&self.root), &t!("upgrade-go", version = t), ACCENT).clicked()
                    {
                        go = Some((t.clone(), l.clone()));
                    }
                },
            );
        });
        let act = if mods.is_empty() { None } else { crate::screens::wait::page_card(ui, t, waited.as_ref().map(|(w, s)| (w, s)), some) };
        let order = [checks::Ready::Out, checks::Ready::Likely, checks::Ready::NotYet, checks::Ready::Unknown];
        let parts: Vec<(usize, Color32)> = order.iter().map(|&s| (count(s), look(s).0)).collect();
        if !mods.is_empty() {
            ready_bar(ui, &parts, grow).tip(t!("upgrade-bar-tip"));
            ui.add_space(8.0);
        }
        // Cards to pick a group; its mods are listed below. The ones that need a decision come first.
        let shown: Vec<checks::Ready> = order.into_iter().filter(|&s| count(s) > 0).collect();
        let pick_id = egui::Id::unique("upgrade-pick");
        let mut pick = ui.data(|d| d.get_temp::<u8>(pick_id)).and_then(|k| shown.iter().copied().find(|&s| s as u8 == k));
        let pick_now = pick.or_else(|| [checks::Ready::NotYet, checks::Ready::Unknown, checks::Ready::Likely, checks::Ready::Out].into_iter().find(|s| shown.contains(s)));
        if !shown.is_empty() {
            ui.columns(shown.len(), |cols| {
                for (col, &s) in cols.iter_mut().zip(&shown) {
                    let (color, icon_, label, sub, about) = look(s);
                    let n = (count(s) as f32 * ease(grow)).round() as usize;
                    if pick_card(col, icon_, n, &label, &sub, color, pick_now == Some(s)).tip(about).clicked() {
                        pick = Some(s);
                    }
                }
            });
        }
        if let Some(s) = pick {
            ui.data_mut(|d| d.insert_temp(pick_id, s as u8));
        }
        ui.add_space(8.0);
        if let Some(s) = pick.or(pick_now) {
            let (color, icon_, _, _, about) = look(s);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                crate::ui::icons::show(ui, icon_, 18.0, color);
                ui.add(egui::Label::new(RichText::new(about).strong().color(color)).wrap());
            });
            ui.add_space(2.0);
            for (it, _, held) in mods.iter().filter(|(_, x, _)| *x == s) {
                ui.horizontal(|ui| {
                    icon(ui, icon_of(it), it.name(), 22.0);
                    ui.label(it.name());
                    if model::is_library(it) {
                        ui.label(RichText::new(t!("upgrade-library")).small().weak());
                    }
                    if let Some(why) = held {
                        let text = match why {
                            Why::Needs(library) => t!("upgrade-held", library = library),
                            Why::Clash(problem) => problem.clone(),
                        };
                        ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
                    }
                    if let Some(v) = ready.get(&it.local.sha1).filter(|_| s == checks::Ready::Out) {
                        ui.label(RichText::new(t!("upgrade-version", version = &v.version)).weak());
                    }
                });
            }
        }
        for kind in [Kind::Pack, Kind::Shader] {
            let list: Vec<&Item> = r.items.iter().filter(|it| it.kind == kind && it.enabled).collect();
            if !list.is_empty() {
                let ok = list.iter().filter(|it| checks::ready_for(it, t, ready) == checks::Ready::Out).count();
                let text = if kind == Kind::Pack { t!("upgrade-packs", ok = ok, all = list.len()) } else { t!("upgrade-shaders", ok = ok, all = list.len()) };
                hint(ui, &text);
            }
        }
        if let Some((t, l)) = go {
            self.switch_question(&t, &l);
        }
        if beside {
            self.beside_question(None);
        }
        if let Some(act) = act {
            self.wait_act(act);
        }
    }

    /// The question before moving to game version `mc`: Fabric or Quilt Loader `loader` for it, the launcher switched,
    /// files with a version for it updated, mods that will not run there switched off, the worlds copied before all that.
    /// All in one batch, so «Что менял Modivi» brings everything back at once. Drawn as a story: how it will go (steps),
    /// the worlds, and three cards — what will run and what will not — each opening its list.
    fn switch_question(&mut self, mc: &str, loader: &str) {
        let copied = self.worlds_to_copy(mc);
        let Some(r) = &self.report else { return };
        let plan = &self.upgrade.plan;
        let release = self.upgrade.versions.as_ref().and_then(|v| v.as_ref().ok()).is_none_or(|v| v.iter().any(|(x, rel)| x == mc && *rel));
        let sub = if release { String::new() } else { t!("upgrade-switch-test") };
        let worlds: Vec<String> = world::mods::at_risk(r, &plan.gone()).into_iter().flat_map(|(_, w)| w).fold(Vec::new(), |mut all, w| {
            if !all.contains(&w) {
                all.push(w);
            }
            all
        });
        let warn: Vec<String> = (!worlds.is_empty())
            .then(|| t!("upgrade-switch-worlds", place = world::mods::place(&worlds), mc = mc))
            .into_iter()
            .collect();
        let item = |i: usize| &r.items[i];
        let (up, keep, off) = (ts!("upgrade-switch-up"), ts!("upgrade-switch-keep"), ts!("upgrade-switch-off"));
        let mut choices: Vec<Choice> = Vec::new();
        // What is new here comes first: among sixty updates nobody would find it.
        for a in &plan.adds {
            choices.push(Choice { look: None, group: up, text: added(a), more: String::new(), fix: Fix::Get { kind: Kind::Mod, new: a.new.clone() }, on: true });
        }
        for kind_mod in [true, false] {
            for (i, v) in plan.update.iter().filter(|(i, _)| (item(*i).kind == Kind::Mod) == kind_mod) {
                let to = format!("{}{}", v.version, tag(&v.channel));
                let text = t!("main-update-line", name = item(*i).name(), from = version_of(item(*i)), to = to);
                choices.push(Choice { look: None, group: up, text, more: String::new(), fix: Fix::Update { kind: item(*i).kind, old: item(*i).path.clone(), new: v.clone() }, on: true });
            }
        }
        for &i in &plan.off {
            choices.push(Choice { look: None, group: off, text: item(i).name().to_string(), more: String::new(), fix: Fix::Disable(item(i).path.clone()), on: true });
        }
        for i in plan.held.iter().map(|h| h.0).chain(plan.lacks.iter().map(|l| l.item)) {
            let Some(text) = behind(r, plan, i) else { continue };
            choices.push(Choice { look: None, group: off, text, more: String::new(), fix: Fix::Disable(item(i).path.clone()), on: true });
        }
        let kept = plan.keep.iter().map(|&(i, why)| t!("upgrade-switch-kept", name = item(i).name(), why = why)).collect();
        let lots = vec![
            Lot {
                name: up,
                card: ts!("upgrade-switch-up.card"),
                short: ts!("upgrade-switch-up.short"),
                about: t!("upgrade-switch-up.about", mc = mc),
                color: ACCENT,
                icon: Icon::Up,
                keeps: false,
            },
            Lot {
                name: keep,
                card: ts!("upgrade-switch-keep.card"),
                short: ts!("upgrade-switch-keep.short"),
                about: t!("upgrade-switch-keep.about"),
                color: *BLUE,
                icon: Icon::Check,
                keeps: true,
            },
            Lot {
                name: off,
                card: ts!("upgrade-switch-off.card"),
                short: ts!("upgrade-switch-off.short"),
                about: t!("upgrade-switch-off.about"),
                color: *ORANGE,
                icon: Icon::Power,
                keeps: false,
            },
        ];
        let mut steps = vec![
            (Icon::Gear, t!("upgrade-step-loader", name = model::loader_name(&r.profile.loader), loader = loader, mc = mc), t!("upgrade-step-loader.tip")),
            (Icon::Cube, t!("upgrade-step-mods"), t!("upgrade-step-mods.tip")),
            (Icon::Play, t!("upgrade-step-play"), t!("upgrade-step-play.tip", mc = mc)),
            (Icon::Clock, t!("upgrade-step-undo"), t!("upgrade-step-undo.tip")),
        ];
        if copied.is_some() {
            steps.insert(0, (Icon::Copy, t!("upgrade-step-worlds"), t!("upgrade-step-worlds.tip")));
        }
        let opened = self.ctx.input(|i| i.time);
        self.ask.open = Some(Confirm {
            title: t!("upgrade-switch", mc = mc),
            ok: t!("upgrade-switch.ok", mc = mc),
            danger: !warn.is_empty(),
            warn,
            choices,
            kept,
            fixes: vec![Fix::Loader { version: loader.to_string(), mc: mc.to_string() }],
            switch: Some(Switch { sub, notes: notes(r, plan), steps, lots, opened, from: r.profile.mc.clone(), to: mc.to_string() }),
            worlds: copied,
            agreed: plan.agreed.clone(),
            ..Default::default()
        });
    }

    pub(crate) fn upgrade_msg(&mut self, m: Msg) {
        match m {
            Msg::Versions(g, v) if g == self.upgrade.generation => {
                self.upgrade.versions = Some(v);
                self.upgrade.fetching = false;
            }
            Msg::Failed(g, site, e) if g == self.upgrade.generation => {
                self.upgrade.error = Some((site, e));
                self.upgrade.ready = None;
                self.upgrade.checking = false;
            }
            Msg::Ready(g, t, ready, loader, out, plan) if g == self.upgrade.generation => {
                self.upgrade.ready = Some((t, ready, loader));
                (self.upgrade.loader_out, self.upgrade.plan) = (out, *plan);
                self.upgrade.ready_at = self.ctx.input(|i| i.time);
                self.upgrade.checking = false;
                self.wait_checked();
            }
            _ => {} // another installation
        }
    }
}

/// A mod that comes with the move, and for whom.
pub(crate) fn added(a: &moving::Add) -> String {
    t!("upgrade-switch-add", name = &a.title, version = &a.new.version, names = crate::screens::wait::names(&a.users.iter().map(String::as_str).collect::<Vec<_>>(), 4))
}

/// Mod `i` with why it stays behind, when it has a version for that game.
pub(crate) fn behind(r: &model::Report, plan: &checks::Move, i: usize) -> Option<String> {
    let name = r.items[i].name();
    Some(match plan.why(r, i)? {
        Why::Needs(library) => t!("upgrade-switch-held", name = name, library = library),
        Why::Clash(problem) => t!("upgrade-switch-kept", name = name, why = problem),
    })
}

/// What the player is to know of the move besides the lists: the new files that were not read to the end, and the
/// problems there will be.
pub(crate) fn notes(r: &model::Report, plan: &checks::Move) -> Vec<String> {
    let names: Vec<&str> = plan.unread.iter().map(|&i| r.items[i].name()).collect();
    let unread = (!names.is_empty()).then(|| t!("upgrade-switch-unread", names = crate::screens::wait::names(&names, 6)));
    unread.into_iter().chain(plan.rest.iter().cloned()).collect()
}

/// What the choices left unticked in a move bring: the player was told a mod left as it is may not run there.
pub(crate) fn left_as_is(r: &model::Report, plan: &checks::Move, choices: &[Choice]) -> Vec<String> {
    let id = |ch: &Choice| match &ch.fix {
        Fix::Update { old, .. } | Fix::Disable(old) => r.items.iter().find(|it| &it.path == old).map(model::Item::id),
        Fix::Get { new, .. } => plan.adds.iter().find(|a| a.new.sha1 == new.sha1).map(|a| a.id.clone()),
        _ => None,
    };
    choices.iter().filter(|ch| !ch.on).filter_map(id).map(|id| format!("*|{id}")).collect()
}

#[test]
fn old_installation_answers_are_ignored() {
    let ctx = egui::Context::default();
    let mut app = App::before_check(&ctx, crate::testkit::game_folder("old-upgrade"));
    app.upgrade.fetching = true;
    app.upgrade.checking = true;
    let old = app.upgrade.generation;
    app.reset_upgrade();
    assert!(!app.upgrade.fetching && !app.upgrade.checking);
    app.upgrade_msg(Msg::Versions(old, Ok(vec![])));
    app.upgrade_msg(Msg::Ready(old, "old".into(), HashMap::new(), None, false, Default::default()));
    assert!(app.upgrade.ready.is_none() && app.upgrade.versions.is_none());
    app.upgrade_msg(Msg::Versions(app.upgrade.generation, Ok(vec![])));
    assert!(app.upgrade.versions.is_some());
    app.upgrade.checking = true;
    app.upgrade_msg(Msg::Failed(old, "Fabric".into(), "old".into()));
    assert!(app.upgrade.checking);
    app.upgrade_msg(Msg::Failed(app.upgrade.generation, "Fabric".into(), "offline".into()));
    assert!(!app.upgrade.checking && app.upgrade.ready.is_none() && app.upgrade.error.is_some());
}

/// Moving to another game version puts the loader's usual version in: offered for one, not in place of a version made by
/// hand, whose arguments and libraries would be gone from the game.
#[test]
fn a_version_made_by_hand_is_not_moved() {
    use crate::testkit;
    let ctx = egui::Context::default();
    let root = testkit::game_folder("hand-upgrade");
    let mut app = App::before_check(&ctx, root.clone());
    let mut win = testkit::Window::new(&ctx, 1000.0, 900.0);
    for (id, moves) in [("fabric-loader-0.20.1-26.3", true), ("With friends", false)] {
        let p = crate::game::model::Profile { id: id.into(), loader_here: true, ..testkit::fabric_game() };
        (app.profiles, app.sel, app.tab) = (vec![p.clone()], 0, Tab::Upgrade);
        app.report = Some(crate::game::model::Report { profile: p, online: Some(String::new()), ..Default::default() });
        app.upgrade.versions = Some(Ok(vec![("26.4".into(), true)]));
        app.upgrade.found("26.4", HashMap::new(), Some("0.21.0"), app.report.as_ref().unwrap());
        let tree = win.settle(&mut app);
        for (text, there) in [(t!("upgrade-go", version = "26.4"), moves), (t!("upgrade-go-about"), moves), (t!("upgrade-go-own", loader = "Fabric"), !moves)] {
            assert_eq!(testkit::node(&tree, &text).is_some(), there, "{id}: {text}");
        }
    }
    let _ = std::fs::remove_dir_all(root);
}

/// How a readiness state looks everywhere: colour, icon, card words, and what it means.
fn look(s: checks::Ready) -> (Color32, Icon, String, String, String) {
    match s {
        checks::Ready::Out => (*ACCENT_TEXT, Icon::Up, t!("upgrade-ready-out"), t!("upgrade-ready-out.sub"), t!("upgrade-ready-out.about")),
        checks::Ready::Likely => (*BLUE, Icon::Check, t!("upgrade-ready-likely"), t!("upgrade-ready-likely.sub"), t!("upgrade-ready-likely.about")),
        checks::Ready::NotYet => (*ORANGE, Icon::Clock, t!("upgrade-ready-not-yet"), t!("upgrade-ready-not-yet.sub"), t!("upgrade-ready-not-yet.about")),
        checks::Ready::Unknown => (*GRAY, Icon::Help, t!("upgrade-ready-unknown"), t!("upgrade-ready-unknown.sub"), t!("upgrade-ready-unknown.about")),
    }
}

/// One bar split into coloured parts by count, growing in from the left (`grow`: 0..1).
fn ready_bar(ui: &mut egui::Ui, parts: &[(usize, Color32)], grow: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 14.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 7.0, ui.visuals().extreme_bg_color);
    let total = parts.iter().map(|x| x.0).sum::<usize>().max(1) as f32;
    let reach = rect.left() + rect.width() * ease(grow);
    let mut x = rect.left();
    for &(n, color) in parts.iter().filter(|x| x.0 > 0) {
        let end = x + rect.width() * n as f32 / total;
        let (l, r) = (x, end.min(reach));
        if r > l {
            // Round only the ends of the whole bar; a hairline gap between parts.
            let round = |at_end: bool| if at_end { 7 } else { 0 };
            let cr = egui::CornerRadius { nw: round(l <= rect.left()), sw: round(l <= rect.left()), ne: round(r >= rect.right() - 0.5), se: round(r >= rect.right() - 0.5) };
            let gap = if l > rect.left() { 1.0 } else { 0.0 };
            p.rect_filled(egui::Rect::from_min_max(egui::pos2(l + gap, rect.top()), egui::pos2(r, rect.bottom())), cr, color);
        }
        x = end;
    }
    resp
}

/// The middle of a game switch's window: how it will go, the worlds, and a card for each lot of mods that
/// opens its list. `t`: seconds since the window opened — the steps light up one after another and the
/// numbers count up, then everything stands still (no more repainting). True: «Поставить рядом» was picked instead.
pub(crate) fn switch_body(ui: &mut egui::Ui, c: &mut Confirm, now: f64) -> bool {
    let Confirm { switch: Some(s), worlds, warn, kept, choices, .. } = c else { return false };
    let beside = crate::screens::beside::ways(ui, false, &s.from, &s.to);
    let t = (now - s.opened) as f32;
    if t < 2.0 {
        ui.ctx().request_repaint();
    }
    nav_caption(ui, &t!("upgrade-window-how"));
    steps_strip(ui, &s.steps, t);
    if let Some(w) = worlds {
        world::copies_move::worlds_box(ui, w, warn);
    }
    nav_caption(ui, &t!("upgrade-window-mods"));
    for note in &s.notes {
        point(ui, *ORANGE, note.as_str());
    }
    let size: Vec<usize> = s.lots.iter().map(|l| if l.keeps { kept.len() } else { choices.iter().filter(|ch| ch.group == l.name).count() }).collect();
    let shown: Vec<usize> = (0..s.lots.len()).filter(|&k| size[k] > 0).collect();
    let id = egui::Id::unique("switch-lot");
    let mut pick = ui.data(|d| d.get_temp::<usize>(id)).filter(|k| shown.contains(k)).or_else(|| shown.first().copied());
    if !shown.is_empty() {
        ui.columns(shown.len(), |cols| {
            for (col, &k) in cols.iter_mut().zip(&shown) {
                let l = &s.lots[k];
                let n = if l.keeps { kept.len() } else { choices.iter().filter(|ch| ch.group == l.name && ch.on).count() };
                let n = (n as f32 * ease((t - 0.8) / 0.7)).round() as usize; // counts up once
                if pick_card(col, l.icon, n, l.card, l.short, l.color, pick == Some(k)).clicked() {
                    pick = Some(k);
                }
            }
        });
    }
    let Some(k) = pick else { return beside };
    ui.data_mut(|d| d.insert_temp(id, k));
    let (name, keeps) = (s.lots[k].name, s.lots[k].keeps);
    ui.add_space(6.0);
    hint(ui, &s.lots[k].about);
    if keeps {
        for line in kept.iter() {
            ui.label(line);
        }
        return beside;
    }
    if size[k] > 1 {
        ui.horizontal(|ui| {
            for (label, on) in [(t!("upgrade-window-tick-all"), true), (t!("upgrade-window-untick-all"), false)] {
                if crate::ui::small_button(ui, label).clicked() {
                    choices.iter_mut().filter(|ch| ch.group == name).for_each(|ch| ch.on = on);
                }
            }
        });
    }
    for ch in choices.iter_mut().filter(|ch| ch.group == name) {
        tick(ui, &mut ch.on, ch.text.as_str());
    }
    beside
}

/// Steps in a row joined by a line: an icon in a ring and a couple of short lines under each, more words on
/// hover. They light up one after another (`t`: seconds since shown), each with a small pop.
fn steps_strip(ui: &mut egui::Ui, steps: &[(Icon, String, String)], t: f32) {
    let n = steps.len().max(1);
    let col = ui.available_width() / n as f32;
    // Words too long for their step go on below: in some languages the lines of two steps would run into each other.
    let words: Vec<_> = steps
        .iter()
        .map(|(_, words, _)| {
            let mut job = egui::text::LayoutJob::simple(words.clone(), egui::FontId::proportional(14.5), egui::Color32::PLACEHOLDER, col - 8.0);
            job.halign = egui::Align::Center;
            job.sections.iter_mut().for_each(|s| s.format.line_height = Some(19.0));
            ui.painter().layout_job(job)
        })
        .collect();
    let tall = words.iter().map(|g| g.size().y).fold(38.0, f32::max);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0 + tall), egui::Sense::hover());
    let center = |k: usize| egui::pos2(rect.left() + col * (k as f32 + 0.5), rect.top() + 26.0);
    let lit = |k: usize| ease((t - 0.1 - k as f32 * 0.3) / 0.35);
    let (weak, text) = (ui.visuals().weak_text_color(), ui.visuals().text_color());
    let p = ui.painter();
    for k in 1..n {
        let (a, b) = (center(k - 1) + vec2(26.0, 0.0), center(k) - vec2(26.0, 0.0));
        p.line_segment([a, b], egui::Stroke::new(2.0, weak.gamma_multiply(0.35)));
        let fill = lit(k);
        if fill > 0.0 {
            p.line_segment([a, a + (b - a) * fill], egui::Stroke::new(2.0, ACCENT));
        }
    }
    for (k, ((icon, _, tip), words)) in steps.iter().zip(words).enumerate() {
        let (at, on) = (center(k), lit(k));
        let ring = weak.lerp_to_gamma(ACCENT, on);
        let r = 21.0 + (on * std::f32::consts::PI).sin() * 3.0;
        p.circle_filled(at, r, ACCENT.gamma_multiply(0.06 + 0.12 * on));
        p.circle_stroke(at, r, egui::Stroke::new(1.5, ring));
        crate::ui::icons::paint(p, egui::Rect::from_center_size(at, vec2(20.0, 20.0)), *icon, ring);
        p.galley(egui::pos2(at.x, rect.top() + 56.0), words, weak.lerp_to_gamma(text, on));
        let cell = egui::Rect::from_center_size(egui::pos2(at.x, rect.center().y), vec2(col, rect.height()));
        ui.interact(cell, egui::Id::unique(("switch-step", k)), egui::Sense::hover()).tip(tip.as_str());
    }
}
