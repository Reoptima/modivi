//! The flight to a place asked for — found, chosen in a list, a player, a sign clicked: up from where one is, round to the way
//! there, over the land, and down to the place. The land there is made from the start of the flight and takes the old one's
//! place in its middle; when it is not ready yet, the flight waits there. A place very far away is flown to at both ends
//! only, haze between them hiding what is left out. With less motion one is there at once.

use super::{Cam, LOOK, Open, looking};
use eframe::egui::{Color32, Rect};

/// Nearer than this the camera just glides (blocks).
pub(super) const NEAR: f32 = 24.0;
/// How much of a long way is flown at each of its ends (blocks): over the land, and under a roof, where the rest goes through
/// the rock.
const LEG: f32 = 1300.0;
const INSIDE: f32 = 12.0;
/// How high over the straight line the flight goes at its top, for a block of the way, and at most.
const RISE: f32 = 0.2;
const TOP: f32 = 190.0;
/// How much wider all looks in the middle: the feeling of speed.
const WIDE: f32 = 0.16;
/// How far before a place it ends, and how far over it (blocks).
pub(super) const SEEN: (f32, f32) = (30.0, 16.0);
/// No nearer to the land than this on the way (blocks).
const CLEAR: f32 = 5.0;

/// Where the eyes are and which way they look.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    at: [f32; 3],
    yaw: f32,
    pitch: f32,
}

impl Look {
    fn of(c: &Cam) -> Look {
        Look { at: c.eye(), yaw: c.yaw, pitch: c.pitch }
    }
}

/// A flight under way.
pub(super) struct Travel {
    from: Look,
    to: Look,
    goal: Cam,
    secs: f32,
    gone: f32,    // 0..1
    clear: f32,   // how much higher than its own line it is kept by the land under it
    waits: bool,  // in the middle, for the land there
    open: Option<[f32; 2]>, // the place's height was not known: it ends over the land there
    thing: Option<[f32; 3]>, // it is for a thing there: it ends where that is seen from
    aimed: bool,             // it does so
    inside: bool,           // under a roof: through the rock, not over the land
}

/// The way round to `to` that is nearest to `from`.
fn nearest(from: f32, to: f32) -> f32 {
    use std::f32::consts::TAU;
    from + (to - from + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// The yaw that looks from `a` to `b` over the ground.
pub(super) fn heading(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).atan2(a[2] - b[2])
}

impl Travel {
    /// To `goal` from where the camera is (`cam`); `open`: the place it is for, where its height is not known. None: no time for
    /// it (less motion).
    pub(super) fn to(cam: &Cam, goal: Cam, open: Option<[f32; 2]>, inside: bool) -> Option<Travel> {
        let t = Travel::new(cam, goal, open, inside);
        let secs = crate::ui::anim(t.secs);
        (secs > 0.0).then_some(Travel { secs, ..t })
    }

    fn new(cam: &Cam, goal: Cam, open: Option<[f32; 2]>, inside: bool) -> Travel {
        let (from, to) = (Look::of(cam), Look::of(&goal));
        let d = (to.at[0] - from.at[0]).hypot(to.at[2] - from.at[2]);
        let secs = (0.9 + 0.55 * (1.0 + d / 80.0).ln()).min(4.2);
        Travel { from, to, goal, secs, gone: 0.0, clear: 0.0, waits: false, open, thing: None, aimed: false, inside }
    }

    /// For a thing there.
    pub(super) fn at_thing(self, at: [f32; 3]) -> Travel {
        Travel { thing: Some(at), ..self }
    }

    /// Another goal of the same place (its land's height is known now).
    pub(super) fn aim(&mut self, goal: Cam) {
        (self.to, self.goal) = (Look::of(&goal), goal);
    }

    fn far(&self) -> f32 {
        (self.to.at[0] - self.from.at[0]).hypot(self.to.at[2] - self.from.at[2])
    }

    /// How much of the way is flown at each of its ends.
    fn leg(&self) -> f32 {
        if self.inside { INSIDE } else { LEG }
    }

    /// Past its middle: the land there may take the old one's place.
    pub(super) fn over(&self) -> bool {
        self.gone >= 0.5
    }

    /// Goes on for `dt` seconds; `there`: the land of the goal is shown, the flight need not wait in its middle.
    fn go(&mut self, dt: f32, there: bool) {
        let before = self.gone;
        self.gone = (self.gone + dt / self.secs).min(1.0);
        self.waits = before <= 0.5 && self.gone >= 0.5 && !there;
        if self.waits {
            self.gone = 0.5;
        }
    }

    /// Where the eyes are now, before the land under them lifts them.
    fn look(&self) -> Look {
        let (p, t) = (self.gone, smooth(self.gone));
        let d = self.far();
        // A long way: its two ends, the first up to the middle of the flight, the second from there.
        let part = if d > self.leg() * 2.0 {
            let leg = self.leg() / d;
            if p < 0.5 { t * 2.0 * leg } else { 1.0 - (1.0 - t) * 2.0 * leg }
        } else {
            t
        };
        let up = if self.inside { 0.0 } else { (d * RISE).min(TOP) * (std::f32::consts::PI * t).sin() };
        let m = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let at = [m(self.from.at[0], self.to.at[0], part), m(self.from.at[1], self.to.at[1], t) + up, m(self.from.at[2], self.to.at[2], part)];
        let way = nearest(self.from.yaw, heading(self.from.at, self.to.at));
        let last = nearest(way, self.to.yaw);
        let yaw = m(m(self.from.yaw, way, smooth(p / 0.4)), last, smooth((p - 0.65) / 0.35));
        let pitch = m(m(self.from.pitch, 0.32, smooth(p / 0.45)), self.to.pitch, smooth((p - 0.55) / 0.45));
        Look { at, yaw, pitch }
    }

    /// How much wider all looks: less than 1.
    pub(super) fn zoom(&self) -> f32 {
        1.0 - WIDE * (std::f32::consts::PI * self.gone).sin().powi(2)
    }

    /// How thick the haze is that hides what is left out of a long way.
    fn haze(&self) -> f32 {
        if self.far() <= self.leg() * 2.0 && !self.waits {
            return 0.0;
        }
        // Under a roof the rock comes near at once: hidden earlier.
        smooth((if self.inside { 1.6 } else { 1.0 }) - (self.gone - 0.5).abs() / if self.inside { 0.22 } else { 0.14 })
    }

    /// The haze over the view.
    pub(super) fn paint(&self, p: &eframe::egui::Painter, rect: Rect, air: Color32) {
        let k = self.haze();
        if k > 0.0 {
            p.rect_filled(rect, 0.0, air.gamma_multiply(k));
        }
    }
}

/// The flight goes on: the camera where it is now; false once it is there.
pub(super) fn step(o: &mut Open, dt: f32) -> bool {
    let Some(mut t) = o.travel.take() else { return false };
    let chunk = ((t.goal.at[0].floor() as i32) >> 4, (t.goal.at[2].floor() as i32) >> 4);
    let there = (chunk.0 - o.at.0).abs() < o.n / 2 && (chunk.1 - o.at.1).abs() < o.n / 2;
    t.go(dt, there);
    if t.over() && there {
        settle(o, &mut t);
    }
    if t.gone >= 1.0 {
        arrive(o, t.goal);
        return false;
    }
    let mut l = t.look();
    // Over the land on the way, rising to it smoothly; at its ends as the places themselves are.
    let ends = smooth(t.gone.min(1.0 - t.gone) / 0.2);
    let need = if t.inside { 0.0 } else { super::land(o, l.at).map_or(0.0, |y| (y + CLEAR - l.at[1]).max(0.0)) * ends };
    t.clear += (need - t.clear) * (1.0 - (-dt * if need > t.clear { 9.0 } else { 3.0 }).exp());
    l.at[1] += t.clear;
    o.cam = looking(l.at, l.yaw, l.pitch);
    debug_assert!(o.cam.dist == LOOK);
    o.travel = Some(t);
    true
}

/// The land there is known: in flight the goal is over it — over the place by a few blocks, and never in a hill before it.
fn settle(o: &Open, t: &mut Travel) {
    if o.fly.is_none() {
        return;
    }
    if let Some(at) = t.thing.take() {
        t.aim(super::moves::spot(o, t.from.at, at));
        (t.open, t.aimed) = (None, true);
        return;
    }
    if t.open.is_none() && t.aimed {
        return;
    }
    let e = t.goal.eye();
    if t.inside {
        // As far back from the place as the cave it is in goes.
        let Some(p) = t.open.take() else { return };
        let Some(s) = o.shape.as_ref() else { return };
        let Some(floor) = super::land(o, [p[0], t.from.at[1], p[1]]) else { return };
        let from = [p[0], floor + 1.7, p[1]];
        let d = [e[0] - p[0], SEEN.1 * 0.5, e[2] - p[1]];
        let free = |k: f32| {
            let b = [0, 1, 2].map(|i| (from[i] + d[i] * k - s.origin[i]).floor() as i32);
            !s.room.hard(b)
        };
        let k = (1..=24).map(|n| n as f32 / 24.0).take_while(|k| free(*k)).last().unwrap_or(0.0) * 0.9;
        t.aim(looking([from[0] + d[0] * k, from[1] + d[1] * k, from[2] + d[2] * k], t.goal.yaw, t.goal.pitch));
        return;
    }
    let mut y = e[1];
    if let Some(p) = t.open.take()
        && let Some(land) = super::land(o, [p[0], 0.0, p[1]])
    {
        y = land + SEEN.1;
    }
    if let Some(land) = super::land(o, e) {
        y = y.max(land + 2.5);
    }
    if y != e[1] {
        t.aim(looking([e[0], y, e[2]], t.goal.yaw, t.goal.pitch));
    }
}

/// At the goal: the camera there, the body too.
fn arrive(o: &mut Open, goal: Cam) {
    (o.cam, o.from, o.goal) = (goal, goal, goal);
    let e = goal.eye();
    o.eye_was = e;
    if let Some(f) = o.fly.as_mut()
        && let Some(b) = f.body.as_mut()
    {
        (b.feet, b.speed, f.soars) = ([e[0], e[1] - crate::world::room::EYES, e[2]], [0.0; 3], true);
    }
}

/// There at once.
pub(super) fn end(o: &mut Open) -> bool {
    let Some(t) = o.travel.take() else { return false };
    arrive(o, t.goal);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cam(at: [f32; 3], yaw: f32) -> Cam {
        looking(at, yaw, 0.2)
    }

    /// From its start to its end, over the straight line between, looking the way it goes in the middle; a very long way
    /// is flown at its ends only; it waits in the middle for the land there.
    #[test]
    fn a_flight() {
        let mut t = Travel::new(&cam([0.0, 70.0, 0.0], 0.0), cam([800.0, 80.0, 0.0], 3.0), None, false);
        let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 0.1);
        assert!(near(t.look().at, [0.0, 70.0, 0.0]) && !t.over());
        t.go(t.secs * 0.5, true);
        let l = t.look();
        assert!(l.at[1] > 200.0 && (l.at[0] - 400.0).abs() < 1.0 && t.over() && t.zoom() < 0.9);
        // East: forward is (−sin, −cos) of the yaw.
        assert!((l.yaw.sin() + 1.0).abs() < 1e-3, "{}", l.yaw);
        t.go(t.secs, true);
        assert!(near(t.look().at, [800.0, 80.0, 0.0]) && t.haze() == 0.0);
        let mut far = Travel::new(&cam([0.0, 70.0, 0.0], 0.0), cam([9000.0, 70.0, 0.0], 0.0), None, false);
        far.go(far.secs * 0.499, true);
        assert!((far.look().at[0] - LEG).abs() < 20.0, "{:?}", far.look());
        far.go(far.secs * 0.2, false);
        assert!(far.gone == 0.5 && far.waits && far.haze() > 0.9);
        far.go(far.secs * 0.01, true);
        assert!((far.look().at[0] - (9000.0 - LEG)).abs() < 60.0);
        // Under a roof: no rise, the rock between hidden.
        let mut t = Travel::new(&cam([0.0, 70.0, 0.0], 0.0), cam([400.0, 40.0, 0.0], 0.0), None, true);
        t.go(t.secs * 0.45, true);
        assert!(t.haze() > 0.99 && t.look().at[0] <= INSIDE && t.look().at[1] <= 70.0, "{:?}", t.look());
        t.go(t.secs, true);
        assert!(near(t.look().at, [400.0, 40.0, 0.0]) && t.haze() == 0.0);
        assert!((nearest(3.0, -3.0) - 3.283).abs() < 0.01);
    }
}
