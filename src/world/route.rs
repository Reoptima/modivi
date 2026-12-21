//! «Дорога через Незер»: the road between two places of the Overworld through the Nether, as numbers. Where it begins
//! and ends there (the portals the game takes from each place), how long it is, which way it goes, up or down, along x
//! and z; how far the same is in the Overworld and how long it takes to run. And whether the two places get in each
//! other's way: one's portal leads to the other's, or a pair meets only while a portal stands. The logic only: the
//! window's part is `route_view.rs`; the game's rules are `portal.rs`'.

use crate::world::portal::{Area, Border, Fix, Leads, Opening, Plan, REACH, Take, Verdict, side, targets};

/// Blocks a second a player sprints on usual ground (26.3, javap): speed 0.1 (`Player`), sprinting 30 % more
/// (`LivingEntity`); each tick it pushes 0.98 of that (`getFrictionInfluencedSpeed`: 0.216 ÷ friction³ is 1 on a block
/// of friction 0.6, the default of `BlockBehaviour.Properties`), and keeps 0.6 × 0.91 of its speed into the next tick.
pub const SPRINT: f64 = 20.0 * 0.1 * 1.3 * 0.98 / (1.0 - 0.6 * 0.91);

/// Where one stands in a portal's middle: the middle of its opening, on its floor.
pub fn stand(o: &Opening) -> [f64; 3] {
    [(o.lo[0] + o.hi[0] + 1) as f64 / 2.0, o.lo[1] as f64, (o.lo[2] + o.hi[2] + 1) as f64 / 2.0]
}

/// One end of the road in the Nether: where one stands in the portal the game takes there; else the point the game
/// builds one by (`portal`: None), its height not known till it is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub at: [f64; 3],
    pub portal: Option<Opening>,
}

/// The end of the way `l` from a place whose middle leads to `point` (`along`: the place's coordinate along its axis): a
/// wide portal leading two ways is taken by the way from its middle.
pub fn end(l: &Leads, point: [i32; 3], along: usize) -> End {
    let way = l.ways.iter().find(|w| (w.from..=w.till).contains(&point[along])).or(l.ways.first());
    match way.map(|w| &w.take) {
        Some(Take::Portal(o)) => End { at: stand(o), portal: Some(*o) },
        Some(Take::Either(v)) => End { at: stand(&v[0]), portal: Some(v[0]) },
        _ => End { at: [point[0] as f64 + 0.5, point[1] as f64, point[2] as f64 + 0.5], portal: None },
    }
}

/// Which way, as a compass has it: north first, clockwise (north is −z in the game, east +x).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Nw,
}

impl Dir {
    /// The word texts choose by.
    pub fn word(self) -> &'static str {
        ["n", "ne", "e", "se", "s", "sw", "w", "nw"][self as usize]
    }

    fn of(dx: f64, dz: f64) -> Dir {
        let bearing = dx.atan2(-dz).to_degrees().rem_euclid(360.0);
        [Dir::N, Dir::Ne, Dir::E, Dir::Se, Dir::S, Dir::Sw, Dir::W, Dir::Nw][((bearing + 22.5) / 45.0) as usize % 8]
    }
}

/// The road from end `a` to end `b`: straight (without height), which way, the number F3 shows facing that way (its
/// «Facing»: 0 south, −90 east, 90 west, 180 north), how much higher `b` stands; along x and then z, and where `b` is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Road {
    pub length: i64,
    pub dir: Dir,
    pub yaw: i32,
    pub rise: i32,
    pub axes: i64,
    pub to: [i32; 2],
    pub east: bool,
    pub south: bool,
}

impl Road {
    /// F3's number facing back.
    pub fn back(&self) -> i32 {
        if self.yaw <= 0 { self.yaw + 180 } else { self.yaw - 180 }
    }
}

pub fn road(a: [f64; 3], b: [f64; 3]) -> Road {
    let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
    Road {
        length: dx.hypot(dz).round() as i64,
        dir: Dir::of(dx, dz),
        // F3 says north as 180 or −180: the one it shows more often.
        yaw: match (-dx).atan2(dz).to_degrees().round() as i32 {
            -180 => 180,
            y => y,
        },
        rise: (b[1] - a[1]).round() as i32,
        axes: (dx.abs() + dz.abs()).round() as i64,
        to: [b[0].floor() as i32, b[2].floor() as i32],
        east: dx >= 0.0,
        south: dz >= 0.0,
    }
}

/// How far apart two places are, straight and without height (their middles).
pub fn apart(a: &Opening, b: &Opening) -> i64 {
    let (a, b) = (stand(a), stand(b));
    (b[0] - a[0]).hypot(b[2] - a[2]).round() as i64
}

/// How long running `blocks` takes, as said: seconds below two minutes (by tens from one minute), else minutes; whether
/// minutes.
pub fn run(blocks: i64) -> (i64, bool) {
    let secs = blocks as f64 / SPRINT;
    if secs >= 120.0 {
        ((secs / 60.0).round() as i64, true)
    } else if secs >= 60.0 {
        ((secs / 10.0).round() as i64 * 10, false)
    } else {
        (secs.round().max(1.0) as i64, false)
    }
}

/// The two places' ways: whether one's pair does not meet because it gets the other's — its way takes a Nether portal the
/// other place's way takes too, or comes back at the other place.
pub fn crossed(v: [&Verdict; 2], places: [&Opening; 2]) -> [bool; 2] {
    std::array::from_fn(|k| {
        let j = 1 - k;
        let theirs: Vec<Opening> = v[j].there.portals().collect();
        !v[k].meets(places[k]) && (v[k].there.portals().any(|o| theirs.contains(&o)) || v[k].back.iter().any(|(_, l)| l.portals().any(|o| o == *places[j])))
    })
}

/// The square the game looks in for a place's way into the Nether.
fn square(v: &Verdict) -> Area {
    v.there.to.square(REACH[side(true)])
}

/// Whether, both pairs meeting, a place's pair holds only while its Nether portal stands: a portal the other place's way
/// takes (and its own does not) is in the square its own way looks in.
pub fn fragile(v: [&Verdict; 2], places: [&Opening; 2]) -> [bool; 2] {
    let both = v[0].meets(places[0]) && v[1].meets(places[1]);
    std::array::from_fn(|k| both && v[1 - k].there.portals().any(|o| square(v[k]).meets(&o) && !v[k].there.portals().any(|p| p == o)))
}

/// Whether the two places' roads start at one Nether portal: there is no road between them then.
pub fn one_end(e: [&End; 2]) -> bool {
    e[0].portal.is_some() && e[0].portal == e[1].portal
}

/// Where the two squares the game looks in, in the Nether, meet.
pub fn overlap(v: [&Verdict; 2]) -> Option<Area> {
    let (a, b) = (square(v[0]), square(v[1]));
    let lo = [a.lo[0].max(b.lo[0]), a.lo[1].max(b.lo[1])];
    let hi = [a.hi[0].min(b.hi[0]), a.hi[1].min(b.hi[1])];
    (lo[0] <= hi[0] && lo[1] <= hi[1]).then_some(Area { lo, hi })
}

/// Where a place's way meets the world's border: into the Nether (its point is kept at the edge there), or back out of
/// its Nether portal (`portal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    There,
    Back,
}

pub fn edge(place: &Opening, portal: Option<&Opening>, borders: [&Border; 2]) -> Option<Edge> {
    if targets(place, true, borders[1]) != targets(place, true, &Border::WHOLE) {
        Some(Edge::There)
    } else if portal.is_some_and(|q| targets(q, false, borders[0]) != targets(q, false, &Border::WHOLE)) {
        Some(Edge::Back)
    } else {
        None
    }
}

/// Why a place's own Nether portal (to be built) is not what its way takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Passed {
    /// This portal is nearer to the point (by height too: the game measures in all three).
    Nearer(Opening),
    /// It is out of the square the game looks in: the game never finds it.
    Far,
}

pub fn passed_over(v: &Verdict, plan: &Plan) -> Option<Passed> {
    let own = plan.own?;
    if v.there.portals().any(|o| o == own) {
        None
    } else if !square(v).meets(&own) {
        Some(Passed::Far)
    } else {
        v.there.portals().next().map(Passed::Nearer)
    }
}

/// Whether breaking portal `o` would break what place `j`'s pair stands on: its place, its own portal, the portals its way
/// takes.
pub fn holds(v: &Verdict, plan: &Plan, o: &Opening) -> bool {
    *o == plan.place || Some(*o) == plan.own || v.there.portals().any(|p| p == *o)
}

/// The next step to a place's pair (`k`), but not one that breaks what the other place's pair stands on.
pub fn fix(v: [&Verdict; 2], plans: [&Plan; 2], k: usize) -> Option<Fix> {
    let j = 1 - k;
    v[k].fix.filter(|f| !matches!(f, Fix::Break(_, o) if holds(v[j], plans[j], o)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::portal::{self, Axis, Block, Got, Known, judge};
    use std::collections::HashMap;

    fn x(at: [i32; 3]) -> Opening {
        Opening::small(at, Axis::X)
    }

    fn z(lo: [i32; 3], hi: [i32; 3]) -> Opening {
        Opening { axis: Axis::Z, lo, hi }
    }

    /// The portals of NetherTest (orchestra/portals/report.md): A and B in the Overworld, their pairs A' and B'.
    fn nether_test() -> [Opening; 4] {
        [z([-1835, 146, -331], [-1835, 153, -326]), z([470, 82, 2462], [470, 84, 2463]), z([-227, 92, -45], [-227, 94, -44]), z([59, 81, 306], [59, 84, 309])]
    }

    /// What is known of both sides when these portals stand (all their blocks found), and the whole world's border.
    fn known(over: &[Opening], nether: &[Opening]) -> [Known; 2] {
        let mut out: [Known; 2] = Default::default();
        for (k, list) in [over, nether].into_iter().enumerate() {
            let mut chunks: HashMap<(i32, i32), Vec<Block>> = HashMap::new();
            for o in list {
                for b in o.blocks() {
                    chunks.entry((b[0] >> 4, b[2] >> 4)).or_default().push(Block { at: b, axis: o.axis, seen: true });
                }
            }
            out[k].add(Got { chunks: chunks.into_iter().collect(), ..Default::default() });
            out[k].border = Some(Border::WHOLE);
        }
        out
    }

    fn plan(place: Opening, built: bool) -> Plan {
        Plan { nether: false, place, built, own: None, gone: Vec::new() }
    }

    /// Both places judged, each in a world with the other's plan.
    fn both(k: &[Known; 2], p: [&Plan; 2]) -> [Verdict; 2] {
        let known = [&k[0], &k[1]];
        std::array::from_fn(|i| judge(known, p[i], &[p[1 - i]], true).0)
    }

    /// NetherTest's road: the numbers of orchestra/portal-route/spec.md, 3.6, each worked out by hand in
    /// orchestra/portal-route/sketch/rules.py.
    #[test]
    fn the_road_of_nether_test() {
        let [a, b, a1, b1] = nether_test();
        let k = known(&[a, b], &[a1, b1]);
        let (pa, pb) = (plan(a, true), plan(b, true));
        let v = both(&k, [&pa, &pb]);
        assert!(v[0].meets(&a) && v[1].meets(&b), "both pairs meet: {v:?}");
        let w = Border::WHOLE;
        let ends = [end(&v[0].there, portal::middle(&a, true, &w), a.axis.along()), end(&v[1].there, portal::middle(&b, true, &w), b.axis.along())];
        assert_eq!(ends.map(|e| e.portal), [Some(a1), Some(b1)]);
        // A' stands at x −226.5, z −44 (blocks z −45 … −44), y 92; B' at x 59.5, z 308, y 81: 286 east and 352 south.
        assert_eq!(ends.map(|e| e.at), [[-226.5, 92.0, -44.0], [59.5, 81.0, 308.0]]);
        let r = road(ends[0].at, ends[1].at);
        assert_eq!(r, Road { length: 454, dir: Dir::Se, yaw: -39, rise: -11, axes: 638, to: [59, 308], east: true, south: true });
        assert_eq!(r.back(), 141);
        // In the Overworld: A at x −1834.5, z −328; B at x 470.5, z 2463: 2305 and 2791 apart, 3620 straight.
        assert_eq!(apart(&a, &b), 3620);
        assert_eq!((apart(&a, &b) as f64 / r.length as f64).round(), 8.0);
        // 5.612 blocks a second: 454 in 81 s (said by tens: 80), 3620 in 645 s (11 minutes).
        assert!((SPRINT - 5.612).abs() < 0.001, "{SPRINT}");
        assert_eq!((run(454), run(3620), run(15)), ((80, false), (11, true), (3, false)));
        assert_eq!(crossed([&v[0], &v[1]], [&a, &b]), [false, false]);
        assert_eq!((fragile([&v[0], &v[1]], [&a, &b]), overlap([&v[0], &v[1]])), ([false, false], None));
        assert_eq!(edge(&a, ends[0].portal.as_ref(), [&w, &w]), None);
    }

    /// The compass: north is −z, east +x; F3 faces 0 south, −90 east, 90 west, 180 north.
    #[test]
    fn which_way() {
        let at = |dx: f64, dz: f64| {
            let r = road([0.0; 3], [dx, 0.0, dz]);
            (r.dir, r.yaw)
        };
        assert_eq!([at(0.0, -10.0), at(10.0, 0.0), at(0.0, 10.0), at(-10.0, 0.0)], [(Dir::N, 180), (Dir::E, -90), (Dir::S, 0), (Dir::W, 90)]);
        assert_eq!([at(10.0, -10.0).0, at(10.0, 10.0).0, at(-10.0, 10.0).0, at(-10.0, -10.0).0], [Dir::Ne, Dir::Se, Dir::Sw, Dir::Nw]);
        // 22° off north is still north, 23° is north-east.
        assert_eq!((at(4.04, -10.0).0, at(4.25, -10.0).0), (Dir::N, Dir::Ne));
        assert_eq!(road([0.0; 3], [0.0, 0.0, -5.0]).back(), 0);
    }

    /// A second place 136 blocks from A, without a Nether portal: its way takes A' (14 off in x, 22 down, 4 off in z), and
    /// back from A' is A. A portal of its own right at its point (x −213, z −40) is nearer: both pairs meet, though A' is
    /// still in its square — break that portal and the place leads to A' again.
    #[test]
    fn the_places_cross() {
        let [a, b, a1, b1] = nether_test();
        let c = x([-1700, 70, -320]);
        let k = known(&[a, b], &[a1, b1]);
        let (pa, pc) = (plan(a, true), plan(c, false));
        let v = both(&k, [&pa, &pc]);
        assert_eq!(v[1].there.only(), Some(&Take::Portal(a1)), "{:?}", v[1].there);
        assert_eq!(crossed([&v[0], &v[1]], [&a, &c]), [false, true]);
        // Not «it holds while a portal stands»: place 2 has none of its own, and its pair does not meet.
        assert_eq!(fragile([&v[0], &v[1]], [&a, &c]), [false, false]);
        let w = Border::WHOLE;
        let e = [end(&v[0].there, portal::middle(&a, true, &w), a.axis.along()), end(&v[1].there, portal::middle(&c, true, &w), c.axis.along())];
        assert!(one_end([&e[0], &e[1]]), "both start at A': no road between them");
        let own = x([-213, 70, -40]);
        assert_eq!(fix([&v[0], &v[1]], [&pa, &pc], 1), Some(Fix::Build(own)));
        let pc = Plan { own: Some(own), ..pc };
        let v = both(&k, [&pa, &pc]);
        assert!(v[0].meets(&a) && v[1].meets(&c), "{v:?}");
        assert_eq!(crossed([&v[0], &v[1]], [&a, &c]), [false, false]);
        assert_eq!(fragile([&v[0], &v[1]], [&a, &c]), [false, true]);
        // The squares: x −246 … −214 round A's point (−230), x −229 … −197 round the new one; z −57 … −25 and −56 … −24.
        assert_eq!(overlap([&v[0], &v[1]]), Some(Area { lo: [-229, -56], hi: [-214, -25] }));
    }

    /// Own Nether portals the game may pass over. A stands high (146): an own portal at its point at y 100 is nearer than
    /// A' (y 92 … 94), and its way takes it. B's own portal 9 blocks east of its point is farther than B' (at the point):
    /// the game passes over it, the pair still meets — B' is to be broken, which A's way does not stand on; then B's way
    /// takes its own. One 170 blocks off is out of the square: breaking B' would not help.
    #[test]
    fn own_portals_passed_over() {
        let [a, b, a1, b1] = nether_test();
        let k = known(&[a, b], &[a1, b1]);
        let [px, _, pz] = portal::middle(&a, true, &Border::WHOLE);
        let (own_a, own_b) = (Opening::small([px, 100, pz], a.axis), x([68, 82, 308]));
        let (pa, pb) = (Plan { own: Some(own_a), ..plan(a, true) }, Plan { own: Some(own_b), ..plan(b, true) });
        let v = both(&k, [&pa, &pb]);
        assert!(v[0].meets(&a) && v[1].meets(&b), "{v:?}");
        assert_eq!([v[0].there.only(), v[1].there.only()], [Some(&Take::Portal(own_a)), Some(&Take::Portal(b1))]);
        assert_eq!((passed_over(&v[0], &pa), passed_over(&v[1], &pb)), (None, Some(Passed::Nearer(b1))));
        // An own portal 170 blocks off the point is not in the square at all: breaking B' would not help.
        let far = Plan { own: Some(x([-63, 82, 212])), ..plan(b, true) };
        assert_eq!(passed_over(&both(&k, [&pa, &far])[1], &far), Some(Passed::Far));
        assert!(!holds(&v[0], &pa, &b1));
        let pb = Plan { gone: vec![(true, b1)], ..pb };
        let v = both(&k, [&pa, &pb]);
        assert!(v[0].meets(&a) && v[1].meets(&b));
        assert_eq!(v[1].there.only(), Some(&Take::Portal(own_b)));
        // A step that would break what the other place stands on is not offered: breaking A' to help C.
        let c = x([-1700, 70, -320]);
        let (pa, pc) = (plan(a, true), plan(c, true));
        let mut v = both(&known(&[a, b, c], &[a1, b1]), [&pa, &pc]);
        v[1].fix = Some(Fix::Break(true, a1));
        assert_eq!(fix([&v[0], &v[1]], [&pa, &pc], 1), None);
    }

    /// The border: a Nether portal past a 2000-wide border ÷ 8 (x 130 > 125) leads back to the edge (x 999), not to
    /// the place.
    #[test]
    fn the_world_border() {
        let b = Border::new([0.0, 0.0], 2000.0);
        let place = x([950, 70, 300]);
        assert_eq!(edge(&place, Some(&x([118, 70, 37])), [&b, &b]), None);
        assert_eq!(edge(&place, Some(&x([130, 70, 37])), [&b, &b]), Some(Edge::Back));
        assert_eq!(targets(&x([130, 70, 37]), false, &b).lo[0], 999);
        // A place whose point is past the Nether's own border: kept at its edge.
        let small = Border::new([0.0, 0.0], 200.0);
        assert_eq!(edge(&place, None, [&b, &small]), Some(Edge::There));
    }
}
