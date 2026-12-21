//! The card of the chunk clicked on the map (`world/map.rs` puts it by the chunk), as maps have a place's card: what
//! the place is on top (a structure, else its biome), its middle to copy, then what is in it, the players and the
//! other dimension, each line with the sign or the colour the map gives it (a click on a colour shows the map in those
//! colours); the chunk's number, blocks and size under «Подробнее». The trim's and the portals' parts are their files'.

use super::layers::{self, SIGN_GAP, SIGN_ROOM, Sign, keep_room, sign, sign_row};
use super::{Map, Tab, Win, biome_name, days_ago, finds_line, minutes_text, structure_name, find, portal, portal_view, trim};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::world::chunk;
use crate::world::cut::{self, Pos};
use crate::world::draw::{self, Paint};
use eframe::egui::{self, Color32, RichText, vec2};

/// What is known of a chunk, gathered once a frame for its card.
struct Facts {
    at: Pos,
    read: bool,                       // its region was read
    here: bool,                       // the game made it
    ticks: u32,                       // players' time near it
    saved: u16,                       // the day the game last saved it (`Area::saved`)
    sectors: u8,  // as the map paints it (`draw::sectors_of`)
    size: String, // in words (`draw::size_words`)
    broken: bool,                     // it could not be read
    unfinished: bool,                 // the game only began to make it
    biome: Option<(String, Color32)>, // its name, and its colour on the map
    finds: u8,
    structures: Vec<(String, String, String, Sign)>, // those over its middle: name, in words, what else (`find::more`), badge
    spawners: usize,
}

impl Facts {
    fn of(map: &Map, w: &Win, at: Pos, ctx: &egui::Context) -> Facts {
        let (key, i) = cut::split(at);
        let area = map.areas.get(&key);
        let a = area.filter(|a| a.state[i] & cut::HERE != 0);
        let biome = a.filter(|a| a.biome[i] > 0).map(|a| {
            let id = w.colors.biomes.lock().ok().and_then(|l| l.list.get(a.biome[i] as usize - 1).cloned()).unwrap_or_default();
            let color = map.biome_colors.get(a.biome[i] as usize).copied().unwrap_or_else(|| draw::biome_color(&id));
            (biome_name(&w.words, &id), color)
        });
        let (mx, mz) = middle(at);
        let names = w.colors.structures.lock().ok();
        let structures = map
            .areas
            .values()
            .flat_map(|a| a.starts.iter())
            .filter(|(_, b)| (b[0]..=b[2]).contains(&mx) && (b[1]..=b[3]).contains(&mz) && layers::shows(w, map, b))
            .map(|(k, b)| {
                // As the lists and the map's labels have it; the bare name only until the kinds are made.
                let id = names.as_ref().and_then(|l| l.list.get(*k as usize)).map_or("", |s| s.as_str());
                let plain = || structure_name(id, &w.mods);
                let name = find::label(w, *k).map_or_else(plain, str::to_string);
                let about = find::about(w, *k).map_or_else(plain, str::to_string);
                let badge = layers::structure_sign(ctx, w, id, layers::is_under(id, b, map.dim.id.ends_with("overworld")));
                (name, about, find::more(w, *k).unwrap_or("").to_string(), badge)
            })
            .collect();
        Facts {
            at,
            read: area.is_some(),
            here: a.is_some(),
            ticks: a.map_or(0, |a| a.inhabited[i]),
            saved: a.map_or(0, |a| a.saved[i]),
            sectors: a.map_or(0, |a| draw::sectors_of(a, i)),
            size: a.map_or_else(String::new, |a| super::size_words(a, i)),
            broken: a.is_some_and(|a| a.state[i] & cut::READ == 0),
            unfinished: a.is_some_and(|a| a.state[i] & cut::READ != 0 && a.state[i] & cut::FULL == 0),
            biome,
            // Fair play: no spawners; finds only where players came near; in a world of several players no one's
            // hiding places.
            finds: a.map_or(0, |a| a.finds[i])
                & if layers::hides_finds(w) { chunk::OPENED } else { u8::MAX }
                & if w.fair.on && !map.fair.near.as_ref().is_some_and(|n| n.near(at)) { 0 } else { u8::MAX },
            structures,
            spawners: if w.fair.on { 0 } else { area.map_or(0, |a| a.spawners.iter().filter(|s| (s[0] >> 4, s[2] >> 4) == at).count()) },
        }
    }

    /// Days since players were last here: only where they stayed (the game saves land a mod makes ahead and what was
    /// in sight too).
    fn days(&self) -> Option<u32> {
        (self.saved > 0 && self.ticks > 0).then(|| draw::today().saturating_sub(self.saved) as u32)
    }
}

/// The middle of a chunk, in blocks: what is copied, as the game's F3 screen says a place.
fn middle(at: Pos) -> (i32, i32) {
    (at.0 * 16 + 8, at.1 * 16 + 8)
}

/// The card of the chunk at `at`. The cross and Esc close it.
pub(super) fn show(ui: &mut egui::Ui, w: &mut Win, at: Pos) {
    let Some(map) = w.map.as_ref() else { return };
    let f = Facts::of(map, w, at, ui.ctx());
    let other_side = w.tab == Tab::Map && portal::way(&map.dim.id).is_some();
    head(ui, w, &f);
    place(ui, w, &f);
    if f.here {
        things(ui, w, &f);
        ui.separator();
        players(ui, w, &f);
    } else {
        sign_row(ui, None, RichText::new(if f.read { t!("world_side-chunk-none") } else { t!("world_side-chunk-later") }).weak());
    }
    if other_side {
        ui.separator();
        portal_view::card(ui, w, at);
    }
    // On the trim's tab, what the trim does with it; «Подробнее» last.
    if w.tab == Tab::Trim {
        ui.separator();
    }
    trim::card(ui, w, at);
    if f.here {
        more(ui, w, &f);
    }
}

/// On top: what the place is (a structure with its sign, else the biome with its colour, else the chunk's number),
/// the cross; under a structure's name its variant, where it comes from and the biome.
fn head(ui: &mut egui::Ui, w: &mut Win, f: &Facts) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = SIGN_GAP;
        let title = match (f.structures.first(), &f.biome) {
            (Some(s), _) => {
                sign(ui, s.3);
                s.0.clone()
            }
            (None, Some((name, color))) => {
                paint_button(ui, w, *color, Paint::Biome);
                name.clone()
            }
            (None, None) => {
                keep_room(ui);
                t!("world_side-chunk", x = f.at.0, z = f.at.1)
            }
        };
        // The name wraps before the cross.
        let room = (ui.available_width() - 28.0 - SIGN_GAP).max(60.0);
        ui.allocate_ui_with_layout(vec2(room, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.add(egui::Label::new(RichText::new(title).strong().size(16.5)).wrap());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
            let close = ui.add(egui::Button::new(icons::atom(Icon::Close, 16.0)).min_size(vec2(28.0, 28.0))).tip(t!("common-close"));
            name_for_reader(&close, || t!("common-close"));
            if close.clicked()
                && let Some(m) = w.map.as_mut()
            {
                m.picked = None;
            }
        });
    });
    if let Some(s) = f.structures.first() {
        let mut under: Vec<&str> = s.2.split(" · ").filter(|p| !p.is_empty()).collect();
        if let Some((b, _)) = &f.biome
            && !under.contains(&b.as_str())
        {
            under.push(b);
        }
        if !under.is_empty() {
            sign_row(ui, None, RichText::new(under.join(" · ")).weak());
        }
    }
}

/// The chunk's middle, as the game's F3 screen says it, and «Скопировать».
fn place(ui: &mut egui::Ui, w: &mut Win, f: &Facts) {
    let (mx, mz) = middle(f.at);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = SIGN_GAP;
        keep_room(ui);
        ui.label(RichText::new(t!("world_map-here", x = mx, z = mz)).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let copy = egui::Button::new((icons::atom(Icon::Copy, 15.0), t!("world_side-chunk-copy.short"))).min_size(vec2(0.0, 30.0));
            let copy = ui.add(copy).tip(t!("world_side-chunk-copy.tip", keys = shortcut(egui::Modifiers::COMMAND, egui::Key::V)));
            name_for_reader(&copy, || t!("world_side-chunk-copy"));
            if copy.clicked()
                && let Some(map) = w.map.as_mut()
            {
                ui.ctx().copy_text(format!("{mx} {mz}"));
                map.copied = ui.ctx().input(|i| i.time);
            }
        });
    });
    let now = ui.ctx().input(|i| i.time);
    if w.map.as_ref().is_some_and(|m| now - m.copied < 3.0) {
        sign_row(ui, None, RichText::new(t!("world_side-chunk-copied", x = mx, z = mz)).weak());
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(3));
    }
}

/// What is in the chunk, a line each with its sign: what is worth keeping, the chests players opened (quieter: a
/// trace, not a thing to keep), the other structures over it, its spawners. Nothing: no part.
fn things(ui: &mut egui::Ui, w: &Win, f: &Facts) {
    // On the map's tab the portals' part says the portal.
    let told = if w.tab == Tab::Map { chunk::PORTAL } else { 0 };
    let worth: Vec<u8> = [chunk::BEACON, chunk::DIAMOND, chunk::NETHERITE, chunk::SHULKER, chunk::ITEMS, chunk::PORTAL].into_iter().filter(|&b| f.finds & b & !told != 0).collect();
    let opened = f.finds & chunk::OPENED != 0;
    if worth.is_empty() && !opened && f.structures.len() < 2 && f.spawners == 0 {
        return;
    }
    ui.separator();
    for b in worth {
        sign_row(ui, Some(Sign::Finds(b)), finds_line(b));
    }
    if opened {
        sign_row(ui, Some(Sign::Finds(chunk::OPENED)), RichText::new(t!("world_side-chunk-opened")).weak());
    }
    for s in f.structures.iter().skip(1) {
        sign_row(ui, Some(s.3), s.1.as_str());
    }
    if f.spawners > 0 {
        sign_row(ui, Some(Sign::Spawner), t!("world_side-chunk-spawners", n = f.spawners));
    }
}

/// The players: how long they were near, when last, each with its colour on the map; a chunk the game could not read
/// or only began to make.
fn players(ui: &mut egui::Ui, w: &mut Win, f: &Facts) {
    let time = if f.ticks == 0 { t!("world-here-nobody") } else { t!("world-here-time", time = minutes_text(f.ticks as u64)) };
    paint_row(ui, w, draw::heat(f.ticks), Paint::Time, time);
    if let Some(d) = f.days() {
        paint_row(ui, w, draw::age_color(d), Paint::Age, t!("world-here-saved", when = days_ago(f.saved)));
    }
    if f.broken {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = SIGN_GAP;
            let h = ui.text_style_height(&egui::TextStyle::Body).max(16.0);
            let (r, _) = ui.allocate_exact_size(vec2(SIGN_ROOM, h), egui::Sense::hover());
            icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(16.0, 16.0)), Icon::Alert, *RED);
            ui.add(egui::Label::new(t!("world-here-unreadable")).wrap());
        });
    } else if f.unfinished {
        paint_row(ui, w, draw::UNFINISHED, Paint::Edges, t!("world-here-edge"));
    }
}

/// Under «Подробнее» (folded; opened, it stays open for the next chunk): the chunk's number, its blocks, its size.
fn more(ui: &mut egui::Ui, w: &mut Win, f: &Facts) {
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id("world-card-more"), false);
    ui.horizontal(|ui| {
        let arrow = state.show_toggle_button(ui, egui::collapsing_header::paint_default_icon);
        // The arrow is a stop of Tab: a screen reader says what it opens, and whether it is open.
        arrow.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::Button, true, state.is_open(), t!("world_side-more")));
        if ui.add(egui::Label::new(RichText::new(t!("world_side-more")).weak()).sense(egui::Sense::click())).clicked() {
            state.toggle(ui);
        }
    });
    state.show_body_unindented(ui, |ui| {
        sign_row(ui, None, t!("world_side-chunk", x = f.at.0, z = f.at.1));
        sign_row(ui, None, t!("world_side-chunk-blocks", x0 = f.at.0 * 16, z0 = f.at.1 * 16, x1 = f.at.0 * 16 + 15, z1 = f.at.1 * 16 + 15));
        paint_row(ui, w, draw::size_color(f.sectors), Paint::Size, f.size.clone());
    });
}

/// A line with the colour the map paints this place in before it (`paint_button`).
fn paint_row(ui: &mut egui::Ui, w: &mut Win, color: Color32, paint: Paint, text: impl Into<egui::WidgetText>) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = SIGN_GAP;
        paint_button(ui, w, color, paint);
        ui.add(egui::Label::new(text).wrap());
    });
}

/// The colour the map paints this place in with colours `paint`, as the legend's keys have it: a click shows the map
/// in them (their legend comes too). Ringed while the map shows them. It takes clicks 24 points around, more than it
/// looks, for an unsteady hand.
fn paint_button(ui: &mut egui::Ui, w: &mut Win, color: Color32, paint: Paint) {
    let h = ui.text_style_height(&egui::TextStyle::Body).max(16.0);
    let (r, _) = ui.allocate_exact_size(vec2(SIGN_ROOM, h), egui::Sense::hover());
    let id = ui.make_persistent_id(("world-card-paint", paint as u8));
    let resp = ui.interact(egui::Rect::from_center_size(r.center(), vec2(24.0, 24.0)), id, egui::Sense::click());
    let name = t!("world_side-chunk-paint", colors = layers::paint_name(paint));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &name));
    let v = ui.visuals();
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(resp.rect.shrink(2.0), 4.0, v.widgets.hovered.weak_bg_fill);
    }
    if w.layers.paint == paint {
        let ring = egui::Rect::from_center_size(r.center(), vec2(18.0, 18.0));
        ui.painter().rect_stroke(ring, 4.0, egui::Stroke::new(1.5, v.text_color()), egui::StrokeKind::Inside);
    }
    layers::paint_key(ui.painter(), r.center(), color);
    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).tip(name).clicked() {
        layers::show_paint(w, paint);
    }
}
