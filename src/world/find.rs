//! The world window's finding (`world/mod.rs`): one field over the map (Ctrl+F) for all there is in the world. Empty and
//! with the keys, it shows a short overview: a section for each group with how many are in it (the players, the
//! marks, the structures, the biomes; the monster spawners a line), the players' open, the rest opening on a click
//! (the structures' by where they come from: the game's, each mod's); words open the sections with what they find, and "120 −340" goes to that place (NN/g:
//! suggestions with their group apart, everywhere by default; Apple's maps: finding is filtering by kinds). A player,
//! a mark or a place: the map goes there. A kind of structure, one of its variants, a biome or the spawners: all of
//! them lit (`lit` for `world/layers.rs`, `lit_biome` for the map's picture) and the map at the one nearest the
//! player; a plate over the map (`over_map`) goes to the nearest and the next and puts the light out.
//!
//! Structures are kinds, not ids (`world/kinds.rs`): a kind is one line that opens on its variants. The lists beside
//! the map (`structures_list`) show the same.

use super::layers::{Sign, has_legend, sign};
use super::map::{plate, to_screen};
use super::kinds::{Files, GAME_BIOMES, KindOf, Source, Variant, Words, fold, group, labels, read_files};
use crate::matching::{self, Ask, Query, Whose, ask};
use super::hint::{Gate, Hint};
use super::owners::Owners;
use super::mob::ride::{self, Order};
use super::{owners_view, ride_view};
use super::things::{self, Found, Lot, Of};
use super::{Tab, View, Win, biome_name, dim_name, mark_text, side, things_view};
use crate::ui::icons::Icon;
use crate::world::marks::Kind;
use crate::world::cut::{self, Area};
use crate::ui::*;
use eframe::egui::{self, Color32, Key, Rect, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

/// What finding lit on the map.
#[derive(Clone, Debug, PartialEq)]
enum Lit {
    Kind(String, String, Vec<u16>), // a kind of structure or one variant of it: its key, its name, its ids
    Biome(u8),                      // a biome, by `Area::biome`
    Spawners,                       // the monster spawners (their layer is on while they are lit)
    Lot(Box<Lot>),                  // a thing, an offer, a kind of mob, with all its places
    Blocks(u32),                    // blocks all over the world, by the number of their search (`blocks_view`)
}

/// One place of what is lit: where the map goes (its middle), a structure's box, the zoom it is seen at, and the blocks
/// found there (`blocks_view`: a bit for each kind).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: f64,
    z: f64,
    bb: Option<[i32; 6]>,
    near: f64, // screen points per block at least
    kinds: u64,
}

/// Where the plate's buttons go: to the nearest place, to the next one (a little further), to the one before.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    Nearest,
    Next,
    Back,
}

/// The groups of the list, in its order (the structures' sections come by source inside theirs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Place,
    Players,
    Marks,
    Things,
    Traders,
    Mobs,
    Structures,
    Spawners,
    Biomes,
    Blocks,
}

impl Group {
    const ALL: [Group; 10] = [Group::Place, Group::Players, Group::Marks, Group::Things, Group::Traders, Group::Mobs, Group::Structures, Group::Spawners, Group::Biomes, Group::Blocks];
}

/// No more blocks are listed than this: the words are to say which.
const BLOCK_ROWS: usize = 40;

/// What a line of the list does.
#[derive(Clone, Debug, PartialEq)]
enum Pick {
    Place(i32, i32),                // goes to the block typed
    Player(usize),                  // goes to a player (in `Layer::players`)
    Mark(usize),                    // goes to a mark (in `Layer::marks`)
    Kind(String, String, Vec<u16>), // lights a kind of structure or a variant: its key, its name, its ids
    Biome(u8),                      // lights a biome
    Spawners,                       // lights the monster spawners
    Block(String),                  // finds a block all over the world (`blocks_view`), by its id
    Lot(Group, usize),              // lights a lot (of `Find::found`)
    At(Group, usize, usize),        // goes to one of its places
    More(String),                   // tells more of them
    Coming(usize),                  // lists what is ahead, by this one of it
    All,                            // `@` goes: what it kept out is shown too
    Order(String, Order, ride::Kind),     // puts the places of a lot of mobs one rides in this order (its key)
    Loot,                           // asks to be told what containers nobody opened yet hold (`world/hint.rs`)
}

/// A line of the list under the field: a section's title (it opens and closes), or a thing to find in one, or a
/// variant of a structure under its kind.
#[derive(Clone, Debug)]
struct Row {
    group: Group,
    text: String,                 // what it says
    name: String,                 // what the words typed are looked for in
    own: bool,                    // the game's own (not a mod's): before the mods' in its group
    depth: u8,                    // 0 a section's title (or a line of its own), 1 in a section, 2 a variant
    fold: Option<(String, bool)>, // it opens and closes: its key, and whether it is open
    count: Option<usize>,         // a section's title: how many lines are in it, grey at the right
    right: Option<String>,        // or words there
    tip: Option<String>,          // said on hovering (a name made from the id)
    pick: Option<Pick>,           // what a click or Enter does (none: a section's title opens and closes)
    rank: u8,                     // how well the words find it itself (`fit`, 0 best); 9: a title, or a kind only one
                                  // of whose variants they find. New words: Enter takes the best
    from: Option<usize>,          // whom it comes from (`Owners`, for `@`); none: nobody's (a player, a mark)
    aside: bool,                  // not what the words found (the containers nobody opened): never Enter's best line
}

impl Row {
    fn item(group: Group, text: String, name: String, own: bool, pick: Pick) -> Row {
        Row { group, text, name, own, depth: 1, fold: None, count: None, right: None, tip: None, pick: Some(pick), rank: 0, from: None, aside: false }
    }

    /// A line that only tells (a title, a "more").
    fn told(group: Group, text: String, depth: u8) -> Row {
        Row { depth, pick: None, rank: 9, ..Row::item(group, text, String::new(), true, Pick::All) }
    }
}

/// What is being found, while the window is open.
#[derive(Default)]
pub(super) struct Find {
    text: String,           // the words typed
    open: bool,             // the list under the field is shown
    row: usize,             // the line the arrows chose: Enter takes it
    moved: bool,            // the arrows moved it: the list scrolls to it
    by_hand: bool,          // the arrows chose it: it is not chosen anew as more is found
    scroll: (f32, f32),     // the list's scroll and how high its part in sight is (the frame before)
    below: f32,             // how high the lines under the list are, with the plate's frame (the frame before)
    width: f32,             // the field's row: the list is as wide
    rows: Vec<Row>,         // the list, made again when what it shows changes (`rows_for`)
    folds: HashSet<String>, // the list's sections and kinds opened or closed by hand (against how they start)
    typed_folds: (String, HashSet<String>), // the same while words are typed, for those words (with words, all start open)
    side: HashSet<String>,  // the same beside the map
    turned: u32,            // a section or kind opened or closed: the list is made again
    lit: Option<Lit>,       // what is lit on the map
    count: usize,           // how many of it there are (structures, a biome's chunks, spawners)
    counted: Option<Known>, // what was known when that was counted
    from: (f64, f64),       // where "nearest" counts from: the player in this dimension, else the map's middle
    spots: Vec<Spot>,       // the places of what is lit, nearest first
    read: Known,            // what was known when the spots were found: more read, found again
    at: usize,              // the spot the map went to
    away: bool,             // another tab is shown: nothing is lit there
    drawn: Option<u8>,      // the biome the map's picture was last made with
    pub(super) layer: Option<(bool, bool)>, // the structures' and spawners' layers before the spawners were lit (put back after)
    kinds: Vec<KindOf>,     // the kinds of structures known (`kinds_of`), made again as `kinds_for` changes
    kinds_for: Option<(Seen, &'static str, bool)>, // the regions and structures known (`seen`), the language, the files read
    keep: bool, // a section of the list opened (a click or Enter): the keys go back to the field next frame
    rows_for: Option<(String, Seen, &'static str, u32, u32, bool, u32)>, // the words, `seen`, the language, `turned`, `Things::seen`, `picking`
                                   // and the blocks known (`Hunt::made`) of the list
    picking: bool,                 // the mods to tick are open (`owners_view::ticks`): what each would add is counted, as with `@`
    pub(super) owners: Owners,     // whom what is found comes from, and how much of each (for `@`)
    suggest: crate::ui::suggest::Suggest, // the mods offered after `@`
    stops: Vec<egui::Id>,          // the crosses of the chips under the field: the list stays open while they have the keys
    files: Option<Arc<Mutex<Option<Files>>>>, // the mods' and datapacks' words for their structures, read in the background
    kinds_at: f64,                            // when the kinds were last made
    labels: HashMap<u16, (String, String, String)>, // each structure's name on the map, in words, and what else (`labels`)
    found: Found,                  // the things, traders and mobs of the list
    pub(super) before: Option<(Option<i32>, Option<i32>)>, // the map's height cut before a lot's place was shown (put back
                                   // after), and the one it was given: another by now is one's own choice
    told: HashMap<String, usize>,  // how many places of a lot are told, where more were asked for
    over: Option<(Group, usize, Option<usize>)>, // the lot (and its place) the pointer or the arrows are on: told beside the list
    looked: f64,                   // since when
    asked: String,                 // the words the lot lit was found by
    orders: HashMap<String, Order>, // how the places of a lot of mobs one rides are put, by its key, while the world is open
    said: String,                  // where the last step of a plate went, for a screen reader (the focus stays on the button)
    refound: f64,                  // when the places of blocks still being found were last put in order
}

impl Find {
    /// Which of the places of the lot lit is the one gone to.
    pub(super) fn at(&self) -> usize {
        self.at
    }

    /// The words the lot lit was found by.
    pub(super) fn asked(&self) -> &str {
        &self.asked
    }

    /// Another of the places of the lot lit is the one gone to.
    pub(super) fn set_at(&mut self, at: usize) {
        self.at = at;
    }

    /// Whether the list under the field is shown.
    pub(super) fn is_open(&self) -> bool {
        self.open
    }

    /// Another dimension is shown: what was found was this one's, but for things and mobs, found in all of them. The mods'
    /// words stay (they are the game folder's), and so do the layers the spawners lit turned on (put back once nothing
    /// is lit: `lit_now`) and the order of the places of mobs one rides (kept while the world is open).
    pub(super) fn new_dim(&mut self) {
        let lot = if matches!(self.lit, Some(Lit::Lot(_))) { self.lit.take() } else { None };
        *self = Find {
            files: self.files.take(),
            at: if lot.is_some() { self.at } else { 0 },
            lit: lot,
            asked: std::mem::take(&mut self.asked),
            layer: self.layer.take(),
            orders: std::mem::take(&mut self.orders),
            ..Default::default()
        };
    }
}

/// The field's id: Ctrl+F puts the keys there.
fn field() -> egui::Id {
    egui::Id::unique("world-find")
}

/// Ctrl+F on the map: to the field.
pub(super) fn focus(ctx: &egui::Context) {
    ctx.memory_mut(|m| m.request_focus(field()));
}

/// The funnel at the end of the field (`owners_view::funnel`).
fn funnel() -> egui::Id {
    field().with("funnel")
}

/// Esc over the field, before it lets the keys go (`leave`): what is open there closes, the mods offered after `@` or the
/// mods to tick (then the keys go back to the funnel). True: something closed.
pub(super) fn shut(ctx: &egui::Context, f: &mut Find) -> bool {
    if f.suggest.is_open() {
        f.suggest.shut();
        return true;
    }
    if f.picking {
        f.picking = false;
        ctx.memory_mut(|m| m.request_focus(funnel()));
        return true;
    }
    false
}

/// Esc while the field has the keys: they leave it (and the list closes). True: it had them.
pub(super) fn leave(ctx: &egui::Context) -> bool {
    let had = ctx.memory(|m| m.has_focus(field()));
    if had {
        ctx.memory_mut(|m| m.surrender_focus(field()));
    }
    had
}

/// Esc on the map: what was found goes (the words typed, what is lit). True: there was something.
pub(super) fn escape(f: &mut Find) -> bool {
    let had = !f.text.is_empty() || f.lit.is_some() || f.open;
    f.text.clear();
    (f.open, f.row, f.picking) = (false, 0, false);
    put_out(f);
    had
}

/// Whether a structure (`kind` numbered as `Colors::structures`, its box) is lit on the map: Some(true) lit,
/// Some(false) another kind is lit and this one fades, None nothing is lit.
pub(super) fn lit(f: &Find, kind: u16, _bb: &[i32; 6]) -> Option<bool> {
    match &f.lit {
        Some(Lit::Kind(_, _, ids)) if !f.away => Some(ids.contains(&kind)),
        Some(Lit::Lot(_) | Lit::Blocks(..)) if !f.away => Some(false),
        _ => None,
    }
}

/// The biome lit on the map (by `Area::biome`): the rest of the map fades. None: nothing lit.
pub(super) fn lit_biome(f: &Find) -> Option<u8> {
    match f.lit {
        Some(Lit::Biome(b)) if !f.away => Some(b),
        _ => None,
    }
}

/// The field over the map, by «Слои», as wide as the row (`row` wide at most) leaves it, between 140 and 280 points.
/// While it has the keys, the up and down arrows choose a line of the list and Enter takes it (the map's own keys
/// wait: `map::keys`).
pub(super) fn search_box(ui: &mut egui::Ui, w: &mut Win, row: f32) {
    let id = field();
    if std::mem::take(&mut w.find.keep) {
        // Asked for before the field: asked for after it, in the frame of the click that took it away, the focus was
        // gone by the next frame, the list closed, and the next click went to a chunk under it.
        ui.memory_mut(|m| m.request_focus(id));
    }
    let had = ui.memory(|m| m.has_focus(id));
    // The mods offered after `@` take the arrows, Enter, Tab and Esc first.
    let wrote = w.find.suggest.keys(ui, id, &mut w.find.text, true);
    if had {
        let (up, down) = ui.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, Key::ArrowDown)));
        let n = w.find.rows.len();
        if n > 0 && (up || down) {
            w.find.row = if down { (w.find.row + 1).min(n - 1) } else { w.find.row.saturating_sub(1) };
            (w.find.moved, w.find.by_hand) = (true, true);
        }
        // Ctrl+Enter ticks the block the arrows chose, the keys staying here (taken before the field: Enter would let
        // them go).
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Enter))
            && let Some(Some(Pick::Block(id))) = w.find.rows.get(w.find.row).map(|r| r.pick.clone())
        {
            super::blocks_view::flip(w, &id);
        }
    }
    crate::ui::icons::show(ui, Icon::Search, 18.0, ui.visuals().text_color());
    let width = (row - ui.min_rect().width() - ui.spacing().item_spacing.x).clamp(140.0, 280.0);
    // The funnel lies in the field's right end: the words stop short of it. `@mod` and `-word` are lit.
    let kept = w.find.owners.kept(&w.find.text);
    let pad = ui.spacing().button_padding;
    let room = owners_view::funnel_width(ui, &kept) + 6.0;
    let margin = egui::Margin { left: pad.x as i8, right: (pad.x + room) as i8, top: pad.y as i8, bottom: pad.y as i8 };
    let mut lit = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| crate::ui::suggest::lit(ui, text.as_str());
    let edit = egui::TextEdit::singleline(&mut w.find.text).hint_text(t!("world_find-search")).desired_width(width).min_size(vec2(0.0, 30.0)).margin(margin).layouter(&mut lit);
    let out = w.find.suggest.field(ui, id, edit, true);
    let r = out.response.response.clone();
    crate::ui::name_for_reader(&r, || t!("world_find-search")); // the grey words go once one types
    let tap = owners_view::funnel(ui, funnel(), r.rect, &kept, &w.find.owners, &w.things.icons, w.find.picking);
    if tap.clicked() {
        w.find.picking = !w.find.picking;
        w.find.open = true;
    }
    w.find.open |= had || r.has_focus();
    w.find.width = ui.min_rect().width();
    if w.find.open {
        // Made again only when the words, the regions known, the language or what is open change (not each frame).
        refresh_kinds(w, ui.ctx());
        // What the containers hold is read once there is a word to look for in them.
        let words = words_enough(&w.find.text) || w.find.picking;
        things::want(w, words);
        if words {
            super::foresee::want(w);
            super::blocks_view::want(w, ui.ctx());
        }
        things::prepare(w);
        let key = (w.find.text.clone(), seen(w), crate::i18n::current(), w.find.turned, w.things.seen, w.find.picking, w.hunt.made);
        let anew = w.find.rows_for.as_ref() != Some(&key);
        if anew {
            // What is told beside the list and the line chosen by hand stay, wherever they are now.
            let same = w.find.rows_for.as_ref().is_some_and(|k| k.0 == key.0);
            let told = w.find.over.filter(|_| same).and_then(|(g, l, s)| Some((g, lots(&w.find.found, g).get(l)?.key.clone(), s)));
            let line = w.find.rows.get(w.find.row).map(|r| (r.group, r.depth, r.text.clone(), r.right.clone()));
            (w.find.rows, w.find.found, w.find.owners) = rows(w);
            w.find.rows_for = Some(key);
            w.find.over = told.and_then(|(g, key, s)| {
                let l = lots(&w.find.found, g).iter().position(|l| l.key == key)?;
                Some((g, l, s.filter(|s| *s < lots(&w.find.found, g)[l].spots.len())))
            });
            if same
                && w.find.by_hand
                && let Some(k) = w.find.rows.iter().position(|r| line.as_ref().is_some_and(|l| (&l.0, &l.1, &l.2, &l.3) == (&r.group, &r.depth, &r.text, &r.right)))
            {
                w.find.row = k;
            }
        }
        w.find.by_hand &= !r.changed() && !wrote;
        if r.changed() || wrote || (anew && !w.find.by_hand && !w.find.text.trim().is_empty()) {
            (w.find.row, w.find.moved) = (best(&w.find.rows).unwrap_or(0), true);
        }
        w.find.row = w.find.row.min(w.find.rows.len().saturating_sub(1));
    }
    // After `@`: the mods something found would come from, to write in.
    if let Some(typed) = w.find.suggest.typed(&out, &w.find.text) {
        let (ks, offers) = owners_view::offers(&w.find.owners, &typed);
        let (owners, icons) = (&w.find.owners, &w.things.icons);
        w.find.suggest.list(ui, &out, id, &mut w.find.text, &offers, true, |p, rect, k| owners_view::paint(p, rect, icons, &owners.list[ks[k]]));
    }
    // The mods to tick, beside the list.
    if w.find.picking
        && let Some(text) = owners_view::ticks(ui, pos2(r.rect.right() + 14.0, r.rect.bottom() + 4.0), &w.find.text, &w.find.owners, &w.things.icons, &mut w.find.picking, &tap)
    {
        w.find.text = text;
    }
    if r.lost_focus()
        && ui.input(|i| i.key_pressed(Key::Enter))
        && let Some(row) = chosen_row(&w.find).and_then(|k| w.find.rows.get(k)).cloned()
    {
        match (row.pick, row.fold) {
            (Some(Pick::More(key)), _) => tell_more(w, &key),
            (Some(Pick::Order(key, now, kind)), _) => pick(w, Pick::Order(key, now.next(kind), kind)),
            (Some(p), _) => pick(w, p),
            (None, Some((key, _))) => {
                w.find.turn(&key);
                w.find.keep = true; // a section opened: the keys stay in the field
            }
            (None, None) => {}
        }
    }
}

/// The line new words find best, for Enter: not a section's title, not a kind only one of whose variants they find, not a
/// line aside (the containers nobody opened would be asked about by an Enter on words that find nothing). Of two as good,
/// a thing before a variant of one ("равнин": the plains, not the village of the plains).
fn best(rows: &[Row]) -> Option<usize> {
    rows.iter().enumerate().filter(|(_, r)| r.pick.is_some() && !r.aside).min_by_key(|(i, r)| (r.rank, r.depth >= 3, *i)).map(|(i, _)| i)
}

/// The line chosen, that Enter takes: a line aside only once the arrows went to it.
fn chosen_row(f: &Find) -> Option<usize> {
    f.rows.get(f.row).filter(|r| !r.aside || f.by_hand).map(|_| f.row)
}

/// Whether the words found nothing: no lines, or only those aside.
fn found_nothing(rows: &[Row]) -> bool {
    rows.iter().all(|r| r.aside)
}

/// Under the field while it has the keys: the sections and what is in the open ones (or what the words typed find).
/// A click on a line takes it; on a section's title or a kind's arrow it opens or closes.
pub(super) fn results(ui: &mut egui::Ui, w: &mut Win) {
    if !w.find.open {
        return;
    }
    // Enter just opened a section; or the keys are on the funnel, the mods to tick, a chip's cross.
    let on = ui.memory(|m| m.focused());
    let focused = on == Some(field()) || w.find.keep || w.find.picking || on.is_some_and(|f| f == funnel() || w.find.stops.contains(&f));
    let width = w.find.width.max(360.0);
    let mut chosen = None;
    let mut hovered = None;
    ui.add_space(2.0);
    let (text, stops) = owners_view::chips(ui, &w.find.text, &w.find.owners, &w.things.icons);
    w.find.stops = stops;
    if w.find.text.trim().is_empty() {
        hint(ui, &t!("world_find-tip"));
        hint(ui, &t!("world_find-at-tip"));
    }
    let nothing = w.find.rows.iter().all(|r| r.pick == Some(Pick::All) || r.aside);
    let missing = owners_view::missing(&w.find.text, &w.find.owners, nothing);
    let mut unfilter = false;
    if let Some(say) = &missing {
        ui.label(say);
        let b = ui.button(t!("world_find-unfilter"));
        w.find.stops.push(b.id);
        unfilter = b.clicked();
    } else if found_nothing(&w.find.rows) {
        ui.label(t!("world_find-none"));
        hint(ui, &t!("world_find-none.text"));
    }
    if !w.find.rows.is_empty() {
        // Only the lines in sight are laid out: a line's words are kept by egui as long as they are drawn.
        // No lower than the map's line at the bottom (`map::controls` says where): on a low map it ran over it.
        let floor = ui.ctx().data(|d| d.get_temp::<f32>(egui::Id::unique("world-find-floor"))).unwrap_or(f32::INFINITY);
        let height = (ui.ctx().content_rect().height() * 0.55).clamp(200.0, 560.0).min((floor - ui.cursor().top() - w.find.below).max(LINE));
        let mut scroll = egui::ScrollArea::vertical().id_salt("world-find-list").max_height(height).min_scrolled_height(LINE);
        if w.find.moved {
            // The line the arrows chose stays in sight.
            let (top, (offset, seen)) = (w.find.row as f32 * LINE, w.find.scroll);
            if top < offset {
                scroll = scroll.vertical_scroll_offset(top);
            } else if top + LINE > offset + seen {
                scroll = scroll.vertical_scroll_offset(top + LINE - seen);
            }
        }
        let find = &w.find;
        let win: &Win = w;
        let now = chosen_row(find);
        let out = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                scroll.show_rows(ui, LINE, find.rows.len(), |ui, range| {
                    ui.set_width(width);
                    for k in range {
                        let r = &find.rows[k];
                        let (hit, over) = line(ui, win, r, now == Some(k), k > 0 && r.depth == 0);
                        chosen = hit.or(chosen.take());
                        if over {
                            hovered = Some(k);
                        }
                    }
                })
            })
            .inner;
        w.find.scroll = (out.state.clamped_offset().y, out.inner_rect.height());
    }
    let foot = ui.min_rect().bottom();
    let (go, stops) = tick_bar(ui, w);
    w.find.stops.extend(stops);
    if focused {
        say_line(ui, w);
    }
    if go {
        // The words go once the blocks are found (`blocks_view::start`): «Не надо» to the question leaves them.
        hide(&mut w.find);
        super::blocks_view::pick_ticked(w);
        return;
    }
    if let Some((done, all)) = things::reading(w) {
        hint(ui, &t!("world_find-things-reading", n = done * 100 / all.max(1)));
    } else if w.things.census.full {
        hint(ui, &t!("world_find-things-full"));
    } else if w.map.as_ref().is_some_and(|m| m.areas.len() < m.present.len()) {
        hint(ui, &t!("world_find-reading"));
    }
    let below = ui.min_rect().bottom() - foot + 6.0;
    if (below - w.find.below).abs() > 0.5 {
        w.find.below = below;
        ui.ctx().request_repaint();
    }
    // What the pointer is on, else the arrows, is told beside the list.
    let on = hovered.or(chosen_row(&w.find)).and_then(|k| w.find.rows.get(k)).and_then(|r| match r.pick {
        Some(Pick::Lot(g, l)) => Some((g, l, None)),
        Some(Pick::At(g, l, s)) => Some((g, l, Some(s))),
        _ => None,
    });
    // The card beside stays while the pointer goes to it, over the lines between.
    let to_card = hovered.is_none() && w.find.over.is_some() && things_view::over_card(ui);
    if !to_card && w.find.over != on {
        (w.find.over, w.find.looked) = (on, ui.input(|i| i.time));
    }
    w.find.moved = false;
    // A chip's cross or «Убрать фильтр»: new words, and the keys back to the field.
    if let Some(text) = text.or(unfilter.then(|| matching::without_mods(&w.find.text))) {
        w.find.text = text;
        w.find.keep = true;
    }
    match chosen {
        Some(Click::Pick(Pick::More(key))) => tell_more(w, &key),
        Some(Click::Pick(p)) => pick(w, p),
        Some(Click::Turn(key)) => {
            w.find.turn(&key);
            w.find.keep = true; // the list stays: the keys go back to the field
        }
        Some(Click::Tick(id)) => {
            super::blocks_view::flip(w, &id);
            w.find.keep = true;
        }
        None if !focused && !things_view::on_card(ui) => w.find.open = false, // the keys went elsewhere: a click on the map, Esc, Tab
        None => {}
    }
}

/// Whether there is a line of ticks under the list, of `shown` blocks shown and `ticked` ticked; Some(true): with
/// «Выбрать все» on it. That ticks the blocks shown: it is there only over two of them or more, where it does something
/// (ticked ones may be under other words, and «Выбрано», «Искать выбранные», «Снять выбор» are for them).
fn tick_line(shown: usize, ticked: usize, fair: bool) -> Option<bool> {
    (!fair && (shown > 1 || ticked > 0)).then_some(shown > 1)
}

/// Under the list, while it shows blocks to find (two or more) or some are ticked: «Выбрать все» (the blocks shown, when
/// there are two or more), how many are ticked (their names on hovering), finding them together, taking the ticks off —
/// as over the lists of mods. With none ticked, what the ticks are for. Whether to find them; the stops of Tab it has (the
/// list stays open on them).
fn tick_bar(ui: &mut egui::Ui, w: &mut Win) -> (bool, Vec<egui::Id>) {
    let shown: Vec<String> = w.find.rows.iter().filter_map(|r| if let Some(Pick::Block(id)) = &r.pick { Some(id.clone()) } else { None }).collect();
    let Some(with_all) = tick_line(shown.len(), w.hunt.ticked.len(), w.fair.on) else { return (false, Vec::new()) };
    let (mut go, mut stops) = (false, Vec::new());
    ui.add_space(2.0);
    ui.painter().hline(ui.min_rect().x_range(), ui.cursor().top(), ui.visuals().widgets.noninteractive.bg_stroke);
    ui.add_space(4.0);
    // In a low window (big text) the list has no line to spare for what the ticks are for: it is in the tick's tip.
    let low = ui.ctx().content_rect().height() < 480.0;
    let hint = t!("world_find-blocks-hint", keys = shortcut(egui::Modifiers::COMMAND, Key::Enter));
    // Wraps in a narrow window and a long language, as over the lists of mods.
    ui.horizontal_wrapped(|ui| {
        ui.set_max_width(w.find.width.max(360.0));
        if with_all {
            let mut all = shown.iter().all(|id| w.hunt.is_ticked(id));
            let t = crate::ui::tick(ui, &mut all, t!("common-bulk-all"));
            let t = if low { t.tip(hint.as_str()) } else { t };
            stops.push(t.id);
            if t.changed() {
                super::blocks_view::tick_all(w, &shown, all);
                w.find.keep = true;
            }
        }
        let n = w.hunt.ticked.len();
        if n == 0 {
            if !low || !with_all {
                ui.add(egui::Label::new(egui::RichText::new(&hint).weak()).wrap());
            }
            return;
        }
        let names = w.hunt.ticked_names().join("\n");
        let picked = ui.label(egui::RichText::new(t!("common-bulk-picked", n = n)).strong());
        crate::ui::name_for_reader(&picked, || format!("{}: {}", t!("common-bulk-picked", n = n), names.replace('\n', ", ")));
        picked.on_hover_text(names);
        let find = egui::Button::new((crate::ui::icons::atom(Icon::Search, 15.0), t!("world_find-blocks-find", n = n)));
        let find = ui.add(find).tip(t!("world_find-blocks-find.tip"));
        stops.push(find.id);
        go = find.clicked();
        let clear = ui.button(t!("common-bulk-clear"));
        stops.push(clear.id);
        if clear.clicked() {
            w.hunt.ticked.clear();
            w.find.keep = true;
        }
        if n >= super::blocks::KINDS {
            ui.label(egui::RichText::new(t!("world_find-blocks-most", n = super::blocks::KINDS)).weak());
        }
    });
    (go, stops)
}

/// The line the arrows chose, said by a screen reader as they choose (the keys stay in the field, a line never has the
/// focus); a block's with whether it is ticked and how many are.
fn say_line(ui: &mut egui::Ui, w: &Win) {
    if !crate::ui::reader(ui) {
        return;
    }
    let Some(r) = chosen_row(&w.find).and_then(|k| w.find.rows.get(k)) else { return };
    let words = match &r.pick {
        Some(Pick::Block(id)) => t!("world_find-said-block", name = r.text.as_str(), on = if w.hunt.is_ticked(id) { "yes" } else { "no" }, n = w.hunt.ticked.len()),
        _ => [Some(r.text.clone()), r.right.clone(), r.count.map(|n| n.to_string())].into_iter().flatten().collect::<Vec<_>>().join(", "),
    };
    let (_, said) = ui.allocate_exact_size(egui::Vec2::ZERO, egui::Sense::hover());
    said.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, &words));
    said.ctx.accesskit_node_builder(said.id, |n| n.set_live(egui::accesskit::Live::Polite));
}

/// More of a lot's places are told.
fn tell_more(w: &mut Win, key: &str) {
    *w.find.told.entry(key.to_string()).or_insert(TOLD) += TOLD * 3;
    w.find.turned += 1;
    w.find.keep = true;
}

/// How many places of a lot are told at first.
const TOLD: usize = 8;

/// Whether there are letters enough to look for things by: two, or one of those that are whole words, or `@` (all a mod's
/// things are asked for); a place is no words.
fn words_enough(text: &str) -> bool {
    let n = text.trim().chars().count();
    (n >= 2 || text.chars().any(|c| c as u32 >= 0x2E80 || c == '@')) && place(text).is_none()
}

/// The lot (and the place of it) the card beside the list tells of, and since when.
pub(super) fn over(f: &Find) -> Option<(&Lot, Option<usize>, f64)> {
    let (g, l, s) = f.over.filter(|_| f.open)?;
    Some((lots(&f.found, g).get(l)?, s, f.looked))
}

fn lots(f: &Found, g: Group) -> &[Lot] {
    match g {
        Group::Things => &f.things,
        Group::Traders => &f.traders,
        _ => &f.mobs,
    }
}

/// The lot lit on the map, and which of its places one went to.
pub(super) fn lit_lot(f: &Find) -> Option<(&Lot, usize)> {
    match &f.lit {
        Some(Lit::Lot(l)) if !f.away => Some((l, f.at)),
        _ => None,
    }
}

/// The lot lit, to be told where its places are now.
pub(super) fn take_lot(f: &mut Find) -> Option<Box<Lot>> {
    match f.lit.take() {
        Some(Lit::Lot(l)) => Some(l),
        other => {
            f.lit = other;
            None
        }
    }
}

pub(super) fn give_lot(f: &mut Find, l: Box<Lot>) {
    f.lit = Some(Lit::Lot(l));
}

/// Lights a lot, and goes to one of its places.
pub(super) fn light_lot(w: &mut Win, lot: Lot, at: usize) {
    w.find.asked = std::mem::take(&mut w.find.text);
    close(w);
    w.find.at = at;
    light(w, Lit::Lot(Box::new(lot)));
}

#[cfg(test)]
pub(super) fn type_words(w: &mut Win, text: &str) {
    w.find.text = text.to_string();
}

/// A lot of mobs one rides in the order chosen for it (`ride_view::sort`): a lot found again as the world is read
/// keeps it.
pub(super) fn order_lot(w: &Win, lot: &mut Lot) {
    ride_view::sort(w, std::slice::from_mut(lot), &w.find.orders);
}

/// An order chosen for the lot `key`, as its chip chooses it (`pick`).
#[cfg(test)]
pub(super) fn choose_order(w: &mut Win, key: &str, o: Order) {
    w.find.orders.insert(key.to_string(), o);
}

/// To another of the places of the lot lit; a screen reader is told where (and that it went round, past the last or the
/// first).
pub(super) fn to_spot(w: &mut Win, at: usize) {
    let (was, n) = (w.find.at, lit_lot(&w.find).map_or(0, |(l, _)| l.spots.len()));
    w.find.at = at;
    let round = match (n > 1, was, at) {
        (true, was, 0) if was + 1 == n => "ahead",
        (true, 0, at) if at + 1 == n => "back",
        _ => "no",
    };
    w.find.said = said_now(w, round);
    go_spot(w);
}

/// The list closes, the words typed go.
pub(super) fn close(w: &mut Win) {
    w.find.text.clear();
    hide(&mut w.find);
}

/// The list closes, the words typed stay.
fn hide(f: &mut Find) {
    (f.open, f.row, f.over) = (false, 0, None);
}

/// What a click on a line asks.
enum Click {
    Pick(Pick),
    Turn(String), // open or close this section or kind
    Tick(String), // tick a block, or take its tick off (by its id)
}

impl Find {
    /// Words typed, or the mods to tick open: the list shows what they find, its sections open.
    fn typed(&self) -> bool {
        !self.text.trim().is_empty() || self.picking
    }

    /// Whether a section or kind was opened or closed by hand, against how it starts. With words typed only what was
    /// turned for these very words counts: new words show all they find open again. Spaces at the ends are not words:
    /// the finding goes without them, and so do the folds.
    fn turned(&self, key: &str) -> bool {
        if self.typed() { self.typed_folds.0 == self.text.trim() && self.typed_folds.1.contains(key) } else { self.folds.contains(key) }
    }

    /// A click or Enter on the title of a section or kind: it opens or closes, and the list is made again.
    fn turn(&mut self, key: &str) {
        if self.typed() {
            if self.typed_folds.0 != self.text.trim() {
                self.typed_folds = (self.text.trim().to_string(), HashSet::new());
            }
            turn(&mut self.typed_folds.1, key);
        } else {
            turn(&mut self.folds, key);
        }
        self.turned += 1;
    }
}

/// Opens what is closed and closes what is open: `folds` keeps what was turned against how it starts.
fn turn(folds: &mut HashSet<String>, key: &str) {
    if !folds.remove(key) {
        folds.insert(key.to_string());
    }
}

/// The height of a line of the list.
const LINE: f32 = 30.0;

/// One line of the list: a section's title with its arrow and how many are in it; a thing with its sign as beside
/// the map (a kind of structure with an arrow when it has variants); a variant further in. A thin line over each
/// section but the first.
fn line(ui: &mut egui::Ui, w: &Win, r: &Row, chosen: bool, apart: bool) -> (Option<Click>, bool) {
    let h = LINE;
    // Clicked, not reached by Tab: the field's arrows choose a line, and Tab goes on to the map's other controls (the
    // list closes once the field lets the keys go, and a line with the focus would take the focus away with it).
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), egui::Sense::CLICK);
    let v = ui.visuals().clone();
    if apart {
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, v.widgets.noninteractive.bg_stroke);
    }
    if chosen {
        ui.painter().rect_filled(rect, 6.0, chosen_fill(&v));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 6.0, v.widgets.hovered.weak_bg_fill);
    }
    if let Some(Pick::Order(key, now, kind)) = &r.pick {
        let way = ride_view::order_line(ui, rect, rect.left() + 22.0 + 16.0 * r.depth as f32, *kind, *now, &resp);
        return (way.map(|o| Click::Pick(Pick::Order(key.clone(), o, *kind))), resp.hovered());
    }
    // Each level further in by an arrow's room: a section, what is in it (a structures' source), a kind, a variant.
    let x = rect.left() + 4.0 + 16.0 * r.depth as f32;
    let arrow = Rect::from_min_size(pos2(x, rect.top()), vec2(16.0, h));
    if let Some((_, open)) = &r.fold {
        let color = if r.depth == 0 { v.text_color() } else { v.weak_text_color() };
        fold_arrow(ui.painter(), Rect::from_center_size(arrow.center(), vec2(10.0, 10.0)), *open, color);
    }
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut left = x + 18.0;
    // A block's tick, where the others have their sign: a click on it ticks the block (to find several at once), one on
    // its words finds it alone.
    let tick_zone = matches!(r.pick, Some(Pick::Block(_))).then(|| Rect::from_min_size(pos2(left - 4.0, rect.top()), vec2(30.0, h)));
    let on_tick = |p: Option<egui::Pos2>| tick_zone.zip(p).is_some_and(|(z, p)| z.contains(p));
    if r.pick.is_some() && r.depth < 3 {
        // A thing's sign, as beside the map.
        let mut signs = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(left, rect.top()), vec2(22.0, h))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let icon = match &r.pick {
            Some(Pick::Player(i)) => {
                sign(&mut signs, Sign::player(w.layer.players.get(*i).map_or("", |p| p.name.as_str())));
                None
            }
            Some(Pick::Biome(b)) => {
                // The biome's colour on the map, ringed: a snowy biome's white is seen on the light theme too.
                let color = w.map.as_ref().and_then(|m| m.biome_colors.get(*b as usize).copied()).unwrap_or(Color32::GRAY);
                let (dot, _) = signs.allocate_exact_size(vec2(12.0, h), egui::Sense::hover());
                signs.painter().circle(dot.center(), 4.5, color, egui::Stroke::new(1.0, v.weak_text_color()));
                None
            }
            Some(Pick::Mark(_)) => Some(Icon::Pin),
            Some(Pick::Kind(_, _, ids)) => {
                sign(&mut signs, super::layers::structure_sign(ui.ctx(), w, &id_of(w, ids), false));
                None
            }
            Some(Pick::Place(..)) => Some(Icon::Target),
            Some(Pick::Spawners) => Some(Icon::Cube),
            Some(Pick::Block(id)) => {
                let (at, _) = signs.allocate_exact_size(vec2(22.0, h), egui::Sense::hover());
                crate::ui::tick_box(&signs, at.center(), w.hunt.is_ticked(id), on_tick(resp.hover_pos()));
                None
            }
            Some(Pick::Loot) => Some(Icon::Search),
            Some(Pick::Lot(g, l)) => {
                let (at, _) = signs.allocate_exact_size(vec2(20.0, h), egui::Sense::hover());
                if let Some(l) = lots(&w.find.found, *g).get(*l) {
                    w.things.icons.paint(signs.painter(), Rect::from_center_size(at.center(), vec2(20.0, 20.0)), &l.face, &l.name);
                }
                None
            }
            Some(Pick::At(g, l, s)) => {
                let (at, _) = signs.allocate_exact_size(vec2(20.0, h), egui::Sense::hover());
                if let Some(s) = lots(&w.find.found, *g).get(*l).and_then(|l| l.spots.get(*s)) {
                    things_view::paint_place(signs.painter(), w, Rect::from_center_size(at.center(), vec2(18.0, 18.0)), s);
                }
                None
            }
            Some(Pick::Coming(n)) => {
                let (at, _) = signs.allocate_exact_size(vec2(20.0, h), egui::Sense::hover());
                if let Some(c) = w.find.found.ahead.get(*n) {
                    w.things.icons.paint(signs.painter(), Rect::from_center_size(at.center(), vec2(20.0, 20.0)), &c.face, &c.name);
                }
                None
            }
            Some(Pick::More(_) | Pick::All | Pick::Order(..)) | None => None,
        };
        if let Some(i) = icon {
            crate::ui::icons::show(&mut signs, i, 16.0, GREEN);
        }
        left += 24.0;
    } else if r.depth == 3 {
        left += 24.0; // a variant: further in than its kind's words
    }
    let right = r.count.map(|n| n.to_string()).or_else(|| r.right.clone()).map(|s| ui.painter().layout_no_wrap(s, font.clone(), v.weak_text_color()));
    let room = rect.right() - left - 8.0 - right.as_ref().map_or(0.0, |g| g.size().x + 12.0);
    let color = if r.depth == 0 && r.pick.is_none() { v.strong_text_color() } else { v.text_color() };
    let quiet = (r.depth > 0 && r.pick.is_none()) || matches!(r.pick, Some(Pick::More(_)));
    let color = if quiet { v.weak_text_color() } else { color }; // a source's title
    let mut job = egui::text::LayoutJob::simple_singleline(r.text.clone(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(40.0));
    let words = ui.painter().layout_job(job);
    ui.painter().galley(pos2(left, rect.center().y - words.size().y / 2.0), words, color);
    if let Some(g) = right {
        ui.painter().galley(pos2(rect.right() - 8.0 - g.size().x, rect.center().y - g.size().y / 2.0), g, v.weak_text_color());
    }
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let tip = if on_tick(resp.hover_pos()) { Some(t!("world_find-blocks-tick", keys = shortcut(egui::Modifiers::COMMAND, Key::Enter))) } else { r.tip.clone() };
    let resp = match tip {
        Some(t) => resp.tip(t),
        None => resp,
    };
    let over = resp.hovered();
    if !resp.clicked() {
        return (None, over);
    }
    // On the arrow (or a section's title anywhere): open or close; on a block's tick: tick it; else take the line.
    let on_arrow = resp.interact_pointer_pos().is_some_and(|p| p.x < arrow.right() + 2.0);
    let hit = match (&r.fold, &r.pick) {
        (_, Some(Pick::Block(id))) if on_tick(resp.interact_pointer_pos()) => Some(Click::Tick(id.clone())),
        (Some((key, _)), None) => Some(Click::Turn(key.clone())),
        (Some((key, _)), Some(_)) if on_arrow => Some(Click::Turn(key.clone())),
        (_, Some(p)) => Some(Click::Pick(p.clone())),
        _ => None,
    };
    (hit, over)
}

/// A group's name, as its section beside the map has it.
fn group_name(g: Group) -> String {
    match g {
        Group::Place => String::new(),
        Group::Players => t!("world_find-group-players"),
        Group::Marks => t!("world_find-group-marks"),
        Group::Things => t!("world_things-group-things"),
        Group::Traders => t!("world_things-group-traders"),
        Group::Mobs => t!("world_things-group-mobs"),
        Group::Structures => t!("world_find-group-structures"),
        Group::Spawners => t!("world_layers-layer-spawners"),
        Group::Biomes => t!("world_find-group-biomes"),
        Group::Blocks => t!("world_find-group-blocks"),
    }
}

/// The list: with nothing typed, the sections closed but the players' (a click opens one); with words, the sections
/// with what they find, open. The place typed first, then the players (any dimension), the marks, the things (only by
/// words), the traders and the mobs, the structures of the dimension shown (one section, by where they come from inside
/// it), the spawners, the biomes, the blocks to find all over the world (only by words; none in fair play: a line says so).
fn rows(w: &Win) -> (Vec<Row>, Found, Owners) {
    // The mods to choose from count what each would add: as if `@` were typed.
    let typed = w.find.typed();
    let open = |key: &str, start: bool| (typed || start) != w.find.turned(key);
    let mut all = Vec::new();
    if let Some((x, z)) = place(&w.find.text) {
        all.push(Row { depth: 0, ..Row::item(Group::Place, t!("world_find-go", x = x, z = z), String::new(), true, Pick::Place(x, z)) });
    }
    let here = w.map.as_ref().map_or("", |m| m.dim.id.as_str());
    let elsewhere = |name: &str, dim: &str| if dim == here { name.to_string() } else { t!("world_find-elsewhere", name = name, place = dim_name(dim)) };
    let mut items = Vec::new();
    let mut owners = Owners::new(&w.mods, &w.icons);
    for (i, p) in w.layer.players.iter().enumerate() {
        let name = if p.name.is_empty() { t!("world-player-unknown") } else { p.name.clone() };
        items.push(Row::item(Group::Players, elsewhere(&name, &p.dim), name, true, Pick::Player(i)));
    }
    for (i, m) in w.layer.marks.iter().enumerate().filter(|(_, m)| m.kind != Kind::Player) {
        let name = mark_text(m);
        items.push(Row::item(Group::Marks, elsewhere(&name, &m.dim), name, true, Pick::Mark(i)));
    }
    if let Some(map) = w.map.as_ref() {
        let names = w.colors.biomes.lock().map(|l| l.list.clone()).unwrap_or_default();
        // Fair play: only the biomes of the land players could see, counted there.
        let counted = w.fair.on.then(|| seen_biomes(map));
        let biomes = counted.as_ref().unwrap_or(&map.biomes);
        for (b, &n) in biomes.iter().enumerate().filter(|&(b, &n)| b > 0 && b < 256 && n > 0) {
            let id = names.get(b - 1).map_or("", |id| id.as_str());
            let name = biome_name(&w.words, id);
            let from = Some(owners.of_id(id));
            items.push(Row { from, ..Row::item(Group::Biomes, t!("world_find-biome", name = &name, n = n), name, game_own(id), Pick::Biome(b as u8)) });
        }
        let spawners: usize = map.areas.values().map(|a| a.spawners.len()).sum();
        if spawners > 0 && !w.fair.on {
            let name = t!("world_layers-layer-spawners");
            items.push(Row { depth: 0, ..Row::item(Group::Spawners, t!("world_find-spawners", n = spawners), name, true, Pick::Spawners) });
        }
    }
    let blocks = words_enough(&w.find.text) && !w.find.picking && w.map.is_some();
    if blocks && !w.fair.on {
        for b in &w.hunt.list {
            let tip = b.with.as_ref().map(|t| t!("world_find-blocks-twin", name = t));
            let row = Row::item(Group::Blocks, b.name.clone(), b.name.clone(), game_own(&b.id), Pick::Block(b.id.clone()));
            items.push(Row { from: Some(owners.of_id(&b.id)), right: Some(t!("world_find-blocks-all")), tip, ..row });
        }
    }
    let groups = Group::ALL.map(group_name);
    let structures = &groups[Group::Structures as usize];
    let from = kind_owners(w, &mut owners);
    // The other keyboard layout is tried when the words find nothing (`@` aside), or an `@` means no mod there is.
    let q = ask(&w.find.text, |word| owners.knows(word), |q| {
        let means = q.parts().iter().all(|p| p.mods().iter().all(|m| !owners.meant(m).is_empty()));
        means && (items.iter().any(|r| fit(q, &r.name, &groups[r.group as usize], Whose::Any).is_some()) || w.find.kinds.iter().any(|k| fit(q, &k.name, structures, Whose::Any).is_some()) || things::any(w, q))
    });
    // What each mod would add is counted while it may be chosen: `@` typed, or the mods to choose from open.
    let count = w.find.picking || w.find.text.contains('@');
    let mut lots = if typed && !words_enough(&w.find.text) && !w.find.picking { Found::default() } else { things::found(w, &q, typed, (&mut owners, count)) };
    ride_view::sort(w, &mut lots.mobs, &w.find.orders);
    let found = narrow(items, &q, &groups, &mut owners);
    // The sections in their order, each with its title; the structures' by source come before the spawners.
    for g in [Group::Players, Group::Marks] {
        section(&mut all, g, found.iter().filter(|r| r.group == g).cloned().collect(), &open);
    }
    for (k, g) in [Group::Things, Group::Traders, Group::Mobs].into_iter().enumerate() {
        lot_rows(&mut all, w, g, self::lots(&lots, g), (lots.more[k], lots.all[k]), &open, &elsewhere);
        if g == Group::Traders {
            coming_rows(&mut all, w, &lots.ahead);
        }
    }
    // The structures: one section, the places they come from inside it.
    let (kinds, found_kinds) = kind_rows(&w.find.kinds, &q, structures, &|key| w.find.turned(key), typed, (&from, &mut owners));
    if found_kinds > 0 {
        let key = format!("{:?}", Group::Structures);
        let shown = open(&key, false);
        all.push(Row { fold: Some((key, shown)), count: Some(found_kinds), ..Row::told(Group::Structures, group_name(Group::Structures), 0) });
        if shown {
            all.extend(kinds);
        }
    }
    all.extend(found.iter().filter(|r| r.group == Group::Spawners).cloned());
    section(&mut all, Group::Biomes, found.iter().filter(|r| r.group == Group::Biomes).cloned().collect(), &open);
    block_rows(&mut all, found.into_iter().filter(|r| r.group == Group::Blocks).collect(), &open);
    if blocks && w.fair.on && w.hunt.list.iter().any(|b| fit(&q, &b.name, &groups[Group::Blocks as usize], Whose::Any).is_some()) {
        all.push(Row { tip: Some(t!("world_find-blocks-fair.tip")), ..Row::told(Group::Blocks, t!("world_find-blocks-fair"), 0) });
    }
    // What `@` kept out: a line that shows it too.
    if q.by_mods() && owners.hidden > 0 {
        all.push(Row { right: Some(t!("world_find-show-all")), pick: Some(Pick::All), ..Row::told(Group::Biomes, t!("world_find-hidden", n = owners.hidden), 0) });
    }
    if typed && words_enough(&w.find.text) && !w.find.picking {
        loot_row(&mut all, w);
    }
    (all, lots, owners)
}

/// Whom each kind of structure comes from (`Find::kinds`), for `@`: the game, a mod, a datapack.
fn kind_owners(w: &Win, owners: &mut Owners) -> Vec<usize> {
    let list = w.colors.structures.lock();
    let id = |k: &KindOf| list.as_ref().ok().and_then(|l| l.list.get(*k.ids.first()? as usize)).map_or("", String::as_str);
    let ns = |id: &str| id.split_once(':').map_or("minecraft", |p| p.0).to_string();
    w.find
        .kinds
        .iter()
        .map(|k| match &k.source {
            Source::Game => owners.of_ns("minecraft"),
            Source::Mod(name) => owners.of_mod(name, &ns(id(k))),
            Source::Pack(name) => owners.of_pack(name, &k.source.title()),
            Source::Unknown => owners.of_id(id(k)),
        })
        .collect()
}

/// A section of lots: its title; when it is open, each lot a line with how many there are and in how many places, and under
/// an open one its places, some at a time. `more`: how many lots are not listed; `every`: how many traders or mobs there are.
fn lot_rows(all: &mut Vec<Row>, w: &Win, g: Group, lots: &[Lot], (more, every): (usize, usize), open: &dyn Fn(&str, bool) -> bool, elsewhere: &dyn Fn(&str, &str) -> String) {
    if lots.is_empty() {
        return;
    }
    let key = format!("{g:?}");
    let shown = open(&key, false);
    let title = |text: String, depth: u8| Row::told(g, text, depth);
    // With nothing typed, how many traders and mobs there are (all, not those of the lots listed); with words, how many
    // kinds they find.
    let typed = !w.find.text.trim().is_empty();
    let count = if typed { lots.len() + more } else { every };
    all.push(Row { fold: Some((key, shown)), count: Some(count), ..title(group_name(g), 0) });
    if !shown {
        return;
    }
    for (k, l) in lots.iter().enumerate() {
        let key = format!("lot {}", l.key);
        // One place alone is told on the line itself.
        let one = l.spots.len() == 1;
        let spread = !one && w.find.turned(&key);
        let text = match l.of {
            Of::Sells => t!("world_find-sells", name = l.name.as_str()),
            Of::Buys => t!("world_find-buys", name = l.name.as_str()),
            _ => l.name.clone(),
        };
        let right = match (l.of, l.price()) {
            (Of::Sells, Some(p)) => t!("world_find-from", n = p, many = l.n),
            (Of::Thing, _) if one => t!("world_find-spot-n", n = l.n, at = spot_far(w, &l.spots[0])),
            (Of::Thing, _) => t!("world_things-count", n = l.n, places = l.spots.len()),
            (Of::Named, _) if one => spot_far(w, &l.spots[0]),
            _ => l.n.to_string(),
        };
        let fold = (!one).then(|| (key.clone(), spread));
        all.push(Row { fold, right: Some(right), rank: l.rank, pick: Some(Pick::Lot(g, k)), ..title(text, 1) });
        if !spread {
            continue;
        }
        let told = w.find.told.get(&key).copied().unwrap_or(TOLD);
        // Mobs one rides: which first, the fast, the high-jumping or the roomy; what each is like on hovering.
        let order = ride_view::kind(l).filter(|&k| !Order::ways(k).is_empty()).map(|k| (k, w.find.orders.get(&l.key).copied().unwrap_or_default()));
        if let Some((kind, now)) = order {
            all.push(Row { pick: Some(Pick::Order(l.key.clone(), now, kind)), ..title(ride_view::order_name(now), 2) });
        }
        for (n, s) in l.spots.iter().enumerate().take(told) {
            // What mobs hold is after the rest, the nearest first again: said, not to look out of order.
            let mob = |s: &things::Spot| (s.what == things::Is::Holder(super::census::What::Mob)).then_some(s.dim);
            if n > 0 && mob(s).is_some() && mob(s) != mob(&l.spots[n - 1]) {
                all.push(title(t!("world_find-then-mobs"), 2));
            }
            let right = match s.price {
                Some(p) => t!("world_find-spot-price", n = p, at = spot_far(w, s)),
                None if l.of == Of::Thing => t!("world_find-spot-n", n = s.n, at = spot_far(w, s)),
                None => spot_far(w, s),
            };
            let ride = ride_view::kind(l).and_then(|_| ride_view::stats(w, s));
            let right = ride.as_ref().zip(order).and_then(|(st, (_, o))| ride_view::right(st, o)).unwrap_or(right);
            let tip = ride.as_ref().map(super::mob::ride::line).or_else(|| super::view3d::chest_loot::place_tip(&things::differ(w, s)));
            all.push(Row { right: Some(right), tip, pick: Some(Pick::At(g, k, n)), ..title(elsewhere(&things::place(w, s), w.things.dim(s.dim)), 2) });
        }
        if l.spots.len() > told {
            all.push(Row { pick: Some(Pick::More(key)), ..title(t!("world_find-more-places", n = l.spots.len() - told), 2) });
        }
    }
    if more > 0 {
        all.push(title(t!("world_find-more-kinds", n = more), 1));
    }
}

/// Last: the containers nobody opened yet, whose things are not among those found till the question is said yes to
/// (`world/hint.rs`); while what they hold is drawn, that it is. None in fair play.
fn loot_row(all: &mut Vec<Row>, w: &Win) {
    let (n, drawing) = things::unopened_count(w);
    let gate = w.hints.gate(&w.fair, Hint::Loot);
    if n == 0 || gate == Gate::Off || (gate == Gate::Open && !drawing) {
        return;
    }
    let (text, tip) = super::view3d::chest_loot::find_line(n, drawing);
    all.push(Row { pick: (!drawing).then_some(Pick::Loot), tip: Some(tip), aside: true, ..Row::told(Group::Things, text, 0) });
}

/// What is to come, under the traders: closed in fair play, till it is asked for.
fn coming_rows(all: &mut Vec<Row>, w: &Win, ahead: &[things::Coming]) {
    if ahead.is_empty() {
        return;
    }
    let names = w.things.names(&w.words);
    let row = |text: String, depth: u8| Row::told(Group::Traders, text, depth);
    let key = "ahead".to_string();
    let shown = !w.fair.on != w.find.turned(&key);
    all.push(Row { fold: Some((key, shown)), count: Some(ahead.len()), tip: Some(t!("world_find-ahead.tip")), ..row(t!("world_find-ahead"), 0) });
    if shown {
        for (k, c) in ahead.iter().enumerate() {
            let right = t!("world_find-ahead-line", work = names.work(&c.work), level = names.level(c.level), n = c.count, price = c.price);
            all.push(Row { right: Some(right), pick: Some(Pick::Coming(k)), tip: Some(c.name.clone()), ..row(c.name.clone(), 1) });
        }
    }
}

/// A spot's place, short.
pub(super) fn spot_at(s: &things::Spot) -> String {
    let [x, y, z] = s.at.map(|v| v.floor() as i64);
    t!("world_find-xyz", x = x, y = y, z = z)
}

/// How far it is from the player, or where it is when nobody is in that dimension.
pub(super) fn spot_far(w: &Win, s: &things::Spot) -> String {
    things::away(w, s).map_or_else(|| spot_at(s), |n| t!("world_find-away", n = n))
}

/// The chunks of each biome (by `Area::biome`) out of fair play's fog.
fn seen_biomes(map: &super::Map) -> Vec<usize> {
    seen_of(map, |b| b > 0)
}

/// The same of the biomes `of` takes (the fog is asked only of their chunks).
fn seen_of(map: &super::Map, of: impl Fn(u8) -> bool) -> Vec<usize> {
    let mut n = vec![0; map.biomes.len()];
    let Some(near) = map.fair.near.as_ref() else { return n };
    for (&(rx, rz), a) in &map.areas {
        for i in (0..1024).filter(|&i| of(a.biome[i]) && a.state[i] & cut::HERE != 0) {
            if !near.fogged((rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32))
                && let Some(c) = n.get_mut(a.biome[i] as usize)
            {
                *c += 1;
            }
        }
    }
    n
}

/// A section of the list: its title, how many are in it, and them when it is open (the players' starts open).
fn section(all: &mut Vec<Row>, g: Group, items: Vec<Row>, open: &dyn Fn(&str, bool) -> bool) {
    if items.is_empty() {
        return;
    }
    let key = format!("{g:?}");
    let shown = open(&key, g == Group::Players);
    all.push(Row { fold: Some((key, shown)), count: Some(items.len()), ..Row::told(g, group_name(g), 0) });
    if shown {
        all.extend(items);
    }
}

/// The blocks the words find: as many as `BLOCK_ROWS`, then how many more there are.
fn block_rows(all: &mut Vec<Row>, items: Vec<Row>, open: &dyn Fn(&str, bool) -> bool) {
    if items.is_empty() {
        return;
    }
    let key = format!("{:?}", Group::Blocks);
    let shown = open(&key, false);
    let n = items.len();
    all.push(Row { fold: Some((key, shown)), count: Some(n), tip: Some(t!("world_find-blocks-tip")), ..Row::told(Group::Blocks, group_name(Group::Blocks), 0) });
    if shown {
        all.extend(items.into_iter().take(BLOCK_ROWS));
        if n > BLOCK_ROWS {
            all.push(Row::told(Group::Blocks, t!("world_find-blocks-more", n = n - BLOCK_ROWS), 1));
        }
    }
}

/// Inside «Постройки»: a section for each place the structures come from (the game's first and open), each kind a line
/// with how many, its variants under it when it is open. With words typed, the kinds they find, and the variants they
/// find under a kind they do not. Also how many kinds are found. `from`: whom each kind comes from, for `@` (counted there).
fn kind_rows(kinds: &[KindOf], q: &Ask, group: &str, turned: &dyn Fn(&str) -> bool, typed: bool, (from, owners): (&[usize], &mut Owners)) -> (Vec<Row>, usize) {
    let (mut out, mut kinds_found) = (Vec::new(), 0);
    let mut i = 0;
    while i < kinds.len() {
        let source = &kinds[i].source;
        let end = kinds[i..].iter().position(|k| k.source != *source).map_or(kinds.len(), |p| i + p);
        let title = source.title();
        let mut lines: Vec<(u8, Vec<Row>)> = Vec::new();
        for (n, k) in kinds.iter().enumerate().take(end).skip(i) {
            let of = from.get(n).copied().unwrap_or(usize::MAX);
            let hit_by = |whose| fit(q, &k.name, group, whose).or_else(|| fit(q, &k.name, &title, whose));
            let (whose, by_mods) = (owners.whose(of), q.by_mods());
            let hit = hit_by(whose);
            let variants: Vec<&Variant> = k.variants.iter().filter(|v| hit.is_some() || fit(q, &v.full, "", whose).is_some()).collect();
            let kept = hit.is_some() || !variants.is_empty();
            if kept || (by_mods && (hit_by(Whose::Any).is_some() || k.variants.iter().any(|v| fit(q, &v.full, "", Whose::Any).is_some()))) {
                owners.count(of, kept);
            }
            let Some(rank) = hit.or_else(|| (!variants.is_empty()).then_some(3)) else { continue };
            // Its variants: when opened by hand; or the ones the words find, when they do not find the kind itself
            // (closed by hand too).
            let key = format!("kind {}", k.key);
            let shown = !k.variants.is_empty() && (hit.is_none() != turned(&key));
            let line = |text: String, name: &str, key: &str, ids: &[u16], from_id: bool| Row {
                tip: from_id.then(|| t!("world_find-from-id")),
                ..Row::item(Group::Structures, text, name.to_string(), true, Pick::Kind(key.to_string(), name.to_string(), ids.to_vec()))
            };
            let kind = line(t!("world_find-kind", name = &k.name, n = k.n), &k.name, &k.key, &k.ids, k.from_id);
            let mut rows = vec![Row { depth: 2, fold: (!k.variants.is_empty()).then(|| (key.clone(), shown)), rank: hit.unwrap_or(9), ..kind }];
            if shown {
                for v in variants {
                    let rank = if hit.is_some() { 9 } else { fit(q, &v.name, "", Whose::Any).or_else(|| fit(q, &v.full, "", Whose::Any)).unwrap_or(9) };
                    rows.push(Row { depth: 3, rank, ..line(t!("world_find-kind", name = &v.name, n = v.n), &v.full, &v.key, &v.ids, v.from_id) });
                }
            }
            lines.push((rank, rows));
        }
        if !lines.is_empty() {
            lines.sort_by_key(|l| l.0); // stable: by name within a rank (`kinds` is by name)
            let key = format!("source {}", source.key());
            let shown = (typed || *source == Source::Game) != turned(&key);
            kinds_found += lines.len();
            out.push(Row { fold: Some((key, shown)), count: Some(lines.len()), tip: source.tip(), ..Row::told(Group::Structures, title, 1) });
            if shown {
                out.extend(lines.into_iter().flat_map(|l| l.1));
            }
        }
        i = end;
    }
    (out, kinds_found)
}

/// The lines the words typed find (all for none), each group in its place: the ones whose names begin with the
/// first word first, then those with a word that does, then the rest; among them the game's own before the mods'
/// (a hundred mods' biomes would hide the plains), each by name (the marks as they come). A word can be a group's
/// name too ("биом" gives all the biomes). The place typed always stays (but with `@`: it is no mod's). Counted for `@`.
fn narrow(rows: Vec<Row>, q: &Ask, groups: &[String; 10], owners: &mut Owners) -> Vec<Row> {
    let mut kept: Vec<(u8, String, Row)> = rows
        .into_iter()
        .filter_map(|r| {
            if r.group == Group::Place {
                return q.parts().iter().any(|p| p.lets(Whose::Nobody)).then(|| (0, String::new(), r));
            }
            let group = &groups[r.group as usize];
            let rank = fit(q, &r.name, group, r.from.map_or(Whose::Nobody, |k| owners.whose(k)));
            if let Some(k) = r.from
                && (rank.is_some() || (q.by_mods() && fit(q, &r.name, group, Whose::Any).is_some()))
            {
                owners.count(k, rank.is_some());
            }
            let rank = rank?;
            let key = if r.group == Group::Marks { String::new() } else { fold(&r.name) };
            Some((rank, key, Row { rank, ..r }))
        })
        .collect();
    kept.sort_by(|a, b| (a.2.group, a.0, !a.2.own, &a.1).cmp(&(b.2.group, b.0, !b.2.own, &b.1)));
    kept.into_iter().map(|k| k.2).collect()
}

/// Whether an id ("minecraft:plains", "terralith:highlands") is the game's own namespace.
fn game_own(id: &str) -> bool {
    id.split_once(':').is_none_or(|(ns, _)| ns == "minecraft")
}

/// Whether what is typed finds a name, and how well: the best of its parts (`|`) whose `@` lets in what comes from `whose`,
/// whose phrases the name has and nothing it is to be without, and whose words find it (`words_in`).
pub(super) fn fit(q: &Ask, name: &str, group: &str, whose: Whose) -> Option<u8> {
    fit_in(q, &fold(name), &fold(group), whose)
}

/// The same of what is folded already: of thousands of things at every key.
pub(super) fn fit_in(q: &Ask, name: &str, group: &str, whose: Whose) -> Option<u8> {
    q.parts().iter().filter(|p| p.lets(whose) && p.keeps(&[name])).filter_map(|p| words_in(p.words(), name, group)).min()
}

/// Whether every word is in the name (as Ctrl+K finds it, with slips), or begins its group's name (three letters at
/// least: "биом"), and how well: 0 the name begins with the first word, 1 a word of it does, 2 it is only inside or with
/// a slip. None: some word is not there.
pub(super) fn words_in(q: &Query, name: &str, group: &str) -> Option<u8> {
    if !q.toks().iter().all(|t| t.fits(name) || (t.text().chars().count() >= 3 && group.starts_with(t.text()))) {
        return None;
    }
    let Some(first) = q.toks().first().map(|t| t.text()) else { return Some(0) };
    Some(if name.starts_with(first) {
        0
    } else if name.split(' ').any(|p| p.starts_with(first)) {
        1
    } else {
        2
    })
}

/// A place typed as the game's F3 screen shows it or as people write it: "120 −340", "120, -340", "x 120 z -340",
/// "120 64 -340" (x, y, z: the height is not needed), "XYZ: 120.5 / 64 / -340.7". None: not a place.
fn place(text: &str) -> Option<(i32, i32)> {
    let text: String = text.chars().map(|c| if matches!(c, '−' | '–' | '—') { '-' } else { c }).collect();
    let mut n = Vec::new();
    for part in text.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '/')) {
        let part = part.trim_matches(|c: char| matches!(c, 'x' | 'y' | 'z' | 'X' | 'Y' | 'Z' | ':' | '='));
        if part.is_empty() {
            continue;
        }
        let v: f64 = part.parse().ok()?;
        if !v.is_finite() || v.abs() > 30_000_000.0 {
            return None; // the game's world ends there
        }
        n.push(v.floor() as i32);
    }
    match n[..] {
        [x, z] | [x, _, z] => Some((x, z)),
        _ => None,
    }
}

// ---------- the kinds of structures of the dimension shown ----------

/// The kinds of structures of the dimension shown, from what is known of it now.
fn kinds_of(w: &Win) -> Vec<KindOf> {
    let Some(map) = w.map.as_ref() else { return Vec::new() };
    let mut count: HashMap<u16, usize> = HashMap::new();
    // Fair play: only the structures it shows (`layers::shows`); the others are not named or counted.
    for (k, _) in map.areas.values().flat_map(|a| a.starts.iter()).filter(|(_, bb)| super::layers::shows(w, map, bb)) {
        *count.entry(*k).or_default() += 1;
    }
    let ids = w.colors.structures.lock().map(|l| l.list.clone()).unwrap_or_default();
    let list: Vec<(u16, String, usize)> = count.into_iter().filter_map(|(k, n)| Some((k, ids.get(k as usize)?.clone(), n))).collect();
    let mut biomes: HashSet<String> = w.colors.biomes.lock().map(|l| l.list.iter().map(|b| b.split_once(':').map_or(b.as_str(), |p| p.1).to_string()).collect()).unwrap_or_default();
    biomes.extend(GAME_BIOMES.iter().map(|b| b.to_string()));
    let empty = Files::default();
    let slot = w.find.files.as_ref().and_then(|f| f.lock().ok());
    let files = slot.as_ref().and_then(|g| g.as_ref()).unwrap_or(&empty);
    group(&list, &Words { files, mods: &w.mods, biomes: &biomes, game: &w.words })
}

/// The regions known, the structures named, fair play (`seen`).
type Seen = (usize, usize, u32);

/// What the kinds and the list are made of, as far as it changes while the window is open: the regions known, the
/// structures named, and fair play (off: 0; on: 1 + how many times its "came near" was made).
fn seen(w: &Win) -> Seen {
    let names = w.colors.structures.lock().map_or(0, |l| l.list.len());
    (w.map.as_ref().map_or(0, |m| m.areas.len()), names, fair_made(w))
}

/// Fair play, as far as what it shows changes: off 0; on 1 + how many times its "came near" was made.
fn fair_made(w: &Win) -> u32 {
    if w.fair.on { w.map.as_ref().map_or(0, |m| m.fair.made) + 1 } else { 0 }
}

/// The kinds of structures (`Find::kinds`) made again if more regions or structures are known, the language
/// changed, or the mods' words came. The mods' words are read once (in the background) the first time they are wanted.
fn refresh_kinds(w: &mut Win, ctx: &egui::Context) {
    if w.find.files.is_none() {
        let slot = Arc::new(Mutex::new(None));
        let (mods, packs, code, known, ctx, out) = (w.whose().0.join("mods"), w.dir.join("datapacks"), crate::i18n::game_code(), w.mods.clone(), ctx.clone(), slot.clone());
        std::thread::spawn(move || {
            let files = read_files(&mods, &packs, code, &known);
            if let Ok(mut g) = out.lock() {
                *g = Some(files);
            }
            ctx.request_repaint();
        });
        w.find.files = Some(slot);
    }
    let ready = w.find.files.as_ref().is_some_and(|f| f.lock().is_ok_and(|g| g.is_some()));
    let key = (seen(w), crate::i18n::current(), ready);
    // While the world is read the regions come many a second: the kinds are made again at most once a second then
    // (the language or the mods' words changing, at once).
    let now = ctx.input(|i| i.time);
    let soon = w.find.kinds_for.is_some_and(|k| (k.1, k.2) == (key.1, key.2)) && now - w.find.kinds_at < 1.0;
    if w.find.kinds_for != Some(key) {
        if soon {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
            return;
        }
        w.find.kinds = kinds_of(w);
        w.find.labels = labels(&w.find.kinds);
        (w.find.kinds_for, w.find.kinds_at) = (Some(key), now);
    }
}

/// A structure's name on the map (`world/layers.rs`): its kind's, as the lists have it. None: not known yet (its
/// region came after the kinds were last made, at most a second ago).
pub(super) fn label(w: &Win, kind: u16) -> Option<&str> {
    w.find.labels.get(&kind).map(|l| l.0.as_str())
}

/// A structure in words for hovering it and its chunk's card: its variant and where it comes from. None: not known yet.
pub(super) fn about(w: &Win, kind: u16) -> Option<&str> {
    w.find.labels.get(&kind).map(|l| l.1.as_str())
}

/// What a chunk's card says under a structure's name: its variant and where it comes from ("" for the game's own
/// plain ones). None: not known yet.
pub(super) fn more(w: &Win, kind: u16) -> Option<&str> {
    w.find.labels.get(&kind).map(|l| l.2.as_str())
}

// ---------- lighting what was found, and going to it ----------

/// The structures of these ids, nearest `from` first, each seen big enough (at least 60 points across).
fn kind_spots<'a>(areas: impl Iterator<Item = &'a Area>, ids: &[u16], from: (f64, f64)) -> Vec<Spot> {
    let mut spots: Vec<Spot> = areas
        .flat_map(|a| a.starts.iter())
        .filter(|(k, _)| ids.contains(k))
        .map(|(_, b)| {
            let near = (60.0 / (b[2] - b[0]).max(b[3] - b[1]).max(16) as f64).min(4.0);
            Spot { x: (b[0] + b[2]) as f64 / 2.0 + 0.5, z: (b[1] + b[3]) as f64 / 2.0 + 0.5, bb: Some(*b), near, kinds: 0 }
        })
        .collect();
    let far = |s: &Spot| (s.x - from.0).powi(2) + (s.z - from.1).powi(2);
    spots.sort_by(|a, b| far(a).total_cmp(&far(b)));
    spots
}

/// The monster spawners, nearest `from` first, close enough to see them (as their layer draws them).
fn spawner_spots<'a>(areas: impl Iterator<Item = &'a Area>, from: (f64, f64)) -> Vec<Spot> {
    let mut spots: Vec<Spot> = areas.flat_map(|a| a.spawners.iter()).map(|s| Spot { x: s[0] as f64 + 0.5, z: s[2] as f64 + 0.5, bb: None, near: 1.0, kinds: 0 }).collect();
    let far = |s: &Spot| (s.x - from.0).powi(2) + (s.z - from.1).powi(2);
    spots.sort_by(|a, b| far(a).total_cmp(&far(b)));
    spots
}

/// Places found by their boxes and the blocks in them (`blocks_view`), nearest `from` first, each seen big enough.
fn box_spots(places: &[([i32; 6], u64)], from: (f64, f64)) -> Vec<Spot> {
    let mut spots: Vec<Spot> = places
        .iter()
        .map(|(b, kinds)| {
            let near = (60.0 / (b[2] - b[0]).max(b[3] - b[1]).max(16) as f64).min(4.0);
            Spot { x: (b[0] + b[2]) as f64 / 2.0 + 0.5, z: (b[1] + b[3]) as f64 / 2.0 + 0.5, bb: Some(*b), near, kinds: *kinds }
        })
        .collect();
    let far = |s: &Spot| (s.x - from.0).powi(2) + (s.z - from.1).powi(2);
    spots.sort_by(|a, b| far(a).total_cmp(&far(b)));
    spots
}

/// The patches of biome `b` (its chunks that touch, corners too): each one's middle chunk (the one nearest its
/// middle, so it is of the biome), the patch nearest `from` first (by its chunk nearest `from`).
fn patches<'a>(areas: impl Iterator<Item = ((i32, i32), &'a Area)>, b: u8, from: (f64, f64)) -> Vec<Spot> {
    let mut cells: Vec<(i32, i32)> = Vec::new();
    for ((rx, rz), a) in areas {
        for i in (0..1024).filter(|&i| a.biome[i] == b && a.state[i] & cut::HERE != 0) {
            cells.push((rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32));
        }
    }
    let mut left: HashSet<(i32, i32)> = cells.iter().copied().collect();
    let middle = |c: (i32, i32)| (c.0 as f64 * 16.0 + 8.0, c.1 as f64 * 16.0 + 8.0);
    let far = |c: (i32, i32)| {
        let (x, z) = middle(c);
        (x - from.0).powi(2) + (z - from.1).powi(2)
    };
    let mut found: Vec<(f64, Spot)> = Vec::new();
    for start in cells {
        if !left.remove(&start) {
            continue; // in a patch found already
        }
        let (mut stack, mut patch) = (vec![start], Vec::new());
        while let Some(c) = stack.pop() {
            patch.push(c);
            for (dx, dz) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                if left.remove(&(c.0 + dx, c.1 + dz)) {
                    stack.push((c.0 + dx, c.1 + dz));
                }
            }
        }
        let n = patch.len() as f64;
        let (sx, sz) = patch.iter().fold((0.0, 0.0), |s, c| (s.0 + c.0 as f64, s.1 + c.1 as f64));
        let (cx, cz) = (sx / n, sz / n);
        let mid = patch.iter().copied().min_by(|a, b| ((a.0 as f64 - cx).powi(2) + (a.1 as f64 - cz).powi(2)).total_cmp(&((b.0 as f64 - cx).powi(2) + (b.1 as f64 - cz).powi(2))));
        let near = patch.iter().map(|&c| far(c)).fold(f64::INFINITY, f64::min);
        if let Some(m) = mid {
            let (x, z) = middle(m);
            found.push((near, Spot { x, z, bb: None, near: 0.0, kinds: 0 }));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|f| f.1).collect()
}

/// What a line of the list does: the map goes to a place, a player or a mark; a kind, a variant, a biome or the
/// spawners are lit.
fn pick(w: &mut Win, p: Pick) {
    if p == Pick::All {
        w.find.text = matching::without_mods(&w.find.text);
        w.find.keep = true;
        return;
    }
    if p == Pick::Loot {
        if w.hints.gate(&w.fair, Hint::Loot) == Gate::Ask {
            w.hints.ask(Hint::Loot);
        }
        w.find.keep = true;
        return;
    }
    if let Pick::Order(key, o, _) = p {
        w.find.orders.insert(key, o);
        w.find.turned += 1;
        w.find.keep = true;
        return;
    }
    let of = match p {
        Pick::Lot(g, l) => lots(&w.find.found, g).get(l).cloned().map(|l| (l, 0)),
        Pick::At(g, l, s) => lots(&w.find.found, g).get(l).cloned().map(|l| (l, s)),
        Pick::Coming(k) => {
            if let Some(c) = w.find.found.ahead.get(k).cloned() {
                let words = w.find.text.clone();
                super::trader_view::open_next(w, &c.work, c.level, &words);
            }
            None
        }
        _ => None,
    };
    if let Some((lot, at)) = of {
        return light_lot(w, lot, at);
    }
    if let Pick::Block(id) = &p {
        // The words go once the block is found (`blocks_view::start`): «Не надо» to the question leaves them.
        hide(&mut w.find);
        return super::blocks_view::pick(w, id);
    }
    close(w);
    match p {
        Pick::Lot(..) | Pick::At(..) | Pick::Block(_) => {}
        Pick::More(_) | Pick::Coming(_) | Pick::All | Pick::Order(..) | Pick::Loot => {}
        Pick::Place(x, z) => {
            if let Some(map) = w.map.as_mut() {
                // The block typed in the middle, its chunk's card open: what is there.
                map.go_to(View { x: x as f64 + 0.5, z: z as f64 + 0.5, scale: map.target().scale.max(1.0) }, super::map::FLY);
                map.picked = Some((x >> 4, z >> 4));
            }
        }
        Pick::Player(i) => {
            if let Some(p) = w.layer.players.get(i).cloned() {
                show(w, &p.dim, p.pos[0], p.pos[2]);
            }
        }
        Pick::Mark(i) => {
            if let Some(m) = w.layer.marks.get(i).cloned() {
                show(w, &m.dim, m.x as f64 + 0.5, m.z as f64 + 0.5);
            }
        }
        Pick::Kind(key, name, ids) => light(w, Lit::Kind(key, name, ids)),
        Pick::Biome(b) => light(w, Lit::Biome(b)),
        Pick::Spawners => light(w, Lit::Spawners),
    }
}

/// The map goes to block (`x`, `z`) of dimension `dim`, close enough to tell the chunks apart: in this one at once,
/// in another once it is shown.
fn show(w: &mut Win, dim: &str, x: f64, z: f64) {
    let k = w.dims.as_ref().and_then(|d| d.iter().position(|d| d.id == dim));
    let Some(map) = w.map.as_mut() else { return };
    let scale = map.target().scale.max(1.0);
    if map.dim.id == dim {
        map.go_to(View { x, z, scale }, super::map::FLY);
        map.picked = None;
    } else if let Some(k) = k {
        w.go = Some((k, Some(View { x, z, scale })));
    }
}

/// Lights a kind of structure, a variant, a biome or the spawners: all of it on the map, and the map at the one
/// nearest the player (or the map's middle, when nobody was in this dimension). The spawners' layer comes on for them.
fn light(w: &mut Win, lit: Lit) {
    let Some(map) = w.map.as_ref() else { return };
    let from = things::from(w, map);
    light_from(w, lit, from);
}

/// The same, the nearest to block `from`.
fn light_from(w: &mut Win, lit: Lit, from: (f64, f64)) {
    w.find.from = from;
    if lit == Lit::Spawners {
        w.find.layer.get_or_insert((w.layers.structures, w.layers.spawners));
        (w.layers.structures, w.layers.spawners) = (true, true);
    }
    // The chambers' vaults are counted from the land's blocks (`layers::with_vaults`): read, if they are not yet.
    if let Lit::Kind(_, _, ids) = &lit
        && has_vaults(w, ids)
    {
        things::want(w, true);
    }
    let at = if matches!(lit, Lit::Lot(_)) { w.find.at } else { 0 };
    (w.find.lit, w.find.counted, w.find.at) = (Some(lit), None, at);
    w.find.said.clear();
    find_spots(w);
    go_spot(w);
}

/// Whether some of the structures `ids` (numbered as `Colors::structures`) keep vaults: the trial chambers.
fn has_vaults(w: &Win, ids: &[u16]) -> bool {
    let Ok(list) = w.colors.structures.lock() else { return false };
    ids.iter().any(|&i| list.list.get(i as usize).is_some_and(|id| id == "minecraft:trial_chambers"))
}

/// Lights blocks found all over the world, by the number of their search: their places come as it is read
/// (`blocks_view`).
pub(super) fn light_blocks(w: &mut Win, serial: u32) {
    light(w, Lit::Blocks(serial));
}

/// Lights a biome, its places counted from block `from`: the map goes to the nearest («Показать» of «Достижения»).
pub(super) fn light_biome(w: &mut Win, b: u8, from: (f64, f64)) {
    light_from(w, Lit::Biome(b), from);
}

/// The blocks lit, found all over the world (the number of their search): on any tab, as their search goes on there.
pub(super) fn lit_block(f: &Find) -> Option<u32> {
    match f.lit {
        Some(Lit::Blocks(serial)) => Some(serial),
        _ => None,
    }
}

/// How much is known that the places of what is lit come from: the regions read and what fair play shows of them
/// (`fair_made`), or for a block what its search found.
type Known = (usize, u32);

fn known(w: &Win) -> Known {
    match w.find.lit {
        Some(Lit::Blocks(..)) => (w.hunt.seen().map_or(0, |n| n as usize), 0),
        _ => (w.map.as_ref().map_or(0, |m| m.areas.len()), fair_made(w)),
    }
}

/// Fair play came on (`things_view::fair_on`): the spawners are put out (it has none), a kind of structure or a biome lit
/// keeps only the places it shows, counted again.
pub(super) fn fair_on(w: &mut Win) {
    match w.find.lit {
        Some(Lit::Spawners) => put_out(&mut w.find),
        Some(Lit::Kind(..) | Lit::Biome(_)) => {
            w.find.counted = None;
            refind(w);
        }
        _ => {}
    }
}

/// Nothing lit any more (the spawners' layer is put back as it was by `over_map`).
pub(super) fn put_out(f: &mut Find) {
    (f.lit, f.counted, f.at) = (None, None, 0);
    f.spots.clear();
    f.said.clear();
}

/// The places of what is lit, nearest first, among the regions known now.
fn find_spots(w: &mut Win) {
    let Some(map) = w.map.as_ref() else { return };
    let mut spots = match &w.find.lit {
        Some(Lit::Kind(_, _, ids)) => kind_spots(map.areas.values().map(|a| &**a), ids, w.find.from),
        Some(Lit::Biome(b)) => patches(map.areas.iter().map(|(k, a)| (*k, &**a)), *b, w.find.from),
        Some(Lit::Spawners) => spawner_spots(map.areas.values().map(|a| &**a), w.find.from),
        Some(Lit::Blocks(..)) => box_spots(&w.hunt.places(), w.find.from),
        Some(Lit::Lot(_)) | None => Vec::new(), // a lot's are its own
    };
    // Fair play goes only where it shows: structures players came near, land out of the fog, no spawners.
    if w.fair.on {
        let near = map.fair.near.as_ref();
        spots.retain(|s| match s.bb {
            Some(bb) => super::layers::shows(w, map, &bb),
            None => !matches!(w.find.lit, Some(Lit::Spawners)) && !near.is_some_and(|n| n.fogged(((s.x as i32) >> 4, (s.z as i32) >> 4))),
        });
    }
    w.find.spots = spots;
    w.find.read = known(w);
}

/// The map goes to the spot chosen, at least as close as it is seen at. The chunk's card closes: it was of another
/// place.
fn go_spot(w: &mut Win) {
    if let Some(Lit::Lot(l)) = &w.find.lit {
        if let Some(s) = l.spots.get(w.find.at).cloned() {
            things_view::go(w, &s);
        }
        return;
    }
    if let (Some(Lit::Blocks(..)), Some(bb)) = (&w.find.lit, w.find.spots.get(w.find.at).and_then(|s| s.bb))
        && w.solid.open.is_some()
    {
        return super::blocks_view::to_solid(w, bb); // in 3D: flown to
    }
    let (Some(map), Some(s)) = (w.map.as_mut(), w.find.spots.get(w.find.at)) else { return };
    map.go_to(View { x: s.x, z: s.z, scale: map.target().scale.max(s.near) }, super::map::FLY);
    map.picked = None;
}

/// The spot after `at` of `n` (`on`) or before it, round again past the last and the first.
fn next(at: usize, n: usize, on: bool) -> usize {
    match (n, on) {
        (0, _) => 0,
        (_, true) => (at + 1) % n,
        (_, false) => (at + n - 1) % n,
    }
}

/// «Ближайшее» and the arrows (`way`): the places are found again first if more regions were read (more blocks found)
/// since, the one shown staying the one to go on from. A screen reader is told where it went, and that it went round.
fn step(w: &mut Win, way: Way) {
    if !matches!(w.find.lit, Some(Lit::Lot(_))) && known(w) != w.find.read {
        refind(w);
    }
    let n = lit_lot(&w.find).map_or(w.find.spots.len(), |(l, _)| l.spots.len());
    let at = w.find.at;
    w.find.at = match way {
        Way::Nearest => 0,
        Way::Next => next(at, n, true),
        Way::Back => next(at, n, false),
    };
    let round = match way {
        Way::Next if n > 1 && w.find.at == 0 => "ahead",
        Way::Back if n > 1 && w.find.at + 1 == n => "back",
        _ => "no",
    };
    w.find.said = said_now(w, round);
    go_spot(w);
}

/// The places of what is lit found again (more regions read, more blocks found): the one gone to stays the one gone to.
fn refind(w: &mut Win) {
    let shown = w.find.spots.get(w.find.at).copied();
    find_spots(w);
    w.find.at = shown.and_then(|s| w.find.spots.iter().position(|o| *o == s)).unwrap_or(0);
}

/// What a screen reader is told after a step: where it went (the place of blocks found, a thing's place, what is lit), which of
/// how many, and that it went round (`round`: "ahead" past the last, "back" past the first).
fn said_now(w: &Win, round: &str) -> String {
    let (what, n) = match &w.find.lit {
        Some(Lit::Lot(l)) => {
            let Some(s) = l.spots.get(w.find.at) else { return String::new() };
            (format!("{}, {}", l.name, things_view::told_where(w, s)), l.spots.len())
        }
        Some(Lit::Blocks(_)) => {
            let Some((bb, kinds)) = w.find.spots.get(w.find.at).and_then(|s| Some((s.bb?, s.kinds))) else { return String::new() };
            (super::blocks_view::place_said(w, &bb, kinds), w.find.spots.len())
        }
        _ => match lit_words(w) {
            Some((what, _)) => (what, w.find.spots.len()),
            None => return String::new(),
        },
    };
    let said = t!("world_find-said", what = what, k = w.find.at + 1, n = n);
    match round {
        "ahead" => format!("{said}. {}", t!("world_find-round")),
        "back" => format!("{said}. {}", t!("world_find-round.back")),
        _ => said,
    }
}

/// How many there are of what is lit, counted again as regions come (in fair play, of what it shows); a kind gets the
/// ids of its variants met since. Its places are put in order again as more come — not oftener than twice a second
/// while more are read (a biome's patches are worked out of all its chunks, and blocks may be a hundred thousand) —
/// the one gone to staying: «k из n» follows the count. The first blocks found, the map goes to the nearest.
fn recount(w: &mut Win, ctx: &egui::Context) {
    let Some(map) = w.map.as_ref() else { return };
    let known = known(w);
    if w.find.counted != Some(known) {
        w.find.counted = Some(known);
        match w.find.lit.clone() {
            Some(Lit::Kind(key, name, ids)) => {
                refresh_kinds(w, ctx);
                if w.find.kinds_for.is_none_or(|k| k.0 != seen(w)) {
                    w.find.counted = None; // the kinds are made again in a moment (`refresh_kinds`): counted then
                }
                let kind = w.find.kinds.iter().find(|k| k.key == key);
                let found = kind.map(|k| (k.ids.clone(), k.n)).or_else(|| w.find.kinds.iter().flat_map(|k| &k.variants).find(|v| v.key == key).map(|v| (v.ids.clone(), v.n)));
                let (ids, n) = found.unwrap_or((ids, 0));
                (w.find.lit, w.find.count) = (Some(Lit::Kind(key, name, ids)), n);
            }
            // Fair play: only the land out of its fog, as the list counts it.
            Some(Lit::Biome(b)) if w.fair.on => w.find.count = seen_of(map, |c| c == b).get(b as usize).copied().unwrap_or(0),
            Some(Lit::Biome(b)) => w.find.count = map.biomes.get(b as usize).copied().unwrap_or(0),
            Some(Lit::Spawners) => w.find.count = map.areas.values().map(|a| a.spawners.len()).sum(),
            Some(Lit::Blocks(..)) => w.find.count = w.hunt.count() as usize,
            Some(Lit::Lot(_)) | None => {}
        }
    }
    let blocks = matches!(w.find.lit, Some(Lit::Blocks(..)));
    if w.find.read == known || matches!(w.find.lit, Some(Lit::Lot(_)) | None) {
        return;
    }
    let Some(map) = w.map.as_ref() else { return };
    let reading = if blocks { super::blocks_view::reading(w) } else { map.areas.len() < map.present.len() };
    let (first, now) = (blocks && w.find.spots.is_empty(), ctx.input(|i| i.time));
    let wait = REFOUND - (now - w.find.refound);
    if first || !reading || wait <= 0.0 {
        refind(w);
        w.find.refound = now;
    } else {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait)); // put in order once it is time
    }
    if first && !w.find.spots.is_empty() {
        w.find.at = 0;
        go_spot(w);
    }
}

/// The places of what is lit are put in order again no oftener than this while more come (seconds).
const REFOUND: f64 = 0.5;

/// Over the map, in the middle above its bottom line (`above`): what finding lit and how many, the nearest, the next,
/// and the cross that puts it out; the structure the map went to ringed. The map's picture is made again when the
/// biome lit changes; the spawners' layer is put back once they are not lit. Nothing on the trim's tab.
pub(super) fn over_map(ui: &mut egui::Ui, w: &mut Win, rect: Rect, above: f32, buttons: Rect, strip: Rect) {
    if !lit_now(ui, w) {
        return;
    }
    let Some(map) = w.map.as_ref() else { return };
    // None round a structure fair play does not show.
    if let Some(b) = w.find.spots.get(w.find.at).and_then(|s| s.bb).filter(|b| super::layers::shows(w, map, b)) {
        // Every one lit is white in a dark line (`layers::draw_things`); the one the map went to is ringed again
        // outside that in the window's green for "chosen", in a dark line too: seen on snow and on grass alike.
        let r = Rect::from_min_max(to_screen(map.view, rect, b[0] as f64, b[1] as f64), to_screen(map.view, rect, b[2] as f64 + 1.0, b[3] as f64 + 1.0));
        if r.intersects(rect) && !w.find.open {
            let (painter, r) = (ui.painter_at(rect), r.expand(7.0));
            painter.rect_stroke(r, 4.0, egui::Stroke::new(6.0, Color32::from_black_alpha(200)), egui::StrokeKind::Outside);
            painter.rect_stroke(r, 4.0, egui::Stroke::new(3.0, ACCENT), egui::StrokeKind::Outside);
        }
    }
    let area = rect.shrink(10.0);
    // Clear of the legend at the left (or the layers' panel over it), of the height's slider at the right and the lists
    // right of it, and of the plate of buttons at the bottom right.
    let left = area.left() + if super::view3d::panel_open(w) { super::view3d::PANEL + 30.0 } else if w.panel { 330.0 } else if has_legend(&w.layers) { 300.0 } else { 0.0 };
    lit_bar(ui, w, (left, strip.left() - 8.0, area.left()), above, buttons);
}

/// Over the 3D view, above its bottom line (`above`), left of its buttons; above them in a small window.
pub(super) fn over_view(ui: &mut egui::Ui, w: &mut Win, area: Rect, above: f32, buttons: Rect, strip: Rect) {
    if lit_now(ui, w) {
        let left = area.left() + if super::view3d::panel_open(w) { super::view3d::PANEL + 30.0 } else if w.panel { 330.0 } else { 0.0 };
        let beside = buttons.left() - 8.0;
        let right = if beside - left < things_view::TIGHT { strip.left() - 8.0 } else { beside };
        lit_bar(ui, w, (left, right, area.left()), above, buttons);
    }
}

/// The box of the structure finding went to, of those it lit.
pub(super) fn went_to(w: &Win) -> Option<[i32; 6]> {
    let f = &w.find;
    if let Some((l, at)) = lit_lot(f) {
        // A lot is of all dimensions.
        let s = l.spots.get(at).filter(|s| w.map.as_ref().is_some_and(|m| m.dim.id == w.things.dim(s.dim)))?;
        let [x, y, z] = s.at.map(|v| v.floor() as i32);
        return Some([x, z, x, z, y, y]);
    }
    f.lit.as_ref()?;
    f.spots.get(f.at)?.bb.filter(|b| w.map.as_ref().is_some_and(|m| super::layers::shows(w, m, b)))
}

/// What finding lit, as it is now; whether there is any.
fn lit_now(ui: &egui::Ui, w: &mut Win) -> bool {
    refresh_kinds(w, ui.ctx()); // the structures' names on the map come from the kinds
    w.find.away = w.tab != Tab::Map;
    let want = lit_biome(&w.find);
    if want != w.find.drawn {
        w.find.drawn = want;
        if let Some(m) = w.map.as_mut() {
            m.dirty = true;
        }
        ui.ctx().request_repaint();
    }
    if w.find.lit != Some(Lit::Spawners)
        && let Some((structures, spawners)) = w.find.layer.take()
    {
        (w.layers.structures, w.layers.spawners) = (structures, spawners);
    }
    if !matches!(w.find.lit, Some(Lit::Lot(_)))
        && let Some((slice, given)) = w.find.before.take()
        && let Some(m) = w.map.as_mut().filter(|m| !w.fair.on && m.slice == given)
    {
        m.slice = slice;
        (m.dirty, m.requeue) = (true, true);
    }
    if w.find.away || w.find.lit.is_none() {
        return false;
    }
    recount(w, ui.ctx());
    true
}

/// What is lit and how many, the nearest, the one before and the next, and the cross that puts it out: between `left` and
/// `right` (no farther left than the third), above `bottom`, and above the buttons where it would come over them. A screen
/// reader is told where a step went.
fn lit_bar(ui: &mut egui::Ui, w: &mut Win, (left, right, edge): (f32, f32, f32), bottom: f32, buttons: Rect) {
    if w.find.open {
        return; // the list is over the map now
    }
    let place = |s: egui::Vec2| {
        let x = ((left + right) / 2.0 - s.x / 2.0).max(left).min(right - s.x).max(edge);
        pos2(x, if x + s.x > buttons.left() - 8.0 { bottom.min(buttons.top() - 8.0) } else { bottom } - s.y)
    };
    if matches!(w.find.lit, Some(Lit::Lot(_))) {
        match things_view::bar(ui, w, right - left, place) {
            Some(things_view::Bar::To(at)) => to_spot(w, at),
            Some(things_view::Bar::Off) => put_out(&mut w.find),
            None => {}
        }
    } else if matches!(w.find.lit, Some(Lit::Blocks(..))) {
        blocks_bar(ui, w, place);
    } else if let Some((what, kind)) = lit_words(w) {
        let player = from_player(w);
        let (at, n) = (w.find.at, w.find.spots.len());
        let (mut act, mut off) = (None, false);
        // No narrower than it was for what is lit (its count grows as regions come): the arrows stay put.
        let lit = match &w.find.lit {
            Some(Lit::Kind(key, ..)) => egui::Id::unique(("lit-kind", key.as_str())),
            Some(Lit::Biome(b)) => egui::Id::unique(("lit-biome", *b)),
            _ => egui::Id::unique("lit-spawners"),
        };
        plate(ui, "lit", place, |ui| widest(ui, egui::Id::unique("lit-plate"), lit, |_| 0.0, |ui| {
            ui.horizontal(|ui| {
                ui.label(t!("world_find-lit", what = what));
                let nearest = egui::Button::new(t!("world_find-nearest", what = kind)).min_size(vec2(0.0, 30.0));
                if ui.add_enabled(n > 0, nearest).tip(t!("world_find-nearest.tip", player = player)).clicked() {
                    act = Some(Way::Nearest);
                }
                act = arrows(ui, at, n, player).or(act);
                let cross = egui::Button::new(crate::ui::icons::atom(Icon::Close, 16.0)).min_size(vec2(30.0, 30.0));
                let cross = ui.add(cross).tip(t!("world_find-off"));
                crate::ui::name_for_reader(&cross, || t!("world_find-off"));
                off = cross.clicked();
            });
        }));
        if off {
            put_out(&mut w.find);
        }
        if let Some(way) = act {
            step(w, way);
        }
    }
    say_step(ui, &w.find.said);
}

/// What the plate says is lit (a kind of structure, a biome, the spawners, with how many), and what its nearest one is
/// called as `world_find-nearest` has it. None: something else is lit.
fn lit_words(w: &Win) -> Option<(String, &'static str)> {
    Some(match &w.find.lit {
        Some(Lit::Kind(_, name, _)) => (t!("world_find-kind", name = name, n = w.find.count), "structure"),
        Some(Lit::Biome(b)) => {
            let id = w.colors.biomes.lock().ok().and_then(|l| l.list.get(*b as usize - 1).cloned()).unwrap_or_default();
            (t!("world_find-biome", name = biome_name(&w.words, &id), n = w.find.count), "biome")
        }
        Some(Lit::Spawners) => (t!("world_find-spawners", n = w.find.count), "spawner"),
        _ => return None,
    })
}

/// ← «k из n» →, the same on every plate: the place before, which of how many the one gone to is, the next; round again
/// past the last and the first. Nothing found yet: the arrows wait, no count. The way asked.
pub(super) fn arrows(ui: &mut egui::Ui, at: usize, n: usize, player: &str) -> Option<Way> {
    let mut way = None;
    ui.add_enabled_ui(n > 0, |ui| {
        if super::map::named_square(ui, Icon::Left, &t!("world_find-back"), &t!("world_find-back.tip", player = player)).clicked() {
            way = Some(Way::Back);
        }
        if n > 0 {
            // As wide as its widest, its words in the middle: the arrow after it stays where it is as the count goes on
            // (9 to 10 of a hundred). Not words to select: a click a little off an arrow is a click on nothing.
            let font = egui::TextStyle::Body.resolve(ui.style());
            let nines = 10usize.pow(n.ilog10() + 1) - 1;
            let wide = [n, nines].map(|k| ui.painter().layout_no_wrap(t!("world_find-at", k = k, n = n), font.clone(), Color32::WHITE).size().x);
            let count = egui::Label::new(t!("world_find-at", k = at + 1, n = n)).selectable(false);
            ui.add_sized(vec2(wide[0].max(wide[1]).ceil(), super::map::SQUARE), count);
        }
        if super::map::named_square(ui, Icon::Right, &t!("world_find-next"), &t!("world_find-next.tip", player = player)).clicked() {
            way = Some(Way::Next);
        }
    });
    way
}

/// What `add` draws, no narrower than the widest it was while the same thing is lit (`lit`; `id`: which part of which
/// plate, its words or all of it): a plate stepping through places keeps its buttons where they are, step after step,
/// though the words of a place are shorter. Another thing lit: as wide as `seed` says (worked out once, its first frame:
/// the widest words of its nearest places, which change as more are found), then only wider.
pub(super) fn widest<R>(ui: &mut egui::Ui, id: egui::Id, lit: egui::Id, seed: impl FnOnce(&egui::Ui) -> f32, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let kept = ui.ctx().data(|d| d.get_temp::<(egui::Id, f32)>(id)).filter(|(l, _)| *l == lit).map(|(_, w)| w);
    let was = kept.unwrap_or_else(|| seed(ui));
    ui.set_min_width(was.min(ui.max_rect().width()));
    let r = add(ui);
    // Kept at once, the seed too: as it was drawn, never narrower (a window too narrow for it does not make it so).
    let now = ui.min_rect().width().max(was);
    if kept.is_none() || now > was + 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(id, (lit, now)));
    }
    r
}

/// The widest of `texts` in the words of a plate, at most `most` (where they end in "…"): what its words start as wide as.
pub(super) fn widest_text(ui: &egui::Ui, texts: impl Iterator<Item = String>, most: f32) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    texts.map(|t| ui.painter().layout_no_wrap(t, font.clone(), Color32::WHITE).size().x).fold(0.0, f32::max).min(most)
}

/// So many of the nearest places a plate's words start as wide as.
pub(super) const SEEN: usize = 64;

/// A screen reader is told where a step went (`Find::said`) as it is said, the focus staying on the button pressed.
fn say_step(ui: &mut egui::Ui, said: &str) {
    if said.is_empty() || !crate::ui::reader(ui) {
        return;
    }
    let (_, r) = ui.allocate_exact_size(egui::Vec2::ZERO, egui::Sense::hover());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, said));
    r.ctx.accesskit_node_builder(r.id, |n| n.set_live(egui::accesskit::Live::Polite));
}

/// No wider than this are the words of the plate of blocks: a longer line ends in "…".
const WORDS: f32 = 520.0;

/// Blocks found all over the world: how much of what was found and how far the reading got, where the place gone to is
/// (and which of the blocks are there, when several are found); the nearest place, the one before and the next, stopping
/// the reading, the place in 3D (or back on the map), and the cross that puts it out.
fn blocks_bar(ui: &mut egui::Ui, w: &mut Win, place: impl FnOnce(egui::Vec2) -> egui::Pos2) {
    let (found, how) = super::blocks_view::said(w);
    let each = super::blocks_view::each_said(w);
    let player = from_player(w);
    let (at, n) = (w.find.at, w.find.spots.len());
    let here = w.find.spots.get(at).and_then(|s| Some(super::blocks_view::place_said(w, &s.bb?, s.kinds)));
    // Under the words how far the reading got first (it changes), then where the place gone to is.
    let under = [how, here].into_iter().flatten().collect::<Vec<_>>().join(" · ");
    let (reading, solid) = (super::blocks_view::reading(w), w.solid.open.is_some());
    let (mut act, mut stop, mut other, mut off) = (None, false, false, false);
    // The words no narrower than they were for these blocks, as wide as the widest of the nearest places' from the start:
    // the buttons after them stay put from place to place.
    let lit = egui::Id::unique(("lit-blocks", lit_block(&w.find)));
    let places = |ui: &egui::Ui| {
        let some = w.find.spots.iter().take(SEEN).filter_map(|s| Some(super::blocks_view::place_said(w, &s.bb?, s.kinds)));
        widest_text(ui, some.chain([found.clone(), under.clone()]), WORDS)
    };
    plate(ui, "lit-blocks", place, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.set_max_width(WORDS);
                widest(ui, egui::Id::unique("lit-blocks-words"), lit, places, |ui| {
                    let words = ui.add(egui::Label::new(egui::RichText::new(&found).strong()).truncate());
                    if !each.is_empty() {
                        // Several blocks: each with how much of it was found, on hovering and to a screen reader.
                        crate::ui::name_for_reader(&words, || std::iter::once(found.clone()).chain(each.iter().cloned()).collect::<Vec<_>>().join(". "));
                        words.on_hover_text(each.join("\n"));
                    }
                    if !under.is_empty() {
                        ui.add(egui::Label::new(egui::RichText::new(&under).weak()).truncate());
                    }
                });
            });
            let nearest = egui::Button::new(t!("world_find-nearest", what = "place")).min_size(vec2(0.0, 30.0));
            if ui.add_enabled(n > 0, nearest).tip(t!("world_find-nearest.tip", player = player)).clicked() {
                act = Some(Way::Nearest);
            }
            act = arrows(ui, at, n, player).or(act);
            if reading {
                stop = ui.add(egui::Button::new(t!("world_find-blocks-stop")).min_size(vec2(0.0, 30.0))).tip(t!("world_find-blocks-stop.tip")).clicked();
            }
            let text = if solid { t!("world_things-to-map") } else { t!("world_things-to-3d") };
            other = ui.add_enabled(n > 0, egui::Button::new(text).min_size(vec2(0.0, 30.0))).clicked();
            let cross = egui::Button::new(crate::ui::icons::atom(Icon::Close, 16.0)).min_size(vec2(30.0, 30.0));
            let cross = ui.add(cross).tip(t!("world_find-off"));
            crate::ui::name_for_reader(&cross, || t!("world_find-off"));
            off = cross.clicked();
        });
    });
    if stop {
        super::blocks_view::stop(w);
    }
    if let Some(way) = act {
        step(w, way);
    }
    if other && let Some(bb) = w.find.spots.get(w.find.at).and_then(|s| s.bb) {
        if solid {
            super::view3d::leave(w);
            if let Some(m) = w.map.as_mut() {
                let (x, z) = super::layers::middle(&bb);
                m.go_to(View { x, z, scale: m.target().scale.max(2.0) }, super::map::FLY);
            }
        } else {
            super::blocks_view::to_solid(w, bb);
        }
    }
    if off {
        put_out(&mut w.find);
    }
}

/// Whether "nearest" counts from a player here, as its texts ask for it.
pub(super) fn from_player(w: &Win) -> &'static str {
    let here = w.map.as_ref().map_or("", |m| m.dim.id.as_str());
    if things::player_in(w, here).is_some() { "yes" } else { "no" }
}

/// How many kinds of structures are known.
pub(super) fn kinds_known(w: &Win) -> usize {
    w.find.kinds.len()
}

/// The id of a kind's first structure, for its badge.
fn id_of(w: &Win, ids: &[u16]) -> String {
    let list = w.colors.structures.lock();
    list.ok().and_then(|l| l.list.get(*ids.first()? as usize).cloned()).unwrap_or_default()
}

/// The structures of the dimension beside the map, as in the list under the field: a section for each place they
/// come from (the game's open, the others opening on a click), each kind with its badge, how many, and its variants under
/// it when opened; a click on a kind or a variant lights it, again puts it out.
pub(super) fn structures_list(ui: &mut egui::Ui, w: &mut Win) {
    refresh_kinds(w, ui.ctx());
    if w.find.kinds.is_empty() {
        return;
    }
    hint(ui, &t!("world_find-structures-tip"));
    let shown = match &w.find.lit {
        Some(Lit::Kind(key, ..)) if !w.find.away => Some(key.as_str()),
        _ => None,
    };
    let (mut click, mut turned) = (None, None);
    let mut i = 0;
    let kinds = &w.find.kinds;
    while i < kinds.len() {
        let source = &kinds[i].source;
        let end = kinds[i..].iter().position(|k| k.source != *source).map_or(kinds.len(), |p| i + p);
        let key = format!("source {}", source.key());
        let open = (*source == Source::Game) != w.find.side.contains(&key);
        if i > 0 {
            side::apart(ui);
        }
        // A mod's own badge stands for its section.
        let badge = |ids: &[u16]| super::layers::structure_sign(ui.ctx(), w, &id_of(w, ids), false);
        let of = match source {
            Source::Game => Some(Sign::Structure),
            Source::Mod(_) => Some(badge(&kinds[i].ids)),
            _ => None,
        };
        if side::line(ui, &side::Line { fold: Some(open), sign: of, text: &source.title(), strong: true, count: Some(end - i), tip: source.tip(), ..Default::default() }).is_some() {
            turned = Some(key);
        }
        if open {
            for k in &kinds[i..end] {
                let kkey = format!("kind {}", k.key);
                let kopen = w.find.side.contains(&kkey);
                let on = shown == Some(k.key.as_str());
                // A mod's kinds have its badge already over them: their own letters would say no more.
                let own = matches!(source, Source::Game).then(|| super::layers::structure_sign(ui.ctx(), w, &id_of(w, &k.ids), false));
                let tip = k.from_id.then(|| t!("world_find-from-id"));
                let row = side::Line { depth: 1, fold: (!k.variants.is_empty()).then_some(kopen), sign: own, text: &k.name, count: Some(k.n), on, tip, ..Default::default() };
                match side::line(ui, &row) {
                    Some(side::Hit::Fold) => turned = Some(kkey.clone()),
                    Some(side::Hit::Row) => click = Some((on, k.key.clone(), k.name.clone(), k.ids.clone())),
                    None => {}
                }
                for v in k.variants.iter().filter(|_| kopen) {
                    let on = shown == Some(v.key.as_str());
                    let tip = v.from_id.then(|| t!("world_find-from-id"));
                    if side::line(ui, &side::Line { depth: 3, text: &v.name, count: Some(v.n), on, tip, ..Default::default() }).is_some() {
                        click = Some((on, v.key.clone(), v.full.clone(), v.ids.clone()));
                    }
                }
            }
        }
        i = end;
    }
    if let Some(key) = turned {
        turn(&mut w.find.side, &key);
    }
    match click {
        Some((true, ..)) => put_out(&mut w.find),
        Some((false, key, name, ids)) => light(w, Lit::Kind(key, name, ids)),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::kinds::tests::files;

    #[test]
    fn places_as_people_type_them() {
        assert_eq!(place("120 −340"), Some((120, -340)));
        assert_eq!(place("120, -340"), Some((120, -340)));
        assert_eq!(place("x 120 z –340"), Some((120, -340)));
        assert_eq!(place("120 64 -340"), Some((120, -340)), "x, y, z: the height is not needed");
        assert_eq!(place("XYZ: 120.5 / 64.00000 / -340.7"), Some((120, -341)), "the F3 screen: the block a place is in");
        assert_eq!(place("x=8857 z=-8618"), Some((8857, -8618)));
        for not in ["", "120", "деревня", "деревня 1 2", "1 2 3 4", "nan 5", "inf 2", "99999999 0"] {
            assert_eq!(place(not), None, "«{not}» is not a place");
        }
    }

    fn row(group: Group, name: &str) -> Row {
        Row::item(group, name.to_string(), name.to_string(), true, Pick::Biome(1))
    }

    fn groups() -> [String; 10] {
        ["Место", "Игроки", "Метки", "Вещи", "Торговцы", "Мобы", "Постройки", "Спавнеры", "Биомы", "Блоки"].map(str::to_string)
    }

    fn names(rows: &[Row]) -> Vec<&str> {
        rows.iter().map(|r| r.name.as_str()).collect()
    }

    #[test]
    fn words_narrow_the_list_and_groups_keep_their_order() {
        let all = || {
            vec![
                row(Group::Biomes, "Вишнёвая роща"),
                row(Group::Biomes, "Берёзовый лес"),
                row(Group::Players, "Steve"),
                row(Group::Marks, "Кровать Steve"),
                row(Group::Marks, "Смерть Alex"),
                row(Group::Biomes, "Лес"),
            ]
        };
        // Nothing typed: all, the groups in order, each by name (the marks as they came).
        assert_eq!(names(&narrow(all(), &Ask::new(""), &groups(), &mut Owners::default())), ["Steve", "Кровать Steve", "Смерть Alex", "Берёзовый лес", "Вишнёвая роща", "Лес"]);
        // "ё" typed as "е", small or big letters alike.
        assert_eq!(names(&narrow(all(), &Ask::new("ВИШНЕВ"), &groups(), &mut Owners::default())), ["Вишнёвая роща"]);
        // A name that begins with the word comes before one with a word that does, whatever the alphabet says.
        assert_eq!(names(&narrow(all(), &Ask::new("лес"), &groups(), &mut Owners::default())), ["Лес", "Берёзовый лес"]);
        // Only inside a word: still found, after those, from three letters; two find the beginning of a word only.
        assert_eq!(names(&narrow(all(), &Ask::new("ров"), &groups(), &mut Owners::default())), ["Кровать Steve"]);
        assert_eq!(names(&narrow(all(), &Ask::new("ро"), &groups(), &mut Owners::default())), ["Вишнёвая роща"]);
        // A slip, as Ctrl+K forgives it.
        assert_eq!(names(&narrow(all(), &Ask::new("вишнвая"), &groups(), &mut Owners::default())), ["Вишнёвая роща"]);
        // Every word must be there; a player's name finds their marks too.
        assert_eq!(names(&narrow(all(), &Ask::new("steve"), &groups(), &mut Owners::default())), ["Steve", "Кровать Steve"]);
        assert!(narrow(all(), &Ask::new("незер"), &groups(), &mut Owners::default()).is_empty());
        // The beginning of a group's name gives the whole group, from three letters.
        assert_eq!(names(&narrow(all(), &Ask::new("биом"), &groups(), &mut Owners::default())), ["Берёзовый лес", "Вишнёвая роща", "Лес"]);
        assert_eq!(names(&narrow(all(), &Ask::new("би"), &groups(), &mut Owners::default())), Vec::<&str>::new());
        // The place typed stays first whatever the words.
        let mut with = all();
        with.push(Row::item(Group::Place, String::new(), String::new(), true, Pick::Place(120, -340)));
        let found = narrow(with, &Ask::new("120 -340"), &groups(), &mut Owners::default());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].pick, Some(Pick::Place(120, -340)));
        // The game's own before the mods' (whose names come first by the alphabet), but after a better match.
        let mut with = all();
        with.push(Row { own: false, ..row(Group::Biomes, "Alpine highlands (Terralith)") });
        with.push(Row { own: false, ..row(Group::Biomes, "Лесистые холмы (Terralith)") });
        assert_eq!(names(&narrow(with.clone(), &Ask::new("биом"), &groups(), &mut Owners::default())), ["Берёзовый лес", "Вишнёвая роща", "Лес", "Alpine highlands (Terralith)", "Лесистые холмы (Terralith)"]);
        assert_eq!(names(&narrow(with, &Ask::new("лес"), &groups(), &mut Owners::default())), ["Лес", "Лесистые холмы (Terralith)", "Берёзовый лес"]);
    }

    /// `@`: only the lines of that mod, and none of nobody's (a player); counted for whom they come from.
    #[test]
    fn at_a_mod_only_its_lines() {
        let mods: HashMap<String, String> = [("terralith".to_string(), "Terralith".to_string())].into();
        let found = |text: &str| {
            let mut owners = Owners::new(&mods, &HashMap::new());
            let (game, terra) = (owners.of_id("minecraft:forest"), owners.of_id("terralith:wooded_hills"));
            let all = vec![Row { from: Some(game), ..row(Group::Biomes, "Лес") }, Row { from: Some(terra), ..row(Group::Biomes, "Лесистые холмы") }, row(Group::Players, "Steve")];
            let mut a = Ask::new(text);
            a.settle(|w| owners.knows(w));
            let rows = narrow(all, &a, &groups(), &mut owners);
            let n: Vec<usize> = owners.list.iter().map(|o| o.n).collect();
            (rows.iter().map(|r| r.name.clone()).collect::<Vec<_>>(), n, owners.hidden)
        };
        assert_eq!(found("@terralith лес"), (vec!["Лесистые холмы".to_string()], vec![1, 1], 1), "the game's forest kept out, both counted");
        assert_eq!(found("лес -@terralith").0, ["Лес"]);
        assert_eq!(found("@minecraft").0, ["Лес"], "no words: all the game's, no player");
        assert_eq!(found("лес | steve").0, ["Steve", "Лес", "Лесистые холмы"]);
        assert_eq!(found("@terra | steve").0, ["Steve", "Лесистые холмы"]);
        assert_eq!(found("лес").2, 0);
    }

    fn area() -> Area {
        Area::default()
    }

    #[test]
    fn structures_lit_nearest_first() {
        let mut a = area();
        a.starts = vec![(3, [100, 100, 140, 140, 60, 80]), (5, [0, 0, 10, 10, 0, 0]), (3, [-500, -500, -460, -460, 60, 80]), (3, [10, 10, 30, 30, 60, 80])];
        let s = kind_spots([&a].into_iter(), &[3], (0.0, 0.0));
        let at: Vec<(f64, f64)> = s.iter().map(|s| (s.x, s.z)).collect();
        assert_eq!(at, [(20.5, 20.5), (120.5, 120.5), (-479.5, -479.5)], "only kind 3, the nearest first");
        assert_eq!(s[0].bb, Some([10, 10, 30, 30, 60, 80]));
        assert_eq!(s[0].near, 60.0 / 20.0, "seen 60 points across");
        a.spawners = vec![[300, 10, 300], [5, -20, 9]];
        let sp = spawner_spots([&a].into_iter(), (0.0, 0.0));
        assert_eq!((sp[0].x, sp[0].z, sp[0].near, sp.len()), (5.5, 9.5, 1.0, 2), "the spawners nearest first, close enough for their layer");
        // Stepping on: round again after the last; with nothing, nowhere.
        assert_eq!((next(0, 3, true), next(2, 3, true), next(0, 0, true)), (1, 0, 0));
        assert_eq!((next(0, 3, false), next(2, 3, false), next(0, 0, false)), (2, 1, 0), "back: round again past the first");
    }

    #[test]
    fn biome_patches_nearest_first() {
        // Region (0, 0): a patch of biome 7 at chunks (0..3, 0) and one at (20, 20)-(21, 21) touching by a corner
        // only between (20, 20) and (21, 21); biome 2 elsewhere. Region (-1, 0): one chunk of 7 at its far end.
        let mut a = area();
        let set = |a: &mut Area, x: usize, z: usize, b: u8| {
            a.biome[x + 32 * z] = b;
            a.state[x + 32 * z] |= cut::HERE;
        };
        for x in 0..3 {
            set(&mut a, x, 0, 7);
        }
        set(&mut a, 20, 20, 7);
        set(&mut a, 21, 21, 7);
        set(&mut a, 5, 5, 2);
        let mut b = area();
        set(&mut b, 0, 31, 7);
        // A chunk of 7 not in the file (not HERE) is no part of any patch.
        b.biome[1] = 7;
        let regions = || [((0, 0), &a), ((-1, 0), &b)].into_iter();
        let s = patches(regions(), 7, (0.0, 0.0));
        let at: Vec<(f64, f64)> = s.iter().map(|s| (s.x, s.z)).collect();
        assert_eq!(at, [(24.0, 8.0), (328.0, 328.0), (-504.0, 504.0)], "the row's middle chunk, the corner patch, the far chunk");
        // From elsewhere the order follows.
        let s = patches(regions(), 7, (-500.0, 500.0));
        assert_eq!((s[0].x, s[0].z), (-504.0, 504.0));
        assert!(patches(regions(), 9, (0.0, 0.0)).is_empty());
    }

    #[test]
    fn structures_fold_and_found() {
        let (f, game, mods) = files();
        let biomes: HashSet<String> = GAME_BIOMES.iter().map(|b| b.to_string()).collect();
        let w = Words { files: &f, mods: &mods, biomes: &biomes, game: &game };
        let ids = ["minecraft:village_plains", "minecraft:village_snowy", "minecraft:stronghold", "nova_structures:tavern_birch", "nova_structures:tavern_jungle", "grim_kingdoms:zweiberg", "grim_kingdoms:zweiberg_plains"];
        let list: Vec<(u16, String, usize)> = ids.iter().enumerate().map(|(k, id)| (k as u16, id.to_string(), 1)).collect();
        let kinds = group(&list, &w);
        let texts = |rows: &[Row]| -> Vec<(u8, String)> { rows.iter().map(|r| (r.depth, r.text.clone())).collect() };
        // Nothing typed: the game's open, the mods' closed; every kind counted.
        let (rows, n) = kind_rows(&kinds, &Ask::new(""), "Постройки", &|_| false, false, (&[], &mut Owners::default()));
        assert_eq!(n, 4);
        let got = texts(&rows);
        assert_eq!(
            got,
            [(1, "Постройки игры".into()), (2, "Деревня (2)".into()), (2, "Крепость (1)".into()), (1, "Dungeons and Taverns".into()), (1, "Grim Kingdoms".into())],
            "the game's section open; a kind's variants closed"
        );
        // Opened by hand: a mod's section, a kind's variants; the game's closed.
        let folds: HashSet<String> = ["source Game", "source Mod(\"Grim Kingdoms\")", "kind Mod(\"Grim Kingdoms\")|grim_kingdoms:zweiberg"].map(str::to_string).into();
        let (rows, _) = kind_rows(&kinds, &Ask::new(""), "Постройки", &|k| folds.contains(k), false, (&[], &mut Owners::default()));
        assert_eq!(
            texts(&rows),
            [(1, "Постройки игры".into()), (1, "Dungeons and Taverns".into()), (1, "Grim Kingdoms".into()), (2, "Zweiberg (2)".into()), (3, "Обычный вид (1)".into()), (3, "Равнины (1)".into())]
        );
        // Words: only the kinds they find, their sections open; a kind found by a variant shows that variant, and the
        // variant is the better line for Enter.
        let (rows, n) = kind_rows(&kinds, &Ask::new("таверн"), "Постройки", &|_| false, true, (&[], &mut Owners::default()));
        assert_eq!((texts(&rows), n), (vec![(1, "Dungeons and Taverns".into()), (2, "Таверна (2)".into())], 1));
        let (rows, _) = kind_rows(&kinds, &Ask::new("равнин"), "Постройки", &|_| false, true, (&[], &mut Owners::default()));
        assert_eq!(
            texts(&rows),
            [(1, "Постройки игры".into()), (2, "Деревня (2)".into()), (3, "Заснеженные равнины (1)".into()), (3, "Равнины (1)".into()), (1, "Grim Kingdoms".into()), (2, "Zweiberg (2)".into()), (3, "Равнины (1)".into())]
        );
        let village = &rows[1];
        assert_eq!(village.rank, 9, "the village is not what «равнин» finds itself");
        assert!(rows[3].rank < rows[2].rank, "«Равнины» begins with the words; «Заснеженные равнины» only has a word that does");
        // A mod's name finds its structures.
        let (rows, _) = kind_rows(&kinds, &Ask::new("grim"), "Постройки", &|_| false, true, (&[], &mut Owners::default()));
        assert_eq!(texts(&rows)[0], (1, "Grim Kingdoms".into()));
        // With words, a click closes too: a section, and the variants the words found under their kind.
        let village = kinds.iter().find(|k| k.name == "Деревня").map(|k| format!("kind {}", k.key)).unwrap();
        let closed: HashSet<String> = ["source Mod(\"Grim Kingdoms\")".to_string(), village].into();
        let (rows, n) = kind_rows(&kinds, &Ask::new("равнин"), "Постройки", &|k| closed.contains(k), true, (&[], &mut Owners::default()));
        assert_eq!((texts(&rows), n), (vec![(1, "Постройки игры".into()), (2, "Деревня (2)".into()), (1, "Grim Kingdoms".into())], 2));
    }

    #[test]
    fn lit_and_put_out() {
        let mut f = Find::default();
        assert_eq!((lit(&f, 3, &[0; 6]), lit_biome(&f)), (None, None), "nothing lit: every structure as usual");
        f.lit = Some(Lit::Kind("k".into(), "Деревня".into(), vec![3, 4]));
        assert_eq!((lit(&f, 3, &[0; 6]), lit(&f, 9, &[0; 6]), lit_biome(&f)), (Some(true), Some(false), None), "a kind lit: the others fade");
        f.away = true;
        assert_eq!(lit(&f, 3, &[0; 6]), None, "nothing lit on the trim's tab");
        f.away = false;
        f.lit = Some(Lit::Spawners);
        assert_eq!((lit(&f, 3, &[0; 6]), lit_biome(&f)), (None, None), "the spawners lit: the structures as usual");
        f.lit = Some(Lit::Biome(5));
        assert_eq!((lit(&f, 3, &[0; 6]), lit_biome(&f)), (None, Some(5)));
        f.text = "лес".into();
        f.drawn = Some(5);
        assert!(escape(&mut f));
        assert_eq!((f.lit.is_none(), f.text.is_empty(), lit_biome(&f)), (true, true, None));
        assert_eq!(f.drawn, Some(5), "the picture still has the biome: it is made again (over_map)");
        assert!(!escape(&mut f), "nothing more for Esc: it goes on to the layers' panel");
        let mut folds = HashSet::new();
        turn(&mut folds, "a");
        assert!(folds.contains("a"));
        turn(&mut folds, "a");
        assert!(folds.is_empty(), "turned twice: as it started");
    }

    /// A plate stepping through places keeps its arrows where they are: its words no narrower than the widest they were
    /// while the same thing is lit (for another, as wide as the widest of its nearest places from the start), the count
    /// as wide as its widest and no words to select.
    #[test]
    fn arrows_stay_while_stepping() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        crate::ui::setup(&ctx);
        // Where what comes after the arrows begins (the arrow → ends right before it), the row's middle, and the pointer's
        // look where it is (`over`).
        let frame = |words: &str, lit: u32, at: usize, n: usize, over: Option<egui::Pos2>, seed: &str| -> (f32, f32, egui::CursorIcon) {
            let (mut x, mut y) = (0.0, 0.0);
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 300.0));
            let events = over.map(egui::Event::PointerMoved).into_iter().collect();
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| {
                let row = ui.horizontal(|ui| {
                    let seed = |ui: &egui::Ui| widest_text(ui, [seed.to_string()].into_iter(), f32::INFINITY);
                    ui.vertical(|ui| widest(ui, egui::Id::unique("test-words"), egui::Id::unique(("test", lit)), seed, |ui| ui.label(words)));
                    arrows(ui, at, n, "yes");
                    x = ui.label("|").rect.left();
                });
                y = row.response.rect.center().y;
            });
            out.textures_delta.clear(); // no video card here to take the font texture
            (x, y, out.platform_output.cursor_icon)
        };
        let after = |words: &str, lit: u32, at: usize, n: usize| frame(words, lit, at, n, None, "").0;
        let long = "Глубинносланцевый путеводный обелиск · x 7888, z -13216, высота 109–110";
        let short = "Путеводный обелиск · x 9200, z -10816, высота 64–65";
        let first = after(long, 1, 23, 540);
        assert_eq!(after(short, 1, 24, 540), first, "a place with shorter words: the arrows stay");
        assert_eq!(after(short, 1, 98, 540), first, "99 of 540 after 25 of 540: the count as wide");
        assert_eq!(after(long, 1, 539, 540), first, "the last");
        assert!(after(short, 2, 0, 540) < first - 50.0, "another thing lit: as wide as its words");
        assert_eq!(after(short, 2, 9, 540), after(short, 2, 0, 540), "10 of 540 after 1 of 540");
        assert_eq!(frame(short, 3, 0, 540, None, long).0, first, "another, its longest place further on: wide enough at once");
        // The seed is worked out once: the next frame's (the nearest places changed as more were found) makes it no narrower.
        assert_eq!(frame(short, 3, 1, 540, None, "").0, first, "kept from its first frame");
        assert_eq!(frame(short, 3, 2, 540, None, short).0, first, "a narrower seed is not asked again");
        // The pointer over the count (between the arrows: → is `SQUARE` wide, a gap each side) is no text cursor.
        let (x, y, _) = frame(short, 2, 9, 540, None, "");
        for dx in [60.0, 75.0, 90.0] {
            let (_, _, look) = frame(short, 2, 9, 540, Some(pos2(x - dx, y)), "");
            assert_ne!(look, egui::CursorIcon::Text, "{dx}");
        }
    }

    /// The line of ticks under the list: with «Выбрать все» only over two blocks shown or more; without it while blocks
    /// are ticked under other words (none shown, or one: «Выбрать все» would tick nothing); none in fair play.
    #[test]
    fn select_all_only_over_blocks_shown() {
        assert_eq!(tick_line(10, 0, false), Some(true), "nothing ticked yet: «Выбрать все» and what the ticks are for");
        assert_eq!(tick_line(10, 2, false), Some(true));
        assert_eq!(tick_line(0, 2, false), Some(false), "two ticked, then «деревня» typed: «Выбрано: 2» and the buttons alone");
        assert_eq!(tick_line(1, 2, false), Some(false), "one block shown has its own tick");
        assert_eq!((tick_line(1, 0, false), tick_line(0, 0, false)), (None, None), "no line for one block or none");
        assert_eq!((tick_line(10, 2, true), tick_line(0, 2, true)), (None, None), "fair play finds no blocks");
    }

    /// With words typed the sections start open, and a click closes one all the same; new words open all again, and
    /// what was turned with nothing typed is kept for when the words go.
    #[test]
    fn typed_sections_close() {
        let mut f = Find::default();
        f.turn("Biomes");
        assert!(f.turned("Biomes"), "nothing typed: opened by hand");
        f.text = "дуб".into();
        assert!(!f.turned("Things"), "words: all open");
        f.turn("Things");
        assert!(f.turned("Things") && !f.turned("Biomes"), "a click closes a section the words opened");
        f.turn("Things");
        assert!(!f.turned("Things"), "and opens it again");
        f.turn("Things");
        f.text = "дубо".into();
        assert!(!f.turned("Things"), "new words: open again");
        f.turn("Things");
        f.text = " дубо ".into();
        assert!(f.turned("Things"), "spaces at the ends are not new words");
        f.turn("Things");
        f.text = "дубо".into();
        assert!(!f.turned("Things"), "the same words without them: as turned with them");
        f.text.clear();
        assert!(f.turned("Biomes") && !f.turned("Things"), "the words gone: as it was before them");
        f.picking = true;
        f.turn("Mobs");
        assert!(f.turned("Mobs") && !f.turned("Biomes"), "the mods to tick open: as with words");
        assert_eq!(f.turned, 7, "each click makes the list again");
    }

    /// Words that find nothing but the containers nobody opened: «Ничего не нашлось», and Enter asks nothing (that line is
    /// never the best one); it is taken once the arrows went to it. With something found, that is the best line.
    #[test]
    fn the_loot_line_is_not_entered() {
        let loot = Row { pick: Some(Pick::Loot), aside: true, ..Row::told(Group::Things, "Неоткрытые хранилища: 3".into(), 0) };
        let mut f = Find { rows: vec![loot.clone()], ..Default::default() };
        assert_eq!(best(&f.rows), None);
        assert!(found_nothing(&f.rows), "«Ничего не нашлось»");
        assert_eq!(chosen_row(&f), None, "Enter asks nothing");
        f.by_hand = true;
        assert_eq!(chosen_row(&f), Some(0), "the arrows went to it");
        let title = Row { count: Some(1), ..Row::told(Group::Biomes, "Биомы".into(), 0) };
        f.rows = vec![title, row(Group::Biomes, "Лес"), loot];
        f.by_hand = false;
        assert_eq!(best(&f.rows), Some(1));
        assert!(!found_nothing(&f.rows));
        assert!(found_nothing(&[]));
    }

    /// Another dimension shown: the layers the spawners lit turned on are still to be put back, and the order of the places
    /// of mobs one rides stays (kept while the world is open).
    #[test]
    fn another_dimension_keeps_the_layers_and_orders() {
        let mut f = Find { lit: Some(Lit::Spawners), layer: Some((false, true)), ..Default::default() };
        f.orders.insert("mobs minecraft:horse".into(), Order::Fast);
        f.new_dim();
        assert_eq!((&f.lit, f.layer), (&None, Some((false, true))), "nothing lit: put back next frame (`lit_now`)");
        assert_eq!(f.orders.get("mobs minecraft:horse"), Some(&Order::Fast));
    }

    /// A frame of `ctx` at `time`, and what `f` does in it.
    fn at<R>(ctx: &egui::Context, time: f64, f: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let (mut f, mut r) = (Some(f), None);
        let mut out = ctx.run_ui(egui::RawInput { time: Some(time), ..Default::default() }, |ui| {
            if let Some(f) = f.take() {
                r = Some(f(ui));
            }
        });
        out.textures_delta.clear(); // no video card here to take the font texture
        r.expect("one pass")
    }

    /// A world of one region (the player in it), its window open and its map read; fair play off.
    fn opened(name: &str) -> (std::path::PathBuf, crate::App) {
        crate::i18n::set("ru");
        let (root, world) = things::tests::made(name);
        things::tests::land(&world, Vec::new());
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        let read = (0..1000).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(10));
            shown.draw(&mut app);
            app.world.win.as_ref().and_then(|w| w.map.as_ref()).is_some_and(|m| m.ready && !m.areas.is_empty() && m.areas.len() == m.present.len())
        });
        assert!(read, "the map is read");
        assert!(!app.world.win.as_ref().unwrap().fair.on);
        (root, app)
    }

    /// A kind of structure lit while the world is still read: its places are found again as regions come — not oftener than
    /// twice a second while more are coming, at once when the last one came — and «k из n» ends as the count.
    #[test]
    fn places_follow_the_regions_read() {
        let (root, mut app) = opened("find-places-follow");
        let ctx = egui::Context::default();
        let w = app.world.win.as_mut().unwrap();
        let village = w.colors.structures.lock().unwrap().id("minecraft:village_plains");
        let area = |x: i32| {
            let mut a = Box::new(Area::default());
            a.starts.push((village, [x, x, x + 24, x + 24, 60, 80]));
            a
        };
        let map = w.map.as_mut().unwrap();
        map.areas.get_mut(&(0, 0)).unwrap().starts.push((village, [16, 16, 40, 40, 60, 80]));
        map.present.extend([(3, 3), (4, 4), (5, 5)]); // still to be read
        let mut time = 1000.0;
        at(&ctx, time, |ui| refresh_kinds(w, ui.ctx()));
        let k = w.find.kinds.iter().find(|k| k.ids.contains(&village)).cloned().expect("the village's kind");
        light(w, Lit::Kind(k.key, k.name, k.ids));
        let mut frame = |w: &mut Win, secs: f64| {
            time += secs;
            at(&ctx, time, |ui| recount(w, ui.ctx()));
            (w.find.count, w.find.spots.len())
        };
        assert_eq!(frame(w, 0.1), (1, 1));
        w.map.as_mut().unwrap().areas.insert((3, 3), area(1600));
        assert_eq!(frame(w, 0.1).1, 2, "a region came: its village is one of the places");
        w.map.as_mut().unwrap().areas.insert((4, 4), area(2100));
        assert_eq!((frame(w, 0.1).1, frame(w, 0.1).1), (2, 2), "not again within half a second while more are read");
        assert_eq!(frame(w, 0.35).1, 3, "then again");
        w.map.as_mut().unwrap().areas.insert((5, 5), area(2600));
        assert_eq!(frame(w, 0.1).1, 4, "the last region: at once");
        assert_eq!(frame(w, 1.0), (4, 4), "the count as the places (the kinds are made again at most once a second)");
        assert_eq!(w.find.at, 0, "the one gone to stays");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Fair play coming on: the spawners lit go out (their layers as they were), a kind of structure lit keeps only the places
    /// it shows, counted so, with no ring round one it hides; a biome lit is counted of the land out of its fog. Another
    /// dimension shown while the spawners are lit puts their layers back too.
    #[test]
    fn fair_play_hides_what_was_lit() {
        let (root, mut app) = opened("find-fair-lit");
        let ctx = egui::Context::default();
        let w = app.world.win.as_mut().unwrap();
        let village = w.colors.structures.lock().unwrap().id("minecraft:village_plains");
        let map = w.map.as_mut().unwrap();
        let here = map.areas.get_mut(&(0, 0)).unwrap();
        here.starts.push((village, [16, 16, 40, 40, 60, 80]));
        here.spawners.push([20, 30, 20]);
        // Biome 200: five chunks here, ten in a region nobody saw.
        for i in 1..=5 {
            (here.biome[i], here.state[i]) = (200, here.state[i] | cut::HERE);
        }
        let mut far = Box::new(Area::default());
        far.starts.push((village, [1600, 1600, 1624, 1624, 60, 80]));
        for i in 0..10 {
            (far.biome[i], far.state[i]) = (200, cut::HERE);
        }
        map.areas.insert((3, 3), far);
        map.biomes.resize(256, 0);
        map.biomes[200] = 15;
        let mut time = 1000.0;
        // Past the kinds' and the places' waits each time.
        let mut frame = |w: &mut Win| {
            time += 1.1;
            at(&ctx, time, |ui| lit_now(ui, w));
        };
        let layers = |w: &Win| (w.layers.structures, w.layers.spawners);
        (w.layers.structures, w.layers.spawners) = (false, false);
        light(w, Lit::Spawners);
        assert_eq!(layers(w), (true, true), "on while the spawners are lit");
        w.find.new_dim();
        frame(w);
        assert_eq!(layers(w), (false, false), "another dimension: put back");
        // Fair play: the players came near the village here, not the one far off.
        light(w, Lit::Spawners);
        w.fair.on = true;
        let m = w.map.as_mut().unwrap();
        (m.fair.near, m.fair.made) = (Some(crate::world::fair::Near::by(&[(1, 1)])), m.fair.made + 1);
        things_view::fair_on(w);
        frame(w);
        assert!(w.find.lit.is_none(), "fair play has no spawners");
        assert_eq!(layers(w), (false, false));
        w.fair.on = false;
        frame(w);
        let k = w.find.kinds.iter().find(|k| k.ids.contains(&village)).cloned().expect("the village's kind");
        light(w, Lit::Kind(k.key, k.name, k.ids));
        frame(w);
        assert_eq!((w.find.count, w.find.spots.len()), (2, 2));
        w.find.at = 1;
        assert_eq!(went_to(w).map(|b| b[0]), Some(1600), "the far one gone to");
        w.fair.on = true;
        assert_eq!(went_to(w), None, "fair play on: no ring round it");
        things_view::fair_on(w);
        assert_eq!((w.find.spots.len(), w.find.at), (1, 0), "only the one it shows");
        frame(w);
        assert_eq!(w.find.count, 1, "counted so");
        w.fair.on = false;
        light(w, Lit::Biome(200));
        frame(w);
        assert_eq!((w.find.count, w.find.spots.len()), (15, 2));
        w.fair.on = true;
        things_view::fair_on(w);
        frame(w);
        assert_eq!((w.find.count, w.find.spots.len()), (5, 1), "fair play: the land out of its fog");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore]
    fn timing_refind() {
        let (root, mut app) = opened("find-timing");
        let w = app.world.win.as_mut().unwrap();
        let village = w.colors.structures.lock().unwrap().id("minecraft:village_plains");
        let map = w.map.as_mut().unwrap();
        map.biomes.resize(256, 0);
        for rx in -14..15 {
            for rz in -14..15 {
                if (rx, rz) == (0, 0) {
                    continue;
                }
                let mut a = Box::new(Area::default());
                for i in 0..1024 {
                    let (cx, cz) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
                    let b = 1 + ((cx.div_euclid(7) * 3 + cz.div_euclid(5) * 7).rem_euclid(4)) as u8;
                    (a.biome[i], a.state[i]) = (b, cut::HERE);
                    map.biomes[b as usize] += 1;
                }
                for k in 0..3 {
                    let x = rx * 512 + k * 150;
                    a.starts.push((village, [x, rz * 512, x + 40, rz * 512 + 40, 60, 80]));
                }
                for k in 0..5 {
                    a.spawners.push([rx * 512 + k * 90, 20, rz * 512 + k * 70]);
                }
                map.areas.insert((rx, rz), a);
            }
        }
        println!("regions {}, chunks of biome 1: {}", map.areas.len(), map.biomes[1]);
        for lit in [Lit::Kind("k".into(), "v".into(), vec![village]), Lit::Spawners, Lit::Biome(1)] {
            w.find.lit = Some(lit.clone());
            let t = std::time::Instant::now();
            for _ in 0..10 {
                find_spots(w);
            }
            println!("{:?}: {} places, {:.2} ms each", lit, w.find.spots.len(), t.elapsed().as_secs_f64() * 100.0);
        }
        w.fair.on = true;
        let m = w.map.as_mut().unwrap();
        m.fair.near = Some(crate::world::fair::Near::by(&[(1, 1)]));
        let t = std::time::Instant::now();
        let mut n = 0;
        for _ in 0..10 {
            n = seen_of(w.map.as_ref().unwrap(), |c| c == 1)[1];
        }
        println!("seen_of one biome: {n}, {:.2} ms each", t.elapsed().as_secs_f64() * 100.0);
        let t = std::time::Instant::now();
        for _ in 0..10 {
            find_spots(w);
        }
        println!("biome places in fair play: {}, {:.2} ms each", w.find.spots.len(), t.elapsed().as_secs_f64() * 100.0);
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// With nothing typed, «Мобы» counts every mob there is, not only those of the kinds listed (`things::LOTS` of them).
    #[test]
    fn every_mob_counted() {
        crate::i18n::set("ru");
        let (root, world) = things::tests::made("find-every-mob");
        things::tests::land(&world, Vec::new());
        let ids: Vec<&'static str> = (0..things::LOTS + 5).map(|k| &*Box::leak(format!("test:mob_{k}").into_boxed_str())).collect();
        let mut all: Vec<_> = ids.iter().enumerate().map(|(k, id)| things::tests::live(id, k as f64, vec![])).collect();
        all.extend([1.0, 2.0].map(|x| things::tests::live("minecraft:cow", x, vec![])));
        things::tests::herd_of(&world, all);
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        let mut shown = crate::testkit::Window::new(&ctx, 1600.0, 900.0);
        app.open_world(&world);
        things::tests::drawn(&mut app, &mut shown, &|_| true);
        let w = app.world.win.as_mut().unwrap();
        things::prepare(w);
        let (rows, found, _) = rows(w);
        assert_eq!((found.mobs.len(), found.more[2]), (things::LOTS, 6), "the kinds listed, and how many more");
        let mobs = rows.iter().find(|r| r.group == Group::Mobs && r.depth == 0).and_then(|r| r.count);
        assert_eq!(mobs, Some(things::LOTS + 7), "every mob");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A block picked in the list, in a survival world: the question first, the words kept till it is said yes to — a
    /// «Не надо» leaves them in the field.
    #[test]
    fn words_stay_till_the_yes() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("find-words-stay");
        let world = root.join("saves/w");
        std::fs::create_dir_all(world.join("region")).unwrap();
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&world);
        let w = app.world.win.as_mut().unwrap();
        w.fair.survival = true;
        let id = "minecraft:diamond_ore".to_string();
        w.hunt.list.push(super::super::blocks::Block { id: id.clone(), ids: vec![id.clone()], name: "Алмазная руда".into(), with: None });
        type_words(w, "алмаз");
        w.find.open = true;
        pick(w, Pick::Block(id.clone()));
        assert_eq!((w.find.text.as_str(), w.find.open, w.hints.asking.map(|a| a.0)), ("алмаз", false, Some(Hint::Blocks)), "asked, the list closed");
        // «Не надо», as `hint_view::ask` takes it.
        assert_eq!(w.hints.answer(false), None);
        w.hunt.asked.clear();
        assert_eq!(w.find.text, "алмаз", "the words stay");
        pick(w, Pick::Block(id));
        assert_eq!(w.hints.answer(true), Some(Hint::Blocks));
        super::super::blocks_view::given(w);
        assert!(w.find.text.is_empty(), "said yes to: the words go");
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }
}
