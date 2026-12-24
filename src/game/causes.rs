//! One cause, one card: problems that one button mends together are told as one. Five mods without the same library are
//! one mod to download, six mods made for another loader are one answer to give. By what a problem is about (`Cause`) and
//! what its button does (`Fix`), never by its words. A card promises that its button mends all it names, so where that is
//! not known for sure the problems stay apart.

use super::model::{Cause, Dep, Issue, Item, Level, Local, Remote, Report, Suit, Unfit, loader_name, loader_title};
use super::together::{Found, Lack};
use super::version::allows;
use crate::apply::Fix;
use std::collections::HashMap;

/// What the problems of a card have in common.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum What {
    One,             // nothing: a problem of its own
    Missing(String), // the mod with this id is not there
    Version(String), // it, or the loader, is there in another version
    Game,            // made for another version of the game, with no other version known
    Loader(String),  // made for another loader (which)
    Packs,           // resource packs the game will switch off
    Client,          // mods for the game alone, on a server
}

pub(crate) struct Card<'a> {
    pub what: What,
    pub of: Vec<&'a Issue>,
    also: Vec<&'a Issue>, // problems of another kind that the same button mends
}

/// How many names a card has room for; the rest are a number, with a hint.
pub(crate) const NAMES: usize = 3;

fn what(r: &Report, i: &Issue) -> What {
    match &i.cause {
        Some(Cause::Missing(_, id)) if !matches!(i.fix, Some((_, Fix::Enable(_)))) => What::Missing(id.clone()),
        Some(Cause::Version(at, id)) if id == "minecraft" => if i.off && r.items[*at].previous.is_none() { What::Game } else { What::One },
        Some(Cause::Version(_, id)) => What::Version(id.clone()),
        Some(Cause::Unfit(Unfit::Loader, at)) => What::Loader(r.items[*at].local.loaders.iter().map(|l| loader_name(l)).collect::<Vec<_>>().join(" / ")),
        Some(Cause::Unfit(Unfit::Pack, _)) if matches!(i.fix, Some((_, Fix::Toggle { .. }))) => What::Packs,
        Some(Cause::Unfit(Unfit::Client, _)) => What::Client,
        _ => What::One,
    }
}

/// What the mod of `i` asks of the one its problem is about: the rules, and whether they are Maven's.
fn rules<'a>(r: &'a Report, i: &Issue) -> Option<(Vec<&'a Dep>, bool)> {
    let Some(Cause::Missing(at, id) | Cause::Version(at, id)) = &i.cause else { return None };
    let it = &r.items[*at];
    let list: Vec<&Dep> = it.needs().chain(it.bounds()).filter(|d| d.id == *id).collect();
    (!list.is_empty()).then_some((list, it.local.maven))
}

/// Whether what mends `a` mends `b` for sure: both take the version the button brings, or both ask for the same.
fn alike(r: &Report, a: &Issue, b: &Issue) -> bool {
    let (Some((x, mx)), Some((y, my))) = (rules(r, a), rules(r, b)) else { return false };
    if mx == my && x.iter().map(|d| &d.any).eq(y.iter().map(|d| &d.any)) {
        return true;
    }
    let all = || x.iter().map(|d| (*d, mx)).chain(y.iter().map(|d| (*d, my)));
    let both = |v: &str| all().all(|(d, maven)| allows(d, v, maven) == Some(true));
    match a.fix.as_ref().map(|(_, f)| f) {
        Some(Fix::Install { .. }) => r.suits.get(&x[0].id).is_some_and(|s| all().all(|(d, maven)| s.takes(d, maven) == Some(true))),
        Some(Fix::Update { new, .. }) => both(&new.version),
        Some(Fix::Loader { version, .. }) => both(version),
        _ => a.link.is_some() && r.loader_latest.as_deref().is_some_and(both),
    }
}

impl<'a> Card<'a> {
    fn takes(&self, r: &Report, kind: &What, i: &Issue) -> bool {
        let first = self.of[0];
        let same = match (&first.fix, &i.fix) {
            (Some((_, a)), Some((_, b))) => a == b,
            (None, None) => first.link == i.link,
            _ => false,
        };
        match kind {
            What::One => false,
            _ if self.what != *kind || first.off != i.off => false,
            // Each is switched off: that needs no version.
            What::Missing(_) | What::Version(_) => i.off || same && (first.fix.is_none() && matches!(kind, What::Missing(_)) || alike(r, first, i)),
            _ => true,
        }
    }

    /// The very button of this card mends `i` too, and nothing about it is in doubt.
    fn shares(&self, kind: &What, i: &Issue) -> bool {
        let sure = |i: &Issue| !i.off && i.fix.is_some();
        matches!(kind, What::One) && sure(i) && self.of.iter().all(|a| sure(a) && a.fix.as_ref().map(|f| &f.1) == i.fix.as_ref().map(|f| &f.1))
    }

    pub fn level(&self) -> Level {
        self.of[0].level
    }

    /// The problem, where it is one of its own.
    pub fn one(&self) -> Option<&'a Issue> {
        (self.of.len() == 1 && self.also.is_empty()).then(|| self.of[0])
    }

    /// By what it is known after a change, whatever the number of mods in it.
    pub fn key(&self) -> String {
        if self.what == What::One { self.of[0].text.clone() } else { format!("{:?}", self.what) }
    }

    /// What its button does: one deed, or the same with each file.
    pub fn fixes(&self) -> Vec<&'a Fix> {
        let mut out: Vec<&Fix> = Vec::new();
        for (_, f) in self.of.iter().filter_map(|i| i.fix.as_ref()) {
            if !out.contains(&f) {
                out.push(f);
            }
        }
        out
    }

    pub fn title(&self, r: &Report) -> String {
        let n = self.of.len();
        if n == 1 {
            return self.of[0].text.clone();
        }
        match &self.what {
            What::One => self.of[0].text.clone(),
            What::Missing(id) => {
                let version = apart(r, id).map_or("none", |s| s.version.as_str());
                t!("causes-missing", mod = name(r, id), version = version)
            }
            What::Version(id) => t!("causes-version", mod = name(r, id)),
            What::Game => t!("causes-game", n = n, have = &r.profile.mc),
            What::Loader(wants) => t!("causes-loader", n = n, wants = wants, have = loader_name(&r.profile.loader)),
            What::Packs => t!("causes-packs", n = n),
            What::Client => t!("causes-client", n = n),
        }
    }

    /// Whom it is about, each once.
    pub fn names(&self, r: &Report) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for i in self.of.iter().filter(|_| self.of.len() > 1) {
            let Some(Cause::Missing(at, _) | Cause::Version(at, _) | Cause::Unfit(_, at)) = &i.cause else { continue };
            let name = r.items[*at].name().to_string();
            if !out.contains(&name) {
                out.push(name);
            }
        }
        out
    }

    /// The line under the title: whom it is about, and what else is to know. `short`: of many names the first ones, and
    /// how many more there are, marked for a hint (`ui::term`) under «pages-rest». Empty: the title says it all.
    pub fn line(&self, r: &Report, short: bool) -> String {
        let names = self.names(r);
        let sep = t!("common-list-sep");
        let list = match short && names.len() > NAMES + 1 {
            true => t!("causes-more", names = names[..NAMES].join(&sep), n = names.len() - NAMES),
            false => names.join(&sep),
        };
        let mut lines = Vec::new();
        if !names.is_empty() {
            lines.push(match &self.what {
                What::Missing(id) => {
                    let search = if !self.of[0].off { "none" } else if r.not_out.contains(id) { "unfit" } else { "failed" };
                    t!("causes-needed", names = list, search = search)
                }
                What::Version(_) => t!("causes-version-needed", names = list),
                _ => list,
            });
        }
        lines.extend(self.also.iter().map(|i| i.text.clone()));
        lines.join("\n")
    }

    /// The words on its button.
    pub fn button(&self, r: &Report) -> Option<String> {
        let n = self.fixes().len();
        let (label, fix) = self.of.iter().find_map(|i| i.fix.as_ref())?;
        Some(match (&self.what, fix) {
            (What::Missing(id), Fix::Install { .. }) if let Some(s) = apart(r, id) => t!("causes-download", mod = name(r, id), version = &s.version),
            _ if n == 1 => label.clone(),
            (What::Packs, _) => t!("causes-keep"),
            (_, Fix::Backup(_)) => t!("causes-remove", n = n),
            _ => t!("causes-off", n = n),
        })
    }
}

/// The version of the lacking mod `id` that the button brings, where a mod here does not take it.
fn apart<'a>(r: &'a Report, id: &str) -> Option<&'a Suit> {
    let one = |i: &Item| i.needs().any(|d| d.id == id && r.suits.get(id).is_some_and(|s| s.takes(d, i.local.maven) == Some(false)));
    r.suits.get(id).filter(|_| r.items.iter().any(|i| i.enabled && one(i)))
}

/// A mod, or the loader, by its id: as Modrinth, its file or its makers call it.
fn name(r: &Report, id: &str) -> String {
    let here = || r.items.iter().find(|it| it.enabled && it.local.provides.iter().any(|(p, _)| p == id)).map(|it| it.name().to_string());
    match r.missing_titles.get(id).cloned().or_else(here) {
        Some(name) => name,
        None if id == r.profile.loader || id == "fabricloader" || id == "quilt_loader" => loader_title(&r.profile.loader),
        None => super::checks::builtin_name(id).to_string(),
    }
}

/// The problems of `r` (`issues`: its own, or those of the same files after a change), as cards, in their order.
pub(crate) fn cards<'a>(r: &Report, issues: impl IntoIterator<Item = &'a Issue>) -> Vec<Card<'a>> {
    let mut out: Vec<Card> = Vec::new();
    for i in issues {
        let kind = what(r, i);
        if let Some(c) = out.iter_mut().find(|c| c.takes(r, &kind, i)) {
            c.of.push(i);
        } else if let Some(c) = out.iter_mut().find(|c| c.shares(&kind, i)) {
            c.also.push(i);
        } else {
            out.push(Card { what: kind, of: vec![i], also: Vec::new() });
        }
    }
    // What a mod is at odds with is told first: the version that comes, then who does not take it.
    for k in 0..out.len() {
        let What::Version(id) = &out[k].what else { continue };
        if let Some(at) = out.iter().rposition(|c| c.what == What::Missing(id.clone())).filter(|&at| at > k) {
            out[k..=at].rotate_right(1);
        }
    }
    out
}

/// The problems of the game shown that are not just notes.
pub(crate) fn problems(r: &Report) -> Vec<Card<'_>> {
    cards(r, r.issues.iter().filter(|i| i.level != Level::Info))
}

/// The same problems where each has one line and one button at most: those of a card become one. Cards whose button does
/// something with each file stay apart.
pub(crate) fn merged(r: &Report, issues: &[Issue]) -> Vec<Issue> {
    let mut out = Vec::new();
    for c in cards(r, issues) {
        if c.one().is_some() || c.fixes().len() > 1 {
            out.extend(c.of.iter().chain(&c.also).map(|i| (*i).clone()));
            continue;
        }
        let first = c.of[0].clone();
        let fix = first.fix.clone().map(|(_, f)| (c.button(r).unwrap_or_default(), f));
        out.push(Issue { text: format!("{}\n{}", c.title(r), c.line(r, false)), fix, ..first });
    }
    out
}

/// How many versions of a lacking mod are read before it is left as it is.
const TRIES: usize = 6;

/// What came of looking for a version of a lacking mod.
#[derive(Debug, PartialEq)]
enum Pick {
    Suits(Suit),
    NotOut,  // no version there would do for anyone
    Unknown, // some could not be read
}

/// Of a lacking mod's versions (`options`, the newest first) the one that suits the most of the mods that need it: the
/// newest is not always it. `read`: what a version says of itself; the number on its page is only a hint.
fn pick(id: &str, rules: &[(Dep, bool)], options: &[Remote], read: impl Fn(&Remote) -> Option<Local>) -> Pick {
    let mut order: Vec<&Remote> = options.iter().collect();
    order.sort_by_key(|v| rules.iter().filter(|(d, maven)| allows(d, &v.version, *maven) == Some(false)).count());
    let (mut best, mut unsure) = (None::<(usize, Suit)>, order.len() > TRIES);
    for v in order.into_iter().take(TRIES) {
        let Some(l) = read(v) else {
            unsure = true;
            continue;
        };
        let gives: Vec<String> = l.provides.iter().filter(|(p, _)| p == id).map(|(_, v)| v.clone()).collect();
        if gives.is_empty() {
            unsure |= !l.unread.is_empty();
            continue;
        }
        let s = Suit { version_id: v.version_id.clone(), version: v.version.clone(), gives };
        let n = rules.iter().filter(|(d, maven)| s.takes(d, *maven) != Some(false)).count();
        if n > best.as_ref().map_or(0, |(most, _)| *most) {
            best = Some((n, s));
        }
        if n == rules.len() {
            break;
        }
    }
    match best {
        Some((_, s)) => Pick::Suits(s),
        None if unsure => Pick::Unknown,
        None => Pick::NotOut,
    }
}

/// Finds the version of each lacking mod (`found`: as Modrinth has them) that suits those that need it, for the buttons
/// to bring that one; a mod with none leaves `found`, and nothing offers it. `look`: the versions there are for the game.
pub(crate) fn settle(r: &mut Report, found: &mut HashMap<String, (String, String)>, look: impl Fn(Vec<Lack>) -> Vec<Found>, read: impl Fn(&Remote) -> Option<Local> + Sync) {
    let lack: Vec<Lack> = super::checks::lacked(r)
        .into_iter()
        .filter(|(id, rules)| found.contains_key(id) && rules.iter().any(|(d, _)| !d.any.is_empty() && !d.any.iter().any(|v| v == "*")))
        .map(|(id, rules)| Lack { projects: vec![found[&id].0.clone()], id, rules })
        .collect();
    if lack.is_empty() {
        return;
    }
    let options: Vec<Found> = look(lack.clone()).into_iter().filter(|f| found.get(&f.id).is_some_and(|(project, _)| *project == f.project)).collect();
    let picks = crate::net::each(&options, 6, |f| {
        let rules = lack.iter().find(|l| l.id == f.id).map_or(&[][..], |l| &l.rules);
        (f.id.clone(), pick(&f.id, rules, &f.options, &read))
    });
    for (id, p) in picks {
        match p {
            Pick::Suits(s) => _ = r.suits.insert(id, s),
            Pick::NotOut => {
                found.remove(&id);
                r.not_out.insert(id);
            }
            Pick::Unknown => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{checks, model::{Kind, Profile}, scan::relations};
    use crate::testkit::{fabric, fabric_game, fabric_mod, item};

    fn game(p: Profile, items: Vec<Item>, found: &[&str], options: &[(&str, &str)]) -> Report {
        crate::i18n::set("ru");
        let mut r = Report { profile: p, items, online: Some(String::new()), ..Default::default() };
        relations(&mut r);
        let mut found: HashMap<String, (String, String)> = found.iter().map(|id| (id.to_string(), (format!("p-{id}"), format!("{id} by name")))).collect();
        r.missing_titles = found.iter().map(|(id, (_, title))| (id.clone(), title.clone())).collect();
        let look = |lack: Vec<Lack>| lack.into_iter().map(|l| Found { options: options.iter().map(|(page, _)| Remote { version_id: format!("v{page}"), version: page.to_string(), ..Default::default() }).collect(), project: format!("p-{}", l.id), id: l.id, sure: true, ..Default::default() }).collect();
        let read = |v: &Remote| {
            let (_, own) = options.iter().find(|(page, _)| *page == v.version)?;
            (*own != "?").then(|| Local { provides: vec![("lib".into(), own.to_string())], ..Default::default() })
        };
        settle(&mut r, &mut found, look, read);
        r.issues = checks::check(&r, &found).0;
        r
    }

    fn told(r: &Report) -> Vec<(String, String, String, usize)> {
        problems(r).iter().map(|c| (c.title(r), c.line(r, true), c.button(r).unwrap_or_default(), c.fixes().len())).collect()
    }

    fn needs(id: &str, rule: &str) -> Item {
        fabric_mod(&format!("{id}.jar"), id, "1", &[("lib", rule)], &[])
    }

    /// A library four mods lack is one card with one button, and it is gone at once.
    #[test]
    fn one_library_is_one_card() {
        let r = game(fabric_game(), vec![needs("a", ">=26"), needs("b", "*"), needs("c", ">=26.3"), needs("d", "*")], &["lib"], &[("26.3.0", "26.3.0")]);
        assert_eq!(told(&r), [("Не хватает мода «lib by name»".into(), "Он нужен модам: a, b, c, d.".into(), "Скачать «lib by name»".into(), 1)]);
        assert!(matches!(problems(&r)[0].fixes()[0], Fix::Install { version: Some(v), .. } if v == "v26.3.0"));
        assert_eq!((0..4).filter(|&i| r.problems(i).next().is_some()).count(), 4, "each mod is red in its list");
    }

    /// Different versions: the button brings the one that suits the most, though a newer one is out; the mod it does not
    /// suit has a card of its own, which says so, and no second button brings the same library.
    #[test]
    fn different_versions_are_apart() {
        let r = game(fabric_game(), vec![needs("a", "2.x"), needs("b", ">=2.1 <3"), needs("c", "1.x")], &["lib"], &[("3.0", "3.0"), ("2.4", "2.4"), ("1.9", "1.9")]);
        let all = told(&r);
        assert_eq!(all.len(), 2, "{all:?}");
        assert!(all[0].0.contains("Не хватает"), "the version that comes first, then who does not take it");
        let lib = &all[0];
        assert_eq!((lib.0.as_str(), lib.1.as_str(), lib.2.as_str()), ("Не хватает мода «lib by name» версии 2.4", "Он нужен модам: a, b.", "Скачать «lib by name» 2.4"));
        let c = &all[1];
        assert!(c.0.contains("«c»") && c.0.contains("2.4") && c.2 == "Выключить «c»", "{c:?}");
    }

    /// The versions could not be read, or the page tells another number than the file: nothing is joined on a guess; the
    /// same rule is no guess. None would do: nothing offers to download it.
    #[test]
    fn doubt_keeps_them_apart() {
        let r = game(fabric_game(), vec![needs("a", ">=2"), needs("b", ">=2.1"), needs("c", ">=2")], &["lib"], &[("2.4", "?")]);
        assert_eq!(told(&r).iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["Он нужен модам: a, c.", ""]);
        let r = game(fabric_game(), vec![needs("a", ">=2"), needs("b", ">=2.1")], &["lib"], &[("2.4", "1.0")]);
        let all = told(&r);
        assert!(all.len() == 1 && all[0].1.contains("Подходящей версии для твоей игры на Modrinth нет") && all[0].2 == "Выключить 2 мода", "{all:?}");
        // Nobody knows it at all.
        let r = game(fabric_game(), vec![needs("a", ">=2"), needs("b", "*")], &[], &[]);
        let all = told(&r);
        assert!(all.len() == 1 && all[0].1.contains("не получилось") && all[0].3 == 2, "{all:?}");
    }

    /// Mods for another loader and packs of another version: one card each, whatever the names.
    #[test]
    fn files_of_one_kind_are_one_card() {
        let forge = Profile { loader: "forge".into(), loader_ver: "47.4.0".into(), mc: "1.20.1".into(), ..Default::default() };
        let mut items: Vec<Item> = (0..6).map(|k| item(&format!("mods/m{k}.jar"), fabric(&format!("m{k}"), "1"))).collect();
        items.push(item("mods/one.jar", { let mut l = fabric("one", "1"); l.loaders = vec!["quilt".into()]; l }));
        let r = game(forge, items, &[], &[]);
        assert_eq!(told(&r), [
            ("6 модов сделаны для Fabric, а в этой игре Forge".into(), "m0, m1, m2 [и ещё 3](pages-rest)".into(), "Убрать 6 модов".into(), 6),
            (t!("scan-wrong-loader", name = "one", wants = "Quilt", have = "Forge"), String::new(), "Убрать".into(), 1),
        ]);
        assert_eq!(problems(&r)[0].line(&r, false), "m0, m1, m2, m3, m4, m5", "a screen reader hears them all");
    }

    /// A newer version of one mod is joined only for the mods whose rules its number meets.
    #[test]
    fn an_update_mends_those_it_suits() {
        for (new, cards) in [("2.5", 1), ("2.1", 2)] {
            let mut lib = fabric_mod("lib.jar", "lib", "1.0", &[], &[]);
            lib.update = Some(Remote { version: new.into(), file: "lib2.jar".into(), ..Default::default() });
            let r = game(fabric_game(), vec![needs("a", ">=2"), needs("b", ">=2.2"), lib], &[], &[]);
            assert_eq!(told(&r).len(), cards, "{new}: {:?}", told(&r));
            assert!(r.issues.iter().all(|i| matches!(i.fix, Some((_, Fix::Update { kind: Kind::Mod, .. })))));
        }
    }

    /// Where a line has one button at most: the same library once, files each on its own.
    #[test]
    fn lines_with_one_button() {
        let r = game(fabric_game(), vec![needs("a", ">=2"), needs("b", "*")], &["lib"], &[("2.4", "2.4")]);
        let one = merged(&r, &r.issues);
        assert_eq!(one.iter().map(|i| i.text.as_str()).collect::<Vec<_>>(), ["Не хватает мода «lib by name»\nОн нужен модам: a, b."]);
        let r = game(fabric_game(), vec![needs("a", ">=2"), needs("b", "*")], &[], &[]);
        assert_eq!(merged(&r, &r.issues).len(), 2);
    }
}
