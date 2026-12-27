//! Moving in the 3D view: turning round a point of the land, flying through it, soaring and walking in it as in the game.
//! By the mouse, the keys held and the plates' buttons (`plates.rs`), which count from the next frame.

use super::{Fly, GLIDE, GO, NETHER, OVER, Open, TILT_IN, Win, let_go, looking, travel};
use crate::world::room::{self, Body};
use crate::world::solid::Cam;
use crate::world::{find, map};
use eframe::egui::{self, Key, Rect};

/// The world's edge (blocks), a little past it.
const EDGE: f32 = 3.1e7;

/// A step of a button pressed by the keyboard: how far it turns (radians), how much nearer «+» brings it, how far it goes
/// (a share of the camera's distance).
const TURN: f32 = 0.26;
const TILT: f32 = 0.15;
const NEARER: f32 = 1.4;
const MOVE: f32 = 0.25;
/// Flying: how fast at first (as the game's creative flight), the slowest and the fastest (blocks a second), and how
/// much faster with Ctrl; up and down a little slower. Walking, running (Ctrl) and sneaking (Shift) as in the game, and a
/// jump.
pub(super) const FLY: [f32; 3] = [10.9, 2.0, 400.0];
const SPRINT: f32 = 2.0;
const RISE: f32 = 0.7;
const WALK: [f32; 3] = [4.317, 5.612, 1.31];
const JUMP: f32 = 9.0;
/// How far dragging turns the camera round a point (radians a point), and how far the mouse turns the eyes while caught.
const TURNED: f32 = 0.008;
const LOOK_TURN: f32 = 0.0035;
/// A second press of Space this soon (seconds) takes off or lets one down, as in the game's creative mode.
const TWICE: f64 = 0.35;
/// Turning round a point by the keys held: how fast it moves (its distance a second), turns, tilts and nears.
const HOLD: [f32; 4] = [0.9, 1.6, 1.0, 1.5];

/// What is held down: keys and buttons. Moving (right, ahead, up in the camera's own ways), turning, tilting, nearer
/// (each −1, 0 or 1), Ctrl, Shift.
#[derive(Clone, Copy, Default)]
pub(super) struct Held {
    pub go: [f32; 3],
    pub turn: f32,
    pub tilt: f32,
    pub zoom: f32,
    pub fast: bool,
    pub low: bool,
    pub near: bool, // looking nearer (C)
}

/// The steps asked for by buttons pressed by the keyboard: moving (in the camera's own ways), turning, tilting, nearer.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Step {
    pub right: f32,
    pub ahead: f32,
    pub up: f32,
    pub turn: f32,
    pub tilt: f32,
    pub zoom: f32,
}

/// The plates' buttons, as they were in the frame before.
#[derive(Clone, Copy, Default)]
pub(super) struct Pressed {
    pub held: Held,
    pub step: Step,
}

/// The camera moved by all that moves it; whether the view is to close.
pub(super) fn go(ui: &egui::Ui, w: &mut Win, rect: Rect, resp: &egui::Response, now: f64) -> bool {
    let ctx = ui.ctx().clone();
    shown_a_thing(&ctx, w, now);
    shown_a_place(w, now);
    let roofed = w.map.as_ref().is_some_and(|m| m.dim.id == NETHER);
    let close = escape(&ctx, w);
    let trading = crate::world::trader_view::is_open(w);
    let Some(o) = w.solid.open.as_mut() else { return close };
    // While one looks into a chest, nothing moves.
    // Nor on a flight to a place.
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    let flew = !o.closing && travel::step(o, dt);
    if flew {
        ctx.request_repaint();
    }
    let still = o.closing || w.solid.chest.is_some() || trading || w.solid.through.is_some() || flew;
    if !still {
        mouse(ui, o, &mut w.solid.grabbed, rect, resp);
    }
    if still {
        o.zoom.copied = false;
    }
    let (mut held, switch, twice, back) = if still { Default::default() } else { keys(&ctx, resp, &mut o.zoom.copied) };
    o.zoom.held = held.near;
    o.zoom.kept &= !o.closing;
    if o.zoom.step(dt) {
        ctx.request_repaint();
    }
    let Pressed { held: more, step } = std::mem::take(&mut o.pressed);
    for k in 0..3 {
        held.go[k] += more.go[k];
    }
    (held.turn, held.tilt, held.zoom) = (held.turn + more.turn, held.tilt + more.tilt, held.zoom + more.zoom);
    if !still {
        if o.fly.is_some() {
            if switch {
                through(o);
            }
            fly(&ctx, o, &held, &step, twice, (now, dt));
        } else {
            orbit(&ctx, o, &held, &step, (now, dt));
        }
    }
    // On its way to a step: eased, a frame at a time until it is there; then none.
    if o.cam != o.goal && !flew {
        let secs = crate::ui::anim(o.secs) as f64;
        let t = if secs > 0.0 { ((now - o.since) / secs) as f32 } else { 1.0 };
        o.cam = if t >= 1.0 { o.goal } else { o.from.mix(o.goal, crate::ui::ease(t)) };
        ctx.request_repaint();
    }
    if !flew {
        lift(&ctx, o, roofed, dt);
    }
    // The land of the flight's end, made before its middle: now in the old one's place.
    if o.travel.as_ref().is_none_or(|t| t.over())
        && let Some(made) = o.waiting.take()
    {
        super::far_arrived(w, made, now);
    }
    close || back
}

/// Someone asked to look right at a thing: flown to, to where it is seen, once the land of its dimension is shown.
fn shown_a_thing(ctx: &egui::Context, w: &mut Win, now: f64) {
    let Some(o) = w.solid.open.as_mut() else { return };
    let Some((_, at)) = w.solid.aim.take_if(|a| a.0 == o.dim && o.shape.is_some() && !o.intro) else { return };
    if o.fly.is_none() {
        set_flying(ctx, o, true);
    }
    o.map_view = w.map.as_ref().map_or(o.map_view, |m| m.view); // where the map was sent is not flown to besides
    if let Some(m) = w.map.as_mut() {
        m.fly = None;
    }
    see(o, at, now);
    ctx.request_repaint();
}

/// The eyes go to where `at` is seen from (`spot`), by a glide near by, a flight from far.
pub(super) fn see(o: &mut Open, at: [f32; 3], now: f64) {
    let at = [at[0].clamp(-EDGE, EDGE), at[1], at[2].clamp(-EDGE, EDGE)];
    let from = super::shown(o);
    let eye = from.eye();
    let goal = spot(o, eye, at);
    let g = goal.eye();
    let d = [0, 1, 2].map(|k| g[k] - eye[k]).iter().map(|v| v * v).sum::<f32>().sqrt();
    o.waiting = None;
    let far = d > travel::NEAR * 2.0;
    let inside = o.what.roofed;
    o.travel = if far { travel::Travel::to(&from, goal, None, inside).map(|t| t.at_thing(at)) } else { None };
    if o.travel.is_some() {
        o.lift = 0.0;
    } else if far {
        o.cam = goal;
    }
    if let Some(b) = o.fly.as_mut().and_then(|f| f.body.as_mut()).filter(|_| !far) {
        (b.feet, b.speed) = ([g[0], g[1] - room::EYES, g[2]], [0.0; 3]);
    }
    if let Some(f) = o.fly.as_mut() {
        f.soars = true;
    }
    (o.from, o.goal, o.since, o.secs) = (o.cam, goal, now, GO);
}

/// Where `at` is seen from: near it, with nothing between, from the side one comes from where that can be; where the land
/// there is not made yet, a little before and over it.
pub(super) fn spot(o: &Open, eye: [f32; 3], at: [f32; 3]) -> Cam {
    let base = travel::heading(eye, at);
    let look = |yaw: f32, pitch: f32, d: f32| looking([at[0] + yaw.sin() * pitch.cos() * d, at[1] + pitch.sin() * d, at[2] + yaw.cos() * pitch.cos() * d], yaw, pitch);
    let before = look(base, 0.45, 6.0);
    let Some(s) = o.shape.as_ref() else { return before };
    let here = |p: [f32; 3]| [0, 1, 2].map(|k| p[k] - s.origin[k]);
    let a = here(at);
    if !s.room.over(a[0], a[2]) {
        return before;
    }
    let target = a.map(|v| v.floor() as i32);
    let clear = |c: &Cam| {
        let e = here(c.eye());
        if s.room.hard(e.map(|v| v.floor() as i32)) {
            return false;
        }
        let d = [0, 1, 2].map(|k| a[k] - e[k]);
        let far = d.iter().map(|v| v * v).sum::<f32>().sqrt();
        match s.room.ray(e, d.map(|v| v / far.max(0.01)), far) {
            Some((b, _)) => b == target,
            None => true,
        }
    };
    let turns = (0..16).map(|k| base + (k as f32 / 2.0).ceil() * if k % 2 == 0 { 1.0 } else { -1.0 } * std::f32::consts::TAU / 16.0);
    let all: Vec<f32> = turns.collect();
    for d in [4.5, 3.2, 2.2, 1.6] {
        for pitch in [0.42, 0.15, 0.75, 1.15, -0.3] {
            if let Some(c) = all.iter().map(|&yaw| look(yaw, pitch, d)).find(clear) {
                return c;
            }
        }
    }
    before
}

/// Someone asked the map to show a place (a list, finding, «К игроку»): the view goes there instead.
fn shown_a_place(w: &mut Win, now: f64) {
    let Some(map) = w.map.as_mut() else { return };
    let to = match map.fly.take() {
        Some(f) => Some(f.to),
        None => w.solid.open.as_ref().filter(|o| o.map_view != map.view).map(|_| map.view),
    };
    let Some(to) = to else { return };
    map.view = to;
    if let Some(o) = w.solid.open.as_mut() {
        o.map_view = to;
        go_to(o, [to.x as f32, f32::NAN, to.z as f32], now);
    }
}

/// The view goes to a place of the world (`at`; no height: the land's top there): turning round it, or in flight, a little
/// before and over it, looking at it. Farther than a glide, it flies there (`travel.rs`).
pub(super) fn go_to(o: &mut Open, at: [f32; 3], now: f64) {
    let at = [at[0].clamp(-EDGE, EDGE), at[1], at[2].clamp(-EDGE, EDGE)];
    let ground = super::land(o, at).or(o.shape.as_ref().map(|s| s.middle)).unwrap_or(64.0);
    let y = if at[1].is_finite() { at[1] } else { ground };
    let (g, eye) = (o.goal, super::shown(o).eye());
    let d = (at[0] - eye[0]).hypot(at[2] - eye[2]);
    let far = d > travel::NEAR * 2.0;
    let yaw = if far { travel::heading(eye, at) } else { g.yaw };
    let goal = match o.fly.as_mut() {
        Some(f) => {
            let (sy, cy) = (yaw.sin(), yaw.cos());
            // From far, one comes to where the whole place is seen.
            let (back, up) = if far { travel::SEEN } else { (10.0, 6.0) };
            let eye = [at[0] + sy * back, y + up, at[2] + cy * back];
            if let Some(b) = f.body.as_mut().filter(|_| !far) {
                (b.feet, b.speed, f.soars) = ([eye[0], eye[1] - room::EYES, eye[2]], [0.0; 3], true);
            }
            looking(eye, yaw, 0.45)
        }
        None => Cam { at: [at[0], y, at[2]], dist: g.dist.min(180.0), yaw, ..g },
    };
    let from = super::shown(o);
    o.waiting = None;
    // Under a roof the place is found in its cave, once the land there is known.
    let inside = o.what.roofed && o.fly.is_some();
    o.travel = if far { travel::Travel::to(&from, goal, (inside || !at[1].is_finite()).then_some([at[0], at[2]]), inside) } else { None };
    if o.travel.is_some() {
        o.lift = 0.0;
    } else if far {
        o.cam = goal;
    }
    (o.from, o.goal, o.since, o.secs) = (o.cam, goal, now, GO);
}

/// Esc: a caught mouse is let go first, as in the game; then what is open over the view, one at a time; then back to the
/// map, not out of the window as well. F1 hides all over the view and brings it back, as on the map and in the game.
fn escape(ctx: &egui::Context, w: &mut Win) -> bool {
    // A question over the window has the keys: its Esc is its own, and nothing behind it moves.
    if w.hints.asking.is_some() || w.trim.asking.is_some() {
        return false;
    }
    if w.tab == super::super::Tab::Map && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
        find::focus(ctx);
    }
    if !ctx.text_edit_focused() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F1)) {
        (w.bare, w.panel) = (!w.bare, false);
    }
    if !ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        return false;
    }
    if let Some(f) = w.solid.open.as_mut().and_then(|o| o.fly.as_mut()).filter(|f| f.caught) {
        f.caught = false;
        let_go(ctx);
        return false;
    }
    if w.solid.open.as_mut().is_some_and(travel::end) {
        return false;
    }
    let bare = std::mem::take(&mut w.bare);
    // In the map's order: «Поставь …» and the planner before what is found. Esc in a field typed in (the sides of
    // «Изучить», the planner's coordinates) was the field's: egui let it go already.
    let closed = bare || crate::world::trader_view::close(w) || super::plates::close_one(ctx, w) || find::shut(ctx, &mut w.find) || find::leave(ctx) || map::typed_last(ctx) || crate::world::put_view::stop_putting(w) || crate::world::portal_view::close(w) || super::study_view::close(w) || find::escape(&mut w.find) || std::mem::take(&mut w.panel) || super::panel::close(w) || {
        let lists = w.lists;
        if lists {
            map::show_lists(w, false);
        }
        lists
    };
    !closed
}

/// The mouse, at once. Turning round a point: dragging moves the land as on the map; with the right button (or the wheel's,
/// or Ctrl) it turns and tilts; the wheel brings it nearer. In flight a click catches the mouse; caught, its moves turn the
/// eyes; the wheel sets the speed. `grabbed`: where the mouse is kept once caught (`Solid::grabbed`).
fn mouse(ui: &egui::Ui, o: &mut Open, grabbed: &mut Option<egui::Context>, rect: Rect, resp: &egui::Response) {
    let ctx = ui.ctx();
    let g = o.goal;
    if let Some(f) = o.fly.as_mut() {
        // Caught: raw moves, the hidden pointer is kept in the middle of the view, so that a click lands nowhere else. A
        // click of the mouse: with the keyboard's focus here, Space would be a click too.
        if !f.caught && resp.clicked_by(egui::PointerButton::Primary) {
            super::catch(ctx, f, grabbed);
        }
        let (moved, focused) = ui.input(|i| {
            let raw = i.raw.events.iter().filter_map(|e| if let egui::Event::MouseMoved(d) = e { Some(*d) } else { None }).fold(egui::Vec2::ZERO, |a, d| a + d);
            (raw, i.focused)
        });
        if f.caught && !focused {
            f.caught = false;
            let_go(ctx);
        }
        let d = if f.caught {
            if resp.hover_pos().is_some_and(|p| p.distance(rect.center()) > 40.0) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CursorPosition(rect.center()));
            }
            moved * LOOK_TURN / o.zoom.now
        } else if resp.dragged() {
            resp.drag_delta() * 0.005
        } else {
            egui::Vec2::ZERO
        };
        if resp.hovered() || f.caught {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if o.zoom.on() {
                o.zoom.by = (o.zoom.by * (scroll * 0.004).exp()).clamp(1.5, 30.0);
                return turned(o, g, d);
            }
            f.speed = (f.speed * (scroll * 0.003).exp()).clamp(FLY[1], FLY[2]);
        }
        return turned(o, g, d);
    }
    let mut to = None;
    if resp.dragged() {
        let d = resp.drag_delta() / o.zoom.now; // looking nearer, the land stays under the pointer
        let turning = resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) || ui.input(|i| i.modifiers.command);
        to = Some(if turning {
            Cam { yaw: g.yaw - d.x * TURNED, pitch: g.pitch + d.y * TURNED * 0.75, ..g }
        } else {
            // Blocks a pixel where the camera looks; down the screen is farther over the ground as the view tilts.
            let per = g.dist * 2.0 * (25f32.to_radians()).tan() / rect.height().max(1.0);
            let (ahead, right) = g.ground_axes();
            let (dx, dz) = (-d.x * per, d.y * per / (g.pitch + o.lift).sin().max(0.3));
            Cam { at: [g.at[0] + right[0] * dx + ahead[0] * dz, g.at[1], g.at[2] + right[1] * dx + ahead[1] * dz], ..g }
        });
    }
    if resp.hovered() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        if o.zoom.on() {
            // Looking nearer: the wheel says how much, as in flight.
            o.zoom.by = (o.zoom.by * (scroll * 0.004).exp()).clamp(1.5, 30.0);
        } else if scroll != 0.0 || pinch != 1.0 {
            let g = to.unwrap_or(g);
            to = Some(Cam { dist: g.dist / ((scroll * 0.003).exp() * pinch), ..g });
        }
    }
    if let (Some(c), Some(size)) = (to, o.shape.as_ref().map(|s| s.size)) {
        let c = c.kept(size);
        (o.cam, o.from, o.goal) = (c, c, c);
    }
}

/// The eyes turned so far by the mouse.
fn turned(o: &mut Open, g: Cam, d: egui::Vec2) {
    if d != egui::Vec2::ZERO {
        let c = looking(g.eye(), g.yaw - d.x, g.pitch + d.y);
        (o.cam, o.from, o.goal) = (c, c, c);
    }
}

/// The keys held, as in the game: moving (right, ahead, up), turning and tilting, nearer; Ctrl faster (in flight:
/// running), Shift down (walking: sneaking), Space up (walking: a jump), C looking nearer. Held, not pressed: the system's repeat of a key
/// held does not make the camera jump. N switches flying through blocks and among them (the game's F3 + N); Space pressed
/// twice is told apart from its repeats; M goes back to the map, as the button «3D». Only while the view has the keyboard,
/// or nothing has. C with Ctrl comes as «Copy» (egui-winit's clipboard keys), not among the keys held: held from it till C
/// comes up (`copied`). The letters that move, turn and tilt go by their place on the keyboard, as the game's do: W A S D
/// are beside each other on a French one too, though they write Z Q S D there.
fn keys(ctx: &egui::Context, resp: &egui::Response, copied: &mut bool) -> (Held, bool, bool, bool) {
    let mut held = Held::default();
    let (mine, free) = ctx.memory(|m| (m.has_focus(resp.id), m.focused().is_none()));
    if mine {
        let arrows = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
        ctx.memory_mut(|m| m.set_focus_lock_filter(resp.id, arrows));
    }
    // The place of each key that writes something else than its place does; most keyboards have none.
    let id = egui::Id::unique("view3d-keys");
    let mut places: std::collections::HashMap<Key, Key> = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    ctx.input(|i| {
        for e in &i.events {
            if let egui::Event::Key { key, physical_key: Some(at), pressed: true, .. } = e {
                if key == at { places.remove(key) } else { places.insert(*key, *at) };
            }
        }
    });
    ctx.data_mut(|d| d.insert_temp(id, places.clone()));
    ctx.input(|i| {
        let ours = (mine || free) && !i.modifiers.alt;
        for e in &i.events {
            match e {
                egui::Event::Copy => *copied |= ours,
                egui::Event::Key { key: Key::C | Key::Insert | Key::Copy, pressed: false, .. } | egui::Event::WindowFocused(false) => *copied = false,
                _ => {}
            }
        }
        if !ours {
            return (held, false, false, false);
        }
        let down = |k: Key| i.keys_down.iter().any(|w| places.get(w).unwrap_or(w) == &k);
        let d = |a: Key, b: Key| (down(a) || down(b)) as i8 as f32;
        held.go = [d(Key::ArrowRight, Key::D) - d(Key::ArrowLeft, Key::A), d(Key::ArrowUp, Key::W) - d(Key::ArrowDown, Key::S), d(Key::Space, Key::Space) - i.modifiers.shift as i8 as f32];
        (held.turn, held.tilt, held.zoom) = (d(Key::E, Key::E) - d(Key::Q, Key::Q), d(Key::R, Key::PageUp) - d(Key::F, Key::PageDown), d(Key::Plus, Key::Equals) - d(Key::Minus, Key::Minus));
        (held.fast, held.low, held.near) = (i.modifiers.command, i.modifiers.shift, i.key_down(Key::C) || *copied);
        let pressed = |k: Key| i.events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, repeat: false, .. } if *key == k));
        (held, pressed(Key::N), pressed(Key::Space), pressed(Key::M))
    })
}

/// Flying through blocks, or among them: with a body where the eyes are, up out of the blocks one flew into.
pub(super) fn through(o: &mut Open) {
    let e = o.cam.eye();
    let (Some(f), Some(s)) = (o.fly.as_mut(), o.shape.as_ref()) else { return };
    f.body = match f.body {
        Some(_) => None,
        None => {
            let o3 = s.origin;
            let body = Body { feet: [e[0] - o3[0], e[1] - room::EYES - o3[1], e[2] - o3[2]], ..Default::default() }.freed(&s.room);
            Some(Body { feet: [0, 1, 2].map(|k| body.feet[k] + o3[k]), ..body })
        }
    };
    f.soars = true; // as the game's creative mode after its spectator's: in the air till one comes down
}

fn fly(ctx: &egui::Context, o: &mut Open, held: &Held, step: &Step, twice: bool, (now, dt): (f64, f32)) {
    let (Some(f), Some(s)) = (o.fly.as_mut(), o.shape.as_ref()) else { return };
    // Space twice, as in the game's creative mode: up into the air, or down out of it.
    if twice && f.body.is_some() {
        if now - f.space < TWICE {
            f.soars = !f.soars;
            f.space = f64::MIN;
        } else {
            f.space = now;
        }
    }
    // A step of a button pressed by the keyboard: as far as half a second of holding it.
    let tap = 0.5 / dt.max(1e-3);
    let go = [held.go[0] + step.right * tap, held.go[1] + step.ahead * tap, held.go[2] + step.up * tap];
    f.speed = (f.speed * NEARER.powf(step.zoom + held.zoom * dt * 2.0)).clamp(FLY[1], FLY[2]);
    let g = o.goal;
    let (ahead, right) = g.ground_axes();
    let way = [right[0] * go[0] + ahead[0] * go[1], right[1] * go[0] + ahead[1] * go[1]];
    let eye = g.eye();
    let pace = f.speed * if held.fast { SPRINT } else { 1.0 };
    let moved = match f.body.as_mut() {
        // Through blocks: anywhere, as fast as chosen (Ctrl: faster).
        None if go != [0.0; 3] => Some([eye[0] + way[0] * pace * dt, eye[1] + go[2] * pace * dt, eye[2] + way[1] * pace * dt]),
        None => None,
        // Among blocks: soaring, or walking — falling, stopped by walls; Space jumps, Ctrl runs, Shift sneaks.
        Some(b) => {
            let o3 = s.origin;
            let mut body = Body { feet: [b.feet[0] - o3[0], b.feet[1] - o3[1], b.feet[2] - o3[2]], ..*b };
            if f.soars {
                body.speed = [way[0] * pace, go[2] * pace * RISE, way[1] * pace];
            } else {
                let pace = if held.low { WALK[2] } else if held.fast { WALK[1] } else { WALK[0] };
                (body.speed[0], body.speed[2]) = (way[0].clamp(-1.0, 1.0) * pace, way[1].clamp(-1.0, 1.0) * pace);
                if go[2] > 0.0 && body.stands {
                    body.speed[1] = JUMP;
                }
            }
            let body = body.walk(&s.room, dt, f.soars);
            if f.soars && body.stands {
                f.soars = false; // come down to the ground
            }
            *b = Body { feet: [body.feet[0] + o3[0], body.feet[1] + o3[1], body.feet[2] + o3[2]], ..body };
            Some([b.feet[0], b.feet[1] + room::EYES, b.feet[2]]).filter(|e| *e != eye || (!b.stands && !f.soars))
        }
    };
    if let Some(e) = moved.filter(|_| o.cam == o.goal || go != [0.0; 3]) {
        let c = looking(e, g.yaw, g.pitch);
        (o.cam, o.from, o.goal) = (c, c, c);
        ctx.request_repaint();
    }
    // Looking round by the keys held (as fast as turning round a point) and the turning buttons pressed by the keyboard (a
    // glide round the eyes).
    if held.turn != 0.0 || held.tilt != 0.0 {
        let e = o.cam.eye();
        let c = looking(e, o.cam.yaw - held.turn * HOLD[1] * dt, o.cam.pitch - held.tilt * HOLD[2] * dt);
        (o.cam, o.from, o.goal) = (c, c, c);
        ctx.request_repaint();
    }
    if step.turn != 0.0 || step.tilt != 0.0 {
        let goal = looking(o.goal.eye(), g.yaw - step.turn * TURN, g.pitch - step.tilt * TILT);
        (o.from, o.goal, o.since, o.secs) = (o.cam, goal, now, GLIDE);
    }
}

/// Turning round a point by the keys and buttons held: smoothly, a frame at a time (Ctrl: faster); by a button pressed by
/// the keyboard, a step it glides through.
fn orbit(ctx: &egui::Context, o: &mut Open, held: &Held, step: &Step, (now, dt): (f64, f32)) {
    let Some(size) = o.shape.as_ref().map(|s| s.size) else { return };
    let g = o.goal;
    let (ahead, right) = g.ground_axes();
    let to = |go: f32, r: f32, a: f32| [g.at[0] + (right[0] * r + ahead[0] * a) * go, g.at[1], g.at[2] + (right[1] * r + ahead[1] * a) * go];
    if (held.go[0], held.go[1], held.turn, held.tilt, held.zoom) != (0.0, 0.0, 0.0, 0.0, 0.0) {
        let go = g.dist * HOLD[0] * dt * if held.fast { 2.5 } else { 1.0 };
        let c = Cam { yaw: g.yaw - held.turn * HOLD[1] * dt, pitch: g.pitch + held.tilt * HOLD[2] * dt, dist: g.dist / (held.zoom * HOLD[3] * dt).exp(), at: to(go, held.go[0], held.go[1]) }.kept(size);
        (o.cam, o.from, o.goal) = (c, c, c);
        ctx.request_repaint();
    } else if *step != Step::default() {
        let goal = Cam { yaw: g.yaw - step.turn * TURN, pitch: g.pitch + step.tilt * TILT, dist: g.dist / NEARER.powf(step.zoom), at: to(g.dist * MOVE, step.right, step.ahead) }.kept(size);
        (o.from, o.goal, o.since, o.secs) = (o.cam, goal, now, GLIDE);
    }
}

/// Over the land, never in it: where the land under the camera is higher, it looks from higher up, gliding there and back
/// (what was asked for is not changed by it). Not in flight, and not under the Nether's roof: its top is over everything.
fn lift(ctx: &egui::Context, o: &mut Open, roofed: bool, dt: f32) {
    let mut need = 0.0;
    if o.fly.is_none() && !roofed && !o.closing && o.ground.is_some() {
        while need < OVER - o.cam.pitch {
            let e = Cam { pitch: o.cam.pitch + need, ..o.cam }.eye();
            if super::land(o, e).is_none_or(|h| e[1] >= h + 2.0) {
                break;
            }
            need += 0.02;
        }
    }
    let gap = need - o.lift;
    if gap.abs() < 0.002 {
        o.lift = need;
        return;
    }
    let t = if crate::ui::anim(1.0) > 0.0 { 1.0 - (-dt * 8.0).exp() } else { 1.0 };
    o.lift += gap * t;
    ctx.request_repaint();
}

/// Flying from where the camera is, looking the same way; or back to turning round a point a little ahead of it.
pub(super) fn set_flying(ctx: &egui::Context, o: &mut Open, on: bool) {
    let g = super::shown(o);
    if on {
        o.fly = Some(Fly::new());
        let c = looking(g.eye(), g.yaw, g.pitch);
        (o.cam, o.from, o.goal, o.lift) = (c, c, c, 0.0);
    } else if let Some(size) = o.shape.as_ref().map(|s| s.size) {
        if o.fly.is_some_and(|f| f.caught) {
            let_go(ctx);
        }
        o.fly = None;
        let pitch = g.pitch.max(0.3);
        let (sy, cy, sp, cp) = (g.yaw.sin(), g.yaw.cos(), pitch.sin(), pitch.cos());
        let (e, d) = (g.eye(), 40.0);
        let c = Cam { pitch, dist: d, at: [e[0] - d * cp * sy, e[1] - d * sp, e[2] - d * cp * cy], ..g }.kept(size);
        (o.cam, o.from, o.goal) = (c, c, c);
    }
}

/// Facing north, the nearest way round.
pub(super) fn to_north(o: &mut Open, now: f64) {
    let g = o.goal;
    let yaw = (g.yaw / std::f32::consts::TAU).round() * std::f32::consts::TAU;
    let goal = if o.fly.is_some() { looking(g.eye(), yaw, g.pitch) } else { Cam { yaw, ..g } };
    (o.from, o.goal, o.since, o.secs) = (o.cam, goal, now, TILT_IN);
}

/// Up to the land's top over one's head (or down to it).
pub(super) fn to_surface(o: &mut Open, now: f64) {
    let (g, e) = (o.goal, o.goal.eye());
    let Some(y) = super::land(o, e) else { return };
    let goal = looking([e[0], y + room::EYES + 0.01, e[2]], g.yaw, g.pitch);
    (o.from, o.goal, o.since, o.secs) = (o.cam, goal, now, TILT_IN);
    if let Some(f) = o.fly.as_mut()
        && f.body.is_some()
    {
        f.body = Some(Body { feet: [e[0], y + 0.01, e[2]], ..Default::default() });
        f.soars = false;
        (o.cam, o.from) = (goal, goal); // on its feet there at once
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a French keyboard Z is where W is on others, and Q where A is.
    #[test]
    fn the_letters_go_by_their_place() {
        let ctx = egui::Context::default();
        let go = |key, at, pressed| {
            let mut out = Held::default();
            let events = vec![egui::Event::Key { key, physical_key: at, pressed, repeat: false, modifiers: Default::default() }];
            let mut drawn = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                let resp = ui.allocate_response(egui::vec2(10., 10.), egui::Sense::click());
                out = keys(ui.ctx(), &resp, &mut false).0;
            });
            drawn.textures_delta.clear();
            (out.go, out.turn)
        };
        assert_eq!(go(Key::Z, Some(Key::W), true), ([0., 1., 0.], 0.));
        assert_eq!(go(Key::Z, Some(Key::W), false), ([0.; 3], 0.));
        assert_eq!(go(Key::Q, Some(Key::A), true), ([-1., 0., 0.], 0.));
        assert_eq!(go(Key::Q, Some(Key::A), false), ([0.; 3], 0.));
        assert_eq!(go(Key::W, None, true), ([0., 1., 0.], 0.));
    }
}
