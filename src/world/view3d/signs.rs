//! What stands out in the 3D view: the block pointed at, framed, and the map's own signs in the land — structures, players,
//! respawn points — with the same switches as on the map (`layers.rs`). So that they do not cover the land: smaller and
//! fainter the farther they are, fainter behind blocks, gathered where they would cover each other, dots from far, and no
//! more than so many at once, the nearest first.

use super::chest::{self, At};
use super::{Point, REACH, REST, Win, hud, let_go, moves, on_screen};
use crate::world::layers::{self, Sign};
use crate::world::marks::Kind;
use crate::world::{badges, find, mark_text, structure_name, things, things_view, trader_view};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, vec2};

/// How far structures, and beds and marks, are shown (blocks); players at any distance.
const FAR: f32 = 1600.0;
/// From here a structure is a dot.
const DOT: f32 = 700.0;
/// Nearer than this a badge has its name beside it.
const NAMED: f32 = 140.0;
/// Behind blocks, signs nearer than this are still shown, fainter.
const BEHIND: f32 = 64.0;
/// No more badges and dots than this.
const MOST: usize = 40;
/// Of them the nearest players, and the nearest beds and deaths, on a server of hundreds: the rest is for the structures.
const MOST_PLAYERS: usize = 20;
const MOST_BEDS: usize = 12;
/// The nearest players whose names are there even over others'; farther ones' only where there is room.
const NAMES: usize = 8;

/// How much smaller a sign is at a distance, and how strong it is drawn.
fn scaled(d: f32) -> (f32, f32) {
    let s = if d <= 60.0 { 1.0 } else { (60.0 / d).powf(0.22) };
    (s.max(0.62), (1.15 - d / FAR * 0.6).clamp(0.55, 1.0))
}

/// The block pointed at and the signs, over the scene; a click on a sign goes there.
/// A container opens by a click (in flight, by the right button, as in the game, or Enter), a player's sign shows what
/// they carry.
pub(super) fn over_view(ui: &mut egui::Ui, w: &mut Win, rect: Rect, resp: &egui::Response, matrix: Option<[f32; 16]>, now: f64) {
    let Some(matrix) = matrix else { return };
    let painter = ui.painter().with_clip_rect(rect);
    // With no pointer in the window the keyboard aims along the camera
    // axis in orbit too. Keep the marker, the block ray and Enter together.
    let centred = ui.input(|i| i.pointer.hover_pos().is_none())
        && ui.memory(|m| m.focused().is_none_or(|id| id == resp.id))
        && !w.solid.chest_open() && !trader_view::is_open(w) && !resp.dragged();
    point(ui, w, rect, resp, now, centred);
    let Some(o) = w.solid.open.as_ref() else { return };
    let Some(s) = o.shape.as_ref() else { return };
    if let Some(p) = o.point.as_ref() {
        frame(&painter, &matrix, s.origin, rect, p.at, Color32::WHITE);
    }
    // The block finding looks at.
    if let Some((l, at)) = find::lit_lot(&w.find)
        && let Some(spot) = l.spots.get(at).filter(|s| matches!(s.what, things::Is::Holder(crate::world::census::What::Block)) && w.things.dim(s.dim) == o.dim)
    {
        frame(&painter, &matrix, s.origin, rect, spot.at.map(|v| v.floor() as i32), crate::ui::ACCENT);
    }
    // The block found all over the world, in the square: framed through the land, the nearest first.
    for at in crate::world::blocks_view::framed(w, super::shown(o).eye()) {
        frame(&painter, &matrix, s.origin, rect, at, crate::world::blocks_view::FOUND);
    }
    if o.fly.is_some() || centred {
        // A small cross in the middle, as the game has.
        let c = rect.center();
        for d in [vec2(7.0, 0.0), vec2(0.0, 7.0)] {
            painter.line_segment([c - d, c + d], Stroke::new(3.0, Color32::from_black_alpha(140)));
            painter.line_segment([c - d, c + d], Stroke::new(1.5, Color32::WHITE));
        }
    }
    let caught = o.fly.is_some_and(|f| f.caught);
    let hover = resp.hover_pos().filter(|_| !caught && !resp.dragged()).or((caught || centred).then(|| rect.center()));
    beam(&painter, w, rect, &matrix);
    let (over, go) = signs(&painter, w, rect, &matrix, hover);
    hud::over_sign(w, over);
    let Some(o) = w.solid.open.as_ref() else { return };
    let flying = o.fly.is_some();
    let holder = o.point.as_ref().filter(|p| p.what.as_ref().is_some_and(opens)).map(|p| p.at);
    let (left, right) = (resp.clicked_by(egui::PointerButton::Primary) && !caught, resp.clicked_by(egui::PointerButton::Secondary));
    // As the other keys of the view: where nothing else has the keyboard.
    let keys = w.solid.chest.is_none() && !trader_view::is_open(w) && w.hints.asking.is_none() && ui.memory(|m| m.focused().is_none_or(|f| f == resp.id));
    let enter = keys && ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Enter, pressed: true, repeat: false, .. })));
    let use_it = right || enter || (left && !flying);
    // «Изучить»: a click or Enter sets a point; the right button opens as always. In flight a click of the caught mouse,
    // at the block in the middle: the click that caught it did only that.
    let aimed = o.fly.is_some_and(|f| f.aims(ui.ctx().cumulative_frame_nr())) && resp.clicked_by(egui::PointerButton::Primary);
    let set = enter || (left && !flying) || aimed;
    if w.solid.study.on
        && go.is_none()
        && set
        && let Some(at) = w.solid.open.as_ref().and_then(|o| o.point.as_ref()).map(|p| p.at)
    {
        super::study_view::place(w, at);
        ui.ctx().request_repaint();
        return;
    }
    // «Где строить портал» while «Поставь …» is on: a click or Enter puts it there; the right button as always.
    if crate::world::portal_view::planning(w)
        && go.is_none()
        && set
        && let Some((at, gate)) = w.solid.open.as_ref().and_then(|o| o.point.as_ref()).map(|p| (p.at, p.what.as_ref().and_then(|b| super::gate::of(&b.name)) == Some(crate::world::solid::Gate::Nether)))
        && crate::world::put_view::clicked_3d(ui.ctx(), w, at, gate)
    {
        ui.ctx().request_repaint();
        return;
    }
    if go.is_none()
        && use_it
        && let Some((kind, at)) = w.solid.open.as_ref().and_then(|o| o.point.as_ref()).and_then(|p| Some((super::gate::of(&p.what.as_ref()?.name)?, p.at)))
    {
        super::gate::enter(ui.ctx(), w, kind, at, now);
        return;
    }
    // A trader before one's eyes: what they offer.
    let trader = w.solid.open.as_ref().and_then(|o| o.shape.as_ref()?.things.get(o.thing?)).filter(|t| trader_view::is_one(&t.being)).map(|t| t.being.at.map(|v| v as f32));
    if let Some(at) = trader.filter(|_| go.is_none() && use_it) {
        free(ui.ctx(), w);
        trader_view::open_at(w, at);
        ui.ctx().request_repaint();
        return;
    }
    // A cart or boat with a chest: what is in it, as a chest's.
    let cart = (go.is_none() && use_it).then(|| w.solid.open.as_ref().and_then(|o| o.shape.as_ref()?.things.get(o.thing?)).filter(|t| chest::is_cart(&t.being)));
    if let Some(t) = cart.flatten() {
        let b = Box::new(t.being.clone());
        look_into(ui.ctx(), w, At::Cart(b), enter);
        return;
    }
    // A player: what they carry, as their sign opens it.
    let who = w.solid.open.as_ref().and_then(|o| o.shape.as_ref()?.things.get(o.thing?)).and_then(|t| t.being.player.clone());
    if let Some(id) = who.filter(|_| go.is_none() && use_it) {
        look_into(ui.ctx(), w, At::Player(id), enter);
        return;
    }
    match go {
        Some(Go::Spot(k)) if use_it || left => {
            free(ui.ctx(), w);
            things_view::chosen(w, k);
            ui.ctx().request_repaint();
        }
        Some(Go::Player(id)) if use_it || left => look_into(ui.ctx(), w, At::Player(id), enter),
        Some(Go::Place(at)) if left => {
            if let Some(o) = w.solid.open.as_mut() {
                moves::go_to(o, at, now);
                ui.ctx().request_repaint();
            }
        }
        _ => {
            if let Some(at) = holder.filter(|_| use_it) {
                look_into(ui.ctx(), w, At::Block(at), enter);
            }
        }
    }
}

/// What a player's sign says opens what they carry: in flight the left button catches the mouse, the right one opens.
pub(super) fn player_hint(flying: bool) -> String {
    if flying { t!("world_map-3d-chest-player-right") } else { t!("world_map-3d-chest-player-click") }
}

/// Whether a block opens as a container does.
pub(super) fn opens(p: &crate::world::solid::Pointed) -> bool {
    p.holds || ["chest", "barrel", "shulker_box", "hopper", "dispenser", "dropper", "furnace", "smoker", "brewing_stand", "lectern", "jukebox", "decorated_pot", "chiseled_bookshelf", "crafter"].iter().any(|e| p.name.ends_with(e))
}

/// The mouse is given back: whether it turned the eyes.
fn free(ctx: &egui::Context, w: &mut Win) -> bool {
    let caught = w.solid.open.as_mut().and_then(|o| o.fly.as_mut()).filter(|f| f.caught);
    let was = caught.is_some();
    if let Some(f) = caught {
        f.caught = false;
        let_go(ctx);
    }
    was
}

/// The window of what is there, the mouse free for it; opened by a key, the keyboard goes on in it.
fn look_into(ctx: &egui::Context, w: &mut Win, at: At, by_key: bool) {
    let again = free(ctx, w);
    chest::open(w, at, by_key, again);
    ctx.request_repaint();
}

/// What a click on a sign does.
enum Go {
    Spot(usize), // one of the lot lit
    Place([f32; 3]),
    Player(String),
}

/// The block pointed at: by the pointer resting over the view, or flying, the one in its middle. Read once the pointer
/// rests on it a moment.
fn point(ui: &egui::Ui, w: &mut Win, rect: Rect, resp: &egui::Response, now: f64, centred: bool) {
    let ctx = ui.ctx();
    let hidden = super::study_view::hidden(&w.solid.study);
    let loot = w.map.as_ref().and_then(|m| chest::loot(w, &m.dim.dir));
    let Some(o) = w.solid.open.as_mut() else { return };
    let Some(s) = o.shape.as_ref() else { return };
    let cam = super::shown(o);
    let aspect = rect.width() / rect.height().max(1.0);
    let over = resp.hover_pos().filter(|_| !resp.dragged() && !o.closing && o.cam == o.goal && !o.fly.is_some_and(|f| f.caught));
    let aim = over.or_else(|| (!o.closing && (centred || o.fly.is_some())).then(|| rect.center()));
    let hit = aim.and_then(|p| {
        let (eye, dir) = cam.ray([(p.x - rect.center().x) / (rect.width() / 2.0), (rect.center().y - p.y) / (rect.height() / 2.0)], aspect, o.zoom.now);
        let from = [eye[0] - s.origin[0], eye[1] - s.origin[1], eye[2] - s.origin[2]];
        let world = |b: [i32; 3]| [0, 1, 2].map(|k| b[k] + s.origin[k] as i32);
        let past = |b: [i32; 3]| hidden.as_ref().is_some_and(|h| h(world(b)));
        let hit = s.room.hit_past(from, dir, REACH, &past);
        let block = hit.map(|(b, _, _)| world(b));
        // What lives or lies before it: its box is met nearer (a block's, at its near side).
        let far = hit.map_or(REACH, |(_, _, distance)| distance);
        let cut = s.room.cut.map(|c| c as f32 + s.origin[1] + 1.0);
        let thing = s.things.iter().enumerate().filter(|(_, t)| cut.is_none_or(|c| t.lo[1] < c)).filter_map(|(n, t)| met(eye, dir, t.lo, t.hi).map(|k| (n, k))).min_by(|a, b| a.1.total_cmp(&b.1));
        match thing.filter(|t| t.1 < far) {
            Some((n, _)) => Some(Err(n)),
            None => block.map(Ok),
        }
    });
    o.thing = hit.and_then(Result::err);
    let hit = hit.and_then(Result::ok);
    match (hit, o.point.as_mut()) {
        (Some(at), Some(p)) if p.at == at => {
            if p.asked.is_none() && now - p.since >= REST {
                let id = super::fresh();
                p.asked = Some(id);
                w.solid.peek_ask = w.map.as_ref().map(|m| hud::Ask::new(id, m.dim.dir.clone(), at, loot));
            } else if p.asked.is_none() {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(REST - (now - p.since)));
            }
        }
        (Some(at), _) => {
            o.point = Some(Point { at, since: now, asked: None, done: false, what: None });
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(REST));
        }
        (None, _) => o.point = None,
    }
}

/// How far along a ray (`eye`, `dir`) it meets a box; none where it misses it.
fn met(eye: [f32; 3], dir: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> Option<f32> {
    let (mut from, mut to) = (0.0f32, f32::MAX);
    for k in 0..3 {
        if dir[k].abs() < 1e-6 {
            if eye[k] < lo[k] || eye[k] > hi[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((lo[k] - eye[k]) / dir[k], (hi[k] - eye[k]) / dir[k]);
        (from, to) = (from.max(a.min(b)), to.min(a.max(b)));
    }
    (from <= to).then_some(from)
}

/// The frame of the block pointed at: its twelve edges on the screen, dark under light, to be seen on any land.
fn frame(painter: &egui::Painter, matrix: &[f32; 16], origin: [f32; 3], rect: Rect, at: [i32; 3], color: Color32) {
    let b = at.map(|v| v as f32);
    let corner = |i: usize| on_screen(matrix, origin, rect, [b[0] + (i & 1) as f32, b[1] + (i >> 1 & 1) as f32, b[2] + (i >> 2 & 1) as f32]).map(|c| c.0);
    for (i, j) in [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)] {
        if let (Some(a), Some(c)) = (corner(i), corner(j)) {
            for (wide, color) in [(3.5, Color32::from_black_alpha(150)), (if color == Color32::WHITE { 1.5 } else { 2.5 }, color)] {
                painter.line_segment([a, c], Stroke::new(wide, color));
            }
        }
    }
}

/// A beam of light over the structure finding went to, from its top up.
fn beam(p: &egui::Painter, w: &Win, rect: Rect, matrix: &[f32; 16]) {
    let (Some(b), Some(s)) = (find::went_to(w), w.solid.open.as_ref().and_then(|o| o.shape.as_ref())) else { return };
    let (x, z) = layers::middle(&b);
    let at = |y: f32| on_screen(matrix, s.origin, rect, [x as f32, y, z as f32]);
    // As high as is before the eyes: from near, its top is over and behind them.
    let top = [260.0, 120.0, 60.0, 30.0, 14.0, 6.0].into_iter().find_map(|up| at(b[5] as f32 + up));
    let (Some((low, far)), Some((high, _))) = (at(b[5] as f32).or_else(|| at(b[2] as f32)), top) else { return };
    if far < 14.0 && find::lit_lot(&w.find).is_some() {
        return; // before one's eyes: its frame is enough
    }
    // As wide as two blocks there, no thinner than a line from far.
    let half = (rect.height() / far.max(1.0) * 1.1).clamp(1.5, 26.0);
    let side = (high - low).normalized().rot90();
    let mut mesh = egui::Mesh::default();
    let color = crate::ui::ACCENT;
    for (k, (off, a)) in [(-1.0, 0.0), (-0.45, 0.55), (0.0, 0.85), (0.45, 0.55), (1.0, 0.0)].into_iter().enumerate() {
        mesh.colored_vertex(low + side * half * off, color.gamma_multiply(a));
        mesh.colored_vertex(high + side * half * off, color.gamma_multiply(a * 0.05));
        if k > 0 {
            let i = k as u32 * 2;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    p.add(mesh);
}

/// A structure or a mark to draw.
struct Thing<'a> {
    at: [f32; 3],
    screen: Pos2,
    far: f32,
    what: What<'a>,
}

enum What<'a> {
    Structure { name: u16, id: &'a str, under: bool, lit: Option<bool> },
    Mark(&'a crate::world::marks::Mark),
    Found(usize, &'a things::Spot, bool), // of the lot lit: which, where, whether one went to it
}

/// The signs in the land: what the pointer is over, and where a click on it goes.
fn signs(painter: &egui::Painter, w: &Win, rect: Rect, matrix: &[f32; 16], hover: Option<Pos2>) -> (Option<(Sign, String)>, Option<Go>) {
    let (Some(o), Some(map)) = (w.solid.open.as_ref(), w.map.as_ref()) else { return (None, None) };
    let Some(s) = o.shape.as_ref() else { return (None, None) };
    let (l, ctx) = (&w.layers, painter.ctx());
    let eye = super::shown(o).eye();
    let inside = rect.shrink(6.0);
    let place = |at: [f32; 3]| on_screen(matrix, s.origin, rect, at).filter(|(p, _)| inside.contains(*p)).map(|(p, _)| (p, (0..3).map(|k| (at[k] - eye[k]).powi(2)).sum::<f32>().sqrt()));
    // Behind blocks of the square (a ray from the eyes meets one before it), or behind the far land's hills.
    let hidden = |at: [f32; 3], far: f32| {
        let d = [0, 1, 2].map(|k| (at[k] - eye[k]) / far.max(0.01));
        let hill = || {
            o.ground.as_ref().filter(|_| o.cut.is_none()).is_some_and(|g| {
                (1..24).map(|k| [0, 1, 2].map(|a| eye[a] + d[a] * (far - 8.0) * k as f32 / 24.0)).any(|p| !s.room.over(p[0] - s.origin[0], p[2] - s.origin[2]) && g.top(p[0], p[2]).is_some_and(|y| p[1] < y as f32 - 2.0))
            })
        };
        far > 3.0 && (s.room.ray([0, 1, 2].map(|k| eye[k] - s.origin[k]), d, far - 2.0).is_some() || hill())
    };
    let overworld = map.dim.id.ends_with("overworld");
    let list = w.colors.structures.lock().ok();
    let names = list.as_ref().map_or(&[][..], |l| &l.list[..]);
    let mut things: Vec<Thing> = Vec::new();
    // The structures of the regions near, as the map shows them; deep ones too when one is under the land oneself.
    let deep = l.deep || (o.fly.is_some() && super::land(o, eye).is_some_and(|y| eye[1] < y - 3.0));
    let cut = layers::cut(map);
    let (rx, rz) = ((eye[0] as i32) >> 9, (eye[2] as i32) >> 9);
    let reach = (FAR as i32 >> 9) + 1;
    for (_, area) in map.areas.iter().filter(|(k, _)| (k.0 - rx).abs() <= reach && (k.1 - rz).abs() <= reach) {
        for (name, bb) in &area.starts {
            let lit = find::lit(&w.find, *name, bb);
            if lit != Some(true) && (!l.structures || !layers::in_sight(bb, overworld, cut, deep) || !layers::shows(w, map, bb)) {
                continue;
            }
            let (x, z) = layers::middle(bb);
            let id = names.get(*name as usize).map_or("", |s| s.as_str());
            let under = layers::is_under(id, bb, overworld);
            let y = if under { (bb[4] + bb[5]) as f32 / 2.0 } else { bb[5] as f32 + 2.5 };
            let at = [x as f32, y, z as f32];
            if let Some((screen, far)) = place(at).filter(|p| p.1 < FAR || lit == Some(true)) {
                things.push(Thing { at, screen, far, what: What::Structure { name: *name, id, under, lit } });
            }
        }
    }
    for m in w.layer.marks.iter().filter(|m| m.dim == map.dim.id) {
        if !l.marks || (m.kind != Kind::Player && !l.more_marks) {
            continue;
        }
        // A player's right over their head.
        let at = match m.player.and_then(|k| w.layer.players.get(k)) {
            Some(p) => [p.pos[0] as f32, p.pos[1] as f32 + 2.4, p.pos[2] as f32],
            None => [m.x as f32 + 0.5, m.y as f32 + 1.3, m.z as f32 + 0.5],
        };
        if let Some((screen, far)) = place(at).filter(|p| p.1 < FAR || matches!(m.kind, Kind::Player | Kind::Spawn)) {
            things.push(Thing { at, screen, far, what: What::Mark(m) });
        }
    }
    // The lot lit: the nearest of its places, and the one gone to.
    if let Some((l, at)) = find::lit_lot(&w.find) {
        let mut near: Vec<Thing> = Vec::new();
        for (k, s) in l.spots.iter().enumerate().filter(|(_, s)| w.things.dim(s.dim) == map.dim.id) {
            let up = if matches!(s.what, things::Is::Holder(crate::world::census::What::Block)) { [0.5, 1.35, 0.5] } else { [0.0, 2.3, 0.0] };
            let p = [0, 1, 2].map(|n| s.at[n] + up[n]);
            if let Some((screen, far)) = place(p).filter(|p| p.1 < FAR || k == at) {
                near.push(Thing { at: p, screen, far, what: What::Found(k, s, k == at) });
            }
        }
        near.sort_by(|a, b| a.far.total_cmp(&b.far));
        near.truncate(MOST);
        things.extend(near);
    }
    // Behind blocks only what is near, or a player, or what finding lights.
    let important = |t: &Thing| matches!(t.what, What::Found(..)) || matches!(&t.what, What::Mark(m) if matches!(m.kind, Kind::Player | Kind::Respawn)) || matches!(t.what, What::Structure { lit: Some(true), .. });
    things.sort_by(|a, b| a.far.total_cmp(&b.far));
    let (mut players, mut beds) = (MOST_PLAYERS, MOST_BEDS);
    things.retain(|t| {
        let left = match &t.what {
            What::Mark(m) if m.kind == Kind::Player => &mut players,
            What::Mark(m) if matches!(m.kind, Kind::Respawn | Kind::Death) => &mut beds,
            _ => return true,
        };
        let shown = *left > 0;
        *left = left.saturating_sub(1);
        shown
    });
    things.truncate(MOST * 4);
    things.retain(|t| important(t) || !hidden(t.at, t.far) || t.far < BEHIND);
    // The nearest first: players and what finding lights before all.
    let first = |t: &Thing| matches!(t.what, What::Found(_, _, true)) || matches!(&t.what, What::Mark(m) if m.kind == Kind::Player) || matches!(t.what, What::Structure { lit: Some(true), .. });
    things.sort_by(|a, b| first(b).cmp(&first(a)).then(a.far.total_cmp(&b.far)));
    // Those that would cover each other are one, the nearest of them, with how many more behind it.
    let mut shown: Vec<(usize, usize)> = Vec::new();
    for (i, t) in things.iter().enumerate() {
        let room = 26.0 * scaled(t.far).0;
        let covers = |k: usize| things[k].screen.distance(t.screen) < room && !matches!(things[k].what, What::Mark(m) if m.kind == Kind::Player);
        match shown.iter().position(|s| covers(s.0)).filter(|_| !first(t)) {
            Some(n) => shown[n].1 += 1,
            None if shown.len() < MOST => shown.push((i, 0)),
            None => {}
        }
    }
    let over = hover.and_then(|h| shown.iter().filter(|(i, _)| things[*i].screen.distance(h) < 13.0).min_by(|a, b| things[a.0].screen.distance(h).total_cmp(&things[b.0].screen.distance(h))).map(|s| s.0));
    let mut taken: Vec<Rect> = shown.iter().map(|(i, _)| Rect::from_center_size(things[*i].screen, vec2(20.0, 20.0))).collect();
    let mut told = None;
    // The farthest first: the nearer over them.
    for (nth, &(i, more)) in shown.iter().enumerate().rev() {
        let t = &things[i];
        let (size, mut k) = scaled(t.far);
        if over != Some(i) && hidden(t.at, t.far) {
            k *= 0.45;
        }
        let (grow, at) = (if over == Some(i) { 1.2 } else { 1.0 }, t.screen);
        let mut name = |text: String, always: bool| {
            let left = at + vec2(layers::BADGE * size + 4.0, -9.0);
            let mine = Rect::from_center_size(at, vec2(20.0, 20.0));
            let free = |sz| (always || !taken.iter().any(|r: &Rect| *r != mine && r.intersects(Rect::from_min_size(left, sz)))).then_some(left);
            taken.extend(layers::map_label(painter, text, 180.0, free));
        };
        let away = |text: String| if t.far > 24.0 { t!("world_map-3d-away", name = text, n = t.far.round() as u64) } else { text };
        match &t.what {
            What::Structure { name: n, id, under, lit } => {
                let face = layers::face_of(ctx, layers::key_of(id), w);
                let k = if *lit == Some(false) { k * 0.3 } else { k };
                let title = || find::label(w, *n).map_or_else(|| structure_name(id, &w.mods), str::to_string);
                if t.far >= DOT && over != Some(i) && *lit != Some(true) {
                    painter.circle(at, 3.2, badges::RING.gamma_multiply(k), Stroke::new(1.0, Color32::from_black_alpha((180.0 * k) as u8)));
                } else {
                    let r = layers::BADGE * size * grow;
                    badges::badge(painter, at, r, face, *under, k);
                    if more > 0 && t.far < DOT {
                        badges::more(painter, at, r, more, k);
                    }
                    if *lit == Some(true) {
                        painter.circle_stroke(at, r + 3.0, Stroke::new(2.5, Color32::WHITE));
                    }
                    if t.far < NAMED && more == 0 && !id.contains("mineshaft") {
                        name(title(), false);
                    }
                }
                if over == Some(i) {
                    told = Some((Sign::Badge(face, *under), away(find::about(w, *n).map_or_else(title, str::to_string))));
                }
            }
            What::Found(_, s, chosen) => {
                if let Some((l, _)) = find::lit_lot(&w.find) {
                    things_view::sign_3d(painter, w, (at, 12.0 * size * grow, k.max(0.75)), s, l, *chosen);
                    if more > 0 {
                        badges::more(painter, at, 12.0 * size * grow, more, k);
                    }
                    if over == Some(i) {
                        told = Some((Sign::Ring(things_view::ring(s)), away(format!("{}\n{}", things::place(w, s), things_view::whereabouts(w, s)))));
                    }
                }
            }
            What::Mark(m) => {
                let sign = layers::draw_mark(painter, at, m, size * grow, k);
                if m.kind == Kind::Player && !m.who.is_empty() {
                    name(if t.far > 60.0 { t!("world_map-3d-away", name = m.who.as_str(), n = t.far.round() as u64) } else { m.who.clone() }, nth < NAMES);
                }
                if over == Some(i) {
                    let text = away(mark_text(m));
                    told = Some((sign, if m.kind == Kind::Player { format!("{text}\n{}", player_hint(o.fly.is_some())) } else { text }));
                }
            }
        }
    }
    let go = over.map(|i| match &things[i].what {
        What::Mark(m) if m.kind == Kind::Player => m.player.and_then(|k| w.layer.players.get(k)).map_or(Go::Place(things[i].at), |p| Go::Player(p.uuid.clone())),
        What::Found(k, ..) => Go::Spot(*k),
        _ => Go::Place(things[i].at),
    });
    (told, go)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a player's sign says opens what they carry: turning round a point, a click; in flight, where a click catches
    /// the mouse, the right button.
    #[test]
    fn player_hints() {
        crate::i18n::set("ru");
        assert_eq!((player_hint(false), player_hint(true)), (t!("world_map-3d-chest-player-click"), t!("world_map-3d-chest-player-right")));
        assert!(player_hint(true).starts_with("Правая кнопка"));
    }
}
