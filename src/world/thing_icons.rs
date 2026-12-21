//! The pictures of things beside what finding and the lists tell of them: made in the background as they come into sight, all in
//! one texture (a texture each costs the driver a megabyte). Full, it starts anew with what is in sight.

use super::draw::Colors;
use super::item_icon::{self, SIDE, key};
use super::stack::Stack;
use super::textures::Pictures;
use eframe::egui::{self, Color32, Rect, pos2, vec2};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// Pictures a row of the texture, and rows (2.3 MB, made when the first picture comes).
const ROW: usize = 16;
const ROOM: usize = ROW * ROW;
/// No more are made at a time.
const AT_ONCE: usize = 48;

/// A picture asked for: its key, its thing.
type Wanted = Vec<(String, Stack)>;
/// Made: its pixels; none: it has no picture.
pub(crate) type Made = Vec<(String, Option<Vec<u8>>)>;

#[derive(Default)]
pub(super) struct Icons {
    texture: Option<egui::TextureHandle>,
    at: HashMap<String, Option<usize>>, // where each is; none: it has no picture
    next: usize,
    wanted: RefCell<Wanted>, // seen without a picture since
    asked: RefCell<HashSet<String>>,
    busy: bool,
}

impl Icons {
    /// A thing's picture in `r`; till it is there, nothing; one that has none, its name's letter.
    pub fn paint(&self, p: &egui::Painter, r: Rect, s: &Stack, name: &str) {
        self.tinted(p, r, s, name, 1.0);
    }

    pub fn tinted(&self, p: &egui::Painter, r: Rect, s: &Stack, name: &str, k: f32) {
        let key = key(s);
        match (self.at.get(&key), &self.texture) {
            (Some(Some(n)), Some(t)) => {
                let [w, h] = t.size().map(|v| v as f32);
                let min = pos2((n % ROW * SIDE) as f32 / w, (n / ROW * SIDE) as f32 / h);
                p.image(t.id(), r, Rect::from_min_size(min, vec2(SIDE as f32 / w, SIDE as f32 / h)), Color32::from_white_alpha((k * 255.0) as u8));
            }
            (Some(None), _) => {
                p.circle_filled(r.center(), r.width() * 0.45, crate::ui::letter_color(name).gamma_multiply(k));
                p.text(r.center(), egui::Align2::CENTER_CENTER, crate::ui::first_letter(name), egui::FontId::proportional(12.5), Color32::WHITE.gamma_multiply(k));
            }
            _ => {
                if self.asked.borrow_mut().insert(key.clone()) {
                    self.wanted.borrow_mut().push((key, s.clone()));
                    p.ctx().request_repaint();
                }
            }
        }
    }

    /// The pictures to make, one lot at a time.
    pub fn ask(&mut self) -> Option<Wanted> {
        let mut wanted = self.wanted.borrow_mut();
        if self.busy || wanted.is_empty() {
            return None;
        }
        let n = wanted.len().min(AT_ONCE);
        let some = wanted.drain(..n).collect();
        self.busy = true;
        Some(some)
    }

    /// They are made: into the texture.
    pub fn arrived(&mut self, ctx: &egui::Context, made: Made) {
        self.busy = false;
        for (key, px) in made {
            let Some(px) = px else {
                self.at.insert(key, None);
                continue;
            };
            if self.next >= ROOM {
                // Full: anew, with what is in sight now.
                self.at.retain(|_, n| n.is_none());
                self.asked.borrow_mut().retain(|k| self.at.contains_key(k));
                self.next = 0;
            }
            let side = ROW * SIDE;
            let texture = self.texture.get_or_insert_with(|| ctx.load_texture("world-thing-icons", egui::ColorImage::filled([side, side], Color32::TRANSPARENT), egui::TextureOptions::LINEAR));
            let image = egui::ColorImage::from_rgba_unmultiplied([SIDE, SIDE], &px);
            texture.set_partial([self.next % ROW * SIDE, self.next / ROW * SIDE], image, egui::TextureOptions::LINEAR);
            self.at.insert(key, Some(self.next));
            self.next += 1;
        }
    }
}

/// The pictures of `all`, in the background.
pub(super) fn make(all: Wanted, colors: &Colors) -> Made {
    let (game, mods) = colors.jars();
    let mut p = Pictures::new(game, mods);
    all.into_iter().map(|(k, s)| (k, item_icon::icon(&mut p, &s))).collect()
}

/// The thing that stands for a mob: its spawn egg.
pub(super) fn egg(id: &str) -> Stack {
    Stack { id: format!("{id}_spawn_egg"), n: 1, ..Default::default() }
}

/// The thing that stands for a villager's work: the block one works at.
pub(super) fn tool(work: &str) -> Stack {
    let id = match work.rsplit(':').next().unwrap_or(work) {
        "armorer" => "minecraft:blast_furnace",
        "butcher" => "minecraft:smoker",
        "cartographer" => "minecraft:cartography_table",
        "cleric" => "minecraft:brewing_stand",
        "farmer" => "minecraft:composter",
        "fisherman" => "minecraft:barrel",
        "fletcher" => "minecraft:fletching_table",
        "leatherworker" => "minecraft:cauldron",
        "librarian" => "minecraft:lectern",
        "mason" => "minecraft:stonecutter",
        "shepherd" => "minecraft:loom",
        "toolsmith" => "minecraft:smithing_table",
        "weaponsmith" => "minecraft:grindstone",
        "beekeeper" => "minecraft:beehive",
        "wandering_trader" => "minecraft:wandering_trader_spawn_egg",
        _ => "minecraft:villager_spawn_egg",
    };
    Stack { id: id.to_string(), n: 1, ..Default::default() }
}
