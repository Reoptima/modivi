//! Version numbers and the rules mods write about them: Fabric's and Quilt's (">=1.2 <2", "1.21.x"), Forge's and
//! NeoForge's Maven ranges ("[1.20,1.21)"), and which of two copies of a mod is newer.

use crate::game::model::{Dep, Remote};
use std::cmp::Ordering;

/// NeoForge lets a mod in when its rule for the game or for NeoForge fails, but would pass for an older version
/// it counts as the same (FancyModLoader's `VersionSupportMatrix`): mods made for 1.21 run on 1.21.1, and many
/// of them still say "[1.21,1.21.1)". The version to try instead, for game version `mc` and dependency `id`.
pub(crate) fn neoforge_also(mc: &str, id: &str) -> Option<&'static str> {
    match (mc, id) {
        ("1.21.1", "minecraft") => Some("1.21"),
        ("1.21.1", "neoforge") => Some("21.0.166"),
        ("1.21.8", "minecraft") => Some("1.21.7"),
        _ => None,
    }
}

/// Does version `v` satisfy dependency `d`? None when we can't tell.
pub(crate) fn allows(d: &Dep, v: &str, maven: bool) -> Option<bool> {
    if d.any.is_empty() {
        return Some(true);
    }
    if !v.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let res: Vec<Option<bool>> = d.any.iter().map(|r| if maven { maven_ok(r, v) } else { fabric_ok(r, v) }).collect();
    if res.contains(&Some(true)) {
        Some(true)
    } else if res.contains(&None) {
        None
    } else {
        Some(false)
    }
}

/// Fabric/Quilt rules: ">=1.2 <2", "~26.3-", "^1.0", "1.21.x", "*". Space means "and".
fn fabric_ok(rule: &str, v: &str) -> Option<bool> {
    let mut all = true;
    for term in rule.split_whitespace() {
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
                "~" => c.is_ge() && same(want.len().clamp(1, 2)),
                "^" => c.is_ge() && same(1),
                _ => c.is_eq(),
            }
        };
        all &= ok;
    }
    Some(all)
}

/// Forge/Maven ranges: "[1.20,1.21)", "[47,)". A bare version is only a recommendation.
fn maven_ok(r: &str, v: &str) -> Option<bool> {
    let r = r.trim();
    let (Some(open), Some(close)) = (r.chars().next(), r.chars().last()) else { return Some(true) };
    if !matches!(open, '[' | '(') || r.len() < 2 {
        return Some(true);
    }
    let inner = &r[1..r.len() - close.len_utf8()]; // `open` is one byte; `close` may be any letter
    if inner.contains(['[', ']', '(', ')']) {
        return None; // several ranges at once — rare, not worth the code
    }
    let (lo, hi) = inner.split_once(',').unwrap_or((inner, inner));
    let (lo, hi) = (lo.trim(), hi.trim());
    let lo_ok = lo.is_empty() || if open == '[' { cmp_ver(v, lo).is_ge() } else { cmp_ver(v, lo).is_gt() };
    let hi_ok = hi.is_empty() || if close == ']' { cmp_ver(v, hi).is_le() } else { cmp_ver(v, hi).is_lt() };
    Some(lo_ok && hi_ok)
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
        // "0.9.3-": 0.9.3 with its pre-releases (Voxy asks Sodium for ">=0.9.3- <=0.9.3").
        assert_eq!(allows(&dep(">=0.9.3- <=0.9.3"), "0.9.3-beta.4+mc26.3", false), Some(true));
        assert_eq!(allows(&dep(">=0.9.3- <=0.9.3"), "0.9.2+mc26.3", false), Some(false));
        assert_eq!(allows(&dep("<0.9.3-"), "0.9.3-beta.1", false), Some(false));
        assert_eq!(allows(&dep("<=0.9.3-beta.1"), "0.9.2+mc26.3", false), Some(true));
    }

    #[test]
    fn maven_rules() {
        assert_eq!(allows(&dep("[1.20,1.21)"), "1.20.1", true), Some(true));
        assert_eq!(allows(&dep("[1.20,1.21)"), "1.21", true), Some(false));
        assert_eq!(allows(&dep("[47,)"), "47.2.0", true), Some(true));
        assert_eq!(allows(&dep("1.20.1"), "1.19", true), Some(true));
    }

    /// A range a mod's file ends with a letter of more than one byte (a full-width bracket) is read, not sliced in
    /// the middle of that letter: the checks, and with them the release build, used to fall at every start. Random
    /// rules and versions of tricky letters through both readers find no other fall.
    #[test]
    fn odd_rules_do_not_fall() {
        assert_eq!(allows(&dep("[1.20,1.21）"), "1.20.1", true), Some(true));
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
