//! The advancement chosen: its name over its page's picture, how far the other players are, a square for each of its parts,
//! and what is still to do, with where the biomes among it are.

use super::defs::{Def, Set};
use super::land::{self, Home};
use super::parts::{About, Deed, Part};
use super::pics::{self, Pic};
use super::record::{Got, Record};
use super::view::{BIG, Ink, Kit, NAME, SMALL, Shade, TEXT, TITLE, bar, cell_fill, dashed, edge, pair, words};
use super::{Light, Person, State};
use crate::ui::{GREEN, as_heading, columns, contrast, hint};
use crate::world::cut::Pos;
use crate::world::route::Dir;
use crate::world::stack::Stack;
use crate::world::{Tab, View, Win, dim_name, find, layers, thing_icons, things};
use eframe::egui::{self, Color32, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, accesskit, pos2, vec2};

/// What is lacking is told of the first so many; the rest at a click.
const LACKING: usize = 24;
/// How often the land read since is looked over, in seconds.
const ANEW: f64 = 0.5;

/// Where a biome still to be visited is.
enum Place {
    Under, // under the ground
    Near(Spot),
    Looking, // the land is being read
    Nowhere, // not on the land there is
}

#[derive(Clone, Copy)]
struct Spot {
    dim: usize,
    biome: u8,
    at: Pos,
    way: Option<(u64, Dir)>, // from the player, if they are in that dimension
}

/// Its head: what it is, how far the player and the others are.
pub(super) fn top(ui: &mut egui::Ui, w: &Win, s: &State, set: &Set, r: &Record, d: usize) {
    let kit = Kit { set, icons: &w.things.icons, pics: &s.pics };
    ui.spacing_mut().item_spacing.y = 0.0;
    hero(ui, &kit, &set.defs[d], &r.got[d]);
    others(ui, &kit, s, d);
}

/// Under it: its parts, and those lacking.
pub(super) fn rest(ui: &mut egui::Ui, w: &mut Win, s: &mut State, set: &Set, r: &Record, d: usize) {
    land_here(ui.ctx(), w, s);
    let (def, got) = (&set.defs[d], &r.got[d]);
    let kit = Kit { set, icons: &w.things.icons, pics: &s.pics };
    let (mut show, mut all) = (None, s.all);
    egui::Frame::new().inner_margin(egui::Margin::symmetric(18, 14)).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        let lacking: Vec<&Vec<u16>> = def.needs.iter().filter(|g| !g.iter().any(|p| done(got, *p))).collect();
        // Steps of a count ("1", "2", …) are not things one by one.
        let counter = def.needs.len() > 1 && def.parts.iter().all(|p| p.about == About::Word && p.key.ends_with(|c: char| c.is_ascii_digit()));
        if counter {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
            bar(ui.painter(), r, got.n as f32 / def.needs.len() as f32, false);
            return;
        }
        if def.needs.len() > 1 {
            mosaic(ui, w, &kit, def, got);
            ui.add_space(8.0);
        }
        // One thing asked for: told of where it is not the words above again — any of several, a biome to be found.
        let any = def.needs.len() == 1;
        let cards: Vec<Vec<&Part>> = match lacking.first() {
            None => return,
            Some(g) if any => {
                let named = g.len() > 1 && g.iter().all(|&p| def.parts[p as usize].about != About::Word);
                g.iter().map(|&p| vec![&def.parts[p as usize]]).filter(|p| named || matches!(p[0].about, About::Biome(_))).collect()
            }
            Some(_) => lacking.iter().map(|g| g.iter().map(|&p| &def.parts[p as usize]).collect()).collect(),
        };
        if cards.is_empty() {
            return;
        }
        let title = if any && cards.len() > 1 { t!("advancements-any") } else { t!("advancements-lacking") };
        as_heading(&ui.label(RichText::new(title).size(NAME).strong()), 3);
        ui.add_space(2.0);
        let most = if all { cards.len() } else { LACKING };
        show = lack(ui, w, s, &kit, &cards[..cards.len().min(most)]);
        if cards.len() > most && ui.button(t!("advancements-rest", n = cards.len() - most)).clicked() {
            all = true;
        }
    });
    s.all = all;
    if let Some(spot) = show {
        to_map(w, s, spot);
    }
}

fn done(got: &Got, part: u16) -> bool {
    got.parts.iter().any(|p| p.0 == part)
}

/// "получено 28 ноября".
pub(super) fn done_words(at: i64) -> String {
    if at > 0 { t!("advancements-done-on", date = date(at)) } else { t!("advancements-done") }
}

/// A day in words, with its year if it is another than this one.
pub(super) fn date(at: i64) -> String {
    let [year, month, day, ..] = crate::time::civil(at);
    let words = t!("ui-day", day = day, month = month);
    if year == crate::time::civil(crate::time::now() as i64)[0] { words } else { t!("advancements-date", date = words, year = year.to_string()) }
}

/// The head: over its page's picture, the badge, its words, how much is done.
fn hero(ui: &mut egui::Ui, kit: &Kit, def: &Def, got: &Got) {
    let v = ui.visuals().clone();
    let (ink, wide) = (Ink::over(&v), ui.available_width());
    let p = ui.painter().clone();
    let (n, of) = (got.n as usize, def.needs.len());
    let small = wide < 420.0;
    let badge = pics::sharp(ui.ctx(), if small { 52.0 } else { 78.0 });
    let state = match got.at {
        Some(at) => done_words(at),
        None if of > 1 => t!("advancements-left", n = of - n),
        None => t!("advancements-not-yet"),
    };
    let num = (of > 1).then(|| pair(&p, &t!("advancements-of", n = n, all = of), &n.to_string(), (BIG, 17.0), ink));
    let under = words(&p, &state, TEXT, if got.at.is_some() || of > 1 { ink.good } else { ink.weak }, 260.0, 1);
    let side = num.as_ref().map_or(0.0, |g| g.size.x).max(under.size().x);
    let left = 16.0 + badge + 16.0;
    let room = wide - left - side - 34.0;
    let title = words(&p, &def.title, TITLE, ink.strong, room, 2);
    let about = words(&p, &def.about, TEXT, ink.weak, room, if small { 6 } else { 4 });
    let text = title.size().y + 2.0 + about.size().y;
    let high = (text + 26.0).max(badge + 26.0);
    let (r, resp) = ui.allocate_exact_size(vec2(wide, high), Sense::hover());
    let round = CornerRadius { nw: 13, ne: 13, sw: 0, se: 0 };
    kit.backdrop(&p, r, round, &kit.set.sections[def.section].back, v.window_fill, Shade::Across);
    p.hline(r.x_range(), r.bottom() - 0.5, edge(&v));
    kit.badge(&p, pos2(r.left() + 16.0 + badge / 2.0, r.center().y), badge, def, got.at.is_some());
    let top = r.center().y - text / 2.0;
    let gap = title.size().y + 2.0;
    p.galley(pos2(r.left() + left, top), title, ink.strong);
    p.galley(pos2(r.left() + left, top + gap), about, ink.weak);
    let right = r.right() - 18.0;
    let tall = num.as_ref().map_or(0.0, |g| g.size.y - 4.0) + under.size().y;
    let mut y = r.center().y - tall / 2.0;
    if let Some(g) = num {
        let (x, h) = (right - g.size.x, g.size.y - 4.0);
        g.paint(&p, pos2(x, y));
        y += h;
    }
    p.galley(pos2(right - under.size().x, y), under, ink.weak);
    resp.widget_info(|| {
        let of = if of > 1 { format!(" {}.", t!("advancements-of", n = n, all = of)) } else { String::new() };
        egui::WidgetInfo::labeled(accesskit::Role::Heading, true, format!("{}. {}{of} {state}", def.title, def.about))
    });
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_level(2));
}

/// How far the others are with it, the farthest first; those with no room are only counted.
fn others(ui: &mut egui::Ui, kit: &Kit, s: &State, d: usize) {
    let of = kit.set.defs[d].needs.len();
    let mut all: Vec<(u16, &Person)> = s.people.iter().filter(|p| p.uuid != s.who).filter_map(|p| Some((*p.count.as_ref()?.n.get(d)?, p))).filter(|a| a.0 > 0).collect();
    if all.is_empty() {
        return;
    }
    all.sort_by_key(|a| std::cmp::Reverse(a.0));
    let v = ui.visuals().clone();
    let (ink, wide) = (Ink::plain(&v), ui.available_width());
    let (r, resp) = ui.allocate_exact_size(vec2(wide, 38.0), Sense::hover());
    let p = ui.painter();
    p.hline(r.x_range(), r.bottom() - 0.5, edge(&v));
    let y = r.center().y;
    let put = |x: f32, g: std::sync::Arc<egui::Galley>| {
        let size = g.size();
        p.galley(pos2(x, y - size.y / 2.0), g, ink.strong);
        x + size.x
    };
    let mut x = put(r.left() + 18.0, words(p, &t!("advancements-others"), TEXT, ink.weak, wide, 1)) + 18.0;
    let far = |n: u16| t!("advancements-of", n = n, all = of);
    let mut shown = 0;
    for (n, who) in &all {
        let name = words(p, &person_name(who), TEXT, ink.strong, 150.0, 1);
        let count = (of > 1).then(|| words(p, &far(*n), TEXT, ink.weak, 150.0, 1));
        let need = 28.0 + name.size().x + count.as_ref().map_or(0.0, |c| c.size().x + 8.0);
        let keep = if shown + 1 < all.len() { 70.0 } else { 0.0 };
        if x + need + keep > r.right() - 14.0 {
            break;
        }
        head(kit, p, Rect::from_center_size(pos2(x + 11.0, y), vec2(22.0, 22.0)), who);
        x = put(x + 28.0, name);
        x = count.map_or(x, |c| put(x + 8.0, c)) + 20.0;
        shown += 1;
    }
    if shown < all.len() {
        put(x, words(p, &t!("advancements-rest", n = all.len() - shown), TEXT, ink.weak, 120.0, 1));
    }
    let line = |a: &(u16, &Person)| if of > 1 { format!("{}: {}", person_name(a.1), far(a.0)) } else { person_name(a.1) };
    const TOLD: usize = 40;
    let more = all.len().checked_sub(TOLD).filter(|n| *n > 0).map(|n| t!("advancements-rest", n = n));
    let told = || all.iter().take(TOLD).map(line).chain(more.clone()).collect::<Vec<_>>();
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Label, true, format!("{}. {}", t!("advancements-others"), told().join(", "))));
    if shown < all.len() {
        resp.on_hover_text(told().join("\n"));
    }
}

pub(super) fn person_name(p: &Person) -> String {
    if p.name.is_empty() { t!("world-player-unknown") } else { p.name.clone() }
}

/// A player's head, till it is there a square of the panel's colour.
pub(super) fn head(kit: &Kit, p: &egui::Painter, r: Rect, who: &Person) {
    let r = pics::on_grid(p.ctx(), r);
    if !kit.pics.paint(p, r, &pics::head(&who.uuid), 4.0, Color32::WHITE) {
        p.rect_filled(r, 4.0, p.ctx().global_style().visuals.widgets.inactive.weak_bg_fill);
    }
}

/// A part's picture in `r`; `k`: how bright. A biome's ground fills it, a thing lies in it.
fn picture(p: &egui::Painter, w: &Win, kit: &Kit, r: Rect, part: &Part, k: f32) {
    let round = (r.width() * 0.16).min(7.0);
    let tint = Color32::from_white_alpha((k * 255.0) as u8);
    let inside = r.shrink(r.width() * 0.1);
    let thing = |s: Stack| kit.icons.tinted(p, inside, &s, &part.name, k);
    match &part.about {
        About::Biome(id) => {
            if !kit.pics.paint(p, r, &Pic::Ground(id.clone()), round, tint) {
                p.rect_filled(r, round, crate::ui::letter_color(&part.name).gamma_multiply(0.4 * k));
            }
        }
        About::Mob(id) => thing(thing_icons::egg(id)),
        About::Look { mob, look } => {
            let pic = Pic::Look(mob.clone(), look.clone());
            if kit.pics.get(p.ctx(), &pic).is_err_and(|none| none) {
                thing(thing_icons::egg(mob));
            } else {
                kit.pics.paint(p, inside, &pic, 3.0, tint);
            }
        }
        About::Thing(id) => thing(Stack { id: id.clone(), n: 1, ..Default::default() }),
        About::Place(id) => {
            let layers::Sign::Badge(face, under) = layers::structure_sign(p.ctx(), w, id, false) else { return };
            crate::world::badges::badge(p, r.center(), r.width() * 0.36, face, under, k);
        }
        About::Word => {
            let c = crate::ui::letter_color(&part.name);
            p.circle_filled(r.center(), r.width() * 0.34, c.gamma_multiply(0.75 * k));
            let size = if r.width() > 30.0 { 15.5 } else { SMALL };
            p.text(r.center(), egui::Align2::CENTER_CENTER, crate::ui::first_letter(&part.name), egui::FontId::proportional(size), Color32::WHITE.gamma_multiply(k));
        }
    }
}

/// What a group is called: any of its parts.
fn group_name(parts: &[&Part]) -> String {
    match parts {
        [] => String::new(),
        [a] => a.name.clone(),
        [a, b] => t!("advancements-or", a = a.name.as_str(), b = b.name.as_str()),
        [a, .., b] if parts.len() < 5 => {
            let first: Vec<&str> = parts[..parts.len() - 1].iter().map(|p| p.name.as_str()).collect();
            let _ = a;
            t!("advancements-or", a = first.join(", "), b = b.name.as_str())
        }
        [a, b, ..] => t!("advancements-or-more", a = format!("{}, {}", a.name, b.name), n = parts.len() - 2),
    }
}

/// A square for each thing wanted: those done, then those lacking. One stop for Tab, which says it in words.
fn mosaic(ui: &mut egui::Ui, w: &Win, kit: &Kit, def: &Def, got: &Got) {
    let of = def.needs.len();
    let side = match of {
        ..=18 => 50.0,
        19..=70 => 40.0,
        71..=160 => 30.0,
        161..=400 => 22.0,
        _ => 14.0,
    };
    let (gap, wide) = (if side > 22.0 { 6.0 } else { 3.0 }, ui.available_width());
    let side = pics::whole(ui.ctx(), side);
    let cols = (((wide + gap) / (side + gap)) as usize).max(1);
    // Spread over the whole width where they take more than a row.
    let step = if of > cols { (wide - side) / (cols - 1).max(1) as f32 } else { side + gap };
    let rows = of.div_ceil(cols);
    let (place, resp) = ui.allocate_exact_size(vec2(wide, rows as f32 * (side + gap) - gap), Sense::focusable_noninteractive());
    let is = |g: &Vec<u16>| g.iter().find(|p| done(got, **p)).copied();
    let mut order: Vec<(Option<u16>, &Vec<u16>)> = def.needs.iter().map(|g| (is(g), g)).collect();
    order.sort_by_key(|o| o.0.is_none());
    let at = |k: usize| pics::on_grid(ui.ctx(), Rect::from_min_size(place.min + vec2((k % cols) as f32 * step, (k / cols) as f32 * (side + gap)), vec2(side, side)));
    let v = ui.visuals().clone();
    let (p, round) = (ui.painter(), (side * 0.16).min(7.0));
    let clip = ui.clip_rect();
    for (k, (hit, group)) in order.iter().enumerate() {
        let r = at(k);
        if !r.intersects(clip) {
            continue;
        }
        let part = &def.parts[hit.unwrap_or(group[0]) as usize];
        if hit.is_some() {
            p.rect_filled(r, round, cell_fill(&v));
            picture(p, w, kit, r, part, 1.0);
            p.rect_stroke(r, round, if contrast() { Stroke::new(1.5, *GREEN) } else { Stroke::new(1.0, Color32::from_white_alpha(26)) }, StrokeKind::Inside);
        } else {
            picture(p, w, kit, r, part, if v.dark_mode { 0.26 } else { 0.38 });
            dashed(p, r.shrink(0.5), round, v.weak_text_color());
        }
    }
    let names = |g: &[u16]| group_name(&g.iter().map(|&p| &def.parts[p as usize]).collect::<Vec<_>>());
    let missing: Vec<String> = order.iter().filter(|o| o.0.is_none()).map(|o| names(o.1)).collect();
    let found = t!("advancements-found", n = got.n, all = of);
    let said = if missing.is_empty() { found } else { t!("advancements-found-but", found = found, names = missing.join(", ")) };
    resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Image, true, &said));
    // What is under the pointer is told of.
    let under = ui.input(|i| i.pointer.hover_pos()).filter(|_| resp.contains_pointer()).and_then(|m| (0..of).find(|&k| at(k).contains(m)));
    if let Some((hit, group)) = under.map(|k| &order[k]) {
        let name = hit.map_or_else(|| names(group), |h| def.parts[h as usize].name.clone());
        let when = hit.and_then(|h| got.parts.iter().find(|p| p.0 == h)).map(|p| p.1);
        let text = match when {
            Some(at) if at > 0 => format!("{name}\n{}", date(at)),
            Some(_) => name,
            None => format!("{name}\n{}", t!("advancements-not-yet")),
        };
        resp.on_hover_text_at_pointer(text);
    }
}

/// What is lacking, a card each. The place to show on the map, if asked for.
fn lack(ui: &mut egui::Ui, w: &Win, s: &State, kit: &Kit, cards: &[Vec<&Part>]) -> Option<Spot> {
    const PIC: f32 = 36.0;
    let (gap, wide) = (8.0, ui.available_width());
    let cols = columns(wide, gap, 236.0, 3).min(cards.len().max(1)).max(1);
    let each = if cards.len() == 1 { wide.min(420.0) } else { (wide - gap * (cols - 1) as f32) / cols as f32 };
    let v = ui.visuals().clone();
    let ink = Ink::plain(&v);
    let mut out = None;
    let button = words(ui.painter(), &t!("advancements-show"), TEXT, ink.strong, 200.0, 1).size().x + 2.0 * ui.spacing().button_padding.x + 2.0;
    for row in cards.chunks(cols) {
        let made: Vec<_> = row
            .iter()
            .map(|parts| {
                let (note, spot) = note(w, s, parts);
                let room = each - PIC - 28.0 - if spot.is_some() { button + 8.0 } else { 0.0 };
                let name = words(ui.painter(), &group_name(parts), 15.5, ink.strong, room, 2);
                let under = words(ui.painter(), &note, SMALL, ink.weak, room, 3);
                (parts, note, spot, name, under)
            })
            .collect();
        let high = made.iter().map(|m| m.3.size().y + if m.1.is_empty() { 0.0 } else { m.4.size().y }).fold(PIC, f32::max) + 16.0;
        let (place, _) = ui.allocate_exact_size(vec2(wide, high), Sense::hover());
        for (k, (parts, note, spot, name, under)) in made.into_iter().enumerate() {
            let r = Rect::from_min_size(place.min + vec2(k as f32 * (each + gap), 0.0), vec2(each, high));
            if !ui.is_rect_visible(r) && spot.is_none() {
                continue;
            }
            let p = ui.painter().clone();
            p.rect_filled(r, 10.0, cell_fill(&v));
            if contrast() || !v.dark_mode {
                p.rect_stroke(r, 10.0, edge(&v), StrokeKind::Inside);
            }
            let pic = pics::on_grid(ui.ctx(), Rect::from_center_size(pos2(r.left() + 10.0 + PIC / 2.0, r.center().y), vec2(PIC, PIC)));
            picture(&p, w, kit, pic, parts[0], 1.0);
            let left = r.left() + 10.0 + PIC + 10.0;
            let tall = name.size().y + if note.is_empty() { 0.0 } else { under.size().y };
            let top = r.center().y - tall / 2.0;
            let words = name.size().y;
            p.galley(pos2(left, top), name, ink.strong);
            if !note.is_empty() {
                p.galley(pos2(left, top + words), under, ink.weak);
            }
            let title = group_name(parts);
            let resp = ui.interact(r, ui.scope_id().with(("lack", &*parts[0].key)), Sense::hover());
            resp.widget_info(|| egui::WidgetInfo::labeled(accesskit::Role::Label, true, if note.is_empty() { title.clone() } else { format!("{title}: {note}") }));
            if let Some(spot) = spot {
                let at = Rect::from_center_size(pos2(r.right() - 8.0 - button / 2.0, r.center().y), vec2(button, 28.0));
                // `put` would set the next row by the button, not by the card.
                let resp = ui.place(at, egui::Button::new(RichText::new(t!("advancements-show")).size(TEXT)).corner_radius(8.0));
                resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(title));
                if resp.clicked() {
                    out = Some(spot);
                }
            }
        }
    }
    if cards.iter().flatten().any(|p| matches!(&p.about, About::Biome(b) if !home(s, b).under)) && w.fair.on {
        ui.add_space(2.0);
        hint(ui, &t!("advancements-fair"));
    }
    out
}

fn home(s: &State, biome: &str) -> Home {
    s.set.as_ref().and_then(|x| x.homes.get(biome)).copied().unwrap_or_default()
}

/// What is said of a thing still to do, and where on the map it is.
fn note(w: &Win, s: &State, parts: &[&Part]) -> (String, Option<Spot>) {
    let places: Vec<Place> = parts.iter().filter_map(|p| if let About::Biome(b) = &p.about { Some(place(w, s, b)) } else { None }).collect();
    let near = places.iter().filter_map(|p| if let Place::Near(s) = p { Some(*s) } else { None }).min_by_key(|s| s.way.map_or(u64::MAX, |w| w.0));
    if let Some(spot) = near {
        let way = match spot.way {
            Some((n, _)) if n < 32 => t!("advancements-land-here"),
            Some((n, dir)) => t!("advancements-land-way", n = if n < 200 { n } else { n.div_ceil(10) * 10 }, dir = dir.word()),
            None => t!("advancements-land-seen"),
        };
        let other = w.dims.as_ref().and_then(|d| d.get(spot.dim)).filter(|_| spot.dim != w.dim);
        return (other.map_or(way.clone(), |d| t!("advancements-land-in", dim = dim_name(&d.id), way = way)), Some(spot));
    }
    if places.iter().any(|p| matches!(p, Place::Looking)) {
        return (t!("advancements-land-looking"), None);
    }
    if places.iter().any(|p| matches!(p, Place::Nowhere)) {
        return (t!("advancements-land-none"), None);
    }
    if !places.is_empty() {
        return (t!("advancements-land-under"), None);
    }
    match parts[0].deed {
        Deed::Other => (String::new(), None),
        deed => (t!("advancements-deed", deed = deed.word()), None),
    }
}

/// Where the player whose advancements these are is, in a dimension.
fn stands(w: &Win, s: &State, dim: &str) -> Option<(f64, f64)> {
    w.layer.players.iter().find(|p| p.uuid.eq_ignore_ascii_case(&s.who) && p.dim == dim).map(|p| (p.pos[0], p.pos[2]))
}

/// Where a biome is, as far as the land read tells.
fn place(w: &Win, s: &State, biome: &str) -> Place {
    let home = home(s, biome);
    let (Some(map), Some(all)) = (&w.map, &w.dims) else { return Place::Looking };
    let n = w.colors.biomes.lock().ok().and_then(|l| l.list.iter().position(|b| b == biome)).and_then(|k| u8::try_from(k + 1).ok());
    let spot = |dim: usize, at: Pos, biome: u8| {
        let to = land::middle(at);
        let way = stands(w, s, &all[dim].id).map(|(x, z)| ((to.0 - x).hypot(to.1 - z).round() as u64, Dir::of(to.0 - x, to.1 - z)));
        Place::Near(Spot { dim, biome, at, way })
    };
    if home.under {
        return Place::Under;
    }
    if let Some((n, at)) = n.and_then(|n| Some((n, *s.land.here.get(&n)?))) {
        return spot(w.dim, at, n);
    }
    let mut looking = false;
    for d in land::dims(home, all.iter().map(|d| d.id.as_str())) {
        if d == map.dim.id {
            looking |= !map.ready || map.areas.len() < map.present.len() || w.fair.on && map.fair.near.is_none() || s.land.told_by.is_none();
            continue;
        }
        match s.land.there.get(d) {
            Some((_, Some(near))) => {
                if let Some((n, at)) = n.and_then(|n| Some((n, *near.get(&n)?))) {
                    return spot(all.iter().position(|o| o.id == d).unwrap_or(w.dim), at, n);
                }
            }
            _ => looking = true,
        }
    }
    if looking { Place::Looking } else { Place::Nowhere }
}

/// The biomes of the dimension the map shows, told anew as more of it is read or the player moved.
fn land_here(ctx: &egui::Context, w: &Win, s: &mut State) {
    if super::wanted(s).iter().all(|b| b.1.under) {
        return;
    }
    let Some(map) = &w.map else { return };
    let from = stands(w, s, &map.dim.id).unwrap_or_else(|| things::from(w, map));
    let near = map.fair.near.as_ref();
    let key = (map.dim.id.clone(), w.trim.changed, if w.fair.on { map.fair.made + 1 } else { 0 }, (from.0 as i64, from.1 as i64));
    if s.land.told_by.as_ref() == Some(&key) || w.fair.on && near.is_none() {
        return;
    }
    let now = ctx.input(|i| i.time);
    let left = s.land.at + ANEW - now;
    if s.land.told_by.as_ref().is_some_and(|t| t.0 == key.0) && left > 0.0 {
        return ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    s.land.here = land::nearest(map.areas.iter(), from, |at| !w.fair.on || !near.is_some_and(|n| n.fogged(at)));
    (s.land.told_by, s.land.at) = (Some(key), now);
}

/// «Показать»: the map's tab, the biome lit on it.
fn to_map(w: &mut Win, s: &mut State, spot: Spot) {
    let Some(dim) = w.dims.as_ref().and_then(|d| d.get(spot.dim)).map(|d| d.id.clone()) else { return };
    let from = stands(w, s, &dim).unwrap_or(land::middle(spot.at));
    w.trim.cancel_frame();
    w.tab = Tab::Map;
    if let Some(m) = w.map.as_mut() {
        (m.dirty, m.requeue) = (true, true);
    }
    if spot.dim == w.dim {
        return find::light_biome(w, spot.biome, from);
    }
    let (x, z) = land::middle(spot.at);
    w.go = Some((spot.dim, Some(View { x, z, scale: 1.0 })));
    s.light = Some(Light { dim: spot.dim, biome: spot.biome, from, at: spot.at });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{node, temp};
    use crate::world::draw::Dim;
    use crate::world::marks::OVERWORLD;
    use egui::{Event, Key, Modifiers, RawInput};

    /// Under a row with «Показать» the next one stands as far as under any other, and so do the words after the last; the
    /// buttons are gone through with Tab, each telling of its biome.
    #[test]
    fn rows_with_a_button() {
        crate::i18n::set("ru");
        let root = temp("adv-rows");
        let world = root.join("saves/W");
        std::fs::create_dir_all(&world).unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&world);
        app.world.win.as_mut().unwrap().dims = Some(vec![Dim { id: OVERWORLD.into(), dir: world.clone(), regions: Vec::new(), bytes: 0 }]);
        app.world_show_dim(0, None);
        let w = app.world.win.as_mut().unwrap();
        w.fair.on = true;
        // The first and the last are on the land: a button in each of the two rows.
        let parts: Vec<Part> = ["One", "Two", "Three", "Four"].map(|n| Part { key: n.into(), about: About::Biome(n.into()), name: n.into(), deed: Deed::Other }).into();
        let cards: Vec<Vec<&Part>> = parts.iter().map(|p| vec![p]).collect();
        let mut s = State::default();
        for n in ["One", "Four"] {
            let k = w.colors.biomes.lock().unwrap().id(n);
            s.land.here.insert(k as u8 + 1, (0, 0));
        }
        let set = Set::default();
        let kit = Kit { set: &set, icons: &w.things.icons, pics: &s.pics };
        let draw = |events: Vec<Event>| {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(560.0, 400.0));
            let mut out = ctx.run_ui(RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                lack(ui, w, &s, &kit, &cards);
            });
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().unwrap()
        };
        draw(Vec::new());
        let t = draw(Vec::new());
        let card = |name: &str| t.nodes.iter().find(|(_, n)| n.label().or(n.value()).is_some_and(|l| l.starts_with(&format!("{name}: ")))).and_then(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("no «{name}»"));
        assert_eq!(card("One").y0, card("Two").y0, "two in a row");
        assert!((card("Three").y0 - card("One").y1 - 6.0).abs() < 1.0, "{:?} under {:?}", card("Three"), card("One"));
        let words = node(&t, &t!("advancements-fair")).and_then(|n| n.bounds()).unwrap();
        assert!(words.y0 >= card("Four").y1 + 6.0, "{words:?} under {:?}", card("Four"));
        for name in ["One", "Four"] {
            draw(vec![Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
            let t = draw(Vec::new());
            let on = &t.nodes.iter().find(|(id, _)| *id == t.focus).unwrap().1;
            assert_eq!((on.role(), on.label(), on.description()), (accesskit::Role::Button, Some(t!("advancements-show").as_str()), Some(name)));
        }
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }
}
