//! What one points at in 3D, told at the top of the view, as the game's players know it from mods: the block's picture and
//! name, what is known of it (how grown, how strong its signal, whose bed, what a sign says), what is in it by pictures, the
//! mod it is of and where it is. A sign in the land (a structure, a player) is told in the same place: nothing is drawn by
//! the pointer, where it would lie over another.

use super::chest::{self, Loot, Seen};
use super::chest_view::{Look, picture, thing};
use super::Win;
use crate::world::draw::Colors;
use crate::world::layers::{self, Sign};
use crate::world::mob::being::Being;
use crate::world::naming::Names;
use crate::world::solid::{self, Pointed};
use crate::world::stack::Stack;
use crate::world::{map, marks, plain};
use eframe::egui::{self, Color32, Rect, RichText, Sense, pos2, vec2};
use std::collections::HashMap;
use std::path::PathBuf;

/// The block's picture, a thing's in it, in points; how many things are shown, how many a row.
const BLOCK: f32 = 36.0;
const ITEM: f32 = 26.0;
const ROW: usize = 9;
const MOST: usize = 27;
/// How long what is told stays while the next block is read (seconds), and how long it takes to come and go.
const KEEP: f64 = 0.4;
const FADE: f32 = 0.12;

/// What is told, and what the pointer is over of the signs in the land.
#[derive(Default)]
pub(super) struct Hud {
    told: Option<(Pointed, Seen)>,
    texture: Option<egui::TextureHandle>, // one for all blocks told, one after another
    sign: Option<(Sign, String)>,         // of this frame
    last: Option<(Sign, String)>,         // the one told last, while it goes
    cart: Option<(Box<Being>, Option<Seen>)>, // a cart or boat with a chest pointed at: what the game will put in it
    cart_asked: u64,                           // by which ask
    cart_texture: Option<egui::TextureHandle>, // its pictures, while it is pointed at
}

/// A block to read in the background, or what the game will put in a cart or boat.
pub(in crate::world) struct Ask {
    id: u64,
    dim: PathBuf,
    at: [i32; 3],
    loot: Option<Loot>,
    cart: Option<Box<Being>>,
}

/// What was read of it.
pub(crate) struct Made {
    id: u64,
    at: [i32; 3],
    what: Option<(Pointed, Seen)>,
    cart: Option<(Box<Being>, Seen)>,
}

impl Ask {
    pub(super) fn new(id: u64, dim: PathBuf, at: [i32; 3], loot: Option<Loot>) -> Ask {
        Ask { id, dim, at, loot, cart: None }
    }

    pub(in crate::world) fn make(self, colors: &Colors, words: &HashMap<String, String>) -> Made {
        if let Some(b) = self.cart {
            let seen = chest::peek_cart(&b, self.loot.as_ref(), &self.dim, colors, words);
            return Made { id: self.id, at: self.at, what: None, cart: Some((b, seen)) };
        }
        let what = solid::pointed(&self.dim, self.at).map(|p| {
            let seen = chest::peek(&self.dim, &p, self.loot.as_ref(), colors, words);
            (p, seen)
        });
        Made { id: self.id, at: self.at, what, cart: None }
    }
}

/// A cart or boat with a chest the game has not filled yet, pointed at: what it will put there is read, where it may be told.
fn want_cart(w: &mut Win) {
    let pointed = w.solid.open.as_ref().and_then(|o| o.shape.as_ref()?.things.get(o.thing?)).map(|t| &t.being).filter(|b| b.sealed.is_some());
    let Some(b) = pointed else {
        leave(w);
        return;
    };
    if w.solid.hud.cart.as_ref().is_some_and(|c| *c.0 == *b) {
        return;
    }
    let Some(dim) = w.map.as_ref().map(|m| m.dim.dir.clone()) else { return };
    let Some(loot) = chest::loot(w, &dim) else { return };
    let b = Box::new(b.clone());
    let id = super::fresh();
    (w.solid.hud.cart, w.solid.hud.cart_asked) = (Some((b.clone(), None)), id);
    w.solid.peek_ask = Some(Ask { id, dim, at: b.at.map(|v| v.floor() as i32), loot: Some(loot), cart: Some(b) });
}

/// Looked away from a cart, or out of the view: what it holds goes, its texture too (else kept till the window closes; it
/// is read again when pointed at).
pub(super) fn leave(w: &mut Win) {
    (w.solid.hud.cart, w.solid.hud.cart_texture) = (None, None);
}

/// Told what the game has not filled yet holds: what is pointed at is read again.
pub(super) fn again(w: &mut Win) {
    (w.solid.hud.told, w.solid.hud.cart) = (None, None);
    if let Some(p) = w.solid.open.as_mut().and_then(|o| o.point.as_mut()) {
        (p.asked, p.done) = (None, false);
    }
}

/// What was read: told, if the view still points there. Nothing to tell of the block: what was told of the one before
/// goes, and nothing more is waited for.
pub(in crate::world) fn arrived(w: &mut Win, ctx: &egui::Context, made: Made) {
    if let Some((b, mut seen)) = made.cart {
        let asked = w.solid.hud.cart_asked;
        let Some(c) = w.solid.hud.cart.as_mut().filter(|c| c.0 == b && asked == made.id) else { return };
        let image = seen.take_image();
        match w.solid.hud.cart_texture.as_mut() {
            Some(t) => t.set(image, egui::TextureOptions::LINEAR),
            None => w.solid.hud.cart_texture = Some(ctx.load_texture("world-pointed-cart", image, egui::TextureOptions::LINEAR)),
        }
        c.1 = Some(seen);
        return;
    }
    let Some(p) = w.solid.open.as_mut().and_then(|o| o.point.as_mut()).filter(|p| p.at == made.at && p.asked == Some(made.id)) else { return };
    p.done = true;
    let Some((what, mut seen)) = made.what else {
        w.solid.hud.told = None;
        return;
    };
    p.what = Some(what.clone());
    crate::world::things::met(w, what.mob.iter().map(String::as_str));
    let image = seen.take_image();
    match w.solid.hud.texture.as_mut() {
        Some(t) => t.set(image, egui::TextureOptions::LINEAR),
        None => w.solid.hud.texture = Some(ctx.load_texture("world-pointed", image, egui::TextureOptions::LINEAR)),
    }
    w.solid.hud.told = Some((what, seen));
}

/// The block pointed at, and its name in the game's words once read: what «Поставь …» says a click puts on.
pub(super) fn pointed(w: &Win) -> Option<(Option<String>, [i32; 3])> {
    let p = w.solid.open.as_ref()?.point.as_ref()?;
    let name = w.solid.hud.told.as_ref().filter(|t| t.0.at == p.at).map(|(_, seen)| chest::title(seen, &w.words));
    Some((name, p.at))
}

/// The sign of the land under the pointer this frame.
pub(super) fn over_sign(w: &mut Win, sign: Option<(Sign, String)>) {
    w.solid.hud.sign = sign;
}

/// Over the view, in the middle of its top: between the plates there, under them where there is no room.
pub(super) fn over_view(ui: &mut egui::Ui, w: &mut Win, area: Rect, now: f64) {
    want_cart(w);
    let sign = w.solid.hud.sign.take();
    // «Поставь …» stands in its place and tells of the block itself.
    // Nor is anything told while a view is looked for, for the picture of the world: its plate stands there.
    let hidden = w.bare || w.recap.is_some() || w.find.is_open() || w.solid.chest.is_some() || crate::world::put_view::putting(w).is_some();
    let Some(o) = w.solid.open.as_ref() else { return };
    let hidden = hidden || o.closing || o.travel.is_some() || w.solid.through.is_some();
    // Said for a while: why a portal leads nowhere.
    if let Some((text, till)) = w.solid.told.clone() {
        if now < till && !hidden {
            let (_, r) = map::plate(ui, "3d-told", |s| pos2(area.center().x - s.x / 2.0, area.center().y - s.y / 2.0), |ui| {
                ui.set_max_width(360.0);
                ui.horizontal(|ui| {
                    crate::ui::icons::show(ui, crate::ui::icons::Icon::Alert, 20.0, crate::ui::ORANGE);
                    ui.label(text);
                });
            });
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((till - now).clamp(0.05, 1.0)));
            let _ = r;
        } else if now >= till {
            w.solid.told = None;
        }
    }
    let Some(o) = w.solid.open.as_ref() else { return };
    let flying = o.fly.is_some();
    let hud = &w.solid.hud;
    let thing = o.thing.and_then(|n| o.shape.as_ref()?.things.get(n)).filter(|_| sign.is_none());
    let (block, waits) = block_shown(o, hud, now);
    if waits {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    }
    let on = !hidden && (sign.is_some() || block || thing.is_some());
    let alpha = ui.ctx().animate_bool_with_time(egui::Id::unique("3d-hud-on"), on, crate::ui::anim(FADE));
    if alpha <= 0.0 {
        return;
    }
    // While it goes, what was told last.
    let of_sign = if on { sign.clone() } else { hud.last.clone() };
    let (left, right) = (area.left() + map::plate_size(ui, "find").x + 8.0, area.right() - map::plate_size(ui, "dims").x - 8.0);
    let under = area.top() + map::plate_size(ui, "find").y + 8.0;
    let (pad, row) = (map::plate_size(ui, "3d-buttons"), map::plate_size(ui, "height-row").x);
    let place = |s: egui::Vec2| {
        let x = area.center().x - s.x / 2.0;
        // In a low view «Кнопки движения» reach up to here.
        let x = if under + s.y > area.bottom() - pad.y { x.min(area.right() - pad.x - row - 16.0 - s.x) } else { x };
        if s.x <= right - left { pos2(x.clamp(left, right - s.x), area.top()) } else { pos2(x.max(area.left()), under) }
    };
    let ((), _) = map::plate(ui, "3d-hud", place, |ui| {
        ui.multiply_opacity(alpha);
        ui.set_max_width(360.0);
        ui.spacing_mut().item_spacing = vec2(8.0, 2.0);
        if let Some(t) = thing {
            thing_told(ui, w, &t.being);
            if crate::world::trader_view::is_one(&t.being) {
                let hint = if flying { t!("world_map-3d-trader-right") } else { t!("world_trader_view-click") };
                ui.label(RichText::new(hint).weak());
            } else if t.being.player.is_some() {
                ui.label(RichText::new(super::signs::player_hint(flying)).weak());
            } else if chest::is_cart(&t.being) {
                let hint = if flying { t!("world_map-3d-chest-right") } else { t!("world_map-3d-chest-click") };
                ui.label(RichText::new(hint).weak());
            }
            return;
        }
        match (&of_sign, &hud.told, &hud.texture) {
            (Some((sign, text)), ..) => sign_told(ui, *sign, text),
            (None, Some((what, seen)), Some(texture)) => {
                let look = Look { seen, texture, words: &w.words, marked: &[] };
                block_told(ui, w, what, &look, flying);
            }
            _ => {}
        }
    });
    w.solid.hud.last = if on { sign } else { w.solid.hud.last.take() };
}

/// Whether a block is told: it stays till the next one is read, if that is soon. And whether frames are wanted till then:
/// not once the read came back, told or not.
fn block_shown(o: &super::Open, hud: &Hud, now: f64) -> (bool, bool) {
    let Some(p) = o.point.as_ref() else { return (false, false) };
    let block = hud.told.as_ref().is_some_and(|t| t.0.at == p.at || now - p.since < KEEP);
    (block, !block && !p.done)
}

/// What a portal block says goes through it: flying into it needs flight.
fn gate_hint(flying: bool) -> String {
    if flying { t!("world_map-3d-gate-right") } else { t!("world_map-3d-gate-click") }
}

/// A sign in the land: its badge, its name, what is told under it.
fn sign_told(ui: &mut egui::Ui, sign: Sign, text: &str) {
    ui.horizontal(|ui| {
        layers::sign(ui, sign);
        ui.vertical(|ui| {
            for (k, l) in text.lines().enumerate() {
                let l = RichText::new(l);
                ui.label(if k == 0 { l.strong().size(15.0) } else { l.weak() });
            }
        });
    });
}

/// A mob, a stand, a thing on the ground: what it is, how it is, what it has.
fn thing_told(ui: &mut egui::Ui, w: &Win, b: &crate::world::mob::being::Being) {
    let (ns, id) = b.id.split_once(':').unwrap_or(("minecraft", &b.id));
    let word = |k: &str| w.words.get(k).cloned();
    let said = w.things.names(&w.words);
    let mut kind = said.mob(&b.id);
    if let Some((_, work, _)) = b.trade.as_ref().filter(|t| !matches!(t.1.as_str(), "none" | "")) {
        kind = word(&format!("entity.minecraft.villager.{work}")).unwrap_or(kind);
    }
    let list = |all: &[&Stack]| {
        let mut names: Vec<String> = all.iter().take(6).map(|s| said.many(s)).collect();
        if all.len() > 6 {
            names.push("…".to_string());
        }
        names.join(", ")
    };
    let (title, mut lines) = match (&b.name, &b.item) {
        (_, Some(s)) if id == "item" => (said.many(s), Vec::new()),
        (Some(n), _) => (n.clone(), vec![kind]),
        _ => (kind, Vec::new()),
    };
    ui.label(RichText::new(title).strong().size(16.0));
    if let Some(s) = b.item.as_ref().filter(|_| id != "item") {
        lines.push(said.many(s));
    }
    if b.baby {
        lines.push(t!("world_map-3d-thing-baby"));
    }
    if b.is.tame {
        lines.push(t!("world_map-3d-thing-tame"));
    }
    if let Some((_, work, level)) = &b.trade
        && !matches!(work.as_str(), "none" | "" | "nitwit")
    {
        lines.push(word(&format!("merchant.level.{level}")).unwrap_or_default());
    }
    if let Some(h) = b.health.filter(|_| !matches!(id, "item" | "experience_orb" | "armor_stand")) {
        lines.push(t!("world_map-3d-thing-health", n = h.ceil() as i64));
    }
    let worn: Vec<&Stack> = b.worn.iter().map(|w| &w.1).collect();
    if !worn.is_empty() {
        lines.push(t!("world_map-3d-thing-wears", list = list(&worn)));
    }
    let inside: Vec<&Stack> = b.inside.iter().collect();
    let hud = &w.solid.hud;
    let coming = hud.cart.as_ref().filter(|c| *c.0 == *b).and_then(|c| c.1.as_ref()).zip(hud.cart_texture.as_ref());
    if b.is.loot && coming.is_none() {
        lines.push(t!("world_map-3d-loot"));
    }
    if !inside.is_empty() {
        lines.push(t!("world_map-3d-thing-inside", list = list(&inside)));
    }
    for l in lines.iter().filter(|l| !l.is_empty()) {
        ui.add(egui::Label::new(l.as_str()).wrap());
    }
    if let Some((seen, texture)) = coming {
        let look = Look { seen, texture, words: &w.words, marked: &[] };
        super::chest_loot::pointed(ui, w, &look, &held(&look, true));
    }
    of_mod(ui, w, ns, b.at.map(|v| v.floor() as i32));
}

/// The mod it is of, and where it is.
fn of_mod(ui: &mut egui::Ui, w: &Win, ns: &str, [x, y, z]: [i32; 3]) {
    ui.horizontal(|ui| {
        let of = if ns == "minecraft" { "Minecraft".to_string() } else { w.mods.get(ns).cloned().unwrap_or_else(|| plain(ns)) };
        let blue = if ui.visuals().dark_mode { Color32::from_rgb(0x86, 0x9D, 0xFF) } else { Color32::from_rgb(0x2F, 0x46, 0xC8) };
        ui.label(RichText::new(of).italics().color(blue));
        ui.label(RichText::new(t!("world_map-3d-at", x = x, y = y, z = z)).weak());
    });
}

fn block_told(ui: &mut egui::Ui, w: &Win, what: &Pointed, look: &Look, flying: bool) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::hover());
        picture(ui.painter(), r, &Stack { id: what.name.clone(), n: 1, ..Default::default() }, look);
        ui.vertical(|ui| {
            let title = what.vault.as_ref().and_then(super::vault_view::title).unwrap_or_else(|| chest::title(look.seen, look.words));
            ui.label(RichText::new(title).strong().size(16.0));
            let dim = w.map.as_ref().map(|m| m.dim.id.as_str());
            for l in facts(what, &w.things.names(&w.words), &w.layer.marks, dim) {
                ui.label(l);
            }
            if let Some(l) = monsters(w, what.at) {
                ui.label(l);
            }
            if let Some(v) = &what.vault {
                super::vault_view::lines(ui, w, v, look);
            }
            things(ui, w, what, look);
            if super::gate::of(&what.name).is_some() {
                ui.label(RichText::new(gate_hint(flying)).weak());
            }
            if super::signs::opens(what) {
                let hint = if flying { t!("world_map-3d-chest-right") } else { t!("world_map-3d-chest-click") };
                ui.label(RichText::new(hint).weak());
            }
            of_mod(ui, w, what.name.split_once(':').map_or("minecraft", |n| n.0), what.at);
        });
    });
}

/// Where monsters can appear over the block pointed at, as the layer shows it: so a screen reader says it too, and one who
/// does not tell its colours apart reads it.
fn monsters(w: &Win, [x, y, z]: [i32; 3]) -> Option<String> {
    let o = w.solid.open.as_ref().filter(|o| o.what.spawn && w.layers.spawn)?;
    let s = o.shape.as_ref()?;
    let at = [x - s.origin[0] as i32, y + 1 - s.origin[1] as i32, z - s.origin[2] as i32];
    let kind = s.areas.at(at);
    let kind = if kind == crate::world::spawn::NIGHT && !w.layers.spawn_night { 0 } else { kind };
    crate::world::spawn_view::told(crate::world::spawn::Dim::of(&o.dim), kind)
}

/// What is in it, by pictures; what the game will put there, once told.
fn things(ui: &mut egui::Ui, w: &Win, what: &Pointed, look: &Look) {
    if !what.holds {
        return;
    }
    let all = held(look, false);
    if all.is_empty() && look.seen.coming.is_none() {
        ui.label(RichText::new(t!("world_map-3d-empty-inside")).weak());
    }
    pictures(ui, &all, look);
    super::chest_loot::pointed(ui, w, look, &held(look, true));
}

/// The things of the cells, those the game will put there or those there now.
fn held<'a>(look: &Look<'a>, coming: bool) -> Vec<&'a Stack> {
    look.seen.groups.iter().flat_map(|g| g.rows.iter().flatten()).filter(|c| c.coming == coming).filter_map(|c| c.stack.as_ref()).collect()
}

/// Things by pictures, a row after a row; their names to a screen reader.
pub(super) fn pictures(ui: &mut egui::Ui, all: &[&Stack], look: &Look) {
    if all.is_empty() {
        return;
    }
    let shown = all.len().min(MOST);
    let (area, resp) = ui.allocate_exact_size(vec2(shown.min(ROW) as f32 * ITEM, shown.div_ceil(ROW) as f32 * ITEM), Sense::hover());
    for (n, t) in all.iter().take(MOST).enumerate() {
        let r = Rect::from_min_size(area.min + vec2((n % ROW) as f32, (n / ROW) as f32) * ITEM, vec2(ITEM, ITEM));
        thing(ui.painter(), r, r.shrink(2.0), t, look);
    }
    let names = all.iter().take(MOST).map(|t| look.names().many(t)).collect::<Vec<_>>().join(", ");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, &names));
    if all.len() > MOST {
        ui.label(RichText::new(t!("world_map-3d-more", n = all.len() - MOST)).weak());
    }
}

/// What is known of a block besides its name: its state's, its own data's, whose respawn point it is.
fn facts(what: &Pointed, names: &Names, all: &[marks::Mark], dim: Option<&str>) -> Vec<String> {
    let path = what.name.rsplit(':').next().unwrap_or(&what.name);
    let prop = |k: &str| what.state.split(',').filter_map(|kv| kv.split_once('=')).find(|p| p.0 == k).map(|p| p.1);
    let number = |k: &str| prop(k).and_then(|v| v.parse::<u32>().ok());
    let mut out = Vec::new();
    if let (Some(age), Some(most)) = (number("age"), ripe(path)) {
        out.push(if age >= most { t!("world_map-3d-ripe") } else { t!("world_map-3d-grown", n = age * 100 / most) });
    }
    if let Some(p) = number("power").filter(|_| !path.ends_with("_banner")) {
        out.push(t!("world_map-3d-power", n = p));
    }
    if let Some(n) = number("honey_level") {
        out.push(t!("world_map-3d-honey", n = n, all = 5));
    }
    if let Some(mob) = &what.mob {
        out.push(names.mob(mob));
    }
    out.extend(what.owner.iter().cloned());
    out.extend(what.texts.iter().cloned());
    // A bed is two blocks; the game keeps one of them as the respawn point.
    let [x, y, z] = what.at;
    if path.ends_with("_bed") || path == "respawn_anchor" {
        for m in all.iter().filter(|m| m.kind == marks::Kind::Respawn && Some(m.dim.as_str()) == dim && m.y == y && (m.x - x).abs() + (m.z - z).abs() <= 1) {
            out.push(if m.who.is_empty() { t!("world_map-3d-respawn-someone") } else { t!("world_map-3d-respawn", who = m.who.as_str()) });
        }
    }
    out
}

/// The age at which the game's plant is grown.
fn ripe(path: &str) -> Option<u32> {
    Some(match path {
        "wheat" | "carrots" | "potatoes" | "melon_stem" | "pumpkin_stem" => 7,
        "beetroots" | "nether_wart" | "sweet_berry_bush" => 3,
        "cocoa" => 2,
        "pitcher_crop" => 4,
        "torchflower_crop" => 1,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is told of a block: how grown, its signal, a spawner's mob, a sign's words, whose bed.
    #[test]
    fn facts_of_blocks() {
        let words = HashMap::from([("entity.minecraft.zombie".to_string(), "Zombie".to_string())]);
        let own = HashMap::from([("entity.m.owl".to_string(), "Barn Owl".to_string())]);
        let words = Names { things: &HashMap::new(), own: &own, game: &words };
        let p = |name: &str, state: &str| Pointed { name: format!("minecraft:{name}"), state: state.into(), at: [1, 64, 2], ..Default::default() };
        let told = |p: &Pointed| facts(p, &words, &[], None);
        assert_eq!(told(&p("wheat", "age=7")), [t!("world_map-3d-ripe")]);
        assert_eq!(told(&p("beetroots", "age=1")), [t!("world_map-3d-grown", n = 33)]);
        assert_eq!(told(&p("redstone_wire", "east=none,power=12")), [t!("world_map-3d-power", n = 12)]);
        assert_eq!(told(&Pointed { mob: Some("minecraft:zombie".into()), ..p("spawner", "") }), ["Zombie"]);
        assert_eq!(told(&Pointed { mob: Some("m:owl".into()), ..p("spawner", "") }), ["Barn Owl"]);
        assert_eq!(told(&Pointed { texts: vec!["Home".into()], ..p("oak_sign", "rotation=3") }), ["Home"]);
        let bed = marks::Mark { kind: marks::Kind::Respawn, dim: "d".into(), x: 1, y: 64, z: 3, who: "Alex".into(), ..Default::default() };
        assert_eq!(facts(&p("red_bed", ""), &words, &[bed], Some("d")), [t!("world_map-3d-respawn", who = "Alex")]);
        assert!(told(&p("stone", "")).is_empty());
    }

    /// A block pointed at that could not be read: what was told of the block before goes, and no frames are asked for
    /// while it is pointed at. A read for another ask (another window's) is not taken.
    #[test]
    fn nothing_to_tell() {
        let (mut app, root) = super::super::tests::window("3d-nothing");
        let ctx = egui::Context::default();
        let w = app.world.win.as_mut().unwrap();
        super::super::open(w, Some((0, 0)));
        let before = Pointed { name: "minecraft:stone".into(), at: [0, 64, 0], ..Default::default() };
        let dim = w.map.as_ref().unwrap().dim.dir.clone();
        let seen = chest::peek(&dim, &before, None, &w.colors, &w.words);
        w.solid.hud.told = Some((before, seen));
        let o = w.solid.open.as_mut().unwrap();
        o.point = Some(super::super::Point { at: [1, 2, 3], since: 0.0, asked: Some(7), done: false, what: None });
        assert_eq!(block_shown(o, &w.solid.hud, 0.5), (false, true), "waits for the read");
        arrived(w, &ctx, Made { id: 6, at: [1, 2, 3], what: None, cart: None });
        assert!(w.solid.hud.told.is_some(), "another ask's");
        arrived(w, &ctx, Made { id: 7, at: [1, 2, 3], what: None, cart: None });
        let o = w.solid.open.as_ref().unwrap();
        assert!(w.solid.hud.told.is_none() && block_shown(o, &w.solid.hud, 0.5) == (false, false));
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A mod's mob and what it has on are told by the mod's own words, as in lists; one it has no word for, by its id.
    #[test]
    fn mods_things_by_their_words() {
        crate::i18n::set("ru");
        let (mut app, root) = super::super::tests::window("3d-names");
        let jar = root.join("m.jar");
        let words = r#"{"item.m.night_hood": "Ночной капюшон", "block.m.lamp": "Лампа", "entity.m.owl": "Сипуха"}"#;
        std::fs::write(&jar, crate::testkit::jar(&[("assets/m/lang/ru_ru.json", words.as_bytes())])).unwrap();
        let w = app.world.win.as_mut().unwrap();
        w.colors = std::sync::Arc::new(Colors::new(None, vec![(jar, vec!["m".into()])], &root));
        let s = |id: &str, n| Stack { id: id.into(), n, ..Default::default() };
        let owl = Being { id: "m:owl".into(), worn: vec![("head".into(), s("m:night_hood", 1)), ("chest".into(), s("m:torn_robe", 1))], inside: vec![s("m:lamp", 3)], ..Default::default() };
        crate::world::things::met(w, owl.ids());
        let said = crate::world::things::ask_names(w).unwrap().make(&w.colors);
        crate::world::things::named(w, said);
        assert!(crate::world::things::ask_names(w).is_none(), "asked once");
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(Default::default(), |ui| thing_told(ui, w, &owl));
        out.textures_delta.clear();
        let told: Vec<String> = out.shapes.iter().filter_map(|s| if let egui::Shape::Text(t) = &s.shape { Some(t.galley.text().to_string()) } else { None }).collect();
        let told = told.join("\n");
        for word in ["Сипуха", "Ночной капюшон, Torn robe", "Лампа"] {
            assert!(told.contains(word), "{word}: {told}");
        }
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// What a portal says goes through it: turning round a point, a click; flying into it only in flight.
    #[test]
    fn gate_hints() {
        crate::i18n::set("ru");
        assert_eq!((gate_hint(false), gate_hint(true)), (t!("world_map-3d-gate-click"), t!("world_map-3d-gate-right")));
        assert!(!gate_hint(false).contains("влет") && gate_hint(true).contains("Влети"));
    }
}
