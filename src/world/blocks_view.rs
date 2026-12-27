//! Finding blocks all over the world (`blocks.rs`) in the world's window: the blocks to find for the list under the
//! field (`find.rs`), each with a tick, so that several kinds are found at once; the question first (`hint.rs`), the
//! search in the background while what it finds is lit; its places on the map as dots, how far it got and how much it
//! found on the plate over the map, and in 3D the blocks of the square framed through the land.

use super::blocks::{self, Block, Jars, Search};
use super::hint::{Gate, Hint};
use super::layers::Sign;
use super::map::to_screen;
use super::{View, Win, find, things};
use eframe::egui::{self, Color32, Pos2, Rect, pos2, vec2};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// The colour of what was found, on the map and in 3D: as a diamond's, seen on grass, sand and snow alike.
pub(super) const FOUND: Color32 = Color32::from_rgb(0x5C, 0xE6, 0xF0);
/// No more found blocks are framed in 3D than this, the nearest first.
const FRAMED: usize = 240;
/// A dot on the map: its colour's radius and its dark ring's, on the screen.
const DOT: [f32; 2] = [2.75, 4.25];
/// No two dots are nearer than this on the screen (a dot and a gap): where finds are thick the map is seen between them.
const APART: f32 = DOT[1] * 2.0 + 3.0;

/// A slot a thread fills in the background.
type Slot<T> = Arc<Mutex<Option<T>>>;

/// The blocks found in a 3D square, read in the background: the square (its corner and side) and what was read. The
/// reading ends once this is dropped: another square, another search.
struct Inside {
    square: (i32, i32, i32),
    at: Slot<Vec<[i32; 3]>>,
    stop: Arc<AtomicBool>,
}

impl Drop for Inside {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// A search going on: the blocks it finds (as they were ticked: their kinds are numbered so), the search, its dimension,
/// and its number (what finding lit is told by).
struct Hunting {
    blocks: Vec<Block>,
    search: Search,
    dim: String,
    serial: u32,
}

/// Finding blocks: the blocks there are to find, the ones ticked to be found together, the ones being found and their
/// places.
#[derive(Default)]
pub(super) struct Hunt {
    pub list: Vec<Block>,
    pub made: u32,                 // the list was made so many times (`find`'s list is made again then)
    made_of: (usize, bool),        // of how many of the game's words, and whether the jars' were in
    jars: Option<Slot<Arc<Jars>>>, // which are blocks, the mods' names: read in the background once
    pub ticked: Vec<String>,       // the blocks ticked (their ids), in the order they were; kept while the window is open
    pub asked: Vec<Block>,         // what the question before it is about
    search: Option<Hunting>,       // the blocks being found
    inside: Option<Inside>,        // their blocks in the 3D square
    serial: u32,                   // searches started
}

impl Hunt {
    /// How many times what is found changed; None: nothing is being found.
    pub(super) fn seen(&self) -> Option<u32> {
        Some(self.search.as_ref()?.search.found()?.seen)
    }

    /// The places found: their boxes (west, north, east, south, bottom, top) and the kinds each has (a bit each).
    pub(super) fn places(&self) -> Vec<([i32; 6], u64)> {
        self.search.as_ref().and_then(|h| h.search.found()).map_or_else(Vec::new, |f| f.places.iter().map(|p| (p.bb(), p.kinds)).collect())
    }

    /// How many blocks were found so far.
    pub(super) fn count(&self) -> u64 {
        self.search.as_ref().and_then(|h| h.search.found()).map_or(0, |f| f.blocks)
    }

    /// The blocks being found, each the ids it stands for.
    fn kinds(&self) -> Option<Vec<Vec<String>>> {
        Some(self.search.as_ref()?.blocks.iter().map(|b| b.ids.clone()).collect())
    }

    /// Whether block `id` is ticked.
    pub(super) fn is_ticked(&self, id: &str) -> bool {
        self.ticked.iter().any(|t| t == id)
    }

    /// The names of the blocks ticked, in the order they were.
    pub(super) fn ticked_names(&self) -> Vec<&str> {
        self.ticked.iter().filter_map(|id| self.list.iter().find(|b| &b.id == id)).map(|b| b.name.as_str()).collect()
    }

    /// The names of the kinds (a bit each, as `Place::kinds`) of the blocks being found; none when only one is: its name is
    /// said already.
    pub(super) fn names_of(&self, kinds: u64) -> Vec<&str> {
        let Some(h) = self.search.as_ref().filter(|h| h.blocks.len() > 1) else { return Vec::new() };
        h.blocks.iter().enumerate().filter(|(k, _)| kinds >> k & 1 == 1).map(|(_, b)| b.name.as_str()).collect()
    }
}

/// The blocks to find, for the list: made once the jars are read (once, in the background: which are blocks, the mods'
/// names), again when the game's names change.
pub(super) fn want(w: &mut Win, ctx: &egui::Context) {
    if w.hunt.jars.is_none() {
        let slot: Slot<Arc<Jars>> = Arc::default();
        let (colors, code, out, ctx) = (w.colors.clone(), crate::i18n::game_code(), slot.clone(), ctx.clone());
        std::thread::spawn(move || {
            let (game, mods) = colors.jars();
            let jars = blocks::read_jars(game, mods, code);
            if let Ok(mut g) = out.lock() {
                *g = Some(Arc::new(jars));
            }
            ctx.request_repaint();
        });
        w.hunt.jars = Some(slot);
    }
    let jars = w.hunt.jars.as_ref().and_then(|m| m.lock().ok()?.clone());
    let of = (w.words.len(), jars.is_some());
    if of != w.hunt.made_of {
        w.hunt.list = jars.map_or_else(Vec::new, |j| blocks::known(&w.words, &j));
        (w.hunt.made_of, w.hunt.made) = (of, w.hunt.made + 1);
    }
}

/// A block's tick put on or taken off (a click on it, Ctrl+Enter): no more are ticked than are found at once.
pub(super) fn flip(w: &mut Win, id: &str) {
    if let Some(k) = w.hunt.ticked.iter().position(|t| t == id) {
        w.hunt.ticked.remove(k);
    } else if w.hunt.ticked.len() < blocks::KINDS {
        w.hunt.ticked.push(id.to_string());
    }
}

/// «Выбрать все»: the blocks of `ids` all ticked (`on`), or none of them.
pub(super) fn tick_all(w: &mut Win, ids: &[String], on: bool) {
    for id in ids {
        if on != w.hunt.is_ticked(id) {
            flip(w, id);
        }
    }
}

/// A block chosen in the list: found alone, at once or after the question (none in fair play). The ticks stay.
pub(super) fn pick(w: &mut Win, id: &str) {
    if let Some(b) = w.hunt.list.iter().find(|b| b.id == id).cloned() {
        find_these(w, vec![b]);
    }
}

/// «Искать выбранные»: the blocks ticked, found together.
pub(super) fn pick_ticked(w: &mut Win) {
    let blocks: Vec<Block> = w.hunt.ticked.iter().filter_map(|id| w.hunt.list.iter().find(|b| &b.id == id).cloned()).collect();
    if !blocks.is_empty() {
        find_these(w, blocks);
    }
}

/// Finds `blocks` at once, or after the question: one, however many there are.
fn find_these(w: &mut Win, blocks: Vec<Block>) {
    match w.hints.gate(&w.fair, Hint::Blocks) {
        Gate::Off => {}
        Gate::Open => start(w, blocks),
        Gate::Ask => {
            w.hunt.asked = blocks;
            w.hints.ask(Hint::Blocks);
        }
    }
}

/// The question said yes to: what it was about is found.
pub(super) fn given(w: &mut Win) {
    let blocks = std::mem::take(&mut w.hunt.asked);
    if !blocks.is_empty() {
        start(w, blocks);
    }
}

/// Starts finding `blocks` in the dimension shown, in one reading, the nearest regions first; they are lit. The words
/// they were found by go only now: a «Не надо» to the question before keeps them.
fn start(w: &mut Win, blocks: Vec<Block>) {
    find::close(w);
    let Some(map) = w.map.as_ref() else { return };
    let kinds: Vec<Vec<String>> = blocks.iter().map(|b| b.ids.clone()).collect();
    let search = Search::start(&map.dim.dir.join("region"), &kinds, things::from(w, map), w.live.gives_way());
    w.hunt.serial += 1;
    let serial = w.hunt.serial;
    (w.hunt.search, w.hunt.inside) = (Some(Hunting { blocks, search, dim: map.dim.id.clone(), serial }), None);
    find::light_blocks(w, serial);
}

/// Every frame the map or 3D is shown: the search stops when what it found is not lit any more (put out, something else
/// lit, another dimension, fair play on); it gives way to the game while that is open. In 3D, the square's blocks of it
/// are read when it changes.
pub(super) fn tick(w: &mut Win, ctx: &egui::Context) {
    let Some(h) = w.hunt.search.as_ref() else { return };
    let lit = find::lit_block(&w.find) == Some(h.serial);
    if !lit || w.map.as_ref().is_none_or(|m| m.dim.id != h.dim) || w.fair.on {
        (w.hunt.search, w.hunt.inside) = (None, None);
        if lit {
            find::put_out(&mut w.find);
        }
        return;
    }
    h.search.game(w.live.gives_way());
    if h.search.found().is_some_and(|f| !f.done && !f.stopped) {
        ctx.request_repaint_after(std::time::Duration::from_millis(300));
    }
    let square = super::view3d::square(w);
    let key = square.map(|q| (q.x0, q.z0, q.n));
    if key != w.hunt.inside.as_ref().map(|i| i.square)
        && let (Some(q), Some(sq), Some(kinds), Some(map)) = (key, square, w.hunt.kinds(), w.map.as_ref())
    {
        // One reader: the square before, no longer wanted, ends its reading as this one begins.
        let inside = Inside { square: q, at: Arc::default(), stop: Arc::default() };
        let (dir, ids, out, stop, game, ctx) = (map.dim.dir.clone(), blocks::ids_of(&kinds), inside.at.clone(), inside.stop.clone(), w.live.gives_way(), ctx.clone());
        std::thread::spawn(move || {
            crate::os::give_way(game);
            let at = blocks::inside(&dir, sq, &ids, &stop);
            if !stop.load(Ordering::Relaxed)
                && let Ok(mut g) = out.lock()
            {
                *g = Some(at);
                ctx.request_repaint();
            }
        });
        w.hunt.inside = Some(inside);
    }
}

/// The 3D view looking at a place found (its box): flown to when it is open, else opened there.
pub(super) fn to_solid(w: &mut Win, bb: [i32; 6]) {
    let Some(map) = w.map.as_mut() else { return };
    map.picked = None;
    let at = [(bb[0] + bb[2]) as f32 / 2.0 + 0.5, (bb[4] + bb[5]) as f32 / 2.0 + 0.5, (bb[1] + bb[3]) as f32 / 2.0 + 0.5];
    w.solid.aim = Some((map.dim.id.clone(), at));
    if w.solid.open.is_none() {
        let (x, z) = (at[0] as f64, at[2] as f64);
        map.view = View { x, z, ..map.view };
        super::view3d::open(w, Some(((x.floor() as i32) >> 4, (z.floor() as i32) >> 4)));
    }
}

/// Stops reading: what was found stays.
pub(super) fn stop(w: &Win) {
    if let Some(h) = &w.hunt.search {
        h.search.stop();
    }
}

/// Whether it is still being read.
pub(super) fn reading(w: &Win) -> bool {
    w.hunt.search.as_ref().and_then(|h| h.search.found()).is_some_and(|f| !f.done && !f.stopped)
}

/// What the plate over the map says: how much was found of what (the first block's name and how many more were looked
/// for with it), and how far the reading got (with why it is slow while the game is open).
pub(super) fn said(w: &Win) -> (String, Option<String>) {
    let Some(h) = &w.hunt.search else { return Default::default() };
    let Some(f) = h.search.found() else { return Default::default() };
    let (name, more) = (h.blocks.first().map_or("", |b| b.name.as_str()), h.blocks.len().saturating_sub(1));
    let found = found_words(name, more, f.blocks, f.chunks, end(&f));
    let part = (f.read * 100).checked_div(f.all).unwrap_or(100);
    let how = if f.stopped {
        Some(t!("blocks_view-stopped", n = part))
    } else if !f.done {
        Some(match w.live.gives_way() {
            true if w.live.open && w.server.is_some() => t!("blocks_view-reading.server", n = part),
            true => t!("blocks_view-reading.game", n = part),
            false => t!("blocks_view-reading", n = part),
        })
    } else {
        None
    };
    let more = f.more.then(|| t!("blocks_view-more", n = grouped(blocks::MOST as u64)));
    (found, match (how, more) {
        (Some(h), Some(m)) => Some(format!("{h} · {m}")),
        (h, m) => h.or(m),
    })
}

/// How far a search went.
#[derive(Clone, Copy, Debug, PartialEq)]
enum End {
    Reading,
    Stopped,
    Done,
}

fn end(f: &blocks::Found) -> End {
    if f.done {
        End::Done
    } else if f.stopped {
        End::Stopped
    } else {
        End::Reading
    }
}

/// How much of a block (and of `more` found with it) was found: so many blocks in so many chunks, none yet, none in what was
/// read before it was stopped, or none here (only once all is read).
fn found_words(name: &str, more: usize, blocks: u64, places: u64, end: End) -> String {
    match (blocks, end) {
        (0, End::Done) => t!("blocks_view-nowhere", name = name, more = more),
        (0, End::Stopped) => t!("blocks_view-none-read", name = name, more = more),
        (0, End::Reading) => t!("blocks_view-not-yet", name = name, more = more),
        (n, _) => t!("blocks_view-found", name = name, more = more, blocks = n, blocks_shown = grouped(n), places = places, places_shown = grouped(places)),
    }
}

/// Each of the blocks being found with how much of it was found, when there are several: what the plate's words say
/// on hovering (and to a screen reader).
pub(super) fn each_said(w: &Win) -> Vec<String> {
    let Some(h) = w.hunt.search.as_ref().filter(|h| h.blocks.len() > 1) else { return Vec::new() };
    let Some(f) = h.search.found() else { return Vec::new() };
    let end = end(&f);
    h.blocks.iter().zip(&f.kinds).map(|(b, &(blocks, places))| found_words(&b.name, 0, blocks, places, end)).collect()
}

/// Where a place found is (its box), and which of the blocks being found it has when there are several (`kinds`).
pub(super) fn place_said(w: &Win, bb: &[i32; 6], kinds: u64) -> String {
    let (x, z) = ((bb[0] + bb[2]).div_euclid(2), (bb[1] + bb[3]).div_euclid(2));
    let at = if bb[4] == bb[5] { t!("blocks_view-place", x = x, z = z, from = bb[4]) } else { t!("blocks_view-place.span", x = x, z = z, from = bb[4], to = bb[5]) };
    let names = w.hunt.names_of(kinds);
    if names.is_empty() { at } else { format!("{} · {at}", names.join(", ")) }
}

/// A number as the window writes it, its thousands apart ("861 374").
fn grouped(n: u64) -> String {
    crate::ui::grouped(n as usize)
}

/// The places found on the map, a dot each where it is `APART` from the others on the screen (the first read, the
/// nearest, kept; a find alone is always there); the one under the pointer in words: which of the blocks being found
/// are there (when there are several), how many and how high.
pub(super) fn draw(painter: &egui::Painter, w: &Win, rect: Rect, hover: Option<Pos2>, hovered: &mut Option<(Sign, String)>) {
    if w.tab != super::Tab::Map || find::lit_block(&w.find).is_none() {
        return;
    }
    let (Some(map), Some(h)) = (w.map.as_ref(), w.hunt.search.as_ref()) else { return };
    let Some(f) = h.search.found() else { return };
    let mut taken = Apart::default();
    let mut under: Option<(f32, &blocks::Place)> = None;
    // All the dots one mesh of squares with the dot's picture: thousands of circles would be kilobytes of triangles each,
    // every frame.
    let mut dots = egui::Mesh::with_texture(dot_picture(painter.ctx()).id());
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    for p in &f.places {
        let bb = p.bb();
        let at = to_screen(map.view, rect, (bb[0] + bb[2]) as f64 / 2.0 + 0.5, (bb[1] + bb[3]) as f64 / 2.0 + 0.5);
        if !rect.contains(at) || !taken.take(at) {
            continue;
        }
        dots.add_rect_with_uv(Rect::from_center_size(at, vec2(DOT[1], DOT[1]) * 2.0 + vec2(1.0, 1.0)), whole, Color32::WHITE);
        let d = hover.map_or(f32::INFINITY, |h| h.distance(at));
        if d < 7.0 && under.is_none_or(|u| d < u.0) {
            under = Some((d, p));
        }
    }
    painter.add(dots);
    if let Some((_, p)) = under {
        let y = p.y.map(|v| v as i32);
        let names = w.hunt.names_of(p.kinds);
        let text = match (names.is_empty(), h.blocks.first()) {
            (true, Some(b)) if p.n == 1 => t!("blocks_view-dot.one", name = &b.name, from = y[0]),
            (true, Some(b)) => t!("blocks_view-dot", name = &b.name, n = p.n, shown = grouped(p.n as u64), from = y[0], to = y[1]),
            // Several looked for: the ones here each on a line of its own, then how many and how high.
            _ => {
                let how = if p.n == 1 { t!("blocks_view-dot-of.one", from = y[0]) } else { t!("blocks_view-dot-of", n = p.n, shown = grouped(p.n as u64), from = y[0], to = y[1]) };
                names.iter().map(|n| n.to_string()).chain([how]).collect::<Vec<_>>().join("\n")
            }
        };
        *hovered = Some((Sign::Paint(FOUND), text));
    }
}

/// The dots on the screen, kept `APART`: by cells too small to hold two, each with its dot.
#[derive(Default)]
struct Apart(HashMap<(i32, i32), Pos2>);

impl Apart {
    const CELL: f32 = APART / std::f32::consts::SQRT_2;

    /// Whether a dot may be at `p`, no nearer than `APART` to one taken before: then it is taken. Those near enough are
    /// in the cells two around its own.
    fn take(&mut self, p: Pos2) -> bool {
        let c = ((p.x / Self::CELL).floor() as i32, (p.y / Self::CELL).floor() as i32);
        if self.0.contains_key(&c) {
            return false;
        }
        let near = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (c.0 + dx, c.1 + dy)));
        if near.filter_map(|k| self.0.get(&k)).any(|q| q.distance(p) < APART) {
            return false;
        }
        self.0.insert(c, p);
        true
    }
}

/// A dot's picture, made once: the colour of what was found in a dark ring, smooth at its edges, four times as sharp
/// as the screen.
fn dot_picture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::unique("blocks_view-dot");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return t;
    }
    const SHARP: f32 = 4.0;
    let n = ((DOT[1] * 2.0 + 1.0) * SHARP) as usize;
    let c = n as f32 / 2.0;
    let mut px = Vec::with_capacity(n * n * 4);
    for k in 0..n * n {
        let d = (pos2((k % n) as f32 + 0.5, (k / n) as f32 + 0.5) - pos2(c, c)).length();
        let inside = (DOT[0] * SHARP - d + 0.5).clamp(0.0, 1.0);
        let cover = (DOT[1] * SHARP - d + 0.5).clamp(0.0, 1.0);
        let [r, g, b, _] = FOUND.to_array();
        px.extend([r, g, b].map(|v| (v as f32 * inside) as u8));
        px.push(((200.0 + 55.0 * inside) * cover) as u8);
    }
    let t = ctx.load_texture("blocks_view-dot", egui::ColorImage::from_rgba_unmultiplied([n, n], &px), egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// The blocks found in the 3D square, the nearest `eye` first, as many as are framed.
pub(super) fn framed(w: &Win, eye: [f32; 3]) -> Vec<[i32; 3]> {
    if find::lit_block(&w.find).is_none() {
        return Vec::new();
    }
    let Some(all) = w.hunt.inside.as_ref().and_then(|i| i.at.lock().ok()?.clone()) else { return Vec::new() };
    let far = |b: &[i32; 3]| (0..3).map(|k| (b[k] as f32 + 0.5 - eye[k]).powi(2)).sum::<f32>();
    let mut all = all;
    if all.len() > FRAMED {
        all.select_nth_unstable_by(FRAMED, |a, b| far(a).total_cmp(&far(b)));
        all.truncate(FRAMED);
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// «нет в этом измерении» only once all is read: a search stopped with nothing found says it is not in the part read.
    #[test]
    fn stopped_is_not_nowhere() {
        crate::i18n::set("ru");
        let say = |blocks, end| found_words("Алмазная руда", 0, blocks, 1, end);
        assert_eq!(say(0, End::Reading), "Алмазная руда: пока ничего");
        assert_eq!(say(0, End::Stopped), "Алмазная руда: нет в прочитанной части");
        assert_eq!(say(0, End::Done), "Алмазная руда: нет в этом измерении");
        assert_eq!(say(3, End::Stopped), "Алмазная руда: 3 блока в 1 чанке");
        assert_eq!(found_words("Алмазная руда", 2, 0, 0, End::Stopped), "Алмазная руда и ещё\u{a0}2: нет в прочитанной части");
        let found = |done, stopped| end(&blocks::Found { done, stopped, ..Default::default() });
        assert_eq!([found(false, false), found(false, true), found(true, false)], [End::Reading, End::Stopped, End::Done]);
    }

    /// Dots thick together are kept apart, the first read of them stays, and none is far from one kept; a dot alone is
    /// always there.
    #[test]
    fn dots_kept_apart() {
        let mut a = Apart::default();
        let all: Vec<Pos2> = (0..900).map(|k| pos2((k % 30) as f32 * 1.5, (k / 30) as f32 * 1.5)).collect();
        let kept: Vec<Pos2> = all.iter().copied().filter(|&p| a.take(p)).collect();
        assert_eq!(kept[0], pos2(0.0, 0.0));
        for (i, p) in kept.iter().enumerate() {
            assert!(kept[i + 1..].iter().all(|q| p.distance(*q) >= APART), "apart");
        }
        assert!(all.iter().all(|p| kept.iter().any(|q| p.distance(*q) < APART)), "the map seen between them, no hole");
        assert!(kept.len() > 4 && kept.len() < 40, "{}", kept.len());
        assert!(a.take(pos2(500.0, 500.0)), "alone");
    }
}
