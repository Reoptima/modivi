//! The window of a container or a player over the 3D view: its slots as the game draws them, each thing by its picture, with
//! all that is told of it on pointing at it or coming to it by Tab. A thing with things in it opens by a click (Enter), and
//! one goes back by the arrow or Esc. What the game has not put in yet is ringed by a dashed line, with what may make the
//! game's differ written under it.

use super::Win;
use super::chest::{self, Cell, Chest, Group, Inner, Of, ROW, Seen, What, outline_key, title};
use super::chest_loot;
use crate::ui::{Roomy, Tip};
use crate::ui::icons::Icon;
use crate::world::item_icon::{SIDE, key};
use crate::world::map;
use crate::world::stack::Stack;
use eframe::egui::{self, Color32, Rect, RichText, Sense, Stroke, vec2};
use std::collections::HashMap;

/// A slot's side, and a thing's picture in it, in points; the same of those a tip shows.
const SLOT: f32 = 38.0;
const THING: f32 = 32.0;
const SMALL: f32 = 27.0;
/// The size of the counts: the map labels', no new letters in the font texture.
const FONT: f32 = 12.5;

/// What the things are drawn with.
pub(super) struct Look<'a> {
    pub seen: &'a Seen,
    pub texture: &'a egui::TextureHandle,
    pub words: &'a HashMap<String, String>,
    pub marked: &'a [Stack],
}

impl Look<'_> {
    pub(super) fn names(&self) -> crate::world::naming::Names<'_> {
        self.seen.names(self.words)
    }
}

/// The window over the view; a click beside it closes it.
pub(in crate::world) fn over_view(ui: &mut egui::Ui, w: &mut Win, rect: Rect) {
    let Some(mut c) = w.solid.chest.take() else { return };
    let (mut shut, mut back, mut open, mut asked) = (false, false, None, false);
    let gate = chest::gate(w);
    // The land behind it is quieter, and takes no clicks.
    ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(110));
    let behind = ui.interact(rect, egui::Id::unique("3d-chest-behind"), Sense::CLICK | Sense::DRAG);
    let ((), plate) = map::plate(ui, "3d-chest", |s| rect.center() - s / 2.0, |ui| {
        // As wide as nine slots, whatever is in it: the window does not jump from chest to chest.
        ui.set_width(9.0 * SLOT + 10.0);
        let look = c.seen.as_ref().map(|(seen, texture)| Look { seen, texture, words: &w.words, marked: &c.marked });
        (back, shut) = header(ui, look.as_ref(), &c);
        ui.add_space(2.0);
        match &look {
            Some(look) => {
                let room = (rect.height() - 150.0).max(160.0);
                let groups = c.inner.last().map_or(&look.seen.groups, |i| &i.groups);
                let salt = ("3d-chest-things", c.inner.len());
                egui::ScrollArea::vertical().id_salt(salt).max_height(room).roomy(ui, |ui| {
                    let coming = look.seen.coming.as_ref().filter(|_| c.inner.is_empty());
                    if let Some(coming) = coming {
                        asked = chest_loot::over(ui, coming, gate);
                    }
                    open = things(ui, look, groups, c.inner.len());
                    if let Some(coming) = coming {
                        chest_loot::under(ui, coming, &w.mods, &look.names());
                    }
                });
            }
            None if c.empty => {
                ui.label(t!("world_map-3d-chest-none"));
            }
            None => {
                crate::ui::spinner(ui);
            }
        }
    });
    let clicked = behind.clicked() && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !plate.contains(p));
    c.focus &= c.seen.is_none(); // read, it is laid out anew: the keyboard goes there then
    if back {
        c.inner.pop();
    } else if let Some((inner, by_key)) = open {
        c.inner.push(inner);
        c.focus = by_key;
    }
    w.solid.chest = Some(c);
    if shut || clicked {
        chest::shut(ui.ctx(), w);
    } else if asked {
        chest::ask(w);
    }
}

/// What is open, with its picture, and how full it is; the way back and the cross: (back, closed).
fn header(ui: &mut egui::Ui, look: Option<&Look>, c: &Chest) -> (bool, bool) {
    let (mut back, mut shut) = (false, false);
    ui.horizontal(|ui| {
        if !c.inner.is_empty() {
            let b = map::square(ui, Some(Icon::Left), "", &t!("common-back"));
            if c.focus {
                b.request_focus();
            }
            back = b.clicked();
        }
        if let Some(look) = look {
            let (r, _) = ui.allocate_exact_size(vec2(THING, THING), Sense::hover());
            let (own, under) = match (c.inner.last(), &look.seen.of) {
                (Some(i), _) => {
                    // The way to it, from what was opened first.
                    let mut way = vec![title(look.seen, look.words)];
                    way.extend(c.inner.iter().rev().skip(1).rev().map(|p| look.names().thing(&p.of)));
                    picture(ui.painter(), r, &i.of, look);
                    (look.names().thing(&i.of), Some(way.join(" / ")))
                }
                (None, Of::Block(id, _)) => {
                    picture(ui.painter(), r, &Stack { id: id.clone(), n: 1, ..Default::default() }, look);
                    (title(look.seen, look.words), None)
                }
                (None, Of::Player(_)) => {
                    let own = title(look.seen, look.words);
                    letter(ui.painter(), r, &own);
                    (own, None)
                }
            };
            let groups = c.inner.last().map_or(&look.seen.groups, |i| &i.groups);
            let plain = || groups.iter().filter(|g| g.what == What::Plain).flat_map(|g| g.rows.iter().flatten());
            let (n, all) = (plain().filter(|c| c.stack.is_some()).count(), plain().count());
            let full = (all > 1 && look.seen.coming.is_none()).then(|| t!("world_map-3d-chest-taken", n = n, all = all));
            let tables = look.seen.coming.as_ref().filter(|_| c.inner.is_empty()).and_then(chest_loot::title_tip);
            let tip = |r: egui::Response| match &tables {
                Some(t) => r.tip(t.as_str()),
                None => r,
            };
            let lines: Vec<String> = [under, full].into_iter().flatten().collect();
            let own = egui::Label::new(RichText::new(own).strong().size(16.0)).truncate();
            let room = ui.available_width() - 44.0;
            if lines.is_empty() {
                ui.allocate_ui_with_layout(vec2(room, THING), egui::Layout::left_to_right(egui::Align::Center), |ui| tip(ui.add(own)));
            } else {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.set_max_width(room);
                    tip(ui.add(own));
                    for l in lines {
                        ui.add(egui::Label::new(RichText::new(l).weak()).truncate());
                    }
                });
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let b = map::square(ui, Some(Icon::Close), "", &t!("common-close"));
            if c.focus && c.inner.is_empty() {
                b.request_focus();
            }
            shut = b.clicked();
        });
    });
    (back, shut)
}

/// The groups of slots, one under another (what is worn and the hands side by side): the thing one opens, and whether by the
/// keyboard.
fn things(ui: &mut egui::Ui, look: &Look, groups: &[Group], depth: usize) -> Option<(Inner, bool)> {
    if groups.is_empty() && (depth > 0 || look.seen.coming.is_none()) {
        ui.label(t!("world_map-3d-empty-inside"));
    }
    let mut open = None;
    let mut k = 0;
    while k < groups.len() {
        let side = matches!(groups[k].what, What::Worn) as usize;
        ui.horizontal(|ui| {
            for (n, g) in groups[k..=(k + side).min(groups.len() - 1)].iter().enumerate() {
                if n > 0 {
                    ui.add_space(SLOT - ui.spacing().item_spacing.x);
                }
                ui.vertical(|ui| open = group(ui, look, g, (depth, k + n)).or(open.take()));
            }
        });
        ui.add_space(if matches!(groups[k].what, What::Carried) { 0.0 } else { 4.0 });
        k += 1 + side;
    }
    if groups.iter().flat_map(|g| g.rows.iter().flatten()).any(|c| c.stack.as_ref().is_some_and(|s| !s.inside.is_empty())) {
        ui.label(RichText::new(t!("world_map-3d-chest-hint")).weak());
    }
    open
}

fn group(ui: &mut egui::Ui, look: &Look, g: &Group, at: (usize, usize)) -> Option<(Inner, bool)> {
    let caption = match &g.what {
        What::Plain | What::Hotbar => None,
        What::Worn => Some(t!("world_map-3d-chest-worn")),
        What::Hands if g.rows.len() == 1 && g.rows[0].len() == 1 => Some(t!("world_map-3d-chest-hand")),
        What::Hands => Some(t!("world_map-3d-chest-more")),
        What::Carried => Some(t!("world_map-3d-chest-carried")),
        What::Ender(who) if who.is_empty() => Some(t!("world_map-3d-chest-ender")),
        What::Ender(who) => Some(t!("world_map-3d-chest-ender-of", who = who.as_str())),
    };
    if let Some(c) = caption {
        ui.label(RichText::new(c).weak());
    }
    let wide = g.rows.iter().map(Vec::len).max().unwrap_or(0);
    let (area, _) = ui.allocate_exact_size(vec2(wide as f32 * SLOT, g.rows.len() as f32 * SLOT), Sense::hover());
    let mut open = None;
    for (y, row) in g.rows.iter().enumerate() {
        for (x, c) in row.iter().enumerate() {
            let r = Rect::from_min_size(area.min + vec2(x as f32, y as f32) * SLOT, vec2(SLOT, SLOT)).shrink(1.0);
            open = cell(ui, look, c, r, (at, y, x)).or(open);
        }
    }
    open
}

/// A slot: a stop of Tab where there is a thing in it or it has a name, told by it and all that is known of it.
fn cell(ui: &mut egui::Ui, look: &Look, c: &Cell, r: Rect, at: ((usize, usize), usize, usize)) -> Option<(Inner, bool)> {
    slot(ui.painter(), r, ui.visuals().dark_mode, c.stack.as_ref().is_some_and(|s| !s.enchants.is_empty()));
    let inner = Rect::from_center_size(r.center(), vec2(THING, THING));
    if c.stack.is_none()
        && let Some(&k) = outline_key(c).and_then(|k| look.seen.icons.get(&k))
    {
        ui.painter().image(look.texture.id(), inner, part(k, look.texture), ui.visuals().weak_text_color().gamma_multiply(0.55));
    }
    if c.stack.is_none() && c.name.is_empty() {
        return None;
    }
    let opens = c.stack.as_ref().is_some_and(|s| !s.inside.is_empty());
    let resp = ui.interact(r, ui.scope_id().with(("3d-thing", at)), Sense::click());
    let resp = if opens { resp.on_hover_cursor(egui::CursorIcon::PointingHand) } else { resp };
    if resp.hovered() {
        ui.painter().rect_filled(r, 1.0, Color32::from_white_alpha(40));
    }
    if crate::ui::keyboard_focus(&resp) {
        ui.painter().rect_stroke(r, 2.0, Stroke::new(2.0, ui.visuals().strong_text_color()), egui::StrokeKind::Inside);
    }
    let Some(t) = &c.stack else {
        let said = t!("world_map-3d-chest-free", name = c.name.as_str());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, &said));
        resp.tip(c.name.as_str());
        return None;
    };
    if c.coming {
        chest_loot::dashed(ui.painter(), r);
    }
    let said = look.names().many(t);
    let role = if opens { egui::accesskit::Role::Button } else { egui::accesskit::Role::Label };
    let whole = if c.name.is_empty() { said.clone() } else { format!("{}: {said}", c.name) };
    let whole = if c.coming { chest_loot::will(&whole) } else { whole };
    resp.widget_info(|| egui::WidgetInfo::labeled(role, true, &whole));
    let all = look.names().told(t);
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(all));
    thing(ui.painter(), r, inner, t, look);
    if chest::is_marked(t, look.marked) {
        ring(ui.painter(), r);
    }
    let clicked = opens && resp.clicked();
    let by_key = resp.has_focus() && ui.input(|i| !i.pointer.any_released());
    resp.tip_ui(|ui| tip(ui, look, c, t, &said));
    clicked.then(|| (Inner::new(t), by_key))
}

/// All that is told of a thing, what is in it by pictures.
fn tip(ui: &mut egui::Ui, look: &Look, c: &Cell, t: &Stack, said: &str) {
    ui.set_max_width(9.0 * SMALL + 4.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    let title = RichText::new(said).strong();
    let enchanted = !t.enchants.is_empty() && ui.visuals().dark_mode;
    ui.label(if enchanted { title.color(Color32::from_rgb(0x8F, 0xE3, 0xF5)) } else { title });
    if !c.name.is_empty() {
        ui.label(RichText::new(&c.name).weak());
    }
    for (l, weak) in look.names().lines(t) {
        let l = RichText::new(l);
        ui.label(if weak { l.weak() } else { l });
    }
    if c.coming {
        chest_loot::will_tip(ui);
    }
    if t.inside.is_empty() {
        return;
    }
    const SHOWN: usize = 54;
    let mut left = SHOWN;
    for g in &Inner::new(t).groups {
        let cells: Vec<&Cell> = g.rows.iter().flatten().take(left).collect();
        left -= cells.len();
        let (area, _) = ui.allocate_exact_size(vec2(9.0 * SMALL, cells.len().div_ceil(9) as f32 * SMALL), Sense::hover());
        for (n, c) in cells.into_iter().enumerate() {
            let r = Rect::from_min_size(area.min + vec2((n % 9) as f32, (n / 9) as f32) * SMALL, vec2(SMALL, SMALL)).shrink(0.5);
            slot(ui.painter(), r, ui.visuals().dark_mode, false);
            if let Some(s) = &c.stack {
                thing(ui.painter(), r, r.shrink(1.5), s, look);
            }
        }
    }
    ui.label(RichText::new(t!("world_map-3d-chest-click")).weak());
}

/// An empty slot as the game has it: sunk in, lit from below; violet under a thing with enchantments.
fn slot(p: &egui::Painter, r: Rect, dark: bool, enchanted: bool) {
    let (fill, shade, light) = if dark { (44, 22, 82) } else { (158, 96, 250) };
    let fill = Color32::from_gray(fill);
    let fill = if enchanted { fill.lerp_to_gamma(Color32::from_rgb(0x9A, 0x5C, 0xF0), 0.3) } else { fill };
    p.rect_filled(r, 1.0, fill);
    let line = |a, b, c| p.line_segment([a, b], Stroke::new(1.0, Color32::from_gray(c)));
    let r = r.shrink(0.5);
    line(r.left_bottom(), r.right_bottom(), light);
    line(r.right_top(), r.right_bottom(), light);
    line(r.left_top(), r.right_top(), shade);
    line(r.left_top(), r.left_bottom(), shade);
}

/// A thing looked for: its slot ringed.
fn ring(p: &egui::Painter, r: Rect) {
    p.rect_stroke(r.expand(1.0), 2.0, Stroke::new(3.0, Color32::from_black_alpha(200)), egui::StrokeKind::Outside);
    p.rect_stroke(r, 2.0, Stroke::new(2.5, crate::ui::ACCENT), egui::StrokeKind::Outside);
}

/// What is in a container or with a player, small: its slots as they lie, the things looked for ringed.
pub(in crate::world) fn small(ui: &mut egui::Ui, p: &chest::Peek, words: &HashMap<String, String>, marked: &[Stack]) {
    let Some((seen, texture)) = &p.seen else { return };
    let look = Look { seen, texture, words, marked };
    const ROWS: usize = 7;
    let mut left = ROWS;
    for g in &seen.groups {
        // Rows with what is looked for, where not all have room.
        let has = |row: &Vec<Cell>| row.iter().any(|c| c.stack.as_ref().is_some_and(|s| chest::is_marked(s, marked)));
        let all: Vec<&Vec<Cell>> = g.rows.iter().filter(|row| seen.groups.len() == 1 && g.rows.len() <= ROWS || has(row)).take(left).collect();
        left -= all.len();
        for row in all {
            let (area, _) = ui.allocate_exact_size(vec2(row.len().min(11) as f32 * SMALL, SMALL), Sense::hover());
            for (n, c) in row.iter().take(11).enumerate() {
                let r = Rect::from_min_size(area.min + vec2(n as f32 * SMALL, 0.0), vec2(SMALL, SMALL)).shrink(0.5);
                slot(ui.painter(), r, ui.visuals().dark_mode, false);
                if let Some(s) = &c.stack {
                    thing(ui.painter(), r, r.shrink(1.5), s, &look);
                    if c.coming {
                        chest_loot::dashed(ui.painter(), r);
                    }
                    if chest::is_marked(s, marked) {
                        ring(ui.painter(), r.shrink(1.5));
                    }
                }
            }
        }
    }
}

/// A thing in slot `r`: its picture, how worn it is, how many, whether there is something in it.
pub(super) fn thing(p: &egui::Painter, r: Rect, inner: Rect, t: &Stack, look: &Look) {
    picture(p, inner, t, look);
    let k = inner.width() / THING;
    if let Some(all) = t.durability.filter(|a| *a > 0 && t.damage > 0) {
        let left = (1.0 - t.damage as f32 / all as f32).clamp(0.0, 1.0);
        let bar = Rect::from_min_size(inner.left_bottom() + vec2(2.0, -4.0), vec2(inner.width() - 4.0, 3.0 * k));
        p.rect_filled(bar.expand(0.5), 1.0, Color32::BLACK);
        let color = egui::ecolor::Hsva::new(left / 3.0, 0.9, 0.9, 1.0);
        p.rect_filled(bar.with_max_x(bar.left() + bar.width() * left), 1.0, color);
    }
    if !t.inside.is_empty() {
        // Four little slots in its corner: there is something in it.
        let at = r.left_top() + vec2(3.0, 3.0);
        p.rect_filled(Rect::from_min_size(at, vec2(9.0, 9.0)), 1.0, Color32::from_black_alpha(220));
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            p.rect_filled(Rect::from_min_size(at + vec2(1.0 + x * 4.0, 1.0 + y * 4.0), vec2(3.0, 3.0)), 0.0, Color32::from_rgb(0xF5, 0xC2, 0x4B));
        }
    }
    if t.n > 1 {
        let text = t.n.to_string();
        let font = egui::FontId::proportional(FONT);
        for (d, c) in [(1.0, Color32::BLACK), (0.0, Color32::WHITE)] {
            p.text(r.right_bottom() - vec2(3.0, 1.0) + vec2(d, d), egui::Align2::RIGHT_BOTTOM, &text, font.clone(), c);
        }
    }
}

/// A thing's picture; drawn by the game's code, its first letter on a colour of its own.
pub(super) fn picture(p: &egui::Painter, r: Rect, t: &Stack, look: &Look) {
    match look.seen.icons.get(&key(t)) {
        Some(&k) => {
            p.image(look.texture.id(), r, part(k, look.texture), Color32::WHITE);
        }
        None => letter(p, r, &look.names().thing(t)),
    }
}

fn letter(p: &egui::Painter, r: Rect, name: &str) {
    p.circle_filled(r.center(), r.width() * 0.375, crate::ui::letter_color(name));
    p.text(r.center(), egui::Align2::CENTER_CENTER, crate::ui::first_letter(name), egui::FontId::proportional(FONT), Color32::WHITE);
}

/// Where picture `k` is in the texture.
fn part(k: usize, texture: &egui::TextureHandle) -> Rect {
    let [w, h] = texture.size().map(|v| v as f32);
    let min = egui::pos2((k % ROW * SIDE) as f32 / w, (k / ROW * SIDE) as f32 / h);
    Rect::from_min_size(min, vec2(SIDE as f32 / w, SIDE as f32 / h))
}
