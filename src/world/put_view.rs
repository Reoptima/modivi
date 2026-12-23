//! «Поставь …» in «Где строить портал» (`portal_view.rs`): what a click puts while the planner is open — the place of
//! «Один портал», its own portal, a place of the road or its own portal in the Nether — and only while a plate over the map
//! or the 3D view says so; the plate itself, where a click would put it, the ways without the map («У игрока», «Или выбери
//! портал», «По координатам»), the clicks on the map and in 3D, Esc.

use super::layers::gem;
use super::map::{self, to_block, to_screen};
use super::portal::{self, Opening, side};
use super::portal_view::{COLOR, Planner, Portals, dim_of, fog, gem_spot, gem_under, height, picks, planning, read_ground, sight, word};
use super::route_view::{self, Road};
use super::{Tab, View, Win};
use crate::ui::{Roomy, Tip};
use crate::world::chunk;
use crate::world::cut::{self, Pos};
use crate::world::marks::{Kind, NETHER, OVERWORLD};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, StrokeKind, pos2, vec2};

/// What a click puts while «Поставь …» is on: the place of «Один портал», its own portal on the other side, a point of
/// the road (0, 1), or a point's own portal in the Nether.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Put {
    Place,
    Own,
    Point(usize),
    PointOwn(usize),
}

/// A way to put it chosen in the card instead of a click: at a block (and whether the land's height is to be read
/// there), or the portal of a chunk («Или выбери портал»: the block is in that chunk).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Chosen {
    At([i32; 3], bool),
    Pick([i32; 3]),
}

/// Where a click on the map would put it now: the block (x, z) under the pointer, or in the map's middle while the map
/// has the keyboard (`keys`); the portal standing there, or the chunk of a portal's diamond there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Aim {
    at: [i32; 2],
    portal: Option<Opening>,
    gem: Option<Pos>,
    keys: bool,
}

/// Whose height a put asks to be read at its block: «Один портал»'s place or its own portal (true), a road point's place
/// or its own portal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Read {
    Plan(bool),
    Point(usize, bool),
}

impl Planner {
    /// Where `put` is put: the Nether (true) or the Overworld; None: either (a place not put yet goes where the map is).
    fn side_of(&self, put: Put) -> Option<bool> {
        match put {
            // Not put yet: where the map is; but a road's place open in «Один портал» goes to the Overworld.
            Put::Place if self.empty => self.road.as_ref().and_then(|r| r.open).map(|_| false),
            Put::Place => Some(self.plan.nether),
            Put::Own => Some(!self.plan.nether),
            Put::Point(_) => Some(false),
            Put::PointOwn(_) => Some(true),
        }
    }

    /// Whether `put` is there already and is put again: Esc keeps it where it was.
    fn again(&self, put: Put) -> bool {
        let end = |k: usize| self.road.as_ref().and_then(|r| r.ends[k].as_ref());
        match put {
            Put::Place => !self.empty,
            Put::Own => self.plan.own.is_some(),
            Put::Point(k) => end(k).is_some(),
            Put::PointOwn(k) => end(k).is_some_and(|p| p.own.is_some()),
        }
    }

    /// The height a click on the map puts `put` at till the land's is read: where it stood, else the sea's.
    fn y_of(&self, put: Put) -> i32 {
        let end = |k: usize| self.road.as_ref().and_then(|r| r.ends[k].as_ref());
        match put {
            Put::Place if self.empty => 64,
            Put::Place => self.plan.place.lo[1],
            Put::Own => self.plan.own.map_or(self.plan.place.lo[1], |o| o.lo[1]),
            Put::Point(k) => end(k).map_or(64, |p| p.place.lo[1]),
            Put::PointOwn(k) => end(k).map_or(64, |p| p.own.map_or(p.place.lo[1], |o| o.lo[1])),
        }
    }

    /// A click (or Enter, or a way chosen in the card) on block `at` of the Nether (`nether`) or the Overworld while
    /// «Поставь …» is on: what it puts goes there — the portal standing there (`standing`), the one of the chunk of a
    /// diamond clicked (`gem`), or one to build. Then the road's next point still to put, if any. None: nothing put
    /// (nothing is being put, or not in this dimension); else whose height to read there, with `read` (the map's click
    /// knows none, a block in 3D does).
    fn put_on(&mut self, nether: bool, at: [i32; 3], standing: Option<Opening>, gem: Option<[i32; 3]>, read: bool) -> Option<Option<Read>> {
        let put = self.put?;
        if self.side_of(put).is_some_and(|s| s != nether) {
            return None;
        }
        (self.pick, self.ground) = (None, None);
        let wanted = match put {
            Put::Point(k) | Put::PointOwn(k) => {
                let own = put == Put::PointOwn(k);
                let road = self.road.as_mut()?;
                let new = road.put(k, own, at, standing, gem);
                // The other point, if it is not put yet (this one may still wait for its portal to be read).
                self.put = if own { None } else { Some(1 - k).filter(|&j| road.ends[j].is_none()).map(Put::Point) };
                (new && read).then_some(Read::Point(k, own))
            }
            Put::Place => {
                if self.empty {
                    (self.plan.nether, self.empty) = (nether, false);
                }
                self.put = None;
                match (standing, gem) {
                    (Some(o), _) => {
                        (self.plan.place, self.plan.built) = (o, true);
                        None
                    }
                    (None, Some(b)) => {
                        self.pick = Some((nether, b));
                        None
                    }
                    (None, None) => {
                        (self.plan.place, self.plan.built) = (Opening::small(at, self.plan.place.axis), false);
                        read.then_some(Read::Plan(false))
                    }
                }
            }
            Put::Own => {
                (self.plan.own, self.put) = (Some(Opening::small(at, self.axis)), None);
                read.then_some(Read::Plan(true))
            }
        };
        Some(wanted)
    }

    /// Esc, «Отмена»: «Поставь …» off, nothing put; what was there stays, and what was half typed in «По координатам»
    /// goes. Whether it was on.
    fn stop(&mut self) -> bool {
        let Some(put) = self.put else { return false };
        self.told = t!("world_portal-put-off", again = if self.again(put) { "yes" } else { "no" });
        (self.put, self.typed) = (None, None);
        true
    }
}

/// What «Поставь …» would put where a click would put it (`Planner::aim`): a point's sign, else a portal's diamond, over a
/// portal ringed in dashes; with the keyboard, a cross in the map's middle where Enter puts it.
pub(super) fn preview(painter: &egui::Painter, w: &Win, rect: Rect) {
    let (Some(map), Some((put, aim))) = (w.map.as_ref(), w.portals.plan.as_ref().and_then(|pl| Some((pl.put?, pl.aim?)))) else { return };
    let view = map.view;
    let at = match (aim.portal, aim.gem) {
        (Some(o), _) => to_screen(view, rect, (o.lo[0] + o.hi[0] + 1) as f64 / 2.0, (o.lo[2] + o.hi[2] + 1) as f64 / 2.0),
        (None, Some(c)) => {
            let (key, i) = cut::split(c);
            gem_spot(map, rect, c, map.areas.get(&key).map_or(chunk::PORTAL, |a| a.finds[i]))
        }
        (None, None) => to_screen(view, rect, aim.at[0] as f64 + 0.5, aim.at[1] as f64 + 0.5),
    };
    if aim.keys {
        let (c, dark) = (rect.center(), Color32::from_black_alpha(190));
        for d in [vec2(9.0, 0.0), vec2(0.0, 9.0)] {
            painter.line_segment([c - d, c + d], Stroke::new(4.0, dark));
            painter.line_segment([c - d, c + d], Stroke::new(2.0, Color32::WHITE));
        }
    }
    match put {
        Put::Point(k) => route_view::ghost_badge(painter, at, k + 1, aim.portal.is_some() || aim.gem.is_some()),
        _ => {
            gem(painter, at, 6.0, COLOR.gamma_multiply(0.75));
            route_view::dashed_ring(painter, at, 14.0);
        }
    }
}

/// What a click does while the planner is open, in words: under the map, or under the 3D view (`solid`). None in 3D while
/// nothing is being put: a click there does what it always does.
pub(super) fn click_hint(w: &Win, solid: bool) -> Option<String> {
    let pl = w.portals.plan.as_ref()?;
    match pl.put {
        Some(put) => Some(how_now(w, put)),
        None if solid => None,
        None if pl.road.as_ref().is_some_and(Road::shown) => Some(t!("world_portal-route-click")),
        None => Some(t!("world_portal-click")),
    }
}

/// What «Поставь …» puts now, if anything.
pub(super) fn putting(w: &Win) -> Option<Put> {
    w.portals.plan.as_ref().and_then(|pl| pl.put)
}

/// Whether «Поставь …» puts it in the dimension shown: else its plate says where, with a button there.
pub(super) fn puts_here(w: &Win) -> bool {
    let shown = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)).map(|into| !into);
    w.portals.plan.as_ref().and_then(|pl| Some(pl.side_of(pl.put?))).is_some_and(|side| shown.is_some() && side.is_none_or(|s| Some(s) == shown))
}

/// «Поставь …» on: a click puts `put` now, «По координатам» starts closed. The map goes to the dimension it is put in;
/// the 3D view stays (its plate says where, with a button there).
pub(super) fn start(ctx: &egui::Context, w: &mut Win, put: Put) {
    let Some(pl) = w.portals.plan.as_mut() else { return };
    (pl.put, pl.aim, pl.typed) = (Some(put), None, None);
    pl.told.clear();
    if let Some(nether) = pl.side_of(put)
        && !super::view3d::ready(w)
    {
        go_side(ctx, w, nether);
    }
    ctx.request_repaint();
}

/// Esc, «Отмена»: «Поставь …» off, nothing put. Whether it was on.
pub(super) fn stop_putting(w: &mut Win) -> bool {
    w.portals.plan.as_mut().is_some_and(Planner::stop)
}

/// How a block of the dimension shown (the Nether: `Some(true)`; None: the End, a mod's) is scaled in the Nether
/// (`nether`) or the Overworld, as the game scales a way between dimensions (`DimensionType.getTeleportationScale`: the
/// Nether's blocks count 8, the others' 1): ÷ 8 into the Nether, × 8 out of it, else as it is — the End's land is the
/// Overworld's size.
fn scale_to(shown: Option<bool>, nether: bool) -> f64 {
    match (shown == Some(true), nether) {
        (false, true) => 0.125,
        (true, false) => 8.0,
        _ => 1.0,
    }
}

/// The map to the Nether (`nether`) or the Overworld at the same land (`scale_to`), as near; the 3D view goes through,
/// as by a portal.
fn go_side(ctx: &egui::Context, w: &mut Win, nether: bool) {
    let Some(map) = w.map.as_ref() else { return };
    let shown = portal::way(&map.dim.id).map(|into| !into);
    if shown == Some(nether) {
        return;
    }
    let Some(k) = dim_of(w, nether) else { return };
    if super::view3d::ready(w) {
        let at = near(w, nether);
        super::view3d::show_through(ctx, w, k, at);
        return;
    }
    let (f, v) = (scale_to(shown, nether), map.view);
    w.go = Some((k, Some(View { x: v.x * f, z: v.z * f, scale: (v.scale / f).clamp(map::ZOOM.0, map::ZOOM.1) })));
}

/// Where the map (or the 3D view) looks, in the Nether (`nether`) or the Overworld: where «По координатам» starts.
pub(super) fn near(w: &Win, nether: bool) -> [i32; 3] {
    let Some(map) = w.map.as_ref() else { return [0, 64, 0] };
    let at = super::view3d::look_point(w).unwrap_or([map.view.x.floor() as i32, 64, map.view.z.floor() as i32]);
    let f = scale_to(portal::way(&map.dim.id).map(|into| !into), nether);
    let by = |v: i32| (v as f64 * f).floor() as i32;
    [by(at[0]), at[1], by(at[2])]
}

/// Puts what «Поставь …» puts at block `at` of the dimension shown (`Planner::put_on`), and reads the land's height there
/// in the background when asked. Whether it was put.
fn put_here(ctx: &egui::Context, w: &mut Win, nether: bool, at: [i32; 3], standing: Option<Opening>, gem: Option<[i32; 3]>, read: bool) -> bool {
    let Some(wanted) = w.portals.plan.as_mut().and_then(|pl| pl.put_on(nether, at, standing, gem, read)) else { return false };
    let [x, _, z] = at;
    match wanted {
        Some(Read::Plan(own)) => read_ground(ctx, w, own, x, z),
        Some(Read::Point(k, own)) => {
            if let Some(slot) = height(ctx, w, own, x, z)
                && let Some(road) = w.portals.plan.as_mut().and_then(|pl| pl.road.as_mut())
            {
                road.reading(k, own, x, z, slot);
            }
        }
        None => {}
    }
    ctx.request_repaint();
    true
}

/// A way chosen in the card to put `put` (a player, a portal from the list, coordinates): as a click there, in the
/// dimension it is put in (a place not put yet: the one shown; with the End shown, the Overworld, as the card says).
pub(super) fn put_chosen(ctx: &egui::Context, w: &mut Win, put: Put, c: Chosen) {
    let shown = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)).map(|into| !into);
    let Some(nether) = w.portals.plan.as_ref().filter(|pl| pl.put == Some(put)).map(|pl| pl.side_of(put).or(shown).unwrap_or(false)) else { return };
    match c {
        Chosen::At(at, read) => put_here(ctx, w, nether, at, None, None, read),
        Chosen::Pick(at) => put_here(ctx, w, nether, at, None, Some(at), false),
    };
}

/// The portal standing in block column (x, z) of the Nether (`nether`) or the Overworld, as read.
fn standing_at(p: &Portals, nether: bool, x: i32, z: i32) -> Option<Opening> {
    p.known[side(nether)].portals().iter().find(|q| (q.at.lo[0]..=q.at.hi[0]).contains(&x) && (q.at.lo[2]..=q.at.hi[2]).contains(&z)).map(|q| q.at)
}

/// Where a click on the map would put it now (`Planner::aim`), for the plate's «Сюда» and the sign under the pointer:
/// the block under the pointer, or in the map's middle while the map has the keyboard (`keys`) and the pointer is not
/// over it. Nothing while nothing is put, or put in another dimension.
pub(super) fn aim(w: &mut Win, rect: Rect, hover: Option<Pos2>, keys: bool) {
    let aim = (|| {
        if !puts_here(w) {
            return None;
        }
        let map = w.map.as_ref()?;
        let nether = !portal::way(&map.dim.id)?;
        let (p, keys) = match hover {
            Some(h) => (h, false),
            None if keys => (rect.center(), true),
            None => return None,
        };
        let (bx, bz) = to_block(map.view, rect, p);
        let (x, z) = (bx.floor() as i32, bz.floor() as i32);
        let own = matches!(putting(w), Some(Put::Own | Put::PointOwn(_)));
        let portal = if own { None } else { standing_at(&w.portals, nether, x, z) };
        let gem = if own || portal.is_some() { None } else { gem_under(map, rect, p, fog(w, map)) };
        Some(Aim { at: [x, z], portal, gem, keys })
    })();
    if let Some(pl) = w.portals.plan.as_mut() {
        pl.aim = aim;
    }
}

/// How «Поставь …» puts `put`, in the plate's words (the card's and the line's under the map too): on the map (with the
/// keyboard: Enter in the middle), an own portal inside its square; in 3D round a point, or flying with the mouse caught
/// or not yet. And what Esc does: lets the mouse go first, keeps what was there (`again`), or puts nothing.
fn how_words(put: Put, solid: bool, flight: Option<bool>, keys: bool, again: bool) -> String {
    let how = match (solid, flight) {
        (true, Some(true)) => "aim",
        (true, Some(false)) => "catch",
        (true, None) => "block",
        (false, _) if keys => "keys",
        (false, _) if matches!(put, Put::Own | Put::PointOwn(_)) => "square",
        (false, _) => "map",
    };
    let esc = match (solid && flight == Some(true), again) {
        (true, _) => "mouse",
        (false, true) => "again",
        (false, false) => "off",
    };
    t!("world_portal-put-how", how = how, esc = esc)
}

/// How «Поставь …» puts `put` now, in the words of its plate and the card's row: on the map or in 3D, by the mouse or
/// the keyboard; while the dimension shown is not where it is put, where it is.
pub(super) fn how_now(w: &Win, put: Put) -> String {
    let pl = w.portals.plan.as_ref();
    // The dimension shown is not where it is put: where it is.
    if !puts_here(w) {
        let shown = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)).map(|into| !into);
        let there = pl.and_then(|pl| pl.side_of(put)).or(shown).unwrap_or(false);
        let what = match put {
            Put::Point(_) => "point",
            Put::Place => "place",
            Put::Own | Put::PointOwn(_) => "own",
        };
        return t!("world_portal-put-elsewhere", what = what, side = word(there));
    }
    let solid = super::view3d::ready(w);
    how_words(put, solid, super::view3d::flight(w).filter(|_| solid), pl.and_then(|pl| pl.aim).is_some_and(|a| a.keys), pl.is_some_and(|pl| pl.again(put)))
}

/// Where a click puts it now, in the plate's words: on the map the portal, the portal's chunk or the block under the
/// pointer (`Planner::aim`); in 3D the block pointed at, by its name once read.
fn here_words(w: &Win, solid: bool) -> Option<String> {
    if solid {
        let (name, [x, y, z]) = super::view3d::pointed_at(w)?;
        return Some(match name {
            Some(name) => t!("world_portal-put-here", at = "solid", name = name, x = x, y = y, z = z),
            None => t!("world_portal-put-here", at = "spot", x = x, y = y, z = z),
        });
    }
    let aim = w.portals.plan.as_ref()?.aim?;
    Some(match (aim.portal, aim.gem) {
        (Some(o), _) => t!("world_portal-put-here", at = "portal", x = o.lo[0], y = o.lo[1], z = o.lo[2]),
        (None, Some((cx, cz))) => t!("world_portal-put-here", at = "gem", x = cx * 16 + 8, z = cz * 16 + 8),
        (None, None) => t!("world_portal-put-here", at = "block", x = aim.at[0], z = aim.at[1]),
    })
}

/// «Поставь …» over the map or the 3D view while a click puts something: its sign, what is put and how, where a click
/// would put it now, «Отмена»; where it is not put in the dimension shown, a button there instead of «Сюда». At the top
/// in the middle between the plates there (under them where there is no room), in the place of the 3D view's card of
/// the block pointed at (`view3d::hud` keeps quiet meanwhile). Told to a screen reader as it changes.
/// Over the map, with the planner's card at `card` and the plates at the bottom from `bottom` on. Where it fits neither
/// in the row at the top nor under it clear of them (a low window, big text), it is not shown: the card says the same,
/// with its own «Отмена».
pub(super) fn put_plate(ui: &mut egui::Ui, w: &mut Win, area: Rect, card: Rect, bottom: f32) {
    if let Some(pl) = w.portals.plan.as_mut() {
        pl.here = None;
    }
    let Some(pl) = w.portals.plan.as_ref() else { return };
    let Some(put) = pl.put else { return };
    let shown = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)).map(|into| !into);
    let there = pl.side_of(put).or(shown).unwrap_or(false);
    let again = pl.again(put);
    let (what, n) = match put {
        Put::Point(k) => (if again { "point-again" } else { "point" }, k + 1),
        Put::PointOwn(k) => ("point-own", k + 1),
        Put::Place => (if again { "place-again" } else { "place" }, 0),
        Put::Own => ("own", 0),
    };
    let title = t!("world_portal-put", what = what, n = n, side = word(there));
    let elsewhere = !puts_here(w);
    let how = how_now(w, put);
    let here = if elsewhere { None } else { here_words(w, super::view3d::ready(w)) };
    let (left, right) = (area.left() + map::plate_size(ui, "find").x + 8.0, area.right() - map::plate_size(ui, "dims").x - 8.0);
    // Under both: the dimensions under the finding when they do not fit beside it (`map::top_right`).
    let (find, dims) = (map::plate_size(ui, "find"), map::plate_size(ui, "dims"));
    let both = if find.x + 8.0 + dims.x > area.width() { find.y + 6.0 + dims.y } else { find.y.max(dims.y) };
    let under = area.top() + both + 8.0;
    let place = |s: egui::Vec2| {
        let x = area.center().x - s.x / 2.0;
        if s.x <= right - left { pos2(x.clamp(left, right - s.x), area.top()) } else { pos2(x.max(area.left()), under) }
    };
    let size = map::plate_size(ui, "portal-put");
    let at = Rect::from_min_size(place(size), size);
    let hidden = size.x > right - left && (at.intersects(card) || at.bottom() > bottom);
    // Not shown: where a click puts it goes to the card (`Planner::here`); in 3D nothing else names that block.
    if let Some(pl) = w.portals.plan.as_mut() {
        pl.here = if hidden { here.clone() } else { None };
    }
    if hidden {
        return;
    }
    let color = if matches!(put, Put::Point(_) | Put::PointOwn(_)) { route_view::ROAD } else { COLOR };
    let (mut cancel, mut go) = (false, false);
    let ((), r) = map::plate(ui, "portal-put", place, |ui| {
        ui.set_max_width(460.0);
        ui.horizontal_top(|ui| {
            let (s, _) = ui.allocate_exact_size(vec2(30.0, 30.0), egui::Sense::hover());
            match put {
                Put::Point(k) | Put::PointOwn(k) => route_view::badge(ui.painter(), s.center(), k + 1, false),
                Put::Place | Put::Own => gem(ui.painter(), s.center(), 9.0, COLOR),
            }
            ui.vertical(|ui| {
                ui.add(egui::Label::new(RichText::new(&title).strong().size(16.0)).wrap());
                ui.add(egui::Label::new(&how).wrap());
                if let Some(h) = &here {
                    ui.add(egui::Label::new(RichText::new(h).weak()).wrap());
                }
                ui.horizontal_wrapped(|ui| {
                    if elsewhere && ui.button(t!("world_portal-show-there", side = word(there))).clicked() {
                        go = true;
                    }
                    if ui.button(t!("common-cancel")).clicked() {
                        cancel = true;
                    }
                });
                route_view::tell(ui, &format!("{title}. {how}"));
            });
        });
    });
    ui.painter().rect_stroke(r, 10.0, Stroke::new(2.0, color), StrokeKind::Inside);
    if cancel {
        stop_putting(w);
    }
    if go {
        go_side(ui.ctx(), w, there);
    }
}

/// The ways to put `put` without the map, under «Поставь …»: «У игрока» (a list when there are several), «Или выбери
/// портал» (`picks`, nearest first), «По координатам» (x and z, from `near` at first, and «Поставить»). What was chosen.
/// What is typed is the planner's (`typed`): Esc, «Отмена», «Поставь …» again and «Готово» let it go.
pub(super) fn shortcuts(ui: &mut egui::Ui, salt: &str, put: Put, typed: &mut Option<(Put, [i32; 2])>, players: &[(String, [i32; 3])], picks: &[(i32, i32, i64)], near: [i32; 3]) -> Option<Chosen> {
    let mut xz = typed.filter(|t| t.0 == put).map(|t| t.1);
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        match players {
            [] => {}
            [(_, at)] => {
                if ui.button(t!("world_portal-player")).tip(t!("world_portal-player.tip")).clicked() {
                    out = Some(Chosen::At(*at, false));
                }
            }
            many => {
                let list = egui::ComboBox::from_id_salt((salt, "players")).selected_text(t!("world_portal-player")).roomy(ui, |ui| {
                    for (name, at) in many {
                        if ui.selectable_label(false, name).clicked() {
                            out = Some(Chosen::At(*at, false));
                        }
                    }
                });
                crate::ui::name_for_reader(&list.response, || t!("world_portal-player"));
            }
        }
        if !picks.is_empty() {
            let list = egui::ComboBox::from_id_salt((salt, "picks")).selected_text(t!("world_portal-pick")).width(190.0).roomy(ui, |ui| {
                for &(x, z, n) in picks {
                    if ui.selectable_label(false, t!("world_portal-pick-row", x = x, z = z, n = n)).clicked() {
                        out = Some(Chosen::Pick([x, near[1], z]));
                    }
                }
            });
            crate::ui::name_for_reader(&list.response, || t!("world_portal-pick"));
        }
        if ui.button(t!("world_portal-by-coords")).clicked() {
            xz = if xz.is_some() { None } else { Some([near[0], near[2]]) };
        }
    });
    if let Some(xz) = xz.as_mut() {
        ui.horizontal(|ui| {
            for (k, letter) in [(0, "x"), (1, "z")] {
                let r = ui.add(egui::DragValue::new(&mut xz[k]).speed(0.25).range(-30_000_000..=30_000_000).prefix(format!("{letter} ")));
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, t!("world_portal-typed", k = letter)));
            }
            if ui.button(t!("world_portal-put-start")).clicked() {
                out = Some(Chosen::At([xz[0], near[1], xz[1]], true));
            }
        });
    }
    if out.is_some() {
        xz = None;
    }
    *typed = xz.map(|v| (put, v));
    out
}

/// The players last seen in the Nether (`nether`) or the Overworld, the latest first: by name (where it is not known, by
/// where they were), and where. For «У игрока».
pub(super) fn players(w: &Win, nether: bool) -> Vec<(String, [i32; 3])> {
    let id = if nether { NETHER } else { OVERWORLD };
    let mut seen: Vec<&crate::world::marks::Mark> = w.layer.marks.iter().filter(|m| m.kind == Kind::Player && m.dim == id).collect();
    seen.sort_by_key(|m| std::cmp::Reverse(m.when));
    seen.iter().map(|m| (if m.who.is_empty() { t!("world_portal-player-at", x = m.x, z = m.z) } else { m.who.clone() }, [m.x, m.y, m.z])).collect()
}

/// Whether this frame's click is the second (or a later) one of quick clicks on one spot: the first did what a click
/// does, and «Поставь …» may have gone on to the road's next place by then — this one must not put that too.
fn clicked_again(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary) || i.pointer.button_triple_clicked(egui::PointerButton::Primary))
}

/// A click on the map while the planner is open. While «Поставь …» is on it puts that there (on a portal or its diamond:
/// that portal; an own portal is built where clicked); else a click on a road point's sign puts that point again. True:
/// the planner's (no chunk's card opens while it is open). False: not the planner's (it is closed, or the End is shown).
/// A double click does what one click does.
pub(super) fn clicked(ctx: &egui::Context, w: &mut Win, rect: Rect, p: Pos2) -> bool {
    if w.tab != Tab::Map || !planning(w) {
        return false;
    }
    let Some(map) = w.map.as_ref() else { return false };
    let Some(into) = portal::way(&map.dim.id) else { return false };
    let nether = !into;
    if clicked_again(ctx) {
        return true;
    }
    let Some(put) = putting(w) else {
        if let Some(k) = sight(w).and_then(|s| route_view::badge_at(map.view, rect, &s, p)) {
            start(ctx, w, Put::Point(k));
        }
        return true;
    };
    let (bx, bz) = to_block(map.view, rect, p);
    let (x, z) = (bx.floor() as i32, bz.floor() as i32);
    let y = w.portals.plan.as_ref().map_or(64, |pl| pl.y_of(put));
    let own = matches!(put, Put::Own | Put::PointOwn(_));
    let standing = if own { None } else { standing_at(&w.portals, nether, x, z) };
    let gem = if own || standing.is_some() { None } else { gem_under(map, rect, p, fog(w, map)).map(|(cx, cz)| [cx * 16 + 8, y, cz * 16 + 8]) };
    put_here(ctx, w, nether, [x, y, z], standing, gem, true);
    true
}

/// A click (or Enter) on block `at` in 3D while «Поставь …» is on: it puts that on the block over it (where one stands),
/// or the portal the block is of (`gate`). False with nothing being put: the click does what it always does in 3D. A
/// double click puts once.
pub(super) fn clicked_3d(ctx: &egui::Context, w: &mut Win, at: [i32; 3], gate: bool) -> bool {
    let Some(put) = putting(w) else { return false };
    if clicked_again(ctx) {
        return true;
    }
    let Some(into) = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)) else { return false };
    let nether = !into;
    let own = matches!(put, Put::Own | Put::PointOwn(_));
    let standing = w.portals.known[side(nether)].at(at).map(|q| q.at).filter(|_| gate && !own);
    let pick = (gate && !own && standing.is_none()).then_some(at);
    put_here(ctx, w, nether, [at[0], at[1] + 1, at[2]], standing, pick, false);
    true
}

/// «Один портал» with no place yet: «Место портала», how «Поставь …» puts it and the ways to put it without the map; after
/// Esc, «Поставить». What is chosen there is put at once.
pub(super) fn empty_place(ui: &mut egui::Ui, w: &mut Win, shown: Option<bool>) {
    let putting_it = putting(w) == Some(Put::Place);
    // Where it is put: a road's place in the Overworld, else where the map is.
    let nether = w.portals.plan.as_ref().and_then(|pl| pl.side_of(Put::Place)).or(shown).unwrap_or(false);
    let near = near(w, nether);
    let picks = w.map.as_ref().filter(|_| shown == Some(nether)).map_or_else(Vec::new, |m| picks(w, m, near));
    let fill = if putting_it { COLOR.gamma_multiply(0.14) } else { Color32::TRANSPARENT };
    let edge = Stroke::new(1.0, if putting_it { COLOR } else { Color32::TRANSPARENT });
    let (how, players) = (how_now(w, Put::Place), players(w, nether));
    let here = w.portals.plan.as_ref().and_then(|pl| pl.here.clone());
    let (mut again, mut chosen) = (false, None);
    let Some(pl) = w.portals.plan.as_mut() else { return };
    egui::Frame::new().fill(fill).stroke(edge).corner_radius(7.0).inner_margin(egui::Margin::symmetric(6, 4)).outer_margin(egui::Margin::symmetric(0, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
            gem(ui.painter(), r.center(), 7.0, COLOR);
            ui.label(RichText::new(t!("world_portal-place-word")).strong());
            ui.label(RichText::new(format!("· {}", t!("world_portal-route-state", state = if putting_it { "put" } else { "none" }, n = 0))).weak());
        });
        if putting_it {
            ui.add(egui::Label::new(&how).wrap());
            here_line(ui, here.as_deref());
            chosen = shortcuts(ui, "place", Put::Place, &mut pl.typed, &players, &picks, near);
        } else if ui.button(t!("world_portal-put-start")).clicked() {
            again = true;
        }
    });
    if let Some(c) = chosen {
        put_chosen(ui.ctx(), w, Put::Place, c);
    } else if again {
        start(ui.ctx(), w, Put::Place);
    }
}

/// What «Поставь …» asks, framed in a portal's colour under what it puts («Один портал»'s place or own portal).
pub(super) fn put_note(ui: &mut egui::Ui, how: &str, here: Option<&str>) {
    egui::Frame::new().fill(COLOR.gamma_multiply(0.14)).stroke(Stroke::new(1.0, COLOR)).corner_radius(7.0).inner_margin(egui::Margin::symmetric(6, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(how).wrap());
        here_line(ui, here);
    });
}

/// Where a click puts it, under how, in the card: when «Поставь …» has no plate of its own (`put_plate`), as its plate says it.
pub(super) fn here_line(ui: &mut egui::Ui, here: Option<&str>) {
    if let Some(h) = here {
        ui.add(egui::Label::new(RichText::new(h).weak()).wrap());
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::world::marks::END;
    use crate::world::portal::{Axis, Plan};
    use crate::world::portal_view::{close, plan_toggle};
    use std::path::PathBuf;

    /// A world's window as the planner's tests want it, opened as the app opens one: an empty world with dimensions
    /// `dims`, dimension `shown` on the map, which looks at x 0, z 0 with a block a point. The game folder, to remove.
    pub(in crate::world) fn window(name: &str, dims: &[&str], shown: usize) -> (crate::App, PathBuf) {
        let root = crate::testkit::game_folder(name);
        let world = root.join("saves").join("w");
        std::fs::create_dir_all(world.join("region")).unwrap();
        let mut app = crate::App::before_check(&egui::Context::default(), root.clone());
        app.open_world(&world);
        let folder = |id: &str| match id {
            NETHER => world.join("DIM-1"),
            END => world.join("DIM1"),
            _ => world.clone(),
        };
        let list = dims.iter().map(|id| crate::world::draw::Dim { id: id.to_string(), dir: folder(id), regions: Vec::new(), bytes: 0 }).collect();
        app.world.win.as_mut().unwrap().dims = Some(list);
        app.world_show_dim(shown, Some(View { x: 0.0, z: 0.0, scale: 1.0 }));
        (app, root)
    }

    /// The map and the 3D view as they take clicks: the map's (or the view's) whole response, a click at `at` at `time`
    /// (none: a frame without one), and what is done with it.
    fn frame(ctx: &egui::Context, at: Option<Pos2>, time: f64, then: &mut dyn FnMut(&egui::Context, Rect, Pos2)) {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let press = |at, pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        let events = at.map_or_else(Vec::new, |p| vec![egui::Event::PointerMoved(p), press(p, true), press(p, false)]);
        let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
        ctx.run_ui(input, |ui| {
            let resp = ui.interact(screen, egui::Id::unique("test-map"), egui::Sense::click_and_drag());
            if resp.clicked()
                && let Some(p) = at
            {
                then(ui.ctx(), screen, p);
            }
        })
        .textures_delta
        .clear();
    }

    /// A double click on the map with «Поставь место 1» of a new road puts place 1 only: the second click (egui's
    /// `clicked` too) is not taken for place 2, which comes next by itself. The same in 3D; a click after that puts it.
    #[test]
    fn a_double_click_puts_one_place() {
        fn ends(w: &Win) -> Option<[Option<[i32; 2]>; 2]> {
            w.portals.plan.as_ref().and_then(|pl| pl.road.as_ref()).map(|r| r.ends.clone().map(|e| e.map(|p| [p.place.lo[0], p.place.lo[2]])))
        }
        let (mut app, root) = window("put-double", &[OVERWORLD, NETHER], 0);
        let w: &mut Win = app.world.win.as_mut().unwrap();
        let ctx = egui::Context::default();
        plan_toggle(&ctx, w);
        let next = w.portals.plan.as_mut().and_then(Planner::open_road);
        start(&ctx, w, Put::Point(next.unwrap()));
        // The map's middle (400, 300) is x 0, z 0.
        for (at, time) in [(None, 0.5), (Some(pos2(450.0, 320.0)), 1.0), (Some(pos2(450.0, 320.0)), 1.1)] {
            frame(&ctx, at, time, &mut |ctx, rect, p| {
                clicked(ctx, w, rect, p);
            });
        }
        assert_eq!(ends(w), Some([Some([50, 20]), None]), "place 2 is not put by the second click");
        assert_eq!(putting(w), Some(Put::Point(1)), "it is still to be put");
        frame(&ctx, Some(pos2(600.0, 320.0)), 2.0, &mut |ctx, rect, p| {
            clicked(ctx, w, rect, p);
        });
        assert_eq!(ends(w), Some([Some([50, 20]), Some([200, 20])]));
        // In 3D: a click puts place 1 on the block, the second click of a double click nothing.
        if let Some(r) = w.portals.plan.as_mut().and_then(|pl| pl.road.as_mut()) {
            r.ends = [None, None];
        }
        start(&ctx, w, Put::Point(0));
        for time in [3.0, 3.1] {
            frame(&ctx, Some(pos2(100.0, 100.0)), time, &mut |ctx, _, _| {
                assert!(clicked_3d(ctx, w, [7, 63, 9], false), "a click while putting is the planner's");
            });
        }
        assert_eq!((ends(w), putting(w)), (Some([Some([7, 9]), None]), Some(Put::Point(1))));
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «По координатам» half typed goes with Esc or «Отмена», with «Поставить» again, with «Готово»: the fields are
    /// closed the next time. It is kept for what was put when typed: not shown under another.
    #[test]
    fn half_typed_coordinates_go() {
        fn typed(w: &Win) -> Option<(Put, [i32; 2])> {
            w.portals.plan.as_ref().and_then(|pl| pl.typed)
        }
        fn set(w: &mut Win, put: Put) {
            if let Some(pl) = w.portals.plan.as_mut() {
                pl.typed = Some((put, [5, 6]));
            }
        }
        crate::i18n::set("ru");
        let (mut app, root) = window("put-typed", &[OVERWORLD, NETHER], 0);
        let w: &mut Win = app.world.win.as_mut().unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        // The fields under the place's card, as drawn.
        let fields = |w: &mut Win| {
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 600.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| empty_place(ui, w, Some(false)));
            out.textures_delta.clear();
            let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
            tree.nodes.iter().filter(|(_, n)| n.role() == egui::accesskit::Role::SpinButton).count()
        };
        plan_toggle(&ctx, w);
        set(w, Put::Place);
        assert_eq!(fields(w), 2, "x and z, as typed");
        assert!(stop_putting(w), "Esc");
        assert_eq!(typed(w), None);
        start(&ctx, w, Put::Place);
        assert_eq!(fields(w), 0, "«Поставить» again: closed");
        set(w, Put::Place);
        start(&ctx, w, Put::Place);
        assert_eq!(typed(w), None, "«Поставить» while putting");
        // Typed for place 1 of the road: not under the place of «Один портал».
        set(w, Put::Point(0));
        assert_eq!(fields(w), 0);
        set(w, Put::Place);
        assert!(close(w), "«Готово»");
        plan_toggle(&ctx, w);
        assert_eq!((typed(w), fields(w)), (None, 0));
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The planner left open while the End is shown: «Показать в обычном мире» there keeps the numbers (the End's land is
    /// the Overworld's size), the Nether ÷ 8; «У игрока» and «По координатам» for a place not put yet put it in the
    /// Overworld, as the card says.
    #[test]
    fn from_the_end() {
        assert_eq!([scale_to(None, false), scale_to(None, true), scale_to(Some(false), true), scale_to(Some(true), false), scale_to(Some(true), true)], [1.0, 0.125, 0.125, 8.0, 1.0]);
        let (mut app, root) = window("put-end", &[OVERWORLD, NETHER, END], 0);
        let ctx = egui::Context::default();
        plan_toggle(&ctx, app.world.win.as_mut().unwrap());
        app.world_show_dim(2, Some(View { x: 100.0, z: -40.0, scale: 1.0 }));
        let w: &mut Win = app.world.win.as_mut().unwrap();
        assert!(w.portals.plan.as_ref().is_some_and(|pl| pl.empty && pl.put == Some(Put::Place)));
        go_side(&ctx, w, false);
        assert!(w.go == Some((0, Some(View { x: 100.0, z: -40.0, scale: 1.0 }))), "the Overworld at the same numbers");
        go_side(&ctx, w, true);
        assert!(w.go == Some((1, Some(View { x: 12.5, z: -5.0, scale: 8.0 }))));
        assert_eq!((near(w, false), near(w, true)), ([100, 64, -40], [12, 64, -5]));
        put_chosen(&ctx, w, Put::Place, Chosen::At([30, 70, 40], false));
        let pl = w.portals.plan.as_ref().unwrap();
        assert!(!pl.empty && !pl.plan.nether && pl.put.is_none(), "put in the Overworld");
        assert_eq!(pl.plan.place.lo, [30, 70, 40]);
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Поставь …» on the road: point 1, then point 2 by itself, then nothing; the Nether takes no point, only a point's
    /// own portal; with nothing being put a click puts nothing; Esc keeps what was there.
    #[test]
    fn putting_the_points() {
        let mut pl = Planner::default();
        (pl.empty, pl.put, pl.road) = (true, Some(Put::Point(0)), Some(Road::new(None)));
        let ends = |pl: &Planner| pl.road.as_ref().map(|r| r.ends.clone().map(|e| e.map(|p| p.place.lo)));
        assert_eq!(pl.put_on(true, [5, 64, 5], None, None, true), None, "not in the Nether");
        assert_eq!(pl.put_on(false, [5, 64, 5], None, None, true), Some(Some(Read::Point(0, false))));
        assert_eq!(pl.put, Some(Put::Point(1)), "point 2 next");
        let b = Opening::small([800, 70, 800], Axis::X);
        assert_eq!(pl.put_on(false, [800, 70, 800], Some(b), None, true), Some(None), "a portal standing: no height to read");
        assert_eq!((pl.put, ends(&pl)), (None, Some([Some([5, 64, 5]), Some([800, 70, 800])])));
        assert_eq!(pl.put_on(false, [9, 64, 9], None, None, true), None, "nothing being put");
        // Point 1 put again, and Esc: it stays where it was.
        pl.put = Some(Put::Point(0));
        assert!(pl.again(Put::Point(0)) && pl.stop() && pl.put.is_none() && !pl.stop());
        assert_eq!(ends(&pl), Some([Some([5, 64, 5]), Some([800, 70, 800])]));
        // Its own portal: in the Nether only, built where clicked.
        pl.put = Some(Put::PointOwn(0));
        assert_eq!(pl.put_on(false, [1, 64, 1], None, None, false), None);
        assert_eq!(pl.put_on(true, [1, 64, 1], None, None, false), Some(None));
        assert_eq!((pl.put, pl.road.as_ref().and_then(|r| r.ends[0].as_ref()?.own)), (None, Some(Opening::small([1, 64, 1], Axis::X))));
        // The road without point 2: putting point 1 again goes on to point 2, by a portal's diamond too (its portal is
        // read only then).
        if let Some(r) = pl.road.as_mut() {
            r.ends = [None, None];
        }
        pl.put = Some(Put::Point(0));
        pl.put_on(false, [6, 64, 6], None, Some([8, 64, 8]), true);
        assert_eq!(pl.put, Some(Put::Point(1)), "point 2 next, though point 1 waits for its portal");
    }

    /// «Один портал» from the planner's square: no place till one is put, in the dimension shown; then no more «Поставь …».
    /// Its own portal goes to the other side only.
    #[test]
    fn the_place_is_put_by_the_player() {
        let mut pl = Planner::default();
        (pl.empty, pl.put) = (true, Some(Put::Place));
        assert_eq!((pl.side_of(Put::Place), pl.again(Put::Place)), (None, false));
        assert_eq!(pl.put_on(true, [10, 70, 20], None, None, true), Some(Some(Read::Plan(false))));
        assert!(!pl.empty && pl.plan.nether && pl.put.is_none());
        assert_eq!(pl.plan.place.lo, [10, 70, 20]);
        pl.put = Some(Put::Own);
        assert_eq!(pl.put_on(true, [1, 70, 2], None, None, true), None, "its own is on the other side");
        assert_eq!(pl.put_on(false, [80, 70, 160], None, None, true), Some(Some(Read::Plan(true))));
        assert_eq!(pl.plan.own.map(|o| o.lo), Some([80, 70, 160]));
        // A diamond clicked: the portal of its chunk, once read.
        pl.put = Some(Put::Place);
        assert_eq!(pl.put_on(true, [40, 70, 40], None, Some([40, 70, 40]), true), Some(None));
        assert_eq!(pl.pick, Some((true, [40, 70, 40])));
    }

    /// A place of the road opened in «Один портал» before it is put: it goes to the Overworld only (in the Nether its plate
    /// says where), and back on the road it is an Overworld place. A place put in the Nether, starting a road, becomes the
    /// Overworld block its way leads to.
    #[test]
    fn a_road_place_is_put_in_the_overworld() {
        let mut pl = Planner::default();
        pl.empty = true;
        assert_eq!(pl.open_road(), Some(0), "no place yet: place 1 first");
        // «Один портал» for place 1, not put yet, as `open_place` opens it; then «Поставить».
        if let Some(r) = pl.road.as_mut() {
            r.open = Some(0);
        }
        pl.put = Some(Put::Place);
        assert_eq!(pl.side_of(Put::Place), Some(false));
        assert_eq!(pl.put_on(true, [10, 70, 20], None, None, true), None, "not in the Nether");
        assert_eq!(pl.put_on(false, [80, 70, 160], None, None, true), Some(Some(Read::Plan(false))));
        assert_eq!(pl.open_road(), None, "the road kept");
        let first = |pl: &Planner| pl.road.as_ref().and_then(|r| r.ends[0].as_ref()).map(|p| (p.nether, p.place.lo));
        assert_eq!(first(&pl), Some((false, [80, 70, 160])));
        let mut pl = Planner::default();
        pl.plan = Plan { nether: true, place: Opening::small([10, 70, 20], Axis::X), ..Default::default() };
        assert_eq!(pl.open_road(), Some(1), "place 2 next");
        assert_eq!(first(&pl), Some((false, [80, 70, 160])));
    }
}
