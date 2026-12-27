//! A first start with mods, a starting set of mods, and the launcher about to start another installation than the
//! one Modivi checks.
//!
//! - **A first start with mods.** When the official launcher has no mod loader at all, the first page leads to «Подобрать
//!   моды» (`quiz.rs`): the game version shown, or the newest full release if Fabric (or Quilt) and Fabric API are
//!   not out for it (`first_game`), a new installation for it in the launcher, and the mods picked there. It is one
//!   batch, so the history of changes takes all of it back at once. NeoForge and Forge rebuild the game with their own
//!   installers: for them, their site and what to do there.
//! - **A starting set.** A game that has a loader but no mods yet is led there too.
//! - **The launcher's choice.** When the launcher opens, it picks the installation played last: the newest
//!   `lastUsed` in launcher_profiles.json (read from the launcher's own code, version 3.43). Picking another one in
//!   it is remembered only after «Играть». When that is not the game Modivi checks, the first page says so; with
//!   the launcher closed, a button gives that installation the newest time.
//!
//! The cards on the first page and the question before a start are `starter_view.rs`.

use crate::apply::Done;
use crate::game::model::{Kind, Profile, loader_name};
use crate::net::{self, loaders::FABRIC_GAMES, modrinth::FABRIC_API};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

// Game versions as the loaders' sites list them, newest first, each marked stable or not (Fabric's: `net`).
const QUILT_GAMES: &str = "https://meta.quiltmc.org/v3/versions/game";

/// The launcher version of `loader` `version` for game `mc`, as its installer names it.
pub(crate) fn target(loader: &str, mc: &str, version: &str) -> Profile {
    Profile { id: crate::game::model::installer_id(loader, version, mc), mc: mc.into(), loader: loader.into(), loader_ver: version.into(), ..Default::default() }
}

/// The newest full releases of the game, newest first, as the site of `loader` (Fabric's, or Quilt's) lists them.
pub(crate) fn releases(loader: &str) -> Result<Vec<String>, String> {
    let url = if loader == "quilt" { QUILT_GAMES } else { FABRIC_GAMES };
    let list: Value = serde_json::from_slice(&net::fetch_bytes(url, 4 << 20)?).map_err(|e| e.to_string())?;
    Ok(list.as_array().into_iter().flatten().filter(|v| v["stable"] == true).filter_map(|v| v["version"].as_str().map(String::from)).collect())
}

/// The releases a first start tries, in order: the one the player has open (`shown`), if it is a full release the
/// loader knows, then the newest ones.
fn tries(releases: Vec<String>, shown: &str) -> Vec<String> {
    let mine = releases.iter().find(|mc| *mc == shown).cloned();
    mine.into_iter().chain(releases.into_iter().take(4).filter(|mc| mc != shown)).collect()
}

/// The game a first start with Fabric or Quilt goes to: the first of `tries` that the loader and Fabric API (the
/// base nearly every mod for them needs) are out for, as the installation it will be. Off the window's thread: it
/// asks the internet.
pub fn first_game(loader: &str, shown: &str) -> Result<Profile, String> {
    for mc in tries(releases(loader)?, shown) {
        if net::modrinth::versions_only(FABRIC_API, Kind::Mod, &target(loader, &mc, ""))?.is_empty() {
            continue;
        }
        if let Some(v) = net::loaders::loader_latest(loader, &mc) {
            return Ok(target(loader, &mc, &v));
        }
    }
    Err(t!("starter-not-ready", loader = loader_name(loader)))
}

// ---------- the launcher's installations ----------

/// An installation of the official launcher: one entry of launcher_profiles.json.
#[derive(Clone, Debug)]
struct Install {
    key: String,
    name: String,
    kind: String,    // "custom", "latest-release", "latest-snapshot"
    version: String, // the version folder it starts, or "latest-release" / "latest-snapshot"
    used: i64,       // when it was played last, ms since 1970
    dir: String,     // its own game folder («Папка игры»); "" plays in the launcher's folder
}

impl Install {
    /// Its game folder, when it is its own and not the launcher's (`home`); a relative one is taken from there.
    fn own(&self, home: &Path) -> Option<PathBuf> {
        let dir = home.join(self.dir.trim());
        (!self.dir.trim().is_empty() && !same_dir(&dir, home)).then_some(dir)
    }

    /// As the launcher names it.
    fn title(&self) -> String {
        match (self.kind.as_str(), self.version.as_str()) {
            ("latest-release", _) | (_, "latest-release") => t!("starter-latest-release"),
            ("latest-snapshot", _) | (_, "latest-snapshot") => t!("starter-latest-snapshot"),
            _ if !self.name.trim().is_empty() => self.name.clone(),
            _ => self.version.clone(),
        }
    }
}

fn installs(j: &Value) -> Vec<Install> {
    let s = |v: &Value| v.as_str().unwrap_or("").to_string();
    j["profiles"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(key, p)| Install { key: key.clone(), name: s(&p["name"]), kind: s(&p["type"]), version: s(&p["lastVersionId"]), used: millis(p["lastUsed"].as_str().unwrap_or("")).unwrap_or(0), dir: s(&p["gameDir"]) })
        .collect()
}

/// The one the launcher picks when it opens: played last. Of two played at the same moment, the first.
fn chosen(list: &[Install]) -> Option<&Install> {
    list.iter().rev().max_by_key(|i| i.used)
}

/// The installation of a game: the one with key `install` (an installation with a game folder of its own), else, of
/// those that start `version` in the launcher's folder (`home`), the one played last.
fn best<'a>(list: &'a [Install], home: &Path, install: &str, version: &str) -> Option<&'a Install> {
    if !install.is_empty() {
        return list.iter().find(|i| i.key == install);
    }
    list.iter().filter(|i| i.version == version && i.own(home).is_none()).rev().max_by_key(|i| i.used)
}

/// Two names of one folder: as written, or once links and `..` are followed (the launcher may write either).
fn same_dir(a: &Path, b: &Path) -> bool {
    a == b || matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

/// The version folder the launcher played last in its own folder (`home`), of those named by their version ("Latest
/// release" and "Latest snapshot" follow Mojang's list instead): the game Modivi shows at first.
pub(crate) fn played_last(j: &Value, home: &Path, available: &[Profile]) -> Option<String> {
    let mut candidates = installs(j).into_iter().filter(|i| {
        i.used > 0 && !i.version.starts_with("latest-") && available.iter().any(|p| p.id == i.version) && i.own(home).is_none()
    }).collect::<Vec<_>>();
    candidates.sort_by_key(|i| std::cmp::Reverse(i.used));
    let last = candidates.first()?;
    // Installations of the same version may tie. Different versions at the same instant
    // give no information about which one was used last.
    candidates.iter().take_while(|i| i.used == last.used).all(|i| i.version == last.version).then(|| last.version.clone())
}

/// The installations with a game folder of their own («Папка игры»), each a game of its own: its mods, settings and
/// worlds are in that folder, its versions and libraries in the launcher's (`home`). One whose folder or version is
/// not there yet (the launcher makes both at its first start) is left out, unless Modivi made it there: it may have
/// more to put in. Of two in one folder the one played last is kept.
pub(crate) fn own_folders(home: &Path) -> Vec<crate::launcher::others::Instance> {
    let Ok(j) = crate::launcher::official::launcher_read(home) else { return Vec::new() };
    let mut list = installs(&j);
    list.sort_by_key(|i| std::cmp::Reverse(i.used));
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for i in &list {
        let Some(dir) = i.own(home).filter(|d| d.is_dir()) else { continue };
        let id = runs(home, i);
        let here = crate::game::scan::version_here(home, &id) || crate::launcher::fresh::ours(&dir, &i.key);
        if !here || !seen.insert(std::fs::canonicalize(&dir).unwrap_or_else(|_| dir.clone())) {
            continue;
        }
        let mut profile = crate::game::scan::version_profile(home, &id);
        profile.jar = Some(profile.game_jar(home));
        (profile.install, profile.launcher_dir) = (i.key.clone(), Some(home.to_path_buf()));
        out.push(crate::launcher::others::Instance { name: i.title(), dir, profile, played: (i.used.max(0) / 1000) as u64 });
    }
    out
}

/// Every installation with a game folder of its own in list `j` (of the launcher's folder `home`): its key and folder.
pub(crate) fn own_dirs(j: &Value, home: &Path) -> Vec<(String, PathBuf)> {
    installs(j).into_iter().filter_map(|i| Some((i.key.clone(), i.own(home)?))).collect()
}

/// The keys of the installations that start game `p`: its own one, or those that start its version in the launcher's
/// folder (`home`).
pub(crate) fn keys_of(j: &Value, home: &Path, p: &Profile) -> Vec<String> {
    let list = installs(j);
    if !p.install.is_empty() {
        return list.into_iter().filter(|i| i.key == p.install).map(|i| i.key).collect();
    }
    list.into_iter().filter(|i| i.version == p.id && i.own(home).is_none()).map(|i| i.key).collect()
}

/// When each version of the official launcher was last started in its folder (seconds since 1970), by version folder:
/// an installation that starts "the latest release" counts for the version it is now. One with a game folder of its
/// own is a game of its own (`own_folders`).
pub(crate) fn played(root: &Path) -> std::collections::HashMap<String, u64> {
    let mut by = std::collections::HashMap::new();
    let Ok(j) = crate::launcher::official::launcher_read(root) else { return by };
    for i in installs(&j).iter().filter(|i| i.used > 0 && i.own(root).is_none()) {
        let at = by.entry(runs(root, i)).or_insert(0);
        *at = (*at).max(i.used as u64 / 1000);
    }
    by
}

/// The key of game `p`'s installation (`best`) in the launcher's folder `home`.
pub(crate) fn install_of(j: &Value, home: &Path, p: &Profile) -> Option<String> {
    best(&installs(j), home, &p.install, &p.id).map(|i| i.key.clone())
}

/// The version folder an installation starts: "latest-release" is the newest release the launcher knows of (its
/// copy of Mojang's list in `versions/`).
fn runs(root: &Path, i: &Install) -> String {
    let latest = |which: &str| -> String {
        let read = crate::game::scan::read_json::<Value>(&root.join("versions").join("version_manifest_v2.json"));
        read.and_then(|j| j["latest"][which].as_str().map(String::from)).unwrap_or_default()
    };
    match (i.kind.as_str(), i.version.as_str()) {
        ("latest-release", _) | (_, "latest-release") => latest("release"),
        ("latest-snapshot", _) | (_, "latest-snapshot") => latest("snapshot"),
        _ => i.version.clone(),
    }
}

/// The name an installation for `loader` and game `mc` gets, as the loader's own installer names it.
pub fn install_name(loader: &str, mc: &str) -> String {
    match loader {
        "fabric" | "quilt" => format!("{loader}-loader-{mc}"),
        l => format!("{} {mc}", loader_name(l)),
    }
}

/// Adds an installation that starts version `id` to the launcher's list (`j`: launcher_profiles.json), the way the
/// Fabric installer does: under its `name`, played "now", so the launcher picks it when it opens. One of that name
/// is taken over, unless the player gave it a game folder of its own: that is another game (`home`: the launcher's folder).
pub fn add_install(j: &mut Value, home: &Path, name: &str, id: &str) {
    let now = iso(newest(j));
    let taken = own_dirs(j, home).iter().any(|(key, _)| key == name);
    if !j["profiles"].is_object() {
        j["profiles"] = json!({});
    }
    let p = &mut j["profiles"][if taken { new_key(name) } else { name.to_string() }];
    if !p.is_object() {
        *p = json!({ "name": name, "type": "custom", "created": now, "icon": "Crafting_Table" });
    }
    p["lastVersionId"] = id.into();
    p["lastUsed"] = now.into();
}

/// Adds an installation with game folder `dir` of its own (key `key`), as the launcher's own window makes one
/// (`icon: Furnace`), starting `version` and played "now", so the launcher opens with it.
pub fn add_own(j: &mut Value, key: &str, name: &str, version: &str, dir: &Path) {
    let now = iso(newest(j));
    if !j["profiles"].is_object() {
        j["profiles"] = json!({});
    }
    j["profiles"][key] = json!({ "name": name, "type": "custom", "created": now, "lastUsed": now, "icon": "Furnace", "lastVersionId": version, "gameDir": dir.to_string_lossy() });
}

/// A key for a new installation, as the launcher's own look (32 hex digits): from the moment, the name and a count, so
/// two made one after another differ.
pub fn new_key(name: &str) -> String {
    use std::hash::{Hash, Hasher};
    static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (name, crate::time::now_ms(), std::process::id(), MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).hash(&mut h);
    let a = h.finish();
    a.hash(&mut h);
    format!("{a:016x}{:016x}", h.finish())
}

/// A random-looking UUID (version 4 form), as Modrinth App names its instances: from the same mix as `new_key`.
pub fn new_uuid(name: &str) -> String {
    let k = new_key(name);
    format!("{}-{}-4{}-a{}-{}", &k[..8], &k[8..12], &k[13..16], &k[17..20], &k[20..32])
}

/// The log line after `add_install`.
pub fn added(install: &str, loader: &str, version: &str) -> String {
    t!("starter-added", install = install, loader = loader, version = version)
}

/// "Now", but surely after every installation's own time (a clock set back would leave the new one second).
fn newest(j: &Value) -> i64 {
    let last = installs(j).iter().map(|i| i.used).max().unwrap_or(0);
    crate::time::now_ms().max(last + 1)
}

/// The launcher's file is changed only while the launcher is closed: an open one keeps its own list and writes it
/// over the file at «Играть», and the change would be lost without a word (`apply::apply` asks this first).
pub fn closed() -> Result<(), String> {
    if launcher_open() == Some(true) { Err(t!("starter-pick-open")) } else { Ok(()) }
}

/// Makes the launcher start version `version` (the game Modivi shows, `p`) when it opens next: its installation
/// gets the newest "played" time; with none, one is added. The old launcher_profiles.json is kept, so this can be
/// undone.
pub fn pick(root: &Path, p: &Profile, version: &str, stamp: &str) -> Result<Done, String> {
    let home = p.launcher_home(root);
    let (mut j, before) = crate::launcher::official::snapshot(&home)?;
    let list = installs(&j);
    let name = match best(&list, &home, &p.install, version) {
        Some(i) => {
            j["profiles"][&i.key]["lastUsed"] = iso(newest(&j)).into();
            i.title()
        }
        // Its own installation is gone from the launcher: none is made in its place without its folder.
        None if !p.install.is_empty() => return Err(t!("net-no-launcher-profile", version = version)),
        None => {
            let name = install_name(&p.loader, &p.mc);
            add_install(&mut j, &home, &name, version);
            name
        }
    };
    let step = crate::launcher::official::launcher_write(root, &home, &j, &before, stamp)?;
    Ok(Done { log: t!("starter-picked", name = name), steps: vec![step], freed: 0 })
}

/// The launcher would start something else than the game Modivi checks.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrong {
    pub now: String,          // the installation it starts, as it names it
    pub plain: bool,          // that one has no mod loader
    pub want: Option<String>, // the installation of the game Modivi checks, if there is one
    pub version: String,      // the version folder of that game
}

/// Whether the launcher, as its file is now, starts another game than `p` (a game with a loader; `all`: every
/// version folder, to tell which have a loader).
pub(super) fn wrong(root: &Path, p: &Profile, all: &[Profile]) -> Option<Wrong> {
    if !p.official() || p.unconfirmed || p.loader.is_empty() || p.id.is_empty() {
        return None;
    }
    let j = crate::launcher::official::launcher_read(root).ok()?;
    let list = installs(&j);
    let now = chosen(&list)?;
    if now.used <= 0 || list.iter().any(|i| i.used == now.used && (i.version != now.version || i.dir != now.dir)) {
        return None;
    }
    let runs = runs(root, now);
    // The same version is not enough: an installation with a folder of its own plays other mods.
    let same = if p.install.is_empty() { runs == p.id && now.own(root).is_none() } else { now.key == p.install };
    if same {
        return None;
    }
    let plain = all.iter().find(|x| x.id == runs).is_none_or(|x| x.loader.is_empty());
    Some(Wrong { now: now.title(), plain, want: best(&list, root, &p.install, &p.id).map(Install::title), version: p.id.clone() })
}

// ---------- is the launcher open ----------

/// Whether the official launcher is open. None: cannot tell. Tests say it themselves (`tests::OPEN`): they must
/// not depend on the launcher of the computer they run on.
pub fn launcher_open() -> Option<bool> {
    #[cfg(test)]
    return tests::OPEN.with(std::cell::Cell::get);
    #[cfg(not(test))]
    crate::os::launcher_running()
}

// ---------- time as the launcher writes it ----------

/// "2026-11-13T15:29:27.964Z" -> ms since 1970. A time with an offset ("…+03:00", as the Fabric installer may write
/// it) counts too. None: not such a time.
fn millis(s: &str) -> Option<i64> {
    let secs = crate::time::secs_of(s)?;
    // secs_of normalizes e.g. November 31 or 25:00. Such dates cannot decide a profile.
    let normalized = iso(secs * 1000);
    if s.get(..10)? != &normalized[..10] || s.get(11..19)? != &normalized[11..19] {
        return None;
    }
    let mut rest = s.get(19..)?;
    let mut ms = 0;
    if let Some(r) = rest.strip_prefix('.') {
        let n = r.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 { return None; }
        ms = format!("{:0<3}", &r[..n.min(3)]).parse().unwrap_or(0);
        rest = &r[n..];
    }
    let zone = match rest {
        "" | "Z" | "z" => 0,
        z => {
            let sign = match z.as_bytes()[0] {
                b'+' => 1,
                b'-' => -1,
                _ => return None,
            };
            if !(z.len() == 5 || (z.len() == 6 && z.as_bytes()[3] == b':')) {
                return None;
            }
            let hm = z[1..].replace(':', "");
            if hm.len() != 4 || !hm.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            let (h, m) = (hm[..2].parse::<i64>().ok()?, hm[2..].parse::<i64>().ok()?);
            if h > 23 || m > 59 { return None; }
            sign * (h * 60 + m)
        }
    };
    Some((secs - zone * 60) * 1000 + ms)
}

/// ms since 1970 -> "2026-11-13T15:29:27.964Z", as the launcher writes its times.
fn iso(ms: i64) -> String {
    let [y, m, d, h, mi, s] = crate::time::civil(ms.div_euclid(1000));
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{:03}Z", ms.rem_euclid(1000))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The version shown goes first, an old one too; one the loader does not know (a snapshot) leaves the newest.
    #[test]
    fn the_version_shown_is_tried_first() {
        let all = || ["26.4.1", "26.4", "26.3", "26.2", "26.1", "1.21.1"].map(String::from).to_vec();
        assert_eq!(tries(all(), "26.3"), ["26.3", "26.4.1", "26.4", "26.2"]);
        assert_eq!(tries(all(), "1.21.1"), ["1.21.1", "26.4.1", "26.4", "26.3", "26.2"]);
        for unknown in ["26w51a", "1.12.2", ""] {
            assert_eq!(tries(all(), unknown), ["26.4.1", "26.4", "26.3", "26.2"], "{unknown}");
        }
    }
    use crate::apply::Fix;
    use crate::game::changes;
    use std::fs;

    thread_local! {
        /// What `launcher_open` says in a test: closed, unless the test opens it.
        pub(crate) static OPEN: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(Some(false)) };
    }

    #[test]
    fn launcher_times() {
        assert_eq!(millis("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(millis("1970-01-02T00:00:00Z"), Some(86_400_000));
        let t = millis("2026-11-13T15:29:27.964Z").unwrap();
        assert_eq!(iso(t), "2026-11-13T15:29:27.964Z");
        // The Fabric installer may write the local time with its offset: the same moment.
        assert_eq!(millis("2026-10-31T17:21:23.000+03:00"), millis("2026-10-31T14:21:23.000Z"));
        assert_eq!(millis("2026-10-31T14:21:23.5-0130"), millis("2026-10-31T15:51:23.500Z"));
        assert_eq!(iso(millis("2000-02-29T23:59:59.999Z").unwrap() + 1), "2000-03-01T00:00:00.000Z");
        for bad in ["", "latest", "2026-11-13", "2026-11-13T15:29:27.964X", "2026/11/13T15:29:27Z"] {
            assert_eq!(millis(bad), None, "{bad}");
        }
    }

    const FABRIC: &str = "fabric-loader-0.20.1-26.3";

    /// A game folder as the official launcher leaves it: the newest release and a Fabric version for it, Mojang's
    /// list next to them, and the launcher's installations (`profiles`).
    fn game(name: &str, profiles: Value) -> (std::path::PathBuf, Profile, Vec<Profile>) {
        let root = crate::testkit::temp(&format!("starter-{name}"));
        let versions = root.join("versions");
        for (id, json) in [("26.3", json!({"id": "26.3"})), (FABRIC, json!({"id": FABRIC, "inheritsFrom": "26.3"}))] {
            fs::create_dir_all(versions.join(id)).unwrap();
            fs::write(versions.join(id).join(format!("{id}.json")), json.to_string()).unwrap();
        }
        fs::write(versions.join("version_manifest_v2.json"), r#"{"latest":{"release":"26.3","snapshot":"26.4-snapshot-8"},"versions":[]}"#).unwrap();
        fs::write(root.join("launcher_profiles.json"), json!({"profiles": profiles, "settings": {"keepLauncherOpen": true}, "version": 3}).to_string()).unwrap();
        let (all, _) = crate::game::scan::profiles(&root);
        let p = all.iter().find(|x| x.id == FABRIC).cloned().unwrap();
        (root, p, all)
    }

    /// The launcher's lists in `versions/` are no versions; and a version folder an undo emptied is none either.
    #[test]
    fn versions_are_folders_with_their_file() {
        let (root, _, all) = game("folders", json!({}));
        fs::create_dir_all(root.join("versions/fabric-loader-0.19.0-26.3")).unwrap();
        let (all2, _) = crate::game::scan::profiles(&root);
        let ids = |l: &[Profile]| l.iter().map(|x| x.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&all), vec![FABRIC.to_string(), "26.3".to_string()]);
        assert_eq!(ids(&all2), ids(&all));
        let _ = fs::remove_dir_all(&root);
    }

    /// The launcher opens with the installation played last. "Latest release" played after the Fabric one: the game
    /// starts without mods. The button gives the Fabric one the newest time, and the history takes it back.
    #[test]
    fn launcher_starts_another_game() {
        let profiles = json!({
            "a1": {"name": "", "type": "latest-release", "lastVersionId": "latest-release", "lastUsed": "2026-11-13T15:29:27.964Z", "icon": "Grass"},
            "fabric-loader-26.3": {"name": "fabric-loader-26.3", "type": "custom", "lastVersionId": FABRIC, "lastUsed": "2026-11-12T10:00:00.000Z", "javaArgs": "-Xmx6G"},
            "b2": {"name": "", "type": "latest-snapshot", "lastVersionId": "latest-snapshot", "lastUsed": "1970-01-01T00:00:00.000Z"}
        });
        let (root, p, all) = game("wrong", profiles);
        crate::i18n::set("ru");
        let w = wrong(&root, &p, &all).expect("the launcher starts the newest release");
        assert_eq!(w, Wrong { now: "Последняя версия".into(), plain: true, want: Some("fabric-loader-26.3".into()), version: FABRIC.into() });

        let done = pick(&root, &p, FABRIC, "p1").unwrap();
        changes::write_journal(&root, "p1", &done.steps);
        assert_eq!(wrong(&root, &p, &all), None, "now it starts the Fabric one");
        let j: Value = serde_json::from_slice(&fs::read(root.join("launcher_profiles.json")).unwrap()).unwrap();
        let fab = &j["profiles"]["fabric-loader-26.3"];
        assert!(millis(fab["lastUsed"].as_str().unwrap()).unwrap() > millis("2026-11-13T15:29:27.964Z").unwrap());
        assert_eq!((fab["javaArgs"].as_str(), j["settings"]["keepLauncherOpen"].as_bool()), (Some("-Xmx6G"), Some(true)), "the rest stays");
        assert_eq!(installs(&j).len(), 3, "no installation added");

        let back = changes::restore(&root, &changes::batches(&root)[0].path, "p2").unwrap();
        assert_eq!(back.len(), 1);
        assert!(wrong(&root, &p, &all).is_some(), "undone");
        let _ = fs::remove_dir_all(&root);
    }

    /// Something else than a list in the launcher's file: nothing is changed there, and Modivi does not close.
    #[test]
    fn the_launchers_list_is_no_list() {
        let (root, p, _) = game("no-list", json!({}));
        crate::i18n::set("ru");
        for odd in ["[]", "\"\"", "7", "null"] {
            fs::write(root.join("launcher_profiles.json"), odd).unwrap();
            assert!(pick(&root, &p, FABRIC, "o1").is_err_and(|e| e.contains("launcher_profiles.json")), "{odd}");
            assert_eq!(fs::read_to_string(root.join("launcher_profiles.json")).unwrap(), odd);
        }
        let _ = fs::remove_dir_all(&root);
    }

    /// A Fabric version with no installation in the launcher (taken away there): the button adds one, as the Fabric
    /// installer would, and the launcher picks it. Its time beats one set in the future by a wrong clock.
    #[test]
    fn launcher_has_no_installation() {
        let profiles = json!({"a1": {"type": "custom", "name": "Старая", "lastVersionId": "26.3", "lastUsed": "2099-01-01T00:00:00.000Z"}});
        let (root, p, all) = game("none", profiles);
        crate::i18n::set("ru");
        let w = wrong(&root, &p, &all).unwrap();
        assert_eq!((w.now.as_str(), w.plain, w.want), ("Старая", true, None));
        pick(&root, &p, FABRIC, "n1").unwrap();
        assert_eq!(wrong(&root, &p, &all), None);
        let j: Value = serde_json::from_slice(&fs::read(root.join("launcher_profiles.json")).unwrap()).unwrap();
        let new = &j["profiles"]["fabric-loader-26.3"];
        assert_eq!((new["name"].as_str(), new["type"].as_str(), new["lastVersionId"].as_str()), (Some("fabric-loader-26.3"), Some("custom"), Some(FABRIC)));
        assert!(new["created"].is_string() && new["icon"].is_string());
        let _ = fs::remove_dir_all(&root);
    }

    /// The installation Fabric's installer made was given a game folder of its own in the launcher, which keeps its key:
    /// it stays as it is, and the game of the launcher's folder gets another one, which the launcher picks.
    #[test]
    fn the_usual_name_is_another_game() {
        let (root, p, all) = game("usual", json!({}));
        let theirs = json!({"type": "custom", "name": "fabric-loader-26.3", "lastVersionId": "26.2", "lastUsed": "2026-11-13T10:00:00.000Z", "gameDir": root.join("packs/one").to_string_lossy()});
        fs::write(root.join("launcher_profiles.json"), json!({"profiles": {"fabric-loader-26.3": theirs}, "version": 3}).to_string()).unwrap();
        pick(&root, &p, FABRIC, "u1").unwrap();
        assert_eq!(wrong(&root, &p, &all), None, "the launcher starts the game shown");
        let j = crate::launcher::official::launcher_read(&root).unwrap();
        assert_eq!((&j["profiles"]["fabric-loader-26.3"], j["profiles"].as_object().unwrap().len()), (&theirs, 2));
    }

    /// The Fabric installer may write its times with an offset; the launcher compares moments, so does Modivi.
    /// A vanilla game shown, or the launcher already on the game: nothing to say.
    #[test]
    fn times_with_offsets_and_nothing_to_say() {
        let profiles = json!({
            "a1": {"type": "latest-release", "lastVersionId": "latest-release", "lastUsed": "2026-11-13T12:00:00.000Z"},
            "fabric-loader-26.3": {"type": "custom", "name": "fabric-loader-26.3", "lastVersionId": FABRIC, "lastUsed": "2026-11-13T14:30:00.000+02:00"}
        });
        let (root, p, all) = game("offsets", profiles);
        assert_eq!(wrong(&root, &p, &all), None, "14:30+02:00 is 12:30 UTC, after 12:00 UTC");
        let plain = all.iter().find(|x| x.id == "26.3").unwrap();
        assert_eq!(wrong(&root, plain, &all), None, "a game without mods is not warned about");
        let other = Profile { launcher: crate::launcher::others::PRISM.into(), ..p.clone() };
        assert_eq!(wrong(&root, &other, &all), None, "another launcher's game is not the official launcher's business");
        let _ = fs::remove_dir_all(&root);
    }

    /// An installation with a game folder of its own («Папка игры») is a game of its own: listed with its folder (one
    /// whose folder is not there yet is not), its memory and «Играть» go by its key, and the versions in the
    /// launcher's folder do not count its times. «Вернуть» puts the launcher's list back in the launcher's folder.
    #[test]
    fn installation_with_its_own_folder() {
        let (root, p, all) = game("own", json!({}));
        let own = crate::testkit::temp("starter-own-pack");
        fs::create_dir_all(own.join("mods")).unwrap();
        let profiles = json!({
            "main": {"type": "custom", "name": "fabric-loader-26.3", "lastVersionId": FABRIC, "lastUsed": "2026-11-12T10:00:00.000Z", "javaArgs": "-Xmx4G"},
            "pack": {"type": "custom", "name": "Сборка", "lastVersionId": FABRIC, "lastUsed": "2026-11-13T10:00:00.000Z", "gameDir": own.to_string_lossy(), "javaArgs": "-Xmx8G"},
            "here": {"type": "custom", "name": "Тоже .minecraft", "lastVersionId": "26.3", "lastUsed": "2026-11-11T10:00:00.000Z", "gameDir": root.to_string_lossy()},
            "later": {"type": "custom", "name": "Ещё не играли", "lastVersionId": FABRIC, "lastUsed": "2026-11-14T10:00:00.000Z", "gameDir": root.join("nowhere").to_string_lossy()}
        });
        fs::write(root.join("launcher_profiles.json"), json!({"profiles": profiles, "version": 3}).to_string()).unwrap();
        crate::i18n::set("ru");

        let games = own_folders(&root);
        assert_eq!(games.len(), 1, "the launcher's own folder and one not made yet are not games of their own");
        let g = &games[0];
        assert_eq!((g.name.as_str(), g.dir.as_path(), g.profile.install.as_str(), g.profile.id.as_str()), ("Сборка", own.as_path(), "pack", FABRIC));
        assert!(g.profile.official() && g.profile.launcher_home(&g.dir) == root);
        assert_eq!(g.profile.game_jar(&g.dir), root.join("versions").join("26.3").join("26.3.jar"));
        let j = crate::launcher::official::launcher_read(&root).unwrap();
        assert_eq!(played_last(&j, &root, &all).as_deref(), Some(FABRIC));
        assert_eq!(played(&root).get(FABRIC), Some(&(millis("2026-11-12T10:00:00.000Z").unwrap() as u64 / 1000)), "its times are its own");
        assert_eq!(crate::launcher::official::memory(&root, &p), Some(4096));
        assert_eq!(crate::launcher::official::memory(&g.dir, &g.profile), Some(8192));
        assert_eq!(keys_of(&j, &root, &p), vec!["main".to_string()], "a new loader for .minecraft leaves the installation with its own folder alone");
        assert_eq!(keys_of(&j, &root, &g.profile), vec!["pack".to_string()]);

        // The launcher starts the one played last, which plays elsewhere: wrong for both, though the version is theirs.
        let w = wrong(&root, &p, &all).unwrap();
        assert_eq!((w.now.as_str(), w.want.as_deref()), ("Ещё не играли", Some("fabric-loader-26.3")));
        assert_eq!(wrong(&root, &g.profile, &all).and_then(|w| w.want).as_deref(), Some("Сборка"));
        let done = pick(&g.dir, &g.profile, FABRIC, "p1").unwrap();
        changes::write_journal(&g.dir, "p1", &done.steps);
        assert_eq!(wrong(&root, &g.profile, &all), None, "picked by its key");
        assert!(wrong(&root, &p, &all).is_some(), "the .minecraft one is not picked by it");
        assert!(!g.dir.join("launcher_profiles.json").exists(), "the launcher's list stays in the launcher's folder");

        let back = changes::restore(&g.dir, &changes::batches(&g.dir)[0].path, "p2").unwrap();
        assert_eq!(back.len(), 1);
        assert!(!g.dir.join("launcher_profiles.json").exists());
        assert_eq!(crate::launcher::official::launcher_read(&root).unwrap(), j, "the list is back as it was, in its place");
        let _ = (fs::remove_dir_all(&root), fs::remove_dir_all(&own));
    }

    fn new_install(root: &Path, p: &Profile, key: &str, name: &str, version: &str, from: Option<&Path>, stamp: &str) -> Result<Done, String> {
        let f = Fix::NewInstall { key: key.into(), name: name.into(), version: version.into(), from: from.map(Into::into) };
        crate::launcher::fresh::put(root, p, &f, std::slice::from_ref(&f), stamp, &()).inspect(|_| crate::launcher::fresh::settled(root))
    }

    /// A new installation with a game folder of its own: in the launcher's list with its folder, the options of the game
    /// it came from copied in, made once only. Taken away, its whole folder goes into the backup of the launcher's
    /// folder and its entry leaves the list; «Вернуть» brings both back.
    #[test]
    fn installation_made_and_taken_away() {
        let profiles = json!({"main": {"type": "custom", "name": "fabric-loader-26.3", "lastVersionId": FABRIC, "lastUsed": "2026-11-12T10:00:00.000Z"}});
        let (home, _, _) = game("make", profiles);
        fs::write(home.join("options.txt"), "lang:ru_ru\n").unwrap();
        let own = home.join("games").join("Сборка 26.3");
        let key = new_key("Сборка 26.3");
        assert_ne!(key, new_key("Сборка 26.3"), "two made one after another differ");
        let p = Profile { install: key.clone(), launcher_dir: Some(home.clone()), ..crate::game::scan::version_profile(&home, FABRIC) };
        let done = new_install(&own, &p, &key, "Сборка 26.3", FABRIC, Some(home.as_path()), "m1").unwrap();
        changes::write_journal(&own, "m1", &done.steps);
        assert_eq!(fs::read_to_string(own.join("options.txt")).unwrap(), "lang:ru_ru\n");
        let games = own_folders(&home);
        assert_eq!(games.iter().map(|g| (g.name.as_str(), g.profile.install.as_str(), g.dir.as_path())).collect::<Vec<_>>(), vec![("Сборка 26.3", key.as_str(), own.as_path())]);
        let j = crate::launcher::official::launcher_read(&home).unwrap();
        assert_eq!(chosen(&installs(&j)).map(|i| i.key.as_str()), Some(key.as_str()), "the launcher opens with it");
        assert!(new_install(&own, &p, &key, "Сборка 26.3", FABRIC, None, "m2").is_err(), "made once only");

        fs::create_dir_all(own.join("mods")).unwrap();
        fs::write(own.join("mods").join("a.jar"), "jar").unwrap();
        assert!(crate::launcher::official::unmake(&home, &key, &home, "u0").is_err(), "never the launcher's own folder");
        // Its entry cannot be kept: the folder, gone into the backup already, comes back.
        fs::create_dir_all(changes::backup_dir(&home).join("u0")).unwrap();
        fs::write(changes::backup_dir(&home).join("u0").join(changes::INSTALL_STEP), "in the way").unwrap();
        assert!(crate::launcher::official::unmake(&home, &key, &own, "u0").is_err());
        assert_eq!(fs::read_to_string(own.join("mods").join("a.jar")).unwrap(), "jar", "told as failed, so nothing is gone");
        fs::remove_dir_all(changes::backup_dir(&home).join("u0")).unwrap();
        let gone = crate::launcher::official::unmake(&home, &key, &own, "u1").unwrap();
        changes::write_journal(&home, "u1", &gone.steps);
        assert!(!own.exists() && own_folders(&home).is_empty());
        assert!(changes::backup_dir(&home).join("u1").join("games").join("Сборка 26.3").join("mods").join("a.jar").is_file(), "nothing is deleted");
        assert!(installs(&crate::launcher::official::launcher_read(&home).unwrap()).iter().all(|i| i.key != key));

        changes::restore(&home, &changes::batches(&home)[0].path, "u2").unwrap();
        assert_eq!(fs::read_to_string(own.join("mods").join("a.jar")).unwrap(), "jar");
        assert_eq!(own_folders(&home).len(), 1, "back in the launcher with its folder");
        let _ = fs::remove_dir_all(&home);
    }

    /// «Вернуть» of a new installation takes out just it: another made after it, and what the launcher wrote meanwhile,
    /// stay. Undoing that undo puts just it back; so does undoing «Убрать установку». Its folder must be new: one with
    /// anything but Modivi's own folder in it is not written into.
    #[test]
    fn undo_touches_only_its_own_installation() {
        let profiles = json!({"main": {"type": "custom", "name": "fabric-loader-26.3", "lastVersionId": FABRIC, "lastUsed": "2026-11-12T10:00:00.000Z"}});
        let (home, _, _) = game("only-own", profiles);
        let make = |name: &str, stamp: &str| {
            let dir = home.join("games").join(name);
            let key = new_key(name);
            let p = Profile { install: key.clone(), launcher_dir: Some(home.clone()), ..crate::game::scan::version_profile(&home, FABRIC) };
            let done = new_install(&dir, &p, &key, name, FABRIC, None, stamp).unwrap();
            changes::write_journal(&dir, stamp, &done.steps);
            (dir, key)
        };
        let (a, ka) = make("Сборка A", "a1");
        let (b, kb) = make("Сборка B", "b1");
        // The launcher played the old one meanwhile, and wrote its list.
        let file = home.join("launcher_profiles.json");
        let mut j: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        j["profiles"]["main"]["lastUsed"] = "2026-11-30T10:00:00.000Z".into();
        fs::write(&file, j.to_string()).unwrap();

        let keys = || installs(&crate::launcher::official::launcher_read(&home).unwrap()).into_iter().map(|i| i.key).collect::<std::collections::BTreeSet<_>>();
        changes::restore(&a, &changes::backup_dir(&a).join("a1"), "a2").unwrap();
        assert_eq!(keys(), ["main".to_string(), kb.clone()].into_iter().collect(), "A is gone, B stays");
        let now = crate::launcher::official::launcher_read(&home).unwrap();
        assert_eq!(now["profiles"]["main"]["lastUsed"], "2026-11-30T10:00:00.000Z", "the launcher's own change stays");
        changes::write_journal_as(&a, "a2", changes::What::Undo, &[changes::Undo { dir: changes::INSTALL_STEP.into(), old: Some(ka.clone()), base: Some(home.clone()), ..Default::default() }]).unwrap();
        changes::restore(&a, &changes::backup_dir(&a).join("a2"), "a3").unwrap();
        assert!(keys().contains(&ka), "undoing the undo puts A back");

        // Taken away and put back: the very entry it had.
        let before = crate::launcher::official::launcher_read(&home).unwrap()["profiles"][&kb].clone();
        fs::create_dir_all(b.join("mods")).unwrap();
        let gone = crate::launcher::official::unmake(&home, &kb, &b, "u1").unwrap();
        changes::write_journal(&home, "u1", &gone.steps);
        assert!(!keys().contains(&kb) && keys().contains(&ka));
        changes::restore(&home, &changes::backup_dir(&home).join("u1"), "u2").unwrap();
        assert_eq!(crate::launcher::official::launcher_read(&home).unwrap()["profiles"][&kb], before);
        assert!(b.join("mods").is_dir());

        // A folder already used is not written into; one with only Modivi's own folder is.
        let used = home.join("games").join("Занято");
        fs::create_dir_all(used.join("saves")).unwrap();
        let p = Profile { install: "x".into(), launcher_dir: Some(home.clone()), ..crate::game::scan::version_profile(&home, FABRIC) };
        assert!(new_install(&used, &p, "x", "Занято", FABRIC, None, "t1").is_err());
        let fresh = home.join("games").join("Новая");
        fs::create_dir_all(fresh.join("modivi")).unwrap();
        assert!(new_install(&fresh, &p, "x", "Новая", FABRIC, None, "t2").is_ok());
        let _ = fs::remove_dir_all(&home);
    }

    /// Of installations played at the same moment, the first; names as the loaders' installers give them.
    #[test]
    fn choices_and_names() {
        let list = installs(&json!({"profiles": {
            "x": {"lastVersionId": "a", "lastUsed": "2026-01-01T00:00:00Z"},
            "y": {"lastVersionId": "b", "lastUsed": "2026-01-01T00:00:00Z"},
            "z": {"lastVersionId": "c"}
        }}));
        assert_eq!(chosen(&list).map(|i| i.key.as_str()), Some("x"));
        assert_eq!(install_name("fabric", "26.3"), "fabric-loader-26.3");
        assert_eq!(install_name("quilt", "1.21.1"), "quilt-loader-1.21.1");
        assert_eq!(install_name("neoforge", "1.21.1"), "NeoForge 1.21.1");
        // An installation added to an empty or broken list.
        let mut j = json!({});
        add_install(&mut j, Path::new("home"), "fabric-loader-26.3", FABRIC);
        assert_eq!(installs(&j).len(), 1);
    }

    /// With the launcher open its file is not touched: an open launcher writes its own list over it at «Играть», and
    /// the memory, the loader or the installation it starts would go back without a word. Closed, it is changed.
    #[test]
    fn nothing_changes_while_the_launcher_is_open() {
        let profiles = json!({"fabric-loader-26.3": {"name": "fabric-loader-26.3", "type": "custom", "lastVersionId": FABRIC, "lastUsed": "2026-11-12T10:00:00.000Z"}});
        let (root, p, _) = game("open", profiles);
        let file = root.join("launcher_profiles.json");
        let before = fs::read(&file).unwrap();
        OPEN.with(|o| o.set(Some(true)));
        let loader = Fix::Loader { version: "0.20.2".into(), mc: "26.3".into() };
        for fix in [Fix::Memory { version: FABRIC.into(), gb: 6 }, Fix::Pick { version: FABRIC.into() }, loader] {
            assert_eq!(crate::apply::apply(&fix, &root, &p, "o1", &Default::default()).err(), Some(t!("starter-pick-open")), "{fix:?}");
        }
        assert_eq!(fs::read(&file).unwrap(), before);
        assert!(!root.join("versions/fabric-loader-0.20.2-26.3").exists());
        OPEN.with(|o| o.set(Some(false)));
        let done = crate::apply::apply(&Fix::Memory { version: FABRIC.into(), gb: 6 }, &root, &p, "o2", &Default::default()).unwrap();
        assert_eq!(crate::launcher::official::memory(&root, &p), Some(6144));
        // Its undo too waits for the launcher to close: open, the launcher wrote its list over the one put back.
        crate::game::changes::write_journal(&root, "o2", &done.steps);
        let batch = crate::game::changes::backup_dir(&root).join("o2");
        OPEN.with(|o| o.set(Some(true)));
        assert_eq!(crate::game::changes::restore(&root, &batch, "o3").err(), Some(t!("starter-pick-open")));
        assert_eq!(crate::launcher::official::memory(&root, &p), Some(6144), "not undone while it is open");
        OPEN.with(|o| o.set(Some(false)));
        crate::game::changes::restore(&root, &batch, "o4").unwrap();
        assert_eq!(fs::read(&file).unwrap(), before, "undone once it is closed");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn last_available_game_beats_folder_order() {
        let (root, _, _) = game("last-available", json!({}));
        let neo = "neoforge-21.1";
        let dir = root.join("versions").join(neo);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{neo}.json")), r#"{"inheritsFrom":"26.3"}"#).unwrap();
        let choose = |profiles: Value| {
            fs::write(root.join("launcher_profiles.json"), json!({"profiles": profiles}).to_string()).unwrap();
            let (list, sel) = crate::game::scan::profiles(&root);
            list[sel].clone()
        };
        let date = "2026-11-12T10:00:00Z";
        let p = choose(json!({
            "a": {"lastVersionId":"missing", "lastUsed":"2026-12-01T10:00:00Z"},
            "b": {"lastVersionId":neo, "lastUsed":"2026-11-31T10:00:00Z"},
            "f": {"lastVersionId":FABRIC, "lastUsed":date}
        }));
        assert_eq!(p.id, FABRIC);
        assert!(!p.unconfirmed);
        let mods = root.join("mods");
        crate::testkit::zip(&mods.join("neo.jar"), &[("fabric.mod.json", r#"{"id":"lib","version":"1"}"#)]);
        crate::testkit::zip(&mods.join("fabric.jar"), &[("META-INF/neoforge.mods.toml", "[[mods]]\nmodId='lib'\nversion='2'")]);
        let issues = |p: &Profile| {
            let mut r = crate::game::scan::scan_local(&root, p);
            crate::game::scan::relations(&mut r);
            assert_eq!(r.copy_of, [None; 2]);
            crate::game::checks::check(&r, &Default::default()).0
        };
        let known = issues(&p);
        assert_eq!(known.len(), 1);
        assert!(matches!(&known[0].fix, Some((_, Fix::Backup(path))) if path.ends_with("fabric.jar")));
        for profiles in [
            json!({}),
            json!({"a":{"lastVersionId":neo}, "b":{"lastVersionId":FABRIC, "lastUsed":"bad"}}),
            json!({"a":{"lastVersionId":neo, "lastUsed":date}, "b":{"lastVersionId":FABRIC, "lastUsed":"2026-11-12T12:00:00+02:00"}}),
        ] {
            let mut p = choose(profiles);
            assert!(p.unconfirmed);
            let pending = issues(&p);
            assert_eq!(pending.len(), 1);
            assert!(pending[0].fix.is_none() && pending[0].text == t!("scan-choose-game"));
            p.unconfirmed = false;
            assert!(issues(&p)[0].fix.is_some());
        }
        let _ = fs::remove_dir_all(root);
    }

    /// The game played last is a moment, not the letters of its time: an installer writes the local time with its
    /// offset. 10:00 at UTC-5 is after 14:00 UTC, so the Fabric just put in is the one shown first, and its memory
    /// is the one of its installation played last.
    #[test]
    fn played_last_is_a_moment() {
        let profiles = json!({
            "plain": {"type": "custom", "lastVersionId": "26.3", "lastUsed": "2026-11-14T14:00:00.000Z"},
            "old": {"type": "custom", "lastVersionId": FABRIC, "lastUsed": "2026-11-14T14:30:00.000Z", "javaArgs": "-Xmx4G"},
            "new": {"type": "custom", "lastVersionId": FABRIC, "lastUsed": "2026-11-14T10:00:00.000-05:00", "javaArgs": "-Xmx8G"},
            "latest": {"type": "latest-release", "lastVersionId": "latest-release", "lastUsed": "2026-11-14T16:00:00.000Z"}
        });
        let (root, p, _) = game("moment", profiles);
        let (list, sel) = crate::game::scan::profiles(&root);
        assert_eq!(list[sel].id, FABRIC, "15:00 UTC, after the plain game at 14:00 (\"Latest release\" follows Mojang's list)");
        assert_eq!(crate::launcher::official::memory(&root, &p), Some(8192), "the installation played at 15:00 UTC, not the one at 14:30");
        let _ = fs::remove_dir_all(&root);
    }
}
