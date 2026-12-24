//! How many of the updates go in, worked out before the player asks (`screens::ahead` says when): what the new versions
//! say of themselves is read up to a limit, and the reckoning is the update window's own (`together`). So the card, the
//! lists and the window say one number. Only what the files say is remembered (`net::peeks`), never the answer.

use super::install;
use super::model::{Item, Kind, Report};
use super::together::{self, Ask, Found, Lack, Read, Study};
use crate::net::modrinth::{self, Peeked};
use crate::net::peeks::{self, Purse};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Of each update, by its file and the new version, whether it goes in; and of which game that is told (`stamp`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Count {
    goes: HashMap<(PathBuf, String), bool>,
    of: u64,
}

/// The updates there are, for a card or a button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ups {
    New(usize), // out, but not one is known to go in or not
    Known { can: usize, held: usize },
}

impl Ups {
    pub fn all(self) -> usize {
        match self {
            Ups::New(n) => n,
            Ups::Known { can, held } => can + held,
        }
    }

    /// The number the lists' filter and the buttons show.
    pub fn worth(self) -> usize {
        match self {
            Ups::New(n) => n,
            Ups::Known { can, .. } => can,
        }
    }
}

/// What the answer depends on: the files here, what is out for them, the game and its loader.
pub(crate) fn stamp(r: &Report) -> u64 {
    let mut h = DefaultHasher::new();
    let p = &r.profile;
    (&p.id, &p.mc, &p.loader, &p.loader_ver, &r.channel, r.java).hash(&mut h);
    for it in &r.items {
        (&it.path, &it.local.sha1, it.enabled, it.update.as_ref().map(|u| &u.version_id)).hash(&mut h);
    }
    h.finish()
}

impl Count {
    /// By a study of all the updates of `r`; none, if one of them is not in it.
    pub fn of(r: &Report, s: &Study) -> Option<Count> {
        let goes = install::updates(&r.items).map(|(path, new)| s.up(&path).filter(|u| u.new.version_id == new.version_id).map(|u| ((path, new.version_id), u.why.is_none()))).collect::<Option<_>>()?;
        Some(Count { goes, of: stamp(r) })
    }

    /// Told of this very game.
    pub fn fits(&self, stamp: u64) -> bool {
        self.of == stamp
    }
}

/// What updates of these `kinds` are called together, for the texts' choices: by their kind, or files when they differ.
pub(crate) fn called(kinds: impl IntoIterator<Item = Kind>) -> &'static str {
    let mut kinds = kinds.into_iter();
    let one = kinds.next();
    match one.filter(|k| kinds.all(|x| x == *k)) {
        Some(Kind::Mod) => "mods",
        Some(Kind::Pack) => "packs",
        Some(Kind::Shader) => "shaders",
        Some(Kind::Datapack) => "datapacks",
        _ => "files",
    }
}

impl Report {
    /// Whether the file's update goes in; None: not known. A pack or a shader breaks no mod.
    pub(crate) fn goes(&self, it: &Item) -> Option<bool> {
        let new = it.update.as_ref()?;
        if it.kind != Kind::Mod {
            return Some(true);
        }
        self.ahead.as_ref()?.goes.get(&(it.path.clone(), new.version_id.clone())).copied()
    }

    /// An update that is known not to go in as things are.
    pub(crate) fn held(&self, it: &Item) -> bool {
        self.goes(it) == Some(false)
    }

    /// The updates of the files `which`.
    pub(crate) fn ups(&self, which: impl Fn(&Item) -> bool) -> Ups {
        let goes: Vec<Option<bool>> = self.items.iter().filter(|it| it.enabled && it.update.is_some() && which(it)).map(|it| self.goes(it)).collect();
        if goes.contains(&None) {
            return Ups::New(goes.len());
        }
        let can = goes.iter().filter(|g| **g == Some(true)).count();
        Ups::Known { can, held: goes.len() - can }
    }
}

/// How much is read before anyone asks, unless the player lets it be more (`prefs::PRECHECK_BIG`).
pub(crate) const MOST: u64 = 50_000_000;

/// The count for the game `r` in `root`. None: `purse` ran out first, or Modrinth did not answer; then no number is said.
/// What was read stays read. Off the window's thread.
pub(crate) fn count(root: &Path, r: &Report, purse: &Arc<Purse>) -> Option<Count> {
    let (peeks, reader) = (peeks::open(root), r.profile.reader());
    work(r, purse, |list| peeks.read(list, reader, Some(purse)), |lack| lacking(lack, r, &r.channel, purse))
}

/// The mods the new versions lack, as Modrinth says now; `purse` is told when it did not say all.
pub(crate) fn lacking(lack: Vec<Lack>, r: &Report, channel: &str, purse: &Purse) -> Vec<Found> {
    let (found, all) = modrinth::lacking_told(lack, &r.profile, channel);
    if !all {
        purse.miss();
    }
    found
}

fn work(r: &Report, purse: &Purse, read: impl Fn(Vec<(PathBuf, crate::game::model::Remote)>) -> Peeked, find: impl Fn(Vec<Lack>) -> Vec<Found>) -> Option<Count> {
    let asked: Vec<_> = install::updates(&r.items).collect();
    // First of all to be read: nothing is worked out of half of them.
    read(asked.clone());
    let sure = || !purse.out() && !purse.missed();
    if !sure() {
        return None;
    }
    let find = |lack| if sure() { find(lack) } else { Vec::new() };
    let (_, s) = together::study(r, &Ask { asked, ..Default::default() }, Read::default(), read, find);
    Count::of(r, &s).filter(|_| sure())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Remote;
    use crate::testkit::{fabric_game, fabric_mod};

    fn game() -> Report {
        let up = |id: &str, deps: &[(&str, &str)]| {
            let mut it = fabric_mod(&format!("{id}.jar"), id, "1", deps, &[]);
            it.update = Some(Remote { version_id: format!("{id}-2"), version: "2".into(), sha1: format!("ahead-{id}"), size: 10, ..Default::default() });
            it
        };
        let items = vec![up("free", &[]), up("held", &[]), fabric_mod("old.jar", "old", "1", &[("held", "1")], &[])];
        Report { profile: fabric_game(), copy_of: vec![None; items.len()], items, online: Some(String::new()), channel: "release".into(), ..Default::default() }
    }

    fn new(list: Vec<(PathBuf, Remote)>) -> Peeked {
        (list.into_iter().map(|(p, v)| (p, fabric_mod("x.jar", v.version_id.trim_end_matches("-2"), "2", &[], &[]).local)).collect(), Vec::new())
    }

    /// The number is of the versions that are out now, in the game as it is now; without all that is needed for it there is
    /// none.
    #[test]
    fn known_or_not_at_all() {
        let mut r = game();
        let all = |_: &Item| true;
        assert_eq!(r.ups(all), Ups::New(2));
        let purse = Purse::new(100);
        let c = work(&r, &purse, new, |_| Vec::new()).unwrap();
        assert!(c.fits(stamp(&r)));
        r.ahead = Some(c.clone());
        assert_eq!((r.ups(all), r.goes(&r.items[1])), (Ups::Known { can: 1, held: 1 }, Some(false)));
        // A newer one is out: nothing is known of it.
        r.items[1].update.as_mut().unwrap().version_id = "held-3".into();
        assert_eq!((r.ups(all), c.fits(stamp(&r))), (Ups::New(2), false));
        // Another loader, a mod switched off: the answer is of another game.
        for change in [|r: &mut Report| r.profile.loader_ver = "0.99".into(), |r: &mut Report| r.items[2].enabled = false] {
            let mut r = game();
            change(&mut r);
            assert!(!c.fits(stamp(&r)));
        }
        let r = game();
        let down = Purse::new(100);
        let silent = |list: Vec<(PathBuf, Remote)>| {
            down.miss();
            (Vec::new(), list.into_iter().map(|(p, _)| (p, "http status: 503".to_string())).collect())
        };
        assert_eq!(work(&r, &down, silent, |_| Vec::new()), None, "Modrinth did not answer");
        purse.stop();
        assert_eq!(work(&r, &purse, new, |_| Vec::new()), None, "stopped halfway");
    }

    /// Whether a lacking mod is there was not told: no number either.
    #[test]
    fn a_lacking_mod_not_told_of() {
        let r = game();
        let needy = |list: Vec<(PathBuf, Remote)>| (list.into_iter().map(|(p, v)| (p, fabric_mod("x.jar", v.version_id.trim_end_matches("-2"), "2", &[("core", "*")], &[]).local)).collect(), Vec::new());
        let purse = Purse::new(9);
        assert_eq!(work(&r, &purse, needy, |_| { purse.miss(); Vec::new() }), None);
        let c = work(&r, &Purse::new(9), needy, |_| Vec::new()).unwrap();
        assert!(c.goes.values().all(|g| !g), "Modrinth has none");
    }
}
