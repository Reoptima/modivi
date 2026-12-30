//! When the updates are counted ahead (`game::ahead`): after each reading of the game that Modrinth answered, off the
//! window's thread, and never while the game is open, a task runs or files come in parts. And when the game is read anew
//! in a window that stays open for long: once the player comes back to it, by no clock, if Modrinth's answer is old or
//! somebody else changed the files meanwhile.

use crate::game::ahead::{Count, MOST, count, stamp};
use crate::game::{install, prefs, scan};
use crate::net::peeks::Purse;
use crate::{App, Msg};
use eframe::egui;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

#[derive(Default)]
pub(crate) struct Ahead {
    pub big: bool, // «Проверять заранее и большие сборки»
    due: bool,     // the game was read, and its updates are not counted yet
    going: Option<(Arc<Purse>, f64)>, // being counted, since when
    round: u64,    // of the counts asked for: the answer of one stopped is let go
    of: u64,       // `stamp` of the report shown
    asked: u64,    // when Modrinth was last asked about the game shown, unix seconds
    focused: bool, // the window had the keys in the frame before
    back: bool,    // it was come back to, and nothing was looked at since
    pub quiet: bool, // the game is read again, but nobody asked for it
}

/// How old Modrinth's answer may be, in seconds.
const OLD: u64 = 3600;
/// How long a count of the game before stands while it is made anew.
const STANDS: f64 = 3.0;

impl Ahead {
    pub fn new(big: bool) -> Ahead {
        Ahead { big, ..Default::default() }
    }

    /// The player came back to the window: whether Modrinth's answer in it is old by now. `calm`: `App::calm`; until then
    /// it waits.
    fn back(&mut self, focused: bool, calm: bool, now: u64) -> Option<bool> {
        self.back = focused && (self.back || !self.focused);
        self.focused = focused;
        (calm && std::mem::take(&mut self.back) && self.asked > 0).then(|| now.saturating_sub(self.asked) >= OLD)
    }
}

/// Whether the files differ from what they were (`scan::mark`). If so, it waits until they stay as they are, so that
/// nothing is read half written.
fn changed(root: &Path, was: u64) -> bool {
    let mut now = scan::mark(root);
    for _ in 0..20 {
        if now == was {
            return false;
        }
        std::thread::sleep(Duration::from_millis(500));
        if std::mem::replace(&mut now, scan::mark(root)) == now {
            break;
        }
    }
    true
}

impl App {
    /// The game was read whole.
    pub(crate) fn ahead_scanned(&mut self) {
        let Some(r) = &self.report else { return };
        let a = &mut self.ahead;
        (a.asked, a.of, a.due, a.quiet) = (crate::time::now(), stamp(r), true, false);
        self.ahead_stop();
    }

    fn ahead_stop(&mut self) {
        if let Some((purse, _)) = self.ahead.going.take() {
            purse.stop();
            self.ahead.round += 1;
            self.ahead.due = true;
        }
    }

    /// The setting was changed: counted anew, or no more.
    pub(crate) fn ahead_set(&mut self, big: bool) {
        self.ahead.big = big;
        prefs::save_setting(&self.root, prefs::PRECHECK_BIG, if big { true.into() } else { serde_json::Value::Null });
        self.ahead_again();
    }

    /// The settings are others: what is known stays only if the new versions are still looked into.
    pub(crate) fn ahead_again(&mut self) {
        self.ahead_stop();
        self.ahead.due = true;
        if !self.ask.precheck && let Some(r) = &mut self.report {
            r.ahead = None;
        }
    }

    /// Neither Modivi nor the game is at work.
    fn free(&self) -> bool {
        !self.busy() && !self.play.running && self.tour.is_none()
    }

    /// Nothing is going on that reading the game again would be in the way of: no work, no question, no window over the
    /// page. The answer about the game may be on its way: it is waited for.
    fn calm(&self) -> bool {
        self.free() && self.ask.open.is_none() && !self.checking() && self.ctx.memory(|m| m.top_modal_layer().is_none())
            && self.report.as_ref().is_some_and(|r| r.online.is_some())
    }

    /// Reads the game again, though nobody asked for it.
    fn check_quietly(&mut self) {
        self.check();
        self.ahead.quiet = true;
    }

    /// Looks, off the window's thread, whether the game's files are still those it was read from: a mod may have been put in
    /// by hand, or by an AI app past Modivi.
    fn files_look(&self) {
        let Some(was) = self.report.as_ref().and_then(|r| r.files) else { return };
        let (root, scans) = (self.root.clone(), self.scans);
        self.spawn(move || Msg::Files(scans, changed(&root, was)));
    }

    pub(crate) fn files_came(&mut self, scans: u64, changed: bool) {
        if !changed || scans != self.scans {
            return; // read again meanwhile
        }
        if self.calm() { self.check_quietly() } else { self.ahead.back = true }
    }

    pub(crate) fn ahead_frame(&mut self, ctx: &egui::Context) {
        let calm = self.calm();
        match self.ahead.back(ctx.input(|i| i.focused), calm, crate::time::now()) {
            Some(true) => return self.check_quietly(),
            Some(false) => self.files_look(),
            None => {}
        }
        let may = self.free() && self.ask.precheck && !crate::net::parts();
        if !may {
            self.ahead_stop();
        }
        if !self.ahead.due && self.ahead.going.is_none() {
            return;
        }
        let of = self.ahead.of;
        let Some(r) = self.report.as_mut().filter(|r| r.online.is_some()) else { return };
        // What was counted before is of another game: it stands only for the moment it takes to count anew.
        let now = ctx.input(|i| i.time);
        let since = self.ahead.going.as_ref().map(|g| g.1);
        if (!may || since.is_some_and(|t| now - t > STANDS)) && r.ahead.as_ref().is_some_and(|c| !c.fits(of)) {
            r.ahead = None;
        }
        if !may || since.is_some() || self.play.asking {
            return;
        }
        self.ahead.due = false;
        if r.online.as_deref() != Some("") || install::updates(&r.items).next().is_none() {
            r.ahead = None;
            return;
        }
        let (root, r) = (self.root.clone(), r.clone());
        let purse = Purse::new(if self.ahead.big { u64::MAX } else { MOST });
        self.ahead.round += 1;
        let round = self.ahead.round;
        self.ahead.going = Some((purse.clone(), now));
        self.spawn(move || Msg::Ahead(round, count(&root, &r, &purse)));
    }

    pub(crate) fn ahead_came(&mut self, round: u64, count: Option<Count>) {
        if self.ahead.round != round || self.ahead.going.take().is_none() {
            return;
        }
        if let Some(r) = &mut self.report {
            r.ahead = count.filter(|c| c.fits(self.ahead.of));
        }
    }

    /// The window worked out all the updates there are: so the number is known, whatever was read ahead.
    pub(crate) fn ahead_learn(&mut self, count: Count) {
        if count.fits(self.ahead.of) && let Some(r) = &mut self.report {
            r.ahead = Some(count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::ahead::Ups;
    use crate::net::peeks::fake;
    use crate::screens::updating::{Check, tests::{Case, Mod, has}};
    use crate::Tab;
    use crate::game::model::Kind;
    use crate::screens::search::Place;
    use crate::testkit::fabric_mod;
    use eframe::egui::accesskit::{Role, TreeUpdate};

    /// The new versions of `c` on Modrinth, each as big as it says (in megabytes).
    fn out(c: &mut Case, name: &str, big: &[(&str, u64)]) {
        for it in &mut c.app.report.as_mut().unwrap().items {
            let (Some(u), Some((_, mb))) = (&mut it.update, big.iter().find(|b| b.0 == it.local.id)) else { continue };
            (u.sha1, u.version_id, u.size) = (format!("{name}-{}", it.local.id), format!("{}-2", it.local.id), mb * 1_000_000);
            fake::add(&u.sha1, fabric_mod("x.jar", &it.local.id, "2", &[], &[]).local, u.size);
        }
        c.app.ask.precheck = true;
    }

    fn ups(c: &Case) -> Ups {
        c.app.report.as_ref().unwrap().ups(|_| true)
    }

    /// Frames while `more` holds: work done off the window's thread, which a busy computer gives little time to.
    fn frames(c: &mut Case, more: impl Fn(&App) -> bool, what: &str) {
        let start = std::time::Instant::now();
        while more(&c.app) {
            assert!(start.elapsed().as_secs() < 60, "{what} did not come");
            c.tree();
        }
    }

    /// Frames until the count that goes has come.
    fn wait(c: &mut Case) {
        frames(c, |a| a.ahead.due || a.ahead.going.is_some(), "the count");
    }

    const THREE: &[Mod] = &[("small", &[], &[], &[], &[], 200), ("mid", &[], &[], &[], &[], 200), ("big", &[], &[], &[], &[], 200), ("voxel", &[("mid", "1")], &[], &[], &[], -1)];

    /// The limit is met halfway: no number is said, what was read stays, and the window looks into all there is, whatever
    /// the limit. After that the number is known, and it is the window's.
    #[test]
    fn the_window_knows_no_limit() {
        let mut c = Case::new("ahead-limit", (1280.0, 820.0), THREE);
        out(&mut c, "ahead-limit", &[("small", 5), ("mid", 30), ("big", 60)]);
        c.app.ahead_scanned();
        wait(&mut c);
        assert_eq!(ups(&c), Ups::New(3));
        let reads = || ["small", "mid", "big"].map(|n| fake::reads(&format!("ahead-limit-{n}")));
        assert_eq!(reads(), [1, 1, 0], "the small ones first");
        let t = c.tree();
        assert!(has(&t, "Вышли новые версии: 3") && has(&t, &t!("pages-show-updates-n", n = 3)));
        c.press(Role::Button, &t!("pages-ups-new.button"));
        // The window's own answer: the number comes a moment before it, and moves no tick.
        frames(&mut c, |a| matches!(a.ask.open.as_ref().unwrap().updates.as_ref().unwrap().check, Check::Waiting(_)), "the window's answer");
        assert_eq!((ups(&c), reads()), (Ups::Known { can: 2, held: 1 }, [1, 1, 1]));
        assert_eq!(c.on(), ["big", "small"], "all three were looked into, and «voxel» wants the old «mid»");
        c.app.ask.open = None;
        let t = c.tree();
        assert!(has(&t, "Можно обновить 2 мода") && has(&t, "Ещё 1 новая версия пока не подходит") && has(&t, &t!("pages-show-updates-n", n = 2)));
        let row = |id: &str, words: String| t!("pages-row-button", button = words, name = id);
        assert!(has(&t, &row("mid", t!("pages-held"))) && has(&t, &row("big", t!("pages-update", tag = ""))));
        // With the tick for big packs nothing stops it.
        c.app.report.as_mut().unwrap().ahead = None;
        out(&mut c, "ahead-more", &[("small", 5), ("mid", 30), ("big", 60)]);
        c.app.ahead_set(true);
        c.app.ahead_scanned();
        wait(&mut c);
        assert_eq!(ups(&c), Ups::Known { can: 2, held: 1 });
    }

    /// Files that are no mods, each with a new version.
    fn packs(c: &mut Case, files: &[(&str, Kind)]) {
        let r = c.app.report.as_mut().unwrap();
        for (id, kind) in files {
            let mut it = fabric_mod(&format!("{id}.zip"), id, "1", &[], &[]);
            it.kind = *kind;
            it.update = Some(crate::game::model::Remote { project: format!("p{id}"), version: "2".into(), version_id: format!("{id}-2"), date: "2026-01-01T00:00:00Z".into(), ..Default::default() });
            c.app.page.news.insert(format!("p{id}"), Ok(Vec::new()));
            r.items.push(it);
            r.copy_of.push(None);
        }
    }

    /// «Посмотреть» on the first page.
    fn look(c: &mut Case) {
        c.app.tab = Tab::Home;
        c.press(Role::Button, &t!("pages-ups-look"));
        if c.app.ask.open.as_ref().is_some_and(|q| matches!(q.updates.as_ref().unwrap().check, Check::Waiting(_))) {
            frames(c, |a| matches!(a.ask.open.as_ref().unwrap().updates.as_ref().unwrap().check, Check::Waiting(_)), "the window's answer");
        }
    }

    fn tab(t: &TreeUpdate, tab: Tab, n: usize, ups: usize) -> bool {
        let label = crate::screens::lists::intro(tab).0;
        let name = if ups > 0 { t!("ui-tab-ups", label = label, n = n, ups = ups) } else { t!("ui-tab-count", label = label, n = n) };
        t.nodes.iter().any(|(_, n)| n.role() == Role::Tab && n.label() == Some(name.as_str()))
    }

    const HELD: &[Mod] = &[("a", &[], &[], &[], &[], 200), ("b", &[], &[], &[], &[], 200), ("c", &[], &[], &[], &[], 200), ("d", &[], &[], &[], &[], 200), ("voxel", &[("a", "1"), ("b", "1"), ("c", "1"), ("d", "1")], &[], &[], &[], -1)];

    /// The one file that goes in is a resource pack, and four mods do not: the card names it, its button shows it, and
    /// its tab is marked, not that of the mods.
    #[test]
    fn a_pack_among_held_mods() {
        for width in [1280.0, 620.0] {
            let mut c = Case::new(&format!("ahead-pack-{width}"), (width, 820.0), HELD);
            packs(&mut c, &[("skies", Kind::Pack)]);
            out(&mut c, "ahead-pack", &[("a", 1), ("b", 1), ("c", 1), ("d", 1)]);
            c.app.ahead_scanned();
            wait(&mut c);
            c.app.tab = Tab::Home;
            let t = c.tree();
            assert!(has(&t, "Можно обновить 1 ресурспак") && has(&t, "Ещё 4 новые версии пока не подходят"));
            look(&mut c);
            let t = c.tree();
            assert!(has(&t, "Обновить 1 ресурспак?") && c.on() == ["skies"] && c.app.ask.open.as_ref().unwrap().choices.len() == 5);
            assert!(t.nodes.iter().any(|(_, n)| n.role() == Role::CheckBox && n.label().is_some_and(|l| l.starts_with("skies")) && n.description() == Some("ресурспак")));
            c.app.ask.open = None;
            c.app.tab = Tab::Mods;
            let t = c.tree();
            assert!(tab(&t, Tab::Mods, 5, 0) && tab(&t, Tab::Packs, 1, 1) && tab(&t, Tab::Shaders, 0, 0), "{width}");
            // It waits in the queue: the list that shows it, not a window with nothing that goes in.
            let fix = c.app.report.as_ref().unwrap().items.last().and_then(crate::safe_update).unwrap();
            let game = c.app.game_at(None, &[]);
            c.app.queue.push("Demo".to_string().into(), game, vec![fix], Default::default());
            look(&mut c);
            assert!(c.app.ask.open.is_none() && (c.app.tab, c.app.lists.tab, c.app.lists.show) == (Tab::Packs, Tab::Packs, crate::screens::lists::Show::Updates));
        }
    }

    /// Of several kinds: files, each that is no mod told apart; all of one kind: by its name. The search opens the same.
    #[test]
    fn kinds_together() {
        let mut c = Case::new("ahead-kinds", (1280.0, 820.0), THREE);
        packs(&mut c, &[("skies", Kind::Pack), ("sun", Kind::Shader)]);
        out(&mut c, "ahead-kinds", &[("small", 1), ("mid", 1), ("big", 1)]);
        c.app.ahead_scanned();
        wait(&mut c);
        c.app.tab = Tab::Home;
        assert!(has(&c.tree(), "Можно обновить 4 файла"));
        look(&mut c);
        assert!(has(&c.tree(), "Обновить 4 файла?") && c.on() == ["big", "skies", "small", "sun"]);
        c.app.ask.open = None;
        c.app.tab = Tab::Mods;
        let t = c.tree();
        assert!(tab(&t, Tab::Mods, 4, 2) && tab(&t, Tab::Packs, 1, 1) && tab(&t, Tab::Shaders, 1, 1) && has(&t, "Можно обновить 2 мода"));
        // One of them waits already: it is not asked of again.
        let fix = c.app.report.as_ref().unwrap().items.last().and_then(crate::safe_update).unwrap();
        let game = c.app.game_at(None, &[]);
        c.app.queue.push("Demo".to_string().into(), game, vec![fix], Default::default());
        c.app.go_place(Place::Updates);
        assert_eq!(c.on(), ["big", "mid", "skies", "small"], "asked of; what goes in is worked out next");
    }

    /// Only mods that do not go in: the first page's button tells why. Nothing out: the list says so.
    #[test]
    fn only_held() {
        let mut c = Case::new("ahead-held", (1280.0, 820.0), HELD);
        out(&mut c, "ahead-held", &[("a", 1), ("b", 1), ("c", 1), ("d", 1)]);
        c.app.ahead_scanned();
        wait(&mut c);
        c.app.tab = Tab::Home;
        assert!(has(&c.tree(), "Новые версии пока не подходят: 4"));
        look(&mut c);
        assert!(has(&c.tree(), &t!("updating-none")) && c.on().is_empty());
        c.app.ask.open = None;
        c.app.report.as_mut().unwrap().items.iter_mut().for_each(|it| it.update = None);
        c.app.go_place(Place::Updates);
        assert!(c.app.ask.open.is_none() && c.app.tab == Tab::Mods && has(&c.tree(), &t!("pages-empty-show", show = "updates")));
    }

    /// Two rows of the search with names much alike: the updates of the game's files, and those of Modivi itself.
    #[test]
    fn updates_of_the_game_and_of_modivi() {
        let mut c = Case::new("ahead-two-rows", (1280.0, 820.0), HELD);
        c.app.go_place(Place::Update);
        assert!(c.app.ask.open.is_none() && c.app.tab == Tab::Settings);
        assert!(has(&c.tree(), &t!("update-section")), "the settings at the part about Modivi's version");
        c.app.tab = Tab::Home;
        c.app.go_place(Place::Updates);
        assert!(c.app.tab == Tab::Home && c.app.ask.open.as_ref().is_some_and(|q| q.updates.is_some() && q.choices.len() == 4));
    }

    /// The new versions are not checked: the same window, and the tabs say how many are out.
    #[test]
    fn unchecked_the_same_window() {
        let mut c = Case::new("ahead-off", (1280.0, 820.0), HELD);
        packs(&mut c, &[("skies", Kind::Pack)]);
        assert!(!c.app.ask.precheck && tab(&c.tree(), Tab::Mods, 5, 4) && tab(&c.tree(), Tab::Packs, 1, 1));
        c.app.tab = Tab::Home;
        assert!(has(&c.tree(), "Вышли новые версии: 5"));
        look(&mut c);
        assert!(has(&c.tree(), "Обновить 5 файлов?") && c.on().len() == 5);
    }

    /// None goes in: a calm card, whose button shows why; no «Обновить» anywhere.
    #[test]
    fn none_goes_in() {
        let mut c = Case::new("ahead-none", (1280.0, 820.0), &THREE[1..2].iter().chain(&THREE[3..]).copied().collect::<Vec<_>>());
        out(&mut c, "ahead-none", &[("mid", 1)]);
        c.app.ahead_scanned();
        wait(&mut c);
        let t = c.tree();
        assert!(has(&t, "Новые версии пока не подходят: 1") && !has(&t, "Можно обновить"));
        c.press(Role::Button, &t!("pages-ups-held.button"));
        assert_eq!(c.app.ask.open.as_ref().unwrap().choices.len(), 1);
    }

    /// Nothing is read ahead while the game is open, and with the check switched off; the game changed on the way: what
    /// was being counted is let go.
    #[test]
    fn not_now() {
        let mut c = Case::new("ahead-not", (1280.0, 820.0), THREE);
        out(&mut c, "ahead-not", &[("small", 1), ("mid", 1), ("big", 1)]);
        let reads = || ["small", "mid", "big"].map(|n| fake::reads(&format!("ahead-not-{n}")));
        c.app.play.running = true;
        c.app.play.asking = true; // its own look at the game's folder would say it is closed
        c.app.ahead_scanned();
        c.tree();
        assert!(c.app.ahead.going.is_none() && c.app.ahead.due && reads() == [0; 3]);
        (c.app.play.running, c.app.play.asking, c.app.ask.precheck) = (false, false, false);
        c.tree();
        assert!(c.app.ahead.going.is_none() && reads() == [0; 3]);
        assert!(has(&c.tree(), &t!("pages-update-all", n = 3)), "the button says all, as nothing is checked");
        c.app.ask.precheck = true;
        wait(&mut c);
        assert_eq!(ups(&c), Ups::Known { can: 2, held: 1 });
        // A newer version of one came out, and of the answer before nothing is said of it.
        let known = c.app.report.as_ref().unwrap().ahead.clone();
        c.app.report.as_mut().unwrap().items[1].update.as_mut().unwrap().version_id = "mid-3".into();
        assert_eq!(ups(&c), Ups::New(3));
        // An answer that was asked for another game.
        c.app.report.as_mut().unwrap().ahead = None;
        c.app.ahead.going = Some((Purse::new(1), 0.0));
        c.app.ahead.of = stamp(c.app.report.as_ref().unwrap());
        c.app.ahead_came(c.app.ahead.round, known.clone());
        assert!(c.app.report.as_ref().unwrap().ahead.is_none());
        c.app.ahead_came(c.app.ahead.round + 1, known);
        assert!(c.app.report.as_ref().unwrap().ahead.is_none());
    }

    /// Files somebody else changed are seen once the player is back in the window, and shown: not while a question is open.
    /// Nothing changed, or Modivi itself changed it: the game is not read again.
    #[test]
    fn a_mod_put_in_by_hand_is_seen_on_coming_back() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("ahead-files");
        crate::testkit::version(&root, "26.3", crate::testkit::MOJANG);
        crate::testkit::version(&root, "fabric-loader-0.20.1-26.3", r#"{"inheritsFrom":"26.3","mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient","libraries":[{"name":"net.fabricmc:fabric-loader:0.20.1"}]}"#);
        for (key, value) in [(prefs::TOUR, 1.into()), (prefs::NEWS_SEEN, "99.0".into())] {
            prefs::save_setting(&root, key, value);
        }
        let jar = |id: &str, v: &str| {
            let about = format!(r#"{{"schemaVersion":1,"id":"{id}","name":"{id}","version":"{v}"}}"#);
            crate::testkit::zip(&root.join(format!("mods/{id}.jar")), &[("fabric.mod.json", &about)]);
        };
        jar("one", "1");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut win = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        app.run(Vec::new());
        // Frames until all that was begun is over; how many times the game was read by then.
        let mut rest = |app: &mut App| {
            let start = std::time::Instant::now();
            let mut still = 0;
            while still < 40 {
                assert!(start.elapsed().as_secs() < 60, "it does not come to rest");
                win.draw(app);
                still = if app.busy() { 0 } else { still + 1 };
                std::thread::sleep(Duration::from_millis(20));
            }
            app.scans
        };
        let mods = |app: &App| {
            let mut all: Vec<_> = app.report.as_ref().unwrap().items.iter().map(|it| format!("{} {}", it.local.id, it.local.version)).collect();
            all.sort();
            all
        };
        let read = rest(&mut app);
        assert!(read > 0 && mods(&app) == ["one 1"], "{read}: {:?}", mods(&app));
        // Come back to: nothing changed.
        app.ahead.focused = false;
        assert_eq!(rest(&mut app), read);
        // An update by hand, seen by nobody until the player is back.
        jar("one", "2.0");
        jar("two", "1");
        assert_eq!((rest(&mut app), mods(&app)), (read, vec!["one 1".to_string()]));
        // Behind a question it waits; then it is shown, and nothing says that the game is being read.
        app.ask.open = Some(crate::screens::dialogs::Confirm { title: "?".into(), ..Default::default() });
        app.ahead.focused = false;
        assert_eq!(rest(&mut app), read);
        app.ask.open = None;
        let after = rest(&mut app);
        assert!(after > read && mods(&app) == ["one 2.0", "two 1"], "{:?}", mods(&app));
        // What Modivi changed is read right after it, and coming back finds nothing new.
        let two = app.report.as_ref().unwrap().items.iter().find(|it| it.local.id == "two").unwrap().path.clone();
        app.run(vec![crate::apply::Fix::Disable(two)]);
        let own = rest(&mut app);
        assert!(own > after && root.join("mods/two.jar.disabled").exists());
        app.ahead.focused = false;
        assert_eq!(rest(&mut app), own);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Modrinth is asked again only by coming back to the window, an hour or more after it was last asked, and once
    /// nothing is in the way.
    #[test]
    fn asked_again_on_coming_back() {
        let mut a = Ahead { asked: 1000, focused: true, ..Default::default() };
        assert_eq!(a.back(true, true, 1000 + 86_400), None, "a day in a window nobody left");
        assert_eq!((a.back(false, true, 90_000), a.back(true, true, 90_000)), (None, Some(true)), "come back to");
        assert_eq!(a.back(true, true, 90_001), None, "once");
        assert_eq!((a.back(false, true, 1000), a.back(true, true, 1000 + 3599)), (None, Some(false)), "not an hour yet");
        assert_eq!([a.back(false, true, 9000), a.back(true, false, 9000), a.back(true, true, 9010)], [None, None, Some(true)], "after what goes now");
        a.asked = 0;
        assert_eq!((a.back(false, true, 9000), a.back(true, true, 9000)), (None, None), "never asked: it is being asked");
    }
}
