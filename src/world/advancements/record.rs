//! What the players of a world have achieved: their files (`players/advancements/<uuid>.json`, `advancements/` before 26.1)
//! set against what there is to achieve (`defs.rs`). Done is what the definition calls done, as the game itself reckons it,
//! and when: the day the last of what it wanted came. A file is read again only when it changed.

use super::defs::Set;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// No file of a player is near this big (one of a thousand advancements takes half a megabyte).
const MOST: u64 = 32 << 20;

/// One advancement as a player has it. Its times are seconds since 1970, once `Record::by_the_clock` as the computer's clock
/// had them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Got {
    pub parts: Vec<(u16, i64)>, // of its parts, those done and when (0: not told), in the file's order
    pub n: u16,                 // of what it wants, how much is done
    pub at: Option<i64>,        // done as a whole: when
}

/// A player's file, read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub got: Vec<Got>,  // by `Set::defs`
    pub unknown: usize, // done, but nothing here says what they are: of mods or packs not there now
}

/// The same made short, for those not looked at: how much of each is done.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Count {
    pub n: Vec<u16>,
    pub done: usize,
}

/// A file as it was when read.
pub type Stamp = (u64, Option<std::time::SystemTime>);

/// The players' files of a world: their UUIDs, and where.
pub fn files(world: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = ["players/advancements", "advancements"]
        .iter()
        .flat_map(|d| std::fs::read_dir(world.join(d)).into_iter().flatten().flatten())
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let uuid = name.strip_suffix(".json").filter(|u| u.len() == 36)?.to_ascii_lowercase();
            Some((uuid, e.path()))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0)); // of two, the new folder's stays first
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

pub fn stamp(path: &Path) -> Option<Stamp> {
    std::fs::metadata(path).ok().map(|m| (m.len(), m.modified().ok()))
}

/// A player's file; None: broken, or being written just now.
pub fn read(path: &Path, set: &Set) -> Option<Record> {
    std::fs::metadata(path).ok().filter(|m| m.len() <= MOST)?;
    let bytes = std::fs::read(path).ok()?;
    let j: Value = serde_json::from_slice(&bytes).ok()?;
    let mut out = Record { got: vec![Got::default(); set.defs.len()], unknown: 0 };
    for (id, v) in j.as_object()?.iter().filter(|(_, v)| v.is_object()) {
        let Some(&k) = set.by_id.get(id) else {
            // What gives recipes has no words anywhere: not counted as lost ones.
            out.unknown += (v["done"] == true && !set.plain.contains(id.as_str()) && !recipe(id)) as usize;
            continue;
        };
        let d = &set.defs[k];
        let got = &mut out.got[k];
        for (key, when) in v["criteria"].as_object().into_iter().flatten() {
            if let Some(n) = d.parts.iter().position(|p| *p.key == **key) {
                got.parts.push((n as u16, when.as_str().and_then(moment).unwrap_or(0)));
            }
        }
        (got.n, got.at) = reckoned(&d.needs, &got.parts);
    }
    Some(out)
}

/// When the first of all in a player's file was done, what has no words too: the game gives the first recipes within minutes
/// of the player's coming to the world.
pub fn first(path: &Path) -> Option<i64> {
    std::fs::metadata(path).ok().filter(|m| m.len() <= MOST)?;
    let j: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    j.as_object()?.values().filter_map(|v| v["criteria"].as_object()).flat_map(|c| c.values()).filter_map(|w| moment(w.as_str()?)).filter(|at| *at > 0).min()
}

/// Whether an id is of what gives a recipe ("minecraft:recipes/food/bread"), as the game and mods name them.
fn recipe(id: &str) -> bool {
    id.split_once(':').is_some_and(|(_, p)| p.split('/').any(|f| f == "recipes" || f == "recipe"))
}

/// How many of the groups wanted are done, and when all were: each when its first part was, the whole with the last of them.
fn reckoned(needs: &[Vec<u16>], parts: &[(u16, i64)]) -> (u16, Option<i64>) {
    let when = |g: &Vec<u16>| parts.iter().filter(|(p, _)| g.contains(p)).map(|p| p.1).min();
    let done: Vec<i64> = needs.iter().filter_map(when).collect();
    (done.len() as u16, done.iter().copied().max().filter(|_| done.len() == needs.len()))
}

impl Record {
    /// Turns the times into those the clock on the wall showed: `zone`, how far ahead of UTC it was at a moment.
    pub fn by_the_clock(&mut self, zone: impl Fn(i64) -> i64) {
        for g in &mut self.got {
            for at in g.parts.iter_mut().map(|p| &mut p.1).chain(&mut g.at).filter(|at| **at > 0) {
                *at += zone(*at);
            }
        }
    }

    pub fn count(&self) -> Count {
        Count { n: self.got.iter().map(|g| g.n).collect(), done: self.got.iter().filter(|g| g.at.is_some()).count() }
    }

    /// Of these advancements, how many are done.
    pub fn done(&self, of: &[usize]) -> usize {
        of.iter().filter(|&&d| self.got[d].at.is_some()).count()
    }
}

/// "2026-11-28 12:33:44 +0400" as the game writes it: seconds since 1970, wherever it was written.
pub fn moment(s: &str) -> Option<i64> {
    let at = crate::time::secs_of(s)?;
    let zone = s.get(19..)?.trim();
    let sign = match zone.as_bytes().first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return Some(at),
    };
    let n: i64 = zone.get(1..5).filter(|z| z.bytes().all(|c| c.is_ascii_digit()))?.parse().ok()?;
    Some(at - sign * (n / 100 * 3600 + n % 100 * 60))
}

/// A day of the history: its number since 1970, and what was done that day, the last first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Day {
    pub day: i64,
    pub defs: Vec<usize>,
}

/// The days on which any of `of` was done, the last first.
pub fn days(r: &Record, of: impl Iterator<Item = usize>) -> Vec<Day> {
    let mut by: HashMap<i64, Vec<(i64, usize)>> = HashMap::new();
    for d in of {
        if let Some(at) = r.got[d].at.filter(|&at| at > 0) {
            by.entry(at.div_euclid(86_400)).or_default().push((at, d));
        }
    }
    let mut out: Vec<Day> = by
        .into_iter()
        .map(|(day, mut defs)| {
            defs.sort_by(|a, b| b.cmp(a));
            Day { day, defs: defs.into_iter().map(|d| d.1).collect() }
        })
        .collect();
    out.sort_by_key(|d| -d.day);
    out
}

/// What is begun and not done, the nearest to its end first: by the share done, then by how little is left. Of one part alone
/// there is nothing begun. What the game hides stays hidden.
pub fn nearly(set: &Set, r: &Record) -> Vec<usize> {
    let mut out: Vec<usize> = (0..set.defs.len()).filter(|&d| r.got[d].at.is_none() && r.got[d].n > 0 && !set.defs[d].hidden).collect();
    out.sort_by(|&a, &b| {
        let (na, nb) = (set.defs[a].needs.len() as u64, set.defs[b].needs.len() as u64);
        let (ga, gb) = (r.got[a].n as u64, r.got[b].n as u64);
        (gb * na).cmp(&(ga * nb)).then((na - ga).cmp(&(nb - gb))).then(a.cmp(&b))
    });
    out
}
