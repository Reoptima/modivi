//! What «Поставить» would put in, worked out before anything is downloaded: the files that come, by the mods' pages on
//! Modrinth, and what becomes of the game with them, by the mods' own files (`game::together`, as for updates). So an
//! update a new mod needs is not told apart from what that update would break, and a mod here is never offered to go.

use super::model::{Item, Kind, Remote, Report};
use super::together::{self, Ask, Coming, Found, Lack, Read, Study};
use crate::apply::Fix;
use crate::net::modrinth::{self, Face, Lost, Peeked};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// What is to go in: projects of one kind, each in the version picked, if one is; none of those in `have` again.
#[derive(Clone)]
pub(crate) struct Order {
    pub kind: Kind,
    pub projects: Vec<(String, Option<String>)>,
    pub have: Vec<String>,
}

/// The files that would come.
#[derive(Clone, Default)]
pub(crate) struct Plan {
    pub coming: Vec<Coming>,          // the mods, read
    pub instead: Vec<(PathBuf, Remote)>, // of those that are only needed: a mod here Modrinth does not know the file of, and the one it has
    pub plain: Vec<(Kind, Remote)>, // resource packs and shaders: they break no mod
    pub faces: HashMap<String, Face>, // the projects' names and pictures
    pub lost: Vec<Lost>,              // what they ask for and Modrinth does not have, or did not tell of
    pub failed: Vec<(String, String)>, // of several projects: those there is nothing of, and why
}

impl Plan {
    /// These files with every update there is, to be taken only where they do not go in without it.
    pub(crate) fn ask(&self, r: &Report) -> Ask {
        Ask { coming: self.coming.clone(), more: updates(&r.items).chain(self.instead.iter().cloned()).collect(), ..Default::default() }
    }
}

/// Asks Modrinth for the files, and reads the mods among them (`read`) without downloading them whole.
pub(crate) fn plan(r: &Report, order: &Order, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked) -> Result<Plan, String> {
    let mut out = Plan::default();
    let mut mods = Vec::new();
    for (project, version) in &order.projects {
        // Each leaves the others to their own turn.
        let others = order.projects.iter().map(|(p, _)| p).filter(|p| *p != project);
        let have: Vec<String> = order.have.iter().chain(others).cloned().collect();
        let (got, lost) = match modrinth::install_plan(project, order.kind, &r.profile, &have, &r.channel, version.as_deref()) {
            Ok(found) => found,
            Err(e) if order.projects.len() == 1 => return Err(e),
            Err(e) => {
                out.failed.push((project.clone(), e));
                continue;
            }
        };
        for (kind, f) in got {
            let list = if kind == Kind::Mod { &mut mods } else { &mut out.plain };
            // A mod two of them need comes once.
            if !list.iter().any(|(_, x)| x.project == f.project) {
                list.push((kind, f));
            }
        }
        out.lost.extend(lost);
    }
    let ids: Vec<&str> = mods.iter().chain(&out.plain).map(|(_, f)| f.project.as_str()).chain(out.lost.iter().map(|l| l.project.as_str())).chain(out.failed.iter().map(|(p, _)| p.as_str())).collect();
    out.faces = modrinth::faces(&ids);
    let (found, failed) = read(mods.iter().map(|(_, f)| (f.file.clone().into(), f.clone())).collect());
    let said = |f: &str| {
        let own = |p: &PathBuf| p == Path::new(f);
        let ok = found.iter().find(|(p, _)| own(p)).map(|(_, l)| l.clone());
        ok.ok_or_else(|| failed.iter().find(|(p, _)| own(p)).map(|(_, e)| e.clone()).unwrap_or_default())
    };
    let asked = |id: &String| order.projects.iter().any(|(p, _)| p == id);
    out.coming = mods.iter().map(|(_, f)| {
        let face = out.faces.get(&f.project).cloned().unwrap_or_default();
        let by = mods.iter().map(|(_, x)| x).filter(|x| x.project != f.project && x.required.contains(&f.project) && !asked(&f.project)).map(|x| x.project.clone()).collect();
        Coming { new: f.clone(), read: said(&f.file), title: if face.title.is_empty() { f.file.clone() } else { face.title }, icon: face.icon, about: face.about, by }
    }).collect();
    // What is needed and is here does not come beside it: where it is too old, it is replaced.
    let here = |c: &Coming| r.items.iter().find(|it| it.kind == Kind::Mod && it.enabled && !c.by.is_empty() && c.read.as_ref().is_ok_and(|l| !l.id.is_empty() && l.id == it.local.id));
    // A pinned one stays as it is.
    out.instead = out.coming.iter().filter_map(|c| Some((here(c).filter(|it| !super::care::pinned(r, it))?.path.clone(), c.new.clone()))).collect();
    out.coming.retain(|c| here(c).is_none());
    Ok(out)
}

/// The updates there are for the mods here.
pub(crate) fn updates(items: &[Item]) -> impl Iterator<Item = (PathBuf, Remote)> {
    items.iter().filter(|it| it.kind == Kind::Mod && it.enabled).filter_map(|it| Some((it.path.clone(), it.update.clone()?)))
}

/// Not all of what is asked for simply goes in: something here would have to change, or it does not go in at all.
pub(crate) fn changes(s: &Study, loader: &Option<Loader>) -> bool {
    loader.is_some() || s.ups.iter().any(|u| u.why.is_some() || u.fresh.is_none())
}

/// How many other versions are looked at, how many of them are read at once, and for how many of those that look right
/// Modrinth is asked what they need.
const OTHERS: usize = 24;
const AT_ONCE: usize = 6;
const TRIES: usize = 4;

/// Another version of the mod asked for that goes in with everything here left as it is: the newest of `list` (newest
/// first) that does. For the player who wants the new mod and not the updates it brings, and for mods that are pinned.
/// `shown`: the version that does not. Also how many were looked at.
pub(crate) fn other(
    r: &Report,
    list: &[Remote],
    shown: &Remote,
    read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked,
    plan: impl Fn(&Remote) -> Result<Plan, String>,
    find: impl Fn(Vec<Lack>) -> Vec<Found>,
) -> (usize, Option<(Remote, Plan, Read, Study)>) {
    let mut tries = 0;
    let fits = |v: &&Remote| v.version_id != shown.version_id && (modrinth::offered(&r.channel, &v.channel) || v.channel == shown.channel);
    let list: Vec<&Remote> = list.iter().filter(fits).take(OTHERS).collect();
    for (n, some) in list.chunks(AT_ONCE).enumerate() {
        // Several versions may have one file name.
        let (found, _) = read(some.iter().map(|v| (PathBuf::from(&v.version_id), (*v).clone())).collect());
        for (k, v) in some.iter().enumerate() {
            let Some((_, l)) = found.iter().find(|(p, _)| p == Path::new(&v.version_id)) else { continue };
            // By its own file first: most are out at once, and nobody is asked.
            let alone = Coming { new: (*v).clone(), read: Ok(l.clone()), title: String::new(), icon: String::new(), about: String::new(), by: Vec::new() };
            let (_, s) = together::study(r, &Ask { coming: vec![alone], ..Default::default() }, Read::default(), &read, |_| Vec::new());
            if !s.ups.iter().all(|u| u.why.is_none() || !u.stops.is_empty() && u.stops.iter().all(|x| x.lacks)) {
                continue;
            }
            tries += 1;
            if let Ok(p) = plan(v) && p.lost.is_empty() {
                let (had, s) = together::study(r, &Ask { coming: p.coming.clone(), ..Default::default() }, Read::default(), &read, &find);
                if !s.ups.is_empty() && s.ups.iter().all(|u| u.why.is_none() && u.doubt.is_none() && u.fresh.is_some()) {
                    return (n * AT_ONCE + k + 1, Some(((*v).clone(), p, had, s)));
                }
            }
            if tries == TRIES {
                return (n * AT_ONCE + k + 1, None);
            }
        }
    }
    (list.len(), None)
}

/// A newer loader without which something asked for does not go in.
#[derive(Clone, Debug)]
pub(crate) struct Loader {
    pub version: String,
    pub fix: Fix,
    pub why: Vec<String>, // the words of the problems it mends
    pub on: Vec<PathBuf>, // the files that do not go in without it
}

/// `together::study`; where a newer loader lets in more of what is asked for, that as it is with the loader in.
pub(crate) fn study(r: &Report, ask: &Ask, had: Read, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked, find: impl Fn(Vec<Lack>) -> Vec<Found>) -> (Read, Study, Option<Loader>) {
    let (had, s) = together::study(r, ask, had, &read, &find);
    // Of what is asked for, and of what that needs.
    let fixes = s.ups.iter().filter(|u| u.why.is_some()).flat_map(|u| u.stops.iter().map(move |x| (u, x))).filter_map(|(u, x)| Some((x.loader.clone()?, x.text.clone(), u.path.clone())));
    let mut loader: Option<Loader> = None;
    for (fix, text, file) in fixes {
        let Fix::Loader { version, .. } = &fix else { continue };
        let l = loader.get_or_insert_with(|| Loader { version: version.clone(), fix: fix.clone(), why: Vec::new(), on: Vec::new() });
        l.on.push(file);
        if !l.why.contains(&text) {
            l.why.push(text);
        }
    }
    let Some(l) = loader.filter(|_| ask.loader.is_none()) else { return (had, s, None) };
    let (more, with) = together::study(r, &Ask { loader: Some(l.version.clone()), ..ask.clone() }, had.clone(), &read, &find);
    // Another mod may be in the way besides: then it is worth the loader if that one can go.
    let asked = |s: &Study| s.ups.iter().filter(|u| !u.added && u.why.is_none()).count();
    let freed = |s: &Study| s.blockers.iter().map(|b| b.frees.iter().filter(|p| s.up(p).is_some_and(|u| !u.added)).count()).max().unwrap_or(0);
    if (asked(&with), freed(&with)) > (asked(&s), freed(&s)) { (more, with, Some(l)) } else { (had, s, None) }
}
