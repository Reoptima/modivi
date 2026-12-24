//! A move to another version of the game, by what the new files themselves say. Modrinth's pages tell which mods have a
//! version for it (`checks::plan_by_pages`); whether those get on with each other there, and what they lack, only the files
//! do: a library that was inside another mod may be a mod of its own by now, and a page may ask for what its file does
//! not. So the new files are read, the game is worked out as it will be (`checks::moved`) and looked at with the checks
//! a game is looked at with; what is lacking comes along, and a mod that cannot run there is not ready, whatever its
//! page says.

use super::checks::{self, Move};
use super::model::{Cause, Level, Local, Remote, Report, is_library};
use super::together::{self, Ask, Found, Lack, Read};
use crate::net::modrinth::Peeked;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// A mod the game does not have, which goes in with the move: the new versions need it.
#[derive(Clone, Debug)]
pub(crate) struct Add {
    pub new: Remote,
    pub id: String, // what it is wanted for, as the files call it
    pub title: String,
    pub users: Vec<String>,
}

/// A mod that has a version for that game, and yet will not run there.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lacking {
    pub item: usize,
    pub id: String,           // what is lacking, as the files call it
    pub name: String,         // of the mod it needs, or does not get on with
    pub library: bool,        // that one is a library
    pub clash: Option<String>, // the problem, when it is not that a mod is lacking
}

/// Reads the new versions (`read`) and plans the move of the game `r` to version `mc` with loader `loader`. `found`:
/// Modrinth's versions for that game, as `checks::ready_for` takes them; `find`: the mods the new versions lack.
pub(crate) fn by_files(r: &Report, mc: &str, loader: &str, found: &HashMap<String, Remote>, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked, find: impl Fn(Vec<Lack>) -> Vec<Found>) -> Move {
    let mut m = checks::plan_by_pages(r, mc, found);
    let path = |i: usize| r.items[i].path.clone();
    let is_mod = |i: usize| r.items[i].kind == super::model::Kind::Mod;
    let (news, failed) = read(m.update.iter().filter(|(i, _)| is_mod(*i)).map(|(i, v)| (path(*i), v.clone())).collect());
    let news: HashMap<PathBuf, Local> = news.into_iter().collect();
    m.failed = failed.first().map(|(_, e)| e.clone());
    let ups: Vec<(PathBuf, Remote, Local)> = m.update.iter().filter(|(i, _)| is_mod(*i)).map(|(i, v)| {
        let local = news.get(&path(*i)).cloned().unwrap_or_else(|| together::unknown(&r.items[*i].local));
        (path(*i), v.clone(), local)
    }).collect();
    m.unread = m.update.iter().map(|(i, _)| *i).filter(|&i| is_mod(i) && news.get(&path(i)).is_none_or(|l| !l.unread.is_empty())).collect();
    let mut had = Read::default();
    let mut off: Vec<usize> = m.off.clone();
    let s = loop {
        let then = checks::moved(r, mc, loader, &ups, &off.iter().map(|&i| path(i)).collect::<Vec<_>>());
        let (more, s) = together::study(&then, &Ask { whole: true, ..Default::default() }, had, &read, &find);
        had = more;
        let mut out: Vec<Lacking> = Vec::new();
        for (p, _) in s.rest.iter().filter(|(p, _)| p.level == Level::Error) {
            let users = |i: usize| then.needed_by.get(i).map_or(0, Vec::len);
            let gives = |id: &str| (0..r.items.len()).filter(|&k| then.items[k].local.id == id || r.items[k].local.provides.iter().any(|(x, _)| x == id)).min_by_key(|&k| then.items[k].local.id != id);
            let (i, other, id) = match &p.cause {
                Some(Cause::Missing(i, id) | Cause::Version(i, id)) => (*i, gives(id), id.as_str()),
                // Of two that do not get on, the one the fewest need stays behind.
                Some(Cause::Pair(_, a, b, id)) => if users(*a) > users(*b) { (*b, Some(*a), id.as_str()) } else { (*a, Some(*b), id.as_str()) },
                _ => continue,
            };
            if i >= r.items.len() || !then.items[i].enabled || out.iter().any(|l| l.item == i) {
                continue;
            }
            let missing = matches!(p.cause, Some(Cause::Missing(..)));
            // The mod whose file is here, and which will not be there itself: that is all it lacks. Else it is one that
            // was packed in a file whose new version has it no more.
            let other = other.filter(|k| !missing || off.contains(k));
            if let Some(k) = other.filter(|_| missing) {
                m.held.push((i, k));
                out.push(Lacking { item: i, id: String::new(), name: String::new(), library: false, clash: None });
                continue;
            }
            let name = other.filter(|k| *k < then.items.len()).map(|k| then.items[k].name().to_string());
            let title = || had.title(id).or_else(|| then.missing_titles.get(id).cloned()).unwrap_or_else(|| checks::builtin_name(id).to_string());
            out.push(Lacking { item: i, id: id.to_string(), library: other.is_none_or(|k| is_library(&then.items[k])), name: name.unwrap_or_else(title), clash: (!missing).then(|| crate::ui::term::plain(&p.text)) });
        }
        if out.is_empty() {
            break s;
        }
        off.extend(out.iter().map(|l| l.item));
        m.lacks.extend(out.into_iter().filter(|l| !l.name.is_empty()));
    };
    let out: HashSet<usize> = off.into_iter().collect();
    m.update.retain(|(i, _)| !out.contains(i));
    m.keep.retain(|(i, _)| !out.contains(i));
    m.unread.retain(|i| !out.contains(i));
    m.adds = s.ups.iter().filter(|u| u.why.is_none()).filter_map(|u| u.fresh.as_ref().map(|f| Add { new: u.new.clone(), id: f.id.clone(), title: f.title.clone(), users: f.users.clone() })).collect();
    let was: HashSet<String> = checks::keys(r).into_iter().map(|(k, _)| k).collect();
    for (_, stop) in s.rest.iter().filter(|(_, stop)| !was.contains(&stop.key)) {
        m.rest.push(crate::ui::term::plain(&stop.text));
        m.agreed.push(stop.key.clone());
    }
    m
}

impl Move {
    /// Why each of the mods that have a version for that game stays behind: what it needs, or the problem.
    pub(crate) fn why(&self, r: &Report, i: usize) -> Option<Why> {
        if let Some((_, k)) = self.held.iter().find(|(x, _)| *x == i) {
            return Some(Why::Needs(r.items[*k].name().to_string()));
        }
        let l = self.lacks.iter().find(|l| l.item == i)?;
        Some(l.clash.clone().map_or_else(|| Why::Needs(l.name.clone()), Why::Clash))
    }
}

pub(crate) enum Why {
    Needs(String), // this one is not out yet
    Clash(String), // the problem
}

/// `by_files` with Modrinth asked for all of it. Off the window's thread.
pub(crate) fn plan(r: &Report, mc: &str, loader: &str, found: &HashMap<String, Remote>) -> Move {
    let mut p = r.profile.clone();
    (p.mc, p.loader_ver) = (mc.into(), loader.into());
    let peeks = crate::net::peeks::apart();
    by_files(r, mc, loader, found, |list| peeks.read(list, p.reader(), None), |lack| crate::net::modrinth::lacking(lack, &p, &r.channel))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{fabric, fabric_game, fabric_mod};
    use crate::game::model::{Dep, Item};
    use std::path::Path;

    fn mod_of(id: &str, ver: &str, deps: &[(&str, &str)]) -> Item {
        let mut it = fabric_mod(&format!("{id}.jar"), id, ver, deps, &[]);
        it.local.sha1 = format!("sha-{id}");
        it.current = Some(Remote { project: id.into(), ..Default::default() });
        it
    }

    /// For 26.3: a mod with a library inside, one that needs that library, and one that has nothing to do with them.
    fn game() -> Report {
        let mut wover = mod_of("wover", "1", &[("minecraft", "~26.3")]);
        wover.local.provides.push(("wunderlib".into(), "1".into()));
        let mut r = Report { profile: fabric_game(), items: vec![wover, mod_of("end", "1", &[("minecraft", "~26.3"), ("wunderlib", "*")]), mod_of("solo", "1", &[("minecraft", "~26.3")])], ..Default::default() };
        crate::game::scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::new()).0;
        assert!(r.issues.is_empty(), "{:?}", r.issues);
        r
    }

    fn new_versions(ids: &[&str]) -> HashMap<String, Remote> {
        ids.iter().map(|id| (format!("sha-{id}"), Remote { project: id.to_string(), version: "2".into(), version_id: format!("{id}-2"), file: format!("{id}-2.jar"), required: vec!["kotlinlangforge".into()], ..Default::default() })).collect()
    }

    fn says(id: &str, deps: &[(&str, &str)]) -> Local {
        Local { depends: deps.iter().map(|(i, r)| Dep { id: i.to_string(), any: vec![r.to_string()] }).collect(), ..fabric(id, "2") }
    }

    fn go(r: &Report, out: &[&str], lib_out: bool) -> Move {
        let read = |list: Vec<(PathBuf, Remote)>| -> Peeked {
            let of = |p: &Path| match p.to_str().unwrap() {
                "end.jar" => says("end", &[("minecraft", "~26.4"), ("wunderlib", ">=2")]),
                "wunderlib-2.jar" => says("wunderlib", &[("minecraft", "~26.4")]),
                f => says(f.trim_end_matches(".jar"), &[("minecraft", "~26.4")]),
            };
            (list.into_iter().map(|(p, _)| (p.clone(), of(&p))).collect(), Vec::new())
        };
        let find = |lack: Vec<Lack>| lack.iter().map(|l| {
            assert_eq!(l.id, "wunderlib", "what only a page asks for is not looked for");
            let options = if lib_out { vec![Remote { project: "8O0Adq7w".into(), version: "2".into(), file: "wunderlib-2.jar".into(), sha1: "lib".into(), ..Default::default() }] } else { Vec::new() };
            Found { id: l.id.clone(), project: "8O0Adq7w".into(), title: "WunderLib".into(), sure: true, options, ..Default::default() }
        }).collect();
        by_files(r, "26.4", "0.21.0", &new_versions(out), read, find)
    }

    /// The library that was inside is a mod of its own there: it comes along. What a page alone asks for does not.
    #[test]
    fn a_library_of_its_own_by_now_comes_along() {
        let r = game();
        let m = go(&r, &["wover", "end", "solo"], true);
        assert_eq!(m.adds.iter().map(|a| (a.title.as_str(), a.users.clone())).collect::<Vec<_>>(), [("WunderLib", vec!["end".to_string()])]);
        assert_eq!((m.update.len(), m.gone(), m.lacks.len(), m.rest.len()), (3, vec![], 0, 0));
    }

    /// It is not out for that game: the mod that needs it is not ready, though its own version is, and the rest are.
    #[test]
    fn a_library_not_out_holds_its_user() {
        let r = game();
        let m = go(&r, &["wover", "end", "solo"], false);
        assert!(m.adds.is_empty());
        assert_eq!(m.lacks, [Lacking { item: 1, id: "wunderlib".into(), name: "WunderLib".into(), library: true, clash: None }]);
        assert_eq!((m.update.iter().map(|(i, _)| *i).collect::<Vec<_>>(), m.gone()), (vec![0, 2], vec![1]));
    }

    /// The mod with the library inside is not out itself: its user waits for that one, by name.
    #[test]
    fn a_mod_that_stays_behind_holds_its_user() {
        let r = game();
        let m = go(&r, &["end", "solo"], false);
        assert_eq!((m.off.clone(), m.held.clone(), m.lacks.len()), (vec![0], vec![(1, 0)], 0));
    }

    /// The game in `MODIVI_GAME` (a copy: it is written to) moved to version `MODIVI_MC`, with Modrinth asked for all:
    /// what the pages alone say, and what the files do.
    #[test]
    #[ignore]
    fn a_real_move() {
        crate::i18n::set("ru");
        let root = PathBuf::from(std::env::var("MODIVI_GAME").unwrap());
        let mc = std::env::var("MODIVI_MC").unwrap();
        let p = crate::game::scan::profiles(&root).0.into_iter().find(|p| !p.loader.is_empty()).unwrap();
        let mut r = crate::game::scan::scan_local(&root, &p);
        crate::net::modrinth::lookup(&mut r.items, &p, "release").unwrap();
        crate::game::scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::new()).0;
        let found = crate::net::modrinth::readiness(&r.items, &p, &mc).unwrap();
        let loader = crate::net::loaders::installer_version(&p.loader, &mc).unwrap().unwrap_or_default();
        let name = |i: usize| r.items[i].name().to_string();
        let (at, pages) = (std::time::Instant::now(), checks::plan_by_pages(&r, &mc, &found));
        let m = plan(&r, &mc, &loader, &found);
        println!("{} -> {mc}, loader {loader}, {} files, read in {} ms", p.label(), r.items.len(), at.elapsed().as_millis());
        println!("pages: {} new, {} off, {} kept", pages.update.len(), pages.off.len(), pages.keep.len());
        println!("files: {} new, {} off, {} kept, failed {:?}", m.update.len(), m.off.len(), m.keep.len(), m.failed);
        println!("off: {:?}", m.off.iter().map(|&i| name(i)).collect::<Vec<_>>());
        println!("held: {:?}", m.held.iter().map(|&(i, k)| (name(i), name(k))).collect::<Vec<_>>());
        m.lacks.iter().for_each(|l| println!("lacks: {}: {l:?}", name(l.item)));
        m.adds.iter().for_each(|a| println!("added: {} {} for {:?}", a.title, a.new.version, a.users));
        println!("unread: {:?}\nrest: {:#?}", m.unread.iter().map(|&i| name(i)).collect::<Vec<_>>(), m.rest);
    }
}
