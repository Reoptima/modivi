//! «Итоги мира»: a picture of the world to keep or to show to friends — a view of it, its name, a player's numbers and
//! achievements. Its window (`window.rs`) opens from the tab «Достижения». The backgrounds are made from the world's files
//! while it is open: the places worth showing (`places.rs`), how each is looked at (`angle.rs`), drawn by the graphics card
//! (`view3d/still.rs`), and the map from above (`above.rs`); or it is a view the player finds in the 3D map (`own.rs`), or
//! their own screenshot. The picture is laid out and painted in `card.rs`, its numbers are of `numbers.rs`.
//!
//! Here: what the window holds and what is made for it in the background. Nothing is written but the picture saved; the
//! backgrounds go with the window.

mod above;
mod angle;
mod card;
mod jobs;
mod numbers;
pub(super) mod own;
mod places;
#[cfg(test)]
mod tests;
mod window;

pub use jobs::Told;
pub(super) use jobs::{Job, all as jobs, arrived, screenshot};
pub(super) use window::show;

use super::advancements::feats::{self, Feat, Whose};
use super::draw::Dim;
use super::view3d::still::{Desk, Land, Model, Shot};
use super::Win;
use crate::game::prefs;
use angle::Angle;
use card::{Press, Sheet};
use eframe::egui;
use numbers::Number;
use places::Kind;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Achievements the picture has room for.
const MOST: usize = 5;
/// The small pictures a view is rated by.
const SMALL: [i32; 2] = [320, 180];
/// Threads that read the world while the game is closed.
const THREADS: usize = 4;
/// What a low sun must make up for: by day a place is seen best.
const LOW: f32 = 0.1;

/// A background on offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Place(Kind),
    Map,
    Own,  // found by the player in the 3D map
    Shot, // the player's screenshot
}

/// The hour of a picture, as the menu has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hour {
    Dawn,
    Day,
    Dusk,
    Night,
}

/// How a place is looked at: which of its ways, at what hour (none: there is no sky over it).
pub type Look = (usize, Option<Hour>);

/// The cut a dimension's map is looked at with: the height, how deep under it (`Win::cut_of`).
type Cut = (Option<i32>, Option<i32>);

/// What a picture of the card is for.
#[derive(Clone, Copy, Debug)]
enum Key {
    Small(What, usize), // to rate a look by, its number among those of the place
    Whole(What, Look),
}

/// A background, and what is known of it.
struct Back {
    what: What,
    place: Option<(usize, [f32; 3])>, // the dimension and where in it
    angles: Option<Vec<Angle>>,       // none: not made yet
    rated: Vec<(Look, f32)>,          // the best first, once all are
    left: usize,                      // still to be rated
    look: Option<Look>,               // the one wanted
    asked: Option<Look>,              // being drawn
    has: Option<Look>,                // the one `px` shows
    px: Option<Arc<Vec<u8>>>,         // the whole of it, RGB
    made: u64,                        // the picture's number, another with each
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Page {
    #[default]
    Numbers,
    Feats,
}

/// What was done with the picture last.
enum Said {
    Copied,
    Saved(PathBuf),
    Failed(String),
}

/// What the window shows of the picture: with anything of it another, the picture is made again.
#[derive(Clone, Debug, PartialEq)]
pub struct Print {
    sheet: Sheet,
    back: u64, // the background's number
    size: [usize; 2],
}

/// The window's state, while it is open.
pub(super) struct Recap {
    id: u64, // what was made for another opening is not taken
    stop: Arc<AtomicBool>,
    dir: PathBuf,
    world: String, // its name
    whose: Option<Whose>,
    feats: Vec<Feat>, // in the list's order: those chosen first at the start
    marked: Vec<bool>,
    mods: bool, // some of them are of mods
    numbers: Option<Vec<Number>>, // none: being read
    first: Option<i64>, // when the player came to the world
    kept: Vec<numbers::What>, // the numbers chosen, also those this player has none of
    page: Page,
    // The backgrounds.
    dims: Vec<(Dim, Cut)>,
    land: Land,
    backs: Vec<Back>,
    chosen: Option<What>,
    asked: bool,          // the places are being looked for
    known: bool,          // they are known
    looking: bool,        // which is the best is not known yet
    pass: VecDeque<What>, // the places still to be rated: the first is on the card
    making: Option<What>, // its square is being made
    ready: Option<(What, Box<Model>)>, // made, and waits for the card
    desk: Arc<Mutex<Desk<Key, What>>>,
    flat: bool, // the card cannot draw them
    // The picture.
    press: Option<Box<Press>>, // none: at work
    print: Option<Print>,
    shown: Option<egui::TextureHandle>,
    strip: Option<egui::TextureHandle>, // the backgrounds small, side by side
    size: [usize; 2], // the preview's, in pixels
    out: Option<bool>, // to be copied (true) or saved
    said: Option<Said>,
    pick: bool,    // the system's window for a screenshot is to open
    picking: bool, // it is open
    bad: Option<String>, // why the screenshot was not taken
    own: Option<own::Own>, // the player is looking for a view in the 3D map
    look: window::Sizes,
}

impl Drop for Recap {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Opens the window for the player whose advancements are shown.
pub(super) fn open(w: &mut Win) {
    let Some((whose, all)) = feats::of(&w.advancements) else { return };
    let kept = numbers::chosen(&prefs::setting(&w.game, prefs::RECAP_NUMBERS));
    w.recap = Some(Box::new(Recap::new(w.dir.clone(), w.name.clone(), whose, all, kept)));
}

/// The list of achievements and which are on the picture at first: challenges, goals, the firsts of pages, the latest of
/// them; they stand first, each part by its days.
fn listed(all: Vec<Feat>) -> (Vec<Feat>, Vec<bool>) {
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|&k| (all[k].rank, std::cmp::Reverse(all[k].at)));
    order.truncate(MOST);
    let (on, off): (Vec<_>, Vec<_>) = all.into_iter().enumerate().partition(|(k, _)| order.contains(k));
    let marked = (0..on.len() + off.len()).map(|k| k < on.len()).collect();
    (on.into_iter().chain(off).map(|f| f.1).collect(), marked)
}

/// The days from the first to the last, in words; the text puts the year, once where it is the same.
fn days(first: Option<i64>, last: i64) -> String {
    let [year, month, day, ..] = crate::time::civil(last);
    let named = |m: i64, d: i64| t!("ui-day", day = d, month = m);
    let to = named(month, day);
    let Some([y, m, d, ..]) = first.filter(|f| *f < last).map(crate::time::civil).filter(|f| f[..3] != [year, month, day]) else {
        return t!("advancements-date", date = to, year = year.to_string());
    };
    let same = if y == year { "yes" } else { "no" };
    t!("recap-days", same = same, from = named(m, d), since = y.to_string(), to = to, year = year.to_string())
}

impl Hour {
    const ALL: [Hour; 4] = [Hour::Dawn, Hour::Day, Hour::Dusk, Hour::Night];

    /// Its name in the texts.
    fn id(self) -> &'static str {
        match self {
            Hour::Dawn => "dawn",
            Hour::Day => "day",
            Hour::Dusk => "dusk",
            Hour::Night => "night",
        }
    }

    /// The game's time for a way to look.
    fn ticks(self, a: &Angle) -> f32 {
        match self {
            Hour::Dawn => angle::DAWN,
            Hour::Day => a.day,
            Hour::Dusk => angle::DUSK,
            Hour::Night => angle::NIGHT,
        }
    }
}

impl Back {
    fn new(what: What, place: Option<(usize, [f32; 3])>) -> Back {
        Back { what, place, angles: None, rated: Vec::new(), left: 0, look: None, asked: None, has: None, px: None, made: 0 }
    }

    /// The ways to look at it are known: each is to be rated by day, and with a low sun where that suits it.
    fn ways(&mut self, angles: Vec<Angle>, open: bool) {
        for (k, a) in angles.iter().enumerate() {
            let low = [(Hour::Dawn, angle::DAWN), (Hour::Dusk, angle::DUSK)].into_iter().filter(|h| a.low.contains(&h.1)).map(|h| Some(h.0));
            let day = if open { Some(Hour::Day) } else { None };
            self.rated.extend(std::iter::once(day).chain(low.filter(|_| open)).map(|h| ((k, h), 0.0)));
        }
        self.left = self.rated.len();
        self.angles = Some(angles);
    }

    /// A small picture of its look number `n`; with the last of them, the best is the one wanted.
    fn rate(&mut self, n: usize, px: &[u8]) {
        let Some((a, r)) = self.angles.as_ref().zip(self.rated.get_mut(n)) else { return };
        let low = matches!(r.0.1, Some(Hour::Dawn | Hour::Dusk));
        r.1 = a[r.0.0].score + angle::look(px, SMALL[0] as usize) * 0.9 - if low { LOW } else { 0.0 };
        self.left = self.left.saturating_sub(1);
        if self.left == 0 {
            self.rated.sort_by(|a, b| b.1.total_cmp(&a.1));
            self.look = self.rated.first().map(|r| r.0);
        }
    }

    /// The ways to look at it at that hour, the best first.
    fn sides(&self, hour: Option<Hour>) -> Vec<usize> {
        let as_by_day = if hour == Some(Hour::Night) { Some(Hour::Day) } else { hour };
        self.rated.iter().filter(|r| r.0.1 == as_by_day).map(|r| r.0.0).collect()
    }

    /// The hours its picture may have: a low sun only where it is seen or lights the place; none in a cave.
    fn hours(&self) -> Vec<Hour> {
        if self.left > 0 || self.rated.iter().all(|r| r.0.1.is_none()) {
            return Vec::new();
        }
        Hour::ALL.into_iter().filter(|h| !self.sides(Some(*h)).is_empty()).collect()
    }

    /// Looks at it from the next side, by what they are rated.
    fn other_side(&mut self) {
        let Some((a, hour)) = self.look else { return };
        let all = self.sides(hour);
        let next = all.iter().position(|k| *k == a).map_or(0, |k| (k + 1) % all.len());
        self.look = all.get(next).map(|k| (*k, hour));
    }

    /// Another hour: from the same side, if that suits it, else from the best for it.
    fn at_hour(&mut self, hour: Hour) {
        let Some((a, _)) = self.look else { return };
        let all = self.sides(Some(hour));
        self.look = if all.contains(&a) { Some((a, Some(hour))) } else { all.first().map(|k| (*k, Some(hour))) }.or(self.look);
    }

    /// How it is to be drawn, if it is not so yet and nobody was asked.
    fn wants(&self) -> Option<Look> {
        self.look.filter(|l| self.left == 0 && self.has != Some(*l) && self.asked != Some(*l))
    }

    fn shot(&self, key: Key, size: [i32; 2], look: Look) -> Option<Shot<Key>> {
        let a = self.angles.as_ref()?.get(look.0)?;
        Some(Shot { key, size, cam: a.cam, hour: look.1.map(|h| h.ticks(a)) })
    }

    /// Its picture came.
    fn came(&mut self, px: Arc<Vec<u8>>) {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        (self.px, self.made) = (Some(px), NEXT.fetch_add(1, Ordering::Relaxed));
    }
}

impl What {
    /// Where its small picture is in the strip.
    fn slot(self) -> usize {
        match self {
            What::Place(Kind::Home | Kind::Start) => 0,
            What::Place(Kind::Loved) => 1,
            What::Place(Kind::Last) => 2,
            What::Map => 3,
            What::Own => 4,
            What::Shot => 5,
        }
    }
}

/// The player's own screenshot is wanted: for which opening, the title of the window that asks for it, and the folder it
/// opens at, the game's.
pub(super) fn wants_shot(w: &mut Win) -> Option<(u64, String, PathBuf)> {
    let r = w.recap.as_mut().filter(|r| r.pick)?;
    (r.pick, r.picking) = (false, true);
    Some((r.id, t!("recap-shot-pick"), [w.game.join("screenshots"), w.game.clone()].into_iter().find(|p| p.is_dir())?))
}

impl Recap {
    /// A new window, with nothing made yet.
    fn new(dir: PathBuf, world: String, whose: Option<Whose>, all: Vec<Feat>, kept: Vec<numbers::What>) -> Recap {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let (feats, marked) = listed(all);
        Recap {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            stop: Arc::default(),
            dir,
            world,
            mods: feats.iter().any(|f| !f.from.is_empty()),
            whose,
            feats,
            marked,
            numbers: None,
            first: None,
            kept,
            page: Page::default(),
            dims: Vec::new(),
            land: Land::default(),
            backs: Vec::new(),
            chosen: None,
            asked: false,
            known: false,
            looking: true,
            pass: VecDeque::new(),
            making: None,
            ready: None,
            desk: Arc::default(),
            flat: false,
            press: Some(Box::default()),
            print: None,
            shown: None,
            strip: None,
            size: [0; 2],
            out: None,
            said: None,
            pick: false,
            picking: false,
            bad: None,
            own: None,
            look: window::Sizes::default(),
        }
    }

    /// The player is looking for a view in the 3D map.
    pub(super) fn seeks(&self) -> bool {
        self.own.is_some()
    }

    pub(super) fn id(&self) -> u64 {
        self.id
    }

    fn back(&self, what: What) -> Option<&Back> {
        self.backs.iter().find(|b| b.what == what)
    }

    fn back_mut(&mut self, what: What) -> Option<&mut Back> {
        self.backs.iter_mut().find(|b| b.what == what)
    }

    fn chosen(&self) -> Option<&Back> {
        self.chosen.and_then(|c| self.back(c))
    }

    /// The numbers on the picture.
    fn on(&self) -> Vec<Number> {
        let all = self.numbers.iter().flatten();
        all.filter(|n| self.kept.contains(&n.what)).take(numbers::MOST).copied().collect()
    }

    /// What is written on the picture.
    fn sheet(&self) -> Sheet {
        let when = self.whose.as_ref().filter(|p| p.seen > 0).map(|p| days(self.first, p.seen as i64 + crate::os::local_offset(p.seen)));
        let name = self.whose.as_ref().map(|p| p.name.clone()).filter(|n| !n.is_empty());
        let mut feats: Vec<Feat> = self.feats.iter().zip(&self.marked).filter(|f| *f.1).map(|f| f.0.clone()).collect();
        feats.sort_by_key(|f| f.at);
        let n = self.feats.len();
        Sheet {
            over: t!("recap-title"),
            name: self.world.clone(),
            about: match (name, when) {
                (Some(name), Some(when)) => t!("recap-by", name = name, when = when),
                (name, when) => name.or(when).unwrap_or_default(),
            },
            done: (n > 0).then(|| (crate::ui::grouped(n), t!("recap-done", n = n, mods = if self.mods { "yes" } else { "no" }))),
            feats,
            numbers: self.on().iter().map(Number::big).collect(),
        }
    }

    /// The land's places are all rated, or there are none: the best of them is shown, or the map, unless the player chose.
    fn settled(&mut self) {
        let best = self.backs.iter().filter(|b| b.px.is_some() && !b.rated.is_empty()).max_by(|a, b| a.rated[0].1.total_cmp(&b.rated[0].1)).map(|b| b.what);
        let map = self.back(What::Map).map(|b| b.px.is_some());
        if self.chosen.is_none() && best.is_none() && map == Some(false) {
            return; // it is still being drawn
        }
        self.looking = false;
        self.backs.retain(|b| !matches!(b.what, What::Place(_)) || b.px.is_some());
        self.chosen = self.chosen.filter(|c| self.back(*c).is_some()).or(best).or(map.map(|_| What::Map));
    }

    /// The card cannot draw a world: what needs that is no choice.
    fn flatten(&mut self) {
        self.pass.clear();
        self.ready = None;
        self.backs.retain(|b| !matches!(b.what, What::Place(_) | What::Own));
        self.chosen = self.chosen.filter(|c| self.back(*c).is_some());
    }

    /// What is to be made in the background now. The places are gone through one after another: the square of the next is
    /// made while the card draws the one before.
    fn drive(&mut self, threads: usize) -> Vec<Job> {
        let mut out = Vec::new();
        let desk = self.desk.clone();
        let Ok(mut desk) = desk.lock() else { return out };
        for (key, px) in desk.done() {
            match key {
                Key::Small(what, n) => _ = self.back_mut(what).map(|b| b.rate(n, &px)),
                Key::Whole(what, look) => out.push(Job::Whole(what, look, px)),
            }
        }
        if desk.failed && !self.flat {
            self.flat = true;
            self.flatten();
        }
        while let Some(&what) = self.pass.front() {
            let done = self.back(what).is_none_or(|b| b.has.is_some() || b.angles.as_ref().is_some_and(Vec::is_empty));
            if !done {
                break;
            }
            self.pass.pop_front();
        }
        if self.looking && self.known && self.pass.is_empty() {
            self.settled();
        }
        // The place the card is wanted for: the one to be rated, then the one shown.
        let now = self.pass.front().copied().or(self.chosen.filter(|c| matches!(c, What::Place(_))));
        if let Some(what) = now
            && !desk.has(what)
            && self.ready.as_ref().is_some_and(|r| r.0 == what)
            && let Some((_, model)) = self.ready.take()
        {
            desk.put(what, model);
            // What was asked of the place before is not drawn any more.
            self.backs.iter_mut().for_each(|b| b.asked = None);
            let b = self.back(what);
            for (n, r) in b.iter().filter(|b| b.left > 0).flat_map(|b| b.rated.iter().enumerate()) {
                b.and_then(|b| b.shot(Key::Small(what, n), SMALL, r.0)).into_iter().for_each(|s| desk.ask(s));
            }
        }
        for what in self.pass.front().copied().into_iter().chain(self.chosen) {
            let has = desk.has(what);
            if let Some(b) = self.back_mut(what)
                && has
                && let Some(look) = b.wants()
                && let Some(s) = b.shot(Key::Whole(what, look), card::PIXELS.map(|v| v as i32), look)
            {
                desk.ask(s);
                b.asked = Some(look);
            }
        }
        // The next square: of a place not looked at yet, or of the one shown, when it is wanted from another side.
        if self.making.is_none() && self.ready.is_none() && !self.flat {
            let first = self.pass.iter().copied().find(|w| self.back(*w).is_some_and(|b| b.angles.is_none()));
            let again = self.chosen.filter(|c| self.pass.is_empty() && !desk.has(*c) && self.back(*c).is_some_and(|b| b.wants().is_some()));
            if let Some(what) = first.or(again)
                && let Some((k, at)) = self.back(what).and_then(|b| b.place)
            {
                let (dim, cut) = self.dims[k].clone();
                self.making = Some(what);
                out.push(Job::Square(what, jobs::Square { world: self.dir.clone(), dim, at, cut, land: self.land.clone(), threads, stop: self.stop.clone(), rate: first.is_some() }));
            }
        }
        out
    }

    /// The picture itself: made again when anything of it is another.
    fn print(&mut self) -> Option<Job> {
        let back = self.chosen().and_then(|b| b.px.clone().map(|px| (b.made, px)));
        if self.press.is_none() || self.size[0] == 0 || self.numbers.is_none() {
            return None;
        }
        let want = Print { sheet: self.sheet(), back: back.as_ref().map_or(0, |b| b.0), size: self.size };
        let back = back.map(|b| b.1);
        if let Some(copy) = self.out.take() {
            return Some(Job::Out { press: self.press.take()?, back, sheet: want.sheet, copy });
        }
        if self.print.as_ref() == Some(&want) {
            return None;
        }
        Some(Job::Print { press: self.press.take()?, back, want })
    }
}
