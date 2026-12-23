//! Which updates go in as they are, which only together with others, and which not at all for now: a mod's new version may
//! not take another mod as it is here, nor another mod the new version. There is no choice in it: a new version at odds
//! with a mod as it is here is saved only by that mod's new version. So the answer is exact, as far as the mods write
//! the truth of themselves, and each update is told once why it cannot go in, not one problem after another.
//!
//! Worked out by the very checks the game is looked at with (`checks::Trial`), off the window's thread.

use super::checks::{Put, Trial};
use super::model::{Cause, Issue, Kind, Level, Local, Remote, Report};
use crate::apply::Fix;
use crate::net::modrinth::Peeked;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

/// The mods' updates in question by file, and the others there are.
pub(crate) struct Ask {
    pub asked: Vec<(PathBuf, Remote)>,
    pub more: Vec<(PathBuf, Remote)>, // not asked for: taken only where one asked for does not go in without it
    pub off: Vec<PathBuf>,            // mods in the way, to be switched off
}

/// What was read from Modrinth so far. Kept by the window, so asking again with a mod switched off reads nothing twice.
#[derive(Clone, Default)]
pub(crate) struct Read {
    pub news: HashMap<PathBuf, Result<Local, String>>, // the new versions: what each says of itself, or why it could not be read
    pub mods: HashMap<String, (String, String)>,       // the mods they lack here, by the id they want: (project, title)
    looked: HashSet<String>,                           // the ids looked for, found or not
}

/// A mod a new version needs and nobody here has: the id it wants, and which of Modrinth's projects it may be: those
/// the version requires on its page and that are not here either.
pub(crate) struct Lack {
    pub id: String,
    pub projects: Vec<String>,
}

/// A mod a line names.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Who {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
}

/// Why an update cannot go in.
#[derive(Clone, Debug)]
pub(crate) enum Why {
    Refuses(Who), // the new version does not take this mod in this version
    Refused(Who), // this mod does not take the new version
    Needs(Who),   // it goes in only with this one's new version, which cannot go in
    Other(Box<Issue>), // not about another mod here: the loader, the game, Java, a mod that is lacking
}

#[derive(Clone, Debug)]
pub(crate) struct Up {
    pub path: PathBuf,
    pub new: Remote,
    pub added: bool,          // not asked for: needed by one that is
    pub with: Vec<PathBuf>,   // the updates it does not go in without, theirs too
    pub why: Option<Why>,     // None: it can go in
    pub clash: bool,          // a mod here is in its way, not only the loader, the game or a mod that is lacking
    pub unread: Option<String>, // its new version was not read, and why: nothing is known of it
}

/// A mod in the way of updates that nothing here can mend.
#[derive(Clone, Debug)]
pub(crate) struct Blocker {
    pub who: Who,
    pub holds: usize,        // how many updates it is in the way of
    pub needed: bool,        // other mods need it: it cannot simply go
    pub frees: Vec<PathBuf>, // the updates that go in once it is switched off
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Study {
    pub ups: Vec<Up>, // in the order asked for, but those tied to each other stand together (`beside`)
    pub blockers: Vec<Blocker>,
    places: HashMap<PathBuf, usize>, // in `ups`, by file
    pub others: Vec<Issue>, // what keeps those out that no mod here is in the way of (`Up::clash`), each once
}

impl Study {
    pub fn up(&self, path: &PathBuf) -> Option<&Up> {
        self.ups.get(self.place(path)?)
    }

    pub fn place(&self, path: &PathBuf) -> Option<usize> {
        self.places.get(path).copied()
    }
}

/// Reads the new versions (`read`, not those in `had`) and works out the study: first those asked for, then those they
/// turn out to need, until there is nothing more to read. `find`: the mods they lack, on Modrinth.
pub(crate) fn study(r: &Report, ask: &Ask, mut had: Read, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked, find: impl Fn(Vec<Lack>) -> HashMap<String, (String, String)>) -> (Read, Study) {
    let mut want: Vec<(PathBuf, Remote)> = ask.asked.clone();
    loop {
        want.retain(|(p, _)| !had.news.contains_key(p));
        if !want.is_empty() {
            let (found, failed) = read(std::mem::take(&mut want));
            had.news.extend(found.into_iter().map(|(p, l)| (p, Ok(l))));
            had.news.extend(failed.into_iter().map(|(p, e)| (p, Err(e))));
        }
        let mut s = Search::new(r, ask, &had);
        let study = s.study();
        want = ask.more.iter().filter(|(p, _)| s.lacks.iter().any(|&i| &r.items[i].path == p)).cloned().collect();
        want.retain(|(p, _)| !had.news.contains_key(p));
        if !want.is_empty() {
            continue;
        }
        let lack: Vec<Lack> = s.lacking(&study).into_iter().filter(|l| !had.looked.contains(&l.id)).collect();
        if lack.is_empty() {
            return (had, study);
        }
        had.looked.extend(lack.iter().map(|l| l.id.clone()));
        let found = find(lack);
        if found.is_empty() {
            return (had, study);
        }
        had.mods.extend(found);
    }
}

/// An update that may go in: its new version, `None` where nothing is known of it.
struct New {
    at: usize,
    remote: Remote,
    local: Local,
    unread: Option<String>,
}

/// A set of updates grown from one until it breaks nothing it can help.
#[derive(Clone, Default)]
struct Grown {
    set: Vec<usize>, // items, in order
    by: HashMap<usize, usize>, // for which one of the set another was added
    stops: Rc<Vec<Issue>>, // what no update mends
}

/// The problems with these updates in and these mods off, by their places.
type Tried = HashMap<(Vec<usize>, Vec<usize>), Rc<Vec<Issue>>>;

struct Search<'a> {
    r: &'a Report,
    trial: Trial<'a>,
    news: HashMap<usize, New>, // by item
    asked: Vec<usize>,
    more: HashSet<usize>, // could be read
    off: Vec<usize>,
    lacks: HashSet<usize>, // of `more`: a problem turned on them, and they are not read
    seen: Tried,
}

impl<'a> Search<'a> {
    fn new(r: &'a Report, ask: &Ask, had: &Read) -> Self {
        let at: HashMap<&PathBuf, usize> = r.items.iter().enumerate().map(|(i, it)| (&it.path, i)).collect();
        let off: Vec<usize> = ask.off.iter().filter_map(|p| at.get(p).copied()).collect();
        let here = |list: &[(PathBuf, Remote)]| -> Vec<(usize, Remote)> {
            let of = |(p, n): &(PathBuf, Remote)| at.get(p).copied().filter(|i| r.items[*i].kind == Kind::Mod && !off.contains(i)).map(|i| (i, n.clone()));
            list.iter().filter_map(of).collect()
        };
        let (asked, more) = (here(&ask.asked), here(&ask.more));
        let mut news = HashMap::new();
        for (i, remote) in asked.iter().chain(&more) {
            let Some(l) = had.news.get(&r.items[*i].path) else { continue };
            let (local, unread) = match l {
                Ok(l) => (l.clone(), None),
                Err(e) => (unknown(&r.items[*i].local), Some(e.clone())),
            };
            news.entry(*i).or_insert(New { at: *i, remote: remote.clone(), local, unread });
        }
        let asked: Vec<usize> = asked.into_iter().map(|(i, _)| i).filter(|i| news.contains_key(i)).collect();
        let more = more.into_iter().map(|(i, _)| i).filter(|i| !news.contains_key(i)).collect();
        Search { r, trial: Trial::new(r, had.mods.clone()), news, asked, more, off, lacks: HashSet::new(), seen: HashMap::new() }
    }

    /// The problems these updates bring; `off`: with these mods switched off too.
    fn look(&mut self, set: &[usize], off: &[usize]) -> Rc<Vec<Issue>> {
        let key = (set.to_vec(), off.to_vec());
        if let Some(was) = self.seen.get(&key) {
            return was.clone();
        }
        let put: Vec<Put> = set.iter().map(|i| &self.news[i]).map(|n| Put { at: n.at, local: &n.local, remote: Some(&n.remote) }).collect();
        // Of two mods whose author only advises against having both, the loader warns and starts the game.
        let mut list: Vec<Issue> = self.trial.brings(&put, off).into_iter().filter(|i| i.level != Level::Info).collect();
        if !off.is_empty() && !set.is_empty() {
            // What switching those off brings by itself (worlds with their things) is told beside the button, not of the updates.
            let alone = self.look(&[], off);
            list.retain(|p| !alone.iter().any(|q| same(p, q)));
        }
        self.seen.entry(key).or_insert(Rc::new(list)).clone()
    }

    /// The mods a problem is between: who says it, then who it is about.
    fn parties(&self, p: &Issue) -> Vec<usize> {
        let gives = |id: &str| {
            let has = |l: &Local| l.provides.iter().any(|(x, _)| x == id);
            let mut all: Vec<usize> = (0..self.r.items.len()).filter(|&i| {
                let it = &self.r.items[i];
                it.kind == Kind::Mod && it.enabled && !self.off.contains(&i) && (has(&it.local) || self.news.get(&i).is_some_and(|n| has(&n.local)))
            }).collect();
            all.sort_by_key(|&i| self.r.items[i].local.id != id); // its own file before those that have it packed inside
            all
        };
        let mut out = match &p.cause {
            Some(Cause::Missing(i, id) | Cause::Version(i, id)) => std::iter::once(*i).chain(gives(id)).collect(),
            Some(Cause::Pair(_, i, o, id)) => [*i, *o].into_iter().chain(gives(id)).collect(),
            Some(Cause::File(i) | Cause::Note(_, i)) => vec![*i],
            // Not a mod, or one for another loader: its button takes it out.
            None => match &p.fix {
                Some((_, Fix::Backup(path) | Fix::Toggle { path, .. })) => self.r.items.iter().position(|it| &it.path == path).into_iter().collect(),
                _ => Vec::new(),
            },
        };
        let mut once = HashSet::new();
        out.retain(|i| once.insert(*i));
        out
    }

    /// The updates that may mend the problem `p`: of the mods it is between, those that have one and are not in `set`.
    fn may(&mut self, set: &[usize], p: &Issue) -> Vec<usize> {
        let mut out = self.parties(p);
        out.retain(|x| !set.contains(x));
        self.lacks.extend(out.iter().filter(|x| self.more.contains(x)));
        out.retain(|x| self.news.contains_key(x));
        out
    }

    /// Adds to `set` the updates it needs until it needs no more.
    fn grow(&mut self, mut g: Grown, off: &[usize], depth: usize) -> Grown {
        loop {
            let bad = self.look(&g.set, off);
            let may: Vec<Vec<usize>> = bad.iter().map(|p| self.may(&g.set, p)).collect();
            // Whether an update mends a problem does not hang on the other updates: only the mods the problem is between
            // count. So one try tells it of all problems that have a single way out.
            let all = may.iter().filter(|m| m.len() == 1).flatten().fold(g.set.clone(), |set, &x| with(&set, x));
            let after = self.look(&all, off);
            let (mut stops, mut add) = (Vec::new(), Vec::new());
            for (p, may) in bad.iter().zip(may) {
                let ways: Vec<usize> = match may[..] {
                    [_] => may.into_iter().filter(|_| !after.iter().any(|q| same(p, q))).collect(),
                    _ => may.into_iter().filter(|&x| !self.look(&with(&g.set, x), off).iter().any(|q| same(p, q))).collect(),
                };
                let Some(&first) = ways.first() else {
                    stops.push(p.clone());
                    continue;
                };
                let by = self.parties(p).into_iter().find(|i| g.set.contains(i)).or(g.set.first().copied());
                // Either of two mods may give what is wanted: the one that leads to no problem of its own.
                if ways.len() > 1 && depth < 3 {
                    for &x in &ways {
                        let mut other = g.clone();
                        other.set = with(&other.set, x);
                        other.by.extend(by.map(|b| (x, b)));
                        let other = self.grow(other, off, depth + 1);
                        if other.stops.is_empty() {
                            return other;
                        }
                    }
                }
                add.push((first, by));
            }
            if add.is_empty() {
                g.stops = Rc::new(stops);
                return g;
            }
            for (x, by) in add {
                if !g.set.contains(&x) {
                    g.set = with(&g.set, x);
                    g.by.extend(by.map(|b| (x, b)));
                }
            }
        }
    }

    fn grown(&mut self, i: usize, off: &[usize]) -> Grown {
        self.grow(Grown { set: vec![i], ..Default::default() }, off, 0)
    }

    fn who(&self, i: usize, new: bool) -> Who {
        let it = &self.r.items[i];
        let version = match self.news.get(&i).filter(|_| new) {
            Some(n) if n.unread.is_none() => &n.local.version,
            Some(n) => &n.remote.version,
            None => &it.local.version,
        };
        Who { path: it.path.clone(), name: it.name().to_string(), version: version.clone() }
    }

    /// The mod a problem that nothing mends is about, if it is one: of the two, the one that is here as it was. Both
    /// new: the one that is not `me`.
    fn other(&self, p: &Issue, set: &[usize], me: Option<usize>) -> Option<usize> {
        if matches!(p.cause, Some(Cause::Missing(..) | Cause::Pair("duplicate", ..))) {
            return None;
        }
        let two = self.parties(p);
        let old = two.iter().copied().filter(|i| !set.contains(i)).find(|&i| !self.off.contains(&i));
        old.or_else(|| two.iter().copied().find(|&i| Some(i) != me)).filter(|_| two.len() > 1)
    }

    /// Why `i` cannot go in: a mod in its way or in the way of one it needs; only where there is none, the loader, the
    /// game or a mod that is lacking (mending those alone would not help).
    fn why(&self, i: usize, g: &Grown) -> Why {
        let own = |p: &&Issue| Some(self.parties(p)).is_none_or(|two| two.is_empty() || two.contains(&i));
        let (mods, rest): (Vec<&Issue>, Vec<&Issue>) = g.stops.iter().partition(|p| self.other(p, &g.set, Some(i)).is_some());
        if let Some(p) = mods.iter().copied().find(own) {
            let Some(o) = self.other(p, &g.set, Some(i)) else { return Why::Other(Box::new(p.clone())) };
            let who = self.who(o, g.set.contains(&o));
            return if self.parties(p).first() == Some(&i) { Why::Refuses(who) } else { Why::Refused(who) };
        }
        let first = match (mods.first(), rest.iter().copied().find(own)) {
            (None, Some(p)) => return Why::Other(Box::new(p.clone())),
            (first, _) => first.or(rest.first()),
        };
        // Back from the one with the problem to the one `i` itself needs.
        let mut at = first.and_then(|p| self.parties(p).into_iter().find(|x| g.set.contains(x))).unwrap_or(i);
        for _ in 0..g.set.len() {
            match g.by.get(&at) {
                Some(&b) if b != i => at = b,
                _ => break,
            }
        }
        Why::Needs(self.who(at, false))
    }

    /// The mods that the updates which cannot go in lack here.
    fn lacking(&self, s: &Study) -> Vec<Lack> {
        let here: HashSet<&str> = self.r.items.iter().filter(|it| it.enabled).filter_map(|it| Some(it.current.as_ref()?.project.as_str())).collect();
        let mut out: Vec<Lack> = Vec::new();
        for p in &s.others {
            let Some(Cause::Missing(i, id)) = &p.cause else { continue };
            if out.iter().any(|l| &l.id == id) {
                continue;
            }
            let wants = self.news.get(i).map(|n| n.remote.required.iter().filter(|q| !here.contains(q.as_str())).cloned().collect());
            out.push(Lack { id: id.clone(), projects: wants.unwrap_or_default() });
        }
        out
    }

    fn study(&mut self) -> Study {
        let off = self.off.clone();
        let mut grown: HashMap<usize, Grown> = HashMap::new();
        let mut order = self.asked.clone();
        let mut k = 0;
        while k < order.len() {
            let i = order[k];
            let g = self.grown(i, &off);
            order.extend(g.set.iter().copied().filter(|x| !order.contains(x)).collect::<Vec<_>>());
            grown.insert(i, g);
            k += 1;
        }
        let mut why: HashMap<usize, Why> = HashMap::new();
        for &i in &order {
            if !grown[&i].stops.is_empty() {
                why.insert(i, self.why(i, &grown[&i]));
            }
        }
        let clash = |s: &Self, i: usize| grown[&i].stops.is_empty() || grown[&i].stops.iter().any(|p| s.other(p, &grown[&i].set, Some(i)).is_some());
        let clash: HashSet<usize> = order.iter().copied().filter(|&i| clash(self, i)).collect();
        // Each goes in, but all of them at once may not: of the two at odds, the one the fewest need stays out, with
        // those that need it.
        loop {
            let mut set: Vec<usize> = order.iter().copied().filter(|i| !why.contains_key(i)).collect();
            set.sort_unstable();
            let bad = self.look(&set, &off);
            let Some(p) = bad.first() else { break };
            let users = |x: usize| set.iter().filter(|j| grown[*j].set.contains(&x)).count();
            let two: Vec<usize> = self.parties(p).into_iter().filter(|i| set.contains(i)).collect();
            let Some(&out) = two.iter().rev().min_by_key(|&&x| users(x)) else { break };
            let told = match two.iter().find(|&&x| x != out) {
                Some(&o) if two[0] == out => Why::Refuses(self.who(o, true)),
                Some(&o) => Why::Refused(self.who(o, true)),
                None => Why::Other(Box::new(p.clone())),
            };
            for &j in set.iter().filter(|j| **j != out && grown[*j].set.contains(&out)) {
                why.insert(j, Why::Needs(self.who(out, false)));
            }
            why.insert(out, told);
        }

        let blockers = self.blockers(&order, &grown, &why);
        let mut others: Vec<Issue> = Vec::new();
        for p in order.iter().filter(|i| !clash.contains(i)).flat_map(|i| grown[i].stops.iter()) {
            if !others.iter().any(|q| same(p, q)) {
                others.push(p.clone());
            }
        }
        let path = |i: usize| self.r.items[i].path.clone();
        let ties: Vec<Vec<usize>> = order.iter().map(|i| grown[i].set.clone()).collect();
        let order = beside(&order, &ties);
        let ups: Vec<Up> = order.iter().map(|&i| Up {
            path: path(i),
            new: self.news[&i].remote.clone(),
            added: !self.asked.contains(&i),
            with: grown[&i].set.iter().copied().filter(|&x| x != i).map(path).collect(),
            clash: why.contains_key(&i) && clash.contains(&i),
            why: why.remove(&i),
            unread: self.news[&i].unread.clone(),
        }).collect();
        let places = ups.iter().enumerate().map(|(k, u)| (u.path.clone(), k)).collect();
        Study { ups, places, blockers, others }
    }

    /// The mods in the way, those that hold the most updates first, and what switching each off would let in.
    fn blockers(&mut self, order: &[usize], grown: &HashMap<usize, Grown>, why: &HashMap<usize, Why>) -> Vec<Blocker> {
        let mut held: Vec<(usize, Vec<usize>)> = Vec::new();
        for &i in order.iter().filter(|i| why.contains_key(i)) {
            let g = &grown[&i];
            let mut in_way: Vec<usize> = g.stops.iter().filter_map(|p| self.other(p, &g.set, Some(i))).filter(|o| !g.set.contains(o)).collect();
            in_way.sort_unstable();
            in_way.dedup();
            for o in in_way {
                match held.iter_mut().find(|(b, _)| *b == o) {
                    Some((_, list)) => list.push(i),
                    None => held.push((o, vec![i])),
                }
            }
        }
        held.sort_by_key(|(_, list)| std::cmp::Reverse(list.len()));
        let mut out = Vec::new();
        for (o, list) in held {
            let needed = self.r.requires.iter().enumerate().any(|(j, needs)| needs.contains(&o) && !self.off.contains(&j));
            let mut frees = Vec::new();
            if !needed {
                let off: Vec<usize> = with(&self.off, o);
                // Held by another mod too, or by more than a mod: this one gone does not let it in.
                let alone = |s: &Self, i: usize| grown[&i].stops.iter().all(|p| s.other(p, &grown[&i].set, Some(i)) == Some(o));
                for &i in &list {
                    if !alone(self, i) {
                        continue;
                    }
                    let g = self.grown(i, &off);
                    if g.stops.is_empty() && !g.set.contains(&o) {
                        frees.push(self.r.items[i].path.clone());
                    }
                }
            }
            out.push(Blocker { who: self.who(o, false), holds: list.len(), needed, frees });
        }
        out
    }
}

/// `order`, but the updates tied to each other stand next to each other, the ones most of the rest need first: `ties` is
/// what each goes in with, itself too. A bunch stands where the first of it did.
fn beside(order: &[usize], ties: &[Vec<usize>]) -> Vec<usize> {
    let mut bunch: Vec<usize> = (0..order.len()).collect();
    for (k, set) in ties.iter().enumerate() {
        for other in set.iter().filter_map(|x| order.iter().position(|o| o == x)) {
            let (a, b) = (bunch[k].min(bunch[other]), bunch[k].max(bunch[other]));
            bunch.iter_mut().filter(|n| **n == b).for_each(|n| *n = a);
        }
    }
    let wanted = |k: usize| ties.iter().filter(|set| set.contains(&order[k])).count();
    let mut at: Vec<usize> = (0..order.len()).collect();
    at.sort_by_key(|&k| (bunch[k], std::cmp::Reverse(wanted(k)), k));
    at.into_iter().map(|k| order[k]).collect()
}

/// `set` with `x` in it, in order.
fn with(set: &[usize], x: usize) -> Vec<usize> {
    let mut out = set.to_vec();
    if let Err(at) = out.binary_search(&x) {
        out.insert(at, x);
    }
    out
}

/// The same problem in another try: by what it is about, not by its words, which name the versions.
fn same(a: &Issue, b: &Issue) -> bool {
    match (&a.cause, &b.cause) {
        (Some(a), Some(b)) => a == b,
        _ => a.text == b.text,
    }
}

/// A new version nothing is known of: it takes any version of the others, and any of its own may be wanted.
fn unknown(old: &Local) -> Local {
    let provides = old.provides.iter().map(|(id, _)| (id.clone(), String::new())).collect();
    Local { version: String::new(), provides, depends: Vec::new(), breaks: Vec::new(), conflicts: Vec::new(), bounds: Vec::new(), ..old.clone() }
}

#[cfg(test)]
mod tests {
    use super::super::checks::{after_update, check};
    use super::super::scan::relations;
    use super::*;
    use crate::testkit::{fabric_game, fabric_mod};

    /// A mod as it is or will be: its id, version, and what it needs and breaks (`depends`, `breaks`).
    type Says = (&'static str, &'static str, &'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)]);

    struct Game {
        r: Report,
        new: Vec<(PathBuf, Local)>,
    }

    impl Game {
        /// The mods there are, and the new versions of some of them.
        fn new(now: &[Says], new: &[Says]) -> Self {
            let made = |s: &Says| fabric_mod(&format!("{}.jar", s.0), s.0, s.1, s.2, s.3);
            let mut r = Report { profile: fabric_game(), items: now.iter().map(made).collect(), ..Default::default() };
            relations(&mut r);
            r.issues = check(&r, &HashMap::new()).0;
            Game { r, new: new.iter().map(|s| (made(s).path, made(s).local)).collect() }
        }

        fn list(&self, of: impl Fn(&str) -> bool) -> Vec<(PathBuf, Remote)> {
            self.new.iter().filter(|(_, l)| of(&l.id)).map(|(p, l)| (p.clone(), Remote { version: l.version.clone(), ..Default::default() })).collect()
        }

        /// The study with only `asked` asked for (all, if none), the mods `off` switched off and `lost` not read.
        fn study(&self, asked: &[&str], off: &[&str], lost: &[&str]) -> Study {
            let is = |id: &str| asked.is_empty() || asked.contains(&id);
            let ask = Ask { asked: self.list(is), more: self.list(|id| !is(id)), off: off.iter().map(|id| format!("{id}.jar").into()).collect() };
            let read = |list: Vec<(PathBuf, Remote)>| {
                let (bad, good): (Vec<_>, Vec<_>) = list.into_iter().partition(|(p, _)| lost.iter().any(|id| p == &PathBuf::from(format!("{id}.jar"))));
                let of = |p: PathBuf| self.new.iter().find(|(q, _)| q == &p).unwrap().clone();
                (good.into_iter().map(|(p, _)| of(p)).collect(), bad.into_iter().map(|(p, _)| (p, "no".into())).collect())
            };
            let find = |lack: Vec<Lack>| lack.into_iter().filter(|l| l.id == "mapslib").map(|l| (l.id, ("P1".to_string(), "Maps Lib".to_string()))).collect();
            let s = study(&self.r, &ask, Read::default(), read, find).1;
            // Whatever is let in brings no problem, all of it at once.
            let let_in: Vec<_> = s.ups.iter().filter(|u| u.why.is_none() && u.unread.is_none()).map(|u| u.path.clone()).collect();
            if off.is_empty() && lost.is_empty() {
                let new: Vec<_> = self.new.iter().filter(|(p, _)| let_in.contains(p)).cloned().collect();
                assert!(after_update(&self.r, &new).is_empty(), "{:#?}", after_update(&self.r, &new));
            }
            s
        }
    }

    fn id(p: &std::path::Path) -> String {
        p.with_extension("").to_string_lossy().into_owned()
    }

    /// What `s` says of each update, in short.
    fn told(s: &Study) -> Vec<String> {
        s.ups.iter().map(|u| {
            let with = u.with.iter().map(|p| id(p)).collect::<Vec<_>>().join(" ");
            let who = |w: &Who| format!("{} {}", w.name, w.version);
            let why = match &u.why {
                None => with,
                Some(Why::Refuses(w)) => format!("refuses {}", who(w)),
                Some(Why::Refused(w)) => format!("refused by {}", who(w)),
                Some(Why::Needs(w)) => format!("needs new {}", w.name),
                Some(Why::Other(i)) => format!("{:?}", i.cause.as_ref().unwrap()),
            };
            format!("{}: {why}", id(&u.path))
        }).collect()
    }

    fn way(s: &Study) -> Vec<(String, usize, bool, Vec<String>)> {
        s.blockers.iter().map(|b| (b.who.name.clone(), b.holds, b.needed, b.frees.iter().map(|p| id(p)).collect())).collect()
    }

    /// Two that go only together, and one that does not care.
    #[test]
    fn a_pair() {
        let g = Game::new(
            &[("sodium", "1", &[], &[]), ("map", "1", &[], &[]), ("extra", "1", &[("sodium", "1")], &[])],
            &[("sodium", "2", &[], &[]), ("map", "2", &[], &[]), ("extra", "2", &[("sodium", "2")], &[])],
        );
        // Those tied stand together, though the list had another between them.
        assert_eq!(told(&g.study(&[], &[], &[])), ["sodium: extra", "extra: sodium", "map: "]);
        // Only one of them asked for: the other is brought along, the third is not.
        let s = g.study(&["extra"], &[], &[]);
        assert_eq!(told(&s), ["extra: sodium", "sodium: extra"]);
        assert_eq!(s.ups.iter().map(|u| u.added).collect::<Vec<_>>(), [false, true]);
        assert!(s.blockers.is_empty() && s.others.is_empty());
    }

    /// The owner's case of 23.12, in the words of the mods' own files: Voxy, in both versions, takes no Iris from 1.12
    /// on, and with it nothing of the four goes in.
    #[test]
    fn four_behind_one() {
        let g = Game::new(
            &[
                ("voxy", "0.2.20", &[], &[("iris", ">=1.12-")]),
                ("iris", "1.11.7", &[], &[]),
                ("sodium", "0.9.2+mc26.3", &[], &[]),
                ("sodium-extra", "0.9.5", &[("sodium", ">=0.9.2")], &[]),
                ("moreculling", "1.9.1", &[], &[]),
                ("jade", "1", &[], &[]),
            ],
            &[
                ("voxy", "0.2.21", &[], &[("iris", ">=1.12-")]),
                ("iris", "1.12.3", &[], &[]),
                ("sodium", "0.9.4+mc26.3", &[], &[("iris", "<=1.12.0"), ("moreculling", "<1.9.2")]),
                ("sodium-extra", "0.9.7", &[("sodium", "0.9.4+mc26.3")], &[]),
                ("moreculling", "1.9.2", &[], &[("sodium", "<=0.9.3-beta.1")]),
                ("jade", "2", &[], &[]),
            ],
        );
        let s = g.study(&[], &[], &[]);
        let mut all = told(&s);
        all.sort();
        assert_eq!(all, ["iris: refused by voxy 0.2.20", "jade: ", "moreculling: needs new sodium", "sodium-extra: needs new sodium", "sodium: needs new iris", "voxy: "]);
        let [b] = &s.blockers[..] else { panic!("{:?}", way(&s)) };
        assert_eq!((b.who.name.as_str(), b.holds, b.needed, b.frees.len()), ("voxy", 4, false, 4));
        // Voxy switched off: all four go in, and Voxy's own update is no longer spoken of.
        let s = g.study(&[], &["voxy"], &[]);
        assert!(s.ups.iter().all(|u| u.why.is_none()) && s.up(&"voxy.jar".into()).is_none(), "{:?}", told(&s));
        assert!(s.blockers.is_empty());
        assert_eq!(s.up(&"iris.jar".into()).unwrap().with.len(), 0);
        assert_eq!(s.up(&"sodium-extra.jar".into()).unwrap().with.len(), 3);
    }

    /// Every one wants every other in the new version: all or none.
    #[test]
    fn a_circle() {
        let g = Game::new(
            &[("end", "1", &[("lib", "1")], &[]), ("nether", "1", &[("lib", "1")], &[]), ("lib", "1", &[("world", "1")], &[]), ("world", "1", &[], &[])],
            &[("end", "2", &[("lib", "2")], &[]), ("nether", "2", &[("lib", "2")], &[]), ("lib", "2", &[("world", "2")], &[]), ("world", "2", &[], &[("end", "<2"), ("nether", "<2")])],
        );
        let s = g.study(&[], &[], &[]);
        assert!(s.ups.len() == 4 && s.ups.iter().all(|u| u.why.is_none() && u.with.len() == 3), "{:?}", told(&s));
        assert_eq!(g.study(&["end"], &[], &[]).ups.iter().filter(|u| u.added).count(), 3);
    }

    /// The library goes in by itself; what is made for the new one does not without it.
    #[test]
    fn one_way() {
        let g = Game::new(&[("tweaks", "1", &[("lib", ">=1")], &[]), ("lib", "1", &[], &[])], &[("tweaks", "2", &[("lib", ">=2")], &[]), ("lib", "2", &[], &[])]);
        // The one more of them need stands first.
        assert_eq!(told(&g.study(&[], &[], &[])), ["lib: ", "tweaks: lib"]);
    }

    /// Three bunches apart from each other, two mods in the way, and one update held by both of them: no single button
    /// promises it.
    #[test]
    fn bunches_and_blockers_apart() {
        let g = Game::new(
            &[
                ("a-lib", "1", &[], &[]),
                ("b-lib", "1", &[], &[]),
                ("c-lib", "1", &[], &[]),
                ("a-one", "1", &[], &[]),
                ("b-one", "1", &[], &[]),
                ("c-one", "1", &[("c-lib", "1")], &[]),
                ("a-two", "1", &[], &[]),
                ("skills", "1", &[], &[("armor", ">=2"), ("both", ">=2")]),
                ("souls", "1", &[], &[("sword", ">=2"), ("both", ">=2")]),
                ("armor", "1", &[], &[]),
                ("sword", "1", &[], &[]),
                ("both", "1", &[], &[]),
                ("helmet", "1", &[], &[]),
            ],
            &[
                ("a-lib", "2", &[], &[]),
                ("b-lib", "2", &[], &[]),
                ("c-lib", "2", &[], &[]),
                ("a-one", "2", &[("a-lib", "2")], &[]),
                ("b-one", "2", &[("b-lib", "2")], &[]),
                ("c-one", "2", &[("c-lib", "2")], &[]),
                ("a-two", "2", &[("a-lib", "2")], &[]),
                ("armor", "2", &[], &[]),
                ("sword", "2", &[], &[]),
                ("both", "2", &[], &[]),
                ("helmet", "2", &[("armor", "2")], &[]),
            ],
        );
        let s = g.study(&[], &[], &[]);
        assert_eq!(told(&s), [
            "a-lib: ", "a-one: a-lib", "a-two: a-lib",
            "b-lib: ", "b-one: b-lib",
            "c-lib: c-one", "c-one: c-lib",
            "armor: refused by skills 1", "helmet: needs new armor",
            "sword: refused by souls 1",
            "both: refused by skills 1",
        ]);
        let own = |list: &[&str]| list.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(way(&s), [("skills".into(), 3, false, own(&["armor", "helmet"])), ("souls".into(), 2, false, own(&["sword"]))]);
        assert!(s.ups.iter().all(|u| u.clash == u.why.is_some()));
        // One switched off: the other still holds both, and is now the only one to.
        let s = g.study(&[], &["skills"], &[]);
        assert_eq!(way(&s), [("souls".into(), 2, false, own(&["sword", "both"]))]);
        assert!(g.study(&[], &["skills", "souls"], &[]).ups.iter().all(|u| u.why.is_none()));
    }

    /// A mod others need does not simply go: what holds is told, no button is offered.
    #[test]
    fn a_blocker_others_need() {
        let g = Game::new(&[("lib", "1", &[], &[("map", ">=2")]), ("user", "1", &[("lib", "1")], &[]), ("map", "1", &[], &[])], &[("map", "2", &[], &[])]);
        assert_eq!(way(&g.study(&[], &[], &[])), [("lib".into(), 1, true, vec![])]);
    }

    /// Each goes in alone, not both: the one fewer need stays out.
    #[test]
    fn at_odds_only_together() {
        let g = Game::new(
            &[("one", "1", &[], &[]), ("two", "1", &[], &[]), ("user", "1", &[], &[])],
            &[("one", "2", &[], &[("two", ">=2")]), ("two", "2", &[], &[]), ("user", "2", &[("two", "2")], &[])],
        );
        assert_eq!(told(&g.study(&[], &[], &[])), ["one: refuses two 2", "two: ", "user: two"]);
    }

    /// The new version wants a mod that is not here, and another a newer loader: not a mod in the way, but the words of
    /// the check itself.
    #[test]
    fn not_about_a_mod() {
        let g = Game::new(&[("map", "1", &[], &[]), ("light", "1", &[], &[])], &[("map", "2", &[("mapslib", "*")], &[]), ("light", "2", &[("fabricloader", ">=9")], &[])]);
        let s = g.study(&[], &[], &[]);
        assert!(s.ups.iter().all(|u| matches!(u.why, Some(Why::Other(_)))), "{:?}", told(&s));
        assert!(s.blockers.is_empty());
        assert_eq!(s.others.len(), 2);
        assert!(s.ups.iter().all(|u| !u.clash));
        // The mod it lacks was found on Modrinth: its button puts it in, not the mod out.
        assert!(s.others.iter().any(|i| !i.off && i.text.contains("Maps Lib") && matches!(&i.fix, Some((_, Fix::Install { project, .. })) if project == "P1")), "{:#?}", s.others);
    }

    /// Nothing is known of it, so nothing is claimed: it is not held, nor held to blame.
    #[test]
    fn not_read() {
        let g = Game::new(&[("sodium", "1", &[], &[]), ("extra", "1", &[("sodium", "1")], &[])], &[("sodium", "2", &[], &[]), ("extra", "2", &[("sodium", "2")], &[])]);
        let s = g.study(&[], &[], &["extra"]);
        assert!(s.ups.iter().all(|u| u.why.is_none()), "{:?}", told(&s));
        assert_eq!(s.up(&"extra.jar".into()).unwrap().unread.as_deref(), Some("no"));
    }
}
