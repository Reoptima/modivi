//! The same version change from a problem, a mod page or the versions window.
use crate::{App, Tab, apply::Fix, game::{care, model::{Cause, Item, Issue, Report}, rollback::Request}, ui::*, world::copies_move::{Worlds, short_line, worlds_box}};
use eframe::egui::{self, Button, RichText, vec2};
use std::path::PathBuf;

pub(crate) struct Outcome {
    pub req: Box<Request>,
    pub result: Result<PathBuf, String>,
}

pub(crate) fn minecraft(issue: &Issue) -> Option<usize> {
    match &issue.cause {
        Some(Cause::Version(i, id)) if id == "minecraft" => Some(*i),
        _ => None,
    }
}

/// The mod another version of which mends this problem: one made for another game version, or that one of two
/// clashing mods an earlier version of which is known to get on with the other.
pub(crate) fn subject(issue: &Issue, items: &[Item]) -> Option<usize> {
    match issue.clash() {
        Some((a, b)) => [a, b].into_iter().find(|&i| items.get(i).is_some_and(|it| it.previous.is_some())),
        None => minecraft(issue),
    }
}

/// Why it is a problem, for the mod `it`. Where an earlier version of one of two clashing mods mends it: that it is this
/// version of it, whichever of them is asked about; the problem's own words tell to keep one of the two.
pub(crate) fn reason(issue: &Issue, it: &Item, r: &Report) -> String {
    if let Some(Cause::Pair("breaks" | "modrinth", a, b, _)) = &issue.cause && let Some(i) = subject(issue, &r.items) {
        let other = if i == *a { *b } else { *a };
        return t!("replacement-clash", name = r.items[i].name(), other = r.items[other].name());
    }
    if minecraft(issue).is_some() && let Some(d) = it.local.depends.iter().find(|d| d.id == "minecraft") {
        let (_, rule) = crate::game::checks::rule(d);
        if !rule.is_empty() {
            return t!("replacement-needs", rule = rule, game = &r.profile.mc);
        }
    }
    issue.text.clone()
}

#[derive(PartialEq)]
pub(crate) enum Action { None, Versions, Page, Apply, Cancel, Off, Space }

/// The card of a problem another version of `it` mends. `named`: with its picture, its name and a way to its page;
/// on its own page these are there already.
pub(crate) fn problem(ui: &mut egui::Ui, issue: &Issue, it: &Item, r: &Report, named: bool, queued: bool, fixes: &mut Vec<Fix>) -> Action {
    let mut action = Action::None;
    ui.horizontal_top(|ui| {
        if named { icon(ui, icon_of(it), it.name(), 48.0); }
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            if named {
                ui.add(egui::Label::new(RichText::new(format!("{} {}", it.name(), version_of(it))).size(19.0).strong()).wrap());
            }
            let text = reason(issue, it, r);
            if named { ui.add(egui::Label::new(&text).wrap()); }
            else {
                ui.horizontal_top(|ui| {
                    let color = level_color(issue.level);
                    icons::show(ui, Icon::Alert, 18.0, *color);
                    ui.add(egui::Label::new(RichText::new(&text).size(18.0).color(color)).wrap());
                });
            }
            if let Some(v) = &it.previous {
                hint(ui, &t!("replacement-found", game = &r.profile.mc, version = &v.version));
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(v) = &it.previous
                    && ui.add_enabled(!queued, green_button(Icon::Undo, 15.0, t!("versions-back", version = &v.version))).clicked()
                    && let Some(f) = Request::make(it, &r.profile, *v.clone(), true)
                {
                    fixes.push(f);
                }
                if it.current.is_some() && ui.add_enabled(!queued, Button::new(t!("pages-other-versions"))).clicked() {
                    action = Action::Versions;
                }
                if let Some((label, fix)) = &issue.fix && (named || !issue.off || issue.clash().is_some())
                    && super::home::fix_button(ui, Button::new(label), !queued, super::home::remove_tip(fix), &text)
                {
                    fixes.push(fix.clone());
                }
                if named && link_button(ui, t!("replacement-about")).clicked() { action = Action::Page; }
            });
        });
    });
    action
}

fn comparison(ui: &mut egui::Ui, req: &Request, it: Option<&Item>) {
    egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(12.0).inner_margin(14).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let wide = ui.available_width() >= 460.0 && req.from.chars().count() + req.new.version.chars().count() < 26;
        let labels = |ui: &mut egui::Ui| {
            ui.horizontal_top(|ui| {
                icon(ui, it.map_or("", icon_of), &req.name, 48.0);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(&req.name).strong().size(18.0)).wrap());
                    hint(ui, &req.profile.label());
                });
            });
        };
        let versions = |ui: &mut egui::Ui| {
            ui.spacing_mut().item_spacing.x = 32.0;
            ui.columns(2, |cols| {
                hint(&mut cols[0], &t!("versions-now"));
                cols[0].add(egui::Label::new(RichText::new(&req.from).size(18.0)).wrap());
                let center = egui::pos2(cols[1].max_rect().left()-15.0, cols[1].cursor().top()+22.0);
                icons::paint(cols[1].painter(), egui::Rect::from_center_size(center,vec2(16.0,16.0)), Icon::Right, cols[1].visuals().weak_text_color());
                hint(&mut cols[1], &t!("replacement-selected"));
                cols[1].add(egui::Label::new(RichText::new(&req.new.version).size(18.0).color(GREEN)).wrap());
            });
        };
        if wide {
            let w = ui.available_width() * 0.6;
            ui.horizontal_top(|ui| {
                ui.allocate_ui(vec2(w, 0.0), |ui| { ui.set_width(w); labels(ui); });
                ui.vertical(versions);
            });
        } else {
            labels(ui);
            ui.add_space(6.0);
            versions(ui);
        }
    });
}

/// What worlds lose with that version, and their copies made first.
#[derive(Default)]
struct Risk<'a> {
    warn: &'a [String],
    worlds: Option<&'a mut Worlds>,
}

fn popup(ctx: &egui::Context, req: &mut Request, it: Option<&Item>, pinned: bool, failure: Option<&str>, mut risk: Risk<'_>) -> Action {
    let mut action = Action::None;
    let title = if failure.is_some() { t!("replacement-failed") } else { t!("replacement-title", version = &req.new.version) };
    let screen = ctx.content_rect();
    let closed = dismissible(ctx, "replacement", (screen.width()-76.0).clamp(180.0,640.0), &title, |ui| {
        ui.add_space(8.0);
        let short = risk.worlds.as_ref().is_some_and(|w| w.short());
        let room = (screen.height() - if ui.available_width() < 520.0 { 230.0 } else { 180.0 } - if short { 30.0 } else { 0.0 }).max(100.0);
        let body = egui::ScrollArea::vertical().max_height(room).id_salt(("replacement-body",failure.is_some())).roomy(ui, |ui| {
            comparison(ui, req, it);
            ui.add_space(12.0);
            if let Some(error) = failure {
                banner(ui, ORANGE, &t!("replacement-stopped"), error);
                if it.is_some() { ui.label(t!("replacement-kept", version = &req.from)); }
            } else {
                ui.add(egui::Label::new(t!("main-rollback-check")).wrap());
                ui.add_space(8.0);
                banner(ui, ORANGE, &t!("windows-careful"), &risk.warn.join("\n"));
                ui.add_space(8.0);
                if let Some(w) = &mut risk.worlds {
                    worlds_box(ui, w, &[]);
                    ui.add_space(4.0);
                }
                if pinned { req.pin = true; }
                ui.add_enabled_ui(!pinned, |ui| {
                    tick(ui, &mut req.pin, t!("replacement-pin", version = &req.new.version));
                });
                hint(ui, &if pinned { t!("care-pin-on") } else if req.pin { t!("replacement-skip") } else { t!("replacement-allow") });
                ui.add_space(8.0);
                hint(ui, &t!("replacement-copy", version = &req.from));
            }
        });
        fade_below(ui, &body);
        ui.separator();
        if let Some(w) = risk.worlds.as_ref().filter(|_| short) && short_line(ui, w) {
            action = Action::Space;
        }
        let ready = risk.worlds.as_ref().is_none_or(|w| w.known() && !w.short());
        // As every question: the button that does it, «Отмена» after it, then the link.
        ui.horizontal_wrapped(|ui| {
            if failure.is_some() {
                if ui.add_enabled(it.is_some_and(|it| it.current.is_some()), green_button(Icon::Left, 15.0, t!("pages-other-versions"))).clicked() {
                    action = Action::Versions;
                }
                if it.is_some_and(|it| it.enabled) && ui.button(t!("pages-switch-off")).clicked() { action = Action::Off; }
            } else if ui.add_enabled(it.is_some() && ready, green_button(Icon::Check, 15.0, t!("replacement-apply"))).clicked() {
                action = Action::Apply;
            }
            if ui.button(if failure.is_some() { t!("common-close") } else { t!("common-cancel") }).clicked() { action = Action::Cancel; }
            if failure.is_none() && it.is_some_and(|it| it.current.is_some()) && link_button(ui, t!("pages-other-versions")).clicked() { action = Action::Versions; }
        });
    });
    if closed { Action::Cancel } else { action }
}

impl App {
    pub(crate) fn replacing(&self) -> bool {
        self.ask.open.as_ref().is_some_and(|c| c.choices.len() == 1 && c.fixes.is_empty() && matches!(c.choices[0].fix, Fix::Rollback(_)))
    }

    pub(crate) fn replacement_window(&mut self, ctx: &egui::Context) {
        let Some(c) = &mut self.ask.open else { return };
        let Fix::Rollback(req) = &mut c.choices[0].fix else { return };
        let report = self.report.as_ref().filter(|r| r.profile == req.profile);
        let it = report.and_then(|r| r.items.iter().find(|it| it.path == req.old && it.local.sha1 == req.original));
        let pinned = report.zip(it).is_some_and(|(r,it)| care::pinned(r,it));
        let path = req.old.clone();
        let action = popup(ctx, req, it, pinned, None, Risk { warn: &c.warn, worlds: c.worlds.as_mut() });
        match action {
            Action::Apply => {
                self.close_versions();
                self.page.going = None;
                self.confirm_go();
            }
            Action::Cancel | Action::Versions => {
                self.page.going = None;
                if let Some(c) = self.ask.open.take() { self.asked_back(c.from); }
                if action == Action::Versions && self.page.versions_of.is_none() { self.open_versions(path); }
            }
            Action::Space => {
                self.page.going = None;
                self.ask.open = None;
                self.close_versions();
                self.open_space();
            }
            _ => {}
        }
    }

    pub(crate) fn replacement_failure(&mut self, ctx: &egui::Context, fixes: &mut Vec<Fix>) {
        if self.home.replacement.as_ref().is_some_and(|outcome| self.profile() != Some(&outcome.req.profile)) {
            self.home.replacement = None;
            return;
        }
        let Some(outcome) = &mut self.home.replacement else { return };
        let Err(error) = &outcome.result else { return };
        let req = &mut outcome.req;
        let Some(r) = self.report.as_ref().filter(|r| r.profile == req.profile) else { return };
        let it = r.items.iter().find(|it| it.path == req.old && it.local.sha1 == req.original);
        let path = req.old.clone();
        let action = popup(ctx, req, it, false, Some(error), Risk::default());
        if action != Action::None { self.home.replacement = None; }
        match action {
            Action::Versions => self.open_versions(path),
            Action::Off => fixes.push(Fix::Toggle { kind: crate::game::model::Kind::Mod, path, on: false }),
            _ => {}
        }
    }

    pub(super) fn restore_replacement(&mut self, b: crate::game::changes::Batch, from: &str, version: &str) {
        self.undo_question(b, None);
        if let Some(c) = &mut self.ask.open {
            c.title = t!("replacement-title", version = from);
            c.notes.insert(0, t!("replacement-undo", version = version, from = from));
        }
    }

    pub(crate) fn replacement_success(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(outcome) = &self.home.replacement else { return false };
        let Ok(batch) = &outcome.result else { return false };
        let Some((b,_)) = self.home.last.as_ref().filter(|(b,_)| b.path == *batch) else { return false };
        let req = &outcome.req;
        let Some(r) = self.report.as_ref().filter(|r| r.profile == req.profile) else { return false };
        let Some(i) = r.items.iter().position(|it| it.local.sha1 == req.new.sha1) else { return false };
        let it = &r.items[i];
        let (mut page, mut undo) = (false, false);
        ui.add_space(12.0);
        card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                icon(ui, icon_of(it), it.name(), 40.0);
                ui.vertical(|ui| {
                    ui.strong(t!("replacement-installed", name = it.name(), version = &req.new.version));
                    hint(ui, &if care::pinned(r,it) { t!("care-pin-on") } else { t!("replacement-allow") });
                });
                page = link_button(ui, t!("replacement-about")).clicked();
                undo = ui.add_enabled(!self.queue.busy_with(&self.root), Button::new((undo_icon(15.0,None), t!("versions-back", version = &req.from)))).clicked();
            });
        });
        if page { self.open_page(super::mod_page::page_for(r, i, Tab::Home)); }
        else if undo {
            let (from, installed) = (req.from.clone(), req.new.version.clone());
            self.restore_replacement(b.clone(), &from, &installed);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::model::Remote, testkit};
    use egui::accesskit::{ActionRequest, Role, TreeId, TreeUpdate};

    fn game(label: &str) -> (App, testkit::Window, Fix) {
        let root = testkit::game_folder(label);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let p = testkit::fabric_game();
        app.profiles = vec![p.clone()];
        let mut it = testkit::fabric_mod("mods/long.jar", "Demo", "3.0", &[("minecraft", ">=27")], &[]);
        it.local.name = "Luminous pathways through the underground · ".repeat(3);
        it.path = root.join("mods/long.jar");
        it.local.sha1 = "a".repeat(40);
        let old = Remote { project:"demo".into(), version:"3.0".into(), version_id:"new".into(), date:"2026-03-01".into(), sha1:it.local.sha1.clone(), ..Default::default() };
        let new = Remote { version:"2.0".into(), version_id:"earlier".into(), date:"2026-01-01".into(), sha1:"b".repeat(40), ..old.clone() };
        it.current = Some(old);
        it.previous = Some(Box::new(new.clone()));
        let fix = Request::make(&it, &p, new, true).unwrap();
        let mut r = Report { profile:p, items:vec![it], online:Some(String::new()), ..Default::default() };
        r.issues = crate::game::checks::check(&r, &Default::default()).0;
        app.report = Some(r);
        (app, testkit::Window::new(&ctx, 900.0, 560.0), fix)
    }

    fn click(tree: &TreeUpdate, text: &str) -> Vec<egui::Event> {
        let (id, n) = tree.nodes.iter().find(|(_, n)| n.label() == Some(text) && matches!(n.role(), Role::Button | Role::CheckBox)).unwrap_or_else(|| panic!("{text}"));
        let b = n.bounds().unwrap();
        assert!(b.x0 >= 0. && b.x1 <= 900. && b.y0 >= 0. && b.y1 <= 560., "{text} {b:?}");
        vec![egui::Event::AccessKitActionRequest(ActionRequest { action: egui::accesskit::Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
    }

    /// The window's buttons as in every question: from its left edge, the one that does it first, «Отмена» after it.
    #[test]
    fn the_button_that_does_it_is_first() {
        crate::i18n::set("ru");
        let (mut app, mut win, fix) = game("ux-buttons");
        app.queue.pause();
        app.request(vec![fix]);
        let t = win.settle(&mut app);
        let at = |text: &str| t.nodes.iter().find(|(_, n)| n.label() == Some(text) && n.role() == Role::Button).and_then(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("{text}"));
        let (apply, cancel) = (at(&t!("replacement-apply")), at(&t!("common-cancel")));
        assert!(apply.x1 <= cancel.x0, "the one that does it first: {apply:?} {cancel:?}");
        // The window is 640 wide in the middle of 900.
        assert!(apply.x0 < 165.0, "from the left edge: {apply:?}");
        let _ = std::fs::remove_dir_all(&app.root);
    }

    #[test]
    fn pin_choice_reaches_only_the_confirmed_queue_task() {
        for existing in [false, true] {
            let (mut app, mut win, fix) = game(if existing { "ux-existing" } else { "ux-pin" });
            let r = app.report.as_mut().unwrap();
            if existing {
                care::pin_step(&app.root, &r.items[0]);
                care::hold(&app.root, r);
            }
            app.queue.pause();
            app.request(vec![fix]);
            let t = win.settle(&mut app);
            let label = t!("replacement-pin", version = "2.0");
            let pin = testkit::node(&t, &label).unwrap();
            assert_eq!(pin.is_disabled(), existing);
            assert_eq!(pin.toggled(), Some(egui::accesskit::Toggled::True));
            if !existing { win.draw_with(&mut app, click(&t, &label)); }
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, &t!("replacement-apply")));
            assert!(app.ask.open.is_none());
            assert_eq!(app.queue.tasks.len(), 1);
            assert!(matches!(&app.queue.tasks[0].fixes[..], [Fix::Rollback(req)] if req.pin == existing));
            let _ = std::fs::remove_dir_all(&app.root);
        }
    }

    /// Worlds played with the newer version: named, and copied before the older one comes.
    #[test]
    fn worlds_are_named_and_copied_first() {
        crate::i18n::set("ru");
        let (mut app, mut win, fix) = game("ux-worlds");
        let mut w = testkit::world(&app.root, "Остров", "26.3", crate::time::now() - 60, 100);
        w.mods = vec!["Demo".into()];
        app.report.as_mut().unwrap().worlds = vec![w];
        app.queue.pause();
        app.request(vec![fix]);
        let warn = t!("worlds-older", name = "Luminous pathways", place = "мире «Остров»");
        let warn = &warn[warn.find("Если").unwrap()..];
        let t = win.until(&mut app, 60.0, |t| testkit::node(t, &t!("replacement-apply")).is_some_and(|n| !n.is_disabled()));
        let has = |t: &TreeUpdate, text: &str| t.nodes.iter().any(|(_, n)| [n.label(), n.value()].iter().flatten().any(|x| x.contains(text)));
        assert!(has(&t, warn) && has(&t, "В мире «Остров»") && has(&t, &t!("copies_move-one")));
        // Not enough room: no copy, no change, and the way to make some.
        let free = app.ask.open.as_mut().unwrap().worlds.as_mut().unwrap().free.replace(0);
        let t = win.settle(&mut app);
        assert!(testkit::node(&t, &t!("replacement-apply")).unwrap().is_disabled() && testkit::node(&t, &t!("world-tab-space")).is_some());
        app.ask.open.as_mut().unwrap().worlds.as_mut().unwrap().free = free;
        win.press(&mut app, &t!("replacement-apply"));
        let tasks: Vec<_> = app.queue.tasks.iter().map(|t| (&t.fixes[..], t.id, t.after)).collect();
        assert!(matches!(tasks[..], [([Fix::CopyWorld { world }], copy, None), ([Fix::Rollback(_)], _, Some(after))] if world == "Остров" && after == copy));
        let _ = std::fs::remove_dir_all(&app.root);
    }

    /// The words of a clash name the version that is wrong, on the row of either mod; «keep just one of them» stays where
    /// there is nothing else to do. Where the mod only advises against the other, it is a note and no problem of either.
    #[test]
    fn the_words_of_a_clash_fit_its_buttons() {
        crate::i18n::set("ru");
        let look = |previous: bool| {
            let mut a = testkit::fabric_mod("mods/a.jar", "Tectonic", "3", &[], &[]);
            let rule = vec![crate::game::model::Dep { id: "Terralith".into(), any: vec!["*".into()] }];
            a.local.breaks = rule;
            a.previous = previous.then(Default::default);
            let mut r = Report { profile: testkit::fabric_game(), items: vec![testkit::fabric_mod("mods/b.jar", "Terralith", "2", &[], &[]), a], online: Some(String::new()), ..Default::default() };
            r.issues = crate::game::checks::check(&r, &Default::default()).0;
            let said = [0, 1].map(|i| reason(r.problems(i).next().unwrap(), &r.items[i], &r));
            assert_eq!(said[0], said[1]);
            (said[0].clone(), r.issues[0].text.clone())
        };
        assert_eq!(look(true).0, "Эта версия «Tectonic» не работает вместе с «Terralith».");
        let (said, text) = look(false);
        assert_eq!(said, text);
        let mut a = testkit::fabric_mod("mods/a.jar", "Tectonic", "3", &[], &[]);
        a.local.conflicts = vec![crate::game::model::Dep { id: "Terralith".into(), any: vec!["*".into()] }];
        let mut r = Report { profile: testkit::fabric_game(), items: vec![testkit::fabric_mod("mods/b.jar", "Terralith", "2", &[], &[]), a], ..Default::default() };
        r.issues = crate::game::checks::check(&r, &Default::default()).0;
        assert!(r.issues.len() == 1 && [0, 1].iter().all(|&i| r.problems(i).next().is_none()), "{:?}", r.issues);
    }

    /// Two mods that clash since one was updated: the page of the other one, too, offers that one's earlier version, by its
    /// name, and leads to its page; not only its own removal.
    #[test]
    fn the_other_mods_page_has_the_same_card() {
        crate::i18n::set("ru");
        let (mut app, mut win, _) = game("clash-page");
        let r = app.report.as_mut().unwrap();
        (r.items[0].local.name, r.items[0].local.depends) = ("Demo".into(), Vec::new());
        r.items[0].local.breaks = vec![crate::game::model::Dep { id: "other".into(), any: vec!["*".into()] }];
        r.items[0].current.as_mut().unwrap().project.clear(); // its page asks Modrinth nothing
        r.items.push(testkit::fabric_mod("mods/other.jar", "other", "5.0", &[], &[]));
        let mut r = Report { profile: r.profile.clone(), items: r.items.clone(), online: r.online.clone(), ..Default::default() };
        crate::game::scan::relations(&mut r);
        r.issues = crate::game::checks::check(&r, &Default::default()).0;
        let page = |i: usize| crate::screens::mod_page::page_for(&r, i, Tab::Home);
        let (own, other) = (page(0), page(1));
        app.report = Some(r);
        let has = |t: &TreeUpdate, text: String| testkit::node(t, &text).is_some();
        let remove = t!("scan-fix-remove-name", name = "other");
        for (page, named) in [(own, false), (other, true)] {
            app.open_page(page);
            let t = win.settle(&mut app);
            assert!(has(&t, t!("versions-back", version = "2.0")) && has(&t, remove.clone()));
            assert_eq!((has(&t, "Demo 3.0".into()), has(&t, t!("replacement-about"))), (named, named));
        }
        let t = win.settle(&mut app);
        win.draw_with(&mut app, click(&t, &t!("replacement-about")));
        let t = win.settle(&mut app);
        assert!(!has(&t, t!("replacement-about")) && has(&t, t!("versions-back", version = "2.0")), "the page of «Demo»");
        // The other one's removal waits in the queue: its button is not pressed twice.
        app.queue.pause();
        app.request(vec![Fix::Backup("mods/other.jar".into())]);
        let t = win.settle(&mut app);
        assert!(testkit::node(&t, &remove).unwrap().is_disabled());
        let _ = std::fs::remove_dir_all(&app.root);
    }

    #[test]
    fn failed_check_names_the_reason_and_never_replaces_the_file() {
        let (mut app, mut win, fix) = game("ux-outcome");
        let Fix::Rollback(req) = fix else { panic!() };
        for why in [t!("versions-unknown-file", name = "unknown"), t!("scan-conflicts", name = "one", other = "two")] {
            app.home.replacement = Some(Box::new(Outcome { req:req.clone(), result:Err(why.clone()) }));
            let t = win.settle(&mut app);
            assert!(testkit::node(&t, &why).is_some());
            assert!(testkit::node(&t, &t!("replacement-apply")).is_none());
            win.draw_with(&mut app, click(&t, &t!("common-close")));
            assert!(app.home.replacement.is_none() && app.queue.tasks.is_empty());
        }
        let _ = std::fs::remove_dir_all(&app.root);
    }
}
