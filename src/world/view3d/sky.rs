//! The time of day over the view: the sky's colours, the light it gives, where the sun and the moon are.

use crate::os::Day;
use std::f32::consts::TAU;

/// The time shown: as it was always lit here (full light, no sun), as the world itself has it, or chosen (the game's ticks:
/// 0 — sunrise, 6000 — noon, 12000 — sunset, 18000 — midnight).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hour {
    Plain,
    World,
    At(u16),
}

impl Hour {
    /// As kept in the settings: a number, under zero for those that are not a time.
    pub(super) fn of(v: i64) -> Hour {
        match v {
            -2 => Hour::World,
            0..24000 => Hour::At(v as u16),
            _ => Hour::Plain,
        }
    }

    pub(super) fn kept(self) -> i64 {
        match self {
            Hour::Plain => -1,
            Hour::World => -2,
            Hour::At(t) => t as i64,
        }
    }

    /// The time, where there is one: `world` as the world itself has it.
    pub(super) fn ticks(self, world: Option<u16>) -> Option<f32> {
        match self {
            Hour::Plain => None,
            Hour::World => world.map(|t| t as f32),
            Hour::At(t) => Some(t as f32),
        }
    }
}

/// How far the sun's way leans to the south: shadows are never straight along the blocks.
const LEAN: f32 = 0.42;

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

fn step(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The sun's way at a time: from where it shines.
pub(super) fn sun(ticks: f32) -> [f32; 3] {
    let (s, c) = (ticks / 24000.0 * TAU).sin_cos();
    [c, s * LEAN.cos(), s * LEAN.sin()]
}

/// The sky's colours above and at the horizon, and the light, at a time (none: plainly lit). `day`: the colours by day; `least`:
/// how bright it is with no light at all; `sky`: whether there is one (the Nether and the End have none); `grey`: how much
/// clouds cover it.
pub(super) fn at(ticks: Option<f32>, day: [[f32; 3]; 2], least: f32, grey: f32) -> ([[f32; 3]; 2], Day) {
    let axis = [0.0, -LEAN.sin(), LEAN.cos()];
    let dull = |c: [f32; 3], k: f32| {
        let l = c[0] * 0.3 + c[1] * 0.55 + c[2] * 0.15;
        mix(c, [l * 0.92, l * 0.96, l], k)
    };
    let Some(t) = ticks else {
        let d = Day { tone: [1.0; 3], light: 1.0 - 0.25 * grey, least, sun: sun(4200.0), axis, glow: [0.0; 4], bodies: [0.0; 3] };
        return (day.map(|c| dull(c, grey * 0.9).map(|v| v * (1.0 - 0.28 * grey))), d);
    };
    let dir = sun(t);
    let h = dir[1];
    let up = step(-0.24, 0.20, h);
    // Where the sun is low.
    let low = (-(h / 0.17).powi(2)).exp() * step(-0.32, -0.05, h) * (1.0 - 0.8 * grey);
    let top = mix(mix([0.008, 0.013, 0.035], day[0], up), [0.22, 0.28, 0.50], low * 0.55);
    let back = mix(mix([0.045, 0.058, 0.11], day[1], up), [0.90, 0.56, 0.38], low * 0.62);
    let tone = mix(mix([0.60, 0.71, 1.0], [1.0, 1.0, 1.0], up), [1.0, 0.80, 0.60], low * 0.85);
    let dim = 1.0 - 0.28 * grey;
    let light = (0.56 + 0.44 * up) * (1.0 - 0.25 * grey);
    let clear = 1.0 - grey;
    let d = Day {
        tone,
        light,
        least: least * (0.56 + 0.44 * up),
        sun: dir,
        axis,
        glow: [1.0, 0.46, 0.16, low * 0.85],
        bodies: [step(-0.12, -0.02, h) * clear, step(0.12, 0.0, h) * clear, step(0.06, -0.22, h) * clear],
    };
    ([top, back].map(|c| dull(c, grey * 0.9).map(|v| v * dim)), d)
}

/// The sky as it is seen: the time and the weather chosen are come to, not jumped to.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Seen {
    ticks: Option<f32>,
    at: f64,         // when it was looked at last
    way: [f32; 3],   // half the way to what is wanted: it starts as gently as it ends
    falls: [f32; 3], // how much the sky is covered, how it rains, how it snows
    wet: f32,
}

impl Seen {
    /// A moment on (`now`, seconds): to the time `ticks` and the weather `falls` (none: a look without any), at once where there is
    /// no motion (`still`). Whether it is on its way.
    pub(super) fn step(&mut self, now: f64, ticks: Option<f32>, falls: Option<[f32; 3]>, still: bool) -> bool {
        let none = falls.is_none();
        let dt = (now - self.at).clamp(0.0, 0.1) as f32;
        self.at = now;
        let by = |secs: f32| 1.0 - (-dt / secs).exp();
        self.ticks = match (self.ticks, ticks) {
            (Some(a), Some(b)) => {
                let d = (b - a + 36000.0).rem_euclid(24000.0) - 12000.0; // the nearer way round the day
                Some(if still || d.abs() < 3.0 { b } else { (a + d * by(0.14)).rem_euclid(24000.0) })
            }
            _ => ticks,
        };
        // Clouds before the rain and after it.
        let falls @ [grey, rain, snow] = falls.unwrap_or_default();
        let come = step(0.35, 0.8, self.falls[0]);
        let want = [grey.max(0.95 * self.falls[1].max(self.falls[2])), rain * come, snow * come];
        for (k, want) in want.into_iter().enumerate() {
            self.way[k] += (want - self.way[k]) * by(0.5);
            self.falls[k] += (self.way[k] - self.falls[k]) * by(0.5);
        }
        self.wet += (self.falls[1] - self.wet) * by(1.6);
        let near = |a: f32, b: f32| (a - b).abs() < 0.003;
        let there = still || none || ((0..3).all(|k| near(falls[k], self.falls[k])) && near(rain, self.wet));
        if there {
            (self.way, self.falls, self.wet) = (falls, falls, rain);
        }
        !there || self.ticks != ticks
    }

    pub(super) fn ticks(&self) -> Option<f32> {
        self.ticks
    }

    pub(super) fn falls(&self) -> [f32; 3] {
        self.falls
    }

    pub(super) fn wet(&self) -> f32 {
        self.wet
    }
}

/// The moon is across from the sun: whichever is up shines on the land, and how strongly its shadows fall.
pub(super) fn shines(d: &Day) -> ([f32; 3], f32) {
    let h = d.sun[1];
    if h > -0.02 { (d.sun, step(-0.02, 0.10, h)) } else { (d.sun.map(|v| -v), step(0.02, 0.14, -h) * 0.55) }
}

/// The time in words: hours and minutes, as a clock by the game's day.
pub(super) fn clock(ticks: u16) -> String {
    let m = (ticks as u32 + 6000) % 24000 * 60 / 1000;
    format!("{}:{:02}", m / 60, m % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day() {
        assert!((sun(6000.0)[1] - LEAN.cos()).abs() < 1e-4 && sun(0.0)[0] > 0.99 && sun(12000.0)[0] < -0.99);
        let blue = [[0.4, 0.6, 1.0], [0.7, 0.8, 1.0]];
        let ((noon, d), (night, n)) = (at(Some(6000.0), blue, 0.5, 0.0), at(Some(18000.0), blue, 0.5, 0.0));
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        assert!(noon.as_flattened().iter().zip(blue.as_flattened()).all(|(a, b)| near(*a, *b)) && near(d.light, 1.0) && d.bodies == [1.0, 0.0, 0.0], "{noon:?} {d:?}");
        assert!(night[0][2] < 0.1 && n.light < 0.6 && n.least < 0.3 && n.bodies == [0.0, 1.0, 1.0]);
        let (plain, p) = at(None, blue, 0.5, 0.0);
        assert!(plain == blue && (p.light, p.least, p.tone, p.bodies) == (1.0, 0.5, [1.0; 3], [0.0; 3]));
        let (_, e) = at(Some(11700.0), blue, 0.5, 0.0);
        assert!(e.glow[3] > 0.5 && e.tone[2] < e.tone[0]);
        assert!(shines(&n).0[1] > 0.0 && shines(&d).1 == 1.0);
        assert_eq!([clock(0), clock(6000), clock(18500)], ["6:00", "12:00", "0:30"]);
        for h in [Hour::Plain, Hour::World, Hour::At(12345)] {
            assert_eq!(Hour::of(h.kept()), h);
        }
    }
    /// Rain comes after the clouds, in a few seconds, and goes before them; the day goes by its nearer way, past midnight.
    #[test]
    fn come_to() {
        // How long till the k-th of the weather is past a value.
        let till = |s: &mut Seen, falls: [f32; 3], k: usize, past: f32| {
            let up = s.falls()[k] < past;
            (1..1000).find(|_| {
                s.step(s.at + 0.02, Some(6000.0), Some(falls), false);
                (s.falls()[k] > past) == up
            }).map(|n| n as f32 * 0.02)
        };
        let mut s = Seen::default();
        let rain = [0.95, 1.0, 0.0];
        let (clouds, rains) = (till(&mut s, rain, 0, 0.6).unwrap(), till(&mut s, rain, 1, 0.9).unwrap());
        assert!(clouds > 0.4 && rains > 0.5 && clouds + rains < 5.0, "{clouds} {rains}");
        let (dry, clear) = (till(&mut s, [0.0; 3], 1, 0.1).unwrap(), till(&mut s, [0.0; 3], 0, 0.1).unwrap());
        assert!(dry > 0.5 && clear > 0.5 && dry + clear < 6.0, "{dry} {clear}");
        s.step(s.at, Some(6000.0), None, true);
        for _ in 0..4 {
            s.step(s.at + 0.02, Some(23000.0), None, false);
        }
        assert!(s.ticks().is_some_and(|t| t < 6000.0), "{s:?}");
        assert!(!s.step(s.at, Some(12000.0), Some(rain), true) && s.ticks() == Some(12000.0) && s.falls() == rain && s.wet() == 1.0);
    }
}
