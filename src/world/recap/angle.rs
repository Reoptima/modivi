//! How a place is looked at for the picture: from eight sides, near and far, low and high. What is not in rock and sees the
//! place is rated by what is in the frame, first by rays through the square's blocks (cheap), then by a small picture of the
//! best of each side. Only the part of the frame the words leave free is rated, and the place stands there, right of the
//! title. The hour goes with the side: by day, or as the sun rises or sets where that is in the frame or lights the place.

use super::super::room::Room;
use super::super::solid::Cam;
use super::super::view3d::still::sun;
use std::f32::consts::TAU;

/// The picture's width by its height.
pub const ASPECT: f32 = 16.0 / 9.0;
/// Where the place stands in the frame: across and up, −1 to 1.
const STANDS: [f32; 2] = [0.26, 0.10];
/// Half the camera's angle of view (`Cam::ray`), its tangent.
const HALF: f32 = 0.466_307_66;

/// The hours of a picture, in the game's ticks.
pub const DAWN: f32 = 450.0;
pub const MORNING: f32 = 3000.0;
pub const NOON: f32 = 9300.0; // the afternoon
pub const DUSK: f32 = 11_550.0;
pub const NIGHT: f32 = 18_000.0;

/// A frame with less than this in it but water, lava and flat land is empty.
const EMPTY: f32 = 0.04;

/// A way to look at the place, and how good it is by its rays.
#[derive(Clone, Debug, PartialEq)]
pub struct Angle {
    pub cam: Cam,
    pub side: usize, // of the eight
    pub score: f32,
    pub things: f32,     // how much of the free part is neither sky nor flat
    pub day: f32,        // the hour of the day that lights this side
    pub low: Vec<f32>,   // the hours of a low sun that suit it
    pub under: bool,     // in a cave, or under the Nether's roof
}

/// Where a place is looked at (its height found, if it was not known), and whether it is in a cave.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub at: [f32; 3],
    pub under: bool,
}

/// Whether the words leave this part of the frame free: `x` from the left, `y` from the top, 0 to 1. The title is at the top
/// left, the number of achievements at the top right, their row and the numbers' at the bottom.
fn free(x: f32, y: f32) -> bool {
    (0.02..0.66).contains(&y) && (x > 0.4 || y > 0.3) && !(x > 0.72 && y < 0.18)
}

/// Full marks between `lo` and `hi`, none past `soft` outside of them.
fn within(v: f32, lo: f32, hi: f32, soft: f32) -> f32 {
    (1.0 - (lo - v).max(v - hi).max(0.0) / soft).clamp(0.0, 1.0)
}

/// What is looked at of a place `at` (in the world; its height NaN: not known) in the box `room` with its corner at `origin`.
/// `roofed`: the Nether, where there is no sky.
pub fn aim(room: &Room, origin: [f32; 3], at: [f32; 3], roofed: bool) -> Aim {
    let (x, z) = ((at[0] - origin[0]).floor() as i32, (at[2] - origin[2]).floor() as i32);
    // The ground of a column: not leaves; of a sea, its water's top.
    let ground = |x: i32, z: i32| {
        let mut y = room.roof(x, z)?;
        while room.wet([x, y + 1, z]) {
            y += 1;
        }
        Some(y)
    };
    let middle = |step: i32| {
        let mut all: Vec<i32> = (-2..=2).flat_map(|i| (-2..=2).map(move |j| (x + i * step, z + j * step))).filter_map(|(x, z)| ground(x, z)).collect();
        all.sort_unstable();
        all.get(all.len() / 2).copied()
    };
    let y = if !at[1].is_nan() {
        at[1] - origin[1]
    } else if roofed {
        room.floor([x, 33 - origin[1] as i32, z]).unwrap_or(40 - origin[1] as i32) as f32
    } else {
        middle(3).unwrap_or(0) as f32 + 1.0
    };
    // In a cave: far under the land around, not only under a high roof.
    let under = roofed || middle(10).is_some_and(|land| land as f32 > y + 9.0);
    Aim { at: [at[0], y + origin[1] + 1.5, at[2]], under }
}

/// The best way from each side that has one, the best first; those with nothing in the frame are left out.
pub fn angles(room: &Room, origin: [f32; 3], aim: Aim) -> Vec<Angle> {
    let place = [0, 1, 2].map(|k| aim.at[k] - origin[k]);
    let ways: &[f32] = if aim.under { &[6.0, 9.0, 14.0, 22.0, 32.0] } else { &[13.0, 18.0, 26.0, 36.0, 50.0, 70.0, 95.0] };
    let side = |side: usize| {
        let all = ways.iter().flat_map(|&dist| [0.07f32, 0.16, 0.30, 0.46, 0.65, 0.85].map(|pitch| (dist, pitch)));
        all.filter_map(|(dist, pitch)| rate(room, Cam { yaw: side as f32 / 8.0 * TAU + 0.2, pitch, dist, at: place }, side, aim.under)).max_by(|a, b| a.score.total_cmp(&b.score))
    };
    let mut out: Vec<Angle> = (0..8).filter_map(side).filter(|a| a.things >= EMPTY).collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    for a in &mut out {
        a.cam.at = [0, 1, 2].map(|k| a.cam.at[k] + origin[k]);
    }
    out
}

/// The camera moved aside so that the place it looks at stands where the words leave room for it.
fn aside(cam: Cam) -> Cam {
    let [right, up] = cam.sight();
    let (x, y) = (STANDS[0] * HALF * ASPECT * cam.dist, STANDS[1] * HALF * cam.dist);
    Cam { at: [0, 1, 2].map(|k| cam.at[k] - right[k] * x - up[k] * y), ..cam }
}

/// A way by its rays (in the box's blocks); none where the eye is in rock or right by it, or does not see the place.
fn rate(room: &Room, look: Cam, side: usize, under: bool) -> Option<Angle> {
    let (place, cam) = (look.at, aside(look));
    let eye = cam.eye();
    let b = eye.map(|v| v.floor() as i32);
    let close = (-1..=1).any(|x| (-1..=1).any(|y| (-1..=1).any(|z| room.hard([b[0] + x, b[1] + y, b[2] + z]))));
    if close || !room.over(eye[0], eye[2]) || room.water(eye).is_some() || (!under && room.top(b[0], b[2]).is_some_and(|t| b[1] < t + 2)) {
        return None;
    }
    // How much of what is round the place is seen: a ray may end a few blocks before it (a house's wall), but leaves there
    // are not the house.
    let mut seen = 0.0;
    for (x, y, z) in (-1..=1).flat_map(|x| (0..=2).flat_map(move |y| (-1..=1).map(move |z| (x, y, z)))) {
        let to = [place[0] + x as f32 * 3.0, place[1] + y as f32 * 2.0, place[2] + z as f32 * 3.0];
        let d = [0, 1, 2].map(|k| to[k] - eye[k]);
        let far = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        seen += match room.hit_past(eye, d.map(|v| v / far), far, &|_| false) {
            Some(h) if h.2 <= far - 4.5 => 0.0,
            Some(h) if room.sheer(h.0) => 0.3,
            _ => 1.0,
        };
    }
    seen /= 27.0;
    if seen < 0.3 {
        return None;
    }
    let (mut all, mut sky, mut near, mut far) = (0.0f32, 0, 0, Vec::new());
    let mut tops: Vec<i32> = Vec::new(); // the heights of the flat land seen
    let mut things = 0;
    let (w, h) = (32, 18);
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let (u, v) = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32);
        let way = cam.ray([u * 2.0 - 1.0, 1.0 - v * 2.0], ASPECT, 1.0).1;
        let hit = room.seen(eye, way, 300.0);
        near += i32::from(hit.is_some_and(|h| h.2 < 5.0));
        if !free(u, v) {
            continue;
        }
        all += 1.0;
        match hit {
            Some((b, face, d)) => {
                far.push(d.max(1.0).ln());
                if room.wet(b) {
                } else if face == 0 {
                    tops.push(b[1]);
                } else {
                    things += 1;
                }
            }
            None if way[1] > 0.0 => sky += 1,
            None => far.push(6.0),
        }
    }
    // Flat land is at the height most of it is at; steps up and down from it are something to look at.
    tops.sort_unstable();
    let flat = tops.chunk_by(|a, b| a == b).map(<[i32]>::len).max().unwrap_or(0);
    let things = (things + tops.len() - flat) as f32 / all;
    let (sky, near) = (sky as f32 / all, near as f32 / (w * h) as f32);
    let mean = far.iter().sum::<f32>() / far.len().max(1) as f32;
    let deep = (far.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / far.len().max(1) as f32).sqrt();
    let open = if under { within(mean, 2.4, 9.0, 1.2) } else { within(sky, 0.25, 0.5, 0.25) };
    let score = seen * 0.34 + open * 0.24 + within(things, 0.14, 1.0, 0.14) * 0.20 + within(deep, 0.6, 9.0, 0.6) * 0.12 + within(cam.dist, 16.0, 36.0, 40.0) * 0.10 - near * 1.6;
    // The hours: which half of the day has the sun behind the eyes, and whether a low sun suits this side.
    let ahead = [0, 1, 2].map(|k| (place[k] - eye[k]) / look.dist);
    let behind = |t: f32| {
        let s = sun(t);
        -(s[0] * ahead[0] + s[2] * ahead[2]) / (s[0].hypot(s[2]) * ahead[0].hypot(ahead[2])).max(1e-3)
    };
    let day = if behind(MORNING) >= behind(NOON) { MORNING } else { NOON };
    let low = if under { Vec::new() } else { [DAWN, DUSK].into_iter().filter(|&t| framed(room, &cam, eye, t) || behind(t) > 0.6 && lit(room, place, t)).collect() };
    Some(Angle { cam, side, score, things, day, low, under })
}

/// Whether the sun of that hour is in the free part of the frame with nothing before it.
fn framed(room: &Room, cam: &Cam, eye: [f32; 3], hour: f32) -> bool {
    let (s, [right, up]) = (sun(hour), cam.sight());
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let f = [0, 1, 2].map(|k| (cam.at[k] - eye[k]) / cam.dist);
    let z = dot(s, f);
    if z < 0.1 {
        return false;
    }
    let (x, y) = (dot(s, right) / z / HALF / ASPECT, dot(s, up) / z / HALF);
    free((x + 1.0) / 2.0, (1.0 - y) / 2.0) && room.hit_past(eye, s, 300.0, &|_| false).is_none()
}

/// Whether the sun of that hour shines on the place.
fn lit(room: &Room, place: [f32; 3], hour: f32) -> bool {
    [3.0, 6.0].iter().any(|up| room.hit_past([place[0], place[1] + up, place[2]], sun(hour), 160.0, &|_| false).is_none())
}

/// How good a small picture is (RGBA), 0 to 1, by its free part: neither black nor burnt out, with light and shade, with
/// colours that differ, without big even spots under the sky.
pub fn look(px: &[u8], w: usize) -> f32 {
    let h = px.len() / 4 / w;
    let at = |x: usize, y: usize| [0, 1, 2].map(|k| px[(y * w + x) * 4 + k] as f32);
    let luma = |c: [f32; 3]| c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
    let (mut n, mut sum, mut sq, mut rg, mut yb, mut lost) = (0.0f32, 0.0, 0.0, [0.0; 2], [0.0; 2], 0.0);
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| free(x as f32 / w as f32, y as f32 / h as f32)) {
        let c = at(x, y);
        let l = luma(c);
        (n, sum, sq) = (n + 1.0, sum + l, sq + l * l);
        lost += f32::from(!(18.0..=244.0).contains(&l));
        let (a, b) = (c[0] - c[1], (c[0] + c[1]) / 2.0 - c[2]);
        rg = [rg[0] + a, rg[1] + a * a];
        yb = [yb[0] + b, yb[1] + b * b];
    }
    let mean = sum / n;
    let dev = (sq / n - mean * mean).max(0.0).sqrt();
    let part = |s: [f32; 2]| ((s[1] / n - (s[0] / n).powi(2)).max(0.0), (s[0] / n).powi(2));
    let ((v1, m1), (v2, m2)) = (part(rg), part(yb));
    let colour = (v1 + v2).sqrt() + 0.3 * (m1 + m2).sqrt();
    // Tiles of a grid with nothing in them; the sky may be even.
    let (gx, gy) = (32, 18);
    let (mut flat, mut tiles) = (0.0, 0.0);
    for (i, j) in (gy / 3..gy).flat_map(|j| (0..gx).map(move |i| (i, j))).filter(|&(i, j)| free((i as f32 + 0.5) / gx as f32, (j as f32 + 0.5) / gy as f32)) {
        let (mut s, mut s2, mut k) = (0.0, 0.0, 0.0);
        for (x, y) in (j * h / gy..(j + 1) * h / gy).flat_map(|y| (i * w / gx..(i + 1) * w / gx).map(move |x| (x, y))) {
            let l = luma(at(x, y));
            (s, s2, k) = (s + l, s2 + l * l, k + 1.0f32);
        }
        tiles += 1.0;
        flat += f32::from((s2 / k - (s / k) * (s / k)).max(0.0).sqrt() < 2.5);
    }
    within(mean, 70.0, 165.0, 60.0) * 0.25 + (dev / 55.0).min(1.0) * 0.25 + (colour / 60.0).min(1.0) * 0.25 + (1.0 - flat / tiles) * 0.25 - lost / n * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::room::tests::room;

    const SIDE: usize = 128;
    const HIGH: usize = 64;

    /// Land at height 20, and on it what `more` puts: (x, y, z) to a kind (`room`).
    fn land(more: impl Fn(usize, usize, usize) -> Option<u16>) -> Room {
        let cells: Vec<u16> = (0..SIDE * SIDE * HIGH).map(|n| (n / HIGH % SIDE, n % HIGH, n / HIGH / SIDE)).map(|(x, y, z)| more(x, y, z).unwrap_or(u16::from(y <= 20))).collect();
        room(&cells, [SIDE, HIGH, SIDE], Vec::new())
    }

    /// A house with a tower is found by the land it stands on, is not in a cave, and is looked at from outside of every block, by day
    /// from the side the sun lights.
    #[test]
    fn a_house_on_the_plain() {
        let house = |x: usize, y: usize, z: usize| ((60..68).contains(&x) && (60..68).contains(&z) && (21..26).contains(&y) || (60..63).contains(&x) && (60..63).contains(&z) && (21..36).contains(&y)).then_some(1);
        let r = land(house);
        let found = aim(&r, [1000.0, -64.0, -500.0], [1064.5, f32::NAN, -435.5], false);
        assert!(!found.under && found.at == [1064.5, -64.0 + 21.0 + 1.5, -435.5], "{found:?}");
        let all = angles(&r, [1000.0, -64.0, -500.0], found);
        assert!(all.len() >= 6, "{}", all.len());
        assert!(all.windows(2).all(|w| w[0].score >= w[1].score));
        for a in &all {
            let eye = a.cam.eye();
            let b = [eye[0] - 1000.0, eye[1] + 64.0, eye[2] + 500.0].map(|v| v.floor() as i32);
            assert!(b[1] > 21 && !r.hard(b), "{b:?}");
            assert!(a.things >= EMPTY && [MORNING, NOON].contains(&a.day) && !a.under);
        }
        assert!(all.iter().any(|a| a.day == MORNING) && all.iter().any(|a| a.day == NOON), "the sun goes round");
    }

    /// Bare land has nothing to show, from any side.
    #[test]
    fn nothing_on_the_plain() {
        let r = land(|_, _, _| None);
        let found = aim(&r, [0.0; 3], [64.5, f32::NAN, 64.5], false);
        assert_eq!(angles(&r, [0.0; 3], found), []);
    }

    /// A room deep under the land is looked at from inside, with no hour of a low sun.
    #[test]
    fn a_home_in_a_cave() {
        let cave = |x: usize, y: usize, z: usize| ((50..80).contains(&x) && (50..80).contains(&z) && (4..12).contains(&y) && !((62..65).contains(&x) && y < 7)).then_some(0).or((y <= 40).then_some(1));
        let r = land(cave);
        let found = aim(&r, [0.0; 3], [58.5, 4.0, 64.5], false);
        assert!(found.under);
        let all = angles(&r, [0.0; 3], found);
        assert!(!all.is_empty());
        for a in &all {
            assert!(a.under && a.low.is_empty() && a.cam.eye()[1] < 12.0, "{a:?}");
        }
    }

    /// An even picture is worth less than one with light, shade and colours; a black one is worth nothing.
    #[test]
    fn small_pictures_rated() {
        let (w, h) = (256usize, 144usize);
        let of = |f: &dyn Fn(usize, usize) -> [u8; 3]| look(&(0..w * h).flat_map(|n| { let c = f(n % w, n / w); [c[0], c[1], c[2], 255] }).collect::<Vec<_>>(), w);
        let (black, even) = (of(&|_, _| [0; 3]), of(&|_, _| [90, 120, 80]));
        let rich = of(&|x, y| if (x / 9 + y / 7) % 2 == 0 { [190, 90, 40] } else { [50, 110, 170] });
        assert!(black < 0.0 && black < even && even + 0.3 < rich && rich <= 1.0, "{black} {even} {rich}");
    }
}
