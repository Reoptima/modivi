//! Which updates go in as they are, which only together with others, and which not at all for now: a mod's new version may
//! not take another mod as it is here, nor another mod the new version. There is no choice in it: a new version at odds
//! with a mod as it is here is saved only by that mod's new version. So the answer is exact, as far as the mods write
//! the truth of themselves, and each update is told once why it cannot go in, not one problem after another.
//!
//! A library that the old file had packed inside and the new one has not may be a mod of its own by now: then it comes
//! along (`Add`), as one more of the set, with its own needs and its own quarrels.
//!
//! Worked out by the very checks the game is looked at with (`checks::Trial`), off the window's thread.

use super::checks::{self, Put, Trial};
use super::classes::File;
use super::model::{Cause, Dep, Issue, Item, Kind, Level, Local, Project, Remote, Report};
use super::version::{allows, at_least, cmp_ver};
use crate::apply::Fix;
use crate::net::modrinth::Peeked;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The mods' updates in question by file, and the others there are.
#[derive(Clone, Default)]
pub(crate) struct Ask {
    pub asked: Vec<(PathBuf, Remote)>,
    pub more: Vec<(PathBuf, Remote)>, // not asked for: taken only where one asked for does not go in without it
    pub off: Vec<PathBuf>,            // mods in the way, to be switched off
    pub coming: Vec<Coming>,          // files the game does not have, which go in too
    pub agreed: HashSet<String>,      // problems the player was told of and took (`checks::key`)
    /// The game as the report has it is asked about too: a move to another version, where the new files are in the
    /// report already. What it lacks comes along.
    pub whole: bool,
    pub loader: Option<String>, // the loader's version the game is to have with them
}

/// A file new to the game.
#[derive(Clone)]
pub(crate) struct Coming {
    pub new: Remote,
    pub read: Result<Local, String>, // what it says of itself, or why it could not be read
    pub title: String,
    pub icon: String,
    pub about: String,
    pub by: Vec<String>, // the coming projects whose pages ask for it; none: it is asked for itself
}

/// What was read from Modrinth so far. Kept by the window, so asking again with a mod switched off reads nothing twice.
#[derive(Clone, Default)]
pub(crate) struct Read {
    pub news: HashMap<PathBuf, Result<Local, String>>, // the new versions: what each says of itself, or why it could not be read
    /// Of the mods for which another version is asked for, or none: what the one that is out says of itself. It does not go
    /// in; by it is known that a new file calls what the mod beside it has not got yet (`checks::early`).
    later: HashMap<PathBuf, Option<Local>>,
    adds: Vec<Add>,          // the mods they lack here
    looked: HashSet<String>, // the ids looked for, found or not
    /// Of the files the new mods' pages ask for (`Coming::by`): the projects whose version there does not get on with
    /// the rest, so that another is looked for by what the files say. True: none does, and it stays the one there.
    passed: HashMap<String, bool>,
}

/// A mod a new version needs and nobody here has: the id it wants in which versions (with Maven's rules or not), and
/// which of Modrinth's projects it may be: those the version requires on its page, or had packed inside, that are not
/// here either. A page is only a hint where to look: nothing goes in because of it.
#[derive(Clone)]
pub(crate) struct Lack {
    pub id: String,
    pub projects: Vec<String>,
    pub rules: Vec<(Dep, bool)>,
}

/// A lacking mod as Modrinth has it: its versions for this game, the newest first; none: it is not out for it.
#[derive(Clone, Default)]
pub(crate) struct Found {
    pub id: String, // the one that was wanted
    pub project: String,
    pub title: String,
    pub icon: String,
    pub about: String,
    pub sure: bool, // by its address or as the only one it can be; else a guess, until a version of it gives the id
    pub options: Vec<Remote>,
}

/// A lacking mod that comes along: the first of its versions which gets on with everything (`at`).
#[derive(Clone)]
struct Add {
    found: Found,
    at: usize,    // past the last: none does
    gives: usize, // how many of the versions read had the id
    read: Option<(Local, Option<String>)>, // what the version `at` says of itself; and why it was not read
}

/// How many versions of a lacking mod are read before it is given up: the ones whose numbers fit come first.
const TRIES: usize = 6;

impl Add {
    fn live(&self) -> Option<&Remote> {
        self.found.options.get(self.at)
    }

    fn next(&mut self) {
        (self.at, self.read) = (self.at + 1, None);
        // Two in a row without the id: another mod, only named on the same page.
        if self.gives == 0 && self.at >= 2 && !self.found.sure {
            self.at = self.found.options.len();
        }
    }
}

impl Read {
    /// What a lacking mod that is not out is called, by the id it is wanted by.
    pub(crate) fn title(&self, id: &str) -> Option<String> {
        self.adds.iter().find(|a| a.found.id == id && (a.found.sure || a.gives > 0)).map(|a| a.found.title.clone())
    }

    /// Takes in what Modrinth has for `lack`; whether there is anything new.
    fn take(&mut self, r: &Report, ask: &Ask, lack: &[Lack], found: Vec<Found>) -> bool {
        self.looked.extend(lack.iter().map(|l| l.id.clone()));
        let was = self.adds.len();
        for mut f in found {
            // One that gives two of the ids is one file; one that is here already, in a version without that id, is not
            // put in a second time.
            let here = r.items.iter().any(|it| it.enabled && it.current.as_ref().is_some_and(|c| c.project == f.project));
            let comes = ask.coming.iter().any(|c| c.new.project == f.project && self.takes(c));
            if here || comes || self.adds.iter().any(|a| a.found.project == f.project && a.live().is_some()) {
                continue;
            }
            let rules: Vec<&(Dep, bool)> = lack.iter().filter(|l| l.id == f.id).flat_map(|l| &l.rules).collect();
            f.options.sort_by_key(|v| rules.iter().any(|(d, maven)| allows(d, &v.version, *maven) == Some(false)));
            f.options.truncate(TRIES);
            self.adds.push(Add { found: f, at: 0, gives: 0, read: None });
        }
        self.adds.len() > was
    }

    /// Reads the versions of the lacking mods that are tried now, of one mod for an id. One without the id it is wanted
    /// for is passed over.
    fn fill(&mut self, loader: &str, read: &impl Fn(Vec<(PathBuf, Remote)>) -> Peeked) {
        loop {
            let first = |k: usize| !self.adds[..k].iter().any(|b| b.found.id == self.adds[k].found.id && b.live().is_some());
            let now: Vec<usize> = (0..self.adds.len()).filter(|&k| self.adds[k].read.is_none() && self.adds[k].live().is_some() && first(k)).collect();
            if now.is_empty() {
                return;
            }
            let (found, failed) = read(now.iter().filter_map(|&k| self.adds[k].live()).map(|v| (v.file.clone().into(), v.clone())).collect());
            for k in now {
                let a = &mut self.adds[k];
                let Some(file) = a.live().map(|v| PathBuf::from(&v.file)) else { continue };
                if let Some((_, l)) = found.iter().find(|(p, _)| *p == file) {
                    if l.provides.iter().any(|(id, _)| *id == a.found.id) || !l.unread.is_empty() {
                        (a.gives, a.read) = (a.gives + 1, Some((l.clone(), None)));
                    } else {
                        a.next();
                    }
                } else {
                    let why = failed.iter().find(|(p, _)| *p == file).map(|(_, e)| e.clone()).unwrap_or_default();
                    let (id, name) = (a.found.id.clone(), a.found.title.clone());
                    a.read = Some((Local { provides: vec![(id.clone(), String::new())], loaders: vec![loader.into()], id, name, ..Default::default() }, Some(why)));
                }
            }
        }
    }

    /// Whether a new file goes in in the version it came with.
    fn takes(&self, c: &Coming) -> bool {
        c.by.is_empty() || self.passed.get(&c.new.project).is_none_or(|back| *back)
    }

    /// The files that do not get on with the rest, by SHA-1, give way to another version; whether there is one to try.
    fn next(&mut self, bad: &HashSet<String>, ask: &Ask) -> bool {
        let mut any = false;
        for a in self.adds.iter_mut().filter(|a| a.live().is_some_and(|v| bad.contains(&v.sha1))) {
            a.next();
            any = true;
            // Not one of its versions does: then it is told of as the page has it.
            if a.live().is_none() && let Some(back) = self.passed.get_mut(&a.found.project) {
                *back = true;
            }
        }
        for c in ask.coming.iter().filter(|c| !c.by.is_empty() && bad.contains(&c.new.sha1)) {
            if !self.passed.contains_key(&c.new.project) {
                self.passed.insert(c.new.project.clone(), false);
                any = true;
            }
        }
        any
    }

    /// The mods that come along as they are tried now: each with its version, what that says, and why it was not read.
    fn coming(&self) -> impl Iterator<Item = (&Found, &Remote, &Local, &Option<String>)> {
        self.adds.iter().filter_map(|a| a.read.as_ref().and_then(|(l, e)| Some((&a.found, a.live()?, l, e))))
    }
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
    Uses(Who),    // this mod calls what the new version has no more, whatever it says
    Needs(Who),   // it goes in only with this one's new version, which cannot go in
    Twice(Who),   // it is here already: this file
    Other(Box<Issue>), // not about another mod here: the loader, the game, Java, a mod that is lacking
}

/// Why nobody can say for sure that an update brings no problem.
#[derive(Clone, Debug)]
pub(crate) enum Doubt {
    Unread(String),     // the new version was not read, and why: nothing is known of it
    Parts,              // a jar packed inside it was not
    With(Who),          // it goes in with this one, of which one of the two is true
    Uses(Who),          // this mod, which can do without it, calls what the new version has no more
    Calls(String),      // the new version calls what a mod it can do without has not got yet: in words
}

/// A mod that is not here: it comes with the updates that need it, or is asked for (`Ask::coming`).
#[derive(Clone, Debug)]
pub(crate) struct Fresh {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub about: String, // what it is, in its author's words
    pub users: Vec<String>,  // whose need it meets, by name
}

#[derive(Clone, Debug)]
pub(crate) struct Up {
    pub path: PathBuf, // the file it takes the place of; of a mod that is not here, the name of its own
    pub new: Remote,
    pub added: bool,           // not asked for: needed by one that is
    pub fresh: Option<Fresh>,
    pub with: Vec<PathBuf>,    // the updates it does not go in without, theirs too
    pub wanted: Vec<String>,   // the mods that do not go with the version here, by name: the new ones, else updates
    pub why: Option<Why>,      // None: it can go in
    pub clash: bool,           // a mod here is in its way, not only the loader, the game or a mod that is lacking
    pub doubt: Option<Doubt>,
    pub stops: Vec<Stop>,      // what it breaks if it goes in all the same
}

/// A problem in the way of an update.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stop {
    pub key: String, // `checks::key`
    pub text: String,
    pub on: Vec<PathBuf>, // the mods it is between
    pub lacks: bool,      // one of them needs a mod that is not here
    pub loader: Option<Fix>, // a newer loader mends it
}

/// A mod in the way of updates that nothing here can mend.
#[derive(Clone, Debug)]
pub(crate) struct Blocker {
    pub who: Who,
    pub holds: usize,        // how many updates it is in the way of
    pub needed: bool,        // other mods need it: it cannot simply go
    pub frees: Vec<PathBuf>, // the updates that go in once it is switched off
    pub beta: Option<Box<Remote>>, // a version of it they would go in with, but not one of those offered (`linked::betas`)
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Study {
    pub ups: Vec<Up>, // in the order asked for, but those tied to each other stand together (`beside`)
    pub blockers: Vec<Blocker>,
    places: HashMap<PathBuf, usize>, // in `ups`, by file
    pub others: Vec<Issue>, // what keeps those out that no mod here is in the way of (`Up::clash`), each once
    pub rest: Vec<(Issue, Stop)>, // of the game as a whole (`Ask::whole`): what nothing mends
    pub loader: Vec<Stop>, // what the other version of the loader (`Ask::loader`) brings by itself
}

impl Study {
    pub fn up(&self, path: &Path) -> Option<&Up> {
        self.ups.get(self.place(path)?)
    }

    pub fn place(&self, path: &Path) -> Option<usize> {
        self.places.get(path).copied()
    }

    /// The updates and new mods that do not go in without the file `path`.
    pub fn users<'a>(&'a self, path: &'a Path) -> impl Iterator<Item = &'a Up> {
        self.ups.iter().filter(move |u| u.with.iter().any(|p| p == path))
    }
}

/// Reads the new versions (`read`, not those in `had`) and works out the study: first those asked for, then those they
/// turn out to need, until there is nothing more to read. `find`: the mods they lack, on Modrinth.
pub(crate) fn study(r: &Report, ask: &Ask, mut had: Read, read: impl Fn(Vec<(PathBuf, Remote)>) -> Peeked, find: impl Fn(Vec<Lack>) -> Vec<Found>) -> (Read, Study) {
    let mut want: Vec<(PathBuf, Remote)> = ask.asked.clone();
    let come = opened(r, ask);
    loop {
        want.retain(|(p, _)| !had.news.contains_key(p));
        if !want.is_empty() {
            let (found, failed) = read(std::mem::take(&mut want));
            had.news.extend(found.into_iter().map(|(p, l)| (p, Ok(l))));
            had.news.extend(failed.into_iter().map(|(p, e)| (p, Err(e))));
        }
        had.fill(&r.profile.loader, &read);
        let come: Vec<&Opened> = come.iter().filter(|c| had.takes(c.of)).collect();
        let now = roomy(r, ask, &come, &had);
        let mut s = Search::new(&now, r.items.len(), ask, &come, &had);
        let study = s.study();
        want = ask.more.iter().filter(|(p, _)| s.lacks.iter().any(|&i| &r.items[i].path == p)).cloned().collect();
        want.retain(|(p, _)| !had.news.contains_key(p));
        let later: Vec<(PathBuf, Remote)> = s.lacks.intersection(&s.unseen).filter_map(|&i| Some((r.items[i].path.clone(), r.items[i].update.clone()?))).collect();
        if !later.is_empty() {
            let (found, failed) = read(later);
            had.later.extend(found.into_iter().map(|(p, l)| (p, Some(l))));
            had.later.extend(failed.into_iter().map(|(p, _)| (p, None)));
            continue;
        }
        if !want.is_empty() {
            continue;
        }
        // Looked for before a version is given up: what it lacks itself may be there too.
        let lack: Vec<Lack> = s.lacking().into_iter().filter(|l| !had.looked.contains(&l.id)).collect();
        if !lack.is_empty() {
            let found = find(lack.clone());
            if had.take(r, ask, &lack, found) {
                continue;
            }
        }
        if !had.next(&s.unfit(), ask) {
            return (had, study);
        }
    }
}

/// What the loader only warns of once everything that goes in is in (a mod's `conflicts`): it starts the game all the
/// same, so it keeps nothing out, but the player should know.
pub(crate) fn warnings(r: &Report, ask: &Ask, had: &Read, study: &Study) -> Vec<Issue> {
    let come = opened(r, ask);
    let come: Vec<&Opened> = come.iter().filter(|c| had.takes(c.of)).collect();
    let now = roomy(r, ask, &come, had);
    let mut s = Search::new(&now, r.items.len(), ask, &come, had);
    let goes = |n: &&New| study.ups.iter().any(|u| u.why.is_none() && u.new.sha1 == n.remote.sha1);
    let mut set: Vec<usize> = s.news.values().filter(goes).map(|n| n.at).collect();
    set.sort_unstable();
    let off = s.off.clone();
    s.all(&set, &off).into_iter().filter(|i| i.level == Level::Info).collect()
}

/// A new file with what it says; where it was not read, what the mods that come with it lack is taken to be in it.
struct Opened<'a> {
    of: &'a Coming,
    local: Local,
    unread: Option<String>,
}

fn opened<'a>(r: &Report, ask: &'a Ask) -> Vec<Opened<'a>> {
    let mut gives = Vec::new();
    if ask.coming.iter().any(|c| c.read.is_err()) {
        let mut with = r.clone();
        let come = ask.coming.iter().filter_map(|c| c.read.as_ref().ok());
        with.items.extend(come.map(|l| Item { kind: Kind::Mod, enabled: true, local: l.clone(), ..Default::default() }));
        let was = checks::missing_dependencies(r);
        gives.extend(checks::missing_dependencies(&with).into_iter().filter(|id| !was.contains(id)).map(|id| (id, String::new())));
        gives.sort();
    }
    let nothing = |c: &Coming| Local { id: c.new.file.clone(), name: c.title.clone(), loaders: vec![r.profile.loader.clone()], provides: if c.by.is_empty() { Vec::new() } else { gives.clone() }, ..Default::default() };
    ask.coming.iter().map(|of| match &of.read {
        Ok(l) => Opened { of, local: l.clone(), unread: None },
        Err(e) => Opened { of, local: nothing(of), unread: Some(e.clone()) },
    }).collect()
}

/// The report with room for the files that are not here: switched off and empty until a try puts them in (`Put`). Of
/// those that no version does for, only what they are called.
fn roomy(r: &Report, ask: &Ask, come: &[&Opened], had: &Read) -> Report {
    let mut now = r.clone();
    if let Some(v) = &ask.loader {
        now.profile.loader_ver = v.clone();
    }
    let dir = r.items.iter().find(|it| it.kind == Kind::Mod).and_then(|it| it.path.parent()).unwrap_or(Path::new("mods")).to_path_buf();
    let mut room = |v: &Remote, title: &str, icon: &str, about: &str| {
        let project = Some(Project { title: title.into(), icon: icon.into(), description: about.into(), ..Default::default() });
        now.items.push(Item { kind: Kind::Mod, path: dir.join(&v.file), file: v.file.clone(), project, ..Default::default() });
    };
    come.iter().for_each(|c| room(&c.of.new, &c.of.title, &c.of.icon, &c.of.about));
    had.coming().for_each(|(f, v, ..)| room(v, &f.title, &f.icon, &f.about));
    for a in had.adds.iter().filter(|a| a.found.sure || a.gives > 0) {
        if !had.adds.iter().any(|b| b.found.id == a.found.id && b.live().is_some()) {
            now.missing_titles.insert(a.found.id.clone(), a.found.title.clone());
            now.not_out.insert(a.found.id.clone());
        }
    }
    now
}

/// An update that may go in: its new version, `None` where nothing is known of it.
struct New {
    at: usize,
    remote: Remote,
    local: Local,
    unread: Option<String>,
}

impl New {
    fn file(&self) -> File<'_> {
        let far = self.local.at.is_none();
        File { local: &self.local, path: Path::new(""), sum: if far { &self.remote.sha1 } else { &self.local.sha1 }, far }
    }
}

/// A set of updates grown from one until it breaks nothing it can help.
#[derive(Clone, Default)]
struct Grown {
    set: Vec<usize>, // items, in order
    by: HashMap<usize, usize>, // for which one of the set another was added
    stops: Rc<Vec<Issue>>, // what no update mends
    tried: Vec<usize>, // those whose updates do not mend it
}

/// The problems with these updates in and these mods off, by their places.
type Tried = HashMap<(Vec<usize>, Vec<usize>), Rc<Vec<Issue>>>;

struct Search<'a> {
    r: &'a Report,
    here: usize, // how many of its items are there now: after them come the files that may be put in
    trial: Trial<'a>,
    news: HashMap<usize, New>, // by item
    asked: Vec<usize>,
    more: HashSet<usize>, // could be read
    off: Vec<usize>,
    lacks: HashSet<usize>, // of `more` and `unseen`: a problem turned on them, and they are not read
    later: HashMap<usize, New>, // `Read::later`
    unseen: HashSet<usize>, // could be read for that
    agreed: &'a HashSet<String>,
    whole: bool,
    loader: bool, // the game is to have another version of it
    pages: HashMap<usize, Vec<usize>>, // the new files whose pages ask for others, and these
    tried: Vec<Grown>, // what the study grew
    seen: Tried,
}

impl<'a> Search<'a> {
    fn new(r: &'a Report, here: usize, ask: &'a Ask, come: &[&Opened], had: &Read) -> Self {
        let at: HashMap<&PathBuf, usize> = r.items[..here].iter().enumerate().map(|(i, it)| (&it.path, i)).collect();
        let off: Vec<usize> = ask.off.iter().filter_map(|p| at.get(p).copied()).collect();
        let these = |list: &[(PathBuf, Remote)]| -> Vec<(usize, Remote)> {
            let of = |(p, n): &(PathBuf, Remote)| at.get(p).copied().filter(|i| r.items[*i].kind == Kind::Mod && !off.contains(i)).map(|i| (i, n.clone()));
            list.iter().filter_map(of).collect()
        };
        let (asked, more) = (these(&ask.asked), these(&ask.more));
        let mut news = HashMap::new();
        for (i, remote) in asked.iter().chain(&more) {
            let Some(l) = had.news.get(&r.items[*i].path) else { continue };
            let (local, unread) = match l {
                Ok(l) => (l.clone(), None),
                Err(e) => (unknown(&r.items[*i].local), Some(e.clone())),
            };
            news.entry(*i).or_insert(New { at: *i, remote: remote.clone(), local, unread });
        }
        let (mut later, mut unseen) = (HashMap::new(), HashSet::new());
        let mut listed: HashMap<usize, &str> = HashMap::new(); // these may go in, or were asked for
        for (i, v) in asked.iter().chain(&more) {
            listed.entry(*i).or_insert(&v.sha1);
        }
        for (i, it) in r.items[..here].iter().enumerate().filter(|(_, it)| it.enabled && it.kind == Kind::Mod) {
            let Some(remote) = it.update.as_ref().filter(|v| listed.get(&i) != Some(&v.sha1.as_str())) else { continue };
            match had.later.get(&it.path) {
                Some(Some(l)) => drop(later.insert(i, New { at: i, remote: remote.clone(), local: l.clone(), unread: None })),
                Some(None) => {}
                None => drop(unseen.insert(i)),
            }
        }
        let mut asked: Vec<usize> = asked.into_iter().map(|(i, _)| i).filter(|i| news.contains_key(i)).collect();
        let more = more.into_iter().map(|(i, _)| i).filter(|i| !news.contains_key(i)).collect();
        // In the order `roomy` made their places.
        let coming = come.iter().map(|c| (c.of.new.clone(), c.local.clone(), c.unread.clone()));
        let adds = had.coming().map(|(_, v, l, e)| (v.clone(), l.clone(), e.clone()));
        for (at, (remote, local, unread)) in (here..).zip(coming.chain(adds)) {
            news.insert(at, New { at, remote, local, unread });
        }
        asked.extend((here..).zip(come).filter(|(_, c)| c.of.by.is_empty()).map(|(i, _)| i));
        let mut pages: HashMap<usize, Vec<usize>> = HashMap::new();
        for (i, c) in (here..).zip(come) {
            for (j, _) in (here..).zip(come).filter(|(j, b)| *j != i && c.of.by.contains(&b.of.new.project)) {
                pages.entry(j).or_default().push(i);
            }
        }
        Search { r, here, trial: Trial::new(r, HashMap::new()), news, asked, more, off, lacks: HashSet::new(), later, unseen, agreed: &ask.agreed, whole: ask.whole, loader: ask.loader.is_some(), pages, tried: Vec::new(), seen: HashMap::new() }
    }

    /// The problems these updates bring; `off`: with these mods switched off too.
    fn look(&mut self, set: &[usize], off: &[usize]) -> Rc<Vec<Issue>> {
        let key = (set.to_vec(), off.to_vec());
        if let Some(was) = self.seen.get(&key) {
            return was.clone();
        }
        // Of two mods whose author only advises against having both, the loader warns and starts the game.
        let mut list: Vec<Issue> = self.all(set, off).into_iter().filter(|i| i.level != Level::Info).collect();
        if !self.agreed.is_empty() {
            list.retain(|i| !checks::taken(self.agreed, &self.key(i)));
        }
        if (!off.is_empty() || self.loader) && !set.is_empty() {
            // What switching those off (worlds with their things) or the other loader brings by itself is told beside
            // the button, not of the updates.
            let alone = self.look(&[], off);
            list.retain(|p| !alone.iter().any(|q| same(p, q)));
        }
        self.seen.entry(key).or_insert(Rc::new(list)).clone()
    }

    /// The same with the warnings.
    fn all(&mut self, set: &[usize], off: &[usize]) -> Vec<Issue> {
        let put: Vec<Put> = set.iter().map(|i| &self.news[i]).map(|n| Put { at: n.at, local: &n.local, remote: Some(&n.remote), fresh: n.at >= self.here }).collect();
        let mut out = self.trial.brings(&put, off);
        let (early, unread) = self.trial.early(set, |x| {
            let known = self.news.get(&x).filter(|_| x < self.here).into_iter().chain(self.later.get(&x));
            (known.filter(|n| n.unread.is_none()).map(New::file).collect(), self.more.contains(&x) || self.unseen.contains(&x))
        });
        self.lacks.extend(unread);
        out.extend(early);
        out
    }

    /// `checks::key`, by the ids of the mods as they are read.
    fn key(&self, p: &Issue) -> String {
        checks::key(p, |i| {
            let id = self.news.get(&i).map_or(&self.r.items[i].local.id, |n| &n.local.id);
            if id.is_empty() { self.r.items[i].file.clone() } else { id.clone() }
        })
    }

    /// The mods a problem is between: who says it, then who it is about.
    fn parties(&self, p: &Issue) -> Vec<usize> {
        let gives = |id: &str| {
            let has = |l: &Local| l.provides.iter().any(|(x, _)| x == id);
            let mut all: Vec<usize> = (0..self.r.items.len()).filter(|&i| {
                let it = &self.r.items[i];
                it.kind == Kind::Mod && (it.enabled || i >= self.here) && !self.off.contains(&i) && (has(&it.local) || self.news.get(&i).is_some_and(|n| has(&n.local)))
            }).collect();
            all.sort_by_key(|&i| self.r.items[i].local.id != id); // its own file before those that have it packed inside
            all
        };
        let mut out = match &p.cause {
            Some(Cause::Missing(i, id) | Cause::Version(i, id)) => std::iter::once(*i).chain(gives(id)).collect(),
            Some(Cause::Pair(_, i, o, id)) => [*i, *o].into_iter().chain(gives(id)).collect(),
            Some(Cause::File(i) | Cause::Unfit(_, i) | Cause::Note(_, i)) => vec![*i],
            // Not a mod: its button takes it out.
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
                let mut left = None; // what is left of it with an update that does not mend it
                let mut ways = Vec::new();
                for &x in &may {
                    let with_it = if may.len() == 1 { after.clone() } else { self.look(&with(&g.set, x), off) };
                    match with_it.iter().find(|q| same(p, q)) {
                        Some(q) => left = Some(q.clone()),
                        None => ways.push(x),
                    }
                }
                let Some(&first) = ways.first() else {
                    // Told of the version that would go in, not of the one that would go.
                    stops.push(left.unwrap_or_else(|| p.clone()));
                    g.tried.extend(may);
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
            g.tried.clear();
            for (x, by) in add {
                self.join(&mut g, x, by);
            }
        }
    }

    /// `x` in the set, for `by`, with the files its page asks for.
    fn join(&self, g: &mut Grown, x: usize, by: Option<usize>) {
        if g.set.contains(&x) {
            return;
        }
        g.set = with(&g.set, x);
        g.by.extend(by.map(|b| (x, b)));
        for &y in self.pages.get(&x).into_iter().flatten() {
            self.join(g, y, Some(x));
        }
    }

    fn grown(&mut self, i: usize, off: &[usize]) -> Grown {
        let mut g = Grown::default();
        self.join(&mut g, i, None);
        self.grow(g, off, 0)
    }

    fn who(&self, i: usize, new: bool) -> Who {
        let it = &self.r.items[i];
        let version = match self.news.get(&i).filter(|_| new) {
            Some(n) if n.unread.is_none() => &n.local.version,
            Some(n) => &n.remote.version,
            None => &it.local.version,
        };
        Who { path: self.path(i), name: it.name().to_string(), version: version.clone() }
    }

    /// The file an update takes the place of; a file that is not here goes by its name alone.
    fn path(&self, i: usize) -> PathBuf {
        let it = &self.r.items[i];
        if i < self.here { it.path.clone() } else { it.file.clone().into() }
    }

    /// The mod a problem that nothing mends is about, if it is one: of the two, the one that is here as it was. Both
    /// new: the one that is not `me`.
    fn other(&self, p: &Issue, set: &[usize], me: Option<usize>) -> Option<usize> {
        if matches!(p.cause, Some(Cause::Missing(..) | Cause::Pair("duplicate", ..))) {
            return None;
        }
        // One that is not here and is not put in is in nobody's way.
        let two: Vec<usize> = self.parties(p).into_iter().filter(|i| *i < self.here || set.contains(i)).collect();
        let old = two.iter().copied().filter(|i| !set.contains(i)).find(|&i| !self.off.contains(&i));
        old.or_else(|| two.iter().copied().find(|&i| Some(i) != me)).filter(|_| two.len() > 1)
    }

    /// Why `i` cannot go in: a mod in its way or in the way of one it needs; only where there is none, the loader, the
    /// game or a mod that is lacking (mending those alone would not help).
    fn why(&self, i: usize, g: &Grown) -> Why {
        let own = |p: &&Issue| Some(self.parties(p)).is_none_or(|two| two.is_empty() || two.contains(&i));
        let (mods, rest): (Vec<&Issue>, Vec<&Issue>) = g.stops.iter().partition(|p| self.other(p, &g.set, Some(i)).is_some());
        let twice = |p: &&Issue| if let Some(Cause::Pair("duplicate", a, b, _)) = &p.cause { [*a, *b].contains(&i).then_some(if *a == i { *b } else { *a }) } else { None };
        if let Some(o) = g.stops.iter().find_map(|p| twice(&p)) {
            return Why::Twice(self.who(o, g.set.contains(&o)));
        }
        if let Some(p) = mods.iter().copied().find(own) {
            let Some(o) = self.other(p, &g.set, Some(i)) else { return Why::Other(Box::new(p.clone())) };
            let calls = matches!(p.cause, Some(Cause::Pair("gone", ..)));
            return self.odds(p, i, self.who(o, g.set.contains(&o) || calls && g.tried.contains(&o)));
        }
        let first = match (mods.first(), rest.iter().copied().find(own)) {
            (None, Some(p)) => return Why::Other(Box::new(p.clone())),
            (first, _) => first.or(rest.first()),
        };
        // Back from the one with the problem to the one `i` itself needs.
        let Some(p) = first else { return Why::Needs(self.who(i, false)) };
        let Some(mut at) = self.parties(p).into_iter().find(|x| g.set.contains(x)) else {
            // Between mods that stay as they are: something they had packed in a file that goes, or have twice now.
            return self.other(p, &g.set, Some(i)).map_or_else(|| Why::Other(Box::new((*p).clone())), |o| Why::Refused(self.who(o, false)));
        };
        for _ in 0..g.set.len() {
            match g.by.get(&at) {
                Some(&b) if b != i && b < self.here => at = b,
                _ => break,
            }
        }
        Why::Needs(self.who(at, false))
    }

    /// Why `i` does not go in beside `who`, by the problem between them.
    fn odds(&self, p: &Issue, i: usize, who: Who) -> Why {
        match &p.cause {
            _ if self.parties(p).first() == Some(&i) => Why::Refuses(who),
            Some(Cause::Pair("gone", ..)) => Why::Uses(who),
            _ => Why::Refused(who),
        }
    }

    /// The mods that the updates which cannot go in lack here.
    fn lacking(&self) -> Vec<Lack> {
        let here: HashSet<&str> = self.r.items.iter().filter(|it| it.enabled).filter_map(|it| Some(it.current.as_ref()?.project.as_str())).collect();
        let mut out: Vec<Lack> = Vec::new();
        for (g, p) in self.tried.iter().flat_map(|g| g.stops.iter().map(move |p| (g, p))) {
            let Some(Cause::Missing(i, id)) = &p.cause else { continue };
            let new = self.news.get(i).filter(|_| g.set.contains(i));
            let says = new.map_or(&self.r.items[*i].local, |n| &n.local);
            let mut hints: Vec<&String> = new.map(|n| &n.remote).or(self.r.items[*i].current.as_ref()).into_iter().flat_map(|c| &c.required).collect();
            // It may have been packed in one of the files that go.
            hints.extend(g.set.iter().filter(|x| **x < self.here).filter_map(|&x| self.r.items[x].current.as_ref()).flat_map(|c| &c.embedded));
            let k = out.iter().position(|l| &l.id == id).unwrap_or_else(|| {
                out.push(Lack { id: id.clone(), projects: Vec::new(), rules: Vec::new() });
                out.len() - 1
            });
            for h in hints.into_iter().filter(|h| !here.contains(h.as_str())) {
                if !out[k].projects.contains(h) {
                    out[k].projects.push(h.clone());
                }
            }
            for d in says.all_needs().filter(|d| &d.id == id) {
                if !out[k].rules.iter().any(|(r, _)| r.any == d.any) {
                    out[k].rules.push((d.clone(), says.maven));
                }
            }
        }
        out
    }

    /// The versions of lacking mods, by their SHA-1, that do not get on with the rest: another is to be tried. Not where
    /// only a page asks for it: then nothing says which would do.
    fn unfit(&self) -> HashSet<String> {
        let needed = |x: usize, g: &Grown| g.set.iter().any(|j| *j != x && self.news[j].local.all_needs().any(|d| self.news[&x].local.provides.iter().any(|(id, _)| *id == d.id)));
        let bad = |x: &&usize, g: &Grown| **x >= self.here && !self.asked.contains(x) && g.stops.iter().any(|p| self.parties(p).contains(x)) && needed(**x, g);
        self.tried.iter().flat_map(|g| g.set.iter().filter(move |x| bad(x, g))).map(|x| self.news[x].remote.sha1.clone()).collect()
    }

    fn study(&mut self) -> Study {
        let off = self.off.clone();
        let mut grown: HashMap<usize, Grown> = HashMap::new();
        let whole = if self.whole { self.grow(Grown::default(), &off, 0) } else { Grown::default() };
        let mut order = self.asked.clone();
        order.extend(whole.set.iter().filter(|x| !self.asked.contains(x)));
        let mut k = 0;
        while k < order.len() {
            let i = order[k];
            let g = self.grown(i, &off);
            order.extend(g.set.iter().copied().filter(|x| !order.contains(x)).collect::<Vec<_>>());
            grown.insert(i, g);
            k += 1;
        }
        self.tried = grown.values().cloned().chain(self.whole.then(|| whole.clone())).collect();
        let mut why: HashMap<usize, Why> = HashMap::new();
        let mut odds: HashMap<usize, Issue> = HashMap::new(); // what keeps out one that could go in without the rest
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
                Some(&o) => self.odds(p, out, self.who(o, true)),
                None => Why::Other(Box::new(p.clone())),
            };
            for &j in set.iter().filter(|j| **j != out && grown[*j].set.contains(&out)) {
                why.insert(j, Why::Needs(self.who(out, false)));
                odds.insert(j, p.clone());
            }
            odds.insert(out, p.clone());
            why.insert(out, told);
        }
        // A mod that is not here comes only for those that need it: with none of them, there is nothing to put it in for.
        let users = |x: usize| order.iter().copied().filter(|j| *j != x && grown[j].set.contains(&x)).collect::<Vec<_>>();
        let (here, asked) = (self.here, self.asked.clone());
        let fresh = |x: usize| x >= here && !asked.contains(&x);
        for &x in order.iter().filter(|x| fresh(**x) && !whole.set.contains(x)) {
            if !why.contains_key(&x) && let Some(&j) = users(x).first() && users(x).iter().all(|j| why.contains_key(j)) {
                why.insert(x, Why::Needs(self.who(j, false)));
            }
        }

        let mut set: Vec<usize> = order.iter().copied().filter(|i| !why.contains_key(i)).collect();
        set.sort_unstable();
        let mut may: HashMap<usize, Doubt> = HashMap::new(); // by the update
        for p in self.all(&set, &off) {
            match p.cause {
                Some(Cause::Pair("gone", user, of, _)) => drop(may.entry(of).or_insert_with(|| Doubt::Uses(self.who(user, set.contains(&user))))),
                Some(Cause::Pair("early", user, ..)) if p.level == Level::Info => drop(may.entry(user).or_insert(Doubt::Calls(p.text))),
                _ => {}
            }
        }
        // One that calls what only another's update has, and that one does not go in: it breaks this by itself, whatever is
        // wrong with the other.
        let mut alone: HashMap<usize, Issue> = HashMap::new();
        for &i in order.iter().filter(|i| matches!(why.get(i), Some(Why::Needs(_)))) {
            let own = self.look(&[i], &off).iter().find(|p| matches!(p.cause, Some(Cause::Pair("early", user, ..)) if user == i)).cloned();
            alone.extend(own.map(|p| (i, p)));
        }
        let blockers = self.blockers(&order, &grown, &why);
        let mut others: Vec<Issue> = Vec::new();
        for p in order.iter().filter(|i| !clash.contains(i)).flat_map(|i| grown[i].stops.iter()) {
            if !others.iter().any(|q| same(p, q)) {
                others.push(p.clone());
            }
        }
        // Of several that ask for another version of the loader, the one that asks for the newest is told of first: any other
        // would name one that does not do.
        let least = |p: &Issue| match &p.cause {
            Some(Cause::Version(i, id)) if self.parties(p).len() < 2 => self.news.get(i).and_then(|n| n.local.all_needs().filter(|d| &d.id == id).find_map(|d| at_least(d.any.first()?)).map(|v| (id.clone(), v.to_string()))),
            _ => None,
        };
        for k in 0..others.len() {
            let Some((id, mut top)) = least(&others[k]) else { continue };
            for j in k + 1..others.len() {
                if let Some((_, v)) = least(&others[j]).filter(|(i, v)| *i == id && cmp_ver(v, &top).is_gt()) {
                    others.swap(k, j);
                    top = v;
                }
            }
        }
        let ties: Vec<Vec<usize>> = order.iter().map(|i| grown[i].set.clone()).collect();
        let sorted = beside(&order, &ties);
        let ups: Vec<Up> = sorted.iter().map(|&i| Up {
            path: self.path(i),
            new: self.news[&i].remote.clone(),
            added: !self.asked.contains(&i),
            fresh: (i >= self.here).then(|| {
                let p = self.r.items[i].project.clone().unwrap_or_default();
                Fresh { id: self.news[&i].local.id.clone(), title: p.title, icon: p.icon, about: p.description, users: self.wanting(i, &grown) }
            }),
            wanted: self.wanted(i, &order, grown[&i].set.len() < 2),
            with: grown[&i].set.iter().copied().filter(|&x| x != i).map(|x| self.path(x)).collect(),
            clash: why.contains_key(&i) && clash.contains(&i) && !fresh(i),
            why: why.get(&i).cloned(),
            doubt: self.doubt(i, &grown[&i].set).or_else(|| may.get(&i).cloned()),
            stops: alone.get(&i).into_iter().chain(grown[&i].stops.iter()).chain(odds.get(&i)).map(|p| self.stop(p)).collect(),
        }).collect();
        let places = ups.iter().enumerate().map(|(k, u)| (u.path.clone(), k)).collect();
        let loader = if self.loader { self.look(&[], &[]).iter().map(|p| self.stop(p)).collect() } else { Vec::new() };
        Study { ups, places, blockers, others, loader, rest: whole.stops.iter().map(|p| (p.clone(), self.stop(p))).collect() }
    }

    fn stop(&self, p: &Issue) -> Stop {
        let on = self.parties(p).into_iter().map(|x| self.path(x)).collect();
        let loader = p.fix.as_ref().map(|(_, f)| f).filter(|f| matches!(f, Fix::Loader { .. })).cloned();
        Stop { key: self.key(p), text: p.text.clone(), on, lacks: matches!(p.cause, Some(Cause::Missing(..))), loader }
    }

    /// The new mods among `all` that do not take the mod `x` as it is here, or that it does not take. `lone`: nothing else
    /// tells what it is updated for, so if there are none, the updates.
    fn wanted(&self, x: usize, all: &[usize], lone: bool) -> Vec<String> {
        // Whether the mod `l` does not take `other`.
        let refuses = |l: &Local, other: &Local| {
            let says = |d: &Dep| other.provides.iter().find(|(id, _)| *id == d.id).and_then(|(_, v)| allows(d, v, l.maven));
            l.all_needs().any(|d| says(d) == Some(false)) || l.breaks.iter().any(|d| says(d) == Some(true))
        };
        let (old, here) = (&self.r.items[x].local, self.here);
        let odd = |i: &usize| *i != x && (refuses(&self.news[i].local, old) || refuses(old, &self.news[i].local));
        let named = |new: bool| -> Vec<String> { all.iter().filter(|i| x < here && (**i >= here) == new && odd(i)).map(|&i| self.r.items[i].name().to_string()).collect() };
        let new = named(true);
        if new.is_empty() && lone { named(false) } else { new }
    }

    /// Who needs what the file `x` gives: the mods that ask for one of its ids nobody else gives, as they will be. (A
    /// library packed in it is often packed in others too.)
    fn wanting(&self, x: usize, grown: &HashMap<usize, Grown>) -> Vec<String> {
        let new = |i: usize| self.news.get(&i).filter(|_| grown.contains_key(&i));
        let there = |&i: &usize| i != x && !self.off.contains(&i) && (self.r.items[i].enabled || new(i).is_some());
        let others: HashSet<&String> = (0..self.r.items.len()).filter(there).flat_map(|i| new(i).map_or(&self.r.items[i].local, |n| &n.local).provides.iter().map(|(id, _)| id)).collect();
        let gives: Vec<&String> = self.news[&x].local.provides.iter().map(|(id, _)| id).filter(|id| !others.contains(id)).collect();
        let asks = |&i: &usize| {
            let it = &self.r.items[i];
            let says = new(i).map_or(&it.local, |n| &n.local);
            there(&i) && it.kind == Kind::Mod && says.all_needs().any(|d| gives.contains(&&d.id))
        };
        let page = |i: &usize| self.pages.get(i).is_some_and(|list| list.contains(&x));
        (0..self.r.items.len()).filter(|i| asks(i) || page(i)).map(|i| self.r.items[i].name().to_string()).collect()
    }

    fn doubt(&self, i: usize, set: &[usize]) -> Option<Doubt> {
        let own = |x: usize| {
            let n = &self.news[&x];
            n.unread.clone().map(Doubt::Unread).or_else(|| (!n.local.unread.is_empty()).then_some(Doubt::Parts))
        };
        own(i).or_else(|| set.iter().copied().find(|&x| x != i && own(x).is_some()).map(|x| Doubt::With(self.who(x, true))))
    }

    /// The mods in the way, those that hold the most updates first, and what switching each off would let in.
    fn blockers(&mut self, order: &[usize], grown: &HashMap<usize, Grown>, why: &HashMap<usize, Why>) -> Vec<Blocker> {
        // One that nobody asked to update, tried in its new version for the sake of these and at odds with them all the
        // same: it is in the way as it is.
        let (here, asked) = (self.here, self.asked.clone());
        let aside = |x: usize| x < here && !asked.contains(&x);
        let mut held: Vec<(usize, Vec<usize>)> = Vec::new();
        for &i in order.iter().filter(|i| why.contains_key(i)) {
            let g = &grown[&i];
            let mut in_way: Vec<usize> = g.stops.iter().filter_map(|p| self.other(p, &g.set, Some(i))).filter(|o| !g.set.contains(o) || aside(*o)).collect();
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
                for &i in &list {
                    let g = self.grown(i, &off);
                    if g.stops.is_empty() && !g.set.contains(&o) {
                        frees.push(self.path(i));
                    }
                }
            }
            out.push(Blocker { who: self.who(o, false), holds: list.len(), needed, frees, beta: None });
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
pub(crate) fn unknown(old: &Local) -> Local {
    let provides = old.provides.iter().map(|(id, _)| (id.clone(), String::new())).collect();
    Local { version: String::new(), provides, depends: Vec::new(), breaks: Vec::new(), conflicts: Vec::new(), bounds: Vec::new(), parts: Vec::new(), ..old.clone() }
}

#[cfg(test)]
mod tests {
    use super::super::checks::check;
    use super::super::scan::relations;
    use super::*;
    use crate::testkit::{fabric_game, fabric_mod};

    /// A mod as it is or will be: its id, version, and what it needs and breaks (`depends`, `breaks`).
    type Says = (&'static str, &'static str, &'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)]);

    struct Game {
        r: Report,
        new: Vec<(PathBuf, Local)>,
        there: Vec<(&'static str, Vec<Local>)>, // mods that are not here, on Modrinth: their versions, the newest first
    }

    impl Game {
        /// The mods there are, and the new versions of some of them.
        fn new(now: &[Says], new: &[Says]) -> Self {
            let made = |s: &Says| fabric_mod(&format!("{}.jar", s.0), s.0, s.1, s.2, s.3);
            let mut r = Report { profile: fabric_game(), items: now.iter().map(made).collect(), ..Default::default() };
            relations(&mut r);
            r.issues = check(&r, &HashMap::new()).0;
            Game { r, new: new.iter().map(|s| (made(s).path, made(s).local)).collect(), there: Vec::new() }
        }

        fn list(&self, of: impl Fn(&str) -> bool) -> Vec<(PathBuf, Remote)> {
            self.new.iter().filter(|(_, l)| of(&l.id)).map(|(p, l)| (p.clone(), Remote { version: l.version.clone(), ..Default::default() })).collect()
        }

        /// What `Modrinth` (project, versions with what is in them) has for a lacking mod.
        fn find(&self, lack: Vec<Lack>) -> Vec<Found> {
            let fits = |l: &Lack, v: &Local| v.provides.iter().any(|(id, _)| *id == l.id);
            let out = |l: &Lack, project: &str, all: &[Local]| Found {
                id: l.id.clone(),
                project: project.into(),
                title: format!("{project} title"),
                sure: true,
                options: all.iter().map(|v| Remote { project: project.into(), version: v.version.clone(), file: format!("{project}-{}.jar", v.version), sha1: format!("{project}-{}", v.version), ..Default::default() }).collect(),
                ..Default::default()
            };
            lack.iter().filter_map(|l| self.there.iter().find(|(p, all)| *p == l.id || all.iter().any(|v| fits(l, v))).map(|(p, all)| out(l, p, all))).collect()
        }

        /// Puts what `s` lets in into the game for good, and checks it as a game is checked.
        fn after(&self, s: &Study) -> Vec<Issue> {
            let mut r = self.r.clone();
            for u in s.ups.iter().filter(|u| u.why.is_none()) {
                match r.items.iter_mut().find(|it| it.path == u.path) {
                    Some(it) => it.local = self.new.iter().find(|(p, _)| *p == u.path).unwrap().1.clone(),
                    None => {
                        let local = self.there.iter().flat_map(|(p, all)| all.iter().map(move |v| (format!("{p}-{}.jar", v.version), v))).find(|(f, _)| Path::new(f) == u.path).unwrap().1.clone();
                        r.items.push(crate::testkit::item(&u.path.to_string_lossy(), local));
                    }
                }
            }
            relations(&mut r);
            check(&r, &HashMap::new()).0.into_iter().filter(|i| i.level != Level::Info).collect()
        }

        /// The study with only `asked` asked for (all, if none), the mods `off` switched off and `lost` not read.
        fn study(&self, asked: &[&str], off: &[&str], lost: &[&str]) -> Study {
            let is = |id: &str| asked.is_empty() || asked.contains(&id);
            let ask = Ask { asked: self.list(is), more: self.list(|id| !is(id)), off: off.iter().map(|id| format!("{id}.jar").into()).collect(), ..Default::default() };
            let s = self.ask(&ask, lost);
            // Whatever is let in brings no problem, all of it at once.
            if off.is_empty() && lost.is_empty() && s.ups.iter().all(|u| u.doubt.is_none()) {
                assert!(self.after(&s).is_empty(), "{:#?}", self.after(&s));
            }
            s
        }

        /// New mods put in (`Coming::by`: whose pages ask for them), all updates at hand.
        fn put(&self, come: &[(Says, &[&str])], off: &[&str]) -> Study {
            let new = |id: &str, v: &str| Remote { project: id.into(), version: v.into(), file: format!("{id}-{v}.jar"), sha1: format!("{id}-{v}"), ..Default::default() };
            let coming = come.iter().map(|(s, by)| Coming { new: new(s.0, s.1), read: Ok(packed(*s, &[])), title: s.0.into(), icon: String::new(), about: String::new(), by: by.iter().map(|b| b.to_string()).collect() }).collect();
            self.ask(&Ask { coming, more: self.list(|_| true), off: off.iter().map(|id| format!("{id}.jar").into()).collect(), ..Default::default() }, &[])
        }

        fn ask(&self, ask: &Ask, lost: &[&str]) -> Study {
            let read = |list: Vec<(PathBuf, Remote)>| {
                let (bad, good): (Vec<_>, Vec<_>) = list.into_iter().partition(|(p, _)| lost.iter().any(|id| p == &PathBuf::from(format!("{id}.jar"))));
                let there = |p: &PathBuf| self.there.iter().flat_map(|(n, all)| all.iter().map(move |v| (PathBuf::from(format!("{n}-{}.jar", v.version)), v.clone()))).find(|(q, _)| q == p);
                let of = |p: PathBuf| self.new.iter().find(|(q, _)| q == &p).cloned().or_else(|| there(&p)).unwrap();
                (good.into_iter().map(|(p, _)| of(p)).collect(), bad.into_iter().map(|(p, _)| (p, "no".into())).collect())
            };
            study(&self.r, ask, Read::default(), read, |l| self.find(l)).1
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
                Some(Why::Twice(w)) => format!("twice {}", w.name),
                None => with,
                Some(Why::Refuses(w)) => format!("refuses {}", who(w)),
                Some(Why::Refused(w)) => format!("refused by {}", who(w)),
                Some(Why::Needs(w)) => format!("needs new {}", w.name),
                Some(Why::Uses(w)) => format!("used by {} {}", w.name, w.version),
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
        assert!(s.ups.iter().all(|u| u.why.is_none()) && s.up("voxy.jar".as_ref()).is_none(), "{:?}", told(&s));
        assert!(s.blockers.is_empty());
        assert_eq!(s.up("iris.jar".as_ref()).unwrap().with.len(), 0);
        assert_eq!(s.up("sodium-extra.jar".as_ref()).unwrap().with.len(), 3);
    }

    /// The same game, and a new mod that takes no Sodium as old as the one here: it comes with that and with
    /// Iris, once Voxy is off.
    #[test]
    fn a_new_mod_behind_one() {
        let g = Game::new(
            &[("voxy", "0.2.20", &[], &[("iris", ">=1.12-")]), ("iris", "1.11.7", &[], &[]), ("sodium", "0.9.2", &[], &[]), ("sodium-extra", "0.9.5", &[("sodium", ">=0.9.2")], &[]), ("jade", "1", &[], &[])],
            &[("iris", "1.12.3", &[], &[]), ("sodium", "0.9.4", &[], &[("iris", "<=1.12.0")]), ("sodium-extra", "0.9.7", &[("sodium", "0.9.4")], &[]), ("jade", "2", &[], &[])],
        );
        const OPTIONS: Says = ("options", "2.2.9", &[("sodium", ">=0.9.4")], &[]);
        let s = g.put(&[(OPTIONS, &[])], &[]);
        assert!(matches!(&s.up("options-2.2.9.jar".as_ref()).unwrap().why, Some(Why::Needs(w)) if w.name == "sodium"), "{:?}", told(&s));
        let [b] = &s.blockers[..] else { panic!("{:?}", told(&s)) };
        assert_eq!((b.who.name.as_str(), b.needed, b.frees.iter().any(|p| p.ends_with("options-2.2.9.jar"))), ("voxy", false, true));
        let s = g.put(&[(OPTIONS, &[])], &["voxy"]);
        assert!(s.ups.iter().all(|u| u.why.is_none()) && s.up("jade.jar".as_ref()).is_none(), "{:?}", told(&s));
        assert_eq!(s.up("options-2.2.9.jar".as_ref()).unwrap().with.len(), 2);
        // Whom Sodium is updated for, and Iris, which would go in without it.
        let wanted = |file: &str| s.up(file.as_ref()).unwrap().wanted.clone();
        assert_eq!((wanted("sodium.jar"), wanted("iris.jar")), (vec!["options".to_string()], vec!["sodium".to_string()]));

        // Two want another loader, the newer one last: it is the one told of.
        let s = g.put(&[(("first", "1", &[("fabricloader", ">=98")], &[]), &[]), (("second", "1", &[("fabricloader", ">=99")], &[]), &[])], &[]);
        assert!(s.others[0].text.contains("99") && s.others.len() == 2, "{:?}", s.others);
    }

    /// The library a page asks for goes in with the mod. Where the page's is not the one the mod's file takes, one that
    /// is goes in instead (Indium and Sodium); where nothing in the files asks for it, it stays the page's.
    #[test]
    fn what_a_page_asks_for() {
        let mut g = Game::new(&[("jade", "1", &[], &[])], &[]);
        const LIB: Says = ("lib", "8", &[], &[]);
        let s = g.put(&[(("mod", "1", &[("lib", ">=7")], &[]), &[]), (LIB, &["mod"])], &[]);
        assert_eq!(told(&s), ["lib-8: ", "mod-1: lib-8"]);
        let lib = s.up("lib-8.jar".as_ref()).unwrap();
        assert_eq!((lib.added, &lib.fresh.as_ref().unwrap().users[..]), (true, &["mod".to_string()][..]));
        let s = g.put(&[(("mod", "1", &[], &[]), &[]), (LIB, &["mod"])], &[]);
        assert_eq!(told(&s), ["lib-8: ", "mod-1: lib-8"]);
        assert_eq!(s.up("lib-8.jar".as_ref()).unwrap().fresh.as_ref().unwrap().users, ["mod"]);
        g.there = vec![("lib", vec![packed(LIB, &[]), packed(("lib", "5", &[], &[]), &[])])];
        let old: &[(Says, &[&str])] = &[(("mod", "1", &[("lib", "5")], &[]), &[]), (LIB, &["mod"])];
        assert_eq!(told(&g.put(old, &[])), ["lib-5: ", "mod-1: lib-5"]);
        // There is none that would do: the mod does not go in, and the page's is what is told of.
        g.there.clear();
        let s = g.put(old, &[]);
        assert!(s.up("mod-1.jar".as_ref()).unwrap().why.is_some(), "{:?}", told(&s));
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
        // Modrinth has the mod, but not for this game: told so, by its name.
        let mut g = g;
        g.there = vec![("mapslib", vec![])];
        let s = g.study(&[], &[], &[]);
        assert!(s.others.iter().any(|i| i.text.contains("mapslib title") && i.text.contains("Modrinth")), "{:#?}", s.others);
    }

    /// A mod's file by its words, with other mods packed inside it.
    fn packed(s: Says, inside: &[(&str, &str)]) -> Local {
        let mut l = fabric_mod("x.jar", s.0, s.1, s.2, s.3).local;
        l.provides.extend(inside.iter().map(|(id, v)| (id.to_string(), v.to_string())));
        l
    }

    /// The owner's game of 23.12, by the mods' own files: WunderLib was packed in WorldWeaver, and is a mod of its own by
    /// now, whose new version does not take the old WorldWeaver. All of them go in at once, with it.
    #[test]
    fn a_library_left_the_mod_it_was_in() {
        const OLD: &[(&str, &str)] = &[("bclib", "26.302.x"), ("wover", "26.302.x"), ("wunderlib", "26.302.x")];
        const NEW: &[(&str, &str)] = &[("bclib", "26.303.x"), ("wover", "26.303.x"), ("wunderlib", "26.303.x")];
        const NOT_OLD: &[(&str, &str)] = &[("bclib", "<26.303.0"), ("wover", "<26.303.0"), ("wunderlib", "<26.303.0")];
        let mut g = Game::new(
            &[
                ("betterend", "26.302.2", OLD, &[("bclib", "<26.302.2"), ("wover", "<26.302.2"), ("wunderlib", "<26.302.0")]),
                ("betternether", "26.302.2", OLD, &[("bclib", "<26.302.2"), ("wover", "<26.302.2"), ("wunderlib", "<26.302.0")]),
                ("bclib", "26.302.2", &[("wunderlib", "26.302.x"), ("wover", "26.302.x")], &[("wunderlib", "<26.302.0"), ("wover", "<26.302.2")]),
                ("wover", "26.302.2", &[("wunderlib", "26.302.x")], &[("wunderlib", "<26.302.0")]),
            ],
            &[
                ("betterend", "26.303.0", NEW, NOT_OLD),
                ("betternether", "26.303.0", NEW, NOT_OLD),
                ("bclib", "26.303.0", &[("wunderlib", "26.303.x"), ("wover", "26.303.x")], &[("wunderlib", "<26.303.0"), ("wover", "<26.303.0")]),
                ("wover", "26.303.0", &[("wunderlib", "26.303.x")], &[("wunderlib", "<26.303.0")]),
            ],
        );
        g.r.items[3].local.provides.push(("wunderlib".into(), "26.302.0".into()));
        g.r.issues = check(&g.r, &HashMap::new()).0;
        assert!(g.r.issues.iter().all(|i| i.level == Level::Info), "{:#?}", g.r.issues);
        // Modrinth has none: not one of the four may go in, and why is told. Before, all were let in.
        let s = g.study(&[], &[], &[]);
        assert!(s.ups.len() == 4 && s.ups.iter().all(|u| u.why.is_some()), "{:?}", told(&s));
        g.there = vec![("wunderlib", vec![packed(("wunderlib", "26.303.0", &[], &[("wover", "<26.303.0")]), &[]), packed(("wunderlib", "26.302.0", &[], &[]), &[])])];
        for asked in [&[][..], &["betternether"]] {
            let s = g.study(asked, &[], &[]);
            assert!(s.ups.len() == 5 && s.ups.iter().all(|u| u.why.is_none() && u.with.len() == 4), "{:?}", told(&s));
            let lib = s.up("wunderlib-26.303.0.jar".as_ref()).unwrap();
            let fresh = lib.fresh.as_ref().unwrap();
            assert_eq!((fresh.title.as_str(), fresh.users.len(), s.users(&lib.path).count(), lib.added), ("wunderlib title", 4, 4, true));
        }
    }

    /// The mod that needs the library has no update of its own: it would be left without it all the same.
    #[test]
    fn a_neighbour_loses_the_library() {
        let mut g = Game::new(&[("big", "1", &[], &[]), ("neighbour", "1", &[("lib", ">=1")], &[])], &[("big", "2", &[], &[])]);
        g.r.items[0].local.provides.push(("lib".into(), "1".into()));
        g.r.issues = check(&g.r, &HashMap::new()).0;
        assert!(matches!(g.study(&[], &[], &[]).ups[0].why, Some(Why::Other(_))));
        g.there = vec![("lib", vec![packed(("lib", "3", &[], &[]), &[])])];
        let s = g.study(&[], &[], &[]);
        assert_eq!(told(&s), ["lib-3: ", "big: lib-3"]);
        assert_eq!(s.ups[0].fresh.as_ref().unwrap().users, ["neighbour"]);
    }

    /// Not the newest version of the library is the one: by its number, and by what it says itself. It has a need of its
    /// own, which comes too.
    #[test]
    fn the_version_that_fits() {
        let mut g = Game::new(&[("map", "1", &[], &[])], &[("map", "2", &[("lib", ">=2 <3")], &[])]);
        let lib = |v, deps, breaks| packed(("lib", v, deps, breaks), &[]);
        g.there = vec![
            ("lib", vec![lib("3", &[], &[]), lib("2.5", &[], &[("map", "*")]), lib("2.4", &[("core", "*")], &[]), lib("1", &[], &[])]),
            ("core", vec![packed(("core", "1", &[], &[]), &[])]),
        ];
        let s = g.study(&[], &[], &[]);
        assert_eq!(told(&s).iter().filter(|t| t.starts_with("map: ")).collect::<Vec<_>>(), ["map: lib-2.4 core-1"], "{:?}", told(&s));
        assert_eq!(s.ups.len(), 3);
        // Without that second one not a single version does: the reason is the first mod's.
        g.there.truncate(1);
        let s = g.study(&[], &[], &[]);
        assert!(matches!(&s.up("map.jar".as_ref()).unwrap().why, Some(Why::Other(i)) if matches!(&i.cause, Some(Cause::Missing(_, id)) if id == "lib")), "{:?}", told(&s));
        assert!(s.ups.len() == 1, "{:?}", told(&s));
    }

    /// Only where a part of the new file was not read may the library still be in it: that is told as a doubt, of those
    /// that go in with it too.
    #[test]
    fn a_part_not_read() {
        let mut g = Game::new(&[("big", "1", &[], &[]), ("user", "1", &[("lib", ">=1")], &[])], &[("big", "2", &[], &[]), ("user", "2", &[("lib", ">=1"), ("big", "2")], &[])]);
        g.r.items[0].local.provides.push(("lib".into(), "1".into()));
        g.new[0].1.unread = vec!["META-INF/jars/lib.jar".into()];
        let s = g.study(&[], &[], &[]);
        assert!(s.ups.iter().all(|u| u.why.is_none()), "{:?}", told(&s));
        assert!(matches!(&s.up("big.jar".as_ref()).unwrap().doubt, Some(Doubt::Parts)));
        assert!(matches!(&s.up("user.jar".as_ref()).unwrap().doubt, Some(Doubt::With(w)) if w.name == "big"));
    }

    /// A problem the player took is not told again, nor does it hold anything.
    #[test]
    fn agreed_problems() {
        let g = Game::new(&[("lib", "1", &[], &[]), ("user", "1", &[("lib", "1")], &[])], &[("lib", "2", &[], &[])]);
        let s = g.study(&[], &[], &[]);
        assert_eq!(s.ups[0].stops.iter().map(|x| x.key.as_str()).collect::<Vec<_>>(), ["version|user|lib"]);
        let ask = Ask { asked: g.list(|_| true), agreed: s.ups[0].stops.iter().map(|x| x.key.clone()).collect(), ..Default::default() };
        let s = study(&g.r, &ask, Read::default(), |l| (l.into_iter().map(|(p, _)| (p, g.new[0].1.clone())).collect(), vec![]), |_| vec![]).1;
        assert!(s.ups[0].why.is_none());
    }

    /// Nothing is known of it, so nothing is claimed: it is not held, nor held to blame.
    #[test]
    fn not_read() {
        let g = Game::new(&[("sodium", "1", &[], &[]), ("extra", "1", &[("sodium", "1")], &[])], &[("sodium", "2", &[], &[]), ("extra", "2", &[("sodium", "2")], &[])]);
        let s = g.study(&[], &[], &["extra"]);
        assert!(s.ups.iter().all(|u| u.why.is_none()), "{:?}", told(&s));
        assert!(matches!(&s.up("extra.jar".as_ref()).unwrap().doubt, Some(Doubt::Unread(e)) if e == "no"));
    }
}
