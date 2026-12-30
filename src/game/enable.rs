//! A disabled file can satisfy several missing ids. Prove that the whole file fits
//! before suggesting it, then bind the queued choice to the game and exact jars.
use super::{changes, checks, jar, rollback, scan};
use super::model::{Cause, Item, Kind, Local, Profile, Report, server_only};
use crate::apply::{Fix, Watch};
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, path::{Path, PathBuf}};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub path: PathBuf,
    profile: Profile,
    java: Option<u32>,
    snapshot: [u8; 20],
    peers: Vec<PathBuf>,
}

// Reports and UI choices get cloned often. Carry a single digest in each
// queued action instead of a copy of every file name and hash.
fn fingerprint(files: &BTreeMap<PathBuf, String>) -> [u8; 20] {
    use sha1::{Digest, Sha1};
    let mut digest = Sha1::new();
    for (path, hash) in files {
        digest.update(path.as_os_str().as_encoded_bytes());
        digest.update([0]);
        digest.update(hash);
    }
    digest.finalize().into()
}

fn jars(root: &Path) -> Option<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(root.join("mods")).ok()? {
        let entry = entry.ok()?;
        let file = entry.file_name().into_string().ok()?.to_lowercase();
        if file.ends_with(".jar") || file.ends_with(".jar.disabled") {
            if !entry.file_type().ok()?.is_file() { return None; }
            paths.push(entry.path());
        }
    }
    paths.sort();
    Some(paths)
}

// Only a scan that actually needs a disabled provider pays for a strict reading.
// Keep these rules out of the ordinary metadata cache and off the UI thread.
#[derive(Debug)]
pub struct Inputs {
    profile: Profile,
    java: Option<u32>,
    files: BTreeMap<PathBuf, String>,
    mods: HashMap<PathBuf, (Local, Vec<Local>)>,
}

impl Inputs {
    pub fn read(root: &Path, r: &mut Report) -> Option<Self> {
        let p = &r.profile;
        if p.server() || p.unconfirmed || p.mc.is_empty() || p.loader_ver.is_empty() || p.loader.is_empty() { return None; }
        let mods = || r.items.iter().filter(|it| it.kind == Kind::Mod);
        if !mods().any(|it| !it.enabled) || mods().any(|it| it.local.busy) { return None; }
        let missing = checks::missing_dependencies(r);
        let wanted = |it: &Item| it.local.provides.iter().any(|(id, _)| missing.contains(id));
        if !mods().any(|it| !it.enabled && wanted(it)) { return None; }
        let files: BTreeMap<_, _> = mods().map(|it| (it.path.clone(), it.local.sha1.clone())).collect();
        if jars(root)?.iter().ne(files.keys()) { return None; }
        let mut strict = HashMap::new();
        for it in r.items.iter_mut().filter(|it| it.kind == Kind::Mod) {
            // A size/mtime cache hit does not prove that a file is still readable.
            // Don't turn a lock or a stale entry into a download recommendation.
            if scan::sha1_file(&it.path).as_ref().ok() != Some(&it.local.sha1) {
                scan::forget_cached(root, &it.path, &it.path);
                it.local = Local { busy: true, ..Default::default() };
                return None;
            }
            if !it.enabled && (!wanted(it) || !it.file.ends_with(".disabled")
                || !free(&it.path.with_extension(""))) { continue; }
            let Some(pair) = jar::checked_mod(&it.path, p.reader()) else {
                if it.enabled { return None; }
                continue;
            };
            strict.insert(it.path.clone(), pair);
        }
        Some(Self { profile: p.clone(), java: r.java, files, mods: strict })
    }

    fn trial(&self, r: &Report, selected: &[usize]) -> Option<HashSet<String>> {
        let mut sim = Report { profile: r.profile.clone(), java: r.java, amends: r.amends.clone(), ..Default::default() };
        let mut parts = Vec::new();
        let mut changed = HashSet::new();
        for (i, it) in r.items.iter().enumerate().filter(|(_, it)| it.kind == Kind::Mod) {
            if !it.enabled && !selected.contains(&i) { continue; }
            let (local, nested) = self.mods.get(&it.path)?;
            let item = Item { enabled: true, local: local.clone(), ..it.clone() };
            if !r.profile.accepts(&item) || server_only(&item) {
                if !it.enabled { return None; }
                continue;
            }
            if !it.enabled { changed.insert(sim.items.len()); }
            sim.items.push(item);
            parts.push(nested.clone());
        }
        for (_, (owner, local)) in rollback::active(&sim, &parts) {
            if changed.contains(&owner) { changed.insert(sim.items.len()); }
            sim.items.push(Item { local, enabled: true, ..Default::default() });
        }
        super::amend::apply(&mut sim);
        let mut ids = HashSet::new();
        let mut seen = HashMap::new();
        for (i, it) in sim.items.iter().enumerate() {
            for (id, _) in &it.local.provides {
                if seen.insert(id, i).is_some_and(|other| other != i) && (changed.contains(&i) || ids.contains(id)) { return None; }
                if changed.contains(&i) { ids.insert(id.clone()); }
            }
        }
        checks::certain_ranges(&sim, &changed).ok()?;
        if checks::rejects_builtin(&sim, &changed) { return None; }
        for issue in checks::check(&sim, &HashMap::new()).0 {
            let affected = match issue.cause {
                Some(Cause::Missing(i, id) | Cause::Version(i, id)) => changed.contains(&i) || ids.contains(&id),
                Some(Cause::File(i)) => changed.contains(&i),
                Some(Cause::Pair(_, a, b, _)) => changed.contains(&a) || changed.contains(&b),
                Some(Cause::Unfit(..) | Cause::Note(..)) | None => false,
            };
            if affected { return None; }
        }
        Some(ids)
    }

    pub fn choices(&self, r: &Report, missing: &HashSet<String>) -> HashMap<String, Option<usize>> {
        let mut choices = HashMap::new();
        let mut ambiguous = HashSet::new();
        if self.profile != r.profile || self.java != r.java || r.items.iter().filter(|it| it.kind == Kind::Mod)
            .any(|it| self.files.get(&it.path) != Some(&it.local.sha1) || it.enabled == it.file.ends_with(".disabled")) {
            return choices;
        }
        for (i, it) in r.items.iter().enumerate() {
            if it.kind != Kind::Mod || it.enabled || !self.mods.contains_key(&it.path)
                || r.gone.iter().any(|g| g.path == it.path) { continue; }
            if let Some(ids) = self.trial(r, &[i]) {
                for id in ids.intersection(missing) {
                    if let Some(previous) = choices.insert(id.clone(), Some(i)) {
                        ambiguous.extend(previous);
                        ambiguous.insert(i);
                    }
                }
            }
        }
        // A unique id may share a jar with another, ambiguous id. Never choose
        // between alternative providers implicitly, even in a batch.
        let selected: std::collections::BTreeSet<_> = choices.values().flatten().copied().filter(|i| !ambiguous.contains(i)).collect();
        let selected: Vec<_> = selected.into_iter().collect();
        if selected.len() > 1 && self.trial(r, &selected).is_none() {
            ambiguous.extend(selected);
        }
        for choice in choices.values_mut() {
            if choice.is_some_and(|i| ambiguous.contains(&i)) { *choice = None; }
        }
        choices
    }

    pub fn fix(&self, path: &Path, peers: Vec<PathBuf>) -> Fix {
        Fix::Enable(Box::new(Request {
            path: path.to_owned(), profile: self.profile.clone(), java: self.java, snapshot: fingerprint(&self.files), peers,
        }))
    }
}

fn free(path: &Path) -> bool {
    path.symlink_metadata().is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}

impl Request {
    /// A mod switched off, switched on by the player's word: a step of a batch, so its undo switches it off again.
    pub fn of(r: &Report, path: &Path, peers: Vec<PathBuf>) -> Fix {
        let files = r.items.iter().filter(|it| it.kind == Kind::Mod).map(|it| (it.path.clone(), it.local.sha1.clone())).collect();
        Fix::Enable(Box::new(Request { path: path.to_owned(), profile: r.profile.clone(), java: r.java, snapshot: fingerprint(&files), peers }))
    }

    pub fn apply(&self, root: &Path, p: &Profile, watch: &dyn Watch, enabled: &mut HashSet<PathBuf>) -> Result<changes::Undo, String> {
        let stale = || t!("scan-enable-changed");
        let active = || if watch.stopped() { Err(t!("net-why-stopped")) } else { Ok(()) };
        active()?;
        watch.hold();
        active()?;
        if p != &self.profile || !rollback::same_game(root, p) || scan::game_info(root, p).2 != self.java
            || !self.peers.contains(&self.path) || self.path.parent() != Some(root.join("mods").as_path())
            || !changes::name(&self.path).ends_with(".disabled") { return Err(stale()); }
        // Only earlier successful steps of this very batch may have moved a jar.
        let paths = jars(root).ok_or_else(stale)?;
        let mut files = BTreeMap::new();
        for path in &paths {
            active()?;
            let hash = scan::sha1_file(path).map_err(|_| t!("scan-unread", file = changes::name(path)))?;
            files.insert(path.clone(), hash);
        }
        for old in enabled.iter() {
            if !self.peers.contains(old) { return Err(stale()); }
            let hash = files.remove(&old.with_extension("")).ok_or_else(stale)?;
            if files.insert(old.clone(), hash).is_some() { return Err(stale()); }
        }
        if fingerprint(&files) != self.snapshot || jars(root).ok_or_else(stale)? != paths { return Err(stale()); }
        let dest = self.path.with_extension("");
        if !free(&dest) { return Err(stale()); }
        active()?;
        changes::toggle(root, Kind::Mod, &self.path, true)?;
        enabled.insert(self.path.clone());
        scan::forget_cached(root, &self.path, &dest);
        Ok(changes::Undo { dir: "mods".into(), old: Some(changes::name(&self.path)), new: Some(changes::name(&dest)), renamed: true, ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{apply, testkit};
    use serde_json::{Value, json};
    use std::io::Write;

    struct Game(PathBuf, Profile);

    impl Drop for Game {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    impl Game {
        fn new(label: &str) -> Self {
            let root = testkit::game_folder(label);
            let id = "fabric-loader-0.20.1-26.3";
            let dir = root.join("versions").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(format!("{id}.json")), r#"{"inheritsFrom":"26.3"}"#).unwrap();
            let p = scan::version_profile(&root, id);
            Game(root, p)
        }

        fn path(&self, file: &str) -> PathBuf { self.0.join("mods").join(file) }

        fn jar(&self, file: &str, meta: Value) {
            testkit::zip(&self.path(file), &[("fabric.mod.json", &meta.to_string())]);
        }

        fn bundle(&self, child: Value) {
            let inner = self.0.join("part.zip");
            testkit::zip(&inner, &[("fabric.mod.json", &child.to_string())]);
            let mut out = zip::ZipWriter::new(fs::File::create(self.path("odd.jar.disabled")).unwrap());
            let options = zip::write::SimpleFileOptions::default();
            out.start_file("fabric.mod.json", options).unwrap();
            let top = json!({"id":"fabric-api","name":"Fabric API","version":"2","jars":[{"file":"part.jar"}]});
            out.write_all(top.to_string().as_bytes()).unwrap();
            out.start_file("part.jar", options).unwrap();
            out.write_all(&fs::read(inner).unwrap()).unwrap();
            out.finish().unwrap();
        }

        fn report(&self) -> (Report, Vec<String>) {
            let mut r = scan::scan_local(&self.0, &self.1);
            scan::relations(&mut r);
            let found = HashMap::from([("fabric-api".into(), ("api".into(), "Fabric API".into()))]);
            let (issues, missing) = checks::check(&r, &found);
            r.issues = issues;
            (r, missing)
        }
    }

    #[test]
    fn one_action_for_api_and_its_parts() {
        let g = Game::new("enable-bundle");
        for id in ["first", "second"] {
            g.jar(&format!("{id}.jar"), json!({"id":id,"version":"1","depends":{"fabric-api":">=2"}}));
        }
        g.jar("third.jar", json!({"id":"third","version":"1","depends":{"fabric-resource-conditions-api-v1":"3","alias":"3"}}));
        g.bundle(json!({"id":"fabric-resource-conditions-api-v1","version":"3","provides":["alias"]}));
        let (r, missing) = g.report();
        assert!(missing.is_empty(), "{missing:?} {:?}", r.issues);
        assert_eq!(r.issues.len(), 1);
        // One suggested enable repairs all three consumers, including a nested ID.
        assert_eq!(r.items.len(), 4);
        for i in 0..r.items.len() {
            assert!(matches!(r.problems(i).next().and_then(|issue| issue.fix.as_ref()), Some((_, Fix::Enable(_)))), "{}", r.items[i].file);
        }
        assert!(g.path("odd.jar.disabled").exists());
        let all = crate::screens::home::fix_all(&r, &[]).unwrap();
        assert_eq!(all.len(), 1);
        assert!(matches!(&all[0], Fix::Enable(req) if req.path == g.path("odd.jar.disabled")));
        assert!(crate::screens::home::fix_all(&r, &all).is_none());
        let mut app = crate::App::before_check(&eframe::egui::Context::default(), g.0.clone());
        app.report = Some(r);
        app.request(all.clone());
        let question = app.ask.open.as_ref().unwrap();
        assert_eq!(question.choices.len(), 1);
        assert!(question.choices[0].text.contains("Fabric API"));
        assert!(app.queue.tasks.is_empty());
        let fix: Fix = serde_json::from_value(serde_json::to_value(&all[0]).unwrap()).unwrap();
        let done = apply::apply(&fix, &g.0, &g.1, "one", &Default::default()).unwrap();
        let (after, missing) = g.report();
        assert!(g.path("odd.jar").exists() && missing.is_empty());
        let owner = after.items.iter().position(|it| it.file == "odd.jar").unwrap();
        assert_eq!(after.needed_by[owner].len(), 3);
        changes::write_journal(&g.0, "one", &done.steps);
        changes::restore(&g.0, &changes::backup_dir(&g.0).join("one"), "undo").unwrap();
        assert!(g.path("odd.jar.disabled").exists() && !g.path("odd.jar").exists());
    }

    fn library(label: &str) -> Game {
        let g = Game::new(label);
        g.jar("main.jar", json!({"id":"main","version":"1","depends":{"fabric-api":">=2"}}));
        g.jar("odd.jar.disabled", json!({"id":"fabric-api","version":"2","depends":{"minecraft":"26.3","fabricloader":">=0.20"}}));
        g
    }

    fn fixes(g: &Game) -> Vec<Fix> {
        g.report().0.issues.into_iter().filter_map(|issue| issue.fix.map(|(_, f)| f)).collect()
    }

    #[test]
    fn incompatible_or_unreadable_candidates_keep_the_download() {
        for (n, extra) in [
            json!({"version":"1"}), json!({"environment":"server"}), json!({"depends":{"minecraft":"27"}}),
            json!({"depends":{"fabricloader":">0.21"}}), json!({"depends":{"other":"*"}}),
            json!({"depends":{"java":">=21"}}), json!({"depends":{"minecraft":"unknown"}}),
            json!({"breaks":{"main":"*"}}), json!({"conflicts":{"main":"1"}}),
            json!({"jars":[{"file":"gone.jar"}]}), json!({"provides":["main"]}),
            json!({"breaks":{"minecraft":"26.3"}}), json!({"depends":42}), json!({"id":"unrelated"}),
        ].into_iter().enumerate() {
            let g = Game::new(&format!("enable-invalid-{n}"));
            g.jar("user.jar", json!({"id":"main","version":"1","depends":{"fabric-api":">=2"}}));
            let mut meta = json!({"id":"fabric-api","version":"2"});
            meta.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            g.jar("fabric-api.jar.disabled", meta);
            assert!(matches!(fixes(&g).as_slice(), [Fix::Install { .. }]), "{n}");
        }
        let g = library("enable-broken");
        fs::write(g.path("odd.jar.disabled"), "broken").unwrap();
        assert!(matches!(fixes(&g).as_slice(), [Fix::Install { .. }]));
    }

    #[test]
    fn every_consumer_and_nested_rule_must_agree() {
        for (n, rule) in [
            json!({"depends":{"fabric-api":"<2"}}), json!({"breaks":{"part":"*"}}),
            json!({"conflicts":{"fabric-api":">=2"}}), json!({"depends":{"part":">4"}})
        ].into_iter().enumerate() {
            let g = library(&format!("enable-users-{n}"));
            g.bundle(json!({"id":"part","version":"3"}));
            let mut other = json!({"id":"other","version":"1"});
            other.as_object_mut().unwrap().extend(rule.as_object().unwrap().clone());
            g.jar("other.jar", other);
            assert!(!fixes(&g).iter().any(|f| matches!(f, Fix::Enable(_))), "{n}");
        }
        let g = library("enable-child");
        g.bundle(json!({"id":"part","version":"3","depends":{"extra":"*"}}));
        assert!(matches!(fixes(&g).as_slice(), [Fix::Install { .. }]));
    }

    #[test]
    fn ambiguity_is_not_an_install_or_a_toggle() {
        let g = library("enable-twins");
        g.jar("two.jar.disabled", json!({"id":"fabric-api","version":"3"}));
        assert!(fixes(&g).is_empty());
        let g = library("enable-dest");
        g.jar("odd.jar", json!({"id":"something","version":"1"}));
        assert!(matches!(fixes(&g).as_slice(), [Fix::Install { .. }]));
    }

    #[test]
    fn two_independent_libraries_in_one_journal() {
        let g = library("enable-batch");
        g.jar("extra.jar", json!({"id":"extra","version":"1","depends":{"cloth-config":"*"}}));
        g.jar("second.jar.disabled", json!({"id":"cloth-config","version":"3"}));
        let all = crate::screens::home::fix_all(&g.report().0, &[]).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|f| matches!(f, Fix::Enable(_))));
        let job = apply::Job { root: g.0.clone(), p: g.1.clone(), stamp: "two".into(), what: changes::What::Change, fixes: all };
        let ran = apply::run(&job, &Default::default(), &|_, result| { result.unwrap(); });
        assert!(ran.changed && ran.failed == 0 && g.report().1.is_empty());
        let steps = changes::restore(&g.0, &changes::backup_dir(&g.0).join("two"), "undo").unwrap();
        assert_eq!(steps.len(), 2);
        assert!(g.path("odd.jar.disabled").exists() && g.path("second.jar.disabled").exists());
    }

    #[test]
    fn cancellation_and_changed_files_leave_the_choice_off() {
        struct Stop;
        impl Watch for Stop { fn stopped(&self) -> bool { true } }
        struct During(PathBuf);
        impl Watch for During { fn hold(&self) { fs::write(&self.0, "changed").unwrap(); } }
        for (n, file) in ["main.jar", "odd.jar.disabled", "new.jar", "odd.jar"].iter().enumerate() {
            let g = library(&format!("enable-stale-{n}"));
            let fix = fixes(&g).pop().unwrap();
            let Fix::Enable(req) = fix else { panic!() };
            assert!(req.apply(&g.0, &g.1, &Stop, &mut HashSet::new()).is_err());
            let path = g.path(file);
            assert!(req.apply(&g.0, &g.1, &During(path.clone()), &mut HashSet::new()).is_err());
            assert!(g.path("odd.jar.disabled").exists());
            assert_eq!(fs::read(path).unwrap(), b"changed");
        }
    }

    #[test]
    fn online_conflict_restores_a_real_download_even_after_replan() {
        use super::super::model::Remote;
        let g = library("enable-online");
        let (mut r, _) = g.report();
        for it in &mut r.items {
            it.current = Some(if it.enabled {
                Remote { project: "user".into(), incompatible: vec!["api".into()], ..Default::default() }
            } else {
                Remote { project: "api".into(), ..Default::default() }
            });
        }
        let found = HashMap::from([("fabric-api".into(), ("api".into(), "Fabric API".into()))]);
        let (issues, missing) = checks::check(&r, &found);
        assert_eq!(missing, ["fabric-api"]);
        let fixes: Vec<_> = issues.into_iter().filter_map(|i| Some(i.fix?.1)).collect();
        for plan in [&fixes, &crate::queue::replan(&fixes, &r)] {
            assert!(matches!(plan.as_slice(), [Fix::Install { project, have, .. }] if project == "api" && have == &["user"]));
        }
    }

    #[test]
    fn stale_profile_wrong_loader_and_conflicting_batch() {
        let g = library("enable-profile");
        let fix = fixes(&g).pop().unwrap();
        let id = &g.1.id;
        fs::write(g.0.join("versions").join(id).join(format!("{id}.json")), r#"{"inheritsFrom":"27"}"#).unwrap();
        assert!(apply::apply(&fix, &g.0, &g.1, "stale", &Default::default()).is_err());
        assert!(g.path("odd.jar.disabled").exists());
        let g = library("enable-loader");
        testkit::zip(&g.path("odd.jar.disabled"), &[("quilt.mod.json", r#"{"quilt_loader":{"id":"fabric-api","version":"2"}}"#)]);
        assert!(matches!(fixes(&g).as_slice(), [Fix::Install { .. }]));
        let g = library("enable-conflicting");
        g.jar("extra.jar", json!({"id":"extra","version":"1","depends":{"cloth-config":"*"}}));
        g.jar("second.jar.disabled", json!({"id":"cloth-config","version":"3","breaks":{"fabric-api":"*"}}));
        assert!(crate::screens::home::fix_all(&g.report().0, &[]).is_none());
    }

    #[test]
    #[ignore] // global language, run alone
    fn enable_in_every_language() {
        use eframe::egui::{self, accesskit::{Action, ActionRequest, Role, TreeId}};
        let g = library("enable-languages");
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let ctx = egui::Context::default();
            let mut app = crate::App::before_check(&ctx, g.0.clone());
            app.profiles = vec![g.1.clone()];
            app.sel = 0;
            app.ask.precheck = false;
            let (r, _) = g.report();
            let label = r.issues[0].fix.as_ref().unwrap().0.clone();
            app.report = Some(r);
            let mut window = testkit::Window::new(&ctx, 960.0, 760.0);
            let click = |tree: &egui::accesskit::TreeUpdate, label: &str| {
                let (id, node) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(label))
                    .unwrap_or_else(|| panic!("{} {label}", lang.code));
                assert!(node.bounds().unwrap().x1 <= 960.0);
                vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
            };
            let tree = window.settle(&mut app);
            window.draw_with(&mut app, click(&tree, &label));
            let tree = window.settle(&mut app);
            assert!(matches!(app.ask.open.as_ref().unwrap().choices[0].fix, Fix::Enable(_)));
            window.draw_with(&mut app, click(&tree, &t!("common-cancel")));
            assert!(app.ask.open.is_none() && app.queue.tasks.is_empty() && g.path("odd.jar.disabled").exists());
        }
        crate::i18n::set("ru");
    }

    #[cfg(windows)]
    #[test]
    fn locked_before_or_after_scan() {
        use std::os::windows::fs::OpenOptionsExt;
        let g = library("enable-held");
        let fix = fixes(&g).pop().unwrap();
        let path = g.path("odd.jar.disabled");
        let held = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
        assert!(fixes(&g).is_empty());
        assert!(apply::apply(&fix, &g.0, &g.1, "held", &Default::default()).is_err());
        drop(held);
        assert!(path.exists());
        assert!(matches!(fixes(&g).as_slice(), [Fix::Enable(_)]));
    }
}
