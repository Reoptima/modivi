//! A batch that puts mods in: new ones, or new versions in the place of those there. All of it comes first and is read whole; what the
//! game would be with it is worked out as the window did it (`game::together`), but from the files themselves; and only
//! then do they go in, those that need each other all or none. The files wait in `apply::downloads` meanwhile, so
//! nothing of a batch cut short or held is in the game, and a later try does not download them again.

use crate::apply::{self, Fix, Job, Shared};
use crate::game::model::{Kind, Local, Remote, Report};
use crate::game::together::{self, Ask, Coming, Stop, Study, Up};
use crate::game::{changes, checks, scan};
use crate::launcher::prism;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// A file of the batch that came and is not in the game yet.
pub(crate) struct File {
    pub fix: usize, // of the batch: whose it is
    pub kind: Kind,
    pub old: Option<PathBuf>, // the file it takes the place of
    pub new: Remote,          // for a file that is not from Modrinth, its name alone
    pub name: String,         // as the window calls it
    pub tmp: PathBuf,
    pub from: Option<prism::Source>,
    pub said: Option<String>, // its fix's line for the log, on the fix's last file
}

/// Changes of the batch not made, all for one reason: the game is as it was.
#[derive(Clone, Debug)]
pub struct Kept {
    pub fixes: Vec<Fix>,
    pub names: Vec<String>, // the mods; empty: the whole move to another version of the game
    pub why: Why,
    pub keys: Vec<String>, // the problems, if the player takes them (`checks::key`)
}

#[derive(Clone, Debug, PartialEq)]
pub enum Why {
    NotCome(Vec<String>), // these files, which they need, did not come
    Problem(String),      // what would be wrong with them in
    Busy(String),         // this file, which they need, could not be put in: its own line says why
    Idle,                 // a mod that was to be switched off for updates which are not in
}

/// Adds a fix that was not done to those kept for the same reason.
pub(crate) fn keep(kept: &mut Vec<Kept>, f: &Fix, shared: &Shared, why: Why) {
    let k = match kept.iter().position(|k| k.why == why) {
        Some(k) => k,
        None => {
            kept.push(Kept { fixes: Vec::new(), names: Vec::new(), why, keys: Vec::new() });
            kept.len() - 1
        }
    };
    kept[k].fixes.push(f.clone());
    kept[k].names.push(shared.called(f));
}

impl Kept {
    /// What stayed as it was, and why.
    pub(crate) fn text(&self) -> String {
        let names = |list: &[String]| crate::ui::short_list(&list.iter().map(String::as_str).collect::<Vec<_>>(), 4);
        let mods = names(&self.names);
        let what = if self.fixes.iter().all(|f| replaces(f).is_none()) { "new" } else { "old" };
        match (&self.why, self.names.is_empty()) {
            (Why::NotCome(lost), true) => t!("stage-move-lost", lost = names(lost)),
            (Why::Problem(p) | Why::Busy(p), true) => t!("stage-move-problem", problem = crate::ui::term::plain(p)),
            (Why::NotCome(lost), _) => t!("stage-lost", what = what, names = mods, lost = names(lost)),
            (Why::Problem(p), _) => t!("stage-problem", what = what, names = mods, problem = crate::ui::term::plain(p)),
            (Why::Busy(name), _) => t!("stage-busy", what = what, names = mods, name = name),
            (Why::Idle, _) => t!("stage-idle", names = mods),
        }
    }

    /// Whether the player can have it all the same: nothing is lacking but a yes to the problem.
    pub(crate) fn by_word(&self) -> bool {
        matches!(self.why, Why::Problem(_)) && !self.keys.is_empty()
    }
}

/// Among the problems a player took (`Shared::agreed`): a pack put in as its author made it. What one of its mods lacks is
/// told once it is in, as of any mod there; only one that gets in the way of the batch's updates stays out.
pub(crate) const AS_IT_IS: &str = "as it is";

/// Also among those: an update nobody asked for, and one it is to help, by their projects. With none of these in, it stays
/// out as well.
const FOR: &str = "for|";

/// Such words for the updates that go in by a study (`goes`).
pub(crate) fn helping(study: &Study, goes: impl Fn(&Up) -> bool) -> Vec<String> {
    let of = |u: &Up| study.users(&u.path).filter(|x| !x.added && goes(x)).map(|x| format!("{FOR}{}|{}", u.new.project, x.new.project)).collect::<Vec<_>>();
    study.ups.iter().filter(|u| u.added && u.fresh.is_none() && goes(u)).flat_map(of).collect()
}

/// Whether a batch goes this way: it brings mods into a game that is there. One that moves the game to another version
/// `mc` was asked about as a whole, so it does only when a mod's file in it takes the place of another.
pub(crate) fn wanted(fixes: &[Fix], mc: &str) -> bool {
    if fixes.iter().any(Fix::makes_game) {
        return false;
    }
    let moves = fixes.iter().any(|f| matches!(f, Fix::Loader { mc: to, .. } if to != mc));
    fixes.iter().any(|f| if moves { matches!(f, Fix::Update { kind: Kind::Mod, .. }) || brings(f) && replaces(f).is_some() } else { brings(f) })
}

/// Whether this fix of such a batch brings its files first.
pub(crate) fn brings(f: &Fix) -> bool {
    matches!(f, Fix::Install { .. } | Fix::Update { kind: Kind::Mod, .. } | Fix::Get { kind: Kind::Mod, .. } | Fix::Extract { kind: Kind::Mod, .. } | Fix::Foreign { kind: Kind::Mod, .. })
}

/// The version of the game the batch moves it to, and its loader's.
fn moves(job: &Job, fixes: &[Fix]) -> Option<(String, String)> {
    fixes.iter().find_map(|f| if let Fix::Loader { version, mc } = f { Some((mc.clone(), version.clone())) } else { None }).filter(|(mc, _)| *mc != job.p.mc)
}

/// What goes in and what does not.
#[derive(Default)]
pub(crate) struct Verdict {
    pub kept: Vec<(Vec<usize>, Kept)>,
    /// The rest: what each does not go in without, theirs too.
    pub needs: HashMap<usize, HashSet<usize>>,
    /// Of the mods the batch switches off: what cannot go in with them on. With none of those in, they stay on.
    pub lets_in: HashMap<usize, HashSet<usize>>,
}

impl Verdict {
    /// The fixes in bunches that have nothing to do with each other.
    pub fn bunches(&self) -> Vec<Vec<usize>> {
        let mut out: Vec<Vec<usize>> = Vec::new();
        let mut all: Vec<usize> = self.needs.keys().copied().collect();
        all.sort_unstable();
        for i in all {
            let tied = |j: &usize| self.needs[&i].contains(j) || self.needs[j].contains(&i);
            let (with, rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|b| b.iter().any(tied));
            out = rest;
            out.push(with.into_iter().flatten().chain([i]).collect());
        }
        for b in &mut out {
            // The ones the others need first.
            b.sort_by_key(|i| (self.needs[i].len(), *i));
        }
        out.sort();
        out
    }
}

/// The game as it is, read anew, with what Modrinth told of its files at the last check, and as the rest of the batch
/// leaves it: mods switched on are on.
fn now(job: &Job, fixes: &[Fix], shared: &Shared) -> Report {
    let mut r = scan::scan_local(&job.root, &job.p);
    shared.recall(&mut r.items);
    scan::relations(&mut r);
    r.issues = checks::check(&r, &HashMap::new()).0;
    let on = |p: &PathBuf| fixes.iter().any(|f| match f {
        Fix::Toggle { kind: Kind::Mod, path, on: true } => path == p,
        Fix::Enable(req) => &req.path == p,
        _ => false,
    });
    let mut changed = false;
    for it in r.items.iter_mut().filter(|it| !it.enabled && on(&it.path)) {
        (it.enabled, changed) = (true, true);
    }
    for f in fixes {
        if let Fix::Loader { version, mc } = f && *mc == r.profile.mc {
            (r.profile.loader_ver, changed) = (version.clone(), true);
        }
    }
    if changed {
        crate::game::amend::apply(&mut r);
        scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::new()).0;
    }
    r
}

/// What the files say, read whole, and what comes of them with the batch's other changes. `failed`: the fixes whose files
/// did not come.
pub(crate) fn judge(job: &Job, fixes: &[Fix], files: &[File], failed: &[usize], shared: &Shared) -> Verdict {
    let mut r = now(job, fixes, shared);
    let read = |f: &File| scan::read_file(&f.tmp, &f.new.file, job.p.reader());
    let locals: Vec<Option<Local>> = crate::net::each(files, 8, |f| (f.kind == Kind::Mod).then(|| read(f)));
    let off: Vec<(usize, PathBuf)> = fixes.iter().enumerate().filter_map(|(i, f)| match f {
        Fix::Toggle { kind: Kind::Mod, path, on: false } | Fix::Disable(path) | Fix::Backup(path) => Some((i, path.clone())),
        _ => None,
    }).collect();
    let mut out = Verdict { needs: files.iter().map(|f| (f.fix, HashSet::new())).collect(), ..Default::default() };
    if let Some((mc, loader)) = moves(job, fixes) {
        // Half a move is no game: with a file that did not come, there is none.
        if !failed.is_empty() {
            let names = failed.iter().map(|&i| shared.called(&fixes[i])).collect();
            let rest: Vec<usize> = (0..fixes.len()).filter(|i| !failed.contains(i)).collect();
            let fixes = rest.iter().map(|&i| fixes[i].clone()).collect();
            out.kept.push((rest, Kept { fixes, names: Vec::new(), why: Why::NotCome(names), keys: Vec::new() }));
            return out;
        }
        out.kept.extend(moved(shared, fixes, files, &locals, &off, &r, (mc, loader)));
        return out;
    }

    shared.offer(&mut r.items);
    let r = r;
    let mods = || files.iter().zip(&locals).filter_map(|(f, l)| Some((f, l.as_ref()?)));
    let study = |off: Vec<PathBuf>| -> Study {
        let ask = Ask {
            asked: mods().filter_map(|(f, _)| Some((f.old.clone()?, f.new.clone()))).collect(),
            coming: mods().filter(|(f, _)| f.old.is_none()).map(|(f, l)| Coming { new: f.new.clone(), read: Ok(l.clone()), title: f.name.clone(), icon: String::new(), about: String::new(), by: Vec::new() }).collect(),
            off,
            agreed: shared.agreed.iter().cloned().collect(),
            ..Default::default()
        };
        // A version that is not in the batch is only looked at, from afar.
        let read = |list: Vec<(PathBuf, Remote)>| {
            let here = |p: &PathBuf, v: &Remote| mods().find(|(f, _)| f.old.as_ref() == Some(p) && f.new.sha1 == v.sha1 && f.new.file == v.file).map(|(_, l)| l.clone());
            let (came, rest): (Vec<_>, Vec<_>) = list.into_iter().map(|(p, v)| (here(&p, &v), p, v)).partition(|(l, ..)| l.is_some());
            let rest: Vec<(PathBuf, Remote)> = rest.into_iter().map(|(_, p, v)| (p, v)).collect();
            let (mut found, lost) = if rest.is_empty() { Default::default() } else { crate::net::peeks::open(&job.root).read_for(rest, &r, None) };
            found.extend(came.into_iter().filter_map(|(l, p, _)| Some((p, l?))));
            (found, lost)
        };
        together::study(&r, &ask, together::Read::default(), read, |_| Vec::new()).1
    };
    let s = study(off.iter().map(|(_, p)| p.clone()).collect());
    let at = |f: &File| f.old.clone().unwrap_or_else(|| PathBuf::from(&f.new.file));
    let owner: HashMap<PathBuf, usize> = files.iter().map(|f| (at(f), f.fix)).collect();
    let replaced: HashSet<PathBuf> = fixes.iter().filter_map(replaces).cloned().collect();
    let lost_old: HashSet<&PathBuf> = failed.iter().filter_map(|&i| replaces(&fixes[i])).collect();
    let lost_new = failed.iter().any(|&i| replaces(&fixes[i]).is_none());

    let not_come = || Why::NotCome(failed.iter().map(|&i| shared.called(&fixes[i])).collect());
    // The updates nobody asked for, each with those of the batch it is to help. If one of these is not in it, it is in the
    // game already.
    let project = |f: &Fix| if let Fix::Update { new, .. } | Fix::Get { new, .. } = f { Some(new.project.clone()) } else { None };
    let helps: HashMap<usize, Vec<usize>> = files.iter().filter(|f| f.old.is_some()).filter_map(|f| {
        let whom = shared.agreed.iter().filter_map(|a| a.strip_prefix(FOR)?.split_once('|')).filter(|(x, _)| *x == f.new.project);
        let users: Vec<usize> = whom.map(|(_, id)| fixes.iter().position(|x| project(x).as_deref() == Some(id))).collect::<Option<_>>()?;
        (!users.is_empty()).then_some((f.fix, users))
    }).collect();

    let as_it_is = job.p.server() || shared.agreed.iter().any(|a| a == AS_IT_IS);
    let mut held: HashMap<usize, (Why, Vec<String>)> = HashMap::new();
    for f in files {
        let Some(up) = s.up(&at(f)) else { continue };
        let Some(needs) = out.needs.get_mut(&f.fix) else { continue };
        needs.extend(up.with.iter().filter_map(|p| owner.get(p)).filter(|j| **j != f.fix));
        if up.why.is_none() || as_it_is && f.old.is_none() && !up.stops.iter().flat_map(|s| &s.on).any(|p| replaced.contains(p)) {
            continue;
        }
        let lost = |s: &Stop| s.lacks && lost_new || s.on.iter().any(|p| lost_old.contains(p));
        let Some(first) = up.stops.first() else { continue };
        let lost = up.stops.iter().any(lost);
        let because = |s: &Stop| if lost { not_come() } else { Why::Problem(s.text.clone()) };
        // One that calls what only another's new version has can go in without it if the player takes that: what is wrong
        // with the other is not its own.
        let own = matches!(up.why, Some(together::Why::Needs(_))) && first.key.starts_with("early|");
        let keys: Vec<String> = up.stops.iter().take(if own { 1 } else { usize::MAX }).map(|s| s.key.clone()).collect();
        // One of two new files calls what the other has no more: they were to go in together, and neither does.
        for s in up.stops.iter().filter(|s| s.key.starts_with("gone|")) {
            for i in s.on.iter().filter_map(|p| owner.get(p)).filter(|i| **i != f.fix) {
                held.entry(*i).or_insert((because(s), vec![s.key.clone()]));
            }
        }
        held.entry(f.fix).or_insert((because(first), keys));
    }
    // What needs one that stays out stays out too, and what comes only for those.
    loop {
        let more: Vec<(usize, (Why, Vec<String>))> = out.needs.iter().filter(|(i, _)| !held.contains_key(i)).filter_map(|(&i, needs)| {
            let because = needs.iter().find(|j| held.contains_key(j)).copied();
            let users = || out.needs.iter().filter(|(_, n)| n.contains(&i)).map(|(j, _)| *j);
            let idle = || matches!(fixes[i], Fix::Get { .. }).then(|| users().next().filter(|_| users().all(|j| held.contains_key(&j)))).flatten();
            if let Some(j) = because.or_else(idle) {
                return Some((i, held[&j].clone()));
            }
            let whom = helps.get(&i).filter(|whom| whom.iter().chain(&users().collect::<Vec<_>>()).all(|j| held.contains_key(j) || failed.contains(j)))?;
            Some((i, whom.iter().find_map(|j| held.get(j)).cloned().unwrap_or_else(|| (not_come(), Vec::new()))))
        }).collect();
        if more.is_empty() {
            break;
        }
        held.extend(more);
    }
    // A mod switched off to let updates in: which ones.
    if !off.is_empty() {
        for (k, _) in off.iter().filter(|(k, _)| matches!(fixes[*k], Fix::Toggle { .. })) {
            let on = study(off.iter().filter(|(j, _)| j != k).map(|(_, p)| p.clone()).collect());
            let free = |s: &Study, f: &File| s.up(&at(f)).is_some_and(|u| u.why.is_none());
            let mut lets: HashSet<usize> = files.iter().filter(|f| free(&s, f) && !free(&on, f)).map(|f| f.fix).collect();
            // Something did not come, and what is wrong with the game now is not what it is switched off for: it was to
            // let that in.
            let own = r.issues.iter().any(|i| i.fix.as_ref().is_some_and(|(_, f)| *f == fixes[*k]));
            if lets.is_empty() && !own {
                lets.extend(failed);
            }
            if !lets.is_empty() {
                out.lets_in.insert(*k, lets);
            }
        }
    }
    let mut order: Vec<usize> = held.keys().copied().collect();
    order.sort_unstable();
    for i in order {
        out.needs.remove(&i);
        let (why, keys) = held[&i].clone();
        let names: Vec<String> = files.iter().filter(|f| f.fix == i).map(|f| f.name.clone()).collect();
        match out.kept.iter_mut().find(|(_, k)| k.why == why) {
            Some((at, k)) => {
                at.push(i);
                k.fixes.push(fixes[i].clone());
                k.names.extend(names);
                k.keys.extend(keys.into_iter().filter(|x| !k.keys.contains(x)).collect::<Vec<_>>());
            }
            None => out.kept.push((vec![i], Kept { fixes: vec![fixes[i].clone()], names, why, keys })),
        }
    }
    out
}

/// The file of the game a fix puts another in the place of.
fn replaces(f: &Fix) -> Option<&PathBuf> {
    match f {
        Fix::Update { old, .. } | Fix::Extract { old: Some(old), .. } | Fix::Foreign { old: Some(old), .. } => Some(old),
        _ => None,
    }
}

/// A move to another version of the game goes whole or not at all: the game as it will be, against what the question
/// before it told (`Shared::agreed`) and what is wrong with the game already.
fn moved(shared: &Shared, fixes: &[Fix], files: &[File], locals: &[Option<Local>], off: &[(usize, PathBuf)], r: &Report, (mc, loader): (String, String)) -> Option<(Vec<usize>, Kept)> {
    let mods = || files.iter().zip(locals).filter_map(|(f, l)| Some((f, l.as_ref()?)));
    let ups: Vec<(PathBuf, Remote, Local)> = mods().filter_map(|(f, l)| Some((f.old.clone()?, f.new.clone(), l.clone()))).collect();
    let then = checks::moved(r, &mc, &loader, &ups, &off.iter().map(|(_, p)| p.clone()).collect::<Vec<_>>());
    let ask = Ask {
        coming: mods().filter(|(f, _)| f.old.is_none()).map(|(f, l)| Coming { new: f.new.clone(), read: Ok(l.clone()), title: f.name.clone(), icon: String::new(), about: String::new(), by: Vec::new() }).collect(),
        agreed: shared.agreed.iter().cloned().chain(r.issues.iter().map(|i| checks::key(i, |k| r.items[k].id()))).collect(),
        whole: true,
        ..Default::default()
    };
    let s = together::study(&then, &ask, together::Read::default(), |_| Default::default(), |_| Vec::new()).1;
    let first = s.rest.first()?;
    let keys = s.rest.iter().map(|(_, stop)| stop.key.clone()).collect();
    Some(((0..fixes.len()).collect(), Kept { fixes: fixes.to_vec(), names: Vec::new(), why: Why::Problem(first.1.text.clone()), keys }))
}

/// The files of one bunch put in, the ones the others need first (`Verdict::bunches`). When one does not go, those that
/// do not work without it come out again, and the game has them as they were. `step`: called after each file, with all
/// the steps so far, to be written down. Gives how each fix went, by its place in the batch.
pub(crate) fn put(job: &Job, files: &[File], bunch: &[usize], needs: &HashMap<usize, HashSet<usize>>, shared: &Shared, mut step: impl FnMut(Vec<changes::Undo>)) -> Vec<(usize, Result<String, Failed>)> {
    let mut placed: Vec<(usize, Vec<changes::Undo>)> = Vec::new();
    let mut out: Vec<(usize, Result<String, Failed>)> = Vec::new();
    for &i in bunch {
        // One it needs did not go in.
        if let Some(&(j, _)) = out.iter().find(|(j, went)| went.is_err() && needs[&i].contains(j)) {
            out.push((i, Err(Failed::With(j))));
            continue;
        }
        let mut said = String::new();
        let mut went = Ok(());
        for f in files.iter().filter(|f| f.fix == i) {
            let done = match &f.old {
                Some(old) => apply::swap(&job.root, f.kind, old, &f.tmp, &f.new.file, f.from.as_ref(), &job.stamp),
                None => shared.place(&job.root, f.kind, &f.tmp, (&f.new.file, &f.name), f.from.as_ref(), &job.stamp).map(|d| d.steps),
            };
            match done {
                Ok(steps) => {
                    placed.push((i, steps));
                    step(placed.iter().flat_map(|(_, s)| s.clone()).collect());
                    said.extend(f.said.clone());
                }
                Err(e) => {
                    went = Err(e);
                    break;
                }
            }
        }
        let Err(e) = went else {
            out.push((i, Ok(said)));
            continue;
        };
        out.push((i, Err(Failed::Own(e))));
        // Out again: its own files that went, and those of the fixes in already that need it.
        let back = |k: usize| k == i || needs[&k].contains(&i);
        let mut stuck = None;
        for at in (0..placed.len()).rev().filter(|&at| back(placed[at].0)).collect::<Vec<_>>() {
            let (k, steps) = placed.remove(at);
            match changes::take_back(&job.root, &job.stamp, &steps) {
                Ok(()) => {}
                // It stays, and the history can still bring it back.
                Err(e) => {
                    placed.insert(at, (k, steps));
                    stuck = Some((k, e));
                }
            }
        }
        for (k, went) in out.iter_mut().filter(|(k, _)| *k != i && back(*k)) {
            *went = match &stuck {
                Some((s, e)) if s == k => Err(Failed::Own(e.clone())),
                _ => Err(Failed::With(i)),
            };
        }
        step(placed.iter().flat_map(|(_, s)| s.clone()).collect());
    }
    out
}

/// Why a fix of a bunch is not in.
#[derive(Debug, PartialEq)]
pub(crate) enum Failed {
    Own(String),
    With(usize), // it goes only with this one
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::{Help, Ran, Watch, run};
    use crate::game::model::Profile;
    use std::io::{Cursor, Write};
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    /// A mod's jar, with other jars inside.
    fn jar(id: &str, ver: &str, more: &str, inside: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let packed: Vec<String> = inside.iter().map(|(n, _)| format!(r#"{{"file":"META-INF/jars/{n}"}}"#)).collect();
        z.start_file("fabric.mod.json", zip::write::SimpleFileOptions::default()).unwrap();
        write!(z, r#"{{"schemaVersion":1,"id":"{id}","name":"{id}","version":"{ver}","jars":[{}]{more}}}"#, packed.join(",")).unwrap();
        for (n, b) in inside {
            z.start_file(format!("META-INF/jars/{n}"), zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    fn sha(b: &[u8]) -> String {
        use sha1::{Digest, Sha1};
        Sha1::digest(b).iter().map(|x| format!("{x:02x}")).collect()
    }

    struct Game(PathBuf);

    impl Game {
        fn new(name: &str, mods: &[(&str, Vec<u8>)]) -> Game {
            let root = crate::testkit::temp(name);
            std::fs::create_dir_all(root.join("mods")).unwrap();
            std::fs::create_dir_all(apply::downloads(&root)).unwrap();
            for (n, b) in mods {
                std::fs::write(root.join("mods").join(n), b).unwrap();
            }
            Game(root)
        }

        /// A new file as Modrinth has it; one that `comes` is on the disk already, whole, as after a try before.
        fn new_file(&self, file: &str, b: &[u8], comes: bool) -> Remote {
            let sha1 = sha(b);
            if comes {
                std::fs::write(apply::downloads(&self.0).join(format!("{sha1}.part")), b).unwrap();
            }
            let url = if comes { "https://cdn.modrinth.com/data/x" } else { "https://example.com/x" };
            Remote { project: file.split('-').next().unwrap_or(file).into(), version: "2".into(), file: file.into(), url: url.into(), sha1, size: b.len() as u64, ..Default::default() }
        }

        fn up(&self, old: &str, new: Remote) -> Fix {
            Fix::Update { kind: Kind::Mod, old: self.0.join("mods").join(old), new }
        }

        fn job(&self, stamp: &str, fixes: &[Fix]) -> Job {
            let p = Profile { mc: "26.3".into(), ..crate::testkit::fabric_game() };
            Job { root: self.0.clone(), p, stamp: stamp.into(), what: changes::What::Change, fixes: fixes.to_vec() }
        }

        fn go(&self, stamp: &str, fixes: &[Fix], shared: Shared) -> (Ran, Vec<(Fix, bool)>) {
            let told = Mutex::new(Vec::new());
            let shared = shared.knowing(HashMap::from([("wunderlib".to_string(), "WunderLib".to_string())])); // Modrinth is not asked
            let ran = run(&self.job(stamp, fixes), &shared, &|f, r| told.lock().unwrap().push((f.clone(), r.is_ok())));
            (ran, told.into_inner().unwrap())
        }

        fn mods(&self) -> Vec<String> {
            crate::testkit::names(&self.0.join("mods"))
        }
    }

    impl Drop for Game {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The owner's game, small: a library was inside another one, and is a mod of its own now.
    fn library(name: &str) -> Game {
        let end = r#","depends":{"wunderlib":"*"}"#;
        Game::new(name, &[
            ("wover-1.jar", jar("wover", "1", "", &[("w.jar", jar("wunderlib", "1", "", &[]))])),
            ("end-1.jar", jar("end", "1", end, &[])),
            ("solo-1.jar", jar("solo", "1", "", &[])),
        ])
    }

    fn batch(g: &Game, lib_comes: bool) -> Vec<Fix> {
        let end = r#","depends":{"wunderlib":">=2","wover":">=2"}"#;
        vec![
            g.up("wover-1.jar", g.new_file("wover-2.jar", &jar("wover", "2", "", &[]), true)),
            g.up("end-1.jar", g.new_file("end-2.jar", &jar("end", "2", end, &[]), true)),
            g.up("solo-1.jar", g.new_file("solo-2.jar", &jar("solo", "2", "", &[]), true)),
            Fix::Get { kind: Kind::Mod, new: g.new_file("wunderlib-2.jar", &jar("wunderlib", "2", r#","breaks":{"wover":"<2"}"#, &[]), lib_comes) },
        ]
    }

    #[test]
    fn a_bunch_goes_in_together_and_comes_back_together() {
        let g = library("stage-library-0");
        let (ran, told) = g.go("a", &batch(&g, true), Shared::default());
        assert_eq!((ran.failed, ran.kept.len(), told.len()), (0, 0, 4), "{:?}", ran.kept);
        assert_eq!(g.mods(), ["end-2.jar", "solo-2.jar", "wover-2.jar", "wunderlib-2.jar"]);
        let back = changes::backup_dir(&g.0).join("a");
        assert!(changes::left_over(&g.0).is_none(), "nothing left to do");
        let (ran, _) = g.go("b", &[Fix::Restore(back)], Shared::default());
        assert_eq!(ran.failed, 0);
        assert_eq!(g.mods(), ["end-1.jar", "solo-1.jar", "wover-1.jar"], "one way back for all");
    }

    /// The new map has not got what the new mod beside it calls, which is seen only in the files: neither goes in. That the
    /// player takes it, they do.
    #[test]
    fn two_new_files_that_do_not_go_together() {
        let made = |id: &str, v: &str, needs: &str, has: &[&str], names: &[&str]| crate::testkit::coded(&format!(r#"{{"id":"{id}","name":"{id}","version":"{v}"{needs}}}"#), has, names, &[]);
        let needs = r#","depends":{"map":"*"}"#;
        let g = Game::new("stage-classes", &[
            ("map-1.jar", made("map", "1", "", &["map/main/Map", "map/api/Pin"], &[])),
            ("pins-1.jar", made("pins", "1", needs, &["pins/main/Pins"], &["map/api/Pin"])),
            ("solo-1.jar", jar("solo", "1", "", &[])),
        ]);
        let map = g.up("map-1.jar", g.new_file("map-2.jar", &made("map", "2", "", &["map/main/Map", "map/new/Pin"], &[]), true));
        let pins = |v: &str, calls: &str| g.up("pins-1.jar", g.new_file(&format!("pins-{v}.jar"), &made("pins", v, needs, &["pins/main/Pins"], &[calls]), true));
        let solo = g.up("solo-1.jar", g.new_file("solo-2.jar", &jar("solo", "2", "", &[]), true));
        let (ran, _) = g.go("a", &[map.clone(), pins("2", "map/api/Pin"), solo], Shared::default());
        assert_eq!((g.mods(), ran.kept.len()), (vec!["map-1.jar".to_string(), "pins-1.jar".into(), "solo-2.jar".into()], 1), "{:?}", ran.kept);
        assert_eq!(ran.kept[0].names, ["map-1.jar", "pins-1.jar"]);
        assert!(ran.kept[0].keys.iter().any(|k| k == "gone|pins|map"), "{:?}", ran.kept[0].keys);
        // The map by itself does not go in either; with a version of the other that calls the new part, both do.
        let (ran, _) = g.go("b", std::slice::from_ref(&map), Shared::default());
        assert_eq!((ran.kept.len(), g.mods()[0].as_str()), (1, "map-1.jar"));
        let (ran, _) = g.go("c", &[map, pins("3", "map/new/Pin")], Shared::default());
        assert_eq!((g.mods(), ran.kept.len()), (vec!["map-2.jar".to_string(), "pins-3.jar".into(), "solo-2.jar".into()], 0), "{:?}", ran.kept);
    }

    /// The new pins call what only the new map has, the new roads what only the old one has: none goes in, each for its own
    /// reason. Of the pins alone it is known by the version of the map that is out, if one is.
    #[test]
    fn a_new_file_that_calls_what_is_not_there_yet() {
        let made = |id: &str, v: &str, link: &str, has: &[&str], names: &[&str]| {
            let needs = if link.is_empty() { String::new() } else { format!(r#","{link}":{{"map":"*"}}"#) };
            crate::testkit::coded(&format!(r#"{{"id":"{id}","name":"{id}","version":"{v}"{needs}}}"#), has, names, &[])
        };
        // Bytes no other test has: what is known of a file is kept by its sum.
        let (old, new) = (made("map", "1", "", &["map/main/Atlas", "map/api/Pin"], &[]), made("map", "2", "", &["map/main/Atlas", "map/new/Pin"], &[]));
        let game = |name: &str, link: &str| Game::new(name, &[
            ("map-1.jar", old.clone()),
            ("pins-1.jar", made("pins", "1", link, &["pins/main/Pins"], &["map/main/Atlas"])),
            ("roads-1.jar", made("roads", "1", "depends", &["roads/main/Roads"], &["map/api/Pin"])),
        ]);
        let pins = |g: &Game, link: &str| g.up("pins-1.jar", g.new_file("pins-2.jar", &made("pins", "2", link, &["pins/main/Pins"], &["map/main/Atlas", "map/new/Pin"]), true));
        let map = |g: &Game| g.new_file("map-2.jar", &new, true);
        let g = game("stage-early", "depends");
        let roads = g.up("roads-1.jar", g.new_file("roads-2.jar", &made("roads", "2", "depends", &["roads/main/Roads"], &["map/api/Pin", "map/main/Atlas"]), true));
        let (ran, _) = g.go("a", &[g.up("map-1.jar", map(&g)), pins(&g, "depends"), roads], Shared::default());
        assert_eq!(g.mods(), ["map-1.jar", "pins-1.jar", "roads-1.jar"]);
        let mut told: Vec<(Vec<String>, String)> = ran.kept.iter().map(|k| (k.names.clone(), if let Why::Problem(p) = &k.why { p.clone() } else { String::new() })).collect();
        told.sort();
        let gone = |name: &str, new: &str, sure: i64| t!("scan-gone", sure = sure, name = name, version = "2", other = "map", new = new);
        assert_eq!(told, [(vec!["map-1.jar".to_string(), "roads-1.jar".into()], gone("roads", "2", 1)), (vec!["pins-1.jar".into()], gone("pins", "1", 1))]);
        let own = ran.kept.iter().find(|k| k.names == ["pins-1.jar"]).unwrap();
        assert_eq!(own.keys, ["early|pins|map"]);

        // Alone: with the version that is out, as the last check told of it.
        let known = |g: &Game| {
            let path = g.0.join("mods/map-1.jar");
            let v = map(g);
            let mut l = Local { classes: Some(String::new()), ..Default::default() };
            crate::game::jar::read_mod(&mut zip::ZipArchive::new(std::io::Cursor::new(&new)).unwrap(), &mut l, 0, 1 << 20, "fabric");
            crate::net::peeks::fake::add(&v.sha1, l, 9);
            let current = Some(Remote { version: "1".into(), sha1: sha(&old), ..v.clone() });
            Shared::of(&[crate::game::model::Item { current, update: Some(v), ..crate::testkit::item(&path.to_string_lossy(), scan::read_file(&path, "", "fabric")) }])
        };
        let (ran, _) = g.go("b", &[pins(&g, "depends")], known(&g));
        assert!(ran.kept.len() == 1 && ran.kept[0].why == Why::Problem(gone("pins", "1", 1)) && g.mods()[1] == "pins-1.jar", "{:?}", ran.kept);
        // The player takes it; and where nobody knows of a newer map, nothing is said.
        let mut taken = known(&g);
        taken.agreed = ran.kept[0].keys.clone();
        let (ran, _) = g.go("c", &[pins(&g, "depends")], taken);
        assert!(ran.kept.is_empty() && g.mods()[1] == "pins-2.jar", "{:?}", ran.kept);
        let g = game("stage-early-unknown", "depends");
        let (ran, _) = g.go("a", &[pins(&g, "depends")], Shared::default());
        assert!(ran.kept.is_empty() && g.mods()[1] == "pins-2.jar", "{:?}", ran.kept);
        // Pins that can do without the map go in.
        let g = game("stage-early-likes", "suggests");
        let (ran, _) = g.go("a", &[pins(&g, "suggests")], known(&g));
        assert!(ran.kept.is_empty() && g.mods()[1] == "pins-2.jar", "{:?}", ran.kept);
    }

    /// An update that is only in the batch for the sake of another stays out with it, whatever keeps that one out; one the
    /// player asked for goes in.
    #[test]
    fn what_came_for_another_stays_with_it() {
        let needs = r#","depends":{"nolib":"*"}"#;
        let game = |name: &str| Game::new(name, &[("lib-1.jar", jar("lib", "1", "", &[])), ("app-1.jar", jar("app", "1", "", &[]))]);
        let fixes = |g: &Game, comes: bool| [g.up("lib-1.jar", g.new_file("lib-2.jar", &jar("lib", "2", "", &[]), true)), g.up("app-1.jar", g.new_file("app-2.jar", &jar("app", "2", needs, &[]), comes))];
        let helps = |of: &str| {
            let mut s = Shared::default();
            s.agreed = vec![format!("{FOR}lib|{of}")];
            s
        };
        let g = game("stage-helps");
        let (ran, _) = g.go("a", &fixes(&g, true), helps("app"));
        assert_eq!((g.mods(), ran.kept.len()), (vec!["app-1.jar".to_string(), "lib-1.jar".into()], 1), "{:?}", ran.kept);
        assert!(ran.kept[0].names.len() == 2 && ran.kept[0].by_word(), "{:?}", ran.kept);
        let (ran, _) = g.go("b", &fixes(&g, false), helps("app"));
        assert_eq!((g.mods()[1].as_str(), &ran.kept[0].why), ("lib-1.jar", &Why::NotCome(vec!["app-1.jar".into()])));
        // Not only for that one: what else it was for is in already.
        let (ran, _) = g.go("c", &fixes(&g, true), helps("other"));
        assert_eq!((g.mods(), ran.kept.len()), (vec!["app-1.jar".to_string(), "lib-2.jar".into()], 1), "{:?}", ran.kept);
        let g = game("stage-asked");
        g.go("a", &fixes(&g, true), Shared::default());
        assert_eq!(g.mods(), ["app-1.jar", "lib-2.jar"]);
    }

    /// One of them did not come: those it holds together stay as they were, and the one that has nothing to do with it goes.
    #[test]
    fn a_file_that_does_not_come_leaves_its_bunch() {
        let g = library("stage-library-1");
        let fixes = batch(&g, false);
        let (ran, told) = g.go("a", &fixes, Shared::default());
        assert_eq!(g.mods(), ["end-1.jar", "solo-2.jar", "wover-1.jar"]);
        assert_eq!(ran.failed, 3);
        assert_eq!(told.iter().filter(|(_, ok)| !ok).map(|(f, _)| f).collect::<Vec<_>>(), [&fixes[3]], "the file that did not come has its own line");
        let [k] = ran.kept.as_slice() else { panic!("{:?}", ran.kept) };
        assert_eq!((k.names.as_slice(), &k.why), (&["wover-1.jar".to_string(), "end-1.jar".into()][..], &Why::NotCome(vec!["WunderLib".into()])));
        assert!(!k.by_word());
    }

    /// The window was told the library is still inside (or could not know): the file itself says otherwise. Nothing of it
    /// goes in, until the player takes the problem.
    #[test]
    fn the_file_is_not_as_it_was_described() {
        let g = library("stage-library-2");
        let fixes = [batch(&g, true).remove(0), batch(&g, true).remove(2)];
        let (ran, _) = g.go("a", &fixes, Shared::default());
        assert_eq!(g.mods(), ["end-1.jar", "solo-2.jar", "wover-1.jar"]);
        let [k] = ran.kept.as_slice() else { panic!("{:?}", ran.kept) };
        assert!(k.by_word() && matches!(&k.why, Why::Problem(p) if p.contains("wunderlib")), "{k:?}");
        assert_eq!(k.keys, ["missing|end|wunderlib"]);
        let mut agreed = Shared::default();
        agreed.agreed = k.keys.clone();
        let (ran, _) = g.go("b", &fixes[..1], agreed);
        assert_eq!((ran.failed, ran.kept.len()), (0, 0));
        assert_eq!(g.mods(), ["end-1.jar", "solo-2.jar", "wover-2.jar"]);
    }

    /// Two that need each other, and the second cannot be put in: the first comes out again, and nothing is left behind.
    #[test]
    fn a_file_that_cannot_go_in_takes_its_bunch_out() {
        let g = Game::new("stage-busy", &[("a-1.jar", jar("a", "1", "", &[])), ("b-1.jar", jar("b", "1", "", &[]))]);
        let was = std::fs::read(g.0.join("mods/a-1.jar")).unwrap();
        let file = |fix: usize, id: &str, there: bool| {
            let tmp = apply::downloads(&g.0).join(format!("{id}.part"));
            if there {
                std::fs::write(&tmp, jar(id, "2", "", &[])).unwrap();
            }
            File { fix, kind: Kind::Mod, old: Some(g.0.join("mods").join(format!("{id}-1.jar"))), new: Remote { file: format!("{id}-2.jar"), ..Default::default() }, name: id.into(), tmp, from: None, said: None }
        };
        let files = [file(0, "a", true), file(1, "b", false)];
        let needs = HashMap::from([(0, HashSet::from([1])), (1, HashSet::from([0]))]);
        let mut steps = Vec::new();
        let went = put(&g.job("a", &[]), &files, &[0, 1], &needs, &Shared::default(), |s| steps.push(s.len()));
        assert!(matches!(went.as_slice(), [(0, Err(Failed::With(1))), (1, Err(Failed::Own(_)))]), "{went:?}");
        assert_eq!(steps, [1, 0], "written down after each");
        assert_eq!(g.mods(), ["a-1.jar", "b-1.jar"]);
        assert_eq!(std::fs::read(g.0.join("mods/a-1.jar")).unwrap(), was);
        let left = |d: &Path| std::fs::read_dir(d).map_or(0, |l| l.count());
        assert_eq!(left(&changes::backup_dir(&g.0).join("a.back")), 0);
    }

    /// «Пауза» or closing while the files come: nothing is in the game, and all of it is offered again.
    #[test]
    fn stopped_before_the_first_change() {
        struct Stop(Mutex<bool>);
        impl Watch for Stop {
            fn coming(&self, _: &str, _: &str, _: u64, _: u64) {}
            fn failed(&self, _: &str, _: &str, _: &str, _: Help) {}
            fn stopped(&self) -> bool {
                *self.0.lock().unwrap()
            }
            fn wait_online(&self) -> bool {
                false
            }
            // The files have come: it is stopped as it waits for the game to close.
            fn hold(&self) {
                *self.0.lock().unwrap() = true;
            }
            fn launcher(&self) {}
        }
        let g = library("stage-library-3");
        let fixes = batch(&g, true);
        let (ran, told) = g.go("a", &fixes, Shared::default().watched(Arc::new(Stop(Mutex::new(false)))));
        assert_eq!((ran.changed, ran.failed, told.len(), ran.kept.len()), (false, 0, 0, 0));
        assert_eq!(g.mods(), ["end-1.jar", "solo-1.jar", "wover-1.jar"]);
        // Cut off by force there, the journal has all of it: the same as is written before the files come.
        let (ran, _) = g.go("b", &fixes, Shared::default());
        assert_eq!((ran.failed, g.mods().len()), (0, 4), "the files that came are taken from the disk");
    }

    /// New mods alone: one is not put in without the library that did not come, or that it turns out to need, unless the
    /// player takes it; of a pack, as it is.
    #[test]
    fn a_new_mod_lacks_something() {
        let g = library("stage-new");
        let get = |file: &str, b: Vec<u8>, comes| Fix::Get { kind: Kind::Mod, new: g.new_file(file, &b, comes) };
        let jei = || get("jei-1.jar", jar("jei", "1", r#","depends":{"mezz":"*"}"#, &[]), true);
        let all = [jei(), get("mezz-1.jar", jar("mezz", "1", "", &[]), false), get("jade-1.jar", jar("jade", "1", "", &[]), true)];
        let (ran, _) = g.go("a", &all, Shared::default());
        assert_eq!(g.mods(), ["end-1.jar", "jade-1.jar", "solo-1.jar", "wover-1.jar"]);
        assert!(matches!(&ran.kept[..], [k] if matches!(k.why, Why::NotCome(_)) && k.fixes.len() == 1), "{:?}", ran.kept);
        let (ran, _) = g.go("b", &[jei()], Shared::default());
        assert_eq!((ran.kept[0].keys.as_slice(), ran.kept[0].by_word(), g.mods().len()), (&["missing|jei|mezz".to_string()][..], true, 4));
        for (stamp, agreed) in [("c", ran.kept[0].keys[0].as_str()), ("d", AS_IT_IS)] {
            let mut shared = Shared::default();
            shared.agreed = vec![agreed.into()];
            let (ran, _) = g.go(stamp, &[jei()], shared);
            assert_eq!((ran.failed, g.mods().len()), (0, 5), "{agreed}");
            std::fs::remove_file(g.0.join("mods/jei-1.jar")).unwrap();
        }
    }

    /// A mod is switched off only to let an update in, and that one does not come: it stays on.
    #[test]
    fn nothing_is_switched_off_for_nothing() {
        let g = Game::new("stage-idle", &[("a-1.jar", jar("a", "1", "", &[])), ("old-1.jar", jar("old", "1", r#","breaks":{"a":">=2"}"#, &[]))]);
        let off = Fix::Toggle { kind: Kind::Mod, path: g.0.join("mods/old-1.jar"), on: false };
        let new = |comes| g.new_file("a-2.jar", &jar("a", "2", "", &[]), comes);
        let (ran, _) = g.go("a", &[g.up("a-1.jar", new(false)), off.clone()], Shared::default());
        assert_eq!(g.mods(), ["a-1.jar", "old-1.jar"]);
        assert_eq!(ran.kept.iter().map(|k| k.why.clone()).collect::<Vec<_>>(), [Why::Idle]);
        let (ran, _) = g.go("b", &[g.up("a-1.jar", new(true)), off], Shared::default());
        assert_eq!((ran.failed, g.mods()), (0, vec!["a-2.jar".to_string(), "old-1.jar.disabled".into()]), "{:?}", ran.kept);
    }

    /// A move to another version of the game with a file that did not come: the loader is not even tried.
    #[test]
    fn a_move_is_whole_or_none() {
        let g = library("stage-library-4");
        let mut fixes = batch(&g, false);
        fixes.push(Fix::Loader { version: "1".into(), mc: "26.4".into() });
        let (ran, told) = g.go("a", &fixes, Shared::default());
        assert_eq!((ran.changed, ran.failed, told.len()), (false, 5, 1));
        assert_eq!(g.mods(), ["end-1.jar", "solo-1.jar", "wover-1.jar"]);
        assert!(matches!(&ran.kept[0].why, Why::NotCome(l) if l.len() == 1) && ran.kept[0].names.is_empty());
        // All came, and one is not made for that game: said, and nothing is done.
        let new = g.new_file("solo-2.jar", &jar("solo", "2", r#","depends":{"minecraft":"26.3"}"#, &[]), true);
        let (ran, told) = g.go("b", &[g.up("solo-1.jar", new), fixes.pop().unwrap()], Shared::default());
        assert_eq!((ran.changed, told.len(), ran.kept[0].keys.as_slice()), (false, 0, &["version|solo|minecraft".to_string()][..]));
    }
}
