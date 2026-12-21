//! Going through portals in the 3D view, as in the game: flying or walking into one (or a click on it) leads to where the game
//! would — the Nether's pair (`portal.rs`), the End's platform, the world's spawn, a gateway's other end. A swirl of the
//! portal's colours closes over the view, the other dimension is opened under it, and it opens again there.

use super::{Fly, NETHER, Open, Shape, View, Win, looking};
use crate::world::marks::{END, Kind, OVERWORLD};
use crate::world::nbt::Tag;
use crate::world::room::{self, Body};
use crate::world::solid::{self, Cam, Gate};
use crate::world::{chunk, dim_name, portal};
use eframe::egui::{self, Color32, Mesh, Rect, pos2};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// How long the swirl takes to close over the view, and to open again (seconds).
const CLOSE: f32 = 0.95;
const OPEN: f32 = 0.8;
/// How long it is told that nobody has been beyond a portal.
const TOLD: f64 = 4.0;
/// The swirl's corners across and down.
const NET: (usize, usize) = (44, 26);

/// On the way through a portal.
pub(in crate::world) struct Through {
    gate: Gate,
    since: f64,
    dim: usize, // where to
    dest: Arc<Mutex<Option<[i32; 3]>>>,
    fly: Option<Fly>,
    gone: bool,        // the other dimension is asked for
    out: Option<f64>,  // it is shown: the swirl opens since then
    same: bool,        // a gateway: in this dimension
}

/// Where one comes out, in the dimension being opened.
#[derive(Clone, Copy)]
pub(super) struct Landing {
    at: [i32; 3],
    fly: Option<Fly>,
}

impl Landing {
    /// Whether the mouse comes out caught, as it went in.
    pub(super) fn caught(&self) -> bool {
        self.fly.is_some_and(|f| f.caught)
    }
}

/// What a portal block's name is of.
pub(in crate::world) fn of(name: &str) -> Option<Gate> {
    match name.strip_prefix("minecraft:")? {
        "nether_portal" => Some(Gate::Nether),
        "end_portal" => Some(Gate::End),
        "end_gateway" => Some(Gate::Gateway),
        _ => None,
    }
}

/// The id of the dimension a portal of `here` leads to.
fn beyond(gate: Gate, here: &str) -> Option<&'static str> {
    match (gate, here) {
        (Gate::Nether, OVERWORLD) => Some(NETHER),
        (Gate::Nether, NETHER) => Some(OVERWORLD),
        (Gate::End, OVERWORLD) => Some(END),
        (Gate::End, END) => Some(OVERWORLD),
        (Gate::Gateway, END) => Some(END),
        _ => None,
    }
}

/// Into the portal at `at`, if it leads somewhere: what is told otherwise.
pub(super) fn enter(ctx: &egui::Context, w: &mut Win, gate: Gate, at: [i32; 3], now: f64) {
    if w.solid.through.is_some() {
        return;
    }
    let Some(map) = w.map.as_ref() else { return };
    let (here, from) = (map.dim.id.clone(), map.dim.dir.clone());
    let Some(to) = beyond(gate, &here) else { return };
    let Some((dim, other)) = w.dims.as_ref().and_then(|d| d.iter().position(|d| d.id == to).map(|k| (k, d[k].dir.clone()))) else {
        w.solid.told = Some((t!("world_map-3d-gate-none", place = dim_name(to)), now + TOLD));
        ctx.request_repaint();
        return;
    };
    let spawn = w.layer.marks.iter().find(|m| m.kind == Kind::Spawn && m.dim == to).map_or([0, 80, 0], |m| [m.x, m.y, m.z]);
    let dest = Arc::new(Mutex::new(None));
    let (slot, repaint) = (dest.clone(), ctx.clone());
    let gives_way = w.live.gives_way();
    let world = w.dir.clone();
    // A few hundred chunks may be looked through: in the background, while the swirl closes.
    std::thread::spawn(move || {
        if gives_way {
            crate::os::give_way(true);
        }
        let found = match gate {
            Gate::Nether => portal::through(&world, &from, &other, at, to == NETHER),
            Gate::End if to == END => [100, 49, 0], // the game's platform
            Gate::End => spawn,
            Gate::Gateway => exit(&from, at).unwrap_or([0, 80, 0]),
        };
        if let Ok(mut s) = slot.lock() {
            *s = Some(found);
        }
        repaint.request_repaint();
    });
    let fly = w.solid.open.as_ref().and_then(|o| o.fly);
    w.solid.through = Some(Through { gate, since: now, dim, dest, fly, gone: false, out: None, same: to == here });
    ctx.request_repaint();
}

/// Straight to `at` of dimension `dim` (the planner's «Показать»), through the Nether's swirl: as through a portal, known
/// where.
pub(in crate::world) fn go_to(ctx: &egui::Context, w: &mut Win, dim: usize, at: [i32; 3], now: f64) {
    if w.solid.through.is_some() {
        return;
    }
    let same = w.map.as_ref().zip(w.dims.as_ref()).is_some_and(|(m, d)| d.get(dim).is_some_and(|d| d.id == m.dim.id));
    let fly = w.solid.open.as_ref().and_then(|o| o.fly);
    let dest = Arc::new(Mutex::new(Some(at)));
    w.solid.through = Some(Through { gate: Gate::Nether, since: now, dim, dest, fly, gone: false, out: None, same });
    ctx.request_repaint();
}

/// The other end of a gateway, by its block's data.
fn exit(dim: &Path, at: [i32; 3]) -> Option<[i32; 3]> {
    solid::at_block(dim, at, |tag, _, _| {
        let e = chunk::entity_at(tag, at)?;
        let t = e.any(&["exit_portal", "ExitPortal"])?;
        let of = |k: &str| t.get(k).and_then(Tag::int).map(|v| v as i32);
        t.ints().and_then(|v| v.try_into().ok()).or_else(|| Some([of("X")?, of("Y")?, of("Z")?]))
    })?
}

/// A portal one has come into, flying or walking: as the eyes or the feet cross one of its blocks.
pub(super) fn crossed(o: &mut Open) -> Option<(Gate, [i32; 3])> {
    let f = o.fly?;
    let eye = o.cam.eye();
    let was = std::mem::replace(&mut o.eye_was, eye);
    let s = o.shape.as_ref()?;
    if s.gates.is_empty() || o.travel.is_some() {
        return None;
    }
    let find = |p: [f32; 3]| {
        let b = p.map(|v| v.floor() as i32);
        s.gates.iter().find(|g| g.0 == b)
    };
    // Its feet too: the End's portal is low.
    let low = if f.body.is_some() { room::EYES - 0.2 } else { 0.6 };
    let here = find(eye).or_else(|| find([eye[0], eye[1] - low, eye[2]]));
    if o.in_gate {
        o.in_gate = here.is_some();
        return None;
    }
    // Past it in one frame, as fast as one may fly.
    let d: f32 = (0..3).map(|k| (eye[k] - was[k]).powi(2)).sum::<f32>().sqrt();
    let steps = if d < 60.0 { (d / 0.4).ceil() as usize } else { 0 };
    let past = || (1..steps).find_map(|k| find([0, 1, 2].map(|a| was[a] + (eye[a] - was[a]) * k as f32 / steps as f32)));
    let hit = here.or_else(past).map(|g| (g.1, g.0));
    o.in_gate = hit.is_some();
    hit
}

/// A step of the way through; whether it goes on.
pub(in crate::world) fn step(ctx: &egui::Context, w: &mut Win, now: f64) -> bool {
    let shown = super::ready(w);
    let Some(t) = w.solid.through.as_mut() else { return false };
    // Back to the map meanwhile, before the other side was asked for: not through after all.
    if !t.gone && w.solid.open.as_ref().is_none_or(|o| o.closing) {
        w.solid.through = None;
        return false;
    }
    ctx.request_repaint();
    let closed = now - t.since >= crate::ui::anim(CLOSE) as f64;
    if let Some(out) = t.out {
        if now - out >= crate::ui::anim(OPEN) as f64 {
            w.solid.through = None;
            return false;
        }
        return true;
    }
    if t.gone {
        // Given up on, if the other dimension's land does not come.
        if shown || now - t.since > 30.0 {
            t.out = Some(now);
        }
        return true;
    }
    let Some(at) = t.dest.lock().ok().and_then(|d| *d).filter(|_| closed) else { return true };
    t.gone = true;
    let (dim, fly, same) = (t.dim, t.fly, t.same);
    // The mouse as it is now: let go on the way (Esc), it does not come out caught.
    let caught = w.solid.open.as_ref().and_then(|o| o.fly).is_some_and(|f| f.caught);
    let landing = Landing { at, fly: fly.map(|f| Fly { caught, ..f }) };
    if same {
        // In this dimension: the square there, opened anew.
        w.solid.landing = Some(landing);
        super::open(w, Some((at[0] >> 4, at[2] >> 4)));
    } else {
        w.solid.landing = Some(landing);
        w.go = Some((dim, Some(View { x: at[0] as f64 + 0.5, z: at[2] as f64 + 0.5, scale: 2.0 })));
    }
    true
}

/// Where the camera is when one comes out (`s`: the land there): beside the portal there, looking away from it, on the side
/// with more room; flying as before, or turning round the place.
pub(super) fn come_out(l: Landing, s: &Shape) -> (Cam, Option<Fly>, bool) {
    let c = [l.at[0] as f32 + 0.5, l.at[1] as f32, l.at[2] as f32 + 0.5];
    let gate = |x: i32, z: i32| s.gates.iter().any(|g| g.0[0] == l.at[0] + x && g.0[2] == l.at[2] + z && (g.0[1] - l.at[1]).abs() <= 4);
    let by = s.gates.iter().any(|g| (0..3).all(|k| (g.0[k] - l.at[k]).abs() <= 4));
    // The portal stands along x: one looks along z.
    let along_z = gate(1, 0) || gate(-1, 0) || !(gate(0, 1) || gate(0, -1));
    let ways: [[f32; 2]; 2] = if along_z { [[0.0, 1.0], [0.0, -1.0]] } else { [[1.0, 0.0], [-1.0, 0.0]] };
    let from = [c[0] - s.origin[0], c[1] + room::EYES - s.origin[1], c[2] - s.origin[2]];
    let free = |d: [f32; 2]| s.room.ray(from, [d[0], 0.0, d[1]], 32.0).map_or(32.0, |(b, _)| (b[0] as f32 - from[0]).hypot(b[2] as f32 - from[2]));
    let way = if free(ways[0]) >= free(ways[1]) { ways[0] } else { ways[1] };
    let off = if by { 1.6f32.min(free(way) * 0.5) } else { 0.0 };
    let eye = [c[0] + way[0] * off, c[1] + room::EYES + 0.05, c[2] + way[1] * off];
    let yaw = (-way[0]).atan2(-way[1]);
    let cam = looking(eye, yaw, 0.05);
    match l.fly {
        Some(mut f) => {
            if let Some(b) = f.body.as_mut() {
                *b = Body { feet: [eye[0], eye[1] - room::EYES, eye[2]], ..Default::default() };
                f.soars = true;
            }
            (cam, Some(f), by)
        }
        None => (Cam { dist: 60.0, at: c, yaw, pitch: 0.6 }, None, false),
    }
}

/// How closed the swirl is.
fn closed(t: &Through, now: f64) -> f32 {
    let part = |since: f64, secs: f32| {
        let secs = crate::ui::anim(secs);
        if secs > 0.0 { ((now - since) as f32 / secs).clamp(0.0, 1.0) } else { 1.0 }
    };
    match t.out {
        Some(out) => 1.0 - part(out, OPEN),
        None => part(t.since, CLOSE),
    }
}

/// How much nearer all looks while one is drawn in.
pub(super) fn pull(w: &Win, now: f64) -> f32 {
    w.solid.through.as_ref().map_or(1.0, |t| 1.0 + 0.7 * closed(t, now).powi(2))
}

/// The swirl over the view.
pub(in crate::world) fn over_view(ui: &egui::Ui, w: &Win, rect: Rect, now: f64) {
    let Some(t) = w.solid.through.as_ref() else { return };
    let k = closed(t, now);
    if k <= 0.0 {
        return;
    }
    let (deep, mid, bright) = match t.gate {
        Gate::Nether => ([22.0, 0.0, 46.0], [98.0, 26.0, 172.0], [214.0, 138.0, 255.0]),
        _ => ([2.0, 8.0, 14.0], [12.0, 58.0, 66.0], [120.0, 235.0, 205.0]),
    };
    let time = if crate::ui::anim(1.0) > 0.0 { now as f32 } else { 0.0 };
    let mut mesh = Mesh::default();
    let aspect = rect.width() / rect.height().max(1.0);
    for j in 0..=NET.1 {
        for i in 0..=NET.0 {
            let (u, v) = (i as f32 / NET.0 as f32, j as f32 / NET.1 as f32);
            let (x, y) = ((u - 0.5) * 2.0 * aspect, (v - 0.5) * 2.0);
            let (r, a) = (x.hypot(y), y.atan2(x));
            // Two spirals winding in against each other, and slow clouds.
            let s1 = (a * 3.0 + (r + 0.12).ln() * 5.5 + time * 3.2).sin();
            let s2 = (a * 5.0 - (r + 0.2).ln() * 4.0 - time * 2.1).sin();
            let s3 = (x * 2.3 + time * 0.9).sin() * (y * 2.9 - time * 1.1).cos();
            let n = ((s1 * 0.55 + s2 * 0.3 + s3 * 0.25) * 0.5 + 0.5).clamp(0.0, 1.0);
            let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
            let c: [f32; 3] = std::array::from_fn(|q| if n < 0.6 { mix(deep[q], mid[q], n / 0.6) } else { mix(mid[q], bright[q], (n - 0.6) / 0.4) });
            // From the edges in, uneven as the swirl is, till all is under it.
            let alpha = ((k * 2.6 - 1.6 + r * 0.55 + (n - 0.5) * 0.5) * 1.1).clamp(0.0, 1.0).max(k.powi(6));
            let color = Color32::from_rgba_unmultiplied(c[0] as u8, c[1] as u8, c[2] as u8, (alpha * 255.0) as u8);
            mesh.colored_vertex(pos2(rect.left() + rect.width() * u, rect.top() + rect.height() * v), color);
        }
    }
    let wide = NET.0 as u32 + 1;
    for j in 0..NET.1 as u32 {
        for i in 0..NET.0 as u32 {
            let q = j * wide + i;
            mesh.add_triangle(q, q + 1, q + wide);
            mesh.add_triangle(q + 1, q + wide, q + wide + 1);
        }
    }
    ui.painter_at(rect).add(mesh);
}

#[cfg(test)]
mod tests {
    use super::super::LOOK;
    use super::*;

    /// Which portals lead where; one comes out beside the portal there, looking away from it.
    #[test]
    fn portals_lead() {
        assert_eq!((beyond(Gate::Nether, OVERWORLD), beyond(Gate::End, END), beyond(Gate::Nether, END)), (Some(NETHER), Some(OVERWORLD), None));
        assert_eq!((of("minecraft:nether_portal"), of("minecraft:end_portal"), of("m:nether_portal")), (Some(Gate::Nether), Some(Gate::End), None));
        let gates = vec![([10, 64, 10], Gate::Nether), ([11, 64, 10], Gate::Nether)];
        let s = Shape { gates, ..Shape::default() };
        let (cam, fly, inside) = come_out(Landing { at: [10, 64, 10], fly: Some(Fly::new()) }, &s);
        let e = cam.eye();
        assert!(inside && fly.is_some() && (e[0] - 10.5).abs() < 0.01 && (e[2] - 10.5).abs() > 1.0, "{e:?}");
        // It looks away from the portal.
        let ahead = cam.at[2] - e[2];
        assert!(ahead.signum() == (e[2] - 10.5).signum() && cam.dist == LOOK);
    }
}
