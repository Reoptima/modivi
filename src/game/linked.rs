//! Of mods tied to each other, the newest versions that go together. The newest of each often do not: the newest Sodium
//! asks for a newer loader, and the newest Iris for an older Sodium. Tried on by the very checks of `game::together`,
//! newest first, so a mod is as new as those before it allow. Where a file says nothing of a mod it was made with, but
//! its page names the version of it ("needs Sodium 0.8.13"), an older one does not do.

use super::model::{Item, Remote, Report};
use super::together::{self, Ask, Read, Study};
use crate::net::modrinth::{Peeked, offered};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// How many mods tied to each other are looked at together, how many versions of each, how many are read at once, and
/// how many sets are tried on. Of big files fewer are read at once, up to so many bytes: the first one tried often does,
/// and then the others were read for nothing.
const MODS: usize = 5;
const VERSIONS: usize = 24;
const AT_ONCE: usize = 6;
const BYTES: u64 = 8 << 20;
const TRIES: usize = 120;

/// What is known of versions from afar.
pub(crate) struct Far<V, P, R> {
    pub versions: V, // a mod's versions for this game that are offered, the newest first
    pub pages: P,    // the version of another mod (its project) that a version's page names
    pub read: R,
}

/// A mod that goes in with an older version of another than its page names, and the version named: the two files, by path.
pub(crate) type Behind = (PathBuf, PathBuf, Remote);

/// Of those that go in (`put`), the ones whose file says nothing of a mod that is here, while the page names a newer version
/// of it than there would be.
pub(crate) fn behind(r: &Report, ask: &Ask, had: &Read, put: &[(PathBuf, Remote)], pages: impl Fn(&Remote, &str) -> Option<Remote>) -> Vec<Behind> {
    let mut out = Vec::new();
    for (path, v) in put {
        let Some(Ok(local)) = had.news.get(path) else { continue };
        for project in &v.required {
            let Some(it) = r.items.iter().find(|it| it.enabled && !ask.off.contains(&it.path) && it.current.as_ref().is_some_and(|c| c.project == *project)) else { continue };
            // Fabric's API goes by many names, and any newer one does.
            if it.local.id == "fabric-api" || local.all_needs().chain(&local.bounds).any(|d| d.id == it.local.id) {
                continue;
            }
            let there = put.iter().find(|(p, _)| *p == it.path).map(|(_, v)| v).or(it.current.as_ref());
            if let (Some(there), Some(named)) = (there, pages(v, project)) && there.date < named.date {
                out.push((path.clone(), it.path.clone(), named));
            }
        }
    }
    out
}

/// What goes in by a study.
pub(crate) fn put(study: &Study) -> Vec<(PathBuf, Remote)> {
    study.ups.iter().filter(|u| u.why.is_none()).map(|u| (u.path.clone(), u.new.clone())).collect()
}

/// For the updates of `ask` that `study` keeps out, or that would go in with an older mod than their page names, the
/// versions that go in instead; none for those no version of which does. A mod in their way that was not asked for may be
/// updated too. `fixed`: files whose version is the player's own choice.
pub(crate) fn find<V: Fn(&Item) -> Vec<Remote>, P: Fn(&Remote, &str) -> Option<Remote>, R: Fn(Vec<(PathBuf, Remote)>) -> Peeked>(r: &Report, ask: &Ask, had: &Read, study: &Study, fixed: &HashSet<PathBuf>, far: &Far<V, P, R>) -> Vec<(PathBuf, Remote)> {
    let free = |p: &Path| !fixed.contains(p) && !ask.off.iter().any(|q| q == p) && r.items.iter().any(|it| it.path == p && it.enabled && it.current.is_some() && !super::care::pinned(r, it));
    let behind = behind(r, ask, had, &put(study), &far.pages);
    let stuck = |p: &PathBuf| study.up(p).is_some_and(|u| u.why.is_some()) || behind.iter().any(|(q, ..)| q == p);
    let stuck: Vec<PathBuf> = ask.asked.iter().map(|(p, _)| p).filter(|p| stuck(p)).cloned().collect();
    // Those a version is refused for or needs, by its file or its page; and those here that need the mod itself.
    let tied = |p: &PathBuf| -> Vec<PathBuf> {
        let of = |project: &str| r.items.iter().find(|it| it.enabled && it.current.as_ref().is_some_and(|c| c.project == project));
        let asks = ask.asked.iter().filter(|(q, _)| q == p).flat_map(|(_, v)| v.exact.iter().filter_map(|(project, _)| of(project)).map(|it| it.path.clone()));
        let here = r.items.iter().position(|it| &it.path == p).and_then(|i| r.needed_by.get(i)).into_iter().flatten().filter_map(|&j| r.items.get(j)).map(|it| it.path.clone());
        let mut near: Vec<PathBuf> = study.up(p).into_iter().flat_map(|u| u.with.iter().chain(u.stops.iter().flat_map(|s| &s.on))).cloned().chain(asks).chain(here).collect();
        near.retain(|q| q != p && (free(q) || stuck.contains(q)));
        near
    };
    let (mut out, mut seen): (Vec<(PathBuf, Remote)>, HashSet<PathBuf>) = Default::default();
    for first in &stuck {
        if seen.contains(first) {
            continue;
        }
        let mut group = vec![first.clone()];
        let mut k = 0;
        while k < group.len() {
            for q in tied(&group[k]) {
                if stuck.contains(&q) && !group.contains(&q) {
                    group.push(q);
                }
            }
            k += 1;
        }
        // The one the others hang on first: its version decides theirs. Else in the order they were asked for.
        let users = |p: &PathBuf| std::cmp::Reverse(r.items.iter().position(|it| &it.path == p).and_then(|i| r.needed_by.get(i)).map_or(0, Vec::len));
        group.sort_by_key(|p| (users(p), stuck.iter().position(|q| q == p)));
        seen.extend(group.iter().cloned());
        let mut beside: Vec<PathBuf> = Vec::new();
        k = 0;
        while let Some(p) = group.iter().chain(&beside).nth(k).cloned() {
            for q in tied(&p) {
                if !group.contains(&q) && !beside.contains(&q) {
                    beside.push(q);
                }
            }
            k += 1;
        }
        beside.sort_by_key(users);
        // First only those asked for, then with the mods in their way.
        for beside in [Vec::new(), beside] {
            if group.len() + beside.len() > MODS {
                continue;
            }
            // Those of other groups stay as they are; a version the player named is not another's to choose.
            let mut asked = ask.asked.clone();
            asked.retain(|(p, _)| (!stuck.contains(p) || group.contains(p) && fixed.contains(p)) && !beside.contains(p));
            asked.extend(out.iter().cloned());
            let newer = |p: &PathBuf| -> Vec<Option<Remote>> {
                let Some(it) = r.items.iter().find(|it| &it.path == p) else { return Vec::new() };
                let here = it.current.clone().unwrap_or_default();
                (far.versions)(it).into_iter().take_while(|v| v.version_id != here.version_id && v.date > here.date).take(VERSIONS).map(Some).collect()
            };
            // One asked for stays as it is only where nothing else does; one that is not asked for, rather than not.
            let list = group.iter().filter(|p| !fixed.contains(*p)).map(|p| (p.clone(), newer(p).into_iter().chain([None]).collect()));
            let list = list.chain(beside.iter().map(|p| (p.clone(), [None].into_iter().chain(newer(p)).collect()))).collect();
            let mut t = Tries { r, base: Ask { asked, more: Vec::new(), ..ask.clone() }, list, left: TRIES, far };
            let mut got = Vec::new();
            if t.go(0, &mut got) && !got.is_empty() {
                out.extend(got);
                break;
            }
        }
    }
    out
}

/// How many versions that are not offered are looked at for one mod.
const BETAS: usize = 3;

/// A mod that calls what a new version has no more may have a newer version of its own that is not offered: its author
/// calls it a beta. The player is told of the newest that would go in with it (`Blocker::beta`); nobody puts it in for
/// them. `versions`: all of a mod's versions for this game, the newest first; asked only of such a mod.
pub(crate) fn betas(r: &Report, ask: &Ask, study: &mut Study, versions: impl Fn(&Item) -> Vec<Remote>, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked) {
    let held: Vec<(PathBuf, Remote, PathBuf)> = study.ups.iter().filter_map(|u| if let Some(together::Why::Uses(w)) = &u.why { Some((u.path.clone(), u.new.clone(), w.path.clone())) } else { None }).collect();
    for b in study.blockers.iter_mut() {
        let Some((path, new, _)) = held.iter().find(|(.., user)| *user == b.who.path) else { continue };
        let Some(it) = r.items.iter().find(|it| it.path == b.who.path) else { continue };
        let Some(here) = &it.current else { continue };
        let newer = versions(it).into_iter().filter(|v| v.date > here.date && !offered(&r.channel, &v.channel)).take(BETAS);
        b.beta = newer.map(Box::new).find(|v| {
            let asked = vec![(path.clone(), new.clone()), (it.path.clone(), (**v).clone())];
            let more = ask.asked.iter().chain(&ask.more).filter(|(p, _)| !asked.iter().any(|(q, _)| p == q)).cloned().collect();
            let (_, s) = together::study(r, &Ask { asked, more, ..ask.clone() }, Read::default(), &read, |_| Vec::new());
            [path, &it.path].iter().all(|p| s.up(p).is_some_and(|u| u.why.is_none() && !matches!(u.doubt, Some(together::Doubt::Unread(_)))))
        });
    }
}

struct Tries<'a, V, P, R> {
    r: &'a Report,
    base: Ask,
    list: Vec<(PathBuf, Vec<Option<Remote>>)>, // each mod's versions in the order they are tried; None: it stays as it is
    left: usize,
    far: &'a Far<V, P, R>,
}

impl<V, P: Fn(&Remote, &str) -> Option<Remote>, R: Fn(Vec<(PathBuf, Remote)>) -> Peeked> Tries<'_, V, P, R> {
    /// Picks versions for the mods from the `k`th on that go with those picked (`got`).
    fn go(&mut self, k: usize, got: &mut Vec<(PathBuf, Remote)>) -> bool {
        let Some((path, all)) = self.list.get(k).cloned() else { return true };
        let mut read = 0; // so many of them
        for (n, v) in all.iter().enumerate() {
            if self.left == 0 {
                return false;
            }
            if n == read {
                let mut bytes = 0;
                let few = |v: &&Option<Remote>| {
                    let first = bytes == 0;
                    bytes += v.as_ref().map_or(0, |v| v.size);
                    first || bytes <= BYTES
                };
                let some: Vec<_> = all[n..].iter().take(AT_ONCE).take_while(few).collect();
                read += some.len();
                (self.far.read)(some.into_iter().flatten().map(|v| (PathBuf::from(&v.version_id), v.clone())).collect());
            }
            let had = got.len();
            got.extend(v.clone().map(|v| (path.clone(), v)));
            if self.fits(k + 1, got) && self.go(k + 1, got) {
                return true;
            }
            got.truncate(had);
        }
        false
    }

    /// Whether they go in, but for what the mods from the `k`th on may still mend, and mods that are lacking: those are
    /// looked for once the versions are known.
    fn fits(&mut self, k: usize, got: &[(PathBuf, Remote)]) -> bool {
        self.left -= 1;
        let open: Vec<&PathBuf> = self.list[k..].iter().map(|(p, _)| p).collect();
        let ask = Ask { asked: self.base.asked.iter().chain(got).cloned().collect(), ..self.base.clone() };
        let (had, s) = together::study(self.r, &ask, Read::default(), &self.far.read, |_| Vec::new());
        if behind(self.r, &ask, &had, &ask.asked, &self.far.pages).iter().any(|(_, of, _)| !open.contains(&of)) {
            return false;
        }
        // One that could not be read is no answer to what goes in.
        let unread = |u: &together::Up| matches!(u.doubt, Some(together::Doubt::Unread(_))) && got.iter().any(|(p, _)| *p == u.path);
        if s.ups.iter().any(unread) {
            return false;
        }
        let later = |x: &together::Stop| x.lacks || x.on.iter().any(|p| open.contains(&p));
        s.ups.iter().filter(|u| u.fresh.is_none()).all(|u| u.why.is_none() || !u.stops.is_empty() && u.stops.iter().all(later))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Local;
    use crate::testkit::{fabric_game, fabric_mod};

    /// The newest engine wants a newer loader, and the newest shaders that engine; an older pair goes together. The one that
    /// was not asked for is changed only where it is in the way.
    #[test]
    fn an_older_pair_goes_in_where_the_newest_do_not() {
        let made = |id: &str, v: &str, needs: &[(&str, &str)]| fabric_mod(&format!("{id}.jar"), id, v, needs, &[]);
        let there = [
            made("engine", "3", &[("fabricloader", ">=99")]), made("engine", "2.1", &[]), made("engine", "2", &[]), made("engine", "1", &[]),
            made("painter", "2", &[]), made("painter", "1", &[]), // its page names the engine, its file does not
            made("shaders", "3", &[("engine", ">=3")]), made("shaders", "2", &[("engine", "2.x")]), made("shaders", "1", &[("engine", "1.x")]),
        ];
        let (size, seen) = (std::cell::Cell::new(9), std::cell::RefCell::new(HashSet::new()));
        let remote = |id: &str, v: &str| crate::game::model::Remote { project: id.into(), version: v.into(), version_id: format!("{id}-{v}"), date: format!("2026-0{v}"), channel: "release".into(), sha1: format!("{id}-{v}"), size: size.get(), ..Default::default() };
        let of = |id: &str| there.iter().filter(|it| it.local.id == id).collect::<Vec<_>>();
        let read = |list: Vec<(PathBuf, Remote)>| -> Peeked {
            seen.borrow_mut().extend(list.iter().map(|(_, v)| v.version_id.clone()));
            let says = |v: &Remote| -> Local { of(&v.project).iter().find(|it| it.local.version == v.version).unwrap().local.clone() };
            (list.into_iter().map(|(p, v)| (p, says(&v))).collect(), Vec::new())
        };
        let mut r = Report { profile: fabric_game(), items: vec![made("engine", "1", &[]), made("shaders", "1", &[("engine", "1.x")]), made("painter", "1", &[])], ..Default::default() };
        r.items.iter_mut().for_each(|it| it.current = Some(remote(&it.local.id, "1")));
        crate::game::scan::relations(&mut r);
        let made_with = |id: &str, v: &str| {
            let named = (id, v) == ("painter", "2");
            Remote { required: if named { vec!["engine".into()] } else { Vec::new() }, exact: if named { vec![("engine".into(), "engine-2".into())] } else { Vec::new() }, ..remote(id, v) }
        };
        let versions = |it: &Item| of(&it.local.id).iter().map(|x| made_with(&x.local.id, &x.local.version)).collect::<Vec<_>>();
        let look = |asked: &[&str], fixed: &[&str]| {
            let ask = Ask { asked: asked.iter().map(|id| (format!("{id}.jar").into(), made_with(id, if *id == "painter" { "2" } else { "3" }))).collect(), ..Default::default() };
            let (had, s) = together::study(&r, &ask, Read::default(), read, |_| Vec::new());
            let fixed = fixed.iter().map(|id| format!("{id}.jar").into()).collect();
            let mut got: Vec<String> = find(&r, &ask, &had, &s, &fixed, &Far { versions, pages: |v: &Remote, project: &str| v.required.first().filter(|p| *p == project).map(|p| remote(p, "2")), read }).into_iter().map(|(_, v)| v.version_id).collect();
            got.sort();
            got.join(" ")
        };
        assert_eq!(look(&["engine", "shaders"], &[]), "engine-2.1 shaders-2");
        assert_eq!(look(&["shaders"], &[]), "engine-2.1 shaders-2");
        assert_eq!(look(&["shaders"], &["engine"]), "", "the engine's version is the player's own choice");
        assert_eq!(look(&["painter"], &[]), "engine-2.1 painter-2 shaders-2", "its page names the engine 2");
        assert_eq!(look(&["shaders"], &["shaders"]), "", "nothing goes with the shaders' version named");
        // Several small files are read at once; of big ones no more than are needed.
        assert!(seen.take().contains("engine-2"));
        size.set(BYTES);
        assert_eq!(look(&["engine", "shaders"], &[]), "engine-2.1 shaders-2");
        assert!(!seen.take().contains("engine-2"));
    }
}
