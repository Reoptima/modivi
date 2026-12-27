//! Version numbers and the rules mods write about them: Fabric's and Quilt's (">=1.2 <2", "1.21.x"), Forge's and
//! NeoForge's Maven ranges ("[1.20,1.21)"), and which of two copies of a mod is newer.

use crate::game::model::{Dep, Remote};
use std::cmp::Ordering;

/// Forge and NeoForge let a mod in when its rule for the game or for the loader fails, but would pass for an older
/// version they count as the same (`VersionSupportMatrix` of both): mods made for 1.21 run on 1.21.1, and many of them
/// still say "[1.21,1.21.1)". The version to try instead, for game version `mc` and dependency `id`.
pub(crate) fn also(loader: &str, mc: &str, id: &str) -> Option<&'static str> {
    Some(match (loader, mc, id) {
        ("forge", "1.19.2", "minecraft") => "1.19.1",
        ("forge", "1.19.2", "forge") => "42.0.9",
        ("forge", "1.19.2", "javafml") => "42",
        ("forge", "1.20.1", "forge") => "47.1.79",
        ("neoforge", "1.21.1", "minecraft") => "1.21",
        ("neoforge", "1.21.1", "neoforge") => "21.0.166",
        ("neoforge", "1.21.8", "minecraft") => "1.21.7",
        ("neoforge", "1.21.8", "neoforge") => "21.7.26-beta",
        _ => return None,
    })
}

/// Whether the game does not start when a mod that another one only may use is here in a version that one does not take.
/// NeoForge has always been so. Forge is from 36.1.10 on, but not from 53.0.12 (Minecraft 1.21.3) on: there it looks for
/// them and then, by a slip, tells of the needed ones instead (`ModSorter.verifyDependencyVersions` of both).
pub(crate) fn binds_optional(loader: &str, version: &str) -> bool {
    match loader {
        "neoforge" => true,
        "forge" => cmp_ver(version, "36.1.10").is_ge() && cmp_ver(version, "53.0.12").is_lt(),
        _ => false,
    }
}

/// Whether this Forge leaves out on a server the mods that say `clientSideOnly`: since 49.0.6, and 47.3.25 for 1.20.1
/// (its changelog).
pub(crate) fn knows_client_only(forge: &str) -> bool {
    let from = |v| cmp_ver(forge, v).is_ge();
    from("49.0.6") || from("47.3.25") && cmp_ver(forge, "48").is_lt()
}

/// Does version `v` satisfy dependency `d`? None when we can't tell.
pub(crate) fn allows(d: &Dep, v: &str, maven: bool) -> Option<bool> {
    if d.any.is_empty() {
        return Some(true);
    }
    if !v.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let game = if !maven && d.id == "minecraft" { game_as_fabric(v)? } else { v.into() };
    let v = &*game;
    let res: Vec<Option<bool>> = d.any.iter().map(|r| if maven { maven_ok(r, v) } else { fabric_ok(r, v) }).collect();
    if res.contains(&Some(true)) {
        Some(true)
    } else if res.contains(&None) {
        None
    } else {
        Some(false)
    }
}

/// The game's version as Fabric Loader numbers it for the rules of mods (its `McVersionLookup`): "26.4-snapshot-8" is
/// "26.4-alpha.8", "1.21.6-pre1" is "1.21.6-beta.1". None for a weekly snapshot ("25w41a"): its name does not say which
/// version it comes before.
fn game_as_fabric(mc: &str) -> Option<std::borrow::Cow<'_, str>> {
    let Some((core, rest)) = mc.split_once('-') else {
        return mc.split('.').all(|p| p.parse::<u32>().is_ok()).then_some(mc.into());
    };
    let n = |word: &str| rest.strip_prefix(word).map(|n| n.trim_start_matches('-')).filter(|n| n.parse::<u32>().is_ok());
    let pre = match core.strip_prefix("1.").map(|c| c.split('.').next().unwrap_or(c).parse::<u32>()) {
        Some(Ok(..=16)) => "rc",
        Some(_) => "beta",
        None => "pre",
    };
    let word = [("snapshot", "alpha"), ("pre", pre), ("rc", "rc")].into_iter().find_map(|(from, to)| Some(format!("{core}-{to}.{}", n(from)?)));
    Some(word.map_or(mc.into(), Into::into))
}

/// Fabric/Quilt rules: ">=1.2 <2", "~26.3-", "^1.0", "1.21.x", "*". Space means "and".
fn fabric_ok(rule: &str, v: &str) -> Option<bool> {
    let mut all = true;
    for term in rule.split_whitespace() {
        // What a version ends with after a «+» is only the name of the build: an «x» there («2.3.1+26.3.x») is no mask.
        let term = term.split('+').next().unwrap_or(term);
        let (op, rest) = [">=", "<=", ">", "<", "=", "~", "^"]
            .iter()
            .find_map(|op| term.strip_prefix(op).map(|r| (*op, r)))
            .unwrap_or(("=", term));
        // A trailing "-" ("0.9.3-") is the lowest pre-release of that version: every 0.9.3 pre-release is above it.
        let low = rest.ends_with('-');
        let rest = rest.trim_end_matches('-');
        if rest.is_empty() || rest == "*" {
            continue;
        }
        if !rest.bytes().any(|b| b.is_ascii_digit()) {
            return None;
        }
        let (have, want) = (split_ver(v).0, split_ver(rest).0);
        let ok = if let Some(pos) = rest.split('.').position(|c| matches!(c, "x" | "X" | "*")) {
            (0..pos).all(|i| have.get(i).unwrap_or(&0) == want.get(i).unwrap_or(&0))
        } else {
            let same = |k: usize| (0..k).all(|i| have.get(i).unwrap_or(&0) == want.get(i).unwrap_or(&0));
            let c = if low && same(have.len().max(want.len())) { Ordering::Greater } else { cmp_ver(v, rest) };
            match op {
                ">=" => c.is_ge(),
                ">" => c.is_gt(),
                "<=" => c.is_le(),
                "<" => c.is_lt(),
                "~" => c.is_ge() && same(2), // "~1" is 1.0.x
                "^" => c.is_ge() && same(1),
                _ => c.is_eq(),
            }
        };
        all &= ok;
    }
    Some(all)
}

/// One of the ranges of a Maven rule: "[1.20,1.21)". An empty end is open.
struct Range<'a> {
    lo: &'a str,
    from: bool, // `lo` itself is in it
    hi: &'a str,
    to: bool,
}

impl Range<'_> {
    fn has(&self, v: &str) -> bool {
        let above = self.lo.is_empty() || { let o = maven_cmp(v, self.lo); o.is_gt() || self.from && o.is_eq() };
        above && (self.hi.is_empty() || { let o = maven_cmp(v, self.hi); o.is_lt() || self.to && o.is_eq() })
    }

    fn inside(&self, of: &Range) -> bool {
        let above = of.lo.is_empty() || !self.lo.is_empty() && { let o = maven_cmp(self.lo, of.lo); o.is_gt() || o.is_eq() && (of.from || !self.from) };
        above && (of.hi.is_empty() || !self.hi.is_empty() && { let o = maven_cmp(self.hi, of.hi); o.is_lt() || o.is_eq() && (of.to || !self.to) })
    }
}

/// Whether a rule keeps some versions out: a bare version is only a recommendation.
fn binding(rule: &str) -> bool {
    rule.trim_start().starts_with(['[', '('])
}

/// Forge's and NeoForge's rules, as Maven reads them (`VersionRange`): "[1.20,1.21)", "[47,)", several with a comma
/// between them for "or". None: Maven cannot read it.
fn ranges(r: &str) -> Option<Vec<Range<'_>>> {
    let mut rest = r.trim();
    let mut out = Vec::new();
    while binding(rest) {
        let end = rest.find([']', ')'])?;
        let (from, to) = (rest.starts_with('['), rest[end..].starts_with(']'));
        // What follows the first comma is all one version, even with commas in it.
        let inner = rest[1..end].trim();
        let (lo, hi) = match inner.split_once(',') {
            Some((lo, hi)) => (lo.trim(), hi.trim()),
            None if from && to => (inner, inner),
            None => return None,
        };
        out.push(Range { lo, from, hi, to });
        rest = rest[end + 1..].trim_start();
        rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
    }
    rest.is_empty().then_some(out)
}

fn maven_ok(r: &str, v: &str) -> Option<bool> {
    if binding(r) { Some(ranges(r)?.iter().any(|x| x.has(v))) } else { Some(true) }
}

/// Whether `b` takes every version `a` does, both of them rules for Forge or NeoForge: then `b` adds nothing to `a`.
/// Not when either cannot be read.
pub(crate) fn covers(b: &Dep, a: &Dep) -> bool {
    let one = |a: &str, b: &str| {
        a == b || !binding(b) || binding(a) && ranges(a).zip(ranges(b)).is_some_and(|(a, b)| a.iter().all(|x| b.iter().any(|y| x.inside(y))))
    };
    b.any.is_empty() || !a.any.is_empty() && a.any.iter().all(|a| b.any.iter().any(|b| one(a, b)))
}

/// A piece of a version as Maven takes it apart: "1.0.12a" is 1, 0, 12, then a list of its own with "a".
enum Piece {
    Num(String), // without zeros in front, so a longer one is bigger
    Word(String),
    List(Vec<Piece>),
}

/// Which of two versions is newer as Maven, and so Forge and NeoForge, have it (`ComparableVersion`). A word Maven does
/// not know makes a version newer than the same one without it: "1.2a" and "1.2-hotfix" come after "1.2".
pub(crate) fn maven_cmp(a: &str, b: &str) -> Ordering {
    compare(Some(&Piece::List(maven_pieces(a))), Some(&Piece::List(maven_pieces(b))))
}

fn maven_pieces(v: &str) -> Vec<Piece> {
    let v = v.trim().to_lowercase();
    let word = |w: &str, digit_next: bool| {
        Piece::Word(match w {
            "a" if digit_next => "alpha".into(),
            "b" if digit_next => "beta".into(),
            "m" if digit_next => "milestone".into(),
            "ga" | "final" | "release" => String::new(),
            "cr" => "rc".into(),
            _ => w.to_string(),
        })
    };
    let num = |n: &str| Piece::Num(n.trim_start_matches('0').to_string());
    let item = |s: &str, digits: bool| if digits { num(s) } else { word(s, false) };
    // Each list ends with the next one, if any: they are put into each other at the end.
    let mut lists = vec![Vec::new()];
    let (mut start, mut digits) = (0, false);
    for (i, c) in v.char_indices() {
        let last = lists.len() - 1;
        match c {
            '.' | '-' => {
                lists[last].push(if i == start { num("0") } else { item(&v[start..i], digits) });
                start = i + 1;
                if c == '-' {
                    lists.push(Vec::new());
                }
            }
            '0'..='9' => {
                if !digits && i > start {
                    if !lists[last].is_empty() {
                        lists.push(Vec::new());
                    }
                    lists.push(Vec::new());
                    let k = lists.len() - 2;
                    lists[k].push(word(&v[start..i], true));
                    start = i;
                }
                digits = true;
            }
            _ => {
                if digits && i > start {
                    lists[last].push(num(&v[start..i]));
                    lists.push(Vec::new());
                    start = i;
                }
                digits = false;
            }
        }
    }
    if start < v.len() {
        if !digits && !lists[lists.len() - 1].is_empty() {
            lists.push(Vec::new());
        }
        let last = lists.len() - 1;
        lists[last].push(item(&v[start..], digits));
    }
    // What means nothing at the end of a list goes: "1.0.0" is "1", "1.0-rc" is "1-rc".
    let mut inner: Option<Vec<Piece>> = None;
    for mut list in lists.into_iter().rev() {
        let keep = list.iter().rposition(|p| !compare(Some(p), None).is_eq()).map_or(0, |p| p + 1);
        list.truncate(keep);
        list.extend(inner.filter(|l| !l.is_empty()).map(Piece::List));
        inner = Some(list);
    }
    inner.unwrap_or_default()
}

/// Maven's order of two pieces; None: that version has ended.
fn compare(a: Option<&Piece>, b: Option<&Piece>) -> Ordering {
    use Piece::{List, Num, Word};
    // Its words in order: what is not known comes last.
    let rank = |w: &str| ["alpha", "beta", "milestone", "rc", "snapshot", "", "sp"].iter().position(|k| *k == w).unwrap_or(7);
    let words = |a: &str, b: &str| rank(a).cmp(&rank(b)).then_with(|| if rank(a) == 7 { a.cmp(b) } else { Ordering::Equal });
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => compare(b, a).reverse(),
        (Some(Num(n)), None) => if n.is_empty() { Ordering::Equal } else { Ordering::Greater },
        (Some(Word(w)), None) => words(w, ""),
        (Some(List(l)), None) => l.iter().map(|p| compare(Some(p), None)).find(|o| o.is_ne()).unwrap_or(Ordering::Equal),
        (Some(Num(a)), Some(Num(b))) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
        (Some(Word(a)), Some(Word(b))) => words(a, b),
        (Some(List(a)), Some(List(b))) => (0..a.len().max(b.len())).map(|i| compare(a.get(i), b.get(i))).find(|o| o.is_ne()).unwrap_or(Ordering::Equal),
        (Some(Num(_)), Some(_)) | (Some(List(_)), Some(Word(_))) => Ordering::Greater,
        (Some(_), Some(_)) => Ordering::Less,
    }
}

/// "1.2.3-beta.1+build" -> ([1, 2, 3], "beta.1")
fn split_ver(v: &str) -> (Vec<u64>, &str) {
    let v = v.trim().trim_start_matches(['v', 'V']);
    let v = v.split('+').next().unwrap_or(v);
    let (core, pre) = v.split_once('-').unwrap_or((v, ""));
    (core.split('.').map_while(|p| p.parse().ok()).collect(), pre)
}

/// Whether it is a version before the finished one: "0.2.0-beta.1".
pub fn pre_release(v: &str) -> bool {
    !split_ver(v).1.is_empty()
}

/// The version a rule asks for at least, where that is all it asks: `>=1.2`, `[1.2,)`.
pub fn at_least(rule: &str) -> Option<&str> {
    let low = rule.trim().strip_prefix(">=").or_else(|| rule.trim().strip_prefix('[')?.trim_end_matches([')', ']']).trim_end().strip_suffix(','))?.trim();
    (low.starts_with(|c: char| c.is_ascii_digit()) && !low.contains([' ', ',', '[', '('])).then(|| low.trim_end_matches('-'))
}

pub fn cmp_ver(a: &str, b: &str) -> Ordering {
    let ((ca, pa), (cb, pb)) = (split_ver(a), split_ver(b));
    for i in 0..ca.len().max(cb.len()) {
        match ca.get(i).unwrap_or(&0).cmp(cb.get(i).unwrap_or(&0)) {
            Ordering::Equal => {}
            o => return o,
        }
    }
    let parts = |s: &str| s.split(['.', '-']).map(|p| p.parse::<u64>().map_err(|_| p.to_string())).collect::<Vec<_>>();
    match (pa.is_empty(), pb.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater, // a release beats its pre-releases
        (false, true) => Ordering::Less,
        _ => parts(pa).cmp(&parts(pb)),
    }
}

/// How long ago (seconds) a version came out, while that is less than a day: so new, few have tried it. `date` is
/// Modrinth's (UTC), `now` this computer's clock, which may be wrong. Up to a day ahead of it (the clock is slow, or set
/// for another time zone) is still just out; further ahead the clock says nothing, and the version passes for any other.
pub fn fresh(date: &str, now: u64) -> Option<u64> {
    const DAY: i64 = 86_400;
    let age = now as i64 - crate::time::secs_of(date)?;
    (-DAY < age && age < DAY).then_some(age.max(0) as u64)
}

/// One copy of a mod against another (`a` against `b`): by Modrinth's dates when both are known there, else by the
/// numbers in the files. Each is (its version on Modrinth, its version as written); `free_names`: `a`'s written
/// version is Modrinth's name for it, free text ("mc1.21-2.0") that cannot be held against a number from a jar.
/// None when there is no honest way to tell.
pub(crate) fn newer(a: (Option<&Remote>, &str), b: (Option<&Remote>, &str), free_names: bool) -> Option<Ordering> {
    if let (Some(x), Some(y)) = (a.0, b.0) {
        if x.version_id == y.version_id {
            return Some(Ordering::Equal);
        }
        if x.project == y.project && !x.date.is_empty() && !y.date.is_empty() {
            return Some(x.date.cmp(&y.date));
        }
    }
    let (x, y) = (a.1, b.1);
    if !x.bytes().any(|c| c.is_ascii_digit()) || !y.bytes().any(|c| c.is_ascii_digit()) {
        return None;
    }
    if x == y {
        return Some(Ordering::Equal);
    }
    (!free_names).then(|| cmp_ver(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(r: &str) -> Dep {
        Dep { id: "x".into(), any: vec![r.into()] }
    }

    /// Less than a day old by this computer's clock; a clock a little slow does not hide it, one set to another year
    /// says nothing.
    #[test]
    fn at_least_this() {
        for (rule, want) in [(">=0.19.4", Some("0.19.4")), ("[21.1.247,]", Some("21.1.247")), ("[21.1.219,)", Some("21.1.219")), (">=1.12-", Some("1.12")), (">=1 <2", None), ("[1,2)", None), ("(1,)", None), ("~1.2", None), ("[1.2]", None), ("*", None)] {
            assert_eq!(at_least(rule), want, "{rule}");
        }
    }

    #[test]
    fn versions_less_than_a_day_old() {
        let now = crate::time::secs_of("2026-12-23T12:00:00Z").unwrap() as u64;
        let age = |date: &str| fresh(date, now);
        assert_eq!(age("2026-12-23T10:00:00.123Z"), Some(7200));
        assert_eq!(age("2026-12-22T12:00:01Z"), Some(86_399));
        assert_eq!(age("2026-12-22T12:00:00Z"), None, "a day old");
        assert_eq!(age("2026-12-23T15:00:00Z"), Some(0), "the clock is three hours slow: just now");
        assert_eq!(age("2027-06-01T00:00:00Z"), None, "a clock set wrong");
        assert_eq!((age(""), age("2026-12-23")), (None, None), "no time known");
    }

    #[test]
    fn fabric_rules() {
        assert_eq!(allows(&dep("~26.3-"), "26.3", false), Some(true));
        assert_eq!(allows(&dep("~26.3-"), "26.4", false), Some(false));
        assert_eq!(allows(&dep(">=26.2"), "26.3", false), Some(true));
        assert_eq!(allows(&dep(">=0.19.3"), "0.20.1", false), Some(true));
        assert_eq!(allows(&dep(">=0.21"), "0.20.1", false), Some(false));
        assert_eq!(allows(&dep(">=1.13.9+kotlin.2.3.10"), "1.14.2+kotlin.2.4.21", false), Some(true));
        assert_eq!(allows(&dep("1.21.x"), "1.21.11", false), Some(true));
        assert_eq!(allows(&dep("1.21.x"), "1.22", false), Some(false));
        assert_eq!(allows(&dep(">=1.0 <2"), "1.5", false), Some(true));
        assert_eq!(allows(&dep("*"), "1.5", false), Some(true));
        // Right Click Harvest asks JamLib for ">=2.3.1+26.3.x": the «x» is in the build's name.
        for (rule, version, fits) in [
            (">=2.3.1+26.3.x", "2.3.3+26.3.x", true), (">=2.3.1+26.3.x", "2.3.1+26.3.x", true), (">=2.3.1+26.3.x", "2.3.0+26.3.x", false),
            ("~2.3.1+26.3.x", "2.3.3+26.3.x", true), ("~2.3.1+26.3.x", "2.4.0+26.3.x", false),
            ("^2.3.1+26.3.x", "2.4.0+26.3.x", true), ("^2.3.1+26.3.x", "3.0.0+26.3.x", false),
            ("2.3.x+26.3.x", "2.3.3+26.3.x", true), ("<2.3.3-+build.x", "2.3.3-beta.1", false),
        ] {
            assert_eq!(allows(&dep(rule), version, false), Some(fits), "{version} for {rule}");
        }
        // "0.9.3-": 0.9.3 with its pre-releases (Voxy asks Sodium for ">=0.9.3- <=0.9.3").
        assert_eq!(allows(&dep(">=0.9.3- <=0.9.3"), "0.9.3-beta.4+mc26.3", false), Some(true));
        assert_eq!(allows(&dep(">=0.9.3- <=0.9.3"), "0.9.2+mc26.3", false), Some(false));
        assert_eq!(allows(&dep("<0.9.3-"), "0.9.3-beta.1", false), Some(false));
        assert_eq!(allows(&dep("<=0.9.3-beta.1"), "0.9.2+mc26.3", false), Some(true));
    }

    /// Snapshots of the game, as Fabric Loader 0.20.1 itself answers; of a weekly one nothing is told.
    #[test]
    fn fabric_rules_for_a_snapshot() {
        let game = |rule: &str, v: &str| allows(&Dep { id: "minecraft".into(), any: vec![rule.into()] }, v, false);
        for (mc, as_fabric) in [
            ("26.4-snapshot-8", "26.4-alpha.8"), ("26.4-pre-1", "26.4-pre.1"), ("26.4-rc-2", "26.4-rc.2"), ("26.3.1-rc-1", "26.3.1-rc.1"),
            ("1.21.6-pre1", "1.21.6-beta.1"), ("1.21.9-rc1", "1.21.9-rc.1"), ("1.16-pre3", "1.16-rc.3"), ("1.21.11", "1.21.11"),
        ] {
            assert_eq!(game_as_fabric(mc).as_deref(), Some(as_fabric), "{mc}");
        }
        assert_eq!(game("26.4-alpha.8", "26.4-snapshot-8"), Some(true));
        assert_eq!(game("<26.4-beta.1", "26.4-snapshot-8"), Some(true));
        assert_eq!(game(">=26.4-alpha.9", "26.4-snapshot-8"), Some(false));
        assert_eq!(game(">=1.21.10", "25w41a"), None);
        assert_eq!(allows(&dep("~1"), "1.21", false), Some(false));
    }

    #[test]
    fn maven_rules() {
        assert_eq!(allows(&dep("[1.20,1.21)"), "1.20.1", true), Some(true));
        assert_eq!(allows(&dep("[1.20,1.21)"), "1.21", true), Some(false));
        assert_eq!(allows(&dep("[47,)"), "47.2.0", true), Some(true));
        assert_eq!(allows(&dep("1.20.1"), "1.19", true), Some(true));
        // Several ranges: any of them; an open end with either bracket; one version alone.
        for (rule, yes, no) in [("[1.19,1.19.3),[1.20,1.21)", "1.20.1", "1.19.4"), ("[1.20.1,]", "1.20.1", "1.20"), ("[1.20.1]", "1.20.1", "1.20.2")] {
            assert_eq!((allows(&dep(rule), yes, true), allows(&dep(rule), no, true)), (Some(true), Some(false)), "{rule}");
        }
    }

    /// Which of two rules asks for more: only that one needs a look.
    #[test]
    fn a_rule_covers_a_narrower_one() {
        for (wide, narrow) in [
            ("[21.1.169,)", "[21.1.262,)"), ("[1,2]", "[1,2)"), ("[1,2]", "(1,2]"), ("(,2)", "[1,1.5]"), ("[1,3)", "[2]"), ("", "[1,)"), ("1.0", "[1,)"),
            ("[1,2),[3,4)", "[3.1,3.2]"), ("[1,)", "[1.0,)"),
        ] {
            assert!(covers(&dep(wide), &dep(narrow)), "{wide} and {narrow}");
        }
        for (a, b) in [("[1,2)", "[1,2]"), ("(1,2)", "[1,2)"), ("[1,2)", "[1,)"), ("[1,2)", "[1.5,3)"), ("[1,2),[3,4)", "[1,4)"), ("[1,)", ""), ("[1,2", "[1,1.5]")] {
            assert!(!covers(&dep(a), &dep(b)), "{a} and {b}");
        }
    }

    /// Versions as Maven orders them: a letter or a word it does not know comes after the version, not before it, and
    /// numbers after a dash go on. Forge and NeoForge let all of these in, and each was told to be too old.
    #[test]
    fn maven_order() {
        for (rule, version) in [
            ("[1.0.12,)", "1.0.12a"),
            ("[2.5.5,)", "2.5.5-1.18.2"),
            ("[0.6.11,0.6.12)", "0.6.11-22"),
            ("[1.20.1,)", "1.20.1-1.5.2-neoforge"),
            ("[1.20.1-,)", "1.20.1-1.5.2-neoforge"),
            ("[1.20.1-1.2.2a,)", "1.20.1-1.2.5"),
            ("[1.1.8,1.1.9)", "1.1.8-hotfix"),
        ] {
            assert_eq!(allows(&dep(rule), version, true), Some(true), "{version} in {rule}");
        }
        assert_eq!(allows(&dep("[1.2,)"), "1.2-beta.1", true), Some(false), "a word it does know");
        // From the oldest; the versions in one place are the same.
        let order: [&[&str]; 13] = [
            &["1-alpha", "1.0.0-alpha", "1a0"], &["1-alpha-2", "1a2"], &["1-beta-1", "1b1"], &["1-milestone"], &["1-rc", "1-cr", "1.0-rc"], &["1-snapshot"],
            &["1", "1.0", "1.0.0", "1-ga", "1.final", "1-release", "1-0"], &["1-sp"], &["1-hotfix"], &["1-1", "1-01"], &["1.1"], &["1.10", "1.010"], &["2.0.0.0"],
        ];
        for (i, a) in order.iter().enumerate() {
            for (j, b) in order.iter().enumerate() {
                for (x, y) in a.iter().flat_map(|x| b.iter().map(move |y| (x, y))) {
                    assert_eq!(maven_cmp(x, y), i.cmp(&j), "{x} and {y}");
                }
            }
        }
    }

    /// The older versions the loaders count as the same as theirs.
    #[test]
    fn versions_counted_as_the_same() {
        let also = |loader, mc, id, rule| also(loader, mc, id).and_then(|v| allows(&dep(rule), v, true));
        assert_eq!(also("neoforge", "1.21.1", "minecraft", "[1.21,1.21.1)"), Some(true));
        // One range with an extra comma: its end is «1.19.1,1.19.2», which Maven puts right after 1.19.1.
        assert_eq!(allows(&dep("[1.19.0,1.19.1,1.19.2)"), "1.19.2", true), Some(false));
        assert_eq!(also("forge", "1.19.2", "minecraft", "[1.19.0,1.19.1,1.19.2)"), Some(true));
        assert_eq!(also("forge", "1.20.1", "minecraft", "[1.20,1.20.1)"), None);
    }

    /// A range a mod's file ends with a letter of more than one byte (a full-width bracket) is not sliced in the middle
    /// of that letter: the checks, and with them the release build, used to fall at every start. Random rules and
    /// versions of tricky letters through both readers find no other fall.
    #[test]
    fn odd_rules_do_not_fall() {
        assert_eq!(allows(&dep("[1.20,1.21）"), "1.20.1", true), None);
        let toks = ["[", "]", "(", ")", ",", ".", "-", "+", "x", "*", ">=", "<", "~", "^", " ", "1", "26", "ж", "）", "😀", "v", "beta"];
        let mut seed: u64 = 7;
        let mut rnd = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n
        };
        for _ in 0..20000 {
            let mut text = |n: usize| (0..n).map(|_| toks[rnd(toks.len())]).collect::<String>();
            let (r, v) = (text(8), text(5));
            for maven in [true, false] {
                let _ = allows(&dep(&r), &v, maven);
            }
            let _ = cmp_ver(&r, &v);
            assert_eq!(maven_cmp(&r, &v), maven_cmp(&v, &r).reverse(), "{r} and {v}");
        }
    }

    #[test]
    fn version_order() {
        assert_eq!(cmp_ver("8.83", "8.72"), Ordering::Greater);
        assert_eq!(cmp_ver("0.165.2+26.3", "0.165.0+26.3"), Ordering::Greater);
        assert_eq!(cmp_ver("1.0.0-beta.2", "1.0.0"), Ordering::Less);
        assert_eq!(cmp_ver("1.0.0-beta.10", "1.0.0-beta.2"), Ordering::Greater);
        assert!(pre_release("v1.0.0-beta.2") && !pre_release("1.0.0") && !pre_release("1.0.0+26.3-2"));
    }

    /// Modrinth's dates decide only for one project; Modrinth's free names are not held against jar numbers.
    #[test]
    fn which_copy_is_newer() {
        let remote = |project: &str, id: &str, date: &str| Remote { project: project.into(), version_id: id.into(), date: date.into(), ..Default::default() };
        let (old, new) = (remote("p", "1", "2026-01-01"), remote("p", "2", "2026-03-01"));
        assert_eq!(newer((Some(&new), "mc1.21-b"), (Some(&old), "a"), true), Some(Ordering::Greater));
        assert_eq!(newer((Some(&old), "1.0"), (Some(&old), "2.0"), false), Some(Ordering::Equal));
        let other = remote("q", "3", "2027-01-01");
        assert_eq!(newer((Some(&other), "1.0"), (Some(&old), "2.0"), false), Some(Ordering::Less), "another project: the numbers");
        assert_eq!(newer((Some(&other), "mc1.21-3"), (Some(&old), "2.0"), true), None, "a free name says nothing");
        assert_eq!(newer((None, "${version}"), (None, "1.2"), false), None);
        assert_eq!(newer((None, "1.2"), (None, "1.2"), false), Some(Ordering::Equal));
    }
}
