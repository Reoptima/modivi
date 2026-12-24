//! «Жду новую версию игры»: which mods the player waits for before moving to a newer Minecraft, and what of them is out.
//!
//! Kept in `prefs::home(root)/wait.json`, one wait per game folder: the version, the mods ticked (by their Modrinth
//! projects, so an updated mod is still the same one) and the last answer. Modrinth and the loader's site are asked once
//! a day, only while the player waits and Modivi is open (`due`). The window is `screens/wait.rs`.

use super::checks::{self, Move, Ready};
use super::model::{Item, Kind, Local, Profile, Remote, Report, is_library};
use super::prefs;
use super::scan::read_json;
use super::version::cmp_ver;
use crate::net;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

const DAY: u64 = 86400;
/// After a try that never got out of this computer (no connection), the next one: nobody was asked.
const HOUR: u64 = 3600;
/// A mod that has not changed for this many days may well not come out at all: it is not ticked at first.
const STALE: i64 = 365;

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wait {
    pub mc: String,        // the version waited for; empty: the next one, not out yet
    pub loader: String,    // the game's loader: the same folder may be played with another one
    pub mods: Vec<String>, // the mods the player does not move without: their projects on Modrinth
    /// Mods that were not out for this very version when the game was made beside the old one (`Absent`): waited for to
    /// be put in, not for a move.
    pub absent: Vec<Absent>,
    pub answer: Option<Answer>,
    pub tried: u64,     // when it was last asked, answered or not
    pub failed: String, // who did not answer then ("Modrinth"); empty: it was answered
}

/// A mod the game does not have, waited for: the file it had in the old game tells Modrinth which one it is.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Absent {
    pub project: String,
    pub name: String,
    pub sha1: String,
}

/// What Modrinth and the loader's site said last.
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    pub at: u64,
    pub mc: String,          // the version it is about; empty: none newer than the game's is out
    pub newest: String,      // the newest full release now
    pub loader: bool,        // the loader is out for it
    pub out: BTreeMap<String, Vec<String>>, // the projects with a version for it, each with the projects that one needs
    /// What the new files say themselves. They are read once the pages have all of them out: only then is it known.
    pub files: Option<Files>,
}

/// The new files, read (`super::moving`).
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Files {
    pub of: BTreeMap<String, String>, // the mods they were read for, by SHA-1, with the version that would come; none: it stays
    pub lacks: BTreeMap<String, Held>, // the projects that will not run there all the same, with what each lacks
    pub ids: Vec<String>, // the ids of what is lacking and not out: once one is, the files are read again
}

/// Why there is no answer: who was asked, and the error.
pub type Silent = (String, String);

fn path(root: &Path) -> PathBuf {
    prefs::home(root).join("wait.json")
}

/// The wait of the game in `root`.
pub fn load(root: &Path) -> Option<Wait> {
    read_json(&path(root))
}

/// Keeps it; None: the player waits no more.
pub fn save(root: &Path, w: Option<&Wait>) -> std::io::Result<()> {
    let path = path(root);
    match w {
        Some(w) => {
            std::fs::create_dir_all(prefs::home(root))?;
            prefs::write_whole(&path, &serde_json::to_vec_pretty(w)?)
        }
        None if path.exists() => std::fs::remove_file(path),
        None => Ok(()),
    }
}

impl Wait {
    /// Whether this is about game `p`: the same folder may hold another version, with another loader.
    pub fn of(&self, p: &Profile) -> bool {
        self.loader == p.loader && !p.unconfirmed && !p.mc.is_empty()
    }

    /// The game has moved there (or further) already: there is nothing to wait for. Mods to be put in are waited for
    /// while the game is of their version, and until all are in.
    pub fn over(&self, r: &Report) -> bool {
        let p = &r.profile;
        if !self.absent.is_empty() {
            return self.of(p) && (p.mc != self.mc || absent_state(r, self).all == 0);
        }
        !self.mc.is_empty() && self.of(p) && cmp_ver(&p.mc, &self.mc).is_ge()
    }

    /// Whether it is time to ask again.
    pub fn due(&self, now: u64) -> bool {
        let every = if self.failed == OFFLINE { HOUR } else { DAY };
        // A clock set back must not stop it for good.
        self.tried > now || now - self.tried >= every
    }

    /// The answer, when it is about the version waited for.
    pub fn said(&self) -> Option<&Answer> {
        self.answer.as_ref().filter(|a| a.mc == self.mc)
    }

    /// A newer release than the one waited for: mods may come out for it alone.
    pub fn newer(&self) -> Option<&str> {
        let a = self.answer.as_ref()?;
        (!self.mc.is_empty() && !a.newest.is_empty() && cmp_ver(&a.newest, &self.mc).is_gt()).then_some(a.newest.as_str())
    }

    /// Takes the answer in. The next version waited for has come out: the mods of `r` are ticked for it as they would
    /// be in the window.
    pub fn answered(&mut self, got: Result<Answer, Silent>, r: Option<&Report>, now: u64) {
        self.tried = now;
        match got {
            Ok(a) => {
                self.failed.clear();
                if self.mc.is_empty() && !a.mc.is_empty() {
                    self.mc = a.mc.clone();
                    self.mods = r.map(|r| list(r, &a, today(now)).into_iter().filter(|c| c.on).map(|c| c.project).collect()).unwrap_or_default();
                }
                if a.mc == self.mc {
                    self.answer = Some(a);
                }
            }
            Err((site, e)) => self.failed = if matches!(net::silence(&e), net::Silence::Net) { OFFLINE.into() } else { site },
        }
    }
}

/// `Wait::failed` when nothing could be asked: there was no connection.
const OFFLINE: &str = "none";

impl Answer {
    /// From what the page «Новая версия игры» found: the files' newest versions for `mc`.
    pub fn new(mc: &str, newest: &str, found: &HashMap<String, Remote>, loader: bool, now: u64) -> Answer {
        let out = found.values().map(|v| (v.project.clone(), v.required.clone())).collect();
        Answer { at: now, mc: mc.into(), newest: newest.into(), loader, out, files: None }
    }

    /// With what the files say, by the plan `m` made from them.
    pub(crate) fn with_files(mut self, r: &Report, found: &HashMap<String, Remote>, m: &Move) -> Answer {
        let project = |i: usize| r.items[i].current.as_ref().map(|c| c.project.clone());
        let held = m.held.iter().filter_map(|&(i, k)| Some((project(i)?, (r.items[k].name().to_string(), What::of(is_library(&r.items[k]))))));
        let lacks = m.lacks.iter().filter_map(|l| Some((project(l.item)?, (l.name.clone(), if l.clash.is_some() { What::Clash } else { What::of(l.library) }))));
        self.files = Some(Files { of: read_for(r, found), lacks: held.chain(lacks).collect(), ids: m.lacks.iter().filter(|l| l.clash.is_none()).map(|l| l.id.clone()).collect() });
        self
    }

    /// How ready each file is, and the mod one waits for with it: by the files, else by the pages (`checks::held`).
    fn ready(&self, r: &Report) -> (Vec<Ready>, Vec<Option<Held>>) {
        let needs = |it: &Item| it.current.as_ref().and_then(|c| self.out.get(&c.project));
        let ready: Vec<Ready> = r.items.iter().map(|it| checks::ready_if(it, &self.mc, needs(it).is_some())).collect();
        if let Some(f) = &self.files {
            return (ready, r.items.iter().map(|it| f.lacks.get(&it.current.as_ref()?.project).cloned()).collect());
        }
        let held = checks::held(r, &self.mc, &ready, |it| needs(it).map(|l| &l[..]));
        (ready, held.into_iter().map(|i| i.map(|i| (r.items[i].name().to_string(), What::of(is_library(&r.items[i]))))).collect())
    }
}

/// `Files::of` for the game as it is.
fn read_for(r: &Report, found: &HashMap<String, Remote>) -> BTreeMap<String, String> {
    counted(r).map(|i| &r.items[i].local.sha1).map(|sha| (sha.clone(), found.get(sha).map(|v| v.version_id.clone()).unwrap_or_default())).collect()
}

/// Asks about the version waited for (`w`), and once the pages have all of it out, reads the files. Those read already
/// are not read again: of what they lacked, Modrinth is asked whether it is out by now. Off the window's thread.
pub fn ask_for(r: &Report, w: &Wait) -> Result<Answer, Silent> {
    let (mut a, found) = ask(&files(r, Some(w)), &r.profile, &w.mc)?;
    let ready = |a: &Answer| {
        let ready = a.ready(r).0;
        counted(r).filter(|&i| r.items[i].current.as_ref().is_some_and(|c| w.mods.contains(&c.project))).all(|i| matches!(ready[i], Ready::Out | Ready::Likely))
    };
    if !w.absent.is_empty() || w.mc.is_empty() || !a.loader || !ready(&a) {
        return Ok(a);
    }
    let of = read_for(r, &found);
    let mut p = Profile { mc: a.mc.clone(), ..r.profile.clone() };
    if let Some(f) = w.said().and_then(|a| a.files.as_ref()).filter(|f| f.of == of) {
        let lack = |id: &String| super::together::Lack { id: id.clone(), projects: Vec::new(), rules: Vec::new() };
        let out = !f.ids.is_empty() && net::modrinth::lacking(f.ids.iter().map(lack).collect(), &p, &r.channel).iter().any(|x| !x.options.is_empty());
        if !out {
            a.files = Some(f.clone());
            return Ok(a);
        }
    }
    // Mods ask for a version of the loader too: the one a move would put in.
    if let Ok(Some(v)) = net::loaders::installer_version(&p.loader, &p.mc) {
        p.loader_ver = v;
    }
    let m = super::moving::plan(r, &p.mc, &p.loader_ver, &found);
    match m.failed {
        // Not said to be ready until it is known: asked again as after any silence.
        Some(e) => Err(("Modrinth".into(), e)),
        None => Ok(a.with_files(r, &found, &m)),
    }
}

/// Asks about version `mc` of game `p` (empty: the next one, if any is out). Off the window's thread.
fn ask(items: &[Item], p: &Profile, mc: &str) -> Result<(Answer, HashMap<String, Remote>), Silent> {
    let games = || net::loaders::game_versions(&p.mc).map_err(|e| ("Fabric".to_string(), e));
    let newest = |list: Vec<(String, bool)>| list.into_iter().find(|(_, release)| *release).map(|(v, _)| v).unwrap_or_default();
    let about = |mc: &str| -> Result<(HashMap<String, Remote>, bool), Silent> {
        std::thread::scope(|s| {
            let loader = s.spawn(|| net::loaders::loader_out(&p.loader, mc).map_err(|e| (super::model::loader_name(&p.loader).to_string(), e)));
            let found = net::modrinth::readiness(items, p, mc).map_err(|e| ("Modrinth".to_string(), e));
            let loader = loader.join().unwrap_or_else(|_| Err((String::new(), t!("net-failed"))));
            Ok((found?, loader?))
        })
    };
    let now = crate::time::now();
    if mc.is_empty() {
        let mc = newest(games()?);
        if mc.is_empty() {
            return Ok(Default::default()).map(|(a, found)| (Answer { at: now, ..a }, found));
        }
        let (found, loader) = about(&mc)?;
        return Ok((Answer::new(&mc, &mc, &found, loader, now), found));
    }
    let (about, list) = std::thread::scope(|s| {
        let list = s.spawn(games);
        (about(mc), list.join().unwrap_or_else(|_| Err((String::new(), t!("net-failed")))))
    });
    let ((found, loader), list) = (about?, list?);
    Ok((Answer::new(mc, &newest(list), &found, loader, now), found))
}

/// The files to ask about: the mods that count, or the ones the game does not have yet.
pub fn files(r: &Report, w: Option<&Wait>) -> Vec<Item> {
    match w {
        Some(w) if !w.absent.is_empty() => w.absent.iter().map(|a| Item { local: Local { sha1: a.sha1.clone(), ..Default::default() }, ..Default::default() }).collect(),
        _ => counted(r).map(|i| r.items[i].clone()).collect(),
    }
}

/// The mods that count: switched on, for this loader, and not a spare copy.
fn counted(r: &Report) -> impl Iterator<Item = usize> {
    (0..r.items.len()).filter(|&i| {
        let it = &r.items[i];
        it.kind == Kind::Mod && it.enabled && !it.local.busy && r.profile.accepts(it) && r.copy_of.get(i).copied().flatten().is_none()
    })
}

/// How things stand.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct State {
    pub all: usize,
    pub ready: usize,
    pub came: Vec<String>,                   // ticked, and out by now
    pub waits: Vec<(String, Option<Held>)>,  // ticked, not yet; held: out itself, but not what it needs
    pub off: Vec<String>,                    // not ticked and not out: a move switches them off
}

/// The mod another one waits for: its name, and whether it is a library.
pub type Held = (String, What);

/// What it lacks.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum What {
    Library,
    Mod,
    Clash, // nothing: the two do not get on there yet
}

impl What {
    fn of(library: bool) -> What {
        if library { What::Library } else { What::Mod }
    }
}

impl State {
    /// Everything the player waits for is out, the loader too; or some mod to be put in.
    pub fn go(&self, w: &Wait) -> bool {
        if !w.absent.is_empty() {
            return !self.came.is_empty();
        }
        self.waits.is_empty() && w.said().is_some_and(|a| a.loader && !a.mc.is_empty() && a.files.is_some())
    }
}

/// How the wait `w` of game `r` stands, by the last answer. Before the first one every ticked mod is waited for.
pub fn state(r: &Report, w: &Wait) -> State {
    if !w.absent.is_empty() {
        return absent_state(r, w);
    }
    let mut s = State::default();
    let none = Answer { mc: w.mc.clone(), ..Default::default() };
    let (ready, held) = w.said().unwrap_or(&none).ready(r);
    for i in counted(r) {
        let it = &r.items[i];
        let (ok, ticked) = (matches!(ready[i], Ready::Out | Ready::Likely) && held[i].is_none(), it.current.as_ref().is_some_and(|c| w.mods.contains(&c.project)));
        s.all += 1;
        s.ready += usize::from(ok);
        let name = || it.name().to_string();
        match (ok, ticked) {
            (true, true) => s.came.push(name()),
            (false, true) => s.waits.push((name(), held[i].clone())),
            (false, false) if ready[i] != Ready::Unknown && !is_library(it) => s.off.push(name()),
            _ => {}
        }
    }
    s
}

/// The mods waited for to be put in: the ones put in by now, or thrown out of the wait, count no more.
fn absent_state(r: &Report, w: &Wait) -> State {
    let mut s = State::default();
    for (a, out) in absent_now(r, w) {
        s.all += 1;
        match out {
            Ok(()) => {
                s.ready += 1;
                s.came.push(a.name.clone());
            }
            Err(lib) => s.waits.push((a.name.clone(), lib)),
        }
    }
    s
}

/// The mods waited for that the game still lacks, each with whether it is out: with what it needs of the ones absent
/// with it (else the one it waits for).
fn absent_now<'a>(r: &'a Report, w: &'a Wait) -> impl Iterator<Item = (&'a Absent, Result<(), Option<Held>>)> {
    let there = |p: &str| counted(r).any(|i| r.items[i].current.as_ref().is_some_and(|c| c.project == p));
    let out = |p: &str| w.said().and_then(|a| a.out.get(p));
    w.absent.iter().filter(move |a| w.mods.contains(&a.project) && !there(&a.project)).map(move |a| {
        let Some(needs) = out(&a.project) else { return (a, Err(None)) };
        let lacks = w.absent.iter().find(|x| needs.contains(&x.project) && out(&x.project).is_none() && !there(&x.project));
        (a, lacks.map_or(Ok(()), |x| Err(Some((x.name.clone(), What::of(!w.mods.contains(&x.project)))))))
    })
}

/// The projects of the ones that can be put in.
pub fn to_put(r: &Report, w: &Wait) -> Vec<String> {
    absent_now(r, w).filter(|(_, out)| out.is_ok()).map(|(a, _)| a.project.clone()).collect()
}

/// The wait of a game made beside `r` for the version of `a`, without the mods `gone`: the ones that would be ticked to
/// be waited for (`list`). None: there is none of them.
pub fn absent(r: &Report, a: &Answer, gone: &[usize], now: u64) -> Option<Wait> {
    let mods: Vec<String> = list(r, a, today(now)).into_iter().filter(|c| c.on && gone.contains(&c.item)).map(|c| c.project).collect();
    let of = |&i: &usize| {
        let it = &r.items[i];
        Some(Absent { project: it.current.as_ref()?.project.clone(), name: it.name().into(), sha1: it.local.sha1.clone() })
    };
    let wait = Wait { mc: a.mc.clone(), loader: r.profile.loader.clone(), mods, absent: gone.iter().filter_map(of).collect(), answer: Some(a.clone()), tried: now, ..Default::default() };
    (!wait.mods.is_empty()).then_some(wait)
}

/// A mod in the window where the ones to wait for are ticked.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub project: String,
    pub item: usize,
    pub held: Option<Held>,
    pub stale: bool, // not changed for a year
    pub on: bool,
}

/// The days since 1970.
pub fn today(now: u64) -> i64 {
    (now / DAY) as i64
}

/// The mods not ready for the version of `a`, the ones to tick at first ticked: not libraries (they come with the mods
/// that need them), not the ones Modrinth does not know.
pub fn list(r: &Report, a: &Answer, today: i64) -> Vec<Choice> {
    let (ready, held) = a.ready(r);
    let mut out: Vec<Choice> = counted(r)
        .filter(|&i| !is_library(&r.items[i]) && (ready[i] == Ready::NotYet || held[i].is_some()))
        .filter_map(|i| {
            let it = &r.items[i];
            let project = it.current.as_ref()?.project.clone();
            let days = it.project.as_ref().and_then(|p| Some(today - crate::time::day_of(&p.updated)?));
            // One that is out itself is alive, whatever its page says.
            let stale = ready[i] == Ready::NotYet && days.is_some_and(|d| d >= STALE);
            Some(Choice { project, item: i, held: held[i].clone(), stale, on: !stale })
        })
        .collect();
    out.sort_by_key(|c| c.stale);
    out
}

/// The mods nothing can be found out about: not from Modrinth, and not known to run there.
pub fn unknown<'a>(r: &'a Report, a: &Answer) -> Vec<&'a str> {
    let (ready, _) = a.ready(r);
    counted(r).filter(|&i| ready[i] == Ready::Unknown).map(|i| r.items[i].name()).collect()
}

/// How many mods are ready, of how many.
pub fn count(r: &Report, a: &Answer) -> (usize, usize) {
    let (ready, held) = a.ready(r);
    let all: Vec<usize> = counted(r).collect();
    (all.iter().filter(|&&i| matches!(ready[i], Ready::Out | Ready::Likely) && held[i].is_none()).count(), all.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Project;
    use crate::testkit;

    /// A mod Modrinth knows as project `id`, for 26.3 alone.
    fn known(id: &str, deps: &[(&str, &str)], updated: &str) -> Item {
        let mut deps = deps.to_vec();
        deps.push(("minecraft", "~26.3"));
        let mut it = testkit::fabric_mod(&format!("{id}.jar"), id, "1.0", &deps, &[]);
        it.local.sha1 = format!("sha-{id}");
        it.current = Some(Remote { project: id.into(), ..Default::default() });
        it.project = Some(Project { title: id.into(), updated: updated.into(), ..Default::default() });
        it
    }

    fn game() -> Report {
        let mut lib = known("lib", &[], "2026-12-01T00:00:00Z");
        lib.local.library = true;
        let mut foreign = testkit::fabric_mod("own.jar", "own", "1.0", &[], &[]);
        foreign.local.sha1 = "sha-own".into();
        let mut r = Report {
            profile: testkit::fabric_game(),
            items: vec![known("caves", &[], "2026-12-01T00:00:00Z"), known("shelf", &[("lib", "*")], "2026-12-01T00:00:00Z"), known("mill", &[], "2025-01-01T00:00:00Z"), lib, foreign],
            ..Default::default()
        };
        crate::game::scan::relations(&mut r);
        r
    }

    fn said(mc: &str, out: &[(&str, &[&str])]) -> Answer {
        let out = out.iter().map(|(p, needs)| (p.to_string(), needs.iter().map(|n| n.to_string()).collect())).collect();
        Answer { at: 100, mc: mc.into(), newest: mc.into(), loader: true, out, files: None }
    }

    const NOW: u64 = 1_798_000_000; // the end of 2026

    fn waits(r: &Report, a: &Answer) -> Wait {
        let mods = list(r, a, today(NOW)).into_iter().filter(|c| c.on).map(|c| c.project).collect();
        Wait { mc: a.mc.clone(), loader: "fabric".into(), mods, answer: Some(a.clone()), tried: NOW, ..Default::default() }
    }

    fn names(s: &State) -> Vec<&str> {
        s.waits.iter().map(|(n, _)| n.as_str()).collect()
    }

    /// Ticked at first: what is not ready, but for libraries, mods not from Modrinth and ones asleep for a year.
    #[test]
    fn what_is_ticked_at_first() {
        let (r, a) = (game(), said("26.4", &[]));
        let l = list(&r, &a, today(NOW));
        assert_eq!(l.iter().map(|c| (c.project.as_str(), c.on)).collect::<Vec<_>>(), [("caves", true), ("shelf", true), ("mill", false)]);
        assert_eq!((unknown(&r, &a), count(&r, &a)), (vec!["own"], (0, 5)));
    }

    /// A mod is ready when what it needs is too; unless its new version needs that no more.
    #[test]
    fn a_mod_waits_for_its_library() {
        let r = game();
        let w = waits(&r, &said("26.4", &[("caves", &[]), ("shelf", &["lib"])]));
        let s = state(&r, &w);
        assert_eq!((s.waits.clone(), s.ready, s.all), (vec![("shelf".to_string(), Some(("lib".to_string(), What::Library)))], 1, 5));
        assert!(!s.go(&w));
        let read = |a: Answer, lacks: &[(&str, Held)]| Answer { files: Some(Files { lacks: lacks.iter().map(|(p, h)| (p.to_string(), h.clone())).collect(), ..Default::default() }), ..a };
        let free = said("26.4", &[("caves", &[]), ("shelf", &["another"])]);
        let page = Wait { answer: Some(free.clone()), ..w.clone() };
        assert!(state(&r, &page).waits.is_empty() && !state(&r, &page).go(&page), "the pages alone say nothing for sure");
        let free = Wait { answer: Some(read(free, &[])), ..w.clone() };
        assert!(state(&r, &free).go(&free));
        // The page asks for the library, the file does not; and the other way round.
        let lies = Wait { answer: Some(read(said("26.4", &[("caves", &[]), ("shelf", &["lib"])]), &[])), ..w.clone() };
        assert!(state(&r, &lies).go(&lies));
        let lacks = Wait { answer: Some(read(said("26.4", &[("caves", &[]), ("shelf", &[])]), &[("shelf", ("WunderLib".into(), What::Library))])), ..w.clone() };
        assert_eq!(state(&r, &lacks).waits, [("shelf".to_string(), Some(("WunderLib".to_string(), What::Library)))]);
        let whole = Wait { answer: Some(read(said("26.4", &[("caves", &[]), ("shelf", &["lib"]), ("lib", &[])]), &[])), ..w };
        let s = state(&r, &whole);
        assert!(s.go(&whole) && s.ready == 3 && s.off == ["mill"], "{s:?}");
    }

    /// No loader, no move, though every mod is out.
    #[test]
    fn nothing_starts_without_the_loader() {
        let r = game();
        let mut w = waits(&r, &said("26.4", &[]));
        w.answer = Some(Answer { loader: false, ..said("26.4", &[("caves", &[]), ("shelf", &[]), ("lib", &[])]) });
        let s = state(&r, &w);
        assert!(s.waits.is_empty() && !s.go(&w));
    }

    /// A mod taken out or switched off is waited for no more; an updated one is the same mod; a new one counts, but is
    /// not waited for.
    #[test]
    fn mods_come_and_go() {
        let mut r = game();
        let w = waits(&r, &said("26.4", &[]));
        assert_eq!(names(&state(&r, &w)), ["caves", "shelf"]);
        r.items[0].enabled = false;
        (r.items[1].local.sha1, r.items[1].path) = ("sha-new".into(), "shelf-2.jar".into());
        r.items.push(known("fresh", &[], ""));
        crate::game::scan::relations(&mut r);
        let s = state(&r, &w);
        assert_eq!((names(&s), s.all), (vec!["shelf"], 5));
        assert!(s.off.contains(&"fresh".to_string()));
    }

    /// The next version, not out yet: once it is, its mods are ticked as in the window. A newer one than the one waited
    /// for is only offered.
    #[test]
    fn the_next_version_comes_out() {
        let r = game();
        let mut w = Wait { loader: "fabric".into(), ..Default::default() };
        w.answered(Ok(Answer { at: NOW, ..Default::default() }), Some(&r), NOW);
        assert!(w.mc.is_empty() && w.said().is_some_and(|a| a.at == NOW) && !state(&r, &w).go(&w));
        w.answered(Ok(said("26.4", &[("caves", &[])])), Some(&r), NOW);
        assert_eq!((w.mc.as_str(), w.mods.as_slice(), w.newer()), ("26.4", &["shelf".to_string()][..], None));
        w.answered(Ok(Answer { newest: "26.4.1".into(), ..said("26.4", &[]) }), Some(&r), NOW);
        assert_eq!((w.mc.as_str(), w.newer()), ("26.4", Some("26.4.1")));
    }

    /// Once a day; an hour later when nobody could be asked. Without an answer the last one stays.
    #[test]
    fn asked_once_a_day() {
        let r = game();
        let mut w = waits(&r, &said("26.4", &[]));
        assert!(!w.due(NOW + 3600) && w.due(NOW + DAY) && w.due(NOW - 10), "a clock set back");
        w.answered(Err(("Modrinth".into(), "http status: 503".into())), Some(&r), NOW);
        assert!(w.failed == "Modrinth" && w.answer.is_some() && !w.due(NOW + 2 * HOUR));
        w.answered(Err(("Modrinth".into(), "io: failed to lookup address information".into())), Some(&r), NOW);
        assert!(w.due(NOW + 2 * HOUR), "{}", w.failed);
        w.answered(Ok(said("26.4", &[])), Some(&r), NOW);
        assert!(w.failed.is_empty() && !w.due(NOW + 2 * HOUR));
    }

    #[test]
    fn it_ends_with_the_move_and_is_of_one_loader() {
        let p = testkit::fabric_game();
        let w = Wait { mc: "26.4".into(), loader: "fabric".into(), ..Default::default() };
        let at = |mc: &str, loader: &str| Profile { mc: mc.into(), loader: loader.into(), ..p.clone() };
        let over = |w: &Wait, p: Profile| w.over(&Report { profile: p, ..Default::default() });
        assert!(w.of(&p) && !over(&w, p.clone()) && over(&w, at("26.4", "fabric")) && over(&w, at("26.4.1", "fabric")));
        assert!(!w.of(&at("26.4", "")) && !over(&w, at("26.4", "")), "the plain 26.4 in the same folder");
        // Mods to be put in: until none is left, or the game moves on.
        let mut beside = Wait { mods: vec!["x".into()], absent: vec![Absent { project: "x".into(), ..Default::default() }], ..w };
        assert!(!over(&beside, at("26.4", "fabric")) && over(&beside, at("26.5", "fabric")));
        beside.mods.clear();
        assert!(over(&beside, at("26.4", "fabric")));
    }

    /// Mods a game made beside the old one does not have yet: out, they can be put in; there, they are done.
    #[test]
    fn mods_to_put_in() {
        let mut r = game();
        r.items.retain(|it| it.local.id != "caves");
        r.copy_of.clear();
        let absent = |p: &str| Absent { project: p.into(), name: p.into(), sha1: format!("sha-{p}") };
        let mut w = Wait { mc: "26.3".into(), loader: "fabric".into(), mods: vec!["caves".into(), "post".into(), "shelf".into()], absent: ["caves", "post", "shelf", "old"].map(absent).to_vec(), ..Default::default() };
        assert_eq!(names(&state(&r, &w)), ["caves", "post"], "shelf is there, old was not ticked");
        w.answer = Some(said("26.3", &[("caves", &[]), ("old", &[])]));
        let s = state(&r, &w);
        assert_eq!((s.came, names(&state(&r, &w))), (vec!["caves".to_string()], vec!["post"]));
        assert_eq!(files(&r, Some(&w)).len(), 4);
        // Out itself, but not the library that stayed behind with it.
        w.answer = Some(said("26.3", &[("caves", &["old"]), ("post", &["elsewhere"])]));
        assert_eq!(state(&r, &w).waits, [("caves".to_string(), Some(("old".to_string(), What::Library)))]);
        assert_eq!(to_put(&r, &w), ["post"]);
    }

    /// What a game made beside this one waits for: what would be ticked, with the libraries it needs.
    #[test]
    fn a_game_beside_waits() {
        let r = game();
        let a = said("26.4", &[("shelf", &["lib"])]);
        let gone: Vec<usize> = (0..r.items.len()).filter(|&i| r.items[i].local.id != "own").collect();
        let w = absent(&r, &a, &gone, NOW).unwrap();
        assert_eq!((w.mc.as_str(), w.mods.as_slice(), w.absent.len()), ("26.4", &["caves".to_string(), "shelf".to_string()][..], 4), "mill has not changed for a year");
        assert!(absent(&r, &a, &[], NOW).is_none());
    }

    #[test]
    fn kept_on_the_disk() {
        let root = testkit::temp("wait");
        assert!(load(&root).is_none());
        let w = waits(&game(), &said("26.4", &[("caves", &["lib"])]));
        save(&root, Some(&w)).unwrap();
        assert_eq!(load(&root), Some(w));
        save(&root, None).unwrap();
        assert!(load(&root).is_none() && save(&root, None).is_ok());
        let _ = std::fs::remove_dir_all(root);
    }
}
