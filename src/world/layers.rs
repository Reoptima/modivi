//! The world window's layers (`world/mod.rs`), as map apps have them (Esri, Leaflet: one base to pick, layers to tick):
//! how the map is coloured, one way at a time with its legend under it, and what it shows over its colours, each a
//! switch with its sign and how many there are, the finer ones under the one they belong to. Also the signs of things
//! (one look on the map, in the panel and in the lists), what the map shows at which zoom (Apple's maps: more as it
//! comes nearer), and the whole map saved as a picture. The choice is remembered (`settings.json`, `world_map`).

use super::map::{to_block, to_screen};
use super::{Win, badges, biome_name, dim_name, finds_line, mark_text, structure_name, find, portal_view, trim};
use crate::game::changes;
use crate::world::chunk;
use crate::ui::icons::Icon;
use crate::world::marks::{Kind, Mark};
use crate::world::cut::{self, Area};
use crate::ui::*;
use crate::world::draw::{self, Paint};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2, vec2};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The map's colours in the panel's order, with their names in `settings.json`.
const PAINTS: [(Paint, &str); 6] = [(Paint::Blocks, "blocks"), (Paint::Time, "time"), (Paint::Age, "age"), (Paint::Size, "size"), (Paint::Edges, "edges"), (Paint::Biome, "biome")];

/// What the map shows at which zoom (`View::scale`, points a block). Farther than `FAR`: the players, the world's spawn
/// and portals, structures as dots, no names but the players'. From `FAR`: structures' outlines and names where they
/// fit, beds, deaths and waypoints, what is worth most. From `NEAR`: containers, opened chests, spawners.
const FAR: f64 = 0.06;
const NEAR: f64 = 1.0;

/// How the map is coloured, and what it shows over its colours: each a switch, the finer ones under the one they
/// belong to. The trim's tab shows the players, marks and finds anyway (they are why chunks stay) and no structures.
#[derive(Clone)]
pub(super) struct Layers {
    pub(super) paint: Paint,     // the map's colours: one at a time
    pub(super) recent: u32,      // with «Когда были»: only where someone was in the last this many days (0: all)
    pub(super) marks: bool,      // the players and their names
    pub(super) more_marks: bool, //   beds, deaths, the world's spawn, Xaero's waypoints
    pub(super) opened: bool,     //   the chests players opened: their traces
    pub(super) structures: bool, // the structures that reach up to the land
    pub(super) deep: bool,       //   and those under it (mineshafts, ancient cities, strongholds…)
    pub(super) spawners: bool,   //   monster spawners, up close
    pub(super) finds: bool,      // what is worth keeping
    pub(super) traders: bool,    // the villagers who trade, and wandering traders
    pub(super) pets: bool,       // mobs with a name, and pets
    pub(super) spawn: bool,      // where monsters can appear (`spawn_view.rs`)
    pub(super) spawn_night: bool, //   and where only at night
    pub(super) portals: bool,     // the Nether portals (`portal_view::layer_row`)
    pub(super) work: Option<String>, // the traders of this work stand out (not remembered)
    root: Option<PathBuf>,       // the game's folder, whose settings remember the choice (None: not remembered)
    counted: Option<(Seen, Counts)>, // how many of each there are, and of what they were counted
    pub(super) more: bool,       // what few look for is open under «Ещё»
    pub(super) f3: bool,         // F3: the debug lines by the pointer, as in the game (not remembered, as there)
    pub(super) borders: bool,    // F3+G: the chunks' borders at any zoom
    all_biomes: bool,            // the panel lists all the biomes, not only those there are most of
    drawn: Option<u64>,          // the pass the panel was last drawn in (`close_outside`)
}

impl Default for Layers {
    fn default() -> Self {
        Layers {
            paint: Paint::Blocks,
            recent: 0,
            marks: true,
            more_marks: true,
            opened: false,
            structures: true,
            deep: false,
            spawners: false,
            finds: true,
            traders: false,
            pets: false,
            spawn: false,
            spawn_night: false,
            portals: true,
            work: None,
            root: None,
            counted: None,
            more: false,
            f3: false,
            borders: false,
            all_biomes: false,
            drawn: None,
        }
    }
}

impl Layers {
    /// The layers as they were left the last time (`settings.json`), or as they start.
    pub(super) fn load(root: &Path) -> Layers {
        let v = crate::game::prefs::setting(root, crate::game::prefs::WORLD_MAP);
        let d = Layers::default();
        let flag = |k: &str, or: bool| v[k].as_bool().unwrap_or(or);
        Layers {
            paint: PAINTS.iter().find(|(_, n)| v["paint"].as_str() == Some(n)).map_or(d.paint, |(p, _)| *p),
            recent: v["recent"].as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| trim::DAYS.contains(n)).unwrap_or(0),
            marks: flag("marks", d.marks),
            more_marks: flag("more_marks", d.more_marks),
            opened: flag("opened", d.opened),
            structures: flag("structures", d.structures),
            deep: flag("deep", d.deep),
            spawners: flag("spawners", d.spawners),
            finds: flag("finds", d.finds),
            traders: flag("traders", d.traders),
            pets: flag("pets", d.pets),
            spawn: flag("spawn", d.spawn),
            spawn_night: flag("spawn_night", d.spawn_night),
            portals: flag("portals", d.portals),
            more: flag("more", false) || flag("opened", false) || flag("deep", false) || flag("spawners", false),
            root: Some(root.to_path_buf()),
            ..d
        }
    }

    /// The choice, as `settings.json` keeps it.
    fn choice(&self) -> serde_json::Value {
        let paint = PAINTS.iter().find(|(p, _)| *p == self.paint).map_or("blocks", |(_, n)| n);
        serde_json::json!({
            "paint": paint, "recent": self.recent, "marks": self.marks, "more_marks": self.more_marks, "opened": self.opened,
            "structures": self.structures, "deep": self.deep, "spawners": self.spawners, "finds": self.finds, "traders": self.traders, "pets": self.pets, "spawn": self.spawn, "spawn_night": self.spawn_night, "portals": self.portals, "more": self.more,
        })
    }

    /// Remembers the choice for the next time (a click's worth: a small file written once).
    fn remember(&self, before_search: Option<(bool, bool)>) {
        if let Some(root) = &self.root {
            let mut choice = self.choice();
            if let Some((structures, spawners)) = before_search {
                choice["structures"] = structures.into();
                choice["spawners"] = spawners.into();
            }
            crate::game::prefs::save_setting(root, crate::game::prefs::WORLD_MAP, choice);
        }
    }
}

/// «Только где были за последние …» (`draw::Scene::recent`): days, 0 for all. Only with «Когда были»: its slider
/// is under it, and the grey would not be explained under other colours.
pub(super) fn recent(l: &Layers) -> u32 {
    if l.paint == Paint::Age { l.recent } else { 0 }
}

/// The slider's steps: the trim's (`trim::DAYS`) from a week up, those shorter than the oldest place players
/// were in this world (`oldest`, days), then all of the time; so it goes one way, from the least shown to all. Only
/// all: no slider.
fn steps(oldest: u32) -> Vec<u32> {
    trim::DAYS.iter().copied().filter(|&d| d > 0 && d < oldest).chain([0]).collect()
}

/// In the Overworld a structure counts as on the land when its top reaches this high: mineshafts the game sinks at
/// least ten blocks under the sea's level (63), ancient cities, strongholds and trial chambers are far lower, while
/// villages, temples, outposts and the sea's monuments come up to it.
const SURFACE: i32 = 58;

/// Whether the map shows a structure (box `chunk::starts`). On the land's top: those that reach up to it, those under
/// it only when asked for (other dimensions have no land above to hide them). Cut at a height (`cut`): only those at
/// that height, on the land or under it, as the cut shows the world there: a village drawn over the trial chambers
/// under it would hide them.
pub(super) fn in_sight(bb: &[i32; 6], overworld: bool, cut: Option<i32>, deep: bool) -> bool {
    match cut {
        Some(y) => (bb[4] - 2..=bb[5] + 4).contains(&y),
        None => deep || !overworld || bb[5] >= SURFACE,
    }
}

/// The height the map is cut at by choice; the Nether is always cut (under its roof), so all of it counts as its top.
pub(super) fn cut(map: &super::Map) -> Option<i32> {
    map.slice.filter(|_| map.dim.id != crate::world::marks::NETHER)
}

// ---------- the signs ----------

/// The signs' colours. Each sign has a dark line around it too (`EDGE`): where its own colour does not stand out from
/// the land (snow, sand), the line does, at least 3 : 1 (WCAG 1.4.11; `tests::signs_stand_out`).
const GOLD: Color32 = Color32::from_rgb(255, 222, 140); // structures
const EDGE: Color32 = Color32::from_black_alpha(205);
const STRONG_COLOR: Color32 = Color32::from_rgb(110, 230, 230); // what a player built or keeps: beacons, diamonds…
const ITEMS_COLOR: Color32 = Color32::from_rgb(200, 150, 90); // containers with things in them
const OPENED_COLOR: Color32 = Color32::from_rgb(168, 160, 142); // the chests players opened: quieter
const BED_COLOR: Color32 = Color32::from_rgb(220, 60, 60);
const DEATH_COLOR: Color32 = Color32::from_rgb(150, 20, 20);
const SPAWN_COLOR: Color32 = Color32::from_rgb(255, 225, 90);

/// The biomes named in the legend: the ones there are most of.
const BIOMES: usize = 4;

/// A player's colour on the map, picked by their name.
fn player_color(key: &str) -> Color32 {
    const COLORS: [Color32; 6] = [
        Color32::from_rgb(255, 214, 64),
        Color32::from_rgb(90, 200, 250),
        Color32::from_rgb(255, 120, 200),
        Color32::from_rgb(170, 130, 255),
        Color32::from_rgb(255, 160, 80),
        Color32::from_rgb(130, 230, 160),
    ];
    let h = key.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    COLORS[h as usize % COLORS.len()]
}

/// Xaero's colours for waypoints (the game's 16 text colours).
fn xaero_color(k: u8) -> Color32 {
    const C: [u32; 16] = [0x000000, 0x0000AA, 0x00AA00, 0x00AAAA, 0xAA0000, 0xAA00AA, 0xFFAA00, 0xAAAAAA, 0x555555, 0x5555FF, 0x55FF55, 0x55FFFF, 0xFF5555, 0xFF55FF, 0xFFFF55, 0xFFFFFF];
    let c = C[k as usize & 15];
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// The colour of a chunk's finds (`chunk::BEACON` …, those the map shows): a portal alone purple, what a player
/// built or keeps turquoise, containers amber, a chest someone opened grey-beige.
fn find_color(f: u8) -> Color32 {
    match () {
        _ if f == chunk::OPENED => OPENED_COLOR,
        _ if f & !chunk::OPENED == chunk::PORTAL => portal_view::COLOR,
        _ if f & cut::STRONG != 0 => STRONG_COLOR,
        _ => ITEMS_COLOR,
    }
}

/// A small diamond with a dark edge: a find, a waypoint, the world's spawn, a portal.
pub(super) fn gem(p: &egui::Painter, at: Pos2, r: f32, color: Color32) {
    let pts = vec![at + vec2(0.0, -r), at + vec2(r, 0.0), at + vec2(0.0, r), at + vec2(-r, 0.0)];
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::new(1.6, EDGE)));
}

/// A player: a circle of their colour in a white ring, a dark one around it.
fn player_sign(p: &egui::Painter, at: Pos2, r: f32, color: Color32) {
    p.circle_stroke(at, r + 1.75, Stroke::new(1.5, EDGE));
    p.circle(at, r, color, Stroke::new(2.0, Color32::WHITE));
}

/// A bed or a respawn anchor: red with its white pillow, a dark line around.
fn bed_sign(p: &egui::Painter, at: Pos2, wide: f32) {
    let r = Rect::from_center_size(at, vec2(wide, (wide * 0.65).round()));
    p.rect(r, 2.0, BED_COLOR, Stroke::new(1.5, EDGE), egui::StrokeKind::Outside);
    p.rect_filled(Rect::from_min_size(r.min, vec2((wide / 3.0).round(), r.height())), 1.0, Color32::WHITE);
}

/// Where a player died last: a dark red cross on a light one (dark red alone is lost on grass and in the dark).
fn death_sign(p: &egui::Painter, at: Pos2, s: f32) {
    let lines = [[at - vec2(s, s), at + vec2(s, s)], [at + vec2(-s, s), at + vec2(s, -s)]];
    for l in lines {
        p.line_segment(l, Stroke::new(6.0, Color32::from_white_alpha(225)));
    }
    for l in lines {
        p.line_segment(l, Stroke::new(3.0, DEATH_COLOR));
    }
}

/// A structure's outline: gold on a dark line (one or the other stands out on any land); dashed for one under the
/// land. `k`: how strong (fainter while finding lights others).
fn outline(p: &egui::Painter, r: Rect, dashed: bool, k: f32) {
    let (dark, gold) = (Stroke::new(3.5, EDGE.gamma_multiply(k)), Stroke::new(1.5, GOLD.gamma_multiply(k)));
    if dashed {
        let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
        let (dash, gap) = if r.width().min(r.height()) < 40.0 { (3.0, 2.5) } else { (7.0, 5.0) };
        p.extend(egui::Shape::dashed_line(&pts, dark, dash, gap));
        p.extend(egui::Shape::dashed_line(&pts, gold, dash, gap));
    } else {
        p.rect_stroke(r, 2.0, dark, egui::StrokeKind::Middle);
        p.rect_stroke(r, 2.0, gold, egui::StrokeKind::Middle);
    }
}

/// A monster spawner: a small dark cage.
fn cage(p: &egui::Painter, at: Pos2, side: f32) {
    let r = Rect::from_center_size(at, vec2(side, side));
    let bars = Stroke::new(1.0, Color32::from_gray(150));
    p.rect(r, 1.0, Color32::from_rgb(25, 28, 36), bars, egui::StrokeKind::Outside);
    p.vline(at.x, r.y_range(), bars);
}

/// Room around words on their plate over the map.
const PAD: egui::Vec2 = vec2(4.0, 1.0);

/// Words over the map, white on a dark plate (seen on snow and on stone alike), cut short with "…" past `width`.
/// `place` puts the plate of a size where it goes, by its top left corner, or leaves it out. The plate drawn, for
/// the words after it to keep off.
pub(super) fn map_label(p: &egui::Painter, text: String, width: f32, place: impl FnOnce(egui::Vec2) -> Option<Pos2>) -> Option<Rect> {
    map_label_in(p, text, Color32::WHITE, width, place)
}

/// The same in another colour than white.
fn map_label_in(p: &egui::Painter, text: String, color: Color32, width: f32, place: impl FnOnce(egui::Vec2) -> Option<Pos2>) -> Option<Rect> {
    let mut job = egui::text::LayoutJob::simple_singleline(text, egui::FontId::proportional(12.5), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let galley = p.layout_job(job);
    let size = galley.size() + 2.0 * PAD;
    let back = Rect::from_min_size(place(size)?, size);
    p.rect_filled(back, 4.0, Color32::from_black_alpha(160));
    p.galley(back.min + PAD, galley, color);
    Some(back)
}

/// A structure lit by finding with vaults in it, as the census read them (trial chambers): its name with how many of
/// them `me` ("you": `vault::me`) opened, and whether that is all of them. None: no vaults there.
fn with_vaults(w: &Win, me: [i32; 4], name: &str, bb: &[i32; 6]) -> Option<(String, bool)> {
    let (mine, all) = super::things::vaults_in(w, me, bb)?;
    (all > 0).then(|| (super::view3d::vault_view::chamber(name, mine, all, w.fair.on), mine == all && !w.fair.on))
}

/// A thing's sign beside the map (in the lists, the layers' panel, a chunk's card, by the pointer): the same as on
/// the map.
#[derive(Clone, Copy)]
pub(super) enum Sign {
    Player(Color32), // the player's colour (`Sign::player`)
    Finds(u8),       // the kind of find (`chunk::BEACON` …)
    Bed,             // beds, deaths and marks: a bed stands for them
    Death,
    Gem(Color32),    // the world's spawn, a waypoint
    Structure,       // structures on the land (a village's badge stands for them)
    Deep,            // those under it (a mineshaft's)
    Badge(badges::Face, bool), // one structure: its own badge, and whether it is under the land
    Spawner,
    Paint(Color32),  // a colour the map paints a place in, as the legend shows it
    Grid,            // the chunks' borders
    Key(&'static str), // a key of the game's, on its cap
    Ring(Color32),     // a thing, a trader, a mob: its badge's ring
    Spawn(u16),        // a kind of «Где могут появиться монстры» (`spawn::ALWAYS`, `NIGHT`)
}

impl Sign {
    pub(super) fn player(name: &str) -> Sign {
        Sign::Player(player_color(name))
    }
}

/// How much bigger a sign under the pointer is drawn: it grows by a quarter in 0.12 s as the pointer comes to it (at
/// once when animations are off). The one the pointer came to last; `popped` lets it go when none is under it.
fn pop(p: &egui::Painter, key: (i32, i32, u8), over: bool) -> f32 {
    if !over {
        return 1.0;
    }
    let ctx = p.ctx();
    let since = crate::ui::since(ctx, egui::Id::unique("world-sign-pop"), Some(key));
    let pass = ctx.cumulative_pass_nr(); // not inside `data_mut`: the context is locked there
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("world-sign-pop-pass"), pass));
    let secs = super::play(0.12) as f64;
    let t = if secs > 0.0 { ((ctx.input(|i| i.time) - since) / secs).clamp(0.0, 1.0) } else { 1.0 };
    if t < 1.0 {
        ctx.request_repaint();
    }
    1.0 + 0.25 * (1.0 - (1.0 - t as f32).powi(2))
}

/// `pop` for the portals' part (`world/portal_view.rs`).
pub(super) fn pop_of(p: &egui::Painter, key: (i32, i32, u8), over: bool) -> f32 {
    pop(p, key, over)
}

/// After the signs are drawn: none under the pointer this pass, so the next one it comes to grows again.
pub(super) fn popped(ctx: &egui::Context) {
    let pass = ctx.cumulative_pass_nr();
    if ctx.data(|d| d.get_temp::<u64>(egui::Id::unique("world-sign-pop-pass"))) != Some(pass) {
        crate::ui::since(ctx, egui::Id::unique("world-sign-pop"), None::<(i32, i32, u8)>);
    }
}

/// A mark's sign beside the map.
pub(super) fn mark_sign(m: &Mark) -> Sign {
    match m.kind {
        Kind::Player => Sign::player(&m.who),
        Kind::Respawn => Sign::Bed,
        Kind::Death => Sign::Death,
        Kind::Spawn => Sign::Gem(SPAWN_COLOR),
        Kind::Waypoint => Sign::Gem(if m.death { DEATH_COLOR } else { xaero_color(m.color) }),
    }
}

/// Draws a sign around `at`, at the size of a line of text.
pub(super) fn paint_sign(p: &egui::Painter, at: Pos2, s: Sign) {
    match s {
        Sign::Player(color) => player_sign(p, at, 5.0, color),
        Sign::Finds(f) => gem(p, at, 6.0, find_color(f)),
        Sign::Bed => bed_sign(p, at, 13.0),
        Sign::Death => death_sign(p, at, 4.0),
        Sign::Gem(color) => gem(p, at, 6.0, color),
        Sign::Structure => badges::badge(p, at, 8.0, badges::Face::Game(badges::Glyph::Village), false, 1.0),
        Sign::Deep => badges::badge(p, at, 8.0, badges::Face::Game(badges::Glyph::Mineshaft), true, 1.0),
        Sign::Badge(face, under) => badges::badge(p, at, 8.0, face, under, 1.0),
        Sign::Spawner => cage(p, at, 9.0),
        Sign::Paint(color) => paint_key(p, at, color),
        Sign::Grid => {
            let r = Rect::from_center_size(at, vec2(13.0, 13.0));
            let line = Stroke::new(1.3, Color32::from_rgb(235, 190, 50));
            p.rect_stroke(r, 1.0, line, egui::StrokeKind::Middle);
            p.vline(at.x, r.y_range(), line);
            p.hline(r.x_range(), at.y, line);
        }
        Sign::Ring(color) => {
            p.circle_filled(at, 7.6, EDGE);
            p.circle(at, 6.5, Color32::from_rgb(0x3B, 0x42, 0x4C), Stroke::new(2.0, color));
        }
        Sign::Spawn(kind) => super::spawn_view::sign(p, at, kind),
        Sign::Key(name) => {
            let r = Rect::from_center_size(at, vec2(20.0, 15.0));
            p.rect(r, 3.0, Color32::from_gray(70), Stroke::new(1.0, EDGE), egui::StrokeKind::Outside);
            p.text(r.center(), egui::Align2::CENTER_CENTER, name, egui::FontId::proportional(12.5), Color32::WHITE); // the map labels' size: no new letters in the font texture
        }
    }
}

/// A colour of the map, as the legend's keys have it.
pub(super) fn paint_key(p: &egui::Painter, at: Pos2, color: Color32) {
    p.rect(Rect::from_center_size(at, vec2(12.0, 12.0)), 2.0, color, Stroke::new(1.0, EDGE), egui::StrokeKind::Outside);
}

/// The room a sign takes before words, and what is left between them.
pub(super) const SIGN_ROOM: f32 = 18.0;
pub(super) const SIGN_GAP: f32 = 6.0;

/// Draws a thing's sign in a list.
pub(super) fn sign(ui: &mut egui::Ui, s: Sign) {
    let h = ui.text_style_height(&egui::TextStyle::Body).max(16.0);
    let (r, _) = ui.allocate_exact_size(vec2(SIGN_ROOM, h), egui::Sense::hover());
    paint_sign(ui.painter(), r.center(), s);
}

/// The room of a sign, empty: as a widget, so the gap after it is the same as after a sign (`add_space` has none).
pub(super) fn keep_room(ui: &mut egui::Ui) {
    ui.allocate_exact_size(vec2(SIGN_ROOM, 1.0), egui::Sense::hover());
}

/// A line with a sign before it (none: its room kept, so the lines keep a column); long words wrap under themselves.
pub(super) fn sign_row(ui: &mut egui::Ui, s: Option<Sign>, text: impl Into<egui::WidgetText>) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = SIGN_GAP;
        match s {
            Some(s) => sign(ui, s),
            None => keep_room(ui),
        }
        ui.add(egui::Label::new(text).wrap());
    });
}

// ---------- over the map ----------

/// Finds, structures and spawners over the map's picture, as much as the zoom has room for (`FAR`, `NEAR`). What the
/// pointer is over, in words.
pub(super) fn draw_things(painter: &egui::Painter, w: &Win, rect: Rect, hover: Option<Pos2>) -> Option<(Sign, String)> {
    let map = w.map.as_ref()?;
    let mut hovered: Option<(Sign, String)> = None;
    draw_finds(painter, w, map, rect, hover, &mut hovered);
    // A structure is kept with the region where it starts, and reaches over into the regions around.
    let ((x0, z0), (x1, z1)) = (to_block(map.view, rect, rect.min), to_block(map.view, rect, rect.max));
    let (rx0, rx1, rz0, rz1) = ((x0 / 512.0).floor() as i32 - 1, (x1 / 512.0).floor() as i32 + 1, (z0 / 512.0).floor() as i32 - 1, (z1 / 512.0).floor() as i32 + 1);
    let near: Vec<&Area> = map.areas.iter().filter(|((rx, rz), _)| (rx0..=rx1).contains(rx) && (rz0..=rz1).contains(rz)).map(|(_, a)| &**a).collect();
    draw_structures(painter, w, map, &near, rect, hover, &mut hovered);
    let (l, trimming, scale) = (&w.layers, w.tab == super::Tab::Trim, map.view.scale);
    // Monster spawners, when asked for and close enough to tell them apart.
    if l.structures && l.spawners && !trimming && scale >= NEAR && !w.fair.on {
        for s in near.iter().flat_map(|a| a.spawners.iter()) {
            let p = to_screen(map.view, rect, s[0] as f64 + 0.5, s[2] as f64 + 0.5);
            if rect.contains(p) {
                cage(painter, p, 7.0);
                if hover.is_some_and(|h| h.distance(p) < 7.0) {
                    hovered = Some((Sign::Spawner, t!("world_layers-spawner", y = s[1])));
                }
            }
        }
    }
    hovered
}

/// The finds over the map, at the middle of their chunks.
fn draw_finds(painter: &egui::Painter, w: &Win, map: &super::Map, rect: Rect, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>) {
    let (l, trimming, scale) = (&w.layers, w.tab == super::Tab::Trim, map.view.scale);
    let ((x0, z0), (x1, z1)) = (to_block(map.view, rect, rect.min), to_block(map.view, rect, rect.max));
    // Finds, at the middle of their chunks: what a player built or keeps from the first zoom of detail, containers only
    // up close (buildings of mods bring many). The chests players opened go with the players' layer: they are their
    // traces, not something worth keeping. The portals' part draws its own (`chunk::PORTAL`).
    let mask = if trimming { u8::MAX } else { (if l.finds { !chunk::OPENED } else { 0 }) | (if l.marks && l.opened { chunk::OPENED } else { 0 }) } & !chunk::PORTAL;
    let mask = if hides_finds(w) { mask & chunk::OPENED } else { mask };
    if scale >= FAR && mask != 0 {
        let mut drawn = 0;
        'finds: for (&(rx, rz), a) in &map.areas {
            if rx < (x0 / 512.0).floor() as i32 - 1 || rx > (x1 / 512.0).floor() as i32 || rz < (z0 / 512.0).floor() as i32 - 1 || rz > (z1 / 512.0).floor() as i32 {
                continue;
            }
            for i in (0..1024).filter(|&i| a.finds[i] & mask != 0) {
                // Fair play: only where players came near (a mod's buildings put empty barrels far off).
                if w.fair.on && !map.fair.near.as_ref().is_some_and(|n| n.near((rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32))) {
                    continue;
                }
                let f = a.finds[i] & mask;
                let (bx, bz) = ((rx * 512 + (i % 32) as i32 * 16 + 8) as f64, (rz * 512 + (i / 32) as i32 * 16 + 8) as f64);
                let p = to_screen(map.view, rect, bx, bz);
                if !rect.contains(p) {
                    continue;
                }
                let strong = f & cut::STRONG != 0;
                if !strong && scale < NEAR {
                    continue;
                }
                let r = if strong { 5.5 } else { 4.0 };
                let over = hover.is_some_and(|h| h.distance(p) < r + 3.0);
                gem(painter, p, r * pop(painter, (bx as i32, bz as i32, 1), over), find_color(f));
                if over {
                    *hovered = Some((Sign::Finds(f), finds_line(f)));
                }
                drawn += 1;
                if drawn > 4000 {
                    break 'finds;
                }
            }
        }
    }
}

/// A structure's badge on the map: its radius, in points.
pub(super) const BADGE: f32 = 10.0;
/// Badges nearer than this (their middles, in points) would cover each other with their "+n" plates (`badges::more`):
/// far out they are one.
const REACH: f32 = BADGE * 3.2;
/// From this zoom the badges have their kinds' names beside them, where they fit.
const NAMED: f64 = 1.5;
/// The kinds named under a badge of several, on hovering it; the rest are counted together.
const KINDS_SAID: usize = 6;

/// A structure's middle, in blocks: the middle of the box of all its parts (`chunk::starts`).
pub(super) fn middle(bb: &[i32; 6]) -> (f64, f64) {
    ((bb[0] + bb[2] + 1) as f64 / 2.0, (bb[1] + bb[3] + 1) as f64 / 2.0)
}

/// What a badge shows: one of the game's kinds, a mod's (by its namespace), or another (by its id).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Key<'a> {
    Game(badges::Glyph),
    Mod(&'a str),
    Other(&'a str),
}

/// The badge of a structure with id `id`.
pub(super) fn key_of(id: &str) -> Key<'_> {
    if let Some(g) = badges::glyph(id) {
        return Key::Game(g);
    }
    match id.split_once(':') {
        Some((ns, _)) if ns != "minecraft" => Key::Mod(ns),
        _ => Key::Other(id),
    }
}

/// The name a mod's structures go by: the mod's (`Win::mods`), else its namespace.
fn mod_name<'a>(ns: &'a str, mods: &'a HashMap<String, String>) -> &'a str {
    mods.get(ns).map_or(ns, String::as_str)
}

/// What is in a badge: the game's drawing, the mod's icon (in the shared icon textures, as the lists of mods have it),
/// or the first letter of the mod's name while it has none (of the structure's, for one of no mod).
pub(super) fn face_of(ctx: &egui::Context, key: Key, w: &Win) -> badges::Face {
    match key {
        Key::Game(g) => badges::Face::Game(g),
        Key::Mod(ns) => {
            let icon = w.icons.get(ns).filter(|url| !url.is_empty()).and_then(|url| crate::ui::images::icon(ctx, url));
            let name = mod_name(ns, &w.mods);
            icon.map_or_else(|| badges::Face::Letter(crate::ui::first_letter(name), crate::ui::letter_color(name)), |(t, uv)| badges::Face::Picture(t, uv))
        }
        Key::Other(id) => {
            let name = id.rsplit([':', '/']).next().unwrap_or(id);
            badges::Face::Letter(crate::ui::first_letter(name), crate::ui::letter_color(name))
        }
    }
}

/// The sign of the structure with id `id` beside the map (a chunk's card): its own badge, as on the map.
pub(super) fn structure_sign(ctx: &egui::Context, w: &Win, id: &str, under: bool) -> Sign {
    Sign::Badge(face_of(ctx, key_of(id), w), under)
}

/// Whether a structure of id `id` and box `bb` is under the land (its badge's ring dashed).
pub(super) fn is_under(id: &str, bb: &[i32; 6], overworld: bool) -> bool {
    id.contains("mineshaft") || overworld && bb[5] < SURFACE
}

/// A structure on the screen, as `gather` takes it: where its badge is, how many of its kind are around (fewer:
/// rarer), and whether it stands alone (one that finding lights).
#[derive(Clone, Copy)]
struct Spot {
    at: Pos2,
    many: usize,
    alone: bool,
}

/// Badges that would cover each other (nearer than `reach`), as one: the rarest of them stays in sight, the others are
/// under it and counted on it ("+n"), as map apps gather their markers (Google's, Mapbox's, Apple's) and seed maps keep
/// the rare in sight. Up close (`apart`) each has its own badge. One that finding lights is never under another.
/// Groups of the spots' indices, the one shown first; the rarest groups first (drawn last: over the rest).
fn gather(spots: &[Spot], reach: f32, apart: bool) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..spots.len()).collect();
    // The rarest first; then by place, so that the same one stays in sight frame after frame.
    order.sort_by(|&a, &b| {
        let (a, b) = (&spots[a], &spots[b]);
        (!a.alone, a.many).cmp(&(!b.alone, b.many)).then(a.at.x.total_cmp(&b.at.x)).then(a.at.y.total_cmp(&b.at.y))
    });
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new(); // the groups by the cell their badge is in
    let cell = |p: Pos2| ((p.x / reach).floor() as i32, (p.y / reach).floor() as i32);
    for i in order {
        let s = spots[i];
        let (cx, cy) = cell(s.at);
        let under = if apart || s.alone {
            None
        } else {
            let around = (cx - 1..=cx + 1).flat_map(|x| (cy - 1..=cy + 1).map(move |y| (x, y)));
            let dist = |g: usize| spots[groups[g][0]].at.distance(s.at);
            around.filter_map(|c| grid.get(&c)).flatten().copied().filter(|&g| !spots[groups[g][0]].alone && dist(g) < reach).min_by(|&a, &b| dist(a).total_cmp(&dist(b)))
        };
        match under {
            Some(g) => groups[g].push(i),
            None => {
                grid.entry((cx, cy)).or_default().push(groups.len());
                groups.push(vec![i]);
            }
        }
    }
    groups
}

/// The badges of several drawn last, by where they are (in points; their middle and their "+n" plate) and where a click
/// on one takes the map: near enough for them to stand apart (`group_at`).
type Groups = Vec<(Pos2, Rect, super::View)>;

/// Whether a point is on a badge at `at`, or on its "+n" plate (`plate`), with a little room around.
fn on_badge(p: Pos2, at: Pos2, plate: Option<Rect>) -> bool {
    p.distance(at) <= BADGE + 2.0 || plate.is_some_and(|r| r.expand(2.0).contains(p))
}

/// Where a click at `at` on a badge of several takes the map (as map apps zoom in on a cluster clicked): the box of
/// its structures over most of the map, at most as near as each has its own badge (`NEAR`).
pub(super) fn group_at(ctx: &egui::Context, at: Pos2) -> Option<super::View> {
    let groups = ctx.data(|d| d.get_temp::<std::sync::Arc<Groups>>(egui::Id::unique("world-groups")))?;
    groups.iter().rev().find(|(p, plate, _)| on_badge(at, *p, Some(*plate))).map(|(_, _, to)| *to)
}

/// The structures over the map (those of the regions `near`): a badge at the middle of each (`badges`), its ring dashed
/// under the land, its frame only when the pointer is on it. Far out, those that would cover each other are one badge,
/// the rarest's, with how many more on it (`gather`); hovered, what they are, and a click takes the map near them. One
/// finding lights stands out in white; while it lights some, the rest are fainter.
fn draw_structures(painter: &egui::Painter, w: &Win, map: &super::Map, near: &[&Area], rect: Rect, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>) {
    let (l, trimming, scale) = (&w.layers, w.tab == super::Tab::Trim, map.view.scale);
    let ctx = painter.ctx();
    let overworld = map.dim.id.ends_with("overworld");
    let list = w.colors.structures.lock().ok();
    let names = list.as_ref().map_or(&[][..], |l| &l.list[..]);
    // Each name's badge, once: the names are a few hundred, the structures thousands.
    let keys: Vec<Key> = names.iter().map(|id| key_of(id)).collect();
    let marks: Vec<&Mark> = w.layer.marks.iter().filter(|m| m.dim == map.dim.id).collect();
    let mut taken: Vec<Rect> = marks.iter().filter(|m| l.marks && m.kind == Kind::Player).map(|m| Rect::from_min_size(to_screen(map.view, rect, m.x as f64, m.z as f64) - vec2(10.0, 10.0), vec2(130.0, 36.0))).collect();
    // Off the screen a frame is not drawn: its dashes would be many at a big zoom.
    let room = rect.expand(8.0);
    struct One<'a> {
        name: u16,
        id: &'a str,
        key: Key<'a>,
        bb: [i32; 6],
        under: bool,
        lit: Option<bool>,
    }
    let mut ones: Vec<One> = Vec::new();
    let mut spots: Vec<Spot> = Vec::new();
    for (name, bb) in near.iter().flat_map(|a| a.starts.iter()) {
        let lit = find::lit(&w.find, *name, bb);
        if lit != Some(true) && (trimming || !l.structures || !in_sight(bb, overworld, cut(map), l.deep) || !shows(w, map, bb)) {
            continue;
        }
        let (x, z) = middle(bb);
        let at = to_screen(map.view, rect, x, z);
        if !room.expand(BADGE).contains(at) {
            continue;
        }
        let id = names.get(*name as usize).map_or("", |s| s.as_str());
        let key = keys.get(*name as usize).copied().unwrap_or(Key::Other(id));
        ones.push(One { name: *name, id, key, bb: *bb, under: is_under(id, bb, overworld), lit });
        spots.push(Spot { at, many: 0, alone: lit == Some(true) });
    }
    // Rare over frequent: how many of each kind there are on the screen and around it.
    let mut many: HashMap<Key, usize> = HashMap::new();
    for o in &ones {
        *many.entry(o.key).or_default() += 1;
    }
    for (s, o) in spots.iter_mut().zip(&ones) {
        s.many = many[&o.key];
    }
    let groups = gather(&spots, REACH, scale >= NEAR);
    let plate = |g: &Vec<usize>| (g.len() > 1).then(|| badges::more_plate(painter, spots[g[0]].at, BADGE, g.len() - 1).0);
    let over = groups.iter().find(|g| hover.is_some_and(|h| on_badge(h, spots[g[0]].at, plate(g))));
    // Names keep off the badges.
    taken.extend(groups.iter().map(|g| Rect::from_center_size(spots[g[0]].at, vec2(BADGE * 2.0, BADGE * 2.0))));
    // The one under the pointer: its frame (each of them, for a badge of several), dashed under the land.
    for &i in over.into_iter().flatten() {
        let bb = &ones[i].bb;
        let r = Rect::from_min_max(to_screen(map.view, rect, bb[0] as f64, bb[1] as f64), to_screen(map.view, rect, bb[2] as f64 + 1.0, bb[3] as f64 + 1.0));
        if r.width() >= 4.0 {
            outline(painter, r.intersect(room), ones[i].under, 1.0);
        }
    }
    let mut clicks: Groups = Vec::new();
    // "You", for the lit chambers' vaults: once a frame, not for each name.
    let me = super::vault::me(&w.layer);
    for g in groups.iter().rev() {
        let (one, at) = (&ones[g[0]], spots[g[0]].at);
        let focus = one.lit == Some(true);
        let k = if one.lit == Some(false) { 0.3 } else { 1.0 };
        let is_over = over.is_some_and(|o| std::ptr::eq(o, g));
        let r = BADGE * pop(painter, (one.bb[0], one.bb[1], 9), is_over);
        if focus {
            // White inside a dark line, as the chunk clicked: seen on snow and on stone alike.
            painter.circle_stroke(at, r + 3.5, Stroke::new(5.0, EDGE));
            painter.circle_stroke(at, r + 3.5, Stroke::new(2.5, Color32::WHITE));
        }
        let face = face_of(ctx, one.key, w);
        badges::badge(painter, at, r, face, one.under, k);
        if g.len() > 1 {
            badges::more(painter, at, r, g.len() - 1, k);
            clicks.push((at, plate(g).unwrap_or(Rect::NOTHING), nearer(map.view, rect, g.iter().map(|&i| middle(&ones[i].bb)))));
        }
        // Near, its kind's name beside it where it fits, as the lists have it; hovered, its variant and its mod too
        // (`find::about`).
        let title = |o: &One| find::label(w, o.name).map_or_else(|| structure_name(o.id, &w.mods), str::to_string);
        if focus || (scale >= NAMED && g.len() == 1 && !one.id.contains("mineshaft") && one.lit.is_none()) {
            let left = at + vec2(BADGE + 4.0, -9.0);
            let mine = Rect::from_center_size(at, vec2(BADGE * 2.0, BADGE * 2.0));
            let free = |size| (focus || !taken.iter().any(|t: &Rect| *t != mine && t.intersects(Rect::from_min_size(left, size)))).then_some(left);
            // Lit, a chamber says how many of its vaults you opened: wider then, green once that is all of them.
            // Only for the lit ones: the census's parts are gone through for each.
            match me.filter(|_| focus).and_then(|me| with_vaults(w, me, &title(one), &one.bb)) {
                Some((words, all)) => taken.extend(map_label_in(painter, words, if all { *crate::ui::GREEN } else { Color32::WHITE }, 320.0, free)),
                None => taken.extend(map_label(painter, title(one), 160.0, free)),
            }
        }
        if is_over && hovered.is_none() {
            let words = if g.len() > 1 {
                // The rarest's name and how many more; under it the kinds of the others, the most first.
                let mut kinds: Vec<(String, usize)> = Vec::new();
                for &i in &g[1..] {
                    let name = title(&ones[i]);
                    match kinds.iter_mut().find(|k| k.0 == name) {
                        Some(k) => k.1 += 1,
                        None => kinds.push((name, 1)),
                    }
                }
                kinds.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
                let mut lines = vec![t!("world_layers-group", name = title(one), n = g.len() - 1)];
                lines.extend(kinds.iter().take(KINDS_SAID).map(|(name, n)| t!("world_layers-group-kind", name = name.as_str(), n = *n)));
                if kinds.len() > KINDS_SAID {
                    lines.push(t!("world_layers-group-other", n = kinds[KINDS_SAID..].iter().map(|k| k.1).sum::<usize>()));
                }
                lines.push(t!("world_layers-group-zoom"));
                lines.join("\n")
            } else {
                find::about(w, one.name).map_or_else(|| structure_name(one.id, &w.mods), str::to_string)
            };
            *hovered = Some((Sign::Badge(face, one.under), words));
        }
    }
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("world-groups"), std::sync::Arc::new(clicks)));
}

/// Where the map goes to show structures with middles `at` apart: their box over most of the map (`rect`), not nearer
/// than each has its own badge (`NEAR`), and not farther than it is (`now`).
pub(super) fn nearer(now: super::View, rect: Rect, at: impl Iterator<Item = (f64, f64)>) -> super::View {
    let (mut x0, mut z0, mut x1, mut z1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, z) in at {
        (x0, z0, x1, z1) = (x0.min(x), z0.min(z), x1.max(x), z1.max(z));
    }
    let fit = (rect.width() as f64 * 0.6 / (x1 - x0).max(1.0)).min(rect.height() as f64 * 0.6 / (z1 - z0).max(1.0));
    super::View { x: (x0 + x1) / 2.0, z: (z0 + z1) / 2.0, scale: fit.min(NEAR).max(now.scale) }
}

/// How many lines down a player's name may go from their sign for want of room: on a server of hundreds the names would
/// run off far from whom they name. One with no room is said when the pointer is on the sign; who came last is first.
const NAMES_DOWN: usize = 4;

/// The marks over the map: players (with their names at any zoom), the world's spawn; from the first zoom of detail
/// their beds and last deaths and Xaero's waypoints. Players' names that would cover each other go one under the
/// other (`NAMES_DOWN`). `hovered`: what the pointer is over, with its sign.
pub(super) fn draw_marks(painter: &egui::Painter, w: &Win, rect: Rect, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>) {
    let Some(map) = w.map.as_ref() else { return };
    let trimming = w.tab == super::Tab::Trim;
    let l = &w.layers;
    let mut labels: Vec<Rect> = Vec::new();
    for m in w.layer.marks.iter().filter(|m| m.dim == map.dim.id) {
        if !trimming && (!l.marks || (m.kind != Kind::Player && !l.more_marks)) {
            continue;
        }
        if matches!(m.kind, Kind::Respawn | Kind::Death | Kind::Waypoint) && map.view.scale < FAR {
            continue;
        }
        let p = to_screen(map.view, rect, m.x as f64 + 0.5, m.z as f64 + 0.5);
        if !rect.expand(10.0).contains(p) {
            continue;
        }
        let over = hover.is_some_and(|h| h.distance(p) < 9.0);
        let g = pop(painter, (m.x, m.z, 2 + m.kind as u8), over);
        let sign = draw_mark(painter, p, m, g, 1.0);
        if m.kind == Kind::Player && !m.who.is_empty() {
            let free = |size: egui::Vec2| {
                let at = |k: usize| p + vec2(8.0, -size.y / 2.0 + k as f32 * (size.y + 1.0));
                (0..NAMES_DOWN).map(at).find(|&at| !labels.iter().any(|l| l.intersects(Rect::from_min_size(at, size))))
            };
            labels.extend(map_label(painter, m.who.clone(), f32::INFINITY, free));
        }
        if over {
            *hovered = Some((sign, mark_text(m)));
        }
    }
}

/// A mark's sign at `p`, `g` times as big, `k` as strong (fainter: far away in 3D).
pub(super) fn draw_mark(painter: &egui::Painter, p: Pos2, m: &Mark, g: f32, k: f32) -> Sign {
    let mut painter = painter.clone();
    painter.multiply_opacity(k);
    match m.kind {
        Kind::Player => {
            let color = player_color(&m.who);
            player_sign(&painter, p, 7.0 * g, color);
            Sign::Player(color)
        }
        Kind::Respawn => {
            bed_sign(&painter, p, (12.0 * g).round());
            Sign::Bed
        }
        Kind::Death => {
            death_sign(&painter, p, 5.0 * g);
            Sign::Death
        }
        Kind::Spawn => {
            gem(&painter, p, 8.0 * g, SPAWN_COLOR);
            Sign::Gem(SPAWN_COLOR)
        }
        Kind::Waypoint => {
            let color = if m.death { DEATH_COLOR } else { xaero_color(m.color) };
            gem(&painter, p, 6.5 * g, color);
            Sign::Gem(color)
        }
    }
}

// ---------- the panel ----------

/// The layers' panel (opened by «Слои» over the map), kept small: the map's colours to pick from a list that opens,
/// with the map as a picture beside it and the legend under it; what the map shows over them, a row each. A click on
/// the map closes it (Esc and «Слои» too, by the map). The choice is remembered.
pub(super) fn panel(ui: &mut egui::Ui, w: &mut Win) {
    let before = w.layers.choice();
    ui.spacing_mut().item_spacing.y = 2.0; // the rows are tall enough to tell apart; so more of them fit
    // In 3D the land has its own colours (`view3d::show_panel`).
    let solid = super::view3d::ready(w);
    ui.horizontal(|ui| {
        caption(ui, &if solid { t!("world_layers-layers") } else { t!("world_layers-colors") });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| crate::ui::in_order(ui, |ui| {
            // The map alone, as the game's F1 hides its screen (the key's button).
            let bare = ui.add(egui::Button::new(crate::ui::icons::atom(Icon::Bare, 16.0)).min_size(vec2(30.0, 24.0)));
            crate::ui::name_for_reader(&bare, || t!("world_layers-bare"));
            if bare.tip(format!("{}\n\n{}", t!("world_layers-bare"), t!("world_layers-bare.tip"))).clicked() {
                (w.bare, w.panel) = (true, false);
            }
            // The map as a picture, in the colours shown.
            let save = egui::Button::new(crate::ui::icons::atom(Icon::Picture, 16.0)).min_size(vec2(30.0, 24.0));
            if !solid && ui.add(save).tip(format!("{}\n\n{}", t!("world_layers-picture"), t!("world_layers-picture.tip"))).clicked() {
                ask_picture(w);
            }
        }));
    });
    if !solid {
        colors(ui, w, ui.available_width() - 30.0); // the list's own arrow is beside
        if let Some(p) = &w.picture {
            hint(ui, p);
        }
        if has_legend(&w.layers) {
            ui.add_space(2.0);
            legend_body(ui, w, true);
        }
    }
    if !solid {
        ui.add_space(6.0);
        caption(ui, &t!("world_layers-layers"));
    }
    let visible = (w.layers.structures, w.layers.spawners);
    switches(ui, w);
    if let Some((structures, spawners)) = &mut w.find.layer {
        if visible.0 != w.layers.structures {
            *structures = w.layers.structures;
        }
        if visible.1 != w.layers.spawners {
            *spawners = w.layers.spawners;
        }
    }
    if w.layers.choice() != before {
        w.layers.remember(w.find.layer);
    }
    close_outside(ui, w);
}

/// The whole dimension as a picture in "Downloads" (the panel's button, or F2 as in the game), in the background.
pub(super) fn ask_picture(w: &mut Win) {
    let Some(map) = w.map.as_ref() else { return };
    w.picture = Some(t!("world_layers-picture-saving"));
    let fog = w.fair.on.then(|| map.fair.near.as_ref().unwrap_or(&crate::world::fair::UNKNOWN));
    w.save = Some(picture(map, w.layers.paint, recent(&w.layers), fog, &w.name, &dim_name(&map.dim.id)));
}

/// The map's colours: the one shown, with its sample, on a button that opens the list of all (one row each, with its
/// sample and what it shows on hovering).
fn colors(ui: &mut egui::Ui, w: &mut Win, width: f32) {
    let paint = w.layers.paint;
    let (name, tip) = paint_words(paint);
    let shown = (egui::Atom::paint(vec2(26.0, 16.0), move |ui, a| swatch(ui.painter(), a.rect.center(), paint)), name);
    let r = egui::ComboBox::from_id_salt("world-paint").width(width).height(400.0).truncate().selected_text(shown).roomy(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (p, _) in PAINTS {
            let (name, tip) = paint_words(p);
            let mut r = row(ui, Pick::Radio(p == w.layers.paint), &|pa, at| swatch(pa, at, p), &name, None, None);
            if let Some(tip) = tip {
                r = r.tip(tip);
            }
            if r.clicked() && p != w.layers.paint {
                w.layers.paint = p;
                redraw(w);
            }
        }
    });
    name_for_reader(&r.response, || t!("world_layers-colors"));
    if let Some(tip) = tip {
        r.response.tip(tip);
    }
}

/// A click on the map, or on another plate over it, closes the panel: it covers the map, and is quick to open again.
fn close_outside(ui: &egui::Ui, w: &mut Win) {
    if clicked_away(ui, &mut w.layers.drawn) {
        w.panel = false;
    }
}

/// Whether there was a click outside `ui` (its visible part and a little around it) on its own layer: not on what
/// opens over it (a list, a hint), and not in the pass `ui` came back in (that click opened it). `drawn`: the pass it
/// was last drawn in.
fn clicked_away(ui: &egui::Ui, drawn: &mut Option<u64>) -> bool {
    let ctx = ui.ctx();
    let pass = ctx.cumulative_pass_nr();
    let opening = drawn.is_none_or(|d| d + 1 < pass);
    *drawn = Some(pass);
    let click = ui.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
    click.is_some_and(|at| !opening && !ui.clip_rect().expand(12.0).contains(at) && ctx.layer_id_at(at) == Some(ui.layer_id()))
}

/// A colour's name, and what it shows in a sentence (for those that need one).
fn paint_words(p: Paint) -> (String, Option<String>) {
    match p {
        Paint::Blocks => (t!("world_layers-colors-blocks"), Some(t!("world_layers-colors-blocks.tip"))),
        Paint::Time => (t!("world_layers-colors-time"), Some(t!("world_layers-colors-time.tip"))),
        Paint::Age => (t!("world_layers-colors-age"), Some(t!("world_layers-colors-age.tip"))),
        Paint::Size => (t!("world_layers-colors-size"), Some(t!("world_layers-colors-size.tip"))),
        Paint::Edges => (t!("world_layers-colors-edges"), Some(t!("world_layers-colors-edges.tip"))),
        Paint::Biome => (t!("world_layers-colors-biome"), None),
    }
}

/// The map in colours `p` (a chunk's card asks it: its colour squares), remembered as a pick in the panel is.
pub(super) fn show_paint(w: &mut Win, p: Paint) {
    if w.layers.paint != p {
        w.layers.paint = p;
        w.layers.remember(w.find.layer);
        redraw(w);
    }
}

/// The name of colours `p`, as the panel has it.
pub(super) fn paint_name(p: Paint) -> String {
    paint_words(p).0
}

/// Fair play (`world/fair.rs`): whether the map shows a structure of box `bb` — one players came near, and in the
/// Overworld only one that reaches up to the land. Without fair play, all.
pub(super) fn shows(w: &Win, map: &super::Map, bb: &[i32; 6]) -> bool {
    !w.fair.on || (map.fair.near.as_ref().is_some_and(|n| n.came_near(bb)) && (!map.dim.id.ends_with("overworld") || bb[5] >= SURFACE))
}

/// The chunks with each kind of find (`chunk::BEACON`…), as the lists beside the map count them: in fair play only
/// where players came near.
pub(super) fn finds_by_kind(w: &mut Win) -> [usize; 7] {
    match counted(w) {
        Some(c) if w.fair.on => c.kinds,
        _ => w.map.as_ref().map_or([0; 7], |m| m.finds),
    }
}

/// Fair play in a world of several players: what is worth keeping may be another's hiding place, so it is not shown.
pub(super) fn hides_finds(w: &Win) -> bool {
    w.fair.on && w.layer.players.len() > 1
}

/// The map's picture is made again in the colours now picked.
fn redraw(w: &mut Win) {
    if let Some(m) = w.map.as_mut() {
        m.dirty = true;
    }
}

/// Whether the colours shown have a legend (all but the blocks' own).
pub(super) fn has_legend(l: &Layers) -> bool {
    l.paint != Paint::Blocks
}

/// The legend of the colours shown at the map's bottom left while the layers' panel is closed: their name, what the
/// colours mean, and for «Когда были» its slider (it fades the rest of the map, so it stays in sight).
pub(super) fn legend(ui: &mut egui::Ui, w: &mut Win) {
    ui.set_max_width(280.0);
    let before = w.layers.recent;
    caption(ui, &paint_words(w.layers.paint).0);
    legend_body(ui, w, false);
    if w.layers.recent != before {
        w.layers.remember(w.find.layer);
    }
}

/// What the colours shown mean: from one end to the other with words for both, the biomes there are most of with how
/// many chunks each has (in the panel the rest open on a click: `in_panel`). What the colours show, in a sentence, is
/// on hovering the colours' button: the legend keeps short.
fn legend_body(ui: &mut egui::Ui, w: &mut Win, in_panel: bool) {
    match w.layers.paint {
        Paint::Time => ramp(ui, &|t| draw::heat(((601f32.powf(t) - 1.0).max(0.0) * 1200.0).max(1.0) as u32), &t!("world_layers-legend-little"), &t!("world_layers-legend-much")),
        Paint::Age => {
            // From today to the oldest place players were in this world, in the colours the map gives those days;
            // grey where nobody stayed.
            let c = counted(w).unwrap_or_default();
            if c.visited == 0 {
                hint(ui, &t!("world_layers-age-nobody"));
            } else if c.oldest == 0 {
                key(ui, draw::age_color(0), &t!("world-legend-today"));
            } else {
                let days = (c.oldest + 1) as f32;
                ramp(ui, &|t| draw::age_color((days.powf(t) - 1.0).round() as u32), &t!("world-legend-today"), &crate::ui::ago(c.oldest as u64 * 86_400));
            }
            key(ui, Color32::from_rgb(92, 93, 97), &t!("world_layers-legend-nobody")); // the map's grey of nobody, on middling land
            recent_slider(ui, w, c.oldest);
        }
        Paint::Size => ramp(ui, &|t| draw::size_color(2f32.powf(t * 8.0).min(255.0) as u8), &size_text(4096), &size_text(1 << 20)),
        Paint::Edges => key(ui, draw::UNFINISHED, &t!("world_layers-legend-edge")),
        Paint::Biome => {
            // The biomes there are most of, with their colours.
            let Some(map) = w.map.as_ref() else { return };
            let names = w.colors.biomes.lock().map(|l| l.list.clone()).unwrap_or_default();
            let mut most: Vec<(usize, usize)> = map.biomes.iter().copied().enumerate().filter(|&(k, n)| k > 0 && n > 0).collect();
            most.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
            let all = in_panel && w.layers.all_biomes;
            for &(k, n) in most.iter().take(if all { most.len() } else { BIOMES }) {
                let name = names.get(k - 1).map_or(String::new(), |id| biome_name(&w.words, id));
                key(ui, map.biome_colors.get(k).copied().unwrap_or(Color32::GRAY), &t!("world_layers-biome-line", name = name, n = n));
            }
            if most.len() > BIOMES {
                let more = if all { t!("world_layers-biome-less") } else { t!("world_layers-biome-more", n = most.len() - BIOMES) };
                if !in_panel {
                    hint(ui, &more);
                } else if ui.add(egui::Button::new(egui::RichText::new(more).color(*ACCENT_TEXT)).frame(false).min_size(vec2(0.0, 22.0))).clicked() {
                    w.layers.all_biomes = !all;
                }
            }
        }
        Paint::Blocks => {}
    }
}

/// «Только где были за последние …»: the rest of the map in grey (`draw::Scene::recent`). Only the steps
/// shorter than the oldest place players were in (`oldest`, days); none in a world younger than a week.
fn recent_slider(ui: &mut egui::Ui, w: &mut Win, oldest: u32) {
    let steps = steps(oldest);
    if steps.len() < 2 {
        return;
    }
    let mut k = steps.iter().position(|&d| d == w.layers.recent).unwrap_or(steps.len() - 1);
    ui.add_space(4.0);
    let words = t!("world_layers-recent", days = steps[k]);
    ui.add(egui::Label::new(&words).wrap());
    ui.spacing_mut().slider_width = (ui.available_width() - 50.0).clamp(120.0, 230.0); // the handle reaches out past it
    let r = crate::ui::slider(ui, "recent", egui::Slider::new(&mut k, 0..=steps.len() - 1).show_value(false));
    // A screen reader says the words over it, not the step's number.
    r.ctx.accesskit_node_builder(r.id, |n| {
        n.set_label(words.clone());
        n.set_value(words);
    });
    let r = r.tip(t!("world_layers-recent.tip"));
    if r.changed() && steps[k] != w.layers.recent {
        w.layers.recent = steps[k];
        redraw(w);
    }
}

/// How many of each thing there are in the dimension shown: a number beside each switch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Counts {
    players: usize,
    more: usize,       // beds, deaths, the world's spawn, waypoints
    opened: usize,     // chunks with a chest a player opened
    structures: usize, // on the land (all, in other dimensions)
    deep: usize,       // under the land
    spawners: usize,
    finds: usize, // chunks with something worth keeping
    visited: usize, // chunks players stayed in (`Area::inhabited`)
    oldest: u32,    // days since the game last saved the one of them saved longest ago
    kinds: [usize; 7], // fair play: chunks with each kind of find (`chunk::BEACON`…) where players came near
}

/// What the counts were counted of: the dimension, the regions read, their finds, the marks, today.
type Seen = (usize, usize, [usize; 7], usize, u16, u32);

/// Counts the things of a dimension (`dim`): its marks, and in its regions the structures, spawners, chunks with
/// finds (not those of `own`: another part counts them), the chunks players stayed in and how long ago (`today`) the
/// oldest of them was saved.
fn counts(areas: &HashMap<(i32, i32), Box<Area>>, marks: &[Mark], dim: &str, own: u8, today: u16) -> Counts {
    let overworld = dim.ends_with("overworld");
    let mut c = Counts::default();
    for m in marks.iter().filter(|m| m.dim == dim) {
        if m.kind == Kind::Player { c.players += 1 } else { c.more += 1 }
    }
    for a in areas.values() {
        for (_, bb) in &a.starts {
            if overworld && bb[5] < SURFACE { c.deep += 1 } else { c.structures += 1 }
        }
        c.spawners += a.spawners.len();
        for &f in a.finds.iter().filter(|f| **f != 0) {
            c.opened += (f & chunk::OPENED != 0) as usize;
            c.finds += (f & !chunk::OPENED & !own != 0) as usize;
        }
        for i in (0..1024).filter(|&i| a.state[i] & cut::HERE != 0 && a.inhabited[i] > 0) {
            c.visited += 1;
            if a.saved[i] > 0 {
                c.oldest = c.oldest.max(today.saturating_sub(a.saved[i]) as u32);
            }
        }
    }
    c
}

/// The counts of the dimension shown, counted again only when what they are of changes.
fn counted(w: &mut Win) -> Option<Counts> {
    let map = w.map.as_ref()?;
    let today = draw::today();
    let fair = if w.fair.on { map.fair.made + 1 } else { 0 };
    let seen: Seen = (w.dim, map.areas.len(), map.finds, w.layer.marks.len(), today, fair);
    if let Some((s, c)) = &w.layers.counted
        && *s == seen
    {
        return Some(*c);
    }
    let mut c = counts(&map.areas, &w.layer.marks, &map.dim.id, chunk::PORTAL, today); // the portals' part counts its own
    // Fair play counts only what it shows: the numbers would tell of the rest. Finds too only where players came near:
    // the empty barrels a mod's buildings put far off would pass for traces of players.
    if w.fair.on {
        c.structures = map.areas.values().flat_map(|a| a.starts.iter()).filter(|(_, bb)| shows(w, map, bb)).count();
        (c.deep, c.spawners) = (0, 0);
        let near = map.fair.near.as_ref().unwrap_or(&crate::world::fair::UNKNOWN);
        let (mut finds, mut opened) = (0, 0);
        for (&(rx, rz), a) in &map.areas {
            for i in (0..1024).filter(|&i| a.finds[i] != 0) {
                if !near.near((rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32)) {
                    continue;
                }
                let f = a.finds[i];
                finds += usize::from(f & !chunk::OPENED & !chunk::PORTAL != 0);
                opened += usize::from(f & chunk::OPENED != 0);
                for (k, n) in c.kinds.iter_mut().enumerate() {
                    *n += usize::from(f >> k & 1 == 1);
                }
            }
        }
        (c.finds, c.opened) = (if hides_finds(w) { 0 } else { finds }, opened);
    }
    w.layers.counted = Some((seen, c));
    Some(c)
}

/// The switches of what the map shows over its colours, each with its sign and how many; the finer ones under
/// theirs, greyed while it is off; a word when the map is too far out to show what is switched on. What few look for
/// (the chests opened, the structures under the land: a cut shows those at its height anyway, monster spawners) is
/// folded under «Ещё» (NN/g: progressive disclosure).
fn switches(ui: &mut egui::Ui, w: &mut Win) {
    let Some(c) = counted(w) else { return };
    let Some(map) = w.map.as_ref() else { return };
    let scale = map.view.scale;
    let at_height = cut(map).map(|y| t!("world_layers-at-height", y = y));
    let first = w.layer.marks.iter().find(|m| m.kind == Kind::Player && m.dim == map.dim.id).map_or(String::new(), |m| m.who.clone());
    let closer = t!("world_layers-closer");
    let far = |on: bool, from: f64| (on && scale < from).then_some(closer.as_str());
    ui.spacing_mut().item_spacing.y = 0.0; // rows of 24 points side by side: each still a whole target
    let l = &mut w.layers;
    let notes = [far(l.more_marks, FAR), far(l.opened, NEAR), far(l.spawners, NEAR), far(l.finds, FAR)];
    switch(ui, &mut l.marks, Sign::player(&first), &t!("world_layers-layer-marks"), Some(c.players), None);
    under(ui, l.marks, |ui| {
        switch(ui, &mut l.more_marks, Sign::Bed, &t!("world_layers-layer-more-marks"), Some(c.more), notes[0]);
    });
    switch(ui, &mut l.structures, Sign::Structure, &t!("world_layers-layer-structures"), Some(c.structures), at_height.as_deref());
    portal_view::layer_row(ui, w);
    let (fair, hidden_finds) = (w.fair.on, hides_finds(w));
    let l = &mut w.layers;
    let finds = ui.add_enabled_ui(!hidden_finds, |ui| switch(ui, &mut l.finds, Sign::Finds(chunk::BEACON), &t!("world_layers-layer-finds"), Some(c.finds), notes[3])).inner;
    if hidden_finds {
        finds.on_disabled_hover_text(t!("world_layers-fair-hidden"));
    } else {
        finds.tip(format!("{}\n\n{}", t!("world-finds.text"), t!("world_layers-in-chunks")));
    }
    // Read once the layers are looked at: the mobs' files are quick (`things.rs`).
    super::things::want(w, false);
    let (traders, pets) = super::things::counts(w);
    let l = &mut w.layers;
    if switch(ui, &mut l.traders, Sign::Ring(super::things_view::TRADER), &t!("world_layers-layer-traders"), traders, None).tip(t!("world_layers-layer-traders.tip")).clicked() {
        l.work = None; // all of them again
    }
    switch(ui, &mut l.pets, Sign::Ring(super::things_view::MOB), &t!("world_layers-layer-pets"), pets, None).tip(t!("world_layers-layer-pets.tip"));
    super::spawn_view::layer_row(ui, w);
    let l = &mut w.layers;
    if row(ui, Pick::Fold(l.more), &|_, _| {}, &t!("world_layers-more"), None, None).tip(t!("world_layers-more.tip")).clicked() {
        l.more = !l.more;
    }
    if l.more {
        under(ui, true, |ui| {
            ui.add_enabled_ui(l.marks, |ui| {
                switch(ui, &mut l.opened, Sign::Finds(chunk::OPENED), &t!("world_layers-layer-opened"), Some(c.opened), notes[1]).tip(t!("world_layers-layer-opened.tip"));
            });
            // Fair play keeps what is under the land to itself: greyed, saying why.
            ui.add_enabled_ui(l.structures && !fair, |ui| {
                let deep = switch(ui, &mut l.deep, Sign::Deep, &t!("world_layers-layer-deep"), Some(c.deep), None);
                let spawners = switch(ui, &mut l.spawners, Sign::Spawner, &t!("world_layers-layer-spawners"), Some(c.spawners), notes[2]);
                if fair {
                    deep.on_disabled_hover_text(t!("world_layers-fair-hidden"));
                    spawners.on_disabled_hover_text(t!("world_layers-fair-hidden"));
                } else {
                    deep.tip(t!("world_layers-layer-deep.tip"));
                    spawners.tip(t!("world_layers-layer-spawners.tip"));
                }
            });
            // The game's own keys, each a switch here too.
            switch(ui, &mut l.f3, Sign::Key("F3"), &t!("world_layers-f3"), None, None).tip(t!("world_layers-f3.tip"));
            switch(ui, &mut l.borders, Sign::Grid, &t!("world_layers-borders"), None, None).tip(t!("world_layers-borders.tip"));
        });
    }
}

/// The finer switches under theirs: indented, and greyed while `on` (the one above) is off.
fn under(ui: &mut egui::Ui, on: bool, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_enabled_ui(on, |ui| {
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.vertical(|ui| add(ui));
        });
    });
}

/// A switch of the layers' panel: a check, the thing's sign as the map draws it, its name, how many there are (None:
/// not counted), `note` under the name in grey. The whole row takes the click. A row of another part looks the same
/// made with it (the portals': `Sign::Finds(chunk::PORTAL)`).
pub(super) fn switch(ui: &mut egui::Ui, on: &mut bool, sign: Sign, text: &str, count: Option<usize>, note: Option<&str>) -> egui::Response {
    let mut r = row(ui, Pick::Check(*on), &|p, at| paint_sign(p, at, sign), text, count, note);
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r
}

/// A line of a legend in the panel, as its switches are (the sign, the words, how many), but nothing to click.
pub(super) fn legend_row(ui: &mut egui::Ui, sign: Sign, text: &str, count: Option<usize>) {
    row(ui, Pick::Key, &|p, at| paint_sign(p, at, sign), text, count, None);
}

/// What a row of the panel has in front: a radio's dot (one of a kind), a check (each on its own), a triangle that
/// opens what is folded under it, or nothing (a legend's line).
#[derive(Clone, Copy)]
enum Pick {
    Radio(bool),
    Check(bool),
    Fold(bool),
    Key,
}

/// A row of the panel to click as a whole, at least 24 points high (WCAG's least; the panel keeps small): its mark, a sign,
/// words that wrap, a number at the right, a grey note under the words.
fn row(ui: &mut egui::Ui, mark: Pick, sign: &dyn Fn(&egui::Painter, Pos2), text: &str, count: Option<usize>, note: Option<&str>) -> egui::Response {
    let width = ui.available_width();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let (color, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
    let number = count.map(|n| ui.painter().layout_no_wrap(n.to_string(), font.clone(), weak));
    let lead = 56.0; // the mark and the sign
    let room = (width - lead - number.as_ref().map_or(4.0, |g| g.size().x + 12.0)).max(60.0);
    let words = ui.painter().layout(text.to_owned(), font.clone(), color, room);
    let below = note.map(|n| ui.painter().layout(n.to_owned(), font, weak, room));
    let (first, tall) = (words.size().y / words.rows.len().max(1) as f32, words.size().y + below.as_ref().map_or(0.0, |g| g.size().y));
    let sense = if matches!(mark, Pick::Key) { egui::Sense::hover() } else { egui::Sense::click() };
    let (rect, resp) = ui.allocate_exact_size(vec2(width, (tall + 4.0).max(24.0)), sense);
    let label = |n: Option<usize>| n.map_or(text.to_owned(), |n| format!("{text}, {n}"));
    match mark {
        Pick::Radio(on) => resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), on, text)),
        Pick::Check(on) => resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), on, text)),
        Pick::Fold(open) => resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), open, text)),
        Pick::Key => resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, ui.is_enabled(), label(count))),
    }
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let p = ui.painter();
    let v = ui.visuals();
    if (resp.hovered() || resp.has_focus()) && !matches!(mark, Pick::Key) {
        p.rect_filled(rect, 6.0, v.widgets.hovered.weak_bg_fill.gamma_multiply(0.7));
    }
    let top = rect.center().y - tall / 2.0;
    let line = top + first / 2.0;
    let at = pos2(rect.left() + 12.0, line);
    // Off: a grey ring or box (at least 3 : 1 on the panel); on: filled with the app's green.
    let ring = Stroke::new(1.5, v.weak_text_color());
    match mark {
        Pick::Radio(on) => {
            p.circle_stroke(at, 8.0, if on { Stroke::new(1.5, ACCENT) } else { ring });
            if on {
                p.circle_filled(at, 4.5, ACCENT);
            }
        }
        Pick::Fold(open) => {
            // Flatter than it is long, a little off the middle, as it always was here.
            let (a, b) = if open { (vec2(-5.0, -3.0), vec2(5.0, 4.0)) } else { (vec2(-3.0, -5.0), vec2(4.0, 5.0)) };
            fold_arrow(p, Rect::from_min_max(at + a, at + b), open, v.text_color());
        }
        Pick::Check(on) => {
            let b = Rect::from_center_size(at, vec2(17.0, 17.0));
            if on {
                p.rect_filled(b, 4.0, ACCENT);
                let tick = vec![b.left_center() + vec2(3.5, 0.5), b.center_bottom() + vec2(-1.0, -4.0), b.right_top() + vec2(-3.5, 4.5)];
                p.add(egui::Shape::line(tick, Stroke::new(2.2, Color32::WHITE)));
            } else {
                p.rect_stroke(b, 4.0, ring, egui::StrokeKind::Inside);
            }
        }
        Pick::Key => {}
    }
    sign(p, pos2(rect.left() + 39.0, line));
    let words_high = words.size().y;
    p.galley(pos2(rect.left() + lead, top), words, color);
    if let Some(g) = below {
        p.galley(pos2(rect.left() + lead, top + words_high), g, weak);
    }
    if let Some(g) = number {
        p.galley(pos2(rect.right() - g.size().x - 6.0, line - g.size().y / 2.0), g, weak);
    }
    resp
}

/// A small sample of a way to colour the map, beside its name: a few of its colours side by side.
fn swatch(p: &egui::Painter, at: Pos2, paint: Paint) {
    let colors: Vec<Color32> = match paint {
        Paint::Blocks => vec![Color32::from_rgb(95, 159, 53), Color32::from_rgb(63, 118, 228), Color32::from_rgb(219, 207, 163), Color32::from_gray(125)],
        Paint::Time => [0u32, 30, 120, 600].iter().map(|m| draw::heat(m * 1200)).collect(),
        Paint::Age => [0u32, 14, 90, 365].iter().map(|&d| draw::age_color(d)).collect(),
        Paint::Size => [1u8, 8, 64, 255].iter().map(|&s| draw::size_color(s)).collect(),
        Paint::Edges => vec![Color32::from_gray(110), Color32::from_gray(110), draw::UNFINISHED],
        Paint::Biome => ["plains", "forest", "desert", "ocean", "snowy_plains"].iter().map(|b| draw::biome_color(b)).collect(),
    };
    let r = Rect::from_center_size(at, vec2(22.0, 14.0));
    let part = r.width() / colors.len() as f32;
    for (k, c) in colors.iter().enumerate() {
        p.rect_filled(Rect::from_min_size(pos2(r.left() + part * k as f32, r.top()), vec2(part + 0.5, r.height())), 0.0, *c);
    }
    p.rect_stroke(r, 2.0, Stroke::new(1.0, EDGE), egui::StrokeKind::Outside);
}

/// A line of the legend: a colour in a small square with a dark edge, and what it means (wrapped), as high as its
/// words (a row of widgets would be as high as a button).
fn key(ui: &mut egui::Ui, color: Color32, text: &str) {
    let width = ui.available_width();
    let words = ui.painter().layout(text.to_owned(), egui::TextStyle::Body.resolve(ui.style()), ui.visuals().text_color(), (width - 22.0).max(60.0));
    let first = words.size().y / words.rows.len().max(1) as f32;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, words.size().y), egui::Sense::hover());
    // Painted words: a screen reader is given them as a line of text.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, text));
    let at = pos2(rect.left() + 7.0, rect.top() + first / 2.0);
    ui.painter().rect(Rect::from_center_size(at, vec2(12.0, 12.0)), 2.0, color, Stroke::new(1.0, EDGE), egui::StrokeKind::Outside);
    ui.painter().galley(pos2(rect.left() + 22.0, rect.top()), words, ui.visuals().text_color());
}

/// The colours of a layer, from one end (`left`) to the other (`right`): `color` of 0..=1.
fn ramp(ui: &mut egui::Ui, color: &dyn Fn(f32) -> Color32, left: &str, right: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width().min(260.0), 12.0), egui::Sense::hover());
    let n = 40;
    for k in 0..n {
        let c = color(k as f32 / (n - 1) as f32);
        let x = rect.left() + rect.width() * k as f32 / n as f32;
        ui.painter().rect_filled(Rect::from_min_size(pos2(x, rect.top()), vec2(rect.width() / n as f32 + 0.5, rect.height())), 0.0, c);
    }
    let (row, resp) = ui.allocate_exact_size(vec2(rect.width(), 20.0), egui::Sense::hover());
    // Painted words at the ends: a screen reader is given each as a line of text.
    let half = |left: bool| if left { row.with_max_x(row.center().x) } else { row.with_min_x(row.center().x) };
    for (end, words) in [(true, left), (false, right)] {
        let r = ui.interact(half(end), resp.id.with(end), egui::Sense::hover());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, words));
    }
    let (font, weak) = (egui::TextStyle::Body.resolve(ui.style()), ui.visuals().weak_text_color());
    ui.painter().text(row.left_center(), egui::Align2::LEFT_CENTER, left, font.clone(), weak);
    ui.painter().text(row.right_center(), egui::Align2::RIGHT_CENTER, right, font, weak);
}

// ---------- the map as a picture ----------

/// A picture of the map to save: its pixels, width, height and file.
pub(super) type Picture = (Vec<u8>, u32, u32, PathBuf);

/// The whole dimension as a picture in the colours shown, to be saved in "Downloads" (`save_picture`, in the
/// background).
fn picture(map: &super::Map, paint: Paint, recent: u32, fog: Option<&crate::world::fair::Near>, world: &str, dim: &str) -> Option<Picture> {
    let scene = draw::Scene {
        tiles: &map.tiles,
        areas: &map.areas,
        present: &map.present,
        outline: &map.outline,
        codes: None,
        paint,
        back: Color32::TRANSPARENT,
        today: draw::today(),
        biomes: &map.biome_colors,
        recent,
        lit_biome: None,
        after: false,
        fog,
    };
    let (raw, w, h) = render(&scene)?;
    Some((raw, w, h, free_name(&crate::share::pack::downloads_dir(), world, dim)?))
}

/// The pixels of all the regions of a scene, a pixel for 16 blocks (more for a very big world: at most 4096 pixels a
/// side): RGBA, width, height. None: no regions.
fn render(scene: &draw::Scene) -> Option<(Vec<u8>, u32, u32)> {
    let present = scene.present;
    let (rx0, rx1) = (present.iter().map(|k| k.0).min()?, present.iter().map(|k| k.0).max()?);
    let (rz0, rz1) = (present.iter().map(|k| k.1).min()?, present.iter().map(|k| k.1).max()?);
    let (wide, high) = ((rx1 - rx0 + 1) as f64 * 512.0, (rz1 - rz0 + 1) as f64 * 512.0);
    let bpp = 16f64.max(wide.max(high) / 4096.0);
    let (w, h) = ((wide / bpp).ceil() as usize, (high / bpp).ceil() as usize);
    let img = draw::compose(scene, rx0 as f64 * 512.0, rz0 as f64 * 512.0, bpp, 0, w, h);
    Some((img.pixels.iter().flat_map(|c| c.to_array()).collect(), w as u32, h as u32))
}

/// A file in `dir` for the picture of a world's dimension, "world — dimension.png", numbered when that is taken; what
/// Windows does not allow in a name becomes "_".
pub(super) fn free_name(dir: &Path, world: &str, dim: &str) -> Option<PathBuf> {
    let name = format!("{world} — {dim}").replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
    (1..1000).map(|k| dir.join(if k == 1 { format!("{name}.png") } else { format!("{name} ({k}).png") })).find(|p| !p.exists())
}

/// Writes the picture; the words to show: where it went, or why not.
pub(super) fn save_picture(p: Option<Picture>) -> String {
    let Some((raw, w, h, path)) = p else { return t!("world_layers-picture-none") };
    match image::save_buffer(&path, &raw, w, h, image::ExtendedColorType::Rgba8) {
        Ok(()) => t!("world_layers-picture-saved", file = changes::name(&path)),
        Err(e) => t!("world_layers-picture-failed", error = e.to_string()),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::testkit::contrast;
    use crate::world::draw::{Kept, Scene, Tile};
    use std::collections::HashSet;
    use std::sync::Arc;

    /// The legend's painted lines and the ends of its ramps are told to a screen reader as lines of text.
    #[test]
    fn the_legend_is_told() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            key(ui, Color32::RED, "Тут никто не задерживался");
            ramp(ui, &|_| Color32::BLUE, "Мало", "Долго");
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.take().expect("AccessKit is on");
        for words in ["Тут никто не задерживался", "Мало", "Долго"] {
            assert!(crate::testkit::node(&tree, words).is_some(), "{words}");
        }
    }

    /// The choice is remembered in the game's settings and comes back as it was; a spoilt one starts as new.
    #[test]
    fn choice_remembered() {
        let root = crate::testkit::temp("layers-choice");
        let fresh = Layers::load(&root);
        assert_eq!(fresh.choice(), Layers::default().choice(), "nothing kept: as they start");
        let mut l = fresh;
        (l.paint, l.recent, l.marks, l.opened, l.deep, l.finds, l.more, l.portals) = (Paint::Age, 30, false, true, true, false, true, false);
        l.remember(None);
        let back = Layers::load(&root);
        assert_eq!(back.choice(), l.choice());
        assert_eq!((back.paint, back.recent, back.portals), (Paint::Age, 30, false), "the portals switched off are kept as the others");
        // A number that is not a step, a colour not known: as they start.
        crate::game::prefs::save_setting(&root, crate::game::prefs::WORLD_MAP, serde_json::json!({ "paint": "rainbow", "recent": 12, "deep": "yes" }));
        let odd = Layers::load(&root);
        assert_eq!((odd.paint, odd.recent, odd.deep), (Paint::Blocks, 0, false));
        // Not loaded from a game (`Default`): nothing is written anywhere.
        Layers::default().remember(None);
        (l.structures, l.spawners, l.portals) = (true, true, true);
        l.remember(Some((false, false)));
        let back = Layers::load(&root);
        assert!(back.portals && !back.structures && !back.spawners);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// On the land's top the structures that reach up to it, those under it when asked for; cut at a height only those
    /// at it, whatever the switch; the Nether and other dimensions have no land above.
    #[test]
    fn structures_by_height() {
        let (village, chambers) = ([0, 0, 100, 100, 62, 80], [0, 0, 50, 50, -40, -20]);
        assert!(in_sight(&village, true, None, false) && !in_sight(&chambers, true, None, false));
        assert!(in_sight(&chambers, true, None, true), "the underground ones asked for");
        assert!(in_sight(&chambers, false, None, false), "no land above");
        assert!(!in_sight(&village, true, Some(-30), true), "cut under the land: the village is not there");
        assert!(in_sight(&chambers, true, Some(-30), false), "the chambers are, with the switch off too");
        assert!(in_sight(&village, true, Some(70), false) && !in_sight(&chambers, true, Some(70), true));
    }

    /// The panel closes on a click on the map around it, not on one inside it, nor on the click that opened it.
    #[test]
    fn closes_on_a_click_away() {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let click = |at: Pos2| {
            let press = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            vec![egui::Event::PointerMoved(at), press(true), press(false)]
        };
        let mut drawn = None;
        let mut frame = |events: Vec<egui::Event>, panel: bool| {
            let mut away = false;
            let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                // The world's window, the panel at its top left.
                egui::Area::new(egui::Id::unique("window")).fixed_pos(Pos2::ZERO).show(ui.ctx(), |ui| {
                    ui.set_min_size(screen.size());
                    if panel {
                        let r = Rect::from_min_size(pos2(10.0, 10.0), vec2(300.0, 300.0));
                        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
                        child.set_clip_rect(r);
                        away = clicked_away(&child, &mut drawn);
                    }
                });
            });
            out.textures_delta.clear(); // no painter here
            away
        };
        assert!(!frame(Vec::new(), false));
        assert!(!frame(click(pos2(500.0, 300.0)), true), "the click that opened it");
        assert!(!frame(Vec::new(), true));
        assert!(!frame(click(pos2(100.0, 100.0)), true), "a click in the panel");
        assert!(frame(click(pos2(500.0, 300.0)), true), "a click on the map");
    }

    /// Only «Когда были» greys what is older; the slider goes from a week to a year, then all.
    #[test]
    fn recent_only_with_age() {
        let mut l = Layers { recent: 90, ..Default::default() };
        assert_eq!(recent(&l), 0, "under the blocks' colours nothing is grey");
        l.paint = Paint::Age;
        assert_eq!(recent(&l), 90);
        assert_eq!(steps(400), [7, 30, 90, 180, 365, 0]);
        assert_eq!(steps(30), [7, 0], "a month old: a week, or all");
        assert_eq!(steps(15), [7, 0]);
        assert_eq!(steps(7), [0], "a week old: no slider");
    }

    /// The numbers beside the switches: marks of this dimension only, structures on and under the land, chunks with
    /// opened chests and with finds (a portal is not one when the portals' part counts them).
    #[test]
    fn counted() {
        let mut a = Area { starts: vec![(0, [0, 0, 40, 40, 60, 80]), (1, [100, 100, 140, 140, 10, 40])], spawners: vec![[5, 20, 5]], ..Default::default() };
        (a.finds[0], a.finds[1], a.finds[2], a.finds[3]) = (chunk::BEACON, chunk::OPENED, chunk::PORTAL, chunk::ITEMS | chunk::OPENED);
        // Players stayed in chunks 5 (saved 3 days before day 100) and 6 (15 days before); chunk 7 was only saved
        // (a mod made it ahead), 60 days before: it is not one of theirs, nor is a chunk not in the file (8).
        a.state[5..8].fill(cut::HERE);
        (a.inhabited[5], a.inhabited[6], a.inhabited[8]) = (600, 30, 900);
        (a.saved[5], a.saved[6], a.saved[7], a.saved[8]) = (97, 85, 40, 10);
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        let mark = |kind, dim: &str| Mark { kind, dim: dim.into(), ..Default::default() };
        let marks = [mark(Kind::Player, "minecraft:overworld"), mark(Kind::Death, "minecraft:overworld"), mark(Kind::Spawn, "minecraft:overworld"), mark(Kind::Player, "minecraft:the_nether")];
        let c = counts(&areas, &marks, "minecraft:overworld", 0, 100);
        assert_eq!(c, Counts { players: 1, more: 2, opened: 2, structures: 1, deep: 1, spawners: 1, finds: 3, visited: 2, oldest: 15, kinds: [0; 7] });
        assert_eq!(counts(&areas, &marks, "minecraft:overworld", chunk::PORTAL, 100).finds, 2);
        let nether = counts(&areas, &marks, "minecraft:the_nether", 0, 100);
        assert_eq!((nether.players, nether.more, nether.structures, nether.deep), (1, 0, 2, 0), "no land above in the Nether");
    }

    /// How a sign of these colours stands out on the land where it stands out least (WCAG 1.4.11 asks 3 : 1): by its
    /// own colours or by the dark line around it (`EDGE`, laid over the land), whichever stands out more. And that land.
    pub(in crate::world) fn least_on_land(sign: &[Color32]) -> (f64, &'static str) {
        let over = |land: Color32| {
            let m = |v: u8| (v as f32 * (1.0 - EDGE.a() as f32 / 255.0)) as u8;
            Color32::from_rgb(m(land.r()), m(land.g()), m(land.b()))
        };
        let lands = [
            ("grass", Color32::from_rgb(70, 120, 50)),
            ("plains", Color32::from_rgb(140, 195, 90)),
            ("snow", Color32::from_rgb(235, 240, 245)),
            ("sand", Color32::from_rgb(219, 207, 163)),
            ("water", Color32::from_rgb(50, 90, 200)),
            ("deep ocean", Color32::from_rgb(30, 50, 140)),
            ("stone", Color32::from_gray(125)),
            ("netherrack", Color32::from_rgb(110, 50, 50)),
        ];
        let best = |land: Color32| sign.iter().map(|&c| contrast(c, land)).fold(contrast(over(land), land), f64::max);
        lands.into_iter().map(|(name, land)| (best(land), name)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or((0.0, ""))
    }

    /// Each sign stands out on every kind of land: the bed has its white pillow too (the Nether's red rock is as dark
    /// as the bed). The portals' purple is theirs (`portal_view::COLOR`).
    #[test]
    fn signs_stand_out() {
        let signs: [&[Color32]; 7] = [&[GOLD], &[badges::RING, badges::FILL], &[STRONG_COLOR], &[ITEMS_COLOR], &[SPAWN_COLOR], &[OPENED_COLOR], &[BED_COLOR, Color32::WHITE]];
        for sign in signs {
            let (least, land) = least_on_land(sign);
            assert!(least >= 3.0, "{sign:?} on {land}: {least:.2}");
        }
    }

    /// The map as a picture: the regions' pixels at a pixel for 16 blocks, a free name in the folder, a PNG written.
    #[test]
    fn picture_saved() {
        let dir = crate::testkit::temp("layers-picture");
        let green = Color32::from_rgb(40, 200, 40);
        let mut kept = Kept::default();
        kept.levels[0] = Some(Arc::new(Tile { side: 32, px: vec![green; 32 * 32], heights: Vec::new(), gaps: Vec::new() }));
        let tiles: HashMap<(i32, i32), Kept> = [((0, 0), kept)].into();
        let areas = HashMap::new();
        let present: HashSet<(i32, i32)> = [(0, 0), (1, 0)].into();
        let outline: HashMap<(i32, i32), cut::Bits> = [((1, 0), cut::Bits::default())].into(); // the second has no chunks
        let scene = Scene { tiles: &tiles, areas: &areas, present: &present, outline: &outline, codes: None, paint: Paint::Blocks, back: Color32::TRANSPARENT, today: 0, biomes: &[], recent: 0, lit_biome: None, after: false, fog: None };
        let (raw, w, h) = render(&scene).unwrap();
        assert_eq!((w, h), (64, 32), "two regions side by side");
        assert_eq!(&raw[..4], &green.to_array(), "the first region read");
        let empty = HashSet::new();
        assert!(render(&Scene { present: &empty, ..scene }).is_none(), "nothing to draw");
        let first = free_name(&dir, "My: world", "Обычный мир").unwrap();
        assert_eq!(first.file_name().unwrap().to_string_lossy(), "My_ world — Обычный мир.png");
        std::fs::write(&first, b"taken").unwrap();
        let second = free_name(&dir, "My: world", "Обычный мир").unwrap();
        assert_eq!(second.file_name().unwrap().to_string_lossy(), "My_ world — Обычный мир (2).png");
        save_picture(Some((raw, w, h, second.clone())));
        let img = image::open(&second).unwrap().to_rgba8();
        assert_eq!((img.width(), img.height(), img.get_pixel(0, 0).0), (64, 32, green.to_array()));
        assert_eq!(img.get_pixel(40, 0).0[3], 0, "no chunks there: clear");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A structure's badge is at the middle of the box of all its parts: one of a chunk at the chunk's middle, one of
    /// pieces reaching out at the middle of them all.
    #[test]
    fn badge_at_middle() {
        assert_eq!(middle(&[0, 0, 15, 15, 60, 70]), (8.0, 8.0));
        assert_eq!(middle(&[-40, 100, 23, 131, 60, 80]), (-8.0, 116.0));
    }

    /// The badge by the id: the game's kinds by their drawings, a mod's by its namespace (its icon, else the first
    /// letter of its name), a datapack's in the game's namespace by the id; a mod no longer there by its namespace.
    #[test]
    fn badge_of_mod_by_namespace() {
        assert_eq!(key_of("minecraft:village_taiga"), Key::Game(badges::Glyph::Village));
        assert_eq!(key_of("graveyard:crypt"), Key::Mod("graveyard"));
        assert_eq!(key_of("nova_structures:tavern_birch"), Key::Mod("nova_structures"));
        assert_eq!(key_of("minecraft:my_pack_tower"), Key::Other("minecraft:my_pack_tower"));
        let mods: HashMap<String, String> = [("graveyard".to_string(), "The Graveyard".to_string())].into();
        assert_eq!(mod_name("graveyard", &mods), "The Graveyard");
        assert_eq!(mod_name("lost_mod", &mods), "lost_mod");
        assert_eq!(crate::ui::first_letter(mod_name("graveyard", &mods)), 'T');
    }

    /// Far out the badges that would cover each other are one, the rarest's, with the others under it; those apart
    /// stay apart, the same as the map moves; one that finding lights is never under another; up close each has its
    /// own. A click on one takes the map near enough for them to stand apart.
    #[test]
    fn badges_gather() {
        let spot = |x: f32, y: f32, many: usize| Spot { at: pos2(x, y), many, alone: false };
        // Three villages with an outpost among them, a village far off, a village lit by finding by the outpost.
        let spots = [spot(100.0, 100.0, 4), spot(110.0, 104.0, 4), spot(96.0, 112.0, 4), spot(104.0, 106.0, 1), spot(400.0, 100.0, 4), Spot { alone: true, ..spot(106.0, 100.0, 4) }];
        let groups = gather(&spots, REACH, false);
        assert_eq!(groups, [vec![5], vec![3, 2, 0, 1], vec![4]], "the lit one alone and on top, the outpost over its villages, the far one apart");
        let moved: Vec<Spot> = spots.iter().map(|s| Spot { at: s.at + vec2(-37.5, 12.25), ..*s }).collect();
        assert_eq!(gather(&moved, REACH, false), groups, "the map moved: the same");
        assert_eq!(gather(&spots, REACH, true).len(), spots.len(), "up close: each its own");
        let now = super::super::View { x: 0.0, z: 0.0, scale: 0.1 };
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let to = nearer(now, rect, [(0.0, 0.0), (100.0, 40.0)].into_iter());
        assert!(to == super::super::View { x: 50.0, z: 20.0, scale: NEAR }, "between them, as near as each has its own badge");
        let wide = nearer(now, rect, [(0.0, 0.0), (4000.0, 0.0)].into_iter());
        assert!((wide.scale - 800.0 * 0.6 / 4000.0).abs() < 1e-9, "far apart: their box over most of the map");
    }
}
