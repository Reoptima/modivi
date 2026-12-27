//! The world window's map (`world/mod.rs`): the picture of the visible part, put together from the regions' tiles;
//! drags move it or mark chunks for the trim, the wheel zooms around the pointer, keys as map mods have them; what is
//! read next. Over the picture: the things drawn by `world/layers.rs`, the portals' pairs and their planner by `world/portal_view.rs`, the
//! trim's marks by `world/trim/`; and the controls, on plates at the map's edges (Apple's maps, JourneyMap): the
//! layers and finding at the top left, the dimensions and «Списки» at the top right (the lists open under them, as
//! tall as they are: the map's tab has no column beside the map), the height as a slim slider at the right, going to
//! the player, the whole world and the zoom at the bottom right, one line of what is under the pointer along the
//! bottom with the scale beside it, the legend over it, the card of the chunk clicked by the chunk. What the pointer
//! is over (a structure, a find, a mark) is named by the pointer, and the chunk under it outlined: what a click opens.

use super::layers::{SIGN_GAP, Sign, sign};
use super::{Map, Tab, View, Win, biome_name, card, days_ago, dim_name, minutes_text, fair, find, layers, portal_view, put_view, side, trim, view3d};
use crate::ui::icons::Icon;
use crate::world::marks::Kind;
use crate::world::cut::{self, Pos};
use crate::ui::{Roomy, Tip, chip, chip_icon};
use crate::world::draw::{self, Job, Paint};
use eframe::egui::{self, Color32, Key, Pos2, Rect, RichText, Vec2, pos2, vec2};

/// How near and how far the map zooms: screen points per block.
pub(super) const ZOOM: (f64, f64) = (1.0 / 64.0, 16.0);

/// How long the map flies to a place it is sent to (`Map::go_to`).
pub(super) const FLY: f32 = 0.45;

/// The room kept between the map's edge and its plates, and between plates.
pub(super) const EDGE: f32 = 10.0;

/// The size of a square button over the map, and the room between groups of them (more than between two of a group).
pub(super) const SQUARE: f32 = 32.0;
pub(super) const GROUP: f32 = 10.0;

/// The map: the picture of the visible part, the marks on it, the controls over it; drags move it or mark chunks,
/// the wheel zooms around the pointer.
pub(super) fn map_ui(ui: &mut egui::Ui, w: &mut Win, size: egui::Vec2, now: f64) {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Image, true, t!("world_map-map")));
    // What one sees on it is in «Списки»; the keys are said with it.
    resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(t!("world_map-map.tip")));
    if std::mem::take(&mut w.keys_to_map) {
        resp.request_focus(); // not the window's first button (`ui::modal_area`): the arrows would move from button to button
    }
    let back = if ui.visuals().dark_mode { Color32::from_rgb(22, 24, 28) } else { Color32::from_rgb(214, 218, 224) };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 12.0, back);
    let trimming = w.tab == Tab::Trim;
    let painting = trim::painting(w);
    let framing = trim::framing(w);
    if w.map.is_none() {
        // Read, and no dimension has land the map can show: said so, not "reading" for ever.
        let text = match &w.dims {
            Some(d) if d.is_empty() && w.old => t!("world_map-empty.old"),
            Some(d) if d.is_empty() => t!("world_map-empty"),
            _ => t!("world-reading"),
        };
        let color = ui.visuals().weak_text_color();
        let mut job = egui::text::LayoutJob::simple(text.clone(), egui::FontId::proportional(16.0), color, (rect.width() - 48.0).max(160.0));
        job.halign = egui::Align::Center;
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        painter.galley(rect.center() - galley.rect.center().to_vec2(), galley, color);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Image, true, &text));
        return;
    }
    // The 3D view takes the map's place once it is made; till then the map stays.
    if w.tab == Tab::Map {
        view3d::follow_dim(w);
        view3d::gate_step(ui.ctx(), w, now);
    }
    if view3d::ready(w) && w.tab == Tab::Map {
        view3d::ui(ui, w, rect, &resp, now);
        view3d::gate_over(ui, w, rect, now);
        return;
    }
    if painting && resp.has_focus() {
        ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key {
            key: Key::Enter | Key::Space, pressed: true, repeat: true, ..
        })));
    }
    keys(ui, w, rect, resp.id);
    let Some(map) = w.map.as_mut() else { return };
    // A flight under way (`Map::go_to`); a drag or the wheel takes over from it.
    if resp.dragged() || (resp.hovered() && ui.input(|i| i.smooth_scroll_delta.y != 0.0 || i.zoom_delta() != 1.0)) {
        map.fly = None;
    }
    if let Some(f) = map.fly.as_mut() {
        let start = *f.start.get_or_insert(now);
        let t = ((now - start) / f.secs).clamp(0.0, 1.0);
        map.view = flight(*f, t, rect);
        if t >= 1.0 {
            map.fly = None;
        }
        (map.dirty, map.requeue) = (true, true);
        ui.ctx().request_repaint();
    }
    // Moving and zooming.
    let before = map.view;
    if resp.dragged_by(egui::PointerButton::Secondary) || resp.dragged_by(egui::PointerButton::Middle) || (resp.dragged_by(egui::PointerButton::Primary) && !painting) {
        let d = resp.drag_delta();
        map.view.x -= d.x as f64 / map.view.scale;
        map.view.z -= d.y as f64 / map.view.scale;
    }
    if let Some(p) = resp.hover_pos() {
        let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
        let f = (scroll as f64 * 0.003).exp() * pinch as f64;
        if f != 1.0 {
            let (bx, bz) = to_block(map.view, rect, p);
            map.view.scale = (map.view.scale * f).clamp(ZOOM.0, ZOOM.1);
            // The block under the pointer stays under it.
            map.view.x = bx - (p.x - rect.center().x) as f64 / map.view.scale;
            map.view.z = bz - (p.y - rect.center().y) as f64 / map.view.scale;
        }
    }
    if map.view != before {
        (map.dirty, map.requeue) = (true, true);
    }
    let view = map.view;
    let chunk_at = move |p: Pos2| {
        let (bx, bz) = to_block(view, rect, p);
        ((bx.floor() as i32) >> 4, (bz.floor() as i32) >> 4)
    };
    // Enter or Space on the map that has the keyboard is a click too (egui): at the cross in the middle, unless the
    // pointer is over the map, where the aim follows it (`put_view::aim`). One action for each: not one from the key and
    // another from the click.
    let keyed = resp.clicked() && !ui.input(|i| i.pointer.any_click());
    // Trimming acts on files. Keyboard actions there always use the same
    // centre as the preview, regardless of a pointer left over the map.
    let keyboard = trimming && (keyed || crate::ui::keyboard_focus(&resp) && !resp.dragged() && !resp.is_pointer_button_down_on());
    let pointer = if keyed && trimming { Some(rect.center()) } else {
        resp.interact_pointer_pos().or(resp.hover_pos()).or(keyed.then(|| rect.center()))
    };
    // The second click of a double click does not take back what the first did (a card opened and closed, both places
    // of a road put on one spot).
    let clicked = resp.clicked() && !resp.double_clicked();
    // F1: the map alone, nothing over it and no card to open (on the map's tab: the trim's needs its plates).
    let bare = w.bare && w.tab == Tab::Map;
    if painting {
        let at = if keyboard { Some(rect.center()) } else if resp.drag_started_by(egui::PointerButton::Primary) {
            ui.input(|i| i.pointer.press_origin()).or(pointer)
        } else { pointer };
        let present = &map.present;
        trim::hand(&mut w.trim, &resp, at.map(chunk_at), present);
    } else if clicked
        && !bare
        && let Some(p) = pointer
        && put_view::clicked(ui.ctx(), w, rect, p)
    {
        // With «Где строить портал» open: a place for the portal, or for its pair on the other side.
    } else if clicked
        && !bare
        && let Some(p) = pointer
        && super::things_view::clicked(ui.ctx(), w, p)
    {
        // A badge of a thing, a trader or a mob: it opens, or the map comes near those it stands for.
    } else if clicked
        && !bare
        && let Some(to) = pointer.and_then(|p| layers::group_at(ui.ctx(), p))
        && let Some(map) = w.map.as_mut()
    {
        // A badge of several structures: the map comes near enough for each to have its own.
        map.go_to(to, FLY);
    } else if clicked
        && !bare
        && let Some(at) = pointer.map(chunk_at)
        && let Some(map) = w.map.as_mut()
    {
        // A click opens the chunk's card by it; the same chunk again closes it. In fair play's fog there is no card:
        // it would tell of land players could not see.
        let fogged = w.fair.on && !trimming && map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN).fogged(at);
        map.picked = if map.picked == Some(at) || fogged { None } else { Some(at) };
        if fogged && let Some(p) = pointer {
            // A drop of ink on the paper: nothing to open there (the line under the map says why).
            let (x, z) = to_block(view, rect, p);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("world-ink"), (x, z, now)));
        }
    }
    picture(ui, w, rect, back, now);
    // What is over the picture: finds, structures and spawners; the chunk whose card is open and the trim's marks by
    // hand; the players and marks; the portals' pairs.
    let hover = if keyboard { Some(rect.center()) } else { resp.hover_pos() };
    super::spawn_view::draw(&painter, w, rect);
    let mut hovered = layers::draw_things(&painter, w, rect, hover);
    if w.layers.traders || w.layers.pets {
        super::things::prepare(w);
    }
    super::things_view::draw(&painter, w, rect, hover, &mut hovered);
    super::blocks_view::draw(&painter, w, rect, hover, &mut hovered);
    // The frame snaps onto the chunk clicked: it comes from a little bigger (0.15 s).
    let picked = w.map.as_ref().and_then(|m| m.picked).filter(|_| !bare);
    let since = crate::ui::since(ui.ctx(), egui::Id::unique("world-picked"), picked);
    if let Some(at) = picked {
        // White inside a dark line: seen on snow and on stone alike.
        let r = chunks_rect(view, rect, at, at);
        let k = eased(now - since, 0.15, ui.ctx());
        let r = r.expand(r.width().max(16.0) * 0.25 * (1.0 - k));
        painter.rect_stroke(r, 1.0, egui::Stroke::new(4.0, Color32::from_black_alpha(190)), egui::StrokeKind::Outside);
        painter.rect_stroke(r, 1.0, egui::Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Outside);
    }
    // The chunk under the pointer, thinly: what a click opens (where a chunk is big enough to see).
    let fog = |at: Pos| w.fair.on && !trimming && w.map.as_ref().is_some_and(|m| m.fair.near.as_ref().unwrap_or(&fair::UNKNOWN).fogged(at));
    let under = hover.map(chunk_at).filter(|at| !painting && !bare && !resp.dragged() && view.scale * 16.0 >= 8.0 && w.map.as_ref().and_then(|m| m.picked) != Some(*at) && !fog(*at));
    if let Some(at) = under {
        let r = chunks_rect(view, rect, at, at);
        painter.rect_stroke(r, 1.0, egui::Stroke::new(3.0, Color32::from_black_alpha(90)), egui::StrokeKind::Outside);
        painter.rect_stroke(r, 1.0, egui::Stroke::new(1.5, Color32::from_white_alpha(200)), egui::StrokeKind::Outside);
    }
    let in_fog = hover.map(chunk_at).is_some_and(fog);
    if framing && let Some(h) = hover {
        let r = chunks_rect(view, rect, chunk_at(h), chunk_at(h));
        painter.rect_stroke(r, 1.0, egui::Stroke::new(3.0, Color32::BLACK), egui::StrokeKind::Outside);
        painter.rect_stroke(r, 1.0, egui::Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside);
    }
    trim::draw_hand(w, &painter, rect, view, hover.map(chunk_at));
    layers::draw_marks(&painter, w, rect, hover, &mut hovered);
    put_view::aim(w, rect, hover.filter(|_| !resp.dragged()), crate::ui::keyboard_focus(&resp));
    portal_view::draw(&painter, w, rect, hover, &mut hovered);
    layers::popped(ui.ctx());
    ink(&painter, ui.ctx(), ui.visuals().dark_mode, view, rect, now);
    if w.layers.borders {
        borders(&painter, view, rect);
    }
    // Reached by Tab, the map says its keys where it says how the mouse moves it.
    let line = if painting && let Some(h) = hover {
        let target = trim::frame_target(&w.trim, chunk_at(h));
        let mut parts = status(w, rect, h, trimming);
        parts[0].1.clone_from(&target);
        resp.ctx.accesskit_node_builder(resp.id, |n| {
            n.set_value(target);
            if framing { n.set_description(t!("world_trim-brush-frame.tip")); }
        });
        Some(parts)
    } else { hover.map(|h| status(w, rect, h, trimming)).or_else(|| crate::ui::keyboard_focus(&resp).then(|| vec![(None, t!("world_map-map.tip"))])) };
    if bare {
        bare_back(ui, w, rect.shrink(EDGE));
    } else {
        controls(ui, w, rect, line);
    }
    // Not while the map is dragged: things pass under the pointer then. With F3 the debug lines come with it.
    if let Some(h) = hover.filter(|_| !resp.dragged() && !bare) {
        let lines = if w.layers.f3 { f3_lines(w, rect, h, trimming) } else { Vec::new() };
        if hovered.is_some() || !lines.is_empty() {
            tip(ui, rect.shrink(EDGE), h, hovered, &lines);
        } else if in_fog && crate::ui::playful() {
            // Over the fog's paper, where nothing is said by the pointer: a cartographer's quill. It tells nothing new
            // (the line under the map says it is fog), so only with the playful touches.
            quill(&painter, h + vec2(12.0, 26.0), ui.visuals().dark_mode);
        }
    }
    view3d::chest_over(ui, w, rect);
    super::trader_view::over_view(ui, w, rect);
    view3d::gate_over(ui, w, rect, now);
    let put = put_view::putting(w).is_some() && w.tab == Tab::Map;
    let cursor = if painting { egui::CursorIcon::Crosshair } else if resp.dragged() { egui::CursorIcon::Grabbing } else if put { egui::CursorIcon::Crosshair } else { egui::CursorIcon::Grab };
    if resp.hovered() {
        ui.ctx().set_cursor_icon(cursor);
    }
}

/// What to read (`read_next`), and the picture of the visible part: put together again when something changed, at most
/// ten times a second; the chunks' grid up close.
fn picture(ui: &egui::Ui, w: &mut Win, rect: Rect, back: Color32, now: f64) {
    let trimming = w.tab == Tab::Trim;
    let painter = ui.painter_at(rect);
    let Some(map) = w.map.as_mut() else { return };
    if w.fair.on {
        fog(ui.ctx(), map, w.fair.sight, now);
    }
    // The tiles are chosen by the screen's own pixels (not points); the picture is made no finer than they are (a
    // texel is as many blocks as a tile's pixel, or a screen pixel's), and at most as big as the video card takes.
    // At the usual zoom that is a half to a quarter of the screen's pixels, and close up a texel a block: a few hundred
    // texels across.
    let ppp = ui.ctx().pixels_per_point() as f64;
    let bpp = 1.0 / (map.view.scale * ppp);
    let level = draw::level_for(bpp);
    let max = ui.ctx().input(|i| i.max_texture_side).max(256) as f64;
    let blocks = (rect.width() as f64 / map.view.scale, rect.height() as f64 / map.view.scale);
    let texel = bpp.max((16 >> level) as f64).max(blocks.0 / max).max(blocks.1 / max);
    let px = [(blocks.0 / texel).ceil().max(1.0) as usize, (blocks.1 / texel).ceil().max(1.0) as usize];
    let (x0, z0) = to_block(map.view, rect, rect.min);
    let (x1, z1) = to_block(map.view, rect, rect.max);
    let visible: Vec<(i32, i32)> = ((x0 / 512.0).floor() as i32..=(x1 / 512.0).floor() as i32)
        .flat_map(|rx| ((z0 / 512.0).floor() as i32..=(z1 / 512.0).floor() as i32).map(move |rz| (rx, rz)))
        .filter(|k| map.present.contains(k))
        .collect();
    if map.visible.len() != visible.len() || visible.iter().any(|k| !map.visible.contains(k)) {
        map.visible = visible.iter().copied().collect();
    }
    if map.requeue {
        map.requeue = false;
        read_next(map, &visible, level);
    }
    let ready = now - map.composed > 0.1;
    map.dirty |= !map.changed.is_empty() && (map.texture.is_none() || map.shown.is_none_or(|s| s != (x0, z0, texel, px, level)));
    if (map.dirty || !map.changed.is_empty()) && ready {
        for k in &visible {
            if let Some(t) = map.tiles.get_mut(k) {
                t.used = now;
            }
        }
        // The biomes' colours, for the biomes met so far.
        if let Ok(l) = w.colors.biomes.lock()
            && map.biome_colors.len() != l.list.len() + 1
        {
            map.biome_colors = std::iter::once(Color32::GRAY).chain(l.list.iter().map(|n| draw::biome_color(n))).collect();
        }
        let scene = draw::Scene {
            tiles: &map.tiles,
            areas: &map.areas,
            present: &map.present,
            outline: &map.outline,
            codes: trim::codes(&w.trim, trimming),
            paint: w.layers.paint,
            back,
            today: draw::today(),
            biomes: &map.biome_colors,
            recent: layers::recent(&w.layers),
            lit_biome: find::lit_biome(&w.find),
            // On the trim's tab always as the trim leaves it (`draw::taken`), not a switch between now and after:
            // what goes is seen in place, and the land under it too.
            after: trimming,
            // The trim's tab shows the whole world: it trims all of it.
            fog: (w.fair.on && !trimming).then(|| map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN)),
        };
        if map.dirty {
            let img = draw::compose(&scene, x0, z0, texel, level, px[0], px[1]);
            match &mut map.texture {
                Some(t) => t.set(img, egui::TextureOptions::NEAREST),
                None => map.texture = Some(ui.ctx().load_texture("world-map", img, egui::TextureOptions::NEAREST)),
            }
            map.shown = Some((x0, z0, texel, px, level));
            map.changed.clear();
        } else if let Some(t) = &mut map.texture {
            // Only some regions got new tiles: their part of the picture is made again and sent alone, not the
            // whole picture (a big screen's is megabytes, and while a zoomed-out world is read they come many a second).
            for (rx, rz) in map.changed.drain() {
                let span = |r: i32, from: f64, n: usize| {
                    let a = ((r as f64 * 512.0 - from) / texel).floor().max(0.0) as usize;
                    let b = (((r + 1) as f64 * 512.0 - from) / texel).ceil().clamp(0.0, n as f64) as usize;
                    (a, b)
                };
                let ((xa, xb), (za, zb)) = (span(rx, x0, px[0]), span(rz, z0, px[1]));
                if xa < xb && za < zb {
                    let img = draw::compose(&scene, x0 + xa as f64 * texel, z0 + za as f64 * texel, texel, level, xb - xa, zb - za);
                    t.set_partial([xa, za], img, egui::TextureOptions::NEAREST);
                }
            }
        }
        (map.dirty, map.composed) = (false, now);
    } else if map.dirty || !map.changed.is_empty() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    // The last picture, moved and stretched to where the map is now until the new one is ready.
    if let (Some(t), Some((sx, sz, sbpp, [sw, sh], _))) = (&map.texture, map.shown) {
        let a = to_screen(map.view, rect, sx, sz);
        let b = to_screen(map.view, rect, sx + sw as f64 * sbpp, sz + sh as f64 * sbpp);
        painter.image(t.id(), Rect::from_min_max(a, b), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), Color32::WHITE);
    }
    if map.view.scale >= 1.5 {
        grid(&painter, map.view, rect);
    }
}

/// What the readers read next: the visible regions without a tile at the zoom's size, nearest the middle first; then
/// the rest of the dimension for the trim, once it is known what was kept from the last time (the screen does not
/// wait).
/// What the 3D view's far land wants read (`world/far.rs`): each ring's regions at its level, the nearest ring's first;
/// then, as `read_next`, the rest of the world for the trim.
pub(super) fn read_far(map: &mut super::Map, rings: &[(Vec<(i32, i32)>, usize)], (slice, depth): (Option<i32>, Option<i32>)) {
    let mut jobs: Vec<Job> = Vec::new();
    for (regions, level) in rings {
        for &key in regions {
            let has = map.tiles.get(&key).is_some_and(|t| (t.slice, t.depth) == (slice, depth) && t.levels[*level].is_some());
            if map.present.contains(&key) && !has && !jobs.iter().any(|j| j.key == key) {
                jobs.push(Job { key, slice, depth, level: *level, area: !map.areas.contains_key(&key), seen: true });
            }
        }
    }
    let rest: Vec<(i32, i32)> = map.present.iter().copied().filter(|k| map.ready && !map.areas.contains_key(k) && !jobs.iter().any(|j| j.key == *k)).collect();
    jobs.extend(rest.into_iter().map(|key| Job { key, slice: map.slice, depth: map.depth, level: 0, area: true, seen: false }));
    map.readers.want(jobs);
}

/// Fair play: the fog and "came near" follow the regions read (in the background).
fn fog(ctx: &egui::Context, map: &mut super::Map, sight: u32, now: f64) {
    let wake = ctx.clone();
    if map.fair.keep_up(&map.areas, sight, now, move || wake.request_repaint()) {
        map.dirty = true;
    }
    if let Some(wait) = map.fair.due(&map.areas, sight, now) {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
    }
}

/// The world is read on while a tab without the map tells of its land («Достижения»): the nearest first.
pub(super) fn read_on(ctx: &egui::Context, w: &mut Win, now: f64) {
    let Some(map) = w.map.as_mut() else { return };
    if w.fair.on {
        fog(ctx, map, w.fair.sight, now);
    }
    if map.requeue {
        map.requeue = false;
        read_next(map, &[], 0);
    }
}

fn read_next(map: &mut super::Map, visible: &[(i32, i32)], level: usize) {
    let middle = |k: &(i32, i32)| {
        let (dx, dz) = (k.0 as f64 * 512.0 + 256.0 - map.view.x, k.1 as f64 * 512.0 + 256.0 - map.view.z);
        (dx * dx + dz * dz) as i64
    };
    let mut seen: Vec<(i32, i32)> = visible.iter().copied().filter(|k| map.tiles.get(k).is_none_or(|t| (t.slice, t.depth) != (map.slice, map.depth) || t.levels[level].is_none())).collect();
    // Written by the game since: a few at a time, the nearest first.
    let mut stale: Vec<(i32, i32)> = map.stale.iter().copied().collect();
    stale.sort_by_key(middle);
    seen.extend(stale.into_iter().take(2).filter(|k| !seen.contains(k)).collect::<Vec<_>>());
    seen.sort_by_key(middle);
    let mut jobs: Vec<Job> = seen.iter().map(|&key| Job { key, slice: map.slice, depth: map.depth, level, area: map.stale.contains(&key) || !map.areas.contains_key(&key), seen: true }).collect();
    let mut rest: Vec<(i32, i32)> = map.present.iter().copied().filter(|k| map.ready && !map.areas.contains_key(k) && !seen.contains(k)).collect();
    rest.sort_by_key(middle);
    jobs.extend(rest.into_iter().map(|key| Job { key, slice: map.slice, depth: map.depth, level: 0, area: true, seen: false }));
    map.readers.want(jobs);
}

/// The grid of chunks over the map, when they are big enough to be told apart.
fn grid(painter: &egui::Painter, view: View, rect: Rect) {
    let line = egui::Stroke::new(1.0, Color32::from_black_alpha(40));
    let ((x0, z0), (x1, z1)) = (to_block(view, rect, rect.min), to_block(view, rect, rect.max));
    let mut x = (x0 / 16.0).floor() * 16.0;
    while x <= x1 {
        painter.vline(to_screen(view, rect, x, 0.0).x, rect.y_range(), line);
        x += 16.0;
    }
    let mut z = (z0 / 16.0).floor() * 16.0;
    while z <= z1 {
        painter.hline(rect.x_range(), to_screen(view, rect, 0.0, z).y, line);
        z += 16.0;
    }
}

/// The keys of the map, as map mods have them: the arrows move it by a quarter of what is seen, + and − zoom, Home
/// goes to the player, M opens the 3D view; Esc closes the chunk's card, then what is lit by finding, then the layers' panel, then the lists
/// (and then the window, as everywhere); Ctrl+F goes to finding; Ctrl+Z takes the trim's last step back, Ctrl+Y and
/// Ctrl+Shift+Z do it again. Not while a field is being typed in (Ctrl+Z is the field's own there), nor while the trim
/// asks. While Tab has brought the focus to a button, the arrows move it from button to button; on the map itself
/// (`map`) they move the map.
fn keys(ui: &egui::Ui, w: &mut Win, rect: Rect, map: egui::Id) {
    let ctx = ui.ctx().clone();
    // A question over the window has the keys: its Esc is its own, and nothing behind it moves.
    if w.trim.discard || w.trim.asking.is_some() || w.hints.asking.is_some() {
        return;
    }
    if w.solid.chest_open() {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            view3d::close_chest(&ctx, w);
        }
        return; // the keys are its
    }
    if super::trader_view::is_open(w) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
            super::trader_view::close(w);
        }
        return;
    }
    let on_map = ctx.memory(|m| m.has_focus(map));
    if on_map {
        let arrows = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
        ctx.memory_mut(|m| m.set_focus_lock_filter(map, arrows));
    }
    if w.tab == Tab::Map && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::F)) {
        find::focus(&ctx);
    }
    let escape = ctx.input(|i| i.key_pressed(Key::Escape));
    // Esc over the search field closes what is open there, or leaves the field: not the window as well. So does Esc in
    // any field typed in (the planner's coordinates): egui has let it go already, that Esc was the field's.
    if escape && (find::shut(&ctx, &mut w.find) || find::leave(&ctx) || typed_last(&ctx)) {
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
        return;
    }
    // An open list (the map's colours) closes itself at Esc: not the card under it as well.
    if escape && egui::Popup::is_any_open(&ctx) {
        return;
    }
    if escape && w.trim.anchor.is_some() && w.trim.cancel_frame() {
        ctx.memory_mut(|m| m.request_focus(map));
        ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
        return;
    }
    if ctx.egui_wants_keyboard_input() && !on_map {
        return;
    }
    // Ctrl+Shift+Z before Ctrl+Z: egui matches Ctrl+Z with Shift held as well.
    let (back, again) = ctx.input_mut(|i| {
        let again = i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, Key::Z) || i.consume_key(egui::Modifiers::COMMAND, Key::Y);
        (!again && i.consume_key(egui::Modifiers::COMMAND, Key::Z), again)
    });
    if back || again {
        trim::undo(w, rect, back, ctx.input(|i| i.time));
        ctx.request_repaint(); // the trim's tab, if the map's was shown
    }
    if escape {
        // One at a time: what F1 hid comes back first, then the card, the finding, the layers, the lists.
        let bare = w.tab == Tab::Map && std::mem::take(&mut w.bare);
        let put = !bare && w.tab == Tab::Map && put_view::stop_putting(w);
        let plan = !bare && !put && w.tab == Tab::Map && portal_view::close(w);
        let card = !bare && !put && !plan && w.map.as_mut().and_then(|m| m.picked.take()).is_some();
        // The finding and the layers' panel are the map tab's: on the trim's they are not seen, and Esc there leaves them.
        let map_tab = w.tab == Tab::Map;
        let lists = map_tab && w.lists;
        let closed = bare || put || plan || card || (map_tab && find::escape(&mut w.find)) || (map_tab && std::mem::take(&mut w.panel)) || (lists && {
            show_lists(w, false);
            true
        });
        if closed {
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)); // not the window as well
        }
    }
    // As in the game: F1 all over the map hidden, and back; F3 the debug lines by the pointer; F3+G (G while F3 is held)
    // the chunks' borders, and then F3 alone is not counted; F2 the map as a picture.
    if w.tab == Tab::Map && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F1)) {
        (w.bare, w.panel) = (!w.bare, false);
    }
    let combo = egui::Id::unique("world-f3-combo");
    let (f3_held, f3_let_go, g, f2) = ctx.input(|i| (i.key_down(Key::F3), i.key_released(Key::F3), i.key_pressed(Key::G), i.key_pressed(Key::F2)));
    if f3_held && g {
        w.layers.borders = !w.layers.borders;
        ctx.data_mut(|d| d.insert_temp(combo, true));
    }
    if f3_let_go {
        if !ctx.data_mut(|d| d.remove_temp::<bool>(combo)).unwrap_or(false) {
            w.layers.f3 = !w.layers.f3;
        }
        ctx.request_repaint();
    }
    if f2 && w.tab == Tab::Map {
        layers::ask_picture(w);
    }
    // M: the 3D view, as its button (there M comes back: `view3d::moves::keys`); not again while it is being made.
    if w.tab == Tab::Map && w.solid.open.is_none() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::M)) {
        let at = w.map.as_ref().and_then(|m| m.picked);
        view3d::open(w, at);
    }
    let (plain, step) = ctx.input(|i| {
        let plain = !i.modifiers.command && !i.modifiers.alt;
        let x = i.key_pressed(Key::ArrowRight) as i8 - i.key_pressed(Key::ArrowLeft) as i8;
        let z = i.key_pressed(Key::ArrowDown) as i8 - i.key_pressed(Key::ArrowUp) as i8;
        let zoom = (i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals)) as i8 - i.key_pressed(Key::Minus) as i8;
        (plain, (x, z, zoom, i.key_pressed(Key::Home)))
    });
    if !plain {
        return;
    }
    let (x, z, zoom, home) = step;
    if home {
        to_player(w);
    }
    let exact = trim::framing(w) && on_map;
    if let Some(map) = w.map.as_mut() {
        if exact && (x != 0 || z != 0) {
            // One chunk even at low zoom. Do not interpolate through a
            // different chunk if Enter immediately follows the arrow.
            let v = map.target();
            map.go_to(View { x: v.x + x as f64 * 16.0, z: v.z + z as f64 * 16.0, ..v }, 0.0);
        } else {
            nudge(map, rect, x, z, zoom);
        }
    }
}

/// A step of the arrows and of «+» and «–», from the keys or the buttons: a quarter of the map that way (`x` east,
/// `z` south), twice as near (`zoom` 1) or as far (-1).
fn nudge(map: &mut Map, rect: Rect, x: i8, z: i8, zoom: i8) {
    if x != 0 || z != 0 || zoom != 0 {
        // From where it is going: steps one after another add up.
        let v = map.target();
        let to = View {
            x: v.x + x as f64 * rect.width() as f64 / 4.0 / v.scale,
            z: v.z + z as f64 * rect.height() as f64 / 4.0 / v.scale,
            scale: (v.scale * 2f64.powi(zoom as i32)).clamp(ZOOM.0, ZOOM.1),
        };
        map.go_to(to, 0.18);
    }
}

/// The map goes to the player last in this dimension, close enough to see the chunks. False: nobody was here.
pub(super) fn to_player(w: &mut Win) -> bool {
    let Some(map) = w.map.as_mut() else { return false };
    let Some(p) = w.layer.marks.iter().filter(|m| m.kind == Kind::Player && m.dim == map.dim.id).max_by_key(|m| m.when) else { return false };
    map.go_to(View { x: p.x as f64 + 0.5, z: p.z as f64 + 0.5, scale: map.target().scale.max(1.0) }, FLY);
    true
}

/// The map shows all the land of the dimension.
fn whole(w: &mut Win, rect: Rect) {
    let Some(map) = w.map.as_mut() else { return };
    let (Some(x0), Some(x1)) = (map.present.iter().map(|k| k.0).min(), map.present.iter().map(|k| k.0).max()) else { return };
    let (Some(z0), Some(z1)) = (map.present.iter().map(|k| k.1).min(), map.present.iter().map(|k| k.1).max()) else { return };
    map.go_to(fit(rect, (x0 as f64 * 512.0, z0 as f64 * 512.0), ((x1 - x0 + 1) as f64 * 512.0, (z1 - z0 + 1) as f64 * 512.0)), FLY);
}

/// The view that shows `wide` × `high` blocks from (`x0`, `z0`) whole in the map's `rect`, with a little room.
pub(super) fn fit(rect: Rect, (x0, z0): (f64, f64), (wide, high): (f64, f64)) -> View {
    let scale = ((rect.width() as f64 / wide).min(rect.height() as f64 / high) * 0.92).clamp(ZOOM.0, ZOOM.1);
    View { x: x0 + wide / 2.0, z: z0 + high / 2.0, scale }
}

/// One part of the line under the map: its words, with the sign or colour the map gives it.
type Part = (Option<Sign>, String);

/// The line about what is under the pointer: the place as the game's F3 screen says it, the biome and the time players
/// spent there in their colours on the map, what the colours shown tell, and on the trim's tab what the trim does
/// with it. The thing pointed at is named by the pointer (`tip`), not here again.
fn status(w: &Win, rect: Rect, h: Pos2, trimming: bool) -> Vec<Part> {
    let Some(map) = w.map.as_ref() else { return Vec::new() };
    let (bx, bz) = to_block(map.view, rect, h);
    let (x, z) = (bx.floor() as i32, bz.floor() as i32);
    let at: Pos = (x >> 4, z >> 4);
    let (key, i) = cut::split(at);
    let mut parts: Vec<Part> = vec![(None, t!("world_map-here", x = x, z = z))];
    // In fair play's fog nothing is said of the land: players could not see it.
    if w.fair.on && !trimming && map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN).fogged(at) {
        parts.push((None, t!("world_map-fog")));
        return parts;
    }
    if let Some(a) = map.areas.get(&key).filter(|a| a.state[i] & cut::HERE != 0) {
        if a.biome[i] > 0 {
            let id = w.colors.biomes.lock().ok().and_then(|l| l.list.get(a.biome[i] as usize - 1).cloned()).unwrap_or_default();
            let color = map.biome_colors.get(a.biome[i] as usize).copied().unwrap_or_else(|| draw::biome_color(&id));
            parts.push((Some(Sign::Paint(color)), biome_name(&w.words, &id)));
        }
        let ticks = a.inhabited[i];
        parts.push((Some(Sign::Paint(draw::heat(ticks))), if ticks == 0 { t!("world-here-nobody") } else { t!("world-here-time", time = minutes_text(ticks as u64)) }));
        if a.state[i] & cut::READ == 0 {
            parts.push((None, t!("world-here-unreadable")));
        }
        // What the colours shown tell of this chunk.
        match w.layers.paint {
            // Only where players stayed: the game saves land a mod makes ahead and what was in sight too.
            Paint::Age if a.saved[i] > 0 && ticks > 0 => {
                let color = draw::age_color(draw::today().saturating_sub(a.saved[i]) as u32);
                parts.push((Some(Sign::Paint(color)), t!("world-here-saved", when = days_ago(a.saved[i]))));
            }
            Paint::Size => parts.push((Some(Sign::Paint(draw::size_color(draw::sectors_of(a, i)))), super::size_words(a, i))),
            Paint::Edges if a.state[i] & cut::FULL == 0 => parts.push((Some(Sign::Paint(draw::UNFINISHED)), t!("world-here-edge"))),
            _ => {}
        }
    }
    if let Some(line) = trim::here(&w.trim, trimming, at) {
        parts.push((None, line));
    }
    parts
}

/// The lines F3 shows in the game, for the block under the pointer: where it is, its chunk and region file, its biome.
/// Only the place in fair play's fog.
fn f3_lines(w: &Win, rect: Rect, h: Pos2, trimming: bool) -> Vec<String> {
    let Some(map) = w.map.as_ref() else { return Vec::new() };
    let (bx, bz) = to_block(map.view, rect, h);
    let (x, z) = (bx.floor() as i32, bz.floor() as i32);
    let at: Pos = (x >> 4, z >> 4);
    let mut lines = vec![t!("world_map-f3-place", x = x, z = z), t!("world_map-f3-chunk", x = at.0, z = at.1, rx = at.0 >> 5, rz = at.1 >> 5)];
    if w.fair.on && !trimming && map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN).fogged(at) {
        return lines;
    }
    let (key, i) = cut::split(at);
    if let Some(a) = map.areas.get(&key).filter(|a| a.state[i] & cut::HERE != 0 && a.biome[i] > 0) {
        let id = w.colors.biomes.lock().ok().and_then(|l| l.list.get(a.biome[i] as usize - 1).cloned()).unwrap_or_default();
        lines.push(t!("world_map-f3-biome", id = id));
    }
    lines
}

/// How far an animation of `secs` has come since `elapsed` seconds ago, eased (fast, then slower): 0..1; 1 at once
/// when animations are off. Asks for the next frame until it is done.
fn eased(elapsed: f64, secs: f32, ctx: &egui::Context) -> f32 {
    let secs = super::play(secs) as f64;
    let t = if secs > 0.0 { (elapsed / secs).clamp(0.0, 1.0) as f32 } else { 1.0 };
    if t < 1.0 {
        ctx.request_repaint();
    }
    1.0 - (1.0 - t) * (1.0 - t)
}

/// A drop of ink where the paper of fair play's fog was clicked: a ring that spreads and fades (0.4 s). None when
/// animations are off: the line under the map says it anyway.
fn ink(painter: &egui::Painter, ctx: &egui::Context, dark: bool, view: View, rect: Rect, now: f64) {
    let Some((x, z, at)) = ctx.data(|d| d.get_temp::<(f64, f64, f64)>(egui::Id::unique("world-ink"))) else { return };
    if super::play(0.4) <= 0.0 || now - at > 0.4 {
        return;
    }
    let k = eased(now - at, 0.4, ctx);
    let p = to_screen(view, rect, x, z);
    let ink = if dark { Color32::from_rgb(40, 30, 20) } else { Color32::from_rgb(92, 70, 44) };
    painter.circle_stroke(p, 3.0 + 22.0 * k, egui::Stroke::new(0.5 + 3.0 * (1.0 - k), ink.gamma_multiply(1.0 - k)));
    painter.circle_filled(p, 3.5 * (1.0 - k), ink.gamma_multiply(1.0 - k));
}

/// A cartographer's quill with its nib at `nib`, leaning right, 22 points long: in the ink of the drop (`ink`), its vane
/// pale as the paper, a few barbs on it.
fn quill(painter: &egui::Painter, nib: Pos2, dark: bool) {
    let ink = if dark { Color32::from_rgb(40, 30, 20) } else { Color32::from_rgb(92, 70, 44) };
    let vane = Color32::from_rgb(244, 236, 214);
    let (along, len) = (vec2(0.55, -0.83), 22.0);
    let across = vec2(-along.y, along.x); // to the right of the shaft, going up it
    let at = |t: f32, side: f32| nib + along * (len * t) + across * side;
    // The vane: a lens along the upper part of the shaft, wider on its left.
    let width = |t: f32| (std::f32::consts::PI * (t - 0.3) / 0.7).sin();
    let mut edge: Vec<Pos2> = (0..=8).map(|k| 0.3 + 0.7 * k as f32 / 8.0).map(|t| at(t, -4.5 * width(t))).collect();
    edge.extend((0..=8).rev().map(|k| 0.3 + 0.7 * k as f32 / 8.0).map(|t| at(t, 2.5 * width(t))));
    painter.add(egui::Shape::convex_polygon(edge, vane, egui::Stroke::new(1.0, ink)));
    for t in [0.48, 0.64, 0.8] {
        painter.line_segment([at(t, 0.0), at(t + 0.07, -3.6 * width(t + 0.07))], egui::Stroke::new(0.8, ink));
    }
    // The shaft, and the nib dark at its foot.
    painter.line_segment([at(0.0, 0.0), at(1.04, 0.0)], egui::Stroke::new(1.3, ink));
    painter.add(egui::Shape::convex_polygon(vec![at(0.0, 0.0), at(0.16, -1.4), at(0.16, 1.4)], ink, egui::Stroke::NONE));
}

/// Chunks' borders at any zoom, as F3+G draws them in the game: yellow lines between chunks while they are big enough
/// to tell apart, the regions' frames (32 × 32 chunks, a file each) stronger.
fn borders(painter: &egui::Painter, view: View, rect: Rect) {
    let ((x0, z0), (x1, z1)) = (to_block(view, rect, rect.min), to_block(view, rect, rect.max));
    let lines = |step: f64, stroke: egui::Stroke| {
        let mut x = (x0 / step).floor() * step;
        while x <= x1 {
            painter.vline(to_screen(view, rect, x, 0.0).x, rect.y_range(), stroke);
            x += step;
        }
        let mut z = (z0 / step).floor() * step;
        while z <= z1 {
            painter.hline(rect.x_range(), to_screen(view, rect, 0.0, z).y, stroke);
            z += step;
        }
    };
    if view.scale * 16.0 >= 4.0 {
        lines(16.0, egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 220, 60, 110)));
    }
    if view.scale * 512.0 >= 6.0 {
        lines(512.0, egui::Stroke::new(2.0, Color32::from_rgba_unmultiplied(255, 170, 40, 200)));
    }
}

/// Where a flight (`Map::go_to`) is at `t` (0..1): eased at both ends; a far one zooms out on the way, so that at
/// its middle both ends are in sight (as Mapbox's `flyTo` does).
fn flight(f: super::Fly, t: f64, rect: Rect) -> View {
    let e = t * t * (3.0 - 2.0 * t);
    let (a, b) = (f.from.scale, f.to.scale);
    let far = ((f.to.x - f.from.x).powi(2) + (f.to.z - f.from.z).powi(2)).sqrt();
    let low = a.min(b);
    let both = (rect.width() as f64 * 0.8 / far.max(1.0)).min(low);
    let along = (a.ln() + (b.ln() - a.ln()) * e).exp();
    let out = (both / low).powf(4.0 * e * (1.0 - e));
    View { x: f.from.x + (f.to.x - f.from.x) * e, z: f.from.z + (f.to.z - f.from.z) * e, scale: (along * out).clamp(ZOOM.0, ZOOM.1) }
}

/// The name of what the pointer is over (a structure, a find, a mark, a portal) with its sign, and F3's lines, by the
/// pointer: below and right of it, or the other way at the map's edges (`area`). It takes no clicks: the map under it
/// does.
fn tip(ui: &egui::Ui, area: Rect, at: Pos2, thing: Option<(Sign, String)>, lines: &[String]) {
    let id = egui::Id::unique("world-map-tip");
    let size = ui.ctx().data(|d| d.get_temp::<Vec2>(id)).unwrap_or(vec2(160.0, 32.0));
    let mut p = at + vec2(16.0, 20.0);
    if p.x + size.x > area.right() {
        p.x = at.x - 12.0 - size.x;
    }
    if p.y + size.y > area.bottom() {
        p.y = at.y - 12.0 - size.y;
    }
    let shown = egui::Area::new(id.with("area")).order(egui::Order::Tooltip).fixed_pos(p).interactable(false).fade_in(false).show(ui.ctx(), |ui| {
        plate_frame(ui.visuals()).inner_margin(egui::Margin::symmetric(8, 4)).show(ui, |ui| {
            ui.set_max_width(320.0);
            if let Some((s, text)) = &thing {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = SIGN_GAP;
                    sign(ui, *s);
                    ui.add(egui::Label::new(text.as_str()).wrap());
                });
            }
            for l in lines {
                ui.label(RichText::new(l.as_str()).weak());
            }
        });
    });
    // Placed by its size the frame before: a new name measured, placed again.
    let new = shown.response.rect.size();
    if (new - size).length() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(id, new));
        ui.ctx().request_repaint();
    }
}

/// The size a plate had in the frame before (`plate` keeps it); nothing before it was ever drawn.
pub(super) fn plate_size(ui: &egui::Ui, key: &str) -> Vec2 {
    ui.ctx().data(|d| d.get_temp::<Vec2>(egui::Id::unique(("world-plate", key)))).unwrap_or(Vec2::ZERO)
}

/// A plate's look over the map, in the window's colours with a thin edge: on light land the fill stands out, on dark
/// land the edge (either at least 3 : 1).
fn plate_frame(v: &egui::Visuals) -> egui::Frame {
    let fill = Color32::from_rgba_unmultiplied(v.window_fill.r(), v.window_fill.g(), v.window_fill.b(), 250);
    let edge = Color32::from_gray(if v.dark_mode { 140 } else { 115 });
    egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.0, edge)).corner_radius(10.0).inner_margin(egui::Margin::same(6))
}

/// A plate over the map (`plate_frame`). The map under it takes no clicks. `place` puts it by its size, known from the
/// frame before (a plate is measured once it is drawn).
pub(super) fn plate<R>(ui: &mut egui::Ui, key: &str, place: impl FnOnce(Vec2) -> Pos2, add: impl FnOnce(&mut egui::Ui) -> R) -> (R, Rect) {
    let id = egui::Id::unique(("world-plate", key));
    let size = ui.ctx().data(|d| d.get_temp::<Vec2>(id)).unwrap_or(Vec2::splat(30.0));
    let at = place(size);
    // Only the pointer: a click or a drag on the plate is not the map's. Not a stop of Tab: there is nothing to do there.
    let _ = ui.interact(Rect::from_min_size(at, size), id.with("under"), egui::Sense::CLICK | egui::Sense::DRAG);
    let frame = plate_frame(ui.visuals());
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(at, vec2(4000.0, 4000.0))).layout(egui::Layout::top_down(egui::Align::Min)));
    let inner = frame.show(&mut child, add);
    let used = inner.response.rect;
    #[cfg(test)]
    {
        // Where each plate is this frame, for `tests::plates_keep_apart`.
        let frame = ui.ctx().cumulative_frame_nr();
        ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<Vec<(u64, String, Rect)>>(egui::Id::unique("world-plates-drawn")).push((frame, key.to_string(), used)));
    }
    if (used.size() - size).length() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(id, used.size()));
        ui.ctx().request_repaint();
    }
    (inner.inner, used)
}

/// A square button over the map with an icon or a sign, and what it does on hovering: `SQUARE` each way, the icons'
/// and the signs' alike, so that a row of them is even (only a longer sign, «3D», is wider).
pub(super) fn square(ui: &mut egui::Ui, icon: Option<Icon>, sign: &str, tip: &str) -> egui::Response {
    let b = match icon {
        Some(i) => egui::Button::new(crate::ui::icons::atom(i, 18.0)),
        None => egui::Button::new(RichText::new(sign).size(18.0).strong()), // the size the zoom buttons always had: no new letters in the font texture
    };
    // A sign's line is higher than its 18 points: with room over and under it «+» came out taller than the arrows.
    let beside = (SQUARE - 18.0) / 2.0;
    let pad = std::mem::replace(&mut ui.spacing_mut().button_padding, vec2(beside, if icon.is_some() { beside } else { 0.0 }));
    let resp = ui.add(b.min_size(Vec2::splat(SQUARE)));
    ui.spacing_mut().button_padding = pad;
    let resp = resp.tip(tip);
    crate::ui::name_for_reader(&resp, || tip.to_string()); // "Ближе (+)", not "+"
    resp
}

/// A square named for a screen reader by `name` alone, `about` said after it; both on hovering.
pub(super) fn named_square(ui: &mut egui::Ui, icon: Icon, name: &str, about: &str) -> egui::Response {
    let b = square(ui, Some(icon), "", &format!("{name}\n\n{about}"));
    crate::ui::name_for_reader(&b, || name.to_string());
    b.ctx.accesskit_node_builder(b.id, |n| n.set_description(about));
    b
}

/// The ring of a square that is on.
pub(super) fn ring(ui: &egui::Ui, b: &egui::Response) {
    ui.painter().rect_stroke(b.rect, 6.0, egui::Stroke::new(2.0, crate::ui::ACCENT), egui::StrokeKind::Inside);
}

/// The room between groups of squares in a row (on top of the usual room between two squares).
pub(super) fn gap(ui: &mut egui::Ui) {
    ui.add_space(GROUP);
}

/// An empty place in a row of squares, as big as one: the ones under and over it stay in their columns.
pub(super) fn hole(ui: &mut egui::Ui) {
    ui.allocate_exact_size(Vec2::splat(SQUARE), egui::Sense::hover());
}

/// Whether the buttons that move the map and the 3D view are shown: as the player chose; else when the player needs
/// help to get about (`Win::needs`) or a program reads the window (a screen reader, voice control: they press buttons
/// by their names, and have no other way to move).
pub(super) fn moves_shown(ui: &egui::Ui, w: &Win) -> bool {
    w.moves.unwrap_or_else(|| w.needs || crate::ui::reader(ui))
}

/// «Кнопки движения»: four arrows, ringed while the buttons that move are shown over the row (`shown`), «развёрнуто»
/// for a screen reader. Whether it was clicked (then `set_moves`).
pub(super) fn moves_square(ui: &mut egui::Ui, shown: bool) -> bool {
    let b = named_square(ui, Icon::Moves, &t!("world_map-moves"), &t!("world_map-moves.tip"));
    b.ctx.accesskit_node_builder(b.id, |n| n.set_expanded(shown));
    if shown {
        ring(ui, &b);
    }
    b.clicked()
}

/// The buttons that move shown or hidden by the player: kept, for the map and the 3D view alike.
pub(super) fn set_moves(w: &mut Win, shown: bool) {
    w.moves = Some(shown);
    crate::game::prefs::save_setting(&w.game, crate::game::prefs::WORLD_MOVES, shown.into());
}

/// «?» at the start of the line at the bottom: ringed while the hint is shown (`shown`), «нажато» for a screen reader.
/// Whether it was clicked (then `set_hints`).
pub(super) fn hints_square(ui: &mut egui::Ui, shown: bool) -> bool {
    let b = named_square(ui, Icon::Help, &t!("world_map-hints"), &t!("world_map-hints.tip"));
    b.ctx.accesskit_node_builder(b.id, |n| n.set_toggled(if shown { egui::accesskit::Toggled::True } else { egui::accesskit::Toggled::False }));
    if shown {
        ring(ui, &b);
    }
    b.clicked()
}

/// The hint at the bottom shown or hidden by the player: kept, for the map and the 3D view alike.
pub(super) fn set_hints(w: &mut Win, shown: bool) {
    w.hint_shown = shown;
    crate::game::prefs::save_setting(&w.game, crate::game::prefs::WORLD_HINTS, shown.into());
}

/// The rows of a plate of squares, lined up at their right ends when `right` (else at their left): each block of rows
/// (the same `block`) pushed by how much shorter than the longest row its longest was the frame before, so that the
/// columns inside a block stay. Each row's own width is kept (`widths`).
pub(super) struct Rows {
    id: egui::Id,
    before: Vec<(u8, f32)>,
    now: Vec<(u8, f32)>,
    right: bool,
}

impl Rows {
    pub(super) fn new(ui: &egui::Ui, key: &str, right: bool) -> Rows {
        let id = egui::Id::unique(("world-rows", key));
        Rows { id, before: ui.ctx().data(|d| d.get_temp(id)).unwrap_or_default(), now: Vec::new(), right }
    }

    pub(super) fn row<R>(&mut self, ui: &mut egui::Ui, block: u8, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let longest = |of: Option<u8>| self.before.iter().filter(|r| of.is_none_or(|b| r.0 == b)).map(|r| r.1).fold(0.0, f32::max);
        let push = if self.right { longest(None) - longest(Some(block)) } else { 0.0 };
        let (out, width) = ui
            .horizontal(|ui| {
                if push > 0.5 {
                    ui.add_space(push);
                }
                let start = ui.cursor().left();
                let out = add(ui);
                (out, ui.min_rect().right() - start)
            })
            .inner;
        self.now.push((block, width));
        out
    }

    /// The widths of the rows drawn, kept for the next frame.
    pub(super) fn widths(self, ui: &egui::Ui) -> Vec<f32> {
        if self.now.len() != self.before.len() || self.now.iter().zip(&self.before).any(|(a, b)| a.0 != b.0 || (a.1 - b.1).abs() > 0.5) {
            ui.ctx().data_mut(|d| d.insert_temp(self.id, self.now.clone()));
            ui.ctx().request_repaint();
        }
        self.now.into_iter().map(|r| r.1).collect()
    }
}

/// The controls over the map, each on its plate by an edge of the map; `line`: what is under the pointer.
fn controls(ui: &mut egui::Ui, w: &mut Win, rect: Rect, line: Option<Vec<Part>>) {
    let area = rect.shrink(EDGE);
    top_left(ui, w, area);
    // Where the finding's list ends, over the line at the bottom as it was the frame before (`find::results`).
    // Over the buttons at the right too where it reaches them (a narrow window with «Кнопки движения»).
    let (find, pad) = (plate_size(ui, "find"), plate_size(ui, "buttons"));
    let reaches = area.left() + find.x + 8.0 > area.right() - pad.x;
    let floor = area.bottom() - if reaches { pad.y.max(plate_size(ui, "status").y) } else { plate_size(ui, "status").y } - 8.0;
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("world-find-floor"), floor));
    let at = top_right(ui, w, area);
    // The plates at the bottom right as they were the frame before: the height's column ends over them.
    let low = area.bottom() - plate_size(ui, "buttons").y.max(plate_size(ui, "scale").y) - 6.0;
    let strip = height(ui, w, area, &at, low);
    let buttons = bottom_right(ui, w, rect, area);
    // Along the bottom: the scale, and one line of what is under the pointer (or how to use the map).
    let scale = w.map.as_ref().map_or(1.0, |m| m.view.scale);
    // The scale only where the line at the bottom keeps room for its words beside it (the trim's narrow map): it is the
    // least wanted of the three.
    let fits = buttons.left() - 8.0 - plate_size(ui, "scale").x - 8.0 >= area.left() + 134.0;
    let bar = if fits {
        plate(ui, "scale", |s| pos2(buttons.left() - 8.0 - s.x, area.bottom() - s.y), |ui| scale_bar(ui, scale)).1
    } else {
        Rect::from_min_max(pos2(buttons.left(), buttons.bottom()), buttons.right_bottom())
    };
    // As narrow as the buttons leave it (the trim's narrow map with «Кнопки движения»): its words are cut short there,
    // whole in its tip.
    let room = (bar.left() - 8.0 - area.left() - 14.0).max(40.0);
    let hints = w.hint_shown;
    // While the planner is open a click on the map sets its place (on the trim's tab it marks chunks).
    let hint = put_view::click_hint(w, false).filter(|_| w.tab == Tab::Map).unwrap_or_else(|| t!("world_map-hint"));
    let low = area.height() < LOW || (w.tab == Tab::Map && w.find.is_open());
    let mut flip = false;
    let ((), status) = plate(
        ui,
        "status",
        |s| pos2(area.left(), area.bottom() - s.y),
        |ui| {
            ui.set_max_width(room);
            ui.horizontal(|ui| {
                // The square keeps to the plate's bottom: with the hint on two lines the plate is a little taller than with
                // one, and in its middle the square moved each time the pointer came over the map.
                let (slot, _) = ui.allocate_exact_size(Vec2::splat(SQUARE), egui::Sense::hover());
                match line {
                    // One line: what does not fit is cut short.
                    Some(parts) => {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for (k, (s, text)) in parts.into_iter().enumerate() {
                                if k > 0 {
                                    ui.add_space(SIGN_GAP + 4.0);
                                }
                                if let Some(s) = s {
                                    sign(ui, s);
                                }
                                ui.add(egui::Label::new(text).truncate());
                            }
                        });
                    }
                    // How to use the map is read whole, on two lines with big text; what is under the pointer keeps to one.
                    // One line where it does not fit whole: a narrow trim's tab, a low map, or under the finding's list (it
                    // reaches down to this line: by its height the two went up and down in turns). The rest in its tip.
                    None if hints && ((w.tab == Tab::Trim && room < 340.0) || low) => {
                        ui.add(egui::Label::new(RichText::new(&hint).weak()).truncate()).tip(hint);
                    }
                    None if hints => {
                        ui.add(egui::Label::new(RichText::new(hint).weak()).wrap());
                    }
                    None => {}
                }
                let slot = Rect::from_min_size(pos2(slot.left(), ui.min_rect().bottom() - SQUARE), slot.size());
                flip = ui.scope_builder(egui::UiBuilder::new().max_rect(slot), |ui| hints_square(ui, hints)).inner;
            });
        },
    );
    if flip {
        set_hints(w, !hints);
    }
    // Over the line: the legend of the colours shown (in the layers' panel while it is open), and what finding lit.
    let above = status.top() - 8.0;
    if w.tab == Tab::Map && !w.panel && layers::has_legend(&w.layers) {
        plate(ui, "legend", |s| pos2(area.left(), above - s.y), |ui| layers::legend(ui, w));
    }
    find::over_map(ui, w, rect, above.min(bar.top() - 8.0), buttons, strip);
    if w.tab == Tab::Trim {
        let top = if w.dims.as_ref().is_some_and(|d| d.len() > 1) { plate_size(ui, "dims-trim").y + 6.0 } else { 0.0 };
        let reading = if w.map.as_ref().is_some_and(|m| m.areas.len() < m.present.len()) { plate_size(ui, "reading").y + 6.0 } else { 0.0 };
        // Left of the height where it stands at the right (`height`); under it where the legend is too wide for that.
        let wide = area.left() + plate_size(ui, "trim-key").x + 8.0 > strip.left() && strip.height() > 0.0;
        let from = area.top() + top + reading;
        let from = if wide { from.max(strip.bottom() + 6.0) } else { from };
        // Over the buttons too where it reaches them (the trim's map is narrow).
        let reaches = area.left() + plate_size(ui, "trim-key").x + 8.0 > buttons.left();
        let to = if reaches { above.min(bar.top() - 8.0).min(buttons.top() - 8.0) } else { above.min(bar.top() - 8.0) };
        let space = Rect::from_min_max(pos2(area.left(), from), pos2(area.right().min(strip.left() - 8.0).max(area.left() + 160.0), to));
        trim::over_map(ui, w, rect, space);
    }
    trim::flash(ui, w, rect, above);
    let foot = status.top().min(bar.top()).min(buttons.top()) - 8.0;
    card(ui, w, rect, strip.left() - 8.0, foot);
    portal_view::plan_card(ui, w, area, strip.left() - 8.0, foot);
}

/// With all over the map hidden (F1): the one button left, at the top left, bringing it back as F1 and Esc do.
pub(super) fn bare_back(ui: &mut egui::Ui, w: &mut Win, area: Rect) {
    let tip = t!("world_map-bare-back");
    plate(ui, "bare", |_| area.min, |ui| {
        if square(ui, Some(Icon::Layers), "", &tip).clicked() {
            w.bare = false;
        }
    });
}

/// Top left: the layers and finding on the map's tab, the layers' panel under them when open; the trim's own plate on
/// its tab.
pub(super) fn top_left(ui: &mut egui::Ui, w: &mut Win, area: Rect) {
    if w.tab == Tab::Map {
        // The row is as wide as leaves room for the dimensions at the right (the field gives way first): with big
        // text they ran over the field.
        let row = area.width() - plate_size(ui, "dims").x - 8.0 - 14.0;
        let ((), top) = plate(
            ui,
            "find",
            |_| area.min,
            |ui| {
                ui.horizontal(|ui| {
                    let open = w.panel;
                    if chip_icon(ui, open, Some(Icon::Layers), t!("world_map-layers")).tip(t!("world_map-layers.tip")).clicked() {
                        w.panel = !open;
                        view3d::close_panel(w);
                    }
                    if view3d::ready(w) && chip_icon(ui, view3d::panel_open(w), Some(Icon::Sun), view3d::panel_name()).tip(t!("world_map-3d-looks.tip")).clicked() {
                        view3d::toggle_panel(w);
                    }
                    // In 3D nothing is hidden: fair play is the map's.
                    let fair = w.fair.on;
                    let tip = if fair { t!("world_map-fair.on") } else { t!("world_map-fair.off") };
                    if !view3d::ready(w) && chip_icon(ui, fair, Some(Icon::Eye), t!("world_map-fair")).tip(tip).clicked() {
                        set_fair(w, !fair);
                    }
                    find::search_box(ui, w, row);
                });
                find::results(ui, w);
            },
        );
        super::things_view::card(ui, w, top, area);
        // The panels reach down to the line at the bottom left (its size the frame before), less their frame.
        let foot = plate_size(ui, if view3d::ready(w) { "3d-line" } else { "status" }).y.max(30.0);
        // The line is higher or lower as the pointer comes over the map and goes: they keep to the highest it was, or
        // their own foot went after it.
        let line = ui.text_style_height(&egui::TextStyle::Body);
        let key = egui::Id::unique(("world-foot", area.width() as i32, line as i32, w.hint_shown, view3d::ready(w)));
        let foot = ui.data_mut(|d| {
            let most = d.get_temp_mut_or_default::<f32>(key);
            *most = most.max(foot);
            *most
        });
        let room = (area.bottom() - foot - 8.0 - (top.bottom() + 8.0) - 14.0).max(120.0);
        if view3d::panel_open(w) && !w.panel {
            plate(
                ui,
                "3d-looks",
                |_| pos2(area.left(), top.bottom() + 8.0),
                |ui| {
                    ui.set_width(view3d::PANEL);
                    egui::ScrollArea::vertical().id_salt("world-3d-looks").max_height(room).roomy(ui, |ui| {
                        ui.set_width(ui.available_width());
                        view3d::show_panel(ui, w);
                    });
                },
            );
        }
        if w.panel {
            plate(
                ui,
                "layers",
                |_| pos2(area.left(), top.bottom() + 8.0),
                |ui| {
                    ui.set_width(300.0);
                    egui::ScrollArea::vertical().id_salt("world-layers").max_height(room).roomy(ui, |ui| {
                        ui.set_width(ui.available_width());
                        layers::panel(ui, w);
                    });
                },
            );
        }
    }
}

/// Fair play on or off for this world (`world/fair.rs`), remembered for it: the map's cut and what it shows change at
/// once. One click, no question: it guards against seeing by chance, not against wanting to see.
fn set_fair(w: &mut Win, on: bool) {
    w.fair.on = on;
    super::advancements::land_anew(w);
    fair::remember(&w.game, &w.dir, on);
    if let Some(map) = w.map.as_mut() {
        let start = w.starts.get(&map.dim.id).copied().flatten();
        map.slice = if on { fair::slice(&map.dim.id, start) } else { start };
        map.depth = fair::depth(&map.dim.id, on);
        (map.dirty, map.requeue) = (true, true);
    }
    if on {
        super::things_view::fair_on(w);
        w.solid.xray = false; // none in fair play, and not back by itself after it
    }
}

/// Top right: the dimensions and, on the map's tab, «Списки»; how far reading has come; the lists when open, as tall as
/// they are. Where what is at the right begins (the height's slider goes left of it).
/// What is at the top right (`top_right`): where it begins at the left (the lists when open), where the dimensions and
/// the reading line end, and the dimensions' plate when it is a row of its own under the finding.
pub(super) struct Right {
    pub(super) edge: f32,
    pub(super) bottom: f32,
    pub(super) row: Option<Rect>,
    pub(super) lists: Option<Rect>,
}

/// The height was a row the frame before (`height`): the lists leave room for it under them.
fn height_row() -> egui::Id {
    egui::Id::unique("world-height-row")
}

pub(super) fn top_right(ui: &mut egui::Ui, w: &mut Win, area: Rect) -> Right {
    let mut right = area.top();
    let (mut row, mut lists_at) = (None, None);
    let dims: Vec<String> = w.dims.as_ref().map_or_else(Vec::new, |d| d.iter().map(|d| d.id.clone()).collect());
    let lists = w.tab == Tab::Map;
    if dims.len() > 1 || lists {
        // A plate of its own on each tab: they hold other things, and a plate is placed by its size the frame before.
        // Under the finding when both do not fit in a row even with its field narrowed (big text, a narrow window).
        let find = plate_size(ui, "find");
        let under = lists && find.x + 8.0 + plate_size(ui, "dims").x > area.width();
        let top = if under { area.top() + find.y + 6.0 } else { area.top() };
        // Under the finding its list of what is found (as wide) would run over them, and the planner's card takes their
        // place: they wait while either is open (its card has the ways to the other side).
        let hidden = under && (w.find.is_open() || portal_view::planning(w));
        let ((), r) = if hidden { ((), Rect::from_min_max(pos2(area.right(), area.top()), pos2(area.right(), area.top() - 6.0))) } else { plate(
            ui,
            if lists { "dims" } else { "dims-trim" },
            |s| pos2(area.right() - s.x, top),
            |ui| {
                ui.horizontal(|ui| {
                    for (k, id) in dims.iter().enumerate().filter(|_| dims.len() > 1) {
                        if chip(ui, k == w.dim, &dim_name(id)).clicked() && k != w.dim {
                            w.go = Some((k, None));
                        }
                    }
                    if lists && chip_icon(ui, w.lists, Some(Icon::List), t!("world_map-lists")).tip(t!("world_map-lists.tip")).clicked() {
                        show_lists(w, !w.lists);
                    }
                });
            },
        ) };
        right = r.bottom() + 6.0;
        row = (under && !hidden).then_some(r);
    }
    if let Some(map) = w.map.as_ref()
        && map.areas.len() < map.present.len()
    {
        let text = t!("world-reading-n", done = map.areas.len(), all = map.present.len());
        let (_, r) = plate(ui, "reading", |s| pos2(area.right() - s.x, right), |ui| ui.label(text));
        right = r.bottom() + 6.0;
    }
    // The lists as tall as they are (no empty column), down to the buttons at the bottom at most; the height's
    // slider moves left of them.
    let mut edge = area.right();
    if lists && w.lists {
        let buttons = plate_size(ui, if view3d::ready(w) { "3d-buttons" } else { "buttons" }).y;
        // Down to the buttons, however low the map: else it ran under them. And over the height's row, where it is one.
        let height_was_row = ui.ctx().data(|d| d.get_temp::<bool>(height_row())).unwrap_or(false);
        // (Only where it goes there: with the dimensions in a row of their own it goes to the first row.)
        let reserve = if height_was_row && row.is_none() { plate_size(ui, "height-row").y + 6.0 } else { 0.0 };
        let room = area.bottom() - right - buttons - 24.0 - reserve;
        // No room at the right (a low map with «Кнопки движения»): at the left under the finding, over the line at the
        // bottom.
        let left = room < 24.0;
        // Under the dimensions too where they are a row of their own.
        let below = if row.is_some() { right } else { area.top() + plate_size(ui, "find").y + 6.0 };
        let room = if left { area.bottom() - below - plate_size(ui, "status").y - 24.0 } else { room }.max(24.0);
        // Its size before it was ever drawn: about what it takes with the lists folded, not a corner's worth.
        let id = egui::Id::unique(("world-plate", "lists"));
        if ui.ctx().data(|d| d.get_temp::<Vec2>(id)).is_none() {
            ui.ctx().data_mut(|d| d.insert_temp(id, vec2(312.0, 260.0)));
        }
        let ((), r) = plate(
            ui,
            "lists",
            |s| if left { pos2(area.left(), below) } else { pos2(area.right() - s.x, right) },
            |ui| {
                ui.set_width(300.0);
                egui::ScrollArea::vertical().id_salt("world-lists").max_height(room).roomy(ui, |ui| {
                    ui.set_width(ui.available_width());
                    side::map_side(ui, w);
                });
            },
        );
        if !left {
            (edge, lists_at) = (r.left() - 8.0, Some(r));
        }
    }
    Right { edge, bottom: right, row, lists: lists_at }
}

/// Bottom right, in a row: «Кнопки движения», to the player and the whole world, the portals' planner, the 3D view.
/// While «Кнопки движения» is on, over the row the arrows that move the map (as dragging it does, for one who cannot
/// drag), nearer and farther. Their plate.
fn bottom_right(ui: &mut egui::Ui, w: &mut Win, rect: Rect, area: Rect) -> Rect {
    let pad = moves_shown(ui, w);
    let mut moves = false;
    let ((), buttons) = plate(
        ui,
        "buttons",
        |s| area.right_bottom() - s,
        |ui| {
            if pad && area.height() < LOW {
                // A low map (big text in a small window): the arrows and the zoom in one row, not a cross of two over the
                // buttons, so the rows at the top keep their room.
                let mut nudged = (0, 0, 0);
                ui.horizontal(|ui| {
                    for (icon, x, z, tip) in [(Icon::Left, -1, 0, t!("world_map-left")), (Icon::Up, 0, -1, t!("world_map-up")), (Icon::Down, 0, 1, t!("world_map-down")), (Icon::Right, 1, 0, t!("world_map-right"))] {
                        if square(ui, Some(icon), "", &tip).clicked() {
                            nudged = (x, z, 0);
                        }
                    }
                    gap(ui);
                    if square(ui, None, "+", &t!("world_map-nearer")).clicked() {
                        nudged = (0, 0, 1);
                    }
                    if square(ui, None, "–", &t!("world_map-farther")).clicked() {
                        nudged = (0, 0, -1);
                    }
                });
                if nudged != (0, 0, 0)
                    && let Some(map) = w.map.as_mut()
                {
                    nudge(map, rect, nudged.0, nudged.1, nudged.2);
                }
            } else if pad {
                let mut nudged = (0, 0, 0);
                ui.horizontal(|ui| {
                    hole(ui);
                    if square(ui, Some(Icon::Up), "", &t!("world_map-up")).clicked() {
                        nudged = (0, -1, 0);
                    }
                    hole(ui);
                    gap(ui);
                    if square(ui, None, "+", &t!("world_map-nearer")).clicked() {
                        nudged = (0, 0, 1);
                    }
                });
                ui.horizontal(|ui| {
                    for (icon, x, z, tip) in [(Icon::Left, -1, 0, t!("world_map-left")), (Icon::Down, 0, 1, t!("world_map-down")), (Icon::Right, 1, 0, t!("world_map-right"))] {
                        if square(ui, Some(icon), "", &tip).clicked() {
                            nudged = (x, z, 0);
                        }
                    }
                    gap(ui);
                    if square(ui, None, "–", &t!("world_map-farther")).clicked() {
                        nudged = (0, 0, -1);
                    }
                });
                if nudged != (0, 0, 0)
                    && let Some(map) = w.map.as_mut()
                {
                    nudge(map, rect, nudged.0, nudged.1, nudged.2);
                }
            }
            ui.horizontal(|ui| {
                moves = moves_square(ui, pad);
                gap(ui);
                let here = w.map.as_ref().is_some_and(|m| w.layer.marks.iter().any(|p| p.kind == Kind::Player && p.dim == m.dim.id));
                let tip = if here { t!("world_map-to-player") } else { t!("world_map-to-player.none") };
                if ui.add_enabled_ui(here, |ui| square(ui, Some(Icon::Target), "", &tip)).inner.clicked() {
                    to_player(w);
                }
                if square(ui, Some(Icon::Fit), "", &t!("world_map-whole")).clicked() {
                    whole(w, rect);
                }
                if w.tab == Tab::Map {
                    gap(ui);
                    portal_view::plan_button(ui, w);
                    gap(ui);
                    // The 3D view: the square around the chunk picked, else the map's middle.
                    if square(ui, None, &t!("world_map-3d"), &t!("world_map-3d.tip")).clicked() {
                        let at = w.map.as_ref().and_then(|m| m.picked);
                        view3d::from_map(w, at);
                    }
                }
            });
        },
    );
    if moves {
        set_moves(w, !pad);
    }
    buttons
}

/// The height, as a floor of the map, compact as map mods have it: a button for the land's top, the Y, and a slim
/// slider for a cut lower down (up is higher), at the map's right edge (`Right::edge`), between what is at the top right
/// and `bottom` (the plates at the bottom). A cut asked for starts where the player in this dimension stands, as a
/// minimap's cave view does. The 3D view has it too. Where a window is too low for the column (big text, a small
/// window), the button and the Y in a row, its slider opening under the Y; in the dimensions' row when that is a row
/// of its own.
pub(super) fn height(ui: &mut egui::Ui, w: &mut Win, area: Rect, at: &Right, bottom: f32) -> Rect {
    let right = at.edge;
    // Fair play has no cut under the land: no slider, but in the Nether (no land's top there), as map mods have it. In
    // 3D nothing is hidden.
    let fair = w.fair.on && w.solid.open.is_none();
    // A low view has no room for it beside the plate of `recap::own`.
    let away = area.height() < LOW && w.recap.as_ref().is_some_and(|r| r.seeks());
    // In 3D the buttons may reach up to the lists: the row is beside them then.
    let pad = if w.solid.open.is_some() { plate_size(ui, "3d-buttons").x + 8.0 } else { 0.0 };
    let Some(map) = w.map.as_mut().filter(|m| !away && (!fair || m.dim.id == crate::world::marks::NETHER)) else { return Rect::from_min_max(pos2(right, area.top()), pos2(right, area.top())) };
    let feet = w.layer.players.iter().find(|p| p.dim == map.dim.id).map(|p| p.pos[1].floor() as i32 + 1);
    // In 3D the Nether is whole, till one cuts it there: the map's own cut, always there, is another thing.
    let roof = w.solid.open.is_some() && map.dim.id == crate::world::marks::NETHER;
    let was = if roof { w.solid.roof_cut } else { map.slice };
    let mut cut = was;
    let whole = || if roof { (t!("world_map-height-whole"), t!("world_map-height-whole.tip")) } else { (t!("world_map-height-top"), t!("world_map-height-top.tip")) };
    let (lo, hi) = if roof { (0, 127) } else { map.span.unwrap_or((-64, 319)) };
    // What the column takes besides its slider, as it was drawn the last time; the slider gets what is left, down to
    // `SHORTEST`, then the row.
    let fixed_id = egui::Id::unique("world-height-fixed");
    let fixed = ui.ctx().data(|d| d.get_temp::<f32>(fixed_id)).unwrap_or(84.0);
    // Under the finding too, where it moved left of the lists as far as the finding reaches.
    let find = plate_size(ui, "find");
    let under = |wide: f32| if right - wide < area.left() + find.x + 8.0 { at.bottom.max(area.top() + find.y + 6.0) } else { at.bottom };
    // And over the line at the bottom left, as far as it reaches.
    let status = plate_size(ui, "status");
    let low = |wide: f32| if right - wide < area.left() + status.x + 8.0 { bottom.min(area.bottom() - status.y - 6.0) } else { bottom };
    let (top, room) = (under(58.0), low(58.0) - under(58.0));
    let length = (area.height() * 0.22).clamp(90.0, 150.0).min(room - fixed);
    let column = length >= SHORTEST;
    ui.ctx().data_mut(|d| d.insert_temp(height_row(), !column));
    let mut dirty = false;
    let mut parts = |ui: &mut egui::Ui, length: f32| {
        let top = cut.is_none();
        let land = egui::Button::new(crate::ui::icons::atom(Icon::Land, 18.0)).min_size(vec2(32.0, 32.0)).selected(top);
        let tip = |ui: &mut egui::Ui| {
            ui.strong(whole().0);
            ui.label(whole().1);
        };
        let land = ui.add(land).tip_ui(tip);
        land.ctx.accesskit_node_builder(land.id, |n| {
            n.set_label(whole().0);
            n.set_description(whole().1);
        });
        if land.clicked() && !top {
            cut = None;
            dirty = true;
        }
        let mut v = cut.unwrap_or(feet.unwrap_or(64)).clamp(lo, hi);
        let y = RichText::new(t!("world_map-height-y", y = v));
        let y = if top { y.weak() } else { y.strong() };
        let mut slider = |ui: &mut egui::Ui, v: &mut i32, length: f32| {
            let tip = |ui: &mut egui::Ui| {
                ui.strong(t!("world_map-height"));
                ui.label(t!("world_map-height-slice.tip"));
            };
            let r = slim_slider(ui, v, (lo, hi), length, !top).tip_ui(tip);
            r.ctx.accesskit_node_builder(r.id, |n| n.set_description(t!("world_map-height-slice.tip")));
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                cut = Some(*v);
                dirty = true;
            } else if r.changed() {
                cut = Some(*v); // the tiles of this height come once the slider is let go
            }
        };
        if length > 0.0 {
            ui.label(y);
            slider(ui, &mut v, length);
        } else {
            // The row: the Y is a button, its slider opens under it.
            let b = ui.add(egui::Button::new(y).min_size(vec2(0.0, 32.0)));
            b.ctx.accesskit_node_builder(b.id, |n| n.set_description(t!("world_map-height-slice.tip")));
            egui::Popup::from_toggle_button_response(&b).show(|ui| {
                ui.vertical_centered(|ui| slider(ui, &mut v, 120.0));
            });
        }
    };
    let strip = if column {
        let h = fixed + length;
        let y = (area.center().y - h / 2.0).clamp(top, (low(58.0) - h).max(top));
        let ((), strip) = plate(ui, "height", |s| pos2(right - s.x, y), |ui| {
            // One column, everything on its middle: the button, the Y under it, the slider under that.
            ui.set_width(44.0);
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                parts(ui, length);
            });
        });
        ui.ctx().data_mut(|d| d.insert_temp(fixed_id, strip.height() - length));
        strip
    } else {
        // Beside the lists; else at the end of the first row or in the dimensions' own row; else under the lists (they
        // left room for it). Only beside them is it in the column at the right that the cards keep clear of.
        let beside = low(plate_size(ui, "height-row").x) - under(plate_size(ui, "height-row").x) >= plate_size(ui, "height-row").y;
        let first = area.left() + find.x + 8.0;
        let place = |s: Vec2| match (at.row, at.lists) {
            _ if beside => pos2(right - s.x, under(s.x)),
            // The dimensions gone to a row of their own: the first row's right end is free.
            (Some(_), _) if first + s.x <= area.right() => pos2(area.right() - s.x, area.top()),
            (Some(d), _) => pos2(d.left() - 8.0 - s.x, d.top()),
            (None, Some(l)) if l.bottom() + 6.0 + s.y > bottom => pos2(area.right() - pad - s.x, l.bottom() + 6.0),
            (None, Some(l)) => pos2(area.right() - s.x, l.bottom() + 6.0),
            _ if under(s.x) + s.y > bottom => pos2(right - pad - s.x, under(s.x)),
            _ => pos2(right - s.x, under(s.x)),
        };
        // As narrow as it goes: beside the trim's legend on its narrow map.
        let r = plate(ui, "height-row", place, |ui| {
            ui.horizontal(|ui| {
                (ui.spacing_mut().item_spacing.x, ui.spacing_mut().button_padding.x) = (4.0, 6.0);
                parts(ui, 0.0)
            })
        })
        .1;
        if beside { r } else { Rect::from_min_max(pos2(right, r.top()), pos2(right, r.bottom())) }
    };
    if dirty {
        (map.dirty, map.requeue) = (true, true);
    }
    if cut != was {
        if roof { w.solid.roof_cut = cut } else { map.slice = cut }
    }
    strip
}

/// A map lower than this (points) has the arrows of «Кнопки движения» in one row, not a cross.
pub(super) const LOW: f32 = 300.0;

/// The shortest slider the height's column has; lower, its row.
const SHORTEST: f32 = 48.0;

/// A slim vertical slider of `v` in `lo..=hi`, `length` points tall, up for more: a rail through its whole height
/// (so the plate's room above and under it is the same), filled under the knob while it is `on` (what the map
/// shows), and a round knob. Its own drawing: egui's vertical slider puts itself at the left of a column.
fn slim_slider(ui: &mut egui::Ui, v: &mut i32, (lo, hi): (i32, i32), length: f32, on: bool) -> egui::Response {
    const KNOB: f32 = 8.0;
    let (rect, mut resp) = ui.allocate_exact_size(vec2(24.0, length), egui::Sense::click_and_drag());
    // Up and down by a block from the keyboard, page keys by a chunk's height; the arrows are its own then, not the
    // focus's.
    if resp.has_focus() {
        let arrows = egui::EventFilter { vertical_arrows: true, ..Default::default() };
        ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, arrows));
        let step = ui.input(|i| {
            let k = |key| i.key_pressed(key) as i32;
            k(Key::ArrowUp) - k(Key::ArrowDown) + 16 * (k(Key::PageUp) - k(Key::PageDown))
        });
        let new = (*v + step).clamp(lo, hi);
        if new != *v {
            *v = new;
            resp.mark_changed();
        }
    }
    let (top, bottom) = (rect.top() + KNOB, rect.bottom() - KNOB);
    if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
        let t = ((bottom - p.y) / (bottom - top)).clamp(0.0, 1.0);
        let new = lo + ((hi - lo) as f32 * t).round() as i32;
        if new != *v {
            *v = new;
            resp.mark_changed();
        }
    }
    let t = (*v - lo) as f32 / (hi - lo).max(1) as f32;
    let at = pos2(rect.center().x, bottom - t * (bottom - top));
    let visuals = ui.visuals();
    // Half way between the plate and the text: at least 3 : 1 against the plate in both themes.
    let rail = crate::ui::mix(visuals.window_fill, visuals.text_color(), 0.5);
    let x = rect.center().x;
    ui.painter().rect_filled(Rect::from_min_max(pos2(x - 2.0, rect.top()), pos2(x + 2.0, rect.bottom())), 2.0, rail);
    // The app's green while the map is cut: about 4.9 : 1 on the dark plate and 3.1 : 1 on the light one (the theme's
    // selection colour is near the plate's own).
    if on {
        ui.painter().rect_filled(Rect::from_min_max(pos2(x - 2.0, at.y), pos2(x + 2.0, rect.bottom())), 2.0, crate::ui::ACCENT);
    }
    let look = ui.style().interact(&resp);
    let fill = if on { crate::ui::ACCENT } else { look.bg_fill };
    ui.painter().circle(at, KNOB + look.expansion, fill, egui::Stroke::new(1.5, rail));
    resp.widget_info(|| egui::WidgetInfo::slider(true, *v as f64, t!("world_map-height")));
    resp.ctx.accesskit_node_builder(resp.id, |n| {
        n.set_min_numeric_value(lo as f64);
        n.set_max_numeric_value(hi as f64);
        n.set_numeric_value_step(1.0);
    });
    resp.on_hover_cursor(egui::CursorIcon::ResizeVertical)
}

/// Whether a field was typed in last frame (`note_typing`): at Esc egui lets the field go before the window sees the key.
pub(super) fn typed_last(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(egui::Id::unique("world-typed"))).unwrap_or(false)
}

/// At the end of each frame of the world's window: whether a field has the keys (`typed_last`).
pub(super) fn note_typing(ctx: &egui::Context) {
    let typing = ctx.text_edit_focused();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("world-typed"), typing));
}

/// Opens or closes the lists over the map, and keeps the choice for the next time.
pub(super) fn show_lists(w: &mut Win, open: bool) {
    w.lists = open;
    crate::game::prefs::save_setting(&w.game, crate::game::prefs::WORLD_LISTS, open.into());
}

/// The scale: a line as long as a round number of blocks, and that number.
fn scale_bar(ui: &mut egui::Ui, scale: f64) {
    let want = 110.0 / scale; // blocks in about 110 points
    let ten = 10f64.powf(want.log10().floor());
    let blocks = [5.0, 2.0, 1.0].iter().map(|m| m * ten).find(|b| *b <= want).unwrap_or(ten);
    let long = (blocks * scale) as f32;
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(long, 18.0), egui::Sense::hover());
        let stroke = egui::Stroke::new(2.0, ui.visuals().text_color());
        let y = r.center().y + 4.0;
        ui.painter().hline(r.x_range(), y, stroke);
        ui.painter().vline(r.left(), (y - 6.0)..=y, stroke);
        ui.painter().vline(r.right(), (y - 6.0)..=y, stroke);
        ui.label(t!("world_map-scale", n = blocks as u64));
    });
}

/// The card of the chunk clicked, by the chunk (to its right, or its left where there is no room), always on the map,
/// left of `right` (the height's slider and the lists) and over `foot` (the line, the scale and the buttons along the
/// bottom); a card taller than that room scrolls.
fn card(ui: &mut egui::Ui, w: &mut Win, rect: Rect, right: f32, foot: f32) {
    // In fair play's fog no card, however it was opened (coordinates typed in the search, a card open when fair play came
    // on): it would tell of land players could not see. The map's click does not open one there either.
    if w.fair.on
        && w.tab == Tab::Map
        && let Some(map) = w.map.as_mut()
        && map.picked.is_some_and(|at| map.fair.near.as_ref().unwrap_or(&fair::UNKNOWN).fogged(at))
    {
        map.picked = None;
    }
    let Some((at, view)) = w.map.as_ref().and_then(|m| Some((m.picked?, m.view))) else { return };
    let chunk = chunks_rect(view, rect, at, at);
    let area = rect.shrink(EDGE).with_max_x(right.max(rect.left() + 200.0)).with_max_y(foot.max(rect.top() + 120.0));
    let place = |s: Vec2| {
        let mut x = chunk.right() + 14.0;
        if x + s.x > area.right() {
            x = chunk.left() - 14.0 - s.x;
        }
        pos2(x.min(area.right() - s.x).max(area.left()), chunk.top().min(area.bottom() - s.y).max(area.top()))
    };
    let room = area.height() - 12.0; // the plate's own margins
    plate(ui, "card", place, |ui| {
        ui.set_max_width(300.0);
        egui::ScrollArea::vertical().id_salt("world-card").max_height(room).roomy(ui, |ui| card::show(ui, w, at));
    });
}

/// The block at screen point `p` of the map in `rect`.
pub(super) fn to_block(v: View, rect: Rect, p: Pos2) -> (f64, f64) {
    (v.x + (p.x - rect.center().x) as f64 / v.scale, v.z + (p.y - rect.center().y) as f64 / v.scale)
}

/// Where block (`x`, `z`) is on the map in `rect`.
pub(super) fn to_screen(v: View, rect: Rect, x: f64, z: f64) -> Pos2 {
    pos2(rect.center().x + ((x - v.x) * v.scale) as f32, rect.center().y + ((z - v.z) * v.scale) as f32)
}

/// The chunks from `a` to `b` (both in), on the map in `rect`.
pub(super) fn chunks_rect(v: View, rect: Rect, (ax, az): Pos, (bx, bz): Pos) -> Rect {
    Rect::from_min_max(to_screen(v, rect, ax as f64 * 16.0, az as f64 * 16.0), to_screen(v, rect, (bx + 1) as f64 * 16.0, (bz + 1) as f64 * 16.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::write::V;
    use crate::world::region::tests::{region, zlib};

    /// A world of one chunk, its window open and its map read, 1600 × 900 points; where the map is on the screen.
    fn opened(name: &str) -> (std::path::PathBuf, crate::App, crate::testkit::Window, Rect) {
        opened_with(name, &[""])
    }

    /// The same with the dimensions in `dims` (folders of the world: "" the Overworld, "DIM-1" the Nether…).
    fn opened_with(name: &str, dims: &[&str]) -> (std::path::PathBuf, crate::App, crate::testkit::Window, Rect) {
        let root = crate::testkit::game_folder(name);
        let world = root.join("saves").join("w");
        let land = crate::world::chunk::tests::chunk_118(0, "minecraft:full", true, Vec::<(&'static str, V<'static>)>::new());
        for d in dims {
            std::fs::create_dir_all(world.join(d).join("region")).unwrap();
            std::fs::write(world.join(d).join("region/r.0.0.mca"), region(&[(0, 2, zlib(&land), 1)])).unwrap();
        }
        crate::game::prefs::save_setting(&root, crate::game::prefs::WORLD_FAIR, serde_json::json!({ world.to_string_lossy(): false }));
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        let mut rect = None;
        for _ in 0..500 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            let tree = shown.draw(&mut app);
            let read = app.world.win.as_ref().is_some_and(|w| w.map.as_ref().is_some_and(|m| m.ready && !m.areas.is_empty()));
            let map = crate::testkit::node(&tree, &t!("world_map-map")).and_then(|n| n.bounds());
            if read && let Some(b) = map {
                rect = Some(Rect::from_min_max(pos2(b.x0 as f32, b.y0 as f32), pos2(b.x1 as f32, b.y1 as f32)));
                break;
            }
        }
        (root, app, shown, rect.expect("the map is read"))
    }

    #[test]
    fn keyboard_frame_uses_the_centre_and_escape_only_cancels_the_corner() {
        crate::i18n::set("ru");
        let (_root, mut app, mut win, _) = opened("trim-keyboard-frame");
        let w = app.world.win.as_mut().unwrap();
        w.tab = Tab::Trim;
        let seek = |app: &mut crate::App, win: &mut crate::testkit::Window, s: String| {
            for _ in 0..80 {
                let tree = win.draw(app);
                if tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.label() == Some(&s)) { return; }
                win.draw_with(app, key(Key::Tab));
            }
            panic!("could not focus {s}");
        };
        for name in [t!("world_trim-tool-cut"), t!("world_trim-brush-frame")] {
            seek(&mut app, &mut win, name);
            win.draw_with(&mut app, key(Key::Space));
            win.settle(&mut app);
        }
        seek(&mut app, &mut win, t!("world_map-map"));
        let w = app.world.win.as_mut().unwrap();
        let map = w.map.as_mut().unwrap();
        map.go_to(View { x: -8., z: -56., scale: 1. }, 0.);
        let tree = win.settle(&mut app);
        let b = crate::testkit::node(&tree, &t!("world_map-map")).unwrap().bounds().unwrap();
        let over = pos2((b.x0 + b.x1) as f32 / 2. + 160., (b.y0 + b.y1) as f32 / 2. + 90.);
        win.draw_with(&mut app, vec![egui::Event::PointerMoved(over)]);
        win.draw_with(&mut app, key(Key::Enter));
        assert_eq!(app.world.win.as_ref().unwrap().trim.anchor, Some((-1, -4)));
        win.draw_with(&mut app, key(Key::Escape));
        let t = &app.world.win.as_ref().unwrap().trim;
        assert!(t.anchor.is_none() && t.rules.cut.is_empty());
        win.draw_with(&mut app, key(Key::Enter));
        for _ in 0..2 { win.draw_with(&mut app, key(Key::ArrowRight)); }
        for _ in 0..6 { win.draw_with(&mut app, key(Key::ArrowDown)); }
        let tree = win.draw(&mut app);
        let value = crate::testkit::node(&tree, &t!("world_map-map")).unwrap().value().unwrap();
        assert!(value.contains("3 × 7"), "{value}");
        win.draw_with(&mut app, key(Key::Space));
        let t = &app.world.win.as_ref().unwrap().trim;
        assert_eq!(t.rules.cut, (-1..=1).flat_map(|x| (-4..=2).map(move |z| (x, z))).collect());
        assert!(t.anchor.is_none());
    }

    /// The map is where it stays from the window's first frame, and from the first one of the trim's tab: a click there puts
    /// or marks what is under the pointer.
    #[test]
    fn the_map_stands_still_from_the_first_frame() {
        crate::i18n::set("ru");
        for (width, height) in [(1600.0, 900.0), (900.0, 560.0), (813.0, 418.0)] {
            let (root, mut app, _, _) = opened(&format!("map-still-{width}"));
            for tab in [Tab::Map, Tab::Trim] {
                app.ctx = egui::Context::default(); // nothing measured yet
                app.world.win.as_mut().unwrap().tab = tab;
                let ctx = app.ctx.clone();
                let mut win = crate::testkit::Window::new(&ctx, width, height);
                let mut at = || crate::testkit::place(&win.draw(&mut app), &t!("world_map-map")).unwrap();
                let first = at();
                for frame in 1..6 {
                    let now = at();
                    assert!((now.x0 - first.x0).abs() < 1.0 && (now.y0 - first.y0).abs() < 1.0, "{width}×{height}, frame {frame}: {first:?}, then {now:?}");
                }
            }
            let _ = std::fs::remove_dir_all(root);
        }
    }

    /// Tab goes through the head of the world's window as it is read.
    #[test]
    fn the_window_is_read_in_order() {
        crate::i18n::set("ru");
        let (root, mut app, mut win, _) = opened("map-tab-order");
        app.world.win.as_mut().unwrap().tab = Tab::Copies;
        crate::testkit::read_in_order(&mut win, &mut app, &t!("common-close"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_trim_in_two_dimensions_runs_once_and_is_undone() {
        let (root, mut app, mut shown, _) = opened("trim-worker");
        let world = root.join("saves/w");
        let land = world.join("region/r.0.0.mca");
        let original = std::fs::read(&land).unwrap();
        let other = world.join("DIM-1/region/r.0.0.mca");
        std::fs::create_dir_all(other.parent().unwrap()).unwrap();
        // chunk_118 has a diamond block. Here only the hand pin should keep a chunk.
        let chunk = crate::world::nbt::write::file(V::C(vec![("DataVersion", V::I(3953)), ("Status", V::S("minecraft:full")), ("InhabitedTime", V::L(0))]));
        let nether = region(&[(0, 2, zlib(&chunk), 1), (1, 2, zlib(&chunk), 2)]);
        std::fs::write(&other, &nether).unwrap();
        let w = app.world.win.as_mut().unwrap();
        let dims = w.dims.as_mut().unwrap();
        dims.push(crate::world::draw::Dim { id: "minecraft:the_nether".into(), dir: world.join("DIM-1"), regions: vec![(0, 0)], bytes: nether.len() as u64 });
        w.tab = Tab::Trim;
        w.trim.new_dim(1);
        w.trim.rules.keep.insert((0, 0));
        w.trim.new_dim(0);
        w.trim.rules.cut.insert((0, 0));
        w.trim.all_dims = true;
        shown.settle(&mut app);
        app.world_trim();
        let worker = app.world.worker.as_ref().unwrap().thread().id();
        app.world_trim();
        assert_eq!(app.world.worker.as_ref().unwrap().thread().id(), worker);
        for _ in 0..300 {
            shown.draw(&mut app);
            if app.world.worker.is_none() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(app.world.worker.is_none());
        assert!(!land.exists());
        let slots = crate::world::region::read_slots(&other).unwrap();
        assert!(slots[0].here() && !slots[1].here());
        drop(app);
        let batches = crate::game::changes::batches(&root);
        assert_eq!(batches.len(), 2);
        for (i, batch) in batches.iter().enumerate() {
            crate::game::changes::restore(&root, &batch.path, &format!("undo-{i}")).unwrap();
        }
        assert_eq!(std::fs::read(land).unwrap(), original);
        assert_eq!(std::fs::read(other).unwrap(), nether);
        let _ = std::fs::remove_dir_all(root);
    }

    /// The squares over the map are of one height, whether an icon is in them or a sign.
    #[test]
    fn squares_of_one_height() {
        crate::i18n::set("ru");
        let (root, mut app, _, _) = opened("map-squares");
        app.world.win.as_mut().unwrap().moves = Some(true);
        let tree = crate::testkit::Window::new(&app.ctx, 1280.0, 820.0).settle(&mut app);
        for name in [t!("world_map-nearer"), t!("world_map-farther"), t!("world_map-up"), t!("world_map-moves")] {
            let b = tree.nodes.iter().filter(|(_, n)| n.label().is_some_and(|l| l.starts_with(&name))).find_map(|(_, n)| n.bounds()).unwrap_or_else(|| panic!("no «{name}»"));
            assert!((b.y1 - b.y0 - f64::from(SQUARE)).abs() < 0.5, "«{name}» {b:?}");
        }
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn trim_controls_fit_and_marks_survive_escape() {
        crate::i18n::set("ru");
        let (root, mut app, _, _) = opened("trim-small-screen");
        let w = app.world.win.as_mut().unwrap();
        let dims = w.dims.as_mut().unwrap();
        let mut nether = dims[0].clone();
        nether.id = "minecraft:the_nether".into();
        dims.push(nether);
        w.tab = Tab::Trim;
        w.hint_shown = true;
        w.trim.rules.keep.insert((0, 0));
        w.trim.changed += 1;
        for (width, height) in [(813.0, 418.0), (900.0, 560.0)] {
            let mut shown = crate::testkit::Window::new(&app.ctx, width, height);
            let tree = shown.settle(&mut app);
            let size = |key| app.ctx.data(|d| d.get_temp::<Vec2>(egui::Id::unique(("world-plate", key)))).unwrap();
            let map = crate::testkit::node(&tree, &t!("world_map-map")).unwrap().bounds().unwrap();
            let total = size("dims-trim").y + 6.0 + size("trim-key").y + 8.0 + size("status").y + EDGE * 2.0;
            assert!(total <= (map.y1 - map.y0) as f32 + 1.0, "{width}: {total}, {map:?}, {:?} {:?} {:?}", size("dims-trim"), size("trim-key"), size("status"));
            shown.draw_with(&mut app, key(Key::Escape));
            let tree = shown.settle(&mut app);
            assert!(crate::testkit::node(&tree, &t!("world_trim-discard")).is_some());
            shown.draw_with(&mut app, key(Key::Escape));
            shown.settle(&mut app);
            let w = app.world.win.as_ref().unwrap();
            assert!(!w.trim.discard && w.trim.rules.keep.contains(&(0, 0)));
        }
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    fn key(key: Key) -> Vec<egui::Event> {
        [true, false].map(|pressed| egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Default::default() }).into()
    }

    fn click(at: Pos2) -> Vec<egui::Event> {
        let b = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        vec![egui::Event::PointerMoved(at), b(true), b(false)]
    }

    /// In the lowest window (813 × 418 points: big text 200 % on a small screen) and the smallest at the usual size, in
    /// every language, with «Кнопки движения» and without, the plates over the map keep apart: the dimensions with
    /// «Списки», the height, the lists, the buttons and the scale at the bottom — on the map, with the lists open, while
    /// finding lists what it found (and the world's chests are still being read), with «Поставь …» of the planner, and on
    /// the trim's tab.
    #[test]
    #[ignore] // changes the global language; run with every_language in one thread
    fn plates_keep_apart() {
        let (root, mut app, _, _) = opened_with("map-plates", &["", "DIM-1", "DIM1"]);
        let ctx = app.ctx.clone();
        let id = egui::Id::unique("world-plates-drawn");
        let mut over = Vec::new();
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            for (wide, high, pad) in [(813.0, 418.0, false), (813.0, 418.0, true), (900.0, 560.0, false), (900.0, 560.0, true)] {
                for state in ["map", "lists", "find", "plan", "trim"] {
                    let mut shown = crate::testkit::Window::new(&ctx, wide, high);
                    let w = app.world.win.as_mut().unwrap();
                    (w.lists, w.moves) = (state == "lists", Some(pad));
                    w.tab = if state == "trim" { Tab::Trim } else { Tab::Map };
                    portal_view::close(w);
                    find::escape(&mut w.find);
                    find::leave(&ctx);
                    if state == "plan" {
                        portal_view::plan_toggle(&ctx, w);
                    }
                    shown.settle(&mut app);
                    if state == "find" {
                        super::super::things::still_reading(app.world.win.as_mut().unwrap());
                        find::focus(&ctx);
                        shown.draw(&mut app);
                        shown.draw_with(&mut app, vec![egui::Event::Text("дерев".into())]);
                        // Blocks among what is found: the line of ticks under them. Once the jars (none) are read.
                        while app.world.win.as_ref().unwrap().hunt.made == 0 {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                            shown.draw(&mut app);
                        }
                        let hunt = &mut app.world.win.as_mut().unwrap().hunt;
                        hunt.list = (0..9).map(|k| super::super::blocks::Block { id: format!("minecraft:door_{k}"), ids: vec![format!("minecraft:door_{k}")], name: format!("Деревянная дверь {k}"), with: None }).collect();
                        hunt.made += 1;
                    }
                    shown.settle(&mut app);
                    ctx.data_mut(|d| d.remove::<Vec<(u64, String, Rect)>>(id));
                    shown.draw(&mut app);
                    let frame = ctx.cumulative_frame_nr() - 1;
                    let drawn: Vec<(String, Rect)> = ctx.data(|d| d.get_temp::<Vec<(u64, String, Rect)>>(id)).unwrap_or_default().into_iter().filter(|(f, ..)| *f == frame).map(|(_, k, r)| (k, r)).collect();
                    for (i, (a, ra)) in drawn.iter().enumerate() {
                        for (b, rb) in &drawn[i + 1..] {
                            if ra.shrink(1.0).intersect(rb.shrink(1.0)).is_positive() {
                                over.push(format!("{} {wide}×{high} {state} (arrows {pad}): «{a}» {ra:?} runs over «{b}» {rb:?}", lang.code));
                            }
                        }
                    }
                }
            }
        }
        crate::i18n::set("ru");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
        assert!(over.is_empty(), "{}", over.join("\n"));
    }

    /// In the lowest window «Поставь …» has no plate of its own beside the planner's card: where a click puts it is in the
    /// card then, under how (in 3D nothing else names that block). With room for the plate, the card does not repeat it.
    #[test]
    fn the_card_says_where_it_goes() {
        crate::i18n::set("ru");
        let (root, mut app, _, _) = opened("map-put-here");
        let ctx = app.ctx.clone();
        for (k, (wide, high, hidden)) in [(813.0, 418.0, true), (1707.0, 996.0, false)].into_iter().enumerate() {
            let mut shown = crate::testkit::Window::new(&ctx, wide, high);
            shown.later(100.0 * (k + 1) as f64); // after the windows before: the pointer's time goes on
            let w = app.world.win.as_mut().unwrap();
            (w.moves, w.keys_to_map) = (Some(true), true);
            portal_view::close(w);
            portal_view::plan_toggle(&ctx, w);
            let tree = shown.settle(&mut app);
            // The pointer over the map, where nothing is over it: a click would put it there.
            let map = crate::testkit::node(&tree, &t!("world_map-map")).and_then(|n| n.bounds()).unwrap();
            let over = pos2(((map.x0 + map.x1) / 2.0) as f32 + 100.0, (map.y0 + (map.y1 - map.y0) * 0.45) as f32);
            shown.draw_with(&mut app, vec![egui::Event::PointerMoved(over)]);
            let tree = shown.settle(&mut app);
            let w = app.world.win.as_ref().unwrap();
            let here = w.portals.plan.as_ref().and_then(|pl| pl.here.clone());
            assert_eq!(here.is_some(), hidden, "{wide}×{high}");
            if let Some(h) = here {
                assert!(crate::testkit::node(&tree, &h).is_some(), "the card says «{h}»");
            }
        }
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The words in the search field, as a screen reader is told them.
    fn words(tree: &egui::accesskit::TreeUpdate) -> String {
        tree.nodes.iter().find(|(_, n)| n.role() == egui::accesskit::Role::TextInput).and_then(|(_, n)| n.value()).unwrap_or_default().to_string()
    }

    /// Esc steps back one thing at a time, and only what can be seen: a question over the window has it for itself (the
    /// lists and the words behind it stay); Esc in the search field leaves the field and keeps the words, the next takes
    /// them; an open list (the map's colours) closes before the card under it; on the trim's tab the map tab's panel stays.
    #[test]
    fn esc_one_step_at_a_time() {
        crate::i18n::set("ru");
        let (root, mut app, mut shown, rect) = opened("map-esc");
        let ctx = app.ctx.clone();
        let w = app.world.win.as_mut().unwrap();
        w.lists = true;
        find::type_words(w, "алмаз");
        w.hints.ask(super::super::hint::Hint::Loot);
        shown.settle(&mut app);
        shown.draw_with(&mut app, key(Key::Escape));
        let tree = shown.settle(&mut app);
        let w = app.world.win.as_mut().expect("the window stays");
        assert!(w.hints.asking.is_none(), "the question took the Esc");
        assert!(w.lists && words(&tree) == "алмаз", "the lists and the words behind it stay");
        // Typed in the field: the first Esc leaves it, the words stay; the next takes them; the lists stay.
        find::type_words(w, "");
        find::focus(&ctx);
        shown.settle(&mut app);
        shown.draw_with(&mut app, vec![egui::Event::Text("лес".into())]);
        shown.draw_with(&mut app, key(Key::Escape));
        let tree = shown.settle(&mut app);
        assert_eq!(words(&tree), "лес", "the field left, the words kept");
        shown.draw_with(&mut app, key(Key::Escape));
        let tree = shown.settle(&mut app);
        assert!(words(&tree).is_empty() && app.world.win.as_ref().unwrap().lists, "then the words go, and only they");
        // A card and the colours' list over it: the list closes first.
        let w = app.world.win.as_mut().unwrap();
        w.panel = true;
        w.map.as_mut().unwrap().picked = Some((0, 0));
        let tree = shown.settle(&mut app);
        let list = tree.nodes.iter().find(|(_, n)| n.role() == egui::accesskit::Role::ComboBox && n.label() == Some(t!("world_layers-colors").as_str())).map(|(id, _)| *id).expect("the colours' list");
        let open = egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Click, target_node: list, target_tree: egui::accesskit::TreeId::ROOT, data: None });
        shown.draw_with(&mut app, vec![open]);
        shown.settle(&mut app);
        assert!(egui::Popup::is_any_open(&ctx), "the list is open");
        shown.draw_with(&mut app, key(Key::Escape));
        shown.settle(&mut app);
        let w = app.world.win.as_mut().unwrap();
        assert!(!egui::Popup::is_any_open(&ctx) && w.map.as_ref().unwrap().picked == Some((0, 0)) && w.panel, "the list closed, the card and the panel stay");
        // On the trim's tab: the card goes, the map tab's panel (not seen there) stays.
        w.tab = Tab::Trim;
        shown.settle(&mut app);
        shown.draw_with(&mut app, key(Key::Escape));
        shown.settle(&mut app);
        let w = app.world.win.as_ref().expect("the window stays");
        assert!(w.map.as_ref().unwrap().picked.is_none() && w.panel, "the card closed, the panel kept");
        let _ = rect;
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Enter with «Поставь …» on and the pointer over the map puts the place once, where the aim follows the pointer — not
    /// at the middle as well. A double click on a chunk leaves its card open. In fair play's fog no card, however it was
    /// opened.
    #[test]
    fn enter_double_click_and_fog() {
        crate::i18n::set("ru");
        let (root, mut app, mut shown, rect) = opened("map-enter");
        let ctx = app.ctx.clone();
        // A double click on a chunk: its card opens, and stays.
        let at = rect.center() + vec2(-120.0, -60.0);
        shown.draw_with(&mut app, click(at));
        shown.draw_with(&mut app, click(at).into_iter().skip(1).collect());
        shown.settle(&mut app);
        let picked = app.world.win.as_ref().unwrap().map.as_ref().unwrap().picked;
        assert!(picked.is_some(), "the card is open after a double click");
        // «Поставь место портала», the pointer resting over the map away from the middle, the map with the keys: Enter.
        let w = app.world.win.as_mut().unwrap();
        w.map.as_mut().unwrap().picked = None;
        portal_view::plan_toggle(&ctx, w);
        assert!(put_view::putting(w).is_some());
        let over = rect.center() + vec2(160.0, 90.0);
        shown.draw_with(&mut app, vec![egui::Event::PointerMoved(over)]);
        let view = app.world.win.as_ref().unwrap().map.as_ref().unwrap().view;
        let (bx, bz) = to_block(view, rect, over);
        ctx.memory_mut(|m| m.request_focus(egui::Id::NULL));
        shown.draw_with(&mut app, vec![egui::Event::PointerMoved(over)]);
        let map_id = shown.settle(&mut app).nodes.iter().find(|(_, n)| n.label() == Some(t!("world_map-map").as_str())).map(|(id, _)| *id).unwrap();
        let focus = egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Focus, target_node: map_id, target_tree: egui::accesskit::TreeId::ROOT, data: None });
        shown.draw_with(&mut app, vec![focus, egui::Event::PointerMoved(over)]);
        shown.draw_with(&mut app, key(Key::Enter));
        shown.settle(&mut app);
        let w = app.world.win.as_ref().unwrap();
        let pl = w.portals.plan.as_ref().unwrap();
        assert_eq!((pl.put, pl.plan.place.lo[0], pl.plan.place.lo[2]), (None, bx.floor() as i32, bz.floor() as i32), "put once, at the aim");
        // Fair play, a card of land nobody saw: it closes.
        let w = app.world.win.as_mut().unwrap();
        portal_view::close(w);
        w.fair.on = true;
        w.map.as_mut().unwrap().picked = Some((400, 400));
        shown.settle(&mut app);
        assert!(app.world.win.as_ref().unwrap().map.as_ref().unwrap().picked.is_none(), "no card in the fog");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Постройки» in the lists is there only with a structure to list: not for spawners alone (they are not among its
    /// kinds), nor in fair play for structures players never came near.
    #[test]
    fn the_structures_section_has_something() {
        crate::i18n::set("ru");
        let (root, mut app, _shown, _) = opened("map-structures");
        let w = app.world.win.as_mut().unwrap();
        let area = w.map.as_mut().unwrap().areas.values_mut().next().unwrap();
        (area.starts, area.spawners) = (Vec::new(), vec![[1, 40, 1]]);
        assert!(!super::super::side::structures_shown(w), "spawners alone");
        let area = w.map.as_mut().unwrap().areas.values_mut().next().unwrap();
        area.starts.push((0, [0, 0, 15, 15, 60, 70]));
        assert!(super::super::side::structures_shown(w));
        w.fair.on = true; // nobody came near yet
        assert!(!super::super::side::structures_shown(w), "fair play: none players came near");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// X-ray is for one time in 3D: off once 3D is left, and once fair play is on, nor back by itself after it.
    #[test]
    fn xray_does_not_stay() {
        let root = crate::testkit::temp("map-xray");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        let world = root.join("saves").join("w");
        std::fs::create_dir_all(world.join("region")).unwrap();
        std::fs::write(world.join("level.dat"), b"x").unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&world);
        let w = app.world.win.as_mut().unwrap();
        w.solid.xray = true;
        super::super::view3d::leave(w);
        assert!(!w.solid.xray, "3D left");
        w.solid.xray = true;
        set_fair(w, true);
        assert!(!w.solid.xray, "fair play on");
        set_fair(w, false);
        assert!(!w.solid.xray, "nor back after it");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }
}
