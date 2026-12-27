//! The window's part of the Nether portals (`portal.rs` works them out by the game's rules): the layer's row, the
//! portals on the map, the portals' part of a chunk's card (where each leads, «Показать»), and «Где строить портал» —
//! its card, the same in 2D and 3D, and what it shows over the land (`Sight`: drawn here on the map, by
//! `view3d/plan_view.rs` in 3D); what a click puts there, and how, is `put_view.rs`' («Поставь …»). What they need of
//! the world is read in the background (`Reader`), and read again once the game has saved the regions read.

use super::layers::{SIGN_GAP, SIGN_ROOM, Sign, gem, map_label, sign_row, switch};
use super::map::{self, to_block, to_screen};
use super::portal::{self, Area, Axis, Border, Change, Fix, Floor, Known, Leads, Opening, Plan, REACH, Take, Targets, Verdict, Wants, side};
use super::put_view::{self, Aim, Chosen, Put};
use super::route_view::{self, Road};
use super::{Map, Tab, View, Win, fair};
use crate::ui::{Roomy, Tip};
use crate::world::chunk;
use crate::world::cut::{self, Pos};
use crate::world::marks::{Kind, NETHER, OVERWORLD};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, StrokeKind, pos2, vec2};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// What a thread puts its result in.
type Slot<T> = Arc<Mutex<Option<T>>>;

/// Portals on the map, in the layers' panel and in a card: a portal's purple, light enough to stand out 3 : 1 on
/// dark land (deep ocean, the Nether's rock); on light land the dark edge of `gem` does (`stands_out`).
pub(super) const COLOR: Color32 = Color32::from_rgb(190, 115, 255);

/// How close «Показать» shows a place (screen points a block), in the Overworld and in the Nether: the square the game
/// looks in some 260 points wide in the Overworld and 130 in the Nether, with land around it.
const SHOW_SCALE: [f64; 2] = [1.0, 4.0];

/// The planner's card: how wide.
const WIDE: f32 = 360.0;

/// How often the files read are looked at while something shows what was read of them: the game closed, open (as
/// `live.rs` looks).
const LOOK: [f64; 2] = [12.0, 4.0];
/// After a file could not be read (the game was writing it), how long before it is tried again.
const RETRY: f64 = 2.0;

/// The portals' state while the window is open.
#[derive(Default)]
pub(super) struct Portals {
    hidden: bool,         // the layer is switched off (it starts on)
    shown: Option<Shown>, // the pair «Показать» opened, on its dimension's map
    counted: Option<((PathBuf, usize, usize, u32), usize)>, // a dimension's portals: of what (its folder, regions, chunks, fog), how many
    pub(super) known: [Known; 2], // what is read of the Overworld's and the Nether's portals
    version: u64,         // grows as `known` changes: what was worked out of an older one is worked out again
    reader: Reader,
    pub(super) plan: Option<Planner>, // «Где строить портал», while it is open
}

/// The pair «Показать» opened: where a portal leads (in dimension `dim`), how far the game looks there, the portals it
/// takes.
struct Shown {
    dim: &'static str,
    to: Targets,
    reach: i32,
    taken: Vec<Opening>,
}

/// Reads portals in the background, one read at a time: what is wanted, and whether the files read changed since.
#[derive(Default)]
struct Reader {
    slot: Arc<Mutex<Option<Done>>>,
    busy: bool,
    failed: bool, // the last read could not read every chunk wanted (its file busy)
    retry: f64,   // a read waits till then after one failed
    look: f64,    // when the files read are looked at next
}

/// What a read brought, for the Overworld and the Nether: the chunks read, the border, the regions changed since read.
#[derive(Default)]
struct Done {
    got: [portal::Got; 2],
    border: [Option<Border>; 2],
    changed: [Vec<Pos>; 2],
}

/// «Где строить портал» while it is open.
#[derive(Default)]
pub(super) struct Planner {
    pub(super) plan: Plan,
    pub(super) axis: Axis, // the axis «Построю свой здесь» builds along
    // The verdict last worked out: of which plan, with which other place of the road, and `Portals::version`.
    judged: Option<(Plan, Option<Plan>, u64, Verdict)>,
    wants: Wants,                         // what that verdict still needs read: it is not told till nothing is
    floor: Option<(Opening, Slot<Option<Floor>>)>, // the floor by the own portal, read in the background
    pub(super) ground: Option<Ground>,    // a place a click set, its height being read
    pub(super) pick: Option<(bool, [i32; 3])>, // a portal chosen by a block of it (or its chunk's middle), till it is read
    said: String,                         // what a screen reader was told last
    copied: Option<(f64, [i32; 3])>,      // when coordinates were copied, and which
    pub(super) road: Option<Road>,        // «Дорога через Незер», kept while the planner is open
    pub(super) empty: bool,               // no place yet: «Поставь место портала» puts it
    pub(super) put: Option<Put>,          // «Поставь …»: what a click puts now; None: a click puts nothing
    pub(super) aim: Option<Aim>,          // where a click on the map would put it now
    pub(super) told: String,              // said to a screen reader when «Поставь …» ended with Esc
    pub(super) here: Option<String>,      // where a click puts it, when «Поставь …» has no plate of its own: the card says it
    pub(super) typed: Option<(Put, [i32; 2])>, // «По координатам» open: for what, the x and z typed so far
    kept: Option<Opening>,                // the place what to break and the own portal were last kept for
}

/// The height of a place a click set, being read: of the own portal or the place, at block (x, z).
pub(super) struct Ground {
    own: bool,
    x: i32,
    z: i32,
    slot: Arc<Mutex<Option<Option<i32>>>>,
}

/// The word texts choose by for the Nether (true) or the Overworld.
pub(super) fn word(nether: bool) -> &'static str {
    if nether { "nether" } else { "overworld" }
}

/// The word texts choose by: where a portal of dimension `id` leads.
fn leads_to(id: &str) -> &'static str {
    match portal::way(id) {
        Some(true) => "nether",
        Some(false) => "overworld",
        None => "other",
    }
}

/// The folders of the Overworld and the Nether; the Nether's is not there while nobody has been in it (nothing to read).
fn dirs(w: &Win) -> Option<[PathBuf; 2]> {
    let dims = w.dims.as_ref()?;
    let of = |id: &str| dims.iter().find(|d| d.id == id).map(|d| d.dir.clone());
    Some([of(OVERWORLD)?, of(NETHER).unwrap_or_else(|| w.dir.join("DIM-1"))])
}

/// The dimension of `nether` in the window's list: its place there; None while nobody has been in it.
pub(super) fn dim_of(w: &Win, nether: bool) -> Option<usize> {
    let id = if nether { NETHER } else { OVERWORLD };
    w.dims.as_ref()?.iter().position(|d| d.id == id)
}

/// The border of side `s` as read, or the whole world till it is.
fn border(p: &Portals, s: usize) -> Border {
    p.known[s].border.unwrap_or(Border::WHOLE)
}

/// How far apart two blocks are, in whole blocks (x, y and z).
fn blocks_apart(a: [i32; 3], b: [i32; 3]) -> i64 {
    ((0..3).map(|k| (a[k] as f64 - b[k] as f64).powi(2)).sum::<f64>().sqrt()).round() as i64
}

/// The middle of the blocks a portal leads to (x, z, on the map's scale).
pub(super) fn middle_of(t: &Targets) -> [f64; 2] {
    [(t.lo[0] + t.hi[0] + 1) as f64 / 2.0, (t.lo[1] + t.hi[1] + 1) as f64 / 2.0]
}

/// The block in the middle of the blocks a portal leads to.
pub(super) fn point_of(t: &Targets) -> [i32; 3] {
    let m = middle_of(t);
    [m[0].floor() as i32, t.y, m[1].floor() as i32]
}

/// Takes in what the reader brought, and sets it to read what `wants` asks, or to look whether the files read changed
/// (every few seconds while something shows them); a frame is asked for when it is time.
fn keep_up(ctx: &egui::Context, w: &mut Win, wants: &Wants) {
    let now = ctx.input(|i| i.time);
    let Some(dirs) = dirs(w) else { return };
    let every = LOOK[usize::from(w.live.open)];
    let gives_way = w.live.gives_way();
    let world = w.dir.clone();
    let p = &mut w.portals;
    if let Some(mut done) = p.reader.slot.lock().ok().and_then(|mut s| s.take()) {
        p.reader.busy = false;
        p.reader.failed = done.got.iter().any(|g| !g.failed.is_empty());
        if p.reader.failed {
            p.reader.retry = now + RETRY;
        }
        for s in 0..2 {
            p.known[s].forget(&done.changed[s]);
            p.known[s].add(std::mem::take(&mut done.got[s]));
            if let Some(b) = done.border[s] {
                p.known[s].border = Some(b);
            }
        }
        p.version += 1;
    }
    if p.reader.busy {
        return;
    }
    let stamped = p.known.iter().any(|k| !k.is_empty());
    let read = !wants.none() && now >= p.reader.retry;
    let look = stamped && now >= p.reader.look;
    if !read && !look {
        let mut next = f64::INFINITY;
        if !wants.none() {
            next = next.min(p.reader.retry);
        }
        if stamped {
            next = next.min(p.reader.look);
        }
        if next.is_finite() {
            ctx.request_repaint_after(Duration::from_secs_f64((next - now).max(0.05)));
        }
        return;
    }
    p.reader.look = now + every;
    p.reader.busy = true;
    let stamps = [p.known[0].stamps(), p.known[1].stamps()];
    let wants = if read { wants.clone() } else { Wants::default() };
    let (slot, ctx) = (p.reader.slot.clone(), ctx.clone());
    std::thread::spawn(move || {
        if gives_way {
            crate::os::give_way(true);
        }
        let mut done = Done::default();
        for s in 0..2 {
            done.changed[s] = portal::changed(&dirs[s], &stamps[s]);
            let list: Vec<Pos> = wants.chunks[s].iter().copied().collect();
            if !list.is_empty() {
                done.got[s] = portal::read(&dirs[s], &list);
            }
            if wants.border[s] {
                done.border[s] = Some(portal::border(&world, &dirs[s]));
            }
        }
        if let Ok(mut s) = slot.lock() {
            *s = Some(done);
        }
        ctx.request_repaint();
    });
}

/// The portal's sign, as on the map, in front of a switch or a button.
fn sign<'a>() -> egui::Atom<'a> {
    egui::Atom::paint(vec2(14.0, 14.0), |ui, args| gem(ui.painter(), args.rect.center(), 6.0, COLOR))
}

/// How many portals the dimension shown has: chunks side by side (corners too) hold one (a portal is at most 23
/// blocks wide). Counted again only when what was read changes, or fair play's fog.
fn count(w: &mut Win) -> usize {
    let Some(map) = w.map.as_ref() else { return 0 };
    let fog = fog(w, map);
    let key = (map.dim.dir.clone(), map.areas.len(), map.finds[chunk::PORTAL.trailing_zeros() as usize], fog.map_or(0, |_| map.fair.made + 1));
    if let Some((k, n)) = &w.portals.counted
        && *k == key
    {
        return *n;
    }
    let n = groups(&portal_chunks(map, fog)).len();
    w.portals.counted = Some((key, n));
    n
}

/// Fair play's fog over the dimension shown, off the trim's tab: the portals in it are neither drawn nor counted nor
/// listed (the player could not have seen them). None: all are shown — the trim's tab shows them always, they are why
/// chunks stay.
pub(super) fn fog<'a>(w: &Win, map: &'a Map) -> Option<&'a fair::Near> {
    (w.fair.on && w.tab != Tab::Trim).then(|| map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN))
}

/// The chunks of the dimension shown that have a portal, as the map has read them; none under `fog`.
fn portal_chunks(map: &Map, fog: Option<&fair::Near>) -> HashSet<Pos> {
    map.areas
        .iter()
        .flat_map(|(&(rx, rz), a)| (0..1024).filter(|&i| a.finds[i] & chunk::PORTAL != 0).map(move |i| (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32)))
        .filter(|&c| fog.is_none_or(|f| !f.fogged(c)))
        .collect()
}

/// The groups of chunks touching each other among `chunks` (corners too): a chunk of each.
fn groups(chunks: &HashSet<Pos>) -> Vec<Pos> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut order: Vec<Pos> = chunks.iter().copied().collect();
    order.sort();
    for c in order {
        if !seen.insert(c) {
            continue;
        }
        out.push(c);
        let mut next = vec![c];
        while let Some((x, z)) = next.pop() {
            for p in (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (x + dx, z + dz))) {
                if chunks.contains(&p) && seen.insert(p) {
                    next.push(p);
                }
            }
        }
    }
    out
}

/// The portals' row in the layers' panel (`layers::panel`), as the other switches: its sign and how many.
/// Portals show at any zoom: no word about coming closer.
pub(super) fn layer_row(ui: &mut egui::Ui, w: &mut Win) {
    let n = count(w);
    let mut on = w.layers.portals;
    switch(ui, &mut on, Sign::Finds(chunk::PORTAL), &t!("world_portal-layer"), Some(n), None).tip(t!("world_portal-layer.tip"));
    // Remembered with the other switches (`layers::panel`); drawn over the picture every frame: nothing to make again.
    w.layers.portals = on;
    from_layers(w);
}

/// The portals shown or not as the layers have it: once the window opens, and as the switch goes.
pub(super) fn from_layers(w: &mut Win) {
    w.portals.hidden = !w.layers.portals;
}

/// What «Показать» or the planner shows over the land of the dimension shown, in 2D and in 3D.
#[derive(Default)]
pub(super) struct Sight {
    pub(super) squares: Vec<Square>,
    pub(super) portals: Vec<Opening>,          // those standing in the squares
    pub(super) taken: Vec<(Opening, bool)>,    // the portals the game takes there; whether that is the way of a pair
    pub(super) arrows: Vec<([f64; 2], [f64; 2], bool)>, // from the blocks a portal leads to, to the portal taken there
    pub(super) places: Vec<(Opening, bool)>,   // the planner's place (the road's two), and whether it stands
    pub(super) owns: Vec<Opening>,             // the portals it will build here
    pub(super) gone: Vec<Opening>,             // the portals it will break here
    pub(super) from: bool,                     // the portals leading here are in the Nether
    pub(super) badges: Vec<(usize, Opening, bool)>, // the road's places here (0, 1), by their portals; whether chosen
    pub(super) road: Option<Line>,             // the road («Дорога через Незер») here
    pub(super) overlap: Option<Area>,          // where the road's squares meet (in the Nether)
    pub(super) put: Option<Put>,               // what «Поставь …» puts now (none: a click on a point's sign puts it again)
    unread: HashSet<Pos>,                      // chunks by the squares not read yet (the planner let go of them)
}

impl Sight {
    /// Whether a chunk's portals are drawn where they stand (it is in a square and read) rather than as the map's
    /// diamond: one not read keeps its diamond, or its portals would be drawn nowhere.
    fn stands(&self, (cx, cz): Pos) -> bool {
        !self.unread.contains(&(cx, cz))
            && self.squares.iter().any(|q| {
                let (lo, hi) = q.to.square(q.reach).chunks();
                (lo.0..=hi.0).contains(&cx) && (lo.1..=hi.1).contains(&cz)
            })
    }
}

/// The road between the places of «Дорога через Незер» in the dimension shown: from, to (x, z), their heights, whether
/// it is only to compare (the Overworld's, dashed), its words.
pub(super) struct Line {
    pub(super) from: [f64; 2],
    pub(super) to: [f64; 2],
    pub(super) heights: [f64; 2],
    pub(super) compare: bool,
    pub(super) words: String,
}

/// Where a portal leads (the blocks) and the square the game looks in around them; whether there is no portal in it.
pub(super) struct Square {
    pub(super) to: Targets,
    pub(super) reach: i32,
    pub(super) none: bool,
}

/// What the planner (or else «Показать») shows in the dimension the map shows; None: nothing (another dimension, the
/// End, nothing worked out yet).
pub(super) fn sight(w: &Win) -> Option<Sight> {
    let map = w.map.as_ref()?;
    let nether = !portal::way(&map.dim.id)?;
    let p = &w.portals;
    let mut s = Sight { from: !nether, ..Default::default() };
    match (&p.plan, &p.shown) {
        (Some(pl), _) if pl.road.as_ref().is_some_and(|r| r.shown()) => {
            let road = pl.road.as_ref()?;
            route_view::sight(&mut s, road, nether, [border(p, 0), border(p, 1)], pl.put);
        }
        (Some(pl), _) => plan_sight(&mut s, pl, nether)?,
        (None, Some(sh)) if sh.dim == map.dim.id => {
            s.squares.push(Square { to: sh.to, reach: sh.reach, none: sh.taken.is_empty() });
            s.taken = sh.taken.iter().map(|o| (*o, true)).collect();
        }
        _ => return None,
    }
    let mut not_now = HashSet::new();
    for q in &s.squares {
        s.portals.extend(p.known[side(nether)].within(q.to.square(q.reach), &mut not_now).iter().map(|q| q.at));
    }
    s.portals.sort();
    s.portals.dedup();
    s.unread = not_now;
    Some(s)
}

/// «Один портал»'s part of `sight` in the Nether (`nether`) or the Overworld: the place, the own portal, those to break;
/// the squares, the portals taken and the ways to them only once all the verdict needs is read (as the road's: one half
/// read shows squares and ways that are not so while the card says «Смотрю…»). None: no place yet.
fn plan_sight(s: &mut Sight, pl: &Planner, nether: bool) -> Option<()> {
    let (plan, _, _, v) = pl.judged.as_ref()?;
    let v = pl.wants.none().then_some(v);
    let reach = REACH[side(nether)];
    if nether == plan.nether {
        s.places.push((plan.place, plan.built));
        for (_, l) in v.iter().flat_map(|v| &v.back) {
            route_view::add(s, l, reach, &|o| *o == plan.place);
        }
    } else {
        if let Some(v) = v {
            let meets = v.meets(&plan.place);
            route_view::add(s, &v.there, reach, &|_| meets);
        }
        s.owns.extend(plan.own);
    }
    s.gone = plan.gone.iter().filter(|g| g.0 == nether).map(|g| g.1).collect();
    Some(())
}

/// The portals over the map, after the players and marks: a purple diamond on each chunk with one (on the trim's tab
/// always: they are why chunks stay); and what «Показать» or the planner shows in this dimension — the squares the game
/// looks in, the portals in them where they stand (even with the layer off), the way to the portal taken, the place and
/// the frames to build. `hovered`: what the pointer is over, in words.
pub(super) fn draw(painter: &egui::Painter, w: &Win, rect: Rect, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>) {
    let Some(map) = w.map.as_ref() else { return };
    let trimming = w.tab == Tab::Trim;
    let view = map.view;
    let sight = if trimming { None } else { sight(w) };
    let dark = Color32::from_black_alpha(190);
    let screen = |x: f64, z: f64| to_screen(view, rect, x, z);
    let mid = |o: &Opening| screen((o.lo[0] + o.hi[0] + 1) as f64 / 2.0, (o.lo[2] + o.hi[2] + 1) as f64 / 2.0);
    let portal = Sign::Finds(chunk::PORTAL);
    let mut words: Vec<(Pos2, String, bool)> = Vec::new(); // over (true) or under a place: drawn last, over all
    // The squares the game looks in (a ring when too small to see), and the blocks a portal leads to: white.
    for q in sight.iter().flat_map(|s| &s.squares) {
        let area = q.to.square(q.reach);
        let point = Rect::from_min_max(screen(q.to.lo[0] as f64, q.to.lo[1] as f64), screen(q.to.hi[0] as f64 + 1.0, q.to.hi[1] as f64 + 1.0));
        let mut r = Rect::from_min_max(screen(area.lo[0] as f64, area.lo[1] as f64), screen(area.hi[0] as f64 + 1.0, area.hi[1] as f64 + 1.0));
        if r.width() >= 24.0 {
            painter.rect_filled(r, 6.0, COLOR.gamma_multiply(0.14));
            painter.rect_stroke(r, 6.0, Stroke::new(4.0, dark), StrokeKind::Middle);
            painter.rect_stroke(r, 6.0, Stroke::new(2.0, COLOR), StrokeKind::Middle);
        } else {
            r = Rect::from_center_size(point.center(), vec2(24.0, 24.0));
            painter.circle_stroke(r.center(), 12.0, Stroke::new(4.0, dark));
            painter.circle_stroke(r.center(), 12.0, Stroke::new(2.0, COLOR));
        }
        if point.width() >= 7.0 {
            painter.rect(point, 1.0, Color32::WHITE.gamma_multiply(0.8), Stroke::new(1.5, dark), StrokeKind::Outside);
        } else {
            painter.circle(point.center(), 4.5, Color32::WHITE, Stroke::new(1.5, dark));
        }
        if hover.is_some_and(|h| r.expand(4.0).contains(h)) {
            *hovered = Some((portal, t!("world_portal-search", n = q.reach)));
        }
        // Inside a big square, under its edge: over it the words would hide under the map's top buttons. With the road,
        // its places' signs say whose square it is.
        let big = r.height() > 80.0;
        if sight.as_ref().is_some_and(|s| s.badges.is_empty()) {
            words.push((r.center_top() + vec2(0.0, if big { 4.0 } else { 0.0 }), t!("world_portal-here", from = word(sight.as_ref().is_some_and(|s| s.from))), !big));
        }
        if q.none {
            words.push((r.center_bottom(), t!("world_portal-none"), false));
        }
    }
    if let Some(s) = &sight {
        route_view::under(painter, view, rect, s, hover, hovered, &mut words);
    }
    // A chunk in a square: its portals are drawn where they stand, below.
    let in_square = |cx: i32, cz: i32| sight.as_ref().is_some_and(|s| s.stands((cx, cz)));
    // The portals: a diamond at the middle of each chunk with one, beside what else is there when the chunk is big
    // enough to tell them apart (`world/layers.rs` draws that at the middle).
    let what = t!("world_portal-to", to = leads_to(&map.dim.id));
    let fog = fog(w, map);
    if trimming || !w.portals.hidden {
        let (x0, z0) = to_block(view, rect, rect.min);
        let (x1, z1) = to_block(view, rect, rect.max);
        let (rx0, rx1, rz0, rz1) = ((x0 / 512.0).floor() as i32, (x1 / 512.0).floor() as i32, (z0 / 512.0).floor() as i32, (z1 / 512.0).floor() as i32);
        for (&(rx, rz), a) in map.areas.iter().filter(|((rx, rz), _)| (rx0..=rx1).contains(rx) && (rz0..=rz1).contains(rz)) {
            for i in (0..1024).filter(|&i| a.finds[i] & chunk::PORTAL != 0) {
                let (cx, cz) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
                if in_square(cx, cz) || fog.is_some_and(|f| f.fogged((cx, cz))) {
                    continue;
                }
                let p = gem_spot(map, rect, (cx, cz), a.finds[i]);
                if !rect.expand(8.0).contains(p) {
                    continue;
                }
                let over = hover.is_some_and(|h| h.distance(p) < 9.0);
                gem(painter, p, 6.0 * super::layers::pop_of(painter, (cx, cz, 9), over), COLOR);
                if over {
                    *hovered = Some((portal, what.clone()));
                }
            }
        }
    }
    let Some(s) = sight else {
        for (at, text, over) in words {
            label(painter, rect, at, &text, over);
        }
        put_view::preview(painter, w, rect);
        return;
    };
    let strong = if crate::ui::contrast() { 1.5 } else { 1.0 };
    // The portals in the squares, where they stand; but those to be broken and the frames to build.
    for o in s.portals.iter().filter(|o| !s.gone.contains(o) && !s.owns.contains(o) && s.places.iter().all(|&(p, built)| built || p != **o)) {
        let p = mid(o);
        if rect.expand(8.0).contains(p) {
            gem(painter, p, 6.0, COLOR);
            if hover.is_some_and(|h| h.distance(p) < 9.0) {
                *hovered = Some((portal, what.clone()));
            }
        }
    }
    // The way to the portal the game takes: green when it is the way of a pair, orange when not.
    for (a, b, good) in &s.arrows {
        arrow(painter, screen(a[0], a[1]), screen(b[0], b[1]), *good, strong);
    }
    // The portals it takes, ringed white over dark.
    for (o, _) in &s.taken {
        let at = mid(o);
        painter.circle_stroke(at, 13.0, Stroke::new(5.0 * strong, dark));
        painter.circle_stroke(at, 13.0, Stroke::new(2.5 * strong, Color32::WHITE));
        if hover.is_some_and(|h| h.distance(at) < 15.0) {
            *hovered = Some((portal, t!("world_portal-taken")));
        }
    }
    // Those to be broken: pale, crossed out, «Уберу» under them.
    for o in &s.gone {
        let p = mid(o);
        gem(painter, p, 6.0, COLOR.gamma_multiply(0.35));
        for d in [vec2(7.0, 7.0), vec2(7.0, -7.0)] {
            painter.line_segment([p - d, p + d], Stroke::new(4.0, dark));
            painter.line_segment([p - d, p + d], Stroke::new(2.0, Color32::WHITE));
        }
        words.push((p + vec2(0.0, 8.0), t!("world_portal-mine"), false));
    }
    // The place: ringed when it stands, else the frame to build; the own portal's frame.
    for &(o, built) in &s.places {
        let r = if built {
            let at = mid(&o);
            painter.circle_stroke(at, 16.0, Stroke::new(5.0, dark));
            painter.circle_stroke(at, 16.0, Stroke::new(2.5, Color32::WHITE));
            Rect::from_center_size(at, vec2(32.0, 32.0))
        } else {
            ghost(painter, view, rect, &o)
        };
        let text = if built { t!("world_portal-mine-place") } else { t!("world_portal-mine-new") };
        // A place of the road has its sign and word instead.
        if !s.badges.iter().any(|b| b.1 == o) {
            words.push((r.center_bottom() + vec2(0.0, 2.0), text.clone(), false));
        }
        if hover.is_some_and(|h| r.expand(4.0).contains(h)) {
            *hovered = Some((portal, text));
        }
    }
    for o in &s.owns {
        let r = ghost(painter, view, rect, o);
        words.push((r.center_bottom() + vec2(0.0, 2.0), t!("world_portal-mine-new"), false));
        if hover.is_some_and(|h| r.expand(4.0).contains(h)) {
            *hovered = Some((portal, t!("world_portal-mine-new")));
        }
    }
    route_view::draw(painter, view, rect, &s, hover, hovered, &mut words);
    for (at, text, over) in words {
        label(painter, rect, at, &text, over);
    }
    put_view::preview(painter, w, rect);
}

/// Where a chunk's diamond is drawn: at its middle, or beside what else is there when the chunk is big enough to tell
/// them apart (`finds`: what the chunk has).
pub(super) fn gem_spot(map: &Map, rect: Rect, (cx, cz): Pos, finds: u8) -> Pos2 {
    let middle = to_screen(map.view, rect, (cx * 16 + 8) as f64, (cz * 16 + 8) as f64);
    if finds & !(chunk::PORTAL | chunk::OPENED) != 0 && map.view.scale >= 0.5 { middle + vec2(5.0, -5.0) } else { middle }
}

/// The chunk whose portal's diamond is under screen point `p`; none under `fog` (no diamond is drawn there).
pub(super) fn gem_under(map: &Map, rect: Rect, p: Pos2, fog: Option<&fair::Near>) -> Option<Pos> {
    let (bx, bz) = to_block(map.view, rect, p);
    let (cx, cz) = ((bx.floor() as i32) >> 4, (bz.floor() as i32) >> 4);
    (-1..=1)
        .flat_map(|dx| (-1..=1).map(move |dz| (cx + dx, cz + dz)))
        .filter(|&c| fog.is_none_or(|f| !f.fogged(c)))
        .filter_map(|c| {
            let (key, i) = cut::split(c);
            let finds = map.areas.get(&key).map(|a| a.finds[i]).filter(|f| f & chunk::PORTAL != 0)?;
            let d = gem_spot(map, rect, c, finds).distance(p);
            (d < 9.0).then_some((d, c))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, c)| c)
}

/// An arrow from `a` to `b`, stopping short of the ring there: green or orange, over dark.
fn arrow(painter: &egui::Painter, a: Pos2, b: Pos2, good: bool, strong: f32) {
    let color = if good { *crate::ui::GREEN } else { *crate::ui::ORANGE };
    let d = b - a;
    let len = d.length();
    if len < 24.0 {
        return;
    }
    let u = d / len;
    let n = vec2(-u.y, u.x);
    let (a, tip) = (a + u * 6.0, b - u * 14.0);
    let dark = Color32::from_black_alpha(190);
    painter.line_segment([a, tip - u * 6.0], Stroke::new(5.0 * strong, dark));
    painter.line_segment([a, tip - u * 6.0], Stroke::new(2.5 * strong, color));
    painter.add(egui::Shape::convex_polygon(vec![tip, tip - u * 10.0 + n * 6.0, tip - u * 10.0 - n * 6.0], color, Stroke::new(1.5, dark)));
}

/// A portal's frame to build (4 wide along its axis, a block thick), dashed, at least big enough to see; its place on
/// the screen.
fn ghost(painter: &egui::Painter, view: View, rect: Rect, o: &Opening) -> Rect {
    let along = usize::from(o.axis == Axis::Z);
    let (mut lo, mut hi) = ([o.lo[0] as f64, o.lo[2] as f64], [o.hi[0] as f64 + 1.0, o.hi[2] as f64 + 1.0]);
    lo[along] -= 1.0;
    hi[along] += 1.0;
    let r = Rect::from_min_max(to_screen(view, rect, lo[0], lo[1]), to_screen(view, rect, hi[0], hi[1]));
    let r = Rect::from_center_size(r.center(), r.size().max(vec2(14.0, 14.0)));
    painter.rect_filled(r, 2.0, COLOR.gamma_multiply(0.35));
    let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    painter.add(egui::Shape::line(corners.to_vec(), Stroke::new(4.0, Color32::from_black_alpha(190))));
    painter.extend(egui::Shape::dashed_line(&corners, Stroke::new(2.0, Color32::WHITE), 5.0, 4.0));
    r
}

/// Words on the map (`layers::map_label`), centred over `at` (`over`) or under it, kept inside the map.
fn label(painter: &egui::Painter, rect: Rect, at: Pos2, text: &str, over: bool) {
    map_label(painter, text.to_string(), f32::INFINITY, |size| {
        let top = if over { at.y - 6.0 - size.y } else { at.y + 6.0 };
        let x = (at.x - size.x / 2.0).clamp(rect.left() + 4.0, (rect.right() - 4.0 - size.x).max(rect.left() + 4.0));
        let y = top.clamp(rect.top() + 4.0, (rect.bottom() - 4.0 - size.y).max(rect.top() + 4.0));
        Some(pos2(x, y))
    });
}

/// The words of what the game does at the end of a way, for the texts' `$what` (place, own, portal, either, new), and
/// where (`$x`, `$y`, `$z`: a portal's lowest block on its west or north side; where a new one is built).
fn what(take: &Take, plan: Option<&Plan>, to: &Targets) -> (&'static str, [i32; 3]) {
    match take {
        Take::Portal(o) if plan.is_some_and(|p| *o == p.place) => ("place", o.lo),
        Take::Portal(o) if plan.is_some_and(|p| Some(*o) == p.own) => ("own", o.lo),
        Take::Portal(o) => ("portal", o.lo),
        Take::Either(v) => ("either", v[0].lo),
        Take::New => ("new", point_of(to)),
    }
}

/// A line for each way of a portal that leads to more than one place: «у западного края — …» (`axis`: the portal's).
fn way_lines(ui: &mut egui::Ui, l: &Leads, axis: Axis, plan: Option<&Plan>) {
    let ends = if axis == Axis::X { ["west", "east"] } else { ["north", "south"] };
    for (k, way) in l.ways.iter().enumerate() {
        let end = match k {
            _ if !l.by_ends() => "some",
            0 => ends[0],
            _ => ends[1],
        };
        let (what, [x, y, z]) = what(&way.take, plan, &l.to);
        ui.add(egui::Label::new(t!("world_portal-way", end = end, what = what, x = x, y = y, z = z)).wrap());
    }
}

/// The portals' part of a chunk's card (`world/card.rs`), on the map's tab, under the portal's sign: for a chunk with
/// portals, where each leads and what the game finds there, «Показать», which sets `Win::go` (the dimension, and where
/// to look in it); for another chunk of the Overworld or the Nether, where the place is in the other one. «Где строить
/// портал» in both.
pub(super) fn card(ui: &mut egui::Ui, w: &mut Win, at: Pos) {
    if w.tab != Tab::Map {
        return;
    }
    let Some(map) = w.map.as_ref() else { return };
    let Some(into) = portal::way(&map.dim.id) else { return };
    let nether = !into;
    let to = leads_to(&map.dim.id);
    // A chunk away from the pair shown takes its square off the map.
    if let Some(s) = w.portals.shown.as_ref().filter(|s| s.dim == map.dim.id) {
        let (lo, hi) = s.to.square(s.reach).chunks();
        if !(lo.0..=hi.0).contains(&at.0) || !(lo.1..=hi.1).contains(&at.1) {
            w.portals.shown = None;
        }
    }
    let (key, i) = cut::split(at);
    let has = map.areas.get(&key).is_some_and(|a| a.finds[i] & chunk::PORTAL != 0);
    let under = egui::Margin { left: (SIGN_ROOM + SIGN_GAP) as i8, ..Default::default() };
    let other_border = border(&w.portals, side(into));
    let middle = Opening::small([at.0 * 16 + 8, 64, at.1 * 16 + 8], Axis::X);
    if !has {
        let [x, _, z] = portal::middle(&middle, into, &other_border);
        sign_row(ui, Some(Sign::Finds(chunk::PORTAL)), t!("world_portal-place", to = to, x = x, z = z));
        egui::Frame::new().inner_margin(under).show(ui, |ui| {
            if plan_link(ui) {
                open_plan(w, nether, middle, false);
                read_ground(ui.ctx(), w, false, middle.lo[0], middle.lo[2]);
            }
        });
        return;
    }
    // The chunk's portals (one reaching in from the next chunk too), and where each leads.
    let s = side(nether);
    let area = Area { lo: [at.0 * 16, at.1 * 16], hi: [at.0 * 16 + 15, at.1 * 16 + 15] };
    let mut wants = Wants::default();
    let here: Vec<(Opening, bool)> = w.portals.known[s].within(area, &mut wants.chunks[s]).iter().map(|p| (p.at, p.unseen())).collect();
    let mut leads = Vec::new();
    if wants.none() {
        let known = [&w.portals.known[0], &w.portals.known[1]];
        for &(o, unseen) in &here {
            let (l, more) = portal::leads(known, &o, nether);
            wants.take_in(more);
            leads.push((o, unseen, l));
        }
    }
    keep_up(ui.ctx(), w, &wants);
    let other = dim_of(w, !nether);
    sign_row(ui, Some(Sign::Finds(chunk::PORTAL)), RichText::new(t!("world_portal-to", to = to)).strong());
    // The rest under the words, not under the sign.
    egui::Frame::new().inner_margin(under).show(ui, |ui| {
        if !wants.none() {
            crate::ui::hint(ui, &t!("world_portal-looking"));
            return;
        }
        if here.is_empty() {
            ui.add(egui::Label::new(t!("world_portal-gone")).wrap());
            return;
        }
        for (o, unseen, l) in &leads {
            if leads.len() > 1 {
                ui.label(RichText::new(t!("world_portal-one", x = o.lo[0], y = o.lo[1], z = o.lo[2])).strong());
            }
            if *unseen {
                ui.add(egui::Label::new(RichText::new(t!("world_portal-unseen")).color(*crate::ui::ORANGE)).wrap());
            }
            let [x, _, z] = portal::middle(o, into, &other_border);
            if other.is_none() {
                // Nobody has gone through yet: no land there to show.
                ui.add(egui::Label::new(t!("world_portal-no-dim", to = to, x = x, z = z)).wrap());
                continue;
            }
            ui.add(egui::Label::new(t!("world_portal-pair", to = to, x = x, z = z)).wrap());
            let said = match l.only() {
                Some(Take::Portal(q)) => t!("world_portal-found", x = q.lo[0], z = q.lo[2]),
                Some(Take::New) => t!("world_portal-none"),
                Some(Take::Either(_)) => t!("world_portal-either"),
                None => t!("world_portal-depends"),
            };
            ui.add(egui::Label::new(said).wrap());
            if l.only().is_none() {
                way_lines(ui, l, o.axis, None);
            }
        }
        let first = leads.first().map(|(o, _, l)| (*o, l.clone()));
        let (mut show, mut plan) = (false, false);
        ui.horizontal_wrapped(|ui| {
            if other.is_some() {
                let b = egui::Button::new((sign(), t!("world_portal-show"))).min_size(vec2(0.0, 30.0));
                show = ui.add(b).tip(t!("world_portal-show.tip", to = to)).clicked();
            }
            plan = plan_link(ui);
        });
        if let (Some(k), Some((o, l))) = (other, first) {
            if show {
                let [x, _, z] = portal::middle(&o, into, &other_border);
                w.go = Some((k, Some(View { x: x as f64 + 0.5, z: z as f64 + 0.5, scale: SHOW_SCALE[side(into)] })));
                w.portals.shown = Some(Shown { dim: if into { NETHER } else { OVERWORLD }, to: l.to, reach: REACH[side(into)], taken: l.portals().collect() });
            }
            if plan {
                open_plan(w, nether, o, true);
            }
        } else if let (true, Some((o, _))) = (plan, here.first()) {
            open_plan(w, nether, *o, true);
        }
    });
}

/// «Где строить портал» as a button in a card: whether it was pressed.
fn plan_link(ui: &mut egui::Ui) -> bool {
    let b = egui::Button::new((sign(), t!("world_portal-plan"))).min_size(vec2(0.0, 30.0));
    ui.add(b).tip(t!("world_portal-plan.tip")).clicked()
}

/// Whether «Где строить портал» is open.
pub(super) fn planning(w: &Win) -> bool {
    w.portals.plan.is_some()
}

/// Opens «Где строить портал» with its place: a portal standing (`built`), or where one would be.
fn open_plan(w: &mut Win, nether: bool, place: Opening, built: bool) {
    let plan = Plan { nether, place, built, own: None, gone: Vec::new() };
    w.portals.plan = Some(Planner { plan, axis: place.axis, ..Default::default() });
    // Its card lies where the panels and «Изучить»'s do; a chunk's card does not open while it is open.
    w.panel = false;
    super::view3d::make_room(w);
    if let Some(m) = w.map.as_mut() {
        m.picked = None;
    }
}

/// Esc and «Готово»: closes the planner, and lets go of what was read for it unless «Показать» still shows a pair
/// (its portals are drawn from what is read). False: it was not open.
pub(super) fn close(w: &mut Win) -> bool {
    let was = w.portals.plan.take().is_some();
    if was && w.portals.shown.is_none() {
        let p = &mut w.portals;
        (p.known, p.reader.failed) = (Default::default(), false);
        p.version += 1;
    }
    was
}

/// Whether the planner can be opened here (in the Overworld and the Nether), and whether it is open.
pub(super) fn plan_state(w: &Win) -> (bool, bool) {
    (w.map.as_ref().and_then(|m| portal::way(&m.dim.id)).is_some(), planning(w))
}

/// The planner's square on the plates of buttons (the map's and the 3D view's), by `plan_state`: whether it was pressed.
pub(super) fn plan_square(ui: &mut egui::Ui, (can, on): (bool, bool)) -> bool {
    let tip = if can || on { t!("world_portal-plan.tip") } else { t!("world_portal-plan-off") };
    let b = ui.add_enabled_ui(can || on, |ui| map::square(ui, None, "", &tip)).inner;
    gem(ui.painter(), b.rect.center(), 7.0, if b.enabled() { COLOR } else { COLOR.gamma_multiply(0.4) });
    if on {
        ui.painter().rect_stroke(b.rect, 6.0, Stroke::new(2.0, crate::ui::ACCENT), StrokeKind::Inside);
    }
    crate::ui::name_for_reader(&b, || t!("world_portal-plan"));
    // Open or not, as the ring says to the eyes (`map::hints_square` likewise).
    b.ctx.accesskit_node_builder(b.id, |n| n.set_toggled(if on { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False }));
    b.clicked()
}

/// The planner's square pressed: it closes, or opens at the middle of the map, or where the 3D view looks (at the
/// player standing there).
pub(super) fn plan_toggle(ctx: &egui::Context, w: &mut Win) {
    if planning(w) {
        close(w);
    } else if let Some(into) = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)) {
        open_here(ctx, w, !into);
    }
}

/// The planner's square on the map's plate of buttons.
pub(super) fn plan_button(ui: &mut egui::Ui, w: &mut Win) {
    if plan_square(ui, plan_state(w)) {
        plan_toggle(ui.ctx(), w);
    }
}

/// The planner's square: «Где строить портал» opens with no place yet, and «Поставь место портала» puts it — in the
/// dimension shown (the Nether: `nether`), or the one where it is put.
fn open_here(ctx: &egui::Context, w: &mut Win, nether: bool) {
    open_plan(w, nether, Opening::default(), false);
    if let Some(pl) = w.portals.plan.as_mut() {
        pl.empty = true;
    }
    put_view::start(ctx, w, Put::Place);
}

/// Reads the height one stands at in column (`x`, `z`), for the place or the own portal (`own`), in the background: the
/// land's top, or under the map's cut where it is cut (the Nether's roof).
pub(super) fn read_ground(ctx: &egui::Context, w: &mut Win, own: bool, x: i32, z: i32) {
    let Some(nether) = w.portals.plan.as_ref().map(|pl| pl.plan.nether != own) else { return };
    let Some(slot) = height(ctx, w, nether, x, z) else { return };
    if let Some(pl) = w.portals.plan.as_mut() {
        pl.ground = Some(Ground { own, x, z, slot });
    }
}

/// The height one stands at in column (`x`, `z`) of the Nether (`nether`) or the Overworld, read in the background into
/// the slot given back.
pub(super) fn height(ctx: &egui::Context, w: &Win, nether: bool, x: i32, z: i32) -> Option<Slot<Option<i32>>> {
    let dirs = dirs(w)?;
    let top = w.map.as_ref().filter(|m| m.dim.id == if nether { NETHER } else { OVERWORLD }).and_then(|m| m.slice);
    let slot = Arc::new(Mutex::new(None));
    let (to, dir, ctx) = (slot.clone(), dirs[side(nether)].clone(), ctx.clone());
    std::thread::spawn(move || {
        let y = portal::ground(&dir, x, z, top);
        if let Ok(mut s) = to.lock() {
            *s = Some(y);
        }
        ctx.request_repaint();
    });
    Some(slot)
}

/// What the planner does each frame before its card is drawn: a portal picked, a height read, the verdict worked out
/// again when the plan or what is read changed, the floor by the own portal; and the reads they need.
fn work(ctx: &egui::Context, w: &mut Win) {
    let dirs = dirs(w);
    let Portals { known, version, plan, .. } = &mut w.portals;
    let Some(pl) = plan.as_mut() else { return };
    let mut wants = Wants::default();
    if let Some(road) = pl.road.as_mut().filter(|r| r.shown()) {
        wants.take_in(route_view::work(road, known, *version));
        keep_up(ctx, w, &wants);
        return;
    }
    // No place yet: nothing to work out.
    if pl.empty {
        keep_up(ctx, w, &wants);
        return;
    }
    // A portal picked: the one with the block, else the nearest in its chunk.
    if let Some((nether, b)) = pl.pick {
        let s = side(nether);
        let (cx, cz) = (b[0] >> 4, b[2] >> 4);
        let area = Area { lo: [cx * 16, cz * 16], hi: [cx * 16 + 15, cz * 16 + 15] };
        let mut more = HashSet::new();
        let found: Vec<Opening> = known[s].within(area, &mut more).iter().map(|q| q.at).collect();
        if more.is_empty() {
            pl.pick = None;
            let near = found.iter().find(|o| o.holds(b)).or_else(|| found.iter().min_by_key(|o| blocks_apart(o.nearest(b), b)));
            if let Some(o) = near.filter(|_| nether == pl.plan.nether) {
                (pl.plan.place, pl.plan.built) = (*o, true);
            }
        }
        wants.chunks[s].extend(more);
    }
    // A height read: the place or the own portal there goes to it.
    if let Some(y) = pl.ground.as_ref().and_then(|g| g.slot.lock().ok().and_then(|mut s| s.take())) {
        let Some(g) = pl.ground.take() else { return };
        let o = if g.own { pl.plan.own.as_mut() } else { (!pl.plan.built).then_some(&mut pl.plan.place) };
        if let (Some(y), Some(o)) = (y, o.filter(|o| (o.lo[0], o.lo[2]) == (g.x, g.z))) {
            *o = Opening::small([g.x, y, g.z], o.axis);
        }
    }
    // A place of the road open here: judged in a world with the road's other place.
    let other = pl.road.as_ref().and_then(|r| r.open.and_then(|k| r.ends[1 - k].clone()));
    if pl.judged.as_ref().is_none_or(|(p, o, v, _)| *p != pl.plan || *o != other || *v != *version) {
        let with: Vec<&Plan> = other.iter().collect();
        let (verdict, more) = portal::judge([&known[0], &known[1]], &pl.plan, &with, true);
        pl.judged = Some((pl.plan.clone(), other, *version, verdict));
        pl.wants = more;
    }
    pl.keep_near();
    wants.take_in(pl.wants.clone());
    // The floor by the own portal (in fair play only where players were: told by the card).
    if let (Some(own), Some(dirs)) = (pl.plan.own, dirs)
        && pl.floor.as_ref().is_none_or(|(o, _)| *o != own)
    {
        let slot = Arc::new(Mutex::new(None));
        let (to, dir, repaint) = (slot.clone(), dirs[side(!pl.plan.nether)].clone(), ctx.clone());
        std::thread::spawn(move || {
            let f = portal::floor(&dir, &own);
            if let Ok(mut s) = to.lock() {
                *s = Some(f);
            }
            repaint.request_repaint();
        });
        pl.floor = Some((own, slot));
    }
    keep_up(ctx, w, &wants);
}

/// The planner's card at the right of the map or the 3D view, under the plates there: right of `right`, over `bottom`.
pub(super) fn plan_card(ui: &mut egui::Ui, w: &mut Win, area: Rect, right: f32, bottom: f32) {
    if !planning(w) || w.tab != Tab::Map {
        return;
    }
    work(ui.ctx(), w);
    // Under the dimensions, also when they are a row of their own under the finding (`map::top_right`).
    let (find, dims) = (map::plate_size(ui, "find"), map::plate_size(ui, "dims"));
    // There they wait while the card is open (`map::top_right`): it takes their row.
    let top = if find.x + 8.0 + dims.x > area.width() { area.top() + find.y + 6.0 } else { area.top() + dims.y + 8.0 };
    // Down to the plates at the bottom, however low the map: else it ran under them. No room over the buttons at the
    // right (a low map with «Кнопки движения»): at the left, over the line at the bottom.
    let room = bottom - top - 16.0;
    // No list that scrolls is lower than this (egui's own least).
    const LEAST: f32 = 64.0;
    let left = room < LEAST;
    let room = if left { area.bottom() - map::plate_size(ui, "status").y - 8.0 - top - 16.0 } else { room }.max(LEAST);
    let x = |s: egui::Vec2| if left { area.left() } else { right - s.x };
    let size = map::plate_size(ui, "portal-plan");
    put_view::put_plate(ui, w, area, Rect::from_min_size(pos2(x(size), top), size), bottom);
    map::plate(
        ui,
        "portal-plan",
        |s| pos2(x(s), top),
        |ui| {
            ui.set_width(WIDE);
            egui::ScrollArea::vertical().id_salt("world-portal-plan").max_height(room).roomy(ui, |ui| inside(ui, w));
        },
    );
}

/// The x, y, z fields of a portal (`of`: place, own); whether one was changed.
fn coords(ui: &mut egui::Ui, at: &mut [i32; 3], of: &str) -> bool {
    let mut changed = false;
    for (k, letter) in ["x", "y", "z"].into_iter().enumerate() {
        let name = t!("world_portal-field", of = of, k = letter);
        let r = ui.add(egui::DragValue::new(&mut at[k]).speed(0.25).range(-30_000_000..=30_000_000).prefix(format!("{letter} ")));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, name.clone()));
        let r = if k == 1 { r.tip(t!("world_portal-field-y")) } else { r };
        changed |= r.changed();
    }
    changed
}

/// «Скопировать» beside coordinates: they go to the clipboard as the game's commands take them («x y z»).
fn copy(ui: &mut egui::Ui, at: [i32; 3], copied: &mut Option<(f64, [i32; 3])>) {
    let now = ui.input(|i| i.time);
    let just = copied.is_some_and(|(t, was)| was == at && now - t < 2.0);
    let words = if just { t!("world_portal-copied") } else { t!("world_portal-copy") };
    let b = crate::ui::small_button(ui, &words);
    // The card has two: a screen reader tells them apart by what each copies.
    crate::ui::name_for_reader(&b, || t!("world_portal-copy-named", button = words, x = at[0], y = at[1], z = at[2]));
    if b.clicked() {
        ui.ctx().copy_text(format!("{} {} {}", at[0], at[1], at[2]));
        *copied = Some((now, at));
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }
}

/// The way from the player (in the place's dimension, the last seen there; else the world's spawn) to the place, straight
/// and without height: whether from the spawn, how far in the Overworld and in the Nether.
fn road(w: &Win, plan: &Plan) -> Option<(bool, i64, i64)> {
    let id = if plan.nether { NETHER } else { OVERWORLD };
    let player = w.layer.marks.iter().filter(|m| m.kind == Kind::Player && m.dim == id).max_by_key(|m| m.when).map(|m| (m.x as f64, m.z as f64));
    let spawn = || {
        let s = w.layer.marks.iter().find(|m| m.kind == Kind::Spawn && m.dim == OVERWORLD)?;
        let k = if plan.nether { 0.125 } else { 1.0 };
        Some((s.x as f64 * k, s.z as f64 * k))
    };
    let (from_spawn, (x, z)) = match player {
        Some(p) => (false, p),
        None => (true, spawn()?),
    };
    let d = (plan.place.lo[0] as f64 + 0.5 - x).hypot(plan.place.lo[2] as f64 + 0.5 - z);
    let (over, nether) = if plan.nether { (d * 8.0, d) } else { (d, d / 8.0) };
    Some((from_spawn, over.round() as i64, nether.round() as i64))
}

/// The portals of the dimension shown, by their chunks, nearest to `to` first: (x, z, how far), for «Или выбери портал».
/// As on the map: none in fair play's fog.
pub(super) fn picks(w: &Win, map: &Map, to: [i32; 3]) -> Vec<(i32, i32, i64)> {
    let mut out: Vec<(i32, i32, i64)> = groups(&portal_chunks(map, fog(w, map)))
        .into_iter()
        .map(|(cx, cz)| {
            let (x, z) = (cx * 16 + 8, cz * 16 + 8);
            (x, z, ((x - to[0]) as f64).hypot((z - to[2]) as f64).round() as i64)
        })
        .collect();
    out.sort_by_key(|p| p.2);
    out.truncate(40);
    out
}

/// What the card does once drawn, that needs the window: show a dimension at a block, or at two places (the road's);
/// «Поставь …» for something; a way chosen in the card to put it.
enum After {
    Nothing,
    Close,
    Show(bool, [i32; 3]),
    Both(bool, [f64; 3], [f64; 3]),
    Put(Put),
    Chose(Put, Chosen),
}

fn inside(ui: &mut egui::Ui, w: &mut Win) {
    let mut after = After::Nothing;
    ui.horizontal(|ui| {
        sign_row(ui, Some(Sign::Finds(chunk::PORTAL)), RichText::new(t!("world_portal-plan")).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button(t!("world_portal-done")).tip(t!("world_portal-done.tip")).clicked() {
                after = After::Close;
            }
        });
    });
    // «Один портал» or «Дорога через Незер».
    let road_on = |w: &Win| w.portals.plan.as_ref().and_then(|pl| pl.road.as_ref()).is_some_and(Road::shown);
    let (on, mut mode) = (road_on(w), None);
    ui.horizontal_wrapped(|ui| {
        if crate::ui::chip(ui, !on, &t!("world_portal-mode-one")).clicked() && on {
            mode = Some(None);
        }
        if crate::ui::chip(ui, on, &t!("world_portal-mode-road")).tip(t!("world_portal-mode-road.tip")).clicked() && !on {
            mode = Some(Some(()));
        }
    });
    match mode {
        Some(Some(())) => to_road(ui.ctx(), w),
        Some(None) => {
            let k = w.portals.plan.as_ref().and_then(|pl| pl.road.as_ref()).and_then(|r| r.ends.iter().position(Option::is_some)).unwrap_or(0);
            open_place(w, k);
        }
        None => {}
    }
    let shown = w.map.as_ref().and_then(|m| portal::way(&m.dim.id)).map(|into| !into);
    if road_on(w) {
        road_card(ui, w, shown, &mut after);
    } else {
        one(ui, w, shown, &mut after);
    }
    ui.add_space(4.0);
    ui.add(egui::Label::new(RichText::new(t!("world_portal-saved")).weak().small()).wrap());
    if w.live.open {
        ui.add(egui::Label::new(RichText::new(t!("world_portal-live")).weak().small()).wrap());
    }
    // What a click does, under the card; while «Поставь …» is on, its plate and the card's row say it.
    if shown.is_some()
        && !super::view3d::ready(w)
        && put_view::putting(w).is_none()
        && let Some(hint) = put_view::click_hint(w, false)
    {
        ui.add(egui::Label::new(RichText::new(hint).weak().small()).wrap());
    }
    // Esc ended «Поставь …»: told to a screen reader.
    if let Some(told) = w.portals.plan.as_ref().map(|pl| pl.told.clone()).filter(|t| !t.is_empty()) {
        route_view::tell(ui, &told);
    }
    match after {
        After::Nothing => {}
        After::Close => {
            close(w);
        }
        After::Show(n, at) => show_at(ui.ctx(), w, n, at),
        After::Both(n, a, b) => show_both(ui.ctx(), w, n, a, b),
        After::Put(p) => put_view::start(ui.ctx(), w, p),
        After::Chose(p, c) => put_view::put_chosen(ui.ctx(), w, p, c),
    }
}

/// «Дорога через Незер» chosen (`Planner::open_road`); on a new road «Поставь …» puts its next place.
fn to_road(ctx: &egui::Context, w: &mut Win) {
    if let Some(next) = w.portals.plan.as_mut().and_then(Planner::open_road) {
        put_view::start(ctx, w, Put::Point(next));
    }
}

impl Planner {
    /// «Дорога через Незер» chosen: the road kept is shown again, the place open in «Один портал» going back to it; or a
    /// road starts from the planner's place, if it is put. Either way as a place of the Overworld (`overworld_place`).
    /// On a new road, the place to put next.
    pub(super) fn open_road(&mut self) -> Option<usize> {
        self.put = None;
        let place = (!self.empty).then(|| self.overworld_place());
        if let Some(r) = self.road.as_mut() {
            if let Some(k) = r.open.take()
                && place.is_some()
            {
                r.ends[k] = place;
            }
            return None;
        }
        let next = usize::from(place.is_some());
        self.road = Some(Road::new(place));
        Some(next)
    }

    /// The planner's place as a place of the road, in the Overworld: a place in the Nether becomes the Overworld portal its
    /// way takes, or the block it leads to.
    fn overworld_place(&self) -> Plan {
        if !self.plan.nether {
            return self.plan.clone();
        }
        let there = self.judged.as_ref().filter(|j| j.0 == self.plan).map(|j| &j.3.there);
        let (place, built) = match there.and_then(Leads::only) {
            Some(Take::Portal(o)) => (*o, true),
            _ => {
                let lo = self.plan.place.lo;
                let [x, y, z] = there.map_or([lo[0] * 8, lo[1], lo[2] * 8], |l| point_of(&l.to));
                (Opening::small([x, y, z], Axis::X), false)
            }
        };
        Plan { nether: false, place, built, own: None, gone: Vec::new() }
    }

    /// Once what the game does with the place is all read: if the place moved since the last time, what to break and the
    /// own portal stay only where the game still looks (`Plan::keep_near`). A place first seen keeps all it came with.
    fn keep_near(&mut self) {
        let Some((plan, _, _, v)) = self.judged.as_ref().filter(|_| self.wants.none()) else { return };
        if *plan != self.plan {
            return; // judged for an older plan: the next frame judges this one
        }
        if self.kept.is_some_and(|k| k != self.plan.place) {
            self.plan.keep_near(v);
        }
        self.kept = Some(self.plan.place);
    }
}

/// A place of the road in «Один портал» («Подробнее», or that chip): its plan becomes the planner's till the road is
/// shown again.
fn open_place(w: &mut Win, k: usize) {
    let Some(pl) = w.portals.plan.as_mut() else { return };
    let Some(r) = pl.road.as_mut() else { return };
    if let Some(was) = r.open.replace(k)
        && !pl.empty
    {
        r.ends[was] = Some(pl.plan.clone());
    }
    if let Some(p) = r.ends[k].clone() {
        pl.axis = p.own.map_or(p.place.axis, |o| o.axis);
        (pl.plan, pl.empty) = (p, false);
    }
    // Another place, not this one moved.
    (pl.pick, pl.ground, pl.floor, pl.put, pl.kept) = (None, None, None, None, None);
}

/// The road's card (`route_view::card`), with what it needs of the window; what it asks for done after.
fn road_card(ui: &mut egui::Ui, w: &mut Win, shown: Option<bool>, after: &mut After) {
    let put = put_view::putting(w);
    // «Или выбери портал» nearest the point being put (where it was), else where the map looks.
    let k = match put {
        Some(Put::Point(k) | Put::PointOwn(k)) => Some(k),
        _ => None,
    };
    let at = w.portals.plan.as_ref().and_then(|pl| pl.road.as_ref()).and_then(|r| r.ends[k?].as_ref()).map_or_else(|| put_view::near(w, false), |p| p.place.lo);
    let picks = match (w.map.as_ref(), shown) {
        (Some(m), Some(false)) => picks(w, m, at),
        _ => Vec::new(),
    };
    let how = put.map(|p| put_view::how_now(w, p)).unwrap_or_default();
    let here = w.portals.plan.as_ref().and_then(|pl| pl.here.clone());
    let cx = route_view::Cx { shown, picks, players: put_view::players(w, false), near: at, nether_made: dim_of(w, true).is_some(), borders: [border(&w.portals, 0), border(&w.portals, 1)], put, how, here };
    let Portals { known, plan, .. } = &mut w.portals;
    let Some(pl) = plan.as_mut() else { return };
    let Some(road) = pl.road.as_mut() else { return };
    match route_view::card(ui, road, known, &cx, &mut pl.typed) {
        route_view::Do::Nothing => {}
        route_view::Do::Open(k) => open_place(w, k),
        route_view::Do::Show(n, a, b) => *after = After::Both(n, a, b),
        route_view::Do::Put(p) => *after = After::Put(p),
        route_view::Do::Chose(p, c) => *after = After::Chose(p, c),
    }
}

/// Shows the dimension of `nether` with places `a` and `b` (x, the height to look from there, z) in sight: the map round
/// both; the 3D view goes through at the first, as by a portal, at its height.
fn show_both(ctx: &egui::Context, w: &mut Win, nether: bool, a: [f64; 3], b: [f64; 3]) {
    let Some(k) = dim_of(w, nether) else { return };
    if super::view3d::ready(w) {
        super::view3d::show_through(ctx, w, k, a.map(|v| v.floor() as i32));
        return;
    }
    // Both in some 900 × 500 points of the map, with room round them.
    let (dx, dz) = ((b[0] - a[0]).abs().max(16.0), (b[2] - a[2]).abs().max(16.0));
    let scale = (900.0 / dx).min(500.0 / dz).clamp(map::ZOOM.0, SHOW_SCALE[side(nether)]);
    w.go = Some((k, Some(View { x: (a[0] + b[0]) / 2.0, z: (a[2] + b[2]) / 2.0, scale })));
}

/// «Один портал»: the place, where to build on the other side and the portals there, the own portal, what the game will
/// do, the portals to break.
fn one(ui: &mut egui::Ui, w: &mut Win, shown: Option<bool>, after: &mut After) {
    if let Some(k) = w.portals.plan.as_ref().and_then(|pl| pl.road.as_ref()).and_then(|r| r.open) {
        route_view::open_head(ui, k);
    }
    // No place yet: only how to put it.
    if w.portals.plan.as_ref().is_some_and(|pl| pl.empty) {
        put_view::empty_place(ui, w, shown);
        return;
    }
    let put = put_view::putting(w);
    let how = put.map(|p| put_view::how_now(w, p)).unwrap_or_default();
    let here = w.portals.plan.as_ref().and_then(|pl| pl.here.clone());
    let picks = w.map.as_ref().zip(w.portals.plan.as_ref()).filter(|(_, pl)| shown == Some(pl.plan.nether)).map(|(m, pl)| picks(w, m, pl.plan.place.lo));
    let road = w.portals.plan.as_ref().and_then(|pl| road(w, &pl.plan));
    let fair = w.fair.on && w.solid.open.is_none();
    let failed = w.portals.reader.failed;
    let exists = [dim_of(w, false).is_some(), dim_of(w, true).is_some()];
    let Portals { known, plan, .. } = &mut w.portals;
    let Some(pl) = plan.as_mut() else { return };
    let nether = pl.plan.nether;
    let other = !nether;
    // The place.
    ui.add_space(4.0);
    ui.label(RichText::new(t!("world_portal-at", side = word(nether))).strong());
    let mut at = pl.plan.place.lo;
    ui.horizontal_wrapped(|ui| {
        if coords(ui, &mut at, "place") {
            (pl.plan.place, pl.plan.built, pl.pick, pl.ground) = (Opening::small(at, pl.plan.place.axis), false, None, None);
        }
        copy(ui, at, &mut pl.copied);
        if put != Some(Put::Place) && ui.button(t!("world_portal-again")).clicked() {
            *after = After::Put(Put::Place);
        }
    });
    if put == Some(Put::Place) {
        put_view::put_note(ui, &how, here.as_deref());
    }
    if let Some(picks) = picks.filter(|p| !p.is_empty()) {
        let list = egui::ComboBox::from_id_salt("world-portal-pick").selected_text(t!("world_portal-pick")).width(WIDE - 30.0).roomy(ui, |ui| {
            for (x, z, n) in picks {
                if ui.selectable_label(false, t!("world_portal-pick-row", x = x, z = z, n = n)).clicked() {
                    pl.pick = Some((nether, [x, pl.plan.place.lo[1], z]));
                }
            }
        });
        crate::ui::name_for_reader(&list.response, || t!("world_portal-pick"));
    }
    if pl.plan.built {
        let (wide, high) = pl.plan.place.size();
        let axis = if pl.plan.place.axis == Axis::X { "x" } else { "z" };
        ui.label(t!("world_portal-ready", w = wide, h = high, axis = axis));
    }
    if let Some((from_spawn, walk, through)) = road {
        let text = t!("world_portal-road", side = word(nether), from = if from_spawn { "spawn" } else { "player" }, walk = walk, nether = through);
        ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
    }
    // The other side: where to build, where the game looks, the portals there.
    ui.separator();
    let point = portal::middle(&pl.plan.place, !nether, &known[side(other)].border.unwrap_or(Border::WHOLE));
    ui.label(RichText::new(t!("world_portal-there-side", side = word(other))).strong());
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(t!("world_portal-build", x = point[0], y = point[1], z = point[2])).wrap());
        copy(ui, point, &mut pl.copied);
    });
    crate::ui::hint(ui, &t!("world_portal-square", n = 2 * REACH[side(other)] + 1));
    let verdict = pl.judged.as_ref().map(|j| j.3.clone()).filter(|_| pl.wants.none());
    if let Some(v) = &verdict {
        let taken: Vec<Opening> = v.there.portals().collect();
        let mut none = HashSet::new();
        let near: Vec<Opening> = known[side(other)].within(v.there.to.square(REACH[side(other)]), &mut none).iter().map(|q| q.at).collect();
        if near.is_empty() {
            ui.add(egui::Label::new(t!("world_portal-empty")).wrap());
        }
        for o in near {
            let n = blocks_apart(o.nearest(point), point);
            let yes = if taken.contains(&o) { "yes" } else { "no" };
            rows(ui, &mut pl.plan.gone, (other, o), t!("world_portal-row", x = o.lo[0], y = o.lo[1], z = o.lo[2], n = n, to = "point", taken = yes));
        }
    }
    // Its own portal there: at the point, or put elsewhere by «Поставь …».
    ui.horizontal_wrapped(|ui| {
        let mut on = pl.plan.own.is_some();
        if crate::ui::tick(ui, &mut on, t!("world_portal-own")).tip(t!("world_portal-own.tip")).clicked() {
            pl.plan.own = on.then(|| Opening::small(point, pl.axis));
        }
        if exists[side(other)] && put != Some(Put::Own) && ui.button(t!("world_portal-own-elsewhere")).clicked() {
            *after = After::Put(Put::Own);
        }
    });
    if put == Some(Put::Own) {
        put_view::put_note(ui, &how, here.as_deref());
    }
    if let Some(own) = pl.plan.own {
        egui::Frame::new().inner_margin(egui::Margin { left: 22, ..Default::default() }).show(ui, |ui| {
            ui.horizontal(|ui| {
                for (axis, letter) in [(Axis::X, "x"), (Axis::Z, "z")] {
                    if crate::ui::chip(ui, own.axis == axis, &t!("world_portal-along", axis = letter)).clicked() {
                        pl.axis = axis;
                        pl.plan.own = Some(Opening::small(own.lo, axis));
                    }
                }
            });
            let mut at = own.lo;
            ui.horizontal(|ui| {
                if coords(ui, &mut at, "own") {
                    pl.plan.own = Some(Opening::small(at, own.axis));
                }
            });
            let floor = pl.floor.as_ref().filter(|(o, _)| *o == own).and_then(|(_, s)| s.lock().ok().and_then(|s| *s));
            if let Some(Some(f)) = floor {
                if fair && !f.visited {
                    crate::ui::hint(ui, &t!("world_portal-floor-fair"));
                } else {
                    match f.y {
                        Some(y) if y == own.lo[1] => {
                            ui.label(t!("world_portal-floor-here", y = y));
                        }
                        Some(y) => {
                            let way = if y > own.lo[1] { "higher" } else { "lower" };
                            ui.add(egui::Label::new(t!("world_portal-floor", y = y, n = (y - own.lo[1]).abs(), way = way)).wrap());
                            if ui.button(t!("world_portal-floor-set")).clicked() {
                                pl.plan.own = Some(Opening::small([own.lo[0], y, own.lo[2]], own.axis));
                            }
                        }
                        None => {
                            ui.label(t!("world_portal-floor-none"));
                        }
                    }
                    if f.lava {
                        ui.label(RichText::new(t!("world_portal-lava")).color(*crate::ui::ORANGE));
                    }
                }
            }
        });
    }
    // To the other side and back.
    match shown {
        Some(n) if n == nether && exists[side(other)] && ui.button(t!("world_portal-show-there", side = word(other))).clicked() => {
            *after = After::Show(other, point);
        }
        Some(n) if n == other && ui.button(t!("world_portal-show-place")).clicked() => {
            *after = After::Show(nether, pl.plan.place.lo);
        }
        _ => {}
    }
    // What the game will do.
    ui.separator();
    match &verdict {
        None => {
            crate::ui::hint(ui, &t!("world_portal-looking"));
            if failed {
                ui.label(RichText::new(t!("world_portal-failed")).color(*crate::ui::ORANGE));
            }
        }
        Some(v) => result(ui, pl, known, v),
    }
    // The portals it will break: where, how to get there, what to take.
    for &(n, o) in &pl.plan.gone.clone() {
        ui.separator();
        ui.label(RichText::new(t!("world_portal-note", side = word(n), x = o.lo[0], y = o.lo[1], z = o.lo[2])).strong());
        let to = verdict.as_ref().and_then(|v| v.changes.iter().find(|c| c.nether != n && c.was.contains(&Take::Portal(o))).map(|c| c.portal));
        let way = match to {
            Some(e) => t!("world_portal-note-way", how = "portal", px = e.lo[0], pz = e.lo[2], n = 0),
            None if n == nether => t!("world_portal-note-way", how = "here", px = 0, pz = 0, n = blocks_apart(o.lo, pl.plan.place.lo)),
            None => t!("world_portal-note-way", how = "near", px = 0, pz = 0, n = blocks_apart(o.nearest(point), point)),
        };
        ui.add(egui::Label::new(way).wrap());
        if n != nether {
            ui.add(egui::Label::new(t!("world_portal-note-take")).wrap());
        }
        ui.add(egui::Label::new(t!("world_portal-note-pick")).wrap());
        if pl.plan.own.is_some() {
            ui.add(egui::Label::new(t!("world_portal-note-order")).wrap());
        }
    }
}

/// A portal's row in a square: its words, and «Уберу» under them, ticked when it is among `gone`.
fn rows(ui: &mut egui::Ui, gone: &mut Vec<(bool, Opening)>, which: (bool, Opening), text: String) {
    sign_row(ui, Some(Sign::Finds(chunk::PORTAL)), text);
    let mut on = gone.contains(&which);
    ui.horizontal(|ui| {
        ui.add_space(22.0);
        let r = crate::ui::tick(ui, &mut on, t!("world_portal-break")).tip(t!("world_portal-break.tip"));
        // One under each portal: a screen reader tells them apart by the portal.
        let [x, y, z] = which.1.lo;
        crate::ui::name_for_reader(&r, || t!("common-pick", group = t!("world_portal-one", x = x, y = y, z = z), choice = t!("world_portal-break")));
        if r.clicked() {
            if on {
                gone.push(which);
            } else {
                gone.retain(|g| *g != which);
            }
        }
    });
}

/// The result: there and back, the next step to a pair, what else changes; told to a screen reader as it changes.
fn result(ui: &mut egui::Ui, pl: &mut Planner, known: &[Known; 2], v: &Verdict) {
    let plan = pl.plan.clone();
    let meets = v.meets(&plan.place);
    let good = |t: &Take| matches!(t, Take::Portal(o) if *o == plan.place);
    // There.
    let point = |ui: &mut egui::Ui, good: bool, text: &str| crate::ui::term::point(ui, if good { *crate::ui::GREEN } else { *crate::ui::ORANGE }, text, |r| r);
    match v.there.only() {
        Some(t) => {
            let (what, [x, y, z]) = what(t, Some(&plan), &v.there.to);
            point(ui, meets, &t!("world_portal-to-there", what = what, x = x, y = y, z = z));
        }
        None => {
            point(ui, meets, &t!("world_portal-to-there-depends"));
            way_lines(ui, &v.there, plan.place.axis, Some(&plan));
        }
    }
    // Back, from each portal taken there; and the portals the way back looks among.
    let mut said = if meets { t!("world_portal-pair-ok") } else { String::new() };
    for (q, l) in &v.back {
        if v.back.len() > 1 {
            ui.label(t!("world_portal-back-from", x = q.lo[0], y = q.lo[1], z = q.lo[2]));
        }
        match l.only() {
            Some(t) => {
                let (what, [x, y, z]) = what(t, Some(&plan), &l.to);
                let text = t!("world_portal-back", what = what, x = x, y = y, z = z);
                point(ui, good(t), &text);
                if said.is_empty() {
                    said = plain(&text);
                }
            }
            None => {
                point(ui, false, &t!("world_portal-back-depends"));
                way_lines(ui, l, q.axis, Some(&plan));
                if said.is_empty() {
                    said = t!("world_portal-back-depends");
                }
            }
        }
        let s = side(plan.nether);
        let mut none = HashSet::new();
        for o in known[s].within(l.to.square(REACH[s]), &mut none).iter().map(|p| p.at).filter(|o| *o != plan.place) {
            let n = blocks_apart(o.nearest(plan.place.lo), plan.place.lo);
            let yes = if l.portals().any(|p| p == o) { "yes" } else { "no" };
            rows(ui, &mut pl.plan.gone, (plan.nether, o), t!("world_portal-row", x = o.lo[0], y = o.lo[1], z = o.lo[2], n = n, to = "place", taken = yes));
        }
    }
    // The next step to a pair.
    match v.fix {
        Some(Fix::Build(o)) => {
            ui.add(egui::Label::new(t!("world_portal-fix-build", x = o.lo[0], y = o.lo[1], z = o.lo[2])).wrap());
            if ui.button(t!("world_portal-own")).clicked() {
                (pl.axis, pl.plan.own) = (o.axis, Some(o));
            }
        }
        Some(Fix::Break(n, o)) => {
            ui.add(egui::Label::new(t!("world_portal-fix-break", side = word(n), x = o.lo[0], y = o.lo[1], z = o.lo[2])).wrap());
            if ui.button(t!("world_portal-break")).clicked() {
                pl.plan.gone.push((n, o));
            }
        }
        None if !meets => {
            ui.add(egui::Label::new(t!("world_portal-fix-none")).wrap());
        }
        None => {}
    }
    // What else will lead elsewhere.
    if !v.changes.is_empty() {
        ui.label(RichText::new(t!("world_portal-changes")).strong());
        for c in &v.changes {
            ui.add(egui::Label::new(change(c, &plan)).wrap());
        }
    }
    // Told to a screen reader as it changes; the card already shows it to the eyes.
    pl.said = said;
    if crate::ui::reader(ui) {
        let r = ui.label(RichText::new(&pl.said).weak().small());
        r.ctx.accesskit_node_builder(r.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
}

/// A text without its marks of explained words, as a screen reader is told it.
fn plain(s: &str) -> String {
    crate::ui::term::pieces(s, |_| true).iter().map(|p| p.text).collect()
}

/// A portal that will lead elsewhere, in words.
fn change(c: &Change, plan: &Plan) -> String {
    let words = |takes: &[Take]| match takes {
        [Take::Portal(o)] if *o == plan.place => ("place", o.lo),
        [Take::Portal(o)] if Some(*o) == plan.own => ("own", o.lo),
        [Take::Portal(o)] => ("portal", o.lo),
        [Take::New] => ("new", [0; 3]),
        _ => ("some", [0; 3]),
    };
    let ((will, w), (was, o)) = (words(&c.will), words(&c.was));
    t!("world_portal-change", side = word(c.nether), x = c.portal.lo[0], z = c.portal.lo[2], will = will, wx = w[0], wz = w[2], was = was, ox = o[0], oz = o[2])
}

/// Shows the dimension of `nether` at block `at`: the map goes there; the 3D view goes through, as by a portal.
fn show_at(ctx: &egui::Context, w: &mut Win, nether: bool, at: [i32; 3]) {
    let Some(k) = dim_of(w, nether) else { return };
    if super::view3d::ready(w) {
        super::view3d::show_through(ctx, w, k, at);
    } else {
        w.go = Some((k, Some(View { x: at[0] as f64 + 0.5, z: at[2] as f64 + 0.5, scale: SHOW_SCALE[side(nether)] })));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chunks side by side hold one portal; farther apart, two.
    #[test]
    fn portals_by_chunks() {
        let chunks: HashSet<Pos> = [(0, 0), (1, 1), (5, 5), (-1, -1)].into();
        assert_eq!(groups(&chunks), vec![(-1, -1), (5, 5)]);
        assert_eq!(blocks_apart([0, 0, 0], [3, 4, 0]), 5);
        let t = Targets { lo: [82, -24], hi: [93, -17], y: 70 };
        assert_eq!((middle_of(&t), point_of(&t)), ([88.0, -20.0], [88, 70, -20])); // x 82 … 94, z −24 … −16 by the blocks' edges
    }

    /// A chunk in a square shows its portals where they stand only once read: after «Готово» lets go of what was read,
    /// the pair «Показать» opened keeps the map's diamonds.
    #[test]
    fn unread_chunks_keep_their_diamonds() {
        let to = Targets { lo: [0, 0], hi: [1, 2], y: 64 };
        let mut s = Sight { squares: vec![Square { to, reach: 16, none: false }], ..Default::default() };
        assert!(s.stands((0, 0)) && s.stands((-1, 1)) && !s.stands((3, 0)));
        s.unread = [(0, 0)].into();
        assert!(!s.stands((0, 0)) && s.stands((-1, 1)));
    }

    fn x(at: [i32; 3]) -> Opening {
        Opening::small(at, Axis::X)
    }

    /// Home at x 800, z 800 leads to q at x 100, z 100 of the Nether, and q back to home.
    fn home_and_q() -> (Opening, Opening, Verdict) {
        let w = Border::WHOLE;
        let (home, q) = (x([800, 64, 800]), x([100, 64, 100]));
        let back = Leads { to: portal::targets(&q, false, &w), ways: vec![portal::Way { take: Take::Portal(home), from: 802, till: 813 }] };
        let there = Leads { to: portal::targets(&home, true, &w), ways: vec![portal::Way { take: Take::Portal(q), from: 100, till: 100 }] };
        (home, q, Verdict { there, back: vec![(q, back)], ..Default::default() })
    }

    /// The place moved: once what the game does there is all read, what to break and the own portal stay only where the
    /// game still looks. A place first seen keeps all it came with; one moved within its squares too.
    #[test]
    fn a_moved_place_lets_go_of_what_was_by_the_old_one() {
        let (home, q, v) = home_and_q();
        let r = x([810, 64, 806]);
        let mut pl = Planner::default();
        pl.plan = Plan { nether: false, place: home, built: true, own: Some(x([105, 70, 100])), gone: vec![(true, q), (false, r), (false, x([5000, 64, 0]))] };
        pl.judged = Some((pl.plan.clone(), None, 0, v.clone()));
        pl.keep_near();
        assert_eq!(pl.plan.gone.len(), 3, "first seen: kept as it came");
        // A block over: the same squares.
        pl.plan.place = x([801, 64, 800]);
        pl.judged = Some((pl.plan.clone(), None, 0, v));
        pl.keep_near();
        assert_eq!(pl.plan.gone, vec![(true, q), (false, r)]);
        assert!(pl.plan.own.is_some());
        // 1000 blocks east: nothing in reach there yet read. Still reading: nothing goes.
        let far = x([1800, 64, 800]);
        pl.plan.place = far;
        let there = Leads { to: portal::targets(&far, true, &Border::WHOLE), ways: vec![portal::Way { take: Take::New, from: 225, till: 225 }] };
        pl.judged = Some((pl.plan.clone(), None, 0, Verdict { there, ..Default::default() }));
        pl.wants.chunks[1].insert((14, 6));
        pl.keep_near();
        assert_eq!(pl.plan.gone.len(), 2, "read first");
        pl.wants = Wants::default();
        pl.keep_near();
        assert_eq!((pl.plan.gone.len(), pl.plan.own), (0, None), "no «Уберу» to untick them, no use of the own portal");
    }

    /// «Один портал» over the land: the place, its own portal and those to break at once; the squares, the portals the
    /// game takes and the ways to them only once all the verdict needs is read, as the card says «Смотрю…» till then.
    #[test]
    fn a_half_read_verdict_is_not_drawn() {
        let (home, q, v) = home_and_q();
        let own = x([105, 70, 100]);
        let mut pl = Planner::default();
        let mut s = Sight::default();
        assert!(plan_sight(&mut s, &pl, true).is_none(), "no place yet");
        pl.plan = Plan { nether: false, place: home, built: true, own: Some(own), gone: vec![(true, q)] };
        pl.judged = Some((pl.plan.clone(), None, 0, v));
        pl.wants.chunks[1].insert((6, 6));
        let sights = |pl: &Planner| {
            [false, true].map(|nether| {
                let mut s = Sight::default();
                plan_sight(&mut s, pl, nether);
                (s.squares.len(), s.taken.len(), s.arrows.len(), s.places, s.owns, s.gone)
            })
        };
        assert_eq!(sights(&pl), [(0, 0, 0, vec![(home, true)], vec![], vec![]), (0, 0, 0, vec![], vec![own], vec![q])]);
        pl.wants = Wants::default();
        assert_eq!(sights(&pl), [(1, 1, 1, vec![(home, true)], vec![], vec![]), (1, 1, 1, vec![], vec![own], vec![q])]);
    }

    /// The planner's square on the plates says to a screen reader whether the planner is open, as its ring does.
    #[test]
    fn the_planner_square_says_whether_it_is_open() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        for on in [false, true, false] {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                plan_square(ui, (true, on));
            });
            out.textures_delta.clear();
            let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
            let square = tree.nodes.iter().map(|(_, n)| n).find(|n| n.label() == Some(t!("world_portal-plan").as_str()));
            let want = if on { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False };
            assert_eq!(square.and_then(|n| n.toggled()), Some(want));
        }
    }

    /// «Уберу» under each portal of a square and the two «Скопировать» are told apart by a screen reader: by the portal,
    /// by what each copies.
    #[test]
    fn repeated_controls_are_told_apart() {
        use egui::accesskit::Role;
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let (mut gone, mut copied) = (vec![(true, x([30, 64, 2]))], None);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            rows(ui, &mut gone, (true, x([1, 64, 2])), "a".into());
            rows(ui, &mut gone, (true, x([30, 64, 2])), "b".into());
            copy(ui, [10, 70, 20], &mut copied);
            copy(ui, [1, 70, 2], &mut copied);
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
        let named = |role: Role| {
            let mut all = tree.nodes.iter().filter(|(_, n)| n.role() == role).filter_map(|(_, n)| n.label().map(String::from)).collect::<Vec<_>>();
            all.sort();
            all
        };
        assert_eq!(named(Role::CheckBox), ["Портал у x 1, y 64, z 2: Уберу", "Портал у x 30, y 64, z 2: Уберу"]);
        assert_eq!(named(Role::Button), ["Скопировать: x 1, y 70, z 2", "Скопировать: x 10, y 70, z 20"]);
    }

    /// Fair play: a portal in the fog is not drawn, said by the pointer, counted, listed nor picked by its diamond — the
    /// player could not have seen it. One in sight is; on the trim's tab all are.
    #[test]
    fn portals_in_the_fog_stay_hidden() {
        let (mut app, root) = super::super::put_view::tests::window("portal-fog", &[OVERWORLD, NETHER], 0);
        let w: &mut Win = app.world.win.as_mut().unwrap();
        // A portal in chunk 2, 3 (region 0, 0: in sight) and in chunk −3, 3 (region −1, 0: fog).
        if let Some(map) = w.map.as_mut() {
            for (key, i) in [((0, 0), 2 + 32 * 3), ((-1, 0), 29 + 32 * 3)] {
                let mut a = Box::new(cut::Area::default());
                a.finds[i] = chunk::PORTAL;
                map.areas.insert(key, a);
            }
            map.fair.near = Some(fair::Near::by(&[]));
        }
        // The map's middle (400, 300) is x 0, z 0, a block a point: the chunks' middles at x 40 and −40, z 56.
        let (seen, fogged) = (pos2(440.0, 356.0), pos2(360.0, 356.0));
        let ctx = egui::Context::default();
        let said = |w: &Win, at: Pos2| {
            let mut hovered = None;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
            ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| draw(ui.painter(), w, screen, Some(at), &mut hovered)).textures_delta.clear();
            hovered.is_some()
        };
        let under = |w: &Win, at: Pos2| w.map.as_ref().and_then(|m| gem_under(m, Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)), at, fog(w, m)));
        let picked = |w: &Win| w.map.as_ref().map_or(0, |m| picks(w, m, [0, 64, 0]).len());
        assert_eq!((count(w), picked(w), said(w, seen), said(w, fogged), under(w, fogged)), (2, 2, true, true, Some((-3, 3))), "fair play off");
        w.fair.on = true;
        assert_eq!((count(w), picked(w), said(w, seen), said(w, fogged)), (1, 1, true, false));
        assert_eq!((under(w, seen), under(w, fogged)), (Some((2, 3)), None));
        w.tab = Tab::Trim;
        assert_eq!((count(w), said(w, fogged)), (2, true), "the trim's tab");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// WCAG 1.4.11, as the layers check their signs: on each kind of land the portal's purple, or the dark edge around
    /// it, stands out at least 3 : 1. Portals are mostly in the Nether: its rock is the hard one.
    #[test]
    fn stands_out() {
        let (least, land) = crate::world::layers::tests::least_on_land(&[COLOR]);
        assert!(least >= 3.0, "the portal on {land}: {least:.2}");
        assert!(crate::testkit::contrast(COLOR, Color32::from_rgb(110, 50, 50)) >= 3.0, "on the Nether's rock by its own colour");
        assert!(COLOR.b() > COLOR.r() && COLOR.r() > COLOR.g(), "still purple");
    }
}
