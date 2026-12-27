//! What a player has achieved, for the picture of the world (`recap`): each with its name, its badge and its day.

use super::defs::{Frame, Set};
use super::pics::{self, Pics};
use super::record::{self, Record};
use super::{State, one_view, view};
use crate::world::draw::Colors;
use crate::world::stack::Stack;
use crate::world::thing_icons::{self, Icons};
use eframe::egui::{self, Pos2};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Feat {
    pub title: String,
    pub from: String, // the mod's name; empty: the game's own
    pub at: i64,      // when, by the clock on the wall; 0: not told
    pub rank: u8,     // 0 a challenge, 1 a goal, 2 where a page begins, 3 the rest
    frame: Frame,
    icon: Stack,
}

impl Feat {
    /// Its day in words; empty: not known.
    pub fn day(&self) -> String {
        if self.at > 0 { one_view::date(self.at) } else { String::new() }
    }
}

/// Whose advancements the tab shows: the UUID, the name, their file.
pub(in crate::world) struct Whose {
    pub uuid: String,
    pub name: String,
    pub file: Option<PathBuf>,
    pub seen: u64,   // when they last played
    pub you: bool,   // the one whose world it is
    pub alone: bool, // nobody else has been in it
}

/// Whether all is read that can be; there may be none to achieve, in a game too old for them.
pub(in crate::world) fn ready(s: &State) -> bool {
    s.set.as_ref().map_or(s.lost, |x| x.defs.is_empty() || s.record.is_some())
}

/// All that player has done, the first first; none: it is not read yet.
pub(in crate::world) fn of(s: &State) -> Option<(Option<Whose>, Vec<Feat>)> {
    if !ready(s) {
        return None;
    }
    let whose = s.person().map(|p| Whose { uuid: p.uuid.clone(), name: p.name.clone(), file: p.file.as_ref().map(|f| f.0.clone()), seen: p.seen, you: p.you, alone: s.people.len() == 1 });
    Some((whose, s.set.as_ref().zip(s.record.as_ref()).map(|(set, r)| all(set, r)).unwrap_or_default()))
}

fn all(set: &Set, r: &Record) -> Vec<Feat> {
    let mut out: Vec<Feat> = Vec::new();
    for (def, at) in set.defs.iter().zip(&r.got).filter_map(|(d, g)| Some((d, g.at?))) {
        let from = if def.source == 0 { String::new() } else { set.sources[def.source].name.clone() };
        let rank = match def.frame {
            Frame::Challenge => 0,
            Frame::Goal => 1,
            Frame::Task if def.first => 2,
            Frame::Task => 3,
        };
        out.push(Feat { title: def.title.clone(), from, at, rank, frame: def.frame, icon: def.icon.clone() });
    }
    out.sort_by_key(|f| f.at);
    out
}

/// When the player came to the world, as far as their file tells, by the clock on the wall.
pub(in crate::world) fn first(file: &std::path::Path) -> Option<i64> {
    record::first(file).map(|at| at + crate::os::local_offset(at as u64))
}

/// The pictures badges are painted with, in a context of its own.
#[derive(Default)]
pub(in crate::world) struct Badges {
    icons: Icons,
    pics: Pics,
}

impl Badges {
    /// A badge `points` a side, its middle at `at`.
    pub fn paint(&self, p: &egui::Painter, at: Pos2, points: f32, f: &Feat) {
        view::badge(p, &self.pics, &self.icons, (at, points), (f.frame, &f.icon, &f.title), true);
    }

    /// Makes the pictures that were lacking; whether there were any.
    pub fn fill(&mut self, ctx: &egui::Context, colors: &Colors) -> bool {
        let (icons, all) = (self.icons.ask(), self.pics.ask());
        let any = icons.is_some() || all.is_some();
        if let Some(i) = icons {
            self.icons.arrived(ctx, thing_icons::make(i, colors));
        }
        if let Some(a) = all {
            self.pics.arrived(ctx, pics::make(a, colors));
        }
        any
    }
}

/// The same in the window, with the pictures its tab has.
pub(in crate::world) fn badge(p: &egui::Painter, icons: &Icons, s: &State, at: Pos2, points: f32, f: &Feat) {
    view::badge(p, &s.pics, icons, (at, points), (f.frame, &f.icon, &f.title), true);
}

#[cfg(test)]
impl Feat {
    pub fn sample(title: &str, from: &str, at: i64, icon: &str, great: bool) -> Feat {
        let (rank, frame) = if great { (0, Frame::Challenge) } else { (3, Frame::Task) };
        Feat { title: title.into(), from: from.into(), at, rank, frame, icon: Stack { id: icon.into(), n: 1, ..Stack::default() } }
    }
}
