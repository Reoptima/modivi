//! «Дорога через Незер» in «Где строить портал»: two places of the Overworld and the road between them through the
//! Nether. Its part of the planner's card, what it adds to what the planner shows over the land (`Sight`: the map here,
//! the 3D view in `view3d/plan_view.rs`), its places' signs. The numbers are `route.rs`', the pairs `portal.rs`'; the
//! planner around it, «Один портал», is `portal_view.rs`, what a click puts `put_view.rs`'.

use super::layers::{Sign, map_label};
use super::map::to_screen;
use super::portal::{self, Area, Axis, Fix, Known, Opening, Plan, REACH, Take, Verdict, Wants, side};
use super::portal_view::{Line, Sight, Square, middle_of, point_of};
use super::put_view::{Chosen, Put};
use super::route::{self, Edge, End, Passed};
use super::View;
use crate::ui::Tip;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Stroke, pos2, vec2};
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

/// The road's colour on the map and among the blocks: light blue, which neither the portals (purple), the pairs (green,
/// orange) nor the points (white) have; over a dark edge, as the pairs' arrows.
pub(super) const ROAD: Color32 = Color32::from_rgb(90, 200, 250);

/// What was worked out of the places: of which places, at which `Portals::version`, each one's verdict.
type Judged = ([Option<Plan>; 2], u64, [Option<Verdict>; 2]);

/// The height of a place or of its own portal, being read: of which place, whether its own portal, at block (x, z).
struct Height {
    end: usize,
    own: bool,
    x: i32,
    z: i32,
    slot: Arc<Mutex<Option<Option<i32>>>>,
}

/// «Дорога через Незер» while the planner keeps it: the two points (places in the Overworld; None: not put yet), which one
/// «Один портал» shows meanwhile (then its plan is the planner's), a portal being picked for a point (by a block of its
/// chunk), what was worked out of which points and `Portals::version`. What a click puts is the planner's («Поставь …»).
#[derive(Default)]
pub(super) struct Road {
    pub(super) ends: [Option<Plan>; 2],
    pub(super) open: Option<usize>,
    judged: Option<Judged>,
    wants: Wants,
    pick: Option<(usize, [i32; 3])>,
    height: Option<Height>,
    said: String,
    kept: [Option<Opening>; 2], // each place what to break and its own portal were last kept for
}

impl Road {
    /// The road with point 1 (None: none put yet) and point 2 to put.
    pub(super) fn new(first: Option<Plan>) -> Road {
        Road { ends: [first, None], ..Default::default() }
    }

    /// Whether the road is shown, not one of its places in «Один портал».
    pub(super) fn shown(&self) -> bool {
        self.open.is_none()
    }

    /// What the game does with each place, once all it needs is read.
    fn verdicts(&self) -> Option<&[Option<Verdict>; 2]> {
        self.judged.as_ref().filter(|_| self.wants.none()).map(|j| &j.2)
    }

    /// A height to read for place `end` (`own`: for its own portal), at block (x, z).
    pub(super) fn reading(&mut self, end: usize, own: bool, x: i32, z: i32, slot: Arc<Mutex<Option<Option<i32>>>>) {
        self.height = Some(Height { end, own, x, z, slot });
    }

    /// Point `k` put at block `at` (by a click, Enter or a way chosen in the card): its place in the Overworld — the portal
    /// standing there (`standing`), the one of the chunk of a diamond clicked (`gem`, once read), or one to build; with
    /// `own`, its own portal in the Nether (a point not put has none). Whether a block was set whose height is not known
    /// yet.
    pub(super) fn put(&mut self, k: usize, own: bool, at: [i32; 3], standing: Option<Opening>, gem: Option<[i32; 3]>) -> bool {
        if own {
            let Some(plan) = self.ends[k].as_mut() else { return false };
            plan.own = Some(Opening::small(at, plan.place.axis));
            self.height = None;
            return true;
        }
        match (standing, gem) {
            (Some(o), _) => self.set_place(k, o, true),
            (None, Some(b)) => (self.pick, self.height) = (Some((k, b)), None),
            (None, None) => {
                self.set_place(k, Opening::small(at, Axis::X), false);
                return true;
            }
        }
        false
    }

    /// Point `k` goes to portal `o` (standing, or to be built).
    pub(super) fn set_place(&mut self, k: usize, o: Opening, built: bool) {
        let plan = self.ends[k].get_or_insert_with(Plan::default);
        (plan.nether, plan.place, plan.built) = (false, o, built);
        (self.pick, self.height) = (None, None);
    }

    /// Once what the game does with the places is all read: a place moved since the last time keeps what to break and
    /// its own portal only where the game still looks (`Plan::keep_near`), as «Один портал» does.
    fn keep_near(&mut self) {
        let Road { ends, judged, wants, kept, .. } = self;
        let Some((was, _, verdicts)) = judged.as_ref().filter(|_| wants.none()) else { return };
        if *was != *ends {
            return; // judged for older places: the next frame judges these
        }
        for k in 0..2 {
            let (Some(plan), Some(v)) = (ends[k].as_mut(), verdicts[k].as_ref()) else {
                kept[k] = None;
                continue;
            };
            if kept[k].is_some_and(|p| p != plan.place) {
                plan.keep_near(v);
            }
            kept[k] = Some(plan.place);
        }
    }
}

/// What the road does each frame before the card is drawn: a portal picked, a height read, each place's pair worked out
/// again (in a world with the other place's plan) when a place or what is read changed. What it needs read.
pub(super) fn work(road: &mut Road, known: &[Known; 2], version: u64) -> Wants {
    let mut wants = Wants::default();
    if let Some((end, b)) = road.pick {
        let (cx, cz) = (b[0] >> 4, b[2] >> 4);
        let area = Area { lo: [cx * 16, cz * 16], hi: [cx * 16 + 15, cz * 16 + 15] };
        let mut more = HashSet::new();
        let found: Vec<Opening> = known[0].within(area, &mut more).iter().map(|q| q.at).collect();
        if more.is_empty() {
            road.pick = None;
            let near = |o: &&Opening| (0..3).map(|k| (o.nearest(b)[k] - b[k]).pow(2) as i64).sum::<i64>();
            if let Some(o) = found.iter().find(|o| o.holds(b)).or_else(|| found.iter().min_by_key(near)) {
                road.set_place(end, *o, true);
            }
        }
        wants.chunks[0].extend(more);
    }
    if let Some(y) = road.height.as_ref().and_then(|h| h.slot.lock().ok().and_then(|mut s| s.take()))
        && let Some(h) = road.height.take()
        && let (Some(y), Some(plan)) = (y, road.ends[h.end].as_mut())
    {
        let o = if h.own { plan.own.as_mut() } else { (!plan.built).then_some(&mut plan.place) };
        if let Some(o) = o.filter(|o| (o.lo[0], o.lo[2]) == (h.x, h.z)) {
            *o = Opening::small([h.x, y, h.z], o.axis);
        }
    }
    if road.judged.as_ref().is_none_or(|(e, v, _)| *e != road.ends || *v != version) {
        let mut more = Wants::default();
        let ends = &road.ends;
        let verdicts = std::array::from_fn(|k| {
            let plan = ends[k].as_ref()?;
            let with: Vec<&Plan> = ends[1 - k].iter().collect();
            let (v, w) = portal::judge([&known[0], &known[1]], plan, &with, true);
            more.take_in(w);
            Some(v)
        });
        road.judged = Some((road.ends.clone(), version, verdicts));
        road.wants = more;
    }
    road.keep_near();
    wants.take_in(road.wants.clone());
    wants
}

/// Where each place's road begins in the Nether, by its verdict.
fn ends(road: &Road, v: [&Verdict; 2], borders: [portal::Border; 2]) -> Option<[End; 2]> {
    let plan = |k: usize| road.ends[k].as_ref();
    let one = |k: usize| {
        let p = plan(k)?;
        Some(route::end(&v[k].there, portal::middle(&p.place, true, &borders[side(true)]), p.place.axis.along()))
    };
    Some([one(0)?, one(1)?])
}

/// What the card needs of the window: which dimension the map shows (the Nether?), the Overworld's portals to pick from
/// (nearest the point being put first) when it is shown, its players, where «По координатам» starts (`near`), whether
/// anybody has been in the Nether, the borders read; what «Поставь …» puts and how, in the plate's words (`how`).
pub(super) struct Cx {
    pub(super) shown: Option<bool>,
    pub(super) picks: Vec<(i32, i32, i64)>,
    pub(super) players: Vec<(String, [i32; 3])>,
    pub(super) near: [i32; 3],
    pub(super) nether_made: bool,
    pub(super) borders: [portal::Border; 2],
    pub(super) put: Option<Put>,
    pub(super) how: String,
    pub(super) here: Option<String>, // where a click puts it, when «Поставь …» has no plate (`Planner::here`)
}

/// What the card does once drawn, that needs the window: «Один портал» for a point; a dimension shown at two points
/// (x, the height to look from there, z); «Поставь …» for something; a way chosen in the card to put it.
pub(super) enum Do {
    Nothing,
    Open(usize),
    Show(bool, [f64; 3], [f64; 3]),
    Put(Put),
    Chose(Put, Chosen),
}

/// A place's number on the map, in the card and in 3D: a light-blue round sign, its number dark on it; the chosen place's
/// ringed in white.
pub(super) fn badge(p: &egui::Painter, at: Pos2, n: usize, chosen: bool) {
    let dark = Color32::from_black_alpha(200);
    p.circle(at, 10.0, ROAD, Stroke::new(2.5, dark));
    if chosen {
        p.circle_stroke(at, 13.0, Stroke::new(4.0, dark));
        p.circle_stroke(at, 13.0, Stroke::new(2.0, Color32::WHITE));
    }
    p.text(at + vec2(0.0, 0.5), egui::Align2::CENTER_CENTER, n.to_string(), egui::FontId::proportional(13.0), Color32::from_rgb(8, 30, 44));
}

/// A ring of white dashes over a dark one: what «Поставь …» would put, and where.
pub(super) fn dashed_ring(p: &egui::Painter, c: Pos2, r: f32) {
    let ring: Vec<Pos2> = (0..=48).map(|i| c + egui::Vec2::angled(i as f32 / 48.0 * std::f32::consts::TAU) * r).collect();
    p.add(egui::Shape::line(ring.clone(), Stroke::new(4.5, Color32::from_black_alpha(190))));
    p.extend(egui::Shape::dashed_line(&ring, Stroke::new(2.0, Color32::WHITE), 5.0, 4.0));
}

/// Point `n` where a click would put it (`at`): over a portal (`portal`) a dashed ring round it, else a dot on the block;
/// its sign beside, where it stands once put (`badge_spot`), ringed in dashes.
pub(super) fn ghost_badge(p: &egui::Painter, at: Pos2, n: usize, portal: bool) {
    if portal {
        dashed_ring(p, at, 15.0);
    } else {
        p.circle(at, 4.0, Color32::WHITE, Stroke::new(1.5, Color32::from_black_alpha(190)));
    }
    let b = at + SIGN;
    badge(p, b, n, false);
    dashed_ring(p, b, 15.0);
}

/// Where a point's sign stands by its portal on the map: up and left of the middle.
const SIGN: egui::Vec2 = vec2(-26.0, -22.0);

/// Where a point's sign is drawn on the map, by its portal (or its point's place).
fn badge_spot(view: View, rect: Rect, o: &Opening) -> Pos2 {
    to_screen(view, rect, (o.lo[0] + o.hi[0] + 1) as f64 / 2.0, (o.lo[2] + o.hi[2] + 1) as f64 / 2.0) + SIGN
}

/// The point whose sign is under screen point `p`: a click on it puts that point again.
pub(super) fn badge_at(view: View, rect: Rect, s: &Sight, p: Pos2) -> Option<usize> {
    s.badges.iter().find(|b| badge_spot(view, rect, &b.1).distance(p) < 13.0).map(|b| b.0)
}

/// The road's part of the planner's card: both places, the road, what to mind; told to a screen reader as it changes.
/// `typed`: what «По координатам» has typed (the planner's).
pub(super) fn card(ui: &mut egui::Ui, road: &mut Road, known: &[Known; 2], cx: &Cx, typed: &mut Option<(Put, [i32; 2])>) -> Do {
    let mut out = Do::Nothing;
    let verdicts = road.verdicts().cloned();
    let both: Option<[&Verdict; 2]> = verdicts.as_ref().and_then(|v| Some([v[0].as_ref()?, v[1].as_ref()?]));
    for k in 0..2 {
        place(ui, road, k, verdicts.as_ref().and_then(|v| v[k].as_ref()), both, known, cx, typed, &mut out);
    }
    let Some(v) = both else {
        if road.ends.iter().all(Option::is_some) {
            crate::ui::hint(ui, &t!("world_portal-looking"));
        } else {
            crate::ui::hint(ui, &t!("world_portal-route-later"));
        }
        road.said.clear();
        return out;
    };
    // Both places' ways into one Nether portal (they cross): no road between them, the notes above say why.
    let Some(e) = ends(road, v, cx.borders).filter(|e| !route::one_end([&e[0], &e[1]])) else {
        road.said = t!("world_portal-route-bad", n = 1 + usize::from(!v[1].meets(&road.ends[1].as_ref().map_or(Opening::default(), |p| p.place))));
        tell(ui, &road.said);
        return out;
    };
    ui.separator();
    ui.label(RichText::new(t!("world_portal-route-title")).strong());
    let r = route::road(e[0].at, e[1].at);
    let straight = t!("world_portal-route-straight", n = r.length, dir = r.dir.word());
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(22.0, ui.text_style_height(&egui::TextStyle::Body)), egui::Sense::hover());
        line(ui.painter(), rect.left_center() + vec2(1.0, 0.0), rect.right_center() - vec2(1.0, 0.0), 0.6);
        ui.add(egui::Label::new(&straight).wrap().sense(egui::Sense::hover())).tip(t!("world_portal-route-straight.tip", yaw = r.yaw, back = r.back()));
    });
    let weak = |ui: &mut egui::Ui, s: String| {
        ui.add(egui::Label::new(RichText::new(s).weak()).wrap());
    };
    match (e[0].portal, e[1].portal) {
        (Some(a), Some(b)) => {
            let way = match r.rise {
                0 => "flat",
                n if n > 0 => "up",
                _ => "down",
            };
            weak(ui, t!("world_portal-route-height", way = way, n = r.rise.abs(), a = a.lo[1], b = b.lo[1]));
        }
        _ => weak(ui, t!("world_portal-route-height-unknown")),
    }
    let (xdir, zdir) = (if r.east { "e" } else { "w" }, if r.south { "s" } else { "n" });
    weak(ui, t!("world_portal-route-axes", n = r.axes, xdir = xdir, x = r.to[0], zdir = zdir, z = r.to[1]));
    let places = [road.ends[0].as_ref().map(|p| p.place), road.ends[1].as_ref().map(|p| p.place)];
    if let [Some(a), Some(b)] = places {
        let over = route::apart(&a, &b);
        ui.add(egui::Label::new(compare(over, r.length)).wrap());
        let ((fast, fm), (slow, sm)) = (route::run(r.length), route::run(over));
        let yes = |m: bool| if m { "yes" } else { "no" };
        weak(ui, t!("world_portal-route-run", fast = fast, fastm = yes(fm), slow = slow, slowm = yes(sm)));
    }
    // Both places without a Nether portal of their own: one button builds both at their points.
    if v.iter().all(|v| v.there.only() == Some(&Take::New)) {
        ui.add(egui::Label::new(t!("world_portal-route-both")).wrap());
        if ui.button(t!("world_portal-route-build-both")).clicked() {
            for plan in road.ends.iter_mut().flatten() {
                plan.own = Some(Opening::small(portal::middle(&plan.place, true, &cx.borders[side(true)]), plan.place.axis));
            }
        }
    }
    // The way to the other dimension.
    let to_nether = cx.shown != Some(true);
    if (!to_nether || cx.nether_made) && ui.button(t!("world_portal-show-there", side = if to_nether { "nether" } else { "overworld" })).clicked() {
        // In the Nether at the floors of its portals (an end without one under the roof, where the game would build it);
        // in the Overworld at the places'.
        let floor = |e: &End| if e.portal.is_some() { e.at } else { [e.at[0], e.at[1].clamp(1.0, UNDER_ROOF), e.at[2]] };
        out = match (to_nether, places) {
            (true, _) => Do::Show(true, floor(&e[0]), floor(&e[1])),
            (false, [Some(a), Some(b)]) => Do::Show(false, route::stand(&a), route::stand(&b)),
            _ => Do::Nothing,
        };
    }
    // Told to a screen reader as it changes.
    let places = road.ends.clone();
    let bad = (0..2).find(|&k| places[k].as_ref().is_some_and(|p| !v[k].meets(&p.place)));
    road.said = match bad {
        Some(k) => t!("world_portal-route-bad", n = k + 1),
        None => format!("{}. {}", t!("world_portal-route-ok"), straight),
    };
    tell(ui, &road.said);
    out
}

/// The road through the Nether (`length` blocks) against the straight way through the Overworld (`over`), in words: so
/// many times shorter from twice on; under that, only whether it is shorter at all ("1 time shorter" says nothing, "0
/// times" is wrong).
fn compare(over: i64, length: i64) -> String {
    match (over as f64 / length.max(1) as f64).round() as i64 {
        k @ 2.. => t!("world_portal-route-compare", k = k, w = over),
        _ => t!("world_portal-route-compare-not", way = if over > length { "little" } else { "not" }, w = over),
    }
}

/// What a screen reader is told as it changes (a polite live region): the road, «Поставь …»; the window already shows it
/// to the eyes.
pub(super) fn tell(ui: &mut egui::Ui, said: &str) {
    if crate::ui::reader(ui) {
        let r = ui.label(RichText::new(said).weak().small());
        r.ctx.accesskit_node_builder(r.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
}

/// The highest one stands under the roof (its bedrock comes down to 123): where the 3D view shows an end of the road
/// whose portal the game is still to build.
const UNDER_ROOF: f64 = 122.0;

/// One point in the card: its sign and word, where it is or what is being done with it, its pair in a line with the next
/// step to it, what to mind; «Переставить» and «Подробнее». While «Поставь …» puts it (`cx.put`): framed in the road's
/// colour, how (the plate's words) and the ways to put it without the map; its own portal in the Nether likewise.
#[allow(clippy::too_many_arguments)] // one point's part of one card: all it shows is told it here
fn place(ui: &mut egui::Ui, road: &mut Road, k: usize, v: Option<&Verdict>, both: Option<[&Verdict; 2]>, known: &[Known; 2], cx: &Cx, typed: &mut Option<(Put, [i32; 2])>, out: &mut Do) {
    let (point, own) = (cx.put == Some(Put::Point(k)), cx.put == Some(Put::PointOwn(k)));
    let framed = point || own;
    let fill = if framed { ROAD.gamma_multiply(0.14) } else { Color32::TRANSPARENT };
    let edge = Stroke::new(1.0, if framed { ROAD } else { Color32::TRANSPARENT });
    egui::Frame::new().fill(fill).stroke(edge).corner_radius(7.0).inner_margin(egui::Margin::symmetric(6, 4)).outer_margin(egui::Margin::symmetric(0, 2)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let plan = road.ends[k].clone();
        // What is being done with it, else where it is.
        let other = match cx.put {
            Some(Put::Point(j)) => Some(j),
            _ => None,
        };
        let state = match (point, &plan, other) {
            (true, None, _) => Some("put"),
            (true, Some(_), _) => Some("again"),
            (false, None, Some(_)) => Some("wait"),
            (false, None, None) => Some("none"),
            (false, Some(_), _) => None,
        };
        let words = match (state, &plan) {
            (Some(s), _) => t!("world_portal-route-state", state = s, n = other.unwrap_or(0) + 1),
            (None, Some(p)) => {
                let [x, y, z] = p.place.lo;
                t!("world_portal-route-at", built = if p.built { "yes" } else { "no" }, x = x, y = y, z = z)
            }
            (None, None) => String::new(),
        };
        ui.horizontal_wrapped(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
            badge(ui.painter(), r.center(), k + 1, false);
            ui.label(RichText::new(t!("world_portal-route-end", n = k + 1)).strong());
            ui.label(RichText::new(format!("· {words}")).weak());
        });
        if point {
            ui.add(egui::Label::new(&cx.how).wrap());
            super::put_view::here_line(ui, cx.here.as_deref());
            if let Some(c) = super::put_view::shortcuts(ui, &format!("point-{k}"), Put::Point(k), typed, &cx.players, &cx.picks, cx.near) {
                *out = Do::Chose(Put::Point(k), c);
            }
        }
        let Some(plan) = plan else {
            if state == Some("none") && button(ui, k, t!("world_portal-put-start")).clicked() {
                *out = Do::Put(Put::Point(k));
            }
            return;
        };
        if let (Some(v), Some(both)) = (v, both) {
            pair(ui, road, k, &plan, v, both, known, cx, out);
        }
        // Its own portal in the Nether, being put.
        if own {
            let [x, y, z] = portal::middle(&plan.place, true, &cx.borders[side(true)]);
            ui.add(egui::Label::new(RichText::new(t!("world_portal-route-own")).strong()).wrap());
            ui.add(egui::Label::new(&cx.how).wrap());
            super::put_view::here_line(ui, cx.here.as_deref());
            if ui.button(t!("world_portal-own-at-point", x = x, z = z)).clicked() {
                *out = Do::Chose(Put::PointOwn(k), Chosen::At([x, y, z], false));
            }
            if let Some(c) = super::put_view::shortcuts(ui, &format!("own-{k}"), Put::PointOwn(k), typed, &[], &[], [x, y, z]) {
                *out = Do::Chose(Put::PointOwn(k), c);
            }
        }
        if !framed {
            ui.horizontal_wrapped(|ui| {
                if button(ui, k, t!("world_portal-again")).clicked() {
                    *out = Do::Put(Put::Point(k));
                }
                if button(ui, k, t!("world_portal-route-details")).tip(t!("world_portal-route-details.tip")).clicked() {
                    *out = Do::Open(k);
                }
            });
        }
    });
}

/// A button in place `k`'s part of the card. Both places have the same ones: a screen reader hears the place with it
/// («Откуда: Переставить»).
fn button(ui: &mut egui::Ui, k: usize, words: String) -> egui::Response {
    let b = ui.button(words.as_str());
    crate::ui::name_for_reader(&b, || t!("common-pick", group = t!("world_portal-route-end", n = k + 1), choice = words));
    b
}

/// A place's pair in a line (green when it meets), the next step to it, what to mind: the places' ways cross, hold only
/// while a portal stands, meet the world's border; an own portal the game passes over.
#[allow(clippy::too_many_arguments)] // as `place`
fn pair(ui: &mut egui::Ui, road: &mut Road, k: usize, plan: &Plan, v: &Verdict, both: [&Verdict; 2], known: &[Known; 2], cx: &Cx, out: &mut Do) {
    let j = 1 - k;
    let Some(other) = road.ends[j].clone() else {
        // The other place is not chosen yet: its pair alone.
        line_of_pair(ui, plan, v, None);
        return;
    };
    let places = [&road.ends[0].as_ref().map_or(Opening::default(), |p| p.place), &road.ends[1].as_ref().map_or(Opening::default(), |p| p.place)];
    let crossed = route::crossed(both, places)[k];
    line_of_pair(ui, plan, v, crossed.then_some((j, both[j])));
    if crossed {
        note(ui, &t!("world_portal-route-cross"));
    }
    // The next step: build or break, but nothing the other place's pair stands on.
    let plans = if k == 0 { [plan, &other] } else { [&other, plan] };
    match route::fix(both, plans, k) {
        Some(Fix::Build(o)) => {
            ui.add(egui::Label::new(t!("world_portal-fix-build", x = o.lo[0], y = o.lo[1], z = o.lo[2])).wrap());
            ui.horizontal_wrapped(|ui| {
                if button(ui, k, t!("world_portal-own")).clicked()
                    && let Some(p) = road.ends[k].as_mut()
                {
                    p.own = Some(o);
                }
                if cx.nether_made && cx.put != Some(Put::PointOwn(k)) && button(ui, k, t!("world_portal-own-elsewhere")).clicked() {
                    *out = Do::Put(Put::PointOwn(k));
                }
            });
        }
        Some(Fix::Break(n, o)) => {
            ui.add(egui::Label::new(t!("world_portal-fix-break", side = if n { "nether" } else { "overworld" }, x = o.lo[0], y = o.lo[1], z = o.lo[2])).wrap());
            if button(ui, k, t!("world_portal-break")).clicked()
                && let Some(p) = road.ends[k].as_mut()
            {
                p.gone.push((n, o));
            }
        }
        None => {}
    }
    // An own portal the game passes over: another is nearer to the point (by height too) — break it; or the own one is
    // out of the square the game looks in — nothing to break.
    match route::passed_over(v, plan) {
        Some(Passed::Nearer(q)) => {
            note(ui, &t!("world_portal-route-passed", far = "no", x = q.lo[0], y = q.lo[1], z = q.lo[2]));
            let standing = known[side(true)].portals().iter().any(|p| p.at == q);
            if standing && !route::holds(both[j], &other, &q) && !plan.gone.contains(&(true, q)) && button(ui, k, t!("world_portal-break")).clicked() && let Some(p) = road.ends[k].as_mut() {
                p.gone.push((true, q));
            }
        }
        Some(Passed::Far) => {
            let [x, y, z] = point_of(&v.there.to);
            note(ui, &t!("world_portal-route-passed", far = "yes", x = x, y = y, z = z));
        }
        None => {}
    }
    if route::fragile(both, places)[k] {
        note(ui, &t!("world_portal-route-fragile", n = k + 1, other = j + 1));
    }
    let portal = route::end(&v.there, portal::middle(&plan.place, true, &cx.borders[side(true)]), plan.place.axis.along()).portal;
    if let Some(e) = route::edge(&plan.place, portal.as_ref(), [&cx.borders[0], &cx.borders[1]]) {
        note(ui, &t!("world_portal-route-edge", way = if e == Edge::There { "there" } else { "back" }, n = k + 1));
    }
}

/// Words to mind, in orange's point.
fn note(ui: &mut egui::Ui, s: &str) {
    crate::ui::term::point(ui, *crate::ui::ORANGE, s, |r| r);
}

/// A place's pair in one line: green when it meets, else orange with why. `crossed`: the other place, whose portals its
/// way takes.
fn line_of_pair(ui: &mut egui::Ui, plan: &Plan, v: &Verdict, crossed: Option<(usize, &Verdict)>) {
    let meets = v.meets(&plan.place);
    let at = |o: &Opening| o.lo;
    let (how, [x, y, z], other) = match (v.there.only(), crossed) {
        (_, Some((j, theirs))) => match v.there.portals().find(|o| theirs.there.portals().any(|p| p == *o)) {
            Some(o) => ("cross", at(&o), j + 1),
            None => ("cross-back", [0; 3], j + 1),
        },
        (Some(Take::Portal(o)), _) if meets && Some(*o) == plan.own => ("own", at(o), 0),
        (Some(Take::Portal(o)), _) if meets => ("ok", at(o), 0),
        (Some(Take::New), _) => ("new", point_of(&v.there.to), 0),
        (Some(Take::Either(list)), _) => ("either", at(&list[0]), 0),
        (Some(Take::Portal(_)), _) => match v.back.first().and_then(|(_, l)| l.only()) {
            Some(Take::Portal(o)) => ("back", at(o), 0),
            Some(Take::New) => ("back-new", v.back.first().map_or([0; 3], |(_, l)| point_of(&l.to)), 0),
            _ => ("depends", [0; 3], 0),
        },
        (None, _) => ("depends", [0; 3], 0),
    };
    let color = if meets { *crate::ui::GREEN } else { *crate::ui::ORANGE };
    crate::ui::term::point(ui, color, &t!("world_portal-route-pair", how = how, x = x, y = y, z = z, other = other), |r| r);
}

/// The road's thin line between two points, in its colour over a dark edge; `fade`: how strong (1: on the map).
fn line(p: &egui::Painter, a: Pos2, b: Pos2, fade: f32) {
    let strong = if crate::ui::contrast() { 1.5 } else { 1.0 };
    p.line_segment([a, b], Stroke::new(6.5 * strong, Color32::from_black_alpha((190.0 * fade) as u8)));
    p.line_segment([a, b], Stroke::new(3.5 * strong, ROAD.gamma_multiply(fade)));
}

/// What the road adds to what the planner shows in the dimension shown (the Nether?): each point's squares, portals and
/// signs (ringed while «Поставь …» puts that point, `put`); in the Nether the road between the portals the game takes, in
/// the Overworld the straight way between the points to compare; where the squares meet.
pub(super) fn sight(s: &mut Sight, road: &Road, nether: bool, borders: [portal::Border; 2], put: Option<Put>) {
    s.put = put;
    let putting = |k: usize| matches!(put, Some(Put::Point(j) | Put::PointOwn(j)) if j == k);
    let Some(verdicts) = road.verdicts() else { return };
    let places = [road.ends[0].as_ref().map_or(Opening::default(), |p| p.place), road.ends[1].as_ref().map_or(Opening::default(), |p| p.place)];
    let crossed = match verdicts {
        [Some(a), Some(b)] => route::crossed([a, b], [&places[0], &places[1]]),
        _ => [false; 2],
    };
    let mut ends_at: [Option<[f64; 3]>; 2] = [None, None];
    let mut starts: [Option<Opening>; 2] = [None, None];
    for k in 0..2 {
        let (Some(plan), Some(v)) = (road.ends[k].as_ref(), verdicts[k].as_ref()) else { continue };
        let meets = v.meets(&plan.place);
        if nether {
            add(s, &v.there, REACH[side(true)], &|_| meets);
            s.owns.extend(plan.own);
            let e = route::end(&v.there, portal::middle(&plan.place, true, &borders[side(true)]), plan.place.axis.along());
            (ends_at[k], starts[k]) = (Some(e.at), e.portal);
            // A place whose way the other's takes (they cross): its sign at its own point, where its portal belongs.
            let point = Opening::small(point_of(&v.there.to), Axis::X);
            s.badges.push((k, if crossed[k] { point } else { e.portal.unwrap_or(point) }, putting(k)));
        } else {
            for (_, l) in &v.back {
                add(s, l, REACH[side(false)], &|o| *o == plan.place);
            }
            s.places.push((plan.place, plan.built));
            ends_at[k] = Some(route::stand(&plan.place));
            s.badges.push((k, plan.place, putting(k)));
        }
        s.gone.extend(plan.gone.iter().filter(|g| g.0 == nether).map(|g| g.1));
    }
    // No road between two places whose ways start at one Nether portal.
    if let [Some(a), Some(b)] = ends_at
        && !(nether && starts[0].is_some() && starts[0] == starts[1])
    {
        let words = if nether {
            let r = route::road(a, b);
            t!("world_portal-route-straight", n = r.length, dir = r.dir.word())
        } else {
            let places = [road.ends[0].as_ref().map(|p| p.place), road.ends[1].as_ref().map(|p| p.place)];
            let [Some(p), Some(q)] = places else { return };
            t!("world_portal-route-over", n = route::apart(&p, &q))
        };
        s.road = Some(Line { from: [a[0], a[2]], to: [b[0], b[2]], heights: [a[1], b[1]], compare: !nether, words });
    }
    // Where the squares meet: what makes the places cross, or hold only while a portal stands.
    if let ([Some(v0), Some(v1)], true) = (verdicts, nether) {
        s.overlap = route::overlap([v0, v1]);
    }
}

/// A way's square, its portals and arrows (green when `good`): «Один портал»'s too (`portal_view::plan_sight`).
pub(super) fn add(s: &mut Sight, l: &portal::Leads, reach: i32, good: &dyn Fn(&Opening) -> bool) {
    s.squares.push(Square { to: l.to, reach, none: l.ways.iter().all(|w| w.take == Take::New) });
    let a = middle_of(&l.to);
    for o in l.portals() {
        let n = o.nearest(point_of(&l.to));
        s.arrows.push((a, [n[0] as f64 + 0.5, n[2] as f64 + 0.5], good(&o)));
        s.taken.push((o, good(&o)));
    }
}

/// Where the road's squares meet, hatched orange, under the portals (drawn with the squares). `words`: drawn last.
pub(super) fn under(painter: &egui::Painter, view: View, rect: Rect, s: &Sight, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>, words: &mut Vec<(Pos2, String, bool)>) {
    let screen = |x: f64, z: f64| to_screen(view, rect, x, z);
    if let Some(a) = s.overlap {
        let r = Rect::from_min_max(screen(a.lo[0] as f64, a.lo[1] as f64), screen(a.hi[0] as f64 + 1.0, a.hi[1] as f64 + 1.0));
        let hatch = painter.with_clip_rect(r.intersect(rect));
        let orange = *crate::ui::ORANGE;
        hatch.rect_filled(r, 0.0, orange.gamma_multiply(0.18));
        let mut t = -r.height();
        while t < r.width() {
            hatch.line_segment([pos2(r.left() + t, r.bottom()), pos2(r.left() + t + r.height(), r.top())], Stroke::new(2.0, orange));
            t += 9.0;
        }
        painter.rect_stroke(r, 0.0, Stroke::new(2.0, orange), egui::StrokeKind::Middle);
        if r.width() >= 24.0 {
            words.push((r.center_top(), t!("world_portal-route-overlap"), true));
        }
        if hover.is_some_and(|h| r.contains(h)) {
            *hovered = Some((Sign::Finds(crate::world::chunk::PORTAL), t!("world_portal-route-overlap")));
        }
    }
}

/// The road over the map, after the planner's own drawings: the line (in the Nether, with still arrows from place 1 to
/// place 2; in the Overworld dashed, to compare) and its words, each place's sign and word. `words`: drawn last.
pub(super) fn draw(painter: &egui::Painter, view: View, rect: Rect, s: &Sight, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>, words: &mut Vec<(Pos2, String, bool)>) {
    let screen = |x: f64, z: f64| to_screen(view, rect, x, z);
    if let Some(l) = &s.road {
        let (pa, pb) = (screen(l.from[0], l.from[1]), screen(l.to[0], l.to[1]));
        if l.compare {
            let dark = Color32::from_black_alpha(190);
            painter.line_segment([pa, pb], Stroke::new(5.0, dark));
            painter.extend(egui::Shape::dashed_line(&[pa, pb], Stroke::new(2.5, Color32::WHITE), 10.0, 7.0));
        } else {
            line(painter, pa, pb, 1.0);
            chevrons(painter, pa, pb);
        }
        if pa.distance(pb) > 60.0 {
            words.push((pa.lerp(pb, 0.5) + vec2(0.0, 10.0), l.words.clone(), false));
        }
    }
    for &(k, o, chosen) in &s.badges {
        let at = badge_spot(view, rect, &o);
        if !rect.expand(12.0).contains(at) {
            continue;
        }
        badge(painter, at, k + 1, chosen);
        let word = t!("world_portal-route-end", n = k + 1);
        map_label(painter, word.clone(), f32::INFINITY, |size| Some(pos2(at.x - 16.0 - size.x, at.y - size.y / 2.0)));
        // With nothing being put, a click on the sign puts the point again (`badge_at`).
        if hover.is_some_and(|h| h.distance(at) < 13.0) {
            let said = if s.put.is_none() { t!("world_portal-route-badge", n = k + 1) } else { word };
            *hovered = Some((Sign::Finds(crate::world::chunk::PORTAL), said));
        }
    }
}

/// Still arrowheads along the road, from place 1 to place 2, every 90 points (none on a short road).
fn chevrons(p: &egui::Painter, a: Pos2, b: Pos2) {
    let d = b - a;
    let len = d.length();
    if len < 90.0 {
        return;
    }
    let u = d / len;
    let n = vec2(-u.y, u.x);
    let count = (len / 90.0) as usize;
    for i in 1..=count {
        let c = a + u * (i as f32 * len / (count + 1) as f32);
        let pts = vec![c - u * 4.0 + n * 5.5, c + u * 5.0, c - u * 4.0 - n * 5.5];
        p.add(egui::Shape::line(pts.clone(), Stroke::new(4.5, Color32::from_black_alpha(190))));
        p.add(egui::Shape::line(pts, Stroke::new(2.0, Color32::WHITE)));
    }
}

/// A place of the road in «Один портал»: its sign and words over the card.
pub(super) fn open_head(ui: &mut egui::Ui, k: usize) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
        badge(ui.painter(), rect.center(), k + 1, false);
        ui.label(RichText::new(t!("world_portal-route-of", n = k + 1)).weak());
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::portal_view::COLOR;

    /// WCAG 1.4.11, as the layers check their signs: on each kind of land the road's blue, or the dark edge around it,
    /// stands out at least 3 : 1; and on the Nether's rock by its own colour.
    #[test]
    fn stands_out() {
        let (least, land) = crate::world::layers::tests::least_on_land(&[ROAD]);
        assert!(least >= 3.0, "the road on {land}: {least:.2}");
        assert!(crate::testkit::contrast(ROAD, Color32::from_rgb(110, 50, 50)) >= 3.0, "on the Nether's rock by its own colour");
        assert_ne!(ROAD, COLOR);
    }

    /// A new point 1: put on a block, its height read there comes to it. A point not put has no own portal to put; a
    /// portal standing there needs no height; a diamond clicked picks the portal of its chunk once read.
    #[test]
    fn a_height_comes_to_its_place() {
        let mut r = Road::new(None);
        assert!(r.shown());
        assert!(r.put(0, false, [500, 70, 500], None, None), "a new block: its height to read");
        r.reading(0, false, 500, 500, Arc::new(Mutex::new(Some(Some(120)))));
        work(&mut r, &Default::default(), 0);
        assert_eq!(r.ends[0].as_ref().map(|p| (p.place.lo, p.built)), Some(([500, 120, 500], false)));
        assert!(!r.put(1, true, [9, 80, 9], None, None), "point 2 is not there yet: no own portal");
        assert!(r.ends[1].is_none());
        assert!(r.put(0, true, [9, 80, 9], None, None));
        assert_eq!(r.ends[0].as_ref().and_then(|p| p.own), Some(Opening::small([9, 80, 9], Axis::X)));
        let b = Opening::small([800, 70, 800], Axis::X);
        assert!(!r.put(1, false, [800, 70, 800], Some(b), None), "a portal standing");
        assert_eq!(r.ends[1].as_ref().map(|p| (p.place, p.built, p.nether)), Some((b, true, false)));
        assert!(!r.put(1, false, [0, 64, 0], None, Some([8, 64, 8])));
        assert_eq!((r.pick, r.ends[1].as_ref().map(|p| p.place)), (Some((1, [8, 64, 8])), Some(b)), "picked once read");
    }

    /// Through the Nether so many times shorter only from twice on: under that, a little shorter or not at all — never
    /// «в 1 раз» or «в 0 раз».
    #[test]
    fn shorter_in_times_from_twice_on() {
        crate::i18n::set("ru");
        assert_eq!(compare(3620, 454), "Через Незер в 8 раз короче: по обычному миру напрямик 3620 блоков");
        assert_eq!(compare(150, 100), "Через Незер в 2 раза короче: по обычному миру напрямик 150 блоков");
        assert_eq!(compare(140, 100), "Через Незер ненамного короче: по обычному миру напрямик 140 блоков");
        for (over, road) in [(100, 100), (40, 100), (0, 0)] {
            assert!(compare(over, road).starts_with("Через Незер не короче: "), "{over} against {road}");
        }
    }

    /// A place of the road moved: once both verdicts are read, its portals to break and own portal out of its new squares
    /// go; the other place keeps its own.
    #[test]
    fn a_moved_place_of_the_road_lets_go() {
        let w = portal::Border::WHOLE;
        let x = |at: [i32; 3]| Opening::small(at, Axis::X);
        let (home, q, far) = (x([800, 64, 800]), x([100, 64, 100]), x([1800, 64, 800]));
        let to = |o: &Opening, take: Take, at: i32| portal::Leads { to: portal::targets(o, true, &w), ways: vec![portal::Way { take, from: at, till: at }] };
        let back = portal::Leads { to: portal::targets(&q, false, &w), ways: vec![portal::Way { take: Take::Portal(home), from: 802, till: 813 }] };
        let at_home = Verdict { there: to(&home, Take::Portal(q), 100), back: vec![(q, back)], ..Default::default() };
        let at_far = Verdict { there: to(&far, Take::New, 225), ..Default::default() };
        let plan = |place| Plan { place, built: true, own: Some(x([105, 70, 100])), gone: vec![(true, q)], ..Default::default() };
        let mut r = Road::new(Some(plan(home)));
        r.ends[1] = Some(plan(far));
        r.judged = Some((r.ends.clone(), 0, [Some(at_home.clone()), Some(at_far.clone())]));
        r.keep_near();
        assert!(r.ends.iter().flatten().all(|p| p.gone.len() == 1 && p.own.is_some()), "first seen: kept as they came");
        // Place 1 to where place 2 is, read: what it had by home goes.
        if let Some(p) = r.ends[0].as_mut() {
            p.place = far;
        }
        r.judged = Some((r.ends.clone(), 0, [Some(at_far.clone()), Some(at_far)]));
        r.keep_near();
        let left = r.ends.clone().map(|p| p.map(|p| (p.gone.len(), p.own.is_some())));
        assert_eq!(left, [Some((0, false)), Some((1, true))]);
    }

    /// Both places have «Переставить», «Подробнее» (or «Поставить»): a screen reader hears the place with each.
    #[test]
    fn each_place_buttons_are_told_apart() {
        use egui::accesskit::Role;
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let cx = Cx { shown: Some(false), picks: Vec::new(), players: Vec::new(), near: [0, 64, 0], nether_made: true, borders: [portal::Border::WHOLE; 2], put: None, how: String::new(), here: None };
        let place = |x: i32| Plan { place: Opening::small([x, 64, 0], Axis::X), ..Default::default() };
        for (mut road, want) in [
            (Road::new(Some(place(0))), ["Куда: Поставить", "Откуда: Переставить", "Откуда: Подробнее"].as_slice()),
            (Road { ends: [Some(place(0)), Some(place(500))], ..Default::default() }, &["Куда: Переставить", "Куда: Подробнее", "Откуда: Переставить", "Откуда: Подробнее"]),
        ] {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                card(ui, &mut road, &Default::default(), &cx, &mut None);
            });
            out.textures_delta.clear();
            let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
            let mut buttons: Vec<String> = tree.nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label().map(String::from)).collect();
            buttons.sort();
            assert_eq!(buttons, want);
        }
    }
}
