//! What an AI app means to do to the game, worked out before anything is touched: which of it goes in, what comes along
//! and what is in the way, by the window's own checks (`game::install`, `game::together`), and the steps it takes
//! (`Fix`). `check_plan` only tells it; `make_plan` keeps the steps for `apply_plan` (`deeds`).

use super::clean;
use super::tools::{Args, MOST, by_id, fill, on, short, version};
use crate::apply::Fix;
use crate::game::changes::Said;
use crate::game::config::{self, Val, Words};
use crate::game::install::{self, Order, Plan};
use crate::game::last_good::{Now, Then};
use crate::game::model::{Cause, Item, Kind, Level, Remote, Report, loader_title};
use crate::game::together::{self, Ask, Doubt, Lack, Read, Study, Up, Why};
use crate::game::version::cmp_ver;
use crate::game::{ahead, amend, care, enable, keys, linked, options, scan};
use crate::net::modrinth::{self, Peeked};
use crate::net::{loaders, peeks::{Peeks, Purse}};
use crate::ui::term::plain;
use crate::world::{copies, mods as things};
use serde_json::{Value, json};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// A plan looked into.
#[derive(Default)]
pub(super) struct Worked {
    pub told: Value,
    pub steps: Vec<(Fix, Vec<Said>)>, // what it takes, with its line in «Что менял Modivi»
    pub wait: Vec<String>,            // why the player is asked even where the AI app may act by itself
    pub bad: bool,                    // the game would have a new problem that stops it
    pub warn: Vec<String>,            // problems it starts with all the same
    pub helps: Vec<String>,           // what of it is only for the sake of others (`stage::helping`)
    pub unsure: bool,                 // not all of the new files could be looked into
    /// The mods switched off or taken back to an earlier version, with the worlds that have things of them.
    pub removal: Vec<(PathBuf, Vec<String>)>,
    /// These worlds and the one named: the folder, the name, and how big the copy is that is made first (None: no copy).
    pub worlds: Vec<(String, String, Option<u64>)>,
}

/// Less known or newer than this, and a mod new to the game waits for the player's own yes: an AI app may have been
/// talked into it by someone else's words. Of the mods popular packs are made of 0.3% are under one of the two limits.
const KNOWN: u64 = 10_000;
const DAYS: i64 = 30;

/// What there is to say beside the lists.
#[derive(Default)]
struct Notes {
    all: Vec<String>,
    bad: bool, // one of them: something asked for is not in the plan
}

impl Notes {
    fn say(&mut self, note: String) {
        if !self.all.contains(&note) {
            self.all.push(note);
        }
    }

    fn lacks(&mut self, note: String) {
        self.say(note);
        self.bad = true;
    }
}

/// `act`: the plan is to be carried out, so where the newest version does not go in, one that does is taken; else it is
/// told what the newest would take.
pub(super) fn work_out(root: &Path, r: &Report, a: &Args, peeks: &Peeks, act: bool) -> Result<Worked, String> {
    let r = &*on(r, &a.channel)?;
    let mut out = json!({"game": r.profile.label(), "channel": r.channel, "changed": if act { "nothing yet" } else { "nothing: this is only a check" }});
    let (mut notes, mut done) = (Notes::default(), Worked::default());
    let far = a.back || a.loader || !(a.add.is_empty() && a.update.is_empty());
    if let Some(e) = r.online.as_deref().filter(|e| far && !e.is_empty()) {
        return Err(format!("Modrinth does not answer, so a plan cannot be checked now: {}", clean::foreign(e, 120)));
    }
    // One plan does not read half of Modrinth: no more than the window reads by itself.
    let purse = Purse::new(ahead::MOST);
    let lost: RefCell<Vec<(Remote, String)>> = RefCell::default(); // versions that could not be read
    let read = |list: Vec<(PathBuf, Remote)>| {
        let got = peeks.read_for(list.clone(), r, Some(&purse));
        for (p, e) in &got.1 {
            let mut lost = lost.borrow_mut();
            let v = list.iter().find(|(q, _)| q == p).filter(|(_, v)| !lost.iter().any(|(x, _)| x.version_id == v.version_id));
            lost.extend(v.map(|(_, v)| (v.clone(), e.clone())));
        }
        got
    };
    let back = if a.back { Some(as_then(root, r, a, read, &mut notes)?) } else { None };
    let a = back.as_ref().map_or(a, |b| &b.args);
    if far || !(a.off.is_empty() && a.on.is_empty()) {
        mods(r, a, read, act, &mut out, &mut notes, &mut done)?;
    }
    // Of those in the lists it is said there.
    let told = |v: &Remote| ["fits", "does_not_fit"].iter().filter_map(|k| out[k].as_array()).flatten().any(|x| x["version_id"] == v.version_id.as_str());
    let unread = lost.take().into_iter().filter(|(v, _)| !purse.out() && !told(v)).take(6).map(|(v, e)| {
        let name = r.items.iter().find(|it| it.current.as_ref().is_some_and(|c| c.project == v.project)).map_or(v.file.as_str(), Item::name);
        format!("{} {} ({})", clean::foreign(name, 60), version(&v), clean::foreign(&e, 80))
    });
    let unread: Vec<String> = unread.collect();
    if !unread.is_empty() {
        notes.say(format!("These versions could not be read now, so they were passed over; whether they would fit is not known: {}.", unread.join(", ")));
    }
    if purse.out() {
        notes.lacks(format!("Not all was looked at: the files to read came to more than the {} MB one plan reads. Fewer mods in a plan can be looked at more closely.", ahead::MOST / 1_000_000));
    }
    if let Some(b) = &back {
        let stay: Vec<Value> = b.differs.iter().filter(|(_, of)| of.is_none() || !done.steps.iter().any(|(f, _)| touches(f) == *of)).map(|(line, _)| line.as_str().into()).collect();
        out["as_in_the_game_of"] = b.when.as_str().into();
        if stay.is_empty() { out["stays_different"] = "nothing: the same mods in the same versions".into(); } else { fill(&mut out, "stays_different", stay, MOST) }
        notes.say("Only the mods and their versions are compared with that game, not settings, packs and worlds. Tell the player of everything that stays different.".into());
    }
    let mut also: Vec<Value> = Vec::new();
    settings(root, r, a, &mut notes, &mut also, &mut done)?;
    worlds(root, r, a, act, &mut out, &mut notes, &mut done);
    let why = a.why.as_deref().map(|w| clean::foreign(w, 200)).unwrap_or_default();
    for said in done.steps.iter_mut().flat_map(|(_, said)| said) {
        said.why = why.clone();
    }
    if !also.is_empty() { out["also"] = also.into(); }
    if !notes.all.is_empty() { out["notes"] = notes.all.into(); }
    if !done.wait.is_empty() { out["the_player_has_to_agree"] = done.wait.clone().into(); }
    let some_out = notes.bad || out["does_not_fit"].as_array().is_some_and(|l| !l.is_empty());
    let doubt = out["fits"].as_array().is_some_and(|l| l.iter().any(|v| v.get("doubt").is_some()));
    out["verdict"] = match (done.bad, some_out, doubt) {
        (true, ..) => "Not as it is: the game would have a new problem, see problems.",
        (_, true, _) if act => "Not all of it: see does_not_fit and notes. The plan is made of the rest.",
        (_, true, _) => "Not as it is: see does_not_fit and notes.",
        (.., true) => "It seems to fit, but not all could be checked: see the doubts.",
        _ => "It fits: the mods' own files name no conflict. Only starting the game proves it works.",
    }.into();
    done.told = out;
    Ok(done)
}

/// «As in the last game that went well» in a plan's own words.
struct Back {
    when: String,
    args: Args,
    differs: Vec<(String, Option<String>)>, // what differs, and the file or the project (`touches`) of the step that mends it
}

/// What a step is about: the file of a mod that is here, or the project of a new one.
fn touches(f: &Fix) -> Option<String> {
    Some(match f {
        Fix::Update { old: p, .. } | Fix::Disable(p) => p.display().to_string(),
        Fix::Enable(q) => q.path.display().to_string(),
        Fix::Get { new, .. } => new.project.clone(),
        _ => return None,
    })
}

/// The versions of then, switched on what was on, off what was not there, and what is gone from Modrinth.
fn as_then(root: &Path, r: &Report, a: &Args, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked, notes: &mut Notes) -> Result<Back, String> {
    if !(a.add.is_empty() && a.update.is_empty() && a.off.is_empty() && a.on.is_empty() && a.settings.is_empty() && !a.loader) {
        return Err("\"as_last_good_game\" makes a plan of its own: put other changes into the next one.".into());
    }
    let then = Then::read(root).ok_or("The last logs have no game that went well, so there is nothing to go by.")?;
    if !then.same_game(r) {
        return Err(format!("The last game that went well ({}) was of another Minecraft version or had other mods altogether, so the mods are not brought back to it.", then.when));
    }
    let differs = then.differs(r);
    let mut args = Args::default();
    (args.why, args.world) = (a.why.clone(), a.world.clone());
    let item = |p: &PathBuf| r.items.iter().find(|it| it.path == *p);
    // Forge's log has the files alone: the version of a mod is the one with that file.
    let by_file = |id: &str| id.to_ascii_lowercase().ends_with(".jar");
    let missing = |d: &&crate::game::last_good::Differs| matches!(d.now, Now::Gone | Now::Off(_));
    let mut found: HashMap<&str, String> = HashMap::new(); // of what is gone: what mends it (`touches`)
    for d in &differs {
        let Now::New(p, _) = &d.now else { continue };
        let project = item(p).and_then(|it| it.current.as_ref()).map(|c| c.project.clone());
        let versions = project.filter(|_| differs.iter().filter(missing).any(|d| by_file(&d.id))).and_then(|id| modrinth::versions_only(&id, Kind::Mod, &r.profile).ok()).unwrap_or_default();
        let was = versions.iter().find_map(|v| Some((v, differs.iter().filter(missing).find(|d| d.id.eq_ignore_ascii_case(&v.file))?)));
        if let Some((v, was)) = was {
            args.update.push(format!("{}@{}", d.id, v.version_id));
            found.insert(&was.id, p.display().to_string());
        } else {
            args.off.push(d.id.clone());
        }
    }
    let gone: Vec<&str> = differs.iter().filter(|d| d.now == Now::Gone && !by_file(&d.id)).map(|d| d.id.as_str()).collect();
    let lacks = gone.iter().map(|id| Lack { id: id.to_string(), projects: Vec::new(), rules: Vec::new() }).collect();
    let there = if gone.is_empty() { Vec::new() } else { modrinth::lacking(lacks, &r.profile, "alpha") };
    for d in &differs {
        match &d.now {
            _ if found.contains_key(d.id.as_str()) => {}
            Now::Other(..) if split(&format!("{}@{}", d.id, d.was)).is_ok() => args.update.push(format!("{}@{}", d.id, d.was)),
            Now::Off(p) => args.on.extend(item(p).map(Item::id)),
            Now::Gone => {
                let v = there.iter().filter(|l| l.id == d.id).find_map(|l| named(&l.options, &d.was));
                // Its address there is only a guess: the file tells whether it is that mod.
                let same = |v: &&Remote| read(vec![(PathBuf::new(), (*v).clone())]).0.iter().any(|(_, l)| l.provides.iter().any(|(id, _)| *id == d.id));
                match v.filter(same) {
                    Some(v) => {
                        args.add.push(format!("{}@{}", v.project, v.version_id));
                        found.insert(&d.id, v.project.clone());
                    }
                    None => notes.lacks(format!("{} {} is gone from the game, and Modrinth has no such version, so it cannot be brought back here.", clean::foreign(&d.id, 80), d.was)),
                }
            }
            _ => {}
        }
    }
    let of = |d: &crate::game::last_good::Differs| match &d.now {
        Now::Other(p, _) | Now::New(p, _) => Some(p.display().to_string()),
        Now::Off(p) => found.get(d.id.as_str()).cloned().or(Some(p.display().to_string())),
        Now::Gone => found.get(d.id.as_str()).cloned(),
        Now::Game(_) => None,
    };
    let told = differs.iter().map(|d| (clean::foreign(&d.line(), 160), of(d))).collect();
    if differs.is_empty() {
        notes.say("The mods are the same as in the last game that went well.".into());
    }
    Ok(Back { when: then.when.clone(), args, differs: told })
}

/// The worlds with things of the mods that are switched off or go back to an earlier version, and the one the player named:
/// each is copied first, unless a copy holds it as it is now. By the window's own reckoning.
fn worlds(root: &Path, r: &Report, a: &Args, act: bool, out: &mut Value, notes: &mut Notes, done: &mut Worked) {
    let those = |by: &dyn Fn(&Item, &Fix) -> bool| -> Vec<usize> { (0..r.items.len()).filter(|&i| done.steps.iter().any(|(f, _)| by(&r.items[i], f))).collect() };
    let off = those(&|it, f| matches!(f, Fix::Disable(p) if *p == it.path));
    let older = those(&|it, f| matches!(f, Fix::Update { old, new, .. } if *old == it.path && it.current.as_ref().is_some_and(|c| new.date < c.date)));
    let mut risks = things::risks(r, &off);
    let gone = !risks.is_empty();
    risks.extend(things::risks(r, &older));
    let mut which: Vec<things::World> = Vec::new();
    if let Some(name) = &a.world {
        match r.worlds.iter().find(|w| w.name == *name || w.shown().eq_ignore_ascii_case(name)) {
            Some(w) => which.push(w.clone()),
            None => notes.lacks(format!("There is no world of that name. The worlds: {}.", r.worlds.iter().take(12).map(|w| clean::foreign(w.shown(), 40)).collect::<Vec<_>>().join(", "))),
        }
    }
    for w in risks.iter().flat_map(|(_, all)| all) {
        if !which.iter().any(|x| x.name == w.name) {
            which.push((*w).clone());
        }
    }
    if which.is_empty() {
        return;
    }
    done.removal = risks.iter().map(|(i, all)| (r.items[*i].path.clone(), all.iter().map(|w| w.name.clone()).collect())).collect();
    let mut told = Vec::new();
    for (world, name, copy) in copy_first(root, which, act, done) {
        let of: Vec<&str> = risks.iter().filter(|(_, all)| all.iter().any(|w| w.name == world)).map(|(i, _)| r.items[*i].name()).collect();
        told.push(if of.is_empty() { json!({"world": name, "copy": copy}) } else { json!({"world": name, "has_things_of": of, "copy": copy}) });
    }
    if older.iter().any(|i| risks.iter().any(|(j, _)| i == j)) {
        notes.say("A world played with the newer version of a mod loses what the older one does not have, for good; only the copy of the world brings that back. Tell the player which worlds these are.".into());
    }
    if gone {
        notes.say("Once a world is opened without a mod it has things of, they are gone from it for good; switching the mod on again does not bring them back, only the copy of the world does. Tell the player which worlds these are.".into());
    }
    fill(out, "worlds", told, MOST + 600);
}

/// These worlds are copied before anything else, unless a copy holds the world as it is now (`act`: else it is only told).
/// Their folders, their names, and what there is to say of the copy.
pub(super) fn copy_first(root: &Path, which: Vec<things::World>, act: bool, done: &mut Worked) -> Vec<(String, String, String)> {
    let (mut first, mut need, mut told) = (Vec::new(), 0, Vec::new());
    for s in copies::before_change(root, which) {
        let name = clean::foreign(s.world.shown(), 40);
        let size = s.here.size.as_ref().ok().filter(|_| s.copy.is_none());
        done.worlds.push((s.world.name.clone(), s.world.shown().to_string(), size.copied()));
        let copy = match (&s.copy, &s.here.size) {
            (Some(_), _) => "there is one that holds it as it is now".to_string(),
            (_, Ok(_)) if !act => "there is none that holds it as it is now: the player can make one in Modivi".into(),
            (_, Ok(bytes)) => {
                need += bytes;
                first.push((Fix::CopyWorld { world: s.world.name.clone() }, Vec::new()));
                format!("is made before anything else, {} MB", bytes.div_ceil(1 << 20))
            }
            (_, Err(e)) => {
                done.wait.push(t!("mcp-wait-copy", world = &name, why = clean::foreign(&plain(e), 120)));
                "cannot be made".into()
            }
        };
        told.push((s.world.name, name, copy));
    }
    if let Some(lack) = copies::lack(crate::os::free_space(root), need) {
        done.wait.push(t!("mcp-wait-room", lack = crate::ui::size_text(lack)));
    }
    done.steps.splice(0..0, first);
    told
}

/// A mod and, if it was named, the version: "iris@1.8.8".
fn split(x: &str) -> Result<(&str, Option<&str>), String> {
    let (p, v) = x.split_once('@').map_or((x, None), |(p, v)| (p, Some(v)));
    let good = |x: &str| !x.is_empty() && x.len() <= 100 && x.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_!.+~ ".contains(&b));
    if good(p) && v.is_none_or(good) { Ok((p, v)) } else { Err(format!("\"{}\" is no id. Write a Modrinth id or slug, or the id of an installed mod; for one exact version id@version.", clean::foreign(x, 60))) }
}

/// The version an AI app names: by Modrinth's id, by its number there, or by the number the mod's file or a log has
/// ("0.6.13+mc1.21.1" for "mc1.21.1-0.6.13-fabric").
pub(super) fn named<'a>(list: &'a [Remote], want: &str) -> Option<&'a Remote> {
    let core = want.split('+').next().unwrap_or(want).trim_start_matches('v');
    let has = |v: &str| v.match_indices(core).any(|(i, _)| {
        let (before, after) = (&v.as_bytes()[..i], &v.as_bytes()[i + core.len()..]);
        let part = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_digit() || *c == b'.');
        !part(before.last()) && !part(after.first())
    });
    let near = || list.iter().filter(|v| !core.is_empty() && has(&v.version)).min_by_key(|v| v.version.len());
    list.iter().find(|v| v.version_id == want).or_else(|| list.iter().find(|v| v.version == want)).or_else(near)
}

/// The versions there are, for an answer that a named one is not among them.
fn few(list: &[Remote]) -> String {
    if list.is_empty() { "none is out for this game".into() } else { format!("the newest for this game: {}", list.iter().take(8).map(version).collect::<Vec<_>>().join(", ")) }
}

/// What is asked for, in the game's own terms.
#[derive(Default)]
struct Wanted {
    new: Vec<(Kind, String, Option<String>)>, // projects that are not here, each in the version named, if one is
    asked: Vec<(PathBuf, Remote)>,            // other versions of mods that are
    fixed: HashSet<PathBuf>,                  // of those the ones whose version was named
    off: Vec<PathBuf>,
    on: Vec<PathBuf>,
}

fn wanted(r: &Report, a: &Args, notes: &mut Notes) -> Result<Wanted, String> {
    let mut w = Wanted::default();
    let failed = |e: String| format!("Modrinth did not answer: {}", clean::foreign(&e, 120));
    let mut here: Vec<(&Item, Option<&str>)> = Vec::new();
    let add = a.add.iter().map(|x| split(x)).collect::<Result<Vec<_>, _>>()?;
    let known = if add.is_empty() { Vec::new() } else { modrinth::about(&add.iter().map(|(p, _)| *p).collect::<Vec<_>>()).map_err(failed)? };
    for (p, v) in add {
        let Some(x) = known.iter().find(|x| x.id == p || x.slug.eq_ignore_ascii_case(p)) else {
            // An installed mod by its own id: another version of it is meant.
            match by_id(r, p) {
                Ok(it) => here.push((it, v)),
                Err(_) => notes.lacks(format!("Modrinth has no project \"{p}\": take ids from search_mods.")),
            }
            continue;
        };
        let title = clean::foreign(&x.title, 60);
        let Some(kind) = x.kind else {
            notes.lacks(format!("{title} is no mod, resource pack or shader, so it does not go into this game."));
            continue;
        };
        if kind == Kind::Mod && r.profile.plain() {
            return Err("This game has no mod loader, so no mod works in it. In Modivi the player can put in Fabric first.".into());
        }
        let has = |on: bool| r.items.iter().find(|it| it.kind == kind && it.enabled == on && it.current.as_ref().is_some_and(|c| c.project == x.id));
        match (has(true), has(false)) {
            (Some(it), _) if kind == Kind::Mod && (v.is_some() || it.update.is_some()) => here.push((it, v)),
            (Some(it), _) => notes.say(format!("{title} {} is installed and on already.", it.local.version)),
            (_, Some(it)) => notes.lacks(format!("{title} is installed, only switched off: put \"{}\" into switch_on if the player wants it back.", it.id())),
            _ if w.new.iter().any(|(_, id, _)| *id == x.id) => {}
            _ => {
                let version = match v {
                    None => None,
                    Some(v) => {
                        let list = modrinth::versions_only(&x.id, kind, &r.profile).map_err(failed)?;
                        let Some(v) = named(&list, v) else {
                            notes.lacks(format!("{title} has no version \"{v}\" for this game; {}.", few(&list)));
                            continue;
                        };
                        Some(v.version_id.clone())
                    }
                };
                w.new.push((kind, x.id.clone(), version));
            }
        }
    }
    let all = a.update.iter().any(|x| x == "all");
    for x in a.update.iter().filter(|x| *x != "all") {
        let (id, v) = split(x)?;
        here.push((by_id(r, id)?, v));
    }
    for (it, v) in here {
        if w.asked.iter().any(|(p, _)| *p == it.path) {
            continue;
        }
        if !it.enabled {
            notes.lacks(format!("{} is switched off, so it is not updated. If the player wants it back, switch it on first, in a plan of its own.", it.id()));
        } else if care::pinned(r, it) {
            notes.lacks(format!("{} stays as it is: the player pinned its version, and only the player can take the pin off in Modivi.", it.id()));
        } else if let Some(v) = v {
            let Some(c) = &it.current else {
                notes.lacks(format!("Modrinth does not know the installed file of {}, so its other versions are not known.", it.id()));
                continue;
            };
            let list = modrinth::versions_only(&c.project, Kind::Mod, &r.profile).map_err(failed)?;
            match named(&list, v) {
                Some(v) if v.sha1 == it.local.sha1 => notes.say(format!("{} is here in this very version.", it.id())),
                Some(v) => {
                    w.fixed.insert(it.path.clone());
                    w.asked.push((it.path.clone(), v.clone()));
                }
                None => notes.lacks(format!("{} has no version \"{v}\" for this game; {}.", it.id(), few(&list))),
            }
        } else if let Some(u) = &it.update {
            w.asked.push((it.path.clone(), u.clone()));
        } else {
            notes.say(format!("{} has no newer version in this channel.", it.id()));
        }
    }
    if all {
        let had: Vec<PathBuf> = w.asked.iter().map(|(p, _)| p.clone()).collect();
        w.asked.extend(install::updates(&r.items).filter(|(p, _)| !had.contains(p)));
        if w.asked.is_empty() {
            notes.say("No mod has a newer version in this channel.".into());
        }
    }
    for id in &a.off {
        let it = by_id(r, id)?;
        if it.enabled { w.off.push(it.path.clone()) } else { notes.say(format!("{} is switched off already.", it.id())) }
    }
    for id in &a.on {
        let it = by_id(r, id)?;
        if it.enabled { notes.say(format!("{} is on already.", it.id())) } else { w.on.push(it.path.clone()) }
    }
    w.asked.retain(|(p, _)| !w.off.contains(p));
    Ok(w)
}

/// What comes of the plan as it stands.
struct Tried {
    plan: Plan,
    ask: Ask,
    had: Read,
    study: Study,
}

/// The newer version of the loader the game is to get; None: there is none, or Modivi does not put it in here.
fn loader(r: &Report, notes: &mut Notes) -> Option<String> {
    let (p, name) = (&r.profile, loader_title(&r.profile.loader));
    let Some(v) = r.loader_latest.as_ref().filter(|v| !p.unconfirmed && cmp_ver(v, &p.loader_ver).is_gt()) else {
        notes.say(format!("Modivi knows of no newer {name} than the one here, {}.", p.loader_ver));
        return None;
    };
    if !loaders::installs(p) {
        notes.lacks(format!("{name} {v} is out, but {}.", by_hand(r)));
        return None;
    }
    Some(v.clone())
}

/// Who updates the loader where Modivi does not.
fn by_hand(r: &Report) -> &'static str {
    if r.profile.official() { "in this game only its own installer puts it in: the player downloads and runs it" } else { "the launcher this game is of puts it in: the player changes the version there" }
}

fn mods(r: &Report, a: &Args, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked + Copy, act: bool, out: &mut Value, notes: &mut Notes, done: &mut Worked) -> Result<(), String> {
    if r.profile.plain() && (!a.update.is_empty() || !a.on.is_empty() || a.loader || !act) {
        return Err("This game has no mod loader, so no mod works in it. In Modivi the player can put in Fabric first.".into());
    }
    let newer = if a.loader { loader(r, notes) } else { None };
    let mut w = wanted(r, a, notes)?;
    // The game with those switched on, as the updates and new mods are to go with them.
    let base = if w.on.is_empty() { Cow::Borrowed(r) } else {
        let mut with = r.clone();
        with.items.iter_mut().filter(|it| w.on.contains(&it.path)).for_each(|it| it.enabled = true);
        amend::apply(&mut with);
        scan::relations(&mut with);
        Cow::Owned(with)
    };
    let find = |lack| modrinth::lacking(lack, &r.profile, &r.channel);
    let have = |w: &Wanted| -> Vec<String> { base.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| Some(it.current.as_ref()?.project.clone())).filter(|id| !w.new.iter().any(|(_, p, _)| p == id)).collect() };
    let look = |w: &Wanted| -> Tried {
        let mut plan = Plan::default();
        for kind in [Kind::Mod, Kind::Pack, Kind::Shader] {
            let projects: Vec<(String, Option<String>)> = w.new.iter().filter(|(k, ..)| *k == kind).map(|(_, p, v)| (p.clone(), v.clone())).collect();
            let Some((one, _)) = projects.first().cloned() else { continue };
            // One that cannot come leaves the others to themselves.
            match install::plan(&base, &Order { kind, projects, have: have(w) }, read) {
                Ok(p) => join(&mut plan, p),
                Err(e) => plan.failed.push((one, e)),
            }
        }
        let mut ask = plan.ask(&base);
        ask.asked = w.asked.clone();
        ask.more.retain(|(p, _)| !w.asked.iter().any(|(q, _)| q == p) && !w.fixed.contains(p));
        ask.off = w.off.clone();
        ask.loader = newer.clone();
        ask.whole = act && !(w.off.is_empty() && w.on.is_empty() && newer.is_none());
        let (had, study) = together::study(&base, &ask, Read::default(), read, find);
        Tried { plan, ask, had, study }
    };
    let mut now = look(&w);
    // What a newer loader would let in, told also where an older version goes in without it.
    let asks: Vec<(String, String)> = now.study.ups.iter().filter(|u| u.why.is_some()).flat_map(|u| &u.stops).filter_map(|x| match &x.loader {
        Some(Fix::Loader { version, .. }) => Some((version.clone(), short(&plain(&x.text), 200))),
        _ => None,
    }).collect();
    // What the newest does not do, an older one may.
    let mut instead: Vec<(String, String)> = Vec::new(); // the newest version that does not go in, by its mod's name; and why
    let versions = |it: &Item| -> Vec<Remote> {
        let Some(c) = &it.current else { return Vec::new() };
        let like = it.update.as_ref().map_or("release", |u| u.channel.as_str());
        let all = modrinth::versions_only(&c.project, Kind::Mod, &r.profile).unwrap_or_default();
        all.into_iter().filter(|v| modrinth::offered(&r.channel, &v.channel) || v.channel == like).collect()
    };
    // The versions of other mods that a version's page names: the lists are asked for once.
    let lists: RefCell<HashMap<String, Vec<Remote>>> = RefCell::default();
    let list = |project: &str| lists.borrow_mut().entry(project.to_string()).or_insert_with(|| modrinth::versions_only(project, Kind::Mod, &r.profile).unwrap_or_default()).clone();
    // Where a version's page names none, it takes no older one than the version before it did.
    let pages = |v: &Remote, project: &str| -> Option<Remote> {
        let of = |v: &Remote| v.exact.iter().find(|(p, _)| p == project).map(|(_, id)| id.clone());
        let id = of(v).or_else(|| list(&v.project).iter().filter(|x| x.date < v.date).find_map(of))?;
        list(project).into_iter().find(|x| x.version_id == id)
    };
    let far = linked::Far { versions, pages, read };
    let every = |it: &Item| it.current.as_ref().map(|c| list(&c.project)).unwrap_or_default();
    linked::betas(&base, &now.ask, &mut now.study, every, read);
    let other = linked::find(&base, &now.ask, &now.had, &now.study, &w.fixed, &far);
    let mut changed = !other.is_empty();
    for (p, v) in other {
        let behind = linked::behind(&base, &now.ask, &now.had, &linked::put(&now.study), far.pages);
        let newest = now.study.up(&p).filter(|u| u.new.version_id != v.version_id);
        let why = |u: &Up| if u.why.is_some() { why_not(&base, &now.study, u) } else { behind.iter().find(|(q, ..)| *q == p).map_or("it does not go with the rest".into(), |b| made_with(&base, b)) };
        instead.extend(newest.map(|u| (title(&base, u), format!("{}: {}", version(&u.new), why(u)))));
        match w.asked.iter_mut().find(|(q, _)| *q == p) {
            Some(x) => x.1 = v,
            None => w.asked.push((p, v)),
        }
    }
    let stuck: Vec<&Up> = now.study.ups.iter().filter(|u| u.why.is_some() && !u.added && u.fresh.is_some()).take(3).collect();
    for u in stuck {
        let Some(k) = w.new.iter().position(|(kind, p, v)| *kind == Kind::Mod && *p == u.new.project && v.is_none()) else { continue };
        let Ok(list) = modrinth::versions_only(&u.new.project, Kind::Mod, &r.profile) else { continue };
        let plan = |v: &Remote| install::plan(&base, &Order { kind: Kind::Mod, projects: vec![(v.project.clone(), Some(v.version_id.clone()))], have: have(&w) }, read);
        if let (_, Some((v, ..))) = install::other(&base, &list, &u.new, read, plan, find) {
            instead.push((title(&base, u), format!("{}: {}", version(&u.new), why_not(&base, &now.study, u))));
            w.new[k].2 = Some(v.version_id);
            changed = true;
        }
    }
    if changed {
        now = look(&w);
        linked::betas(&base, &now.ask, &mut now.study, every, read);
    }
    let Tried { plan, ask, had, study } = now;
    for l in &plan.lost {
        let name = plan.faces.get(&l.project).map_or(l.project.as_str(), |f| f.title.as_str());
        notes.lacks(format!("Needed, but {}: {}", if l.none { "it is not out for this game" } else { "Modrinth did not tell of it" }, clean::foreign(name, 60)));
    }
    for (p, why) in &plan.failed {
        notes.lacks(format!("{}: {}", plan.faces.get(p).map_or(p.as_str(), |f| f.title.as_str()), plain(why)));
    }
    // What is left lacking a mod that is switched off is told by the ones that need it.
    for path in &w.off {
        let Some((i, it)) = r.items.iter().enumerate().find(|(_, it)| it.path == *path) else { continue };
        let users: Vec<String> = r.needed_by.get(i).into_iter().flatten().filter_map(|&j| r.items.get(j)).filter(|x| !w.off.contains(&x.path) && x.needs().any(|d| it.local.provides.iter().any(|(id, _)| *id == d.id))).map(Item::id).collect();
        if !users.is_empty() {
            notes.lacks(format!("Without {} these do not start: {}.", it.id(), users.join(", ")));
        }
    }
    let goes = |u: &Up| u.why.is_none() && (!u.added || u.fresh.is_some() || {
        // One that was only to help others goes with them.
        let mut users = study.users(&u.path).peekable();
        ask.whole && users.peek().is_none() || users.any(|x| x.why.is_none())
    });
    let (rest, warn): (Vec<_>, Vec<_>) = study.rest.iter().partition(|(i, _)| i.level == Level::Error);
    let say = |i: &crate::game::model::Issue| Value::from(short(&plain(&i.text), 260));
    if !rest.is_empty() {
        out["problems"] = rest.iter().take(6).map(|(i, _)| say(i)).collect::<Vec<_>>().into();
        done.bad = true;
    }
    let more = together::warnings(&base, &ask, &had, &study);
    let warn: Vec<_> = warn.iter().map(|(i, _)| i).chain(&more).take(6).collect();
    // One that calls what is not there is told with the update (`Doubt::Uses`, `Doubt::Calls`): nobody knows whether the game
    // still starts.
    let warnings: Vec<Value> = warn.iter().filter(|i| !matches!(i.cause, Some(Cause::Pair("gone" | "early", ..)))).map(|i| say(i)).collect();
    // That a world lacks a mod this plan switches off is told where it does so.
    let own = |i: &crate::game::model::Issue| matches!(&i.fix, Some((_, Fix::Toggle { path, on: true, .. })) if w.off.contains(path));
    done.warn = warn.iter().filter(|i| !own(i)).map(|i| i.text.clone()).collect();
    done.helps = crate::stage::helping(&study, goes);
    done.unsure = study.ups.iter().any(|u| goes(u) && !matches!(u.doubt, None | Some(Doubt::Uses(_) | Doubt::Calls(_))));
    if !warnings.is_empty() {
        out["warnings_the_game_still_starts"] = warnings.into();
    }
    for b in linked::behind(&base, &ask, &had, &linked::put(&study), far.pages) {
        let name = study.up(&b.0).map_or(String::new(), |u| format!("{} {}", title(&base, u), version(&u.new)));
        notes.lacks(format!("{name}: {}, and here it would be older. Its file does not say so, but the game may crash: look for versions that go together (list_mods tells what each was made with).", made_with(&base, &b)));
    }
    if let Some((version, _)) = asks.first() {
        let mut why: Vec<&str> = asks.iter().map(|(_, w)| w.as_str()).collect();
        why.dedup();
        why.truncate(3);
        let how = if !loaders::installs(&r.profile) { by_hand(r) } else if act { "a plan with update_loader puts it in" } else { "the player can put it in with a button in Modivi" };
        out["needs_newer_loader"] = json!({"version": version, "why": why, "how": how});
    }
    if !instead.is_empty() {
        out["not_the_newest_because"] = instead.iter().take(6).map(|(name, why)| format!("{name} {why}")).collect::<Vec<_>>().into();
    }
    let blockers: Vec<Value> = study.blockers.iter().take(6).map(|b| json!({"mod": b.who.name, "version": b.who.version, "keeps_out": b.holds, "other_mods_need_it": b.needed, "without_it_these_fit": b.frees.iter().filter_map(|p| study.up(p)).map(|u| title(&base, u)).collect::<Vec<_>>()})).collect();
    if !blockers.is_empty() { out["in_the_way"] = blockers.into(); }
    fill(out, "does_not_fit", study.ups.iter().filter(|u| u.why.is_some()).map(|u| told(&base, &study, u)), MOST - 700);
    fill(out, "fits", study.ups.iter().filter(|u| goes(u)).map(|u| told(&base, &study, u)), MOST);

    let name = |p: &PathBuf| r.items.iter().find(|it| it.path == *p).map_or(String::new(), |it| it.name().to_string());
    let was = |p: &PathBuf| r.items.iter().find(|it| it.path == *p).map_or(String::new(), |it| it.local.version.clone());
    let said = |name: String, from: String, to: String| vec![Said { name, from, to, ..Default::default() }];
    let mut also: Vec<String> = Vec::new();
    if let Some(version) = newer {
        let title = loader_title(&r.profile.loader);
        also.push(format!("{title} {version} comes instead of {}", r.profile.loader_ver));
        done.steps.push((Fix::Loader { version: version.clone(), mc: r.profile.mc.clone() }, said(title, r.profile.loader_ver.clone(), version)));
    }
    let mut fresh: Vec<&Up> = Vec::new();
    for u in study.ups.iter().filter(|u| goes(u)) {
        let new = u.new.clone();
        if u.fresh.is_some() {
            fresh.push(u);
            done.steps.push((Fix::Get { kind: Kind::Mod, new }, said(title(&base, u), String::new(), u.new.version.clone())));
        } else {
            done.steps.push((Fix::Update { kind: Kind::Mod, old: u.path.clone(), new }, said(title(&base, u), was(&u.path), u.new.version.clone())));
        }
    }
    for p in &w.off {
        also.push(format!("{} is switched off", name(p)));
        done.steps.push((Fix::Disable(p.clone()), said(name(p), was(p), String::new())));
    }
    for p in &w.on {
        also.push(format!("{} is switched on", name(p)));
        done.steps.push((enable::Request::of(r, p, w.on.clone()), said(name(p), String::new(), was(p))));
    }
    for (kind, new) in &plan.plain {
        let title = plan.faces.get(&new.project).map_or(new.file.as_str(), |f| f.title.as_str());
        also.push(format!("{} {} comes and is switched on ({})", clean::foreign(title, 60), version(new), if *kind == Kind::Shader { "shader" } else { "resource pack" }));
        done.steps.push((Fix::Get { kind: *kind, new: new.clone() }, said(title.to_string(), String::new(), new.version.clone())));
        done.steps.push((Fix::On { kind: *kind, file: new.file.clone() }, Vec::new()));
    }
    if !also.is_empty() { out["switched"] = also.into(); }
    if act {
        // Nobody knows what such a file does here: not without the player.
        let unread = study.ups.iter().filter(|u| goes(u) && matches!(u.doubt, Some(Doubt::Unread(_))));
        done.wait.extend(unread.map(|u| t!("mcp-wait-unread", name = title(&base, u), version = version(&u.new))));
        if !fresh.is_empty() {
            done.wait.extend(little_known(&fresh, &base)?);
        }
    }
    Ok(())
}

/// Several kinds of files in one plan.
fn join(plan: &mut Plan, p: Plan) {
    for c in p.coming {
        if !plan.coming.iter().any(|x| x.new.project == c.new.project) {
            plan.coming.push(c);
        }
    }
    plan.instead.extend(p.instead);
    plan.plain.extend(p.plain);
    plan.faces.extend(p.faces);
    plan.lost.extend(p.lost);
    plan.failed.extend(p.failed);
}

/// Of the mods new to the game, those few know of, and those that are new to Modrinth.
fn little_known(fresh: &[&Up], r: &Report) -> Result<Vec<String>, String> {
    let ids: Vec<&str> = fresh.iter().map(|u| u.new.project.as_str()).collect();
    let known = modrinth::about(&ids).map_err(|e| format!("Modrinth did not answer: {}", clean::foreign(&e, 120)))?;
    let today = crate::time::now() as i64 / 86_400;
    Ok(fresh.iter().filter_map(|u| {
        let x = known.iter().find(|x| x.id == u.new.project);
        let days = x.and_then(|x| crate::time::day_of(&x.out)).map_or(0, |d| today - d);
        let loads = x.map_or(0, |x| x.downloads);
        (loads < KNOWN || days < DAYS).then(|| t!("mcp-wait-new", name = title(r, u), loads = loads, days = days))
    }).collect())
}

fn title(r: &Report, u: &Up) -> String {
    match &u.fresh {
        Some(f) => clean::foreign(&f.title, 60),
        None => r.items.iter().find(|it| it.path == u.path).map_or(String::new(), |it| it.name().to_string()),
    }
}

/// What a page says of the mod its version goes with.
fn made_with(r: &Report, (_, of, named): &linked::Behind) -> String {
    let name = r.items.iter().find(|it| it.path == *of).map_or("", |it| it.name());
    format!("by its page on Modrinth it was made with {name} {} or newer", version(named))
}

fn why_not(r: &Report, s: &Study, u: &Up) -> String {
    let who = |w: &together::Who| {
        let here = r.items.iter().any(|it| it.path == w.path && it.local.version == w.version);
        format!("{} {}, {}", w.name, w.version, if here { "which is installed" } else { "the version that would come" })
    };
    match &u.why {
        None => String::new(),
        Some(Why::Refuses(w)) => format!("this version does not work with {}", who(w)),
        Some(Why::Refused(w)) => format!("{}, does not accept this version", who(w)),
        Some(Why::Uses(w)) => {
            let beta = s.blockers.iter().find(|b| b.who.path == w.path).and_then(|b| b.beta.as_ref());
            let beta = beta.map(|b| format!("; its version {} would go with it: name it in a plan only if the player agrees to a version of that kind", version(b))).unwrap_or_default();
            format!("{}, calls parts of this mod that this version does not have{beta}", who(w))
        }
        Some(Why::Needs(w)) => format!("it needs the new version of {}, which does not fit", w.name),
        Some(Why::Twice(w)) => format!("it is here already: {} {}", w.name, w.version),
        Some(Why::Other(i)) => short(&plain(&i.text), 300),
    }
}

/// One new mod or update of a plan.
fn told(r: &Report, s: &Study, u: &Up) -> Value {
    let was = r.items.iter().find(|it| it.path == u.path && u.fresh.is_none());
    let mut v = json!({"mod": title(r, u), "version": version(&u.new), "version_id": u.new.version_id});
    v["change"] = match was {
        Some(it) => format!("instead of {}", it.local.version),
        None if u.fresh.as_ref().is_some_and(|f| !f.users.is_empty()) => format!("new, needed by {}", u.fresh.as_ref().map(|f| f.users.join(", ")).unwrap_or_default()),
        None => "new".into(),
    }.into();
    if u.added && was.is_some() { v["note"] = "not asked for, but the plan does not go in without it".into(); }
    if u.why.is_some() { v["why_not"] = why_not(r, s, u).into(); }
    let with: Vec<String> = u.with.iter().filter_map(|p| s.up(p)).map(|x| title(r, x)).filter(|t| !t.is_empty()).collect();
    if !with.is_empty() { v["only_together_with"] = with.into(); }
    if let Some(d) = &u.doubt {
        v["doubt"] = match d {
            Doubt::Unread(e) => format!("its file could not be read: {}", clean::foreign(e, 80)),
            Doubt::Parts => "a file packed inside it could not be read".into(),
            Doubt::With(w) => format!("it goes in with {}, of which not all could be read", w.name),
            Doubt::Uses(w) => format!("{} {}, which can do without this mod, calls parts of it that this version does not have: something in it may stop working", w.name, w.version),
            Doubt::Calls(text) => short(&plain(text), 200),
        }.into();
    }
    v
}

/// One value an AI app sets.
pub(super) struct Set {
    pub file: String,
    pub key: String,
    pub to: Value,
}

/// The settings of a plan: of the mods' files Modivi knows, by the names `find_settings` tells, and of the game's own.
fn settings(root: &Path, r: &Report, a: &Args, notes: &mut Notes, also: &mut Vec<Value>, done: &mut Worked) -> Result<(), String> {
    let mut files: Vec<&str> = a.settings.iter().map(|s| s.file.as_str()).collect();
    files.sort_unstable();
    files.dedup();
    for file in files {
        let these: Vec<&Set> = a.settings.iter().filter(|s| s.file == file).collect();
        if file == "options.txt" {
            own_options(root, r, &these, notes, also, done)?;
            continue;
        }
        // Only a file from the list: what is written here opens nothing.
        let Some(c) = r.configs.iter().find(|c| format!("config/{}", c.rel) == file) else {
            return Err(format!("There is no settings file \"{}\": take \"file\" and \"key\" from find_settings.", clean::foreign(file, 80)));
        };
        let text = std::fs::read(&c.path).ok().and_then(|b| String::from_utf8(b).ok()).ok_or("The settings file could not be read.")?;
        let Some((format, Ok(_))) = config::read(&c.path, &text) else { return Err(format!("{file} is broken, so nothing is written into it.")) };
        let it = c.owner.and_then(|i| r.items.get(i));
        // The history keeps it in the player's words.
        let words = it.map(|it| Words::of_jar(&it.path, crate::i18n::game_code_of(crate::i18n::of_player(root)))).unwrap_or_default();
        let (mut now, mut said) = (text.clone(), Vec::new());
        for s in these {
            let entries = config::parse(format, &now).map_err(|_| "The settings file could not be read.")?;
            // By its whole name, or by the last part of it where that is one setting's only.
            let mut short = entries.iter().filter(|e| e.path.last().is_some_and(|k| *k == s.key));
            let only = short.next().filter(|_| short.next().is_none());
            let Some(e) = entries.iter().find(|e| e.path.join(".") == s.key).or(only) else {
                return Err(format!("{file} has no setting \"{}\": take \"key\" from find_settings.", clean::foreign(&s.key, 80)));
            };
            if clean::secret(&e.path) {
                return Err(format!("\"{}\" may hold a secret: only the player changes it, in Modivi's window.", s.key));
            }
            let row = crate::screens::settings::row(e, &words);
            let to = match (&e.val, &s.to) {
                (Val::Bool(_), Value::Bool(b)) => Val::Bool(*b),
                (Val::Num(old), Value::Number(n)) => Val::Num(if old.contains('.') && n.is_i64() { format!("{n}.0") } else { n.to_string() }),
                (Val::Text(_), Value::String(t)) if t.len() <= 300 && !t.contains(['\n', '\r']) => Val::Text(t.clone()),
                (old, _) => return Err(format!("\"{}\" takes {}, as it has now ({}).", s.key, kind_of(old), shown(old))),
            };
            if !crate::screens::settings::fits_value(&e.val, &to, &config::hints(&e.note)) {
                let h = config::hints(&e.note);
                let range = h.range.map(|(lo, hi)| format!(" from {lo} to {hi}")).unwrap_or_default();
                let list = if h.allowed.is_empty() { String::new() } else { format!(" one of: {}", h.allowed.join(", ")) };
                return Err(format!("\"{}\" does not take {}: it has to be {}{range}{list}.", s.key, s.to, kind_of(&e.val)));
            }
            if to == e.val {
                notes.say(format!("{file}: {} is {} already.", s.key, shown(&to)));
                continue;
            }
            now = config::edit(format, &now, e, &to).ok_or_else(|| format!("\"{}\" cannot be written into {file}.", s.key))?;
            also.push(format!("{file}: {} = {} (was {})", s.key, shown(&to), shown(&e.val)).into());
            said.push(Said { name: it.map(|it| it.name().to_string()).unwrap_or_default(), setting: row.name.clone(), from: worded(root, &e.val), to: worded(root, &to), ..Default::default() });
        }
        if now != text {
            done.steps.push((Fix::edit(&c.path, &text, now).saying(said.clone()), said));
        }
    }
    Ok(())
}

fn kind_of(v: &Val) -> &'static str {
    match v {
        Val::Bool(_) => "true or false",
        Val::Num(_) => "a number",
        Val::Text(_) => "a text",
    }
}

/// The value as the editor of the mods' settings shows it to the player.
fn worded(root: &Path, v: &Val) -> String {
    match v {
        Val::Bool(true) => crate::i18n::in_window(root, "settings-on"),
        Val::Bool(false) => crate::i18n::in_window(root, "settings-off"),
        _ => shown(v),
    }
}

fn shown(v: &Val) -> String {
    match v {
        Val::Bool(b) => b.to_string(),
        Val::Num(n) => n.clone(),
        Val::Text(t) => t.clone(),
    }
}

/// The game's own settings an AI app may set: switches, numbers and words of `options.txt`, and the keys. Not lists (the
/// packs have their own steps) and not where the player last played.
pub(super) fn may_set(name: &str, value: &str) -> bool {
    !value.starts_with(['[', '{']) && !["lastServer", "version"].contains(&name) && (name.starts_with("key_") || !clean::secret(&[name.to_string()]))
}

fn own_options(root: &Path, r: &Report, these: &[&Set], notes: &mut Notes, also: &mut Vec<Value>, done: &mut Worked) -> Result<(), String> {
    let text = options::read(root).ok_or("The game has no options.txt yet: the player has to start it once.")?;
    let mut set: Vec<(String, String)> = Vec::new();
    let words = crate::i18n::game_code_of(crate::i18n::of_player(root));
    let found = keys::look(root, &r.profile, &keys::jars(r), words, &text, Default::default());
    let mut said = Vec::new();
    for s in these {
        let Some(was) = options::get(&text, &s.key).filter(|v| may_set(&s.key, v)) else {
            return Err(format!("options.txt has no setting \"{}\" that can be set here: take \"key\" from find_settings.", clean::foreign(&s.key, 80)));
        };
        let to = match (&s.to, s.key.starts_with("key_")) {
            (Value::String(k), true) => {
                let key = k.split_once(':').map_or(k.as_str(), |(k, _)| k);
                let good = ["key.keyboard.", "key.mouse."].iter().any(|p| key.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.len() < 20 && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.')));
                if !good || k.len() > 60 || k.contains(char::is_whitespace) {
                    return Err(format!("\"{}\" is no key. Keys are written like key.keyboard.c, key.keyboard.left.shift, key.mouse.4, key.keyboard.unknown (none).", clean::foreign(k, 60)));
                }
                k.clone()
            }
            (v, false) => {
                let old: Value = serde_json::from_str(was).unwrap_or(Value::Null);
                match (&old, v) {
                    (Value::Bool(_), Value::Bool(_)) | (Value::Number(_), Value::Number(_)) => v.to_string(),
                    (Value::String(_), Value::String(t)) if t.len() <= 60 && !t.contains(['\n', '\r']) => v.to_string(),
                    (Value::Null, Value::String(t)) if t.len() <= 60 && !t.contains(['\n', '\r', ':']) => t.clone(),
                    _ => return Err(format!("\"{}\" takes the kind of value it has now: {was}.", s.key)),
                }
            }
            _ => return Err(format!("\"{}\" takes a key: key.keyboard.c, for example.", s.key)),
        };
        if to == was {
            notes.say(format!("options.txt: {} is {was} already.", s.key));
            continue;
        }
        also.push(format!("options.txt: {} = {to} (was {was})", s.key).into());
        let key = |k: &str| k.split_once(':').map_or_else(|| found.key_name(k, ""), |(k, with)| found.key_name(k, with));
        let on = |v: &str| match v {
            "true" => worded(root, &Val::Bool(true)),
            "false" => worded(root, &Val::Bool(false)),
            _ => v.to_string(),
        };
        let (setting, from, now) = match s.key.strip_prefix("key_") {
            Some(action) => (found.name(action), key(was), key(&to)),
            None => (crate::screens::history::option_name(&s.key), on(was), on(&to)),
        };
        said.push(Said { setting, from, to: now, ..Default::default() });
        set.push((s.key.clone(), to));
    }
    if set.is_empty() {
        return Ok(());
    }
    // Two actions on one key: both would go off at a press.
    let pairs: Vec<(&str, &str)> = set.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let then = keys::look(root, &r.profile, &keys::jars(r), words, &options::with(&text, &pairs), found.words.clone());
    for c in then.real().filter(|c| c.actions.iter().any(|a| set.iter().any(|(k, _)| k.strip_prefix("key_") == Some(a)))) {
        let who: Vec<String> = c.actions.iter().map(|a| format!("key_{a} ({})", clean::foreign(&then.name(a), 40))).collect();
        notes.say(format!("Then {} does several things at once: {}. Give one of them a free key in this plan too: {}.", c.key, who.join(", "), then.free(6).join(", ")));
    }
    done.steps.push((Fix::Options(set), said));
    Ok(())
}
