//! What is in a container, or with a player: read, laid slot by slot as the game (and its mods) lay them, and its things'
//! pictures made, in the background. A thing that holds things (a shulker box, a bundle, a mod's bag) opens as a page of its
//! own over the one it lies in. What the game has not filled yet is drawn as it will be (`world/loot`), once the question
//! is said yes to (`world/hint.rs`). How it looks — `chest_view.rs`; all of it goes when the window closes.

use super::Win;
use crate::world::draw::Colors;
use crate::world::hint::{Gate, Hint};
use crate::world::extra::{self, Place, Slot};
use crate::world::item_icon::{self, SIDE, key};
use crate::world::loot::sealed::{Kind, Sealed};
use crate::world::loot::table::Notes;
use crate::world::loot::{Engine, Untold};
use crate::world::marks::Player;
use crate::world::mob::being::Being;
use crate::world::stack::{self, Extra, Holder, Kit, Stack};
use crate::world::textures::Pictures;
use crate::world::naming::{Names, enchant_key, song};
use crate::world::{item_name, plain};
use eframe::egui;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Pictures a row of the window's texture, and no more of them in it (4 MB).
pub(super) const ROW: usize = 16;
const MOST: usize = 416;

/// What to look into: a block of the world, a player, a cart or boat with a chest (as the view has it).
#[derive(Clone, Debug, PartialEq)]
pub(in crate::world) enum At {
    Block([i32; 3]),
    Player(String), // their id
    Cart(Box<Being>),
}

/// To read in the background.
pub(in crate::world) struct Ask {
    id: u64,
    at: At,
    dim: PathBuf,
    world: PathBuf,
    players: Vec<Player>,
    loot: Option<Loot>,
}

/// What the game has not filled yet is drawn too: by the world's packs, in a dimension (its id).
#[derive(Clone)]
pub(in crate::world) struct Loot {
    engine: Arc<Engine>,
    dim: String,
}

/// Whether what the game has not filled yet may be told now: the one question of `world/hint.rs`.
pub(in crate::world) fn gate(w: &Win) -> Gate {
    w.hints.gate(&w.fair, Hint::Loot)
}

/// «Узнать, что внутри»: told at once, or after the question.
pub(in crate::world) fn ask(w: &mut Win) {
    match gate(w) {
        Gate::Open => given(w),
        Gate::Ask => w.hints.ask(Hint::Loot),
        Gate::Off => {}
    }
}

/// Said yes to: what is open is read again, told this time.
pub(in crate::world) fn given(w: &mut Win) {
    if let Some(c) = w.solid.chest.take() {
        begin(w, c.at, c.dim, c.focus, c.again, c.marked);
    }
    w.solid.look = None;
    super::hud::again(w);
}

/// The loot of a dimension's folder, where it may be told.
pub(in crate::world) fn loot(w: &Win, dim: &Path) -> Option<Loot> {
    let id = w.dims.as_ref()?.iter().find(|d| d.dir == dim)?.id.clone();
    (gate(w) == Gate::Open).then(|| Loot { engine: w.loot.clone(), dim: id })
}

/// What was read, and its things' pictures.
pub(crate) struct Made {
    id: u64,
    seen: Option<Seen>,
}

/// A window's things: what of, and group by group.
pub(super) struct Seen {
    pub of: Of,
    pub groups: Vec<Group>,
    pub coming: Option<Coming>, // the game has not filled it yet
    names: HashMap<String, String>,    // mods' own names of things
    words: HashMap<String, String>,    // and of enchantments
    pub icons: HashMap<String, usize>, // the pictures in the texture, by `key` and `outline_key`
    image: egui::ColorImage,
}

pub(super) enum Of {
    Block(String, Option<String>), // its id, the name a player gave it
    Player(String),
}

/// What the game has not filled yet, and what it will put there, once told.
#[derive(Default)]
pub(super) struct Coming {
    pub brushed: bool,       // suspicious sand or gravel: dug out, not opened
    pub tables: Vec<String>, // the tables it is filled from
    pub told: Option<Told>,  // drawn, after the question
}

/// What is told of it: the notes of its halves together; why not, where it is not, and what may be in it then.
#[derive(Default)]
pub(super) struct Told {
    pub notes: Notes,
    pub untold: Option<Untold>,
    pub could: Vec<String>, // things' ids
    pub loose: bool,        // a mod's: how it lays them is not known, they are listed
    pub version: String,    // of the game
}

/// Slots together, row by row (rows of a body are of different lengths).
pub(super) struct Group {
    pub what: What,
    pub rows: Vec<Vec<Cell>>,
}

/// A slot: what is in it; what a worn one is called and looks like while empty.
#[derive(Clone, Default)]
pub(super) struct Cell {
    pub stack: Option<Stack>,
    pub name: String,
    pub outline: Vec<String>, // its textures, the first there is
    pub coming: bool,         // put there when the game fills it
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum What {
    Plain,
    Worn,
    Hands, // the other hand, and the slots of mods that are not on the body
    Carried,
    Hotbar,
    Ender(String), // a player's name
}

/// The window, asked for and then shown.
pub(super) struct Chest {
    pub id: u64,
    at: At,
    dim: PathBuf,
    pub seen: Option<(Seen, egui::TextureHandle)>,
    pub empty: bool,       // nothing to show there
    pub inner: Vec<Inner>, // things opened one in another
    pub focus: bool,       // just opened by a key: the keyboard goes there
    pub again: bool,       // the mouse turned the eyes before: so it does again once this closes
    pub marked: Vec<Stack>, // the kinds of things looked for: ringed
}

/// Closes what finding opened, and forgets what it told of.
pub(in crate::world) fn shut_found(w: &mut Win) {
    if w.solid.chest.as_ref().is_some_and(|c| !c.marked.is_empty()) {
        w.solid.chest = None;
    }
    w.solid.look = None;
}

/// What is in what finding tells of beside its list.
pub(in crate::world) struct Peek {
    id: u64,
    at: At,
    dim: PathBuf,
    pub(super) seen: Option<(Seen, egui::TextureHandle)>,
}

impl Peek {
    /// Whether it is of this.
    pub(in crate::world) fn is(&self, at: &At) -> bool {
        self.at == *at && self.seen.is_some()
    }
}

/// Reads what is there, to be told beside the list (once for a place).
pub(in crate::world) fn peek_at(w: &mut Win, at: At, dim: PathBuf) {
    if w.solid.look.as_ref().is_some_and(|l| l.at == at && l.dim == dim) {
        return;
    }
    let id = super::fresh();
    w.solid.look = Some(Peek { id, at: at.clone(), dim: dim.clone(), seen: None });
    let loot = loot(w, &dim);
    w.solid.look_ask = Some(Ask { id, at, dim, world: w.dir.clone(), players: w.layer.players.clone(), loot });
}

pub(in crate::world) fn peeked(w: &Win) -> Option<&Peek> {
    w.solid.look.as_ref()
}

/// Whether a stack is of one of these kinds, or has one in it.
pub(super) fn is_marked(s: &Stack, marked: &[Stack]) -> bool {
    !marked.is_empty() && (marked.contains(&crate::world::census::plain(s)) || s.inside.iter().flat_map(|i| &i.items).any(|i| is_marked(i, marked)))
}

/// A thing opened inside the window.
pub(super) struct Inner {
    pub of: Stack,
    pub groups: Vec<Group>,
}

impl Inner {
    pub(super) fn new(of: &Stack) -> Inner {
        let group = |s: &stack::Store| {
            let (cols, slots) = stack::room_in(of, s);
            grid(What::Plain, cols, laid(s.items.clone(), slots))
        };
        Inner { of: of.clone(), groups: of.inside.iter().map(group).collect() }
    }
}

pub(super) fn outline_key(c: &Cell) -> Option<String> {
    c.outline.first().map(|o| format!("slot|{o}"))
}

/// Opens the window of what is at `at`; `by_key`: the keyboard goes on in it; `again`: closed, the mouse turns the eyes again.
pub(in crate::world) fn open(w: &mut Win, at: At, by_key: bool, again: bool) {
    let Some(dim) = w.map.as_ref().map(|m| m.dim.dir.clone()) else { return };
    begin(w, at, dim, by_key, again, Vec::new());
}

/// The same of what is in a dimension's folder, the things looked for ringed.
pub(in crate::world) fn open_marked(w: &mut Win, at: At, dim: PathBuf, marked: Vec<Stack>) {
    begin(w, at, dim, true, false, marked);
}

fn begin(w: &mut Win, at: At, dim: PathBuf, by_key: bool, again: bool, marked: Vec<Stack>) {
    let (world, players, loot) = (w.dir.clone(), w.layer.players.clone(), loot(w, &dim));
    let id = super::fresh();
    w.solid.chest = Some(Chest { id, at: at.clone(), dim: dim.clone(), seen: None, empty: false, inner: Vec::new(), focus: by_key, again, marked });
    w.solid.chest_ask = Some(Ask { id, at, dim, world, players, loot });
}

/// Closes it, or the thing opened last in it: whether there was one.
pub(in crate::world) fn close(ctx: &egui::Context, w: &mut Win) -> bool {
    let back = w.solid.chest.as_mut().is_some_and(|c| c.inner.pop().is_some());
    back || shut(ctx, w)
}

/// Closes it whole: the mouse turns the eyes again, if it did.
pub(super) fn shut(ctx: &egui::Context, w: &mut Win) -> bool {
    let Some(c) = w.solid.chest.take() else { return false };
    if w.solid.open.is_some() && (crate::ui::keyboard_used(ctx) || ctx.input(|i| !i.pointer.any_released())) {
        w.keys_to_map = true;
        ctx.request_repaint();
    }
    if c.again
        && let Some(f) = w.solid.open.as_mut().filter(|o| !o.closing).and_then(|o| o.fly.as_mut())
    {
        super::catch(ctx, f, &mut w.solid.grabbed);
    }
    true
}

/// What a block pointed at is told with: its picture's and its things', the same things together; what the game will put
/// there after them, where it may be told.
pub(super) fn peek(dim: &Path, what: &crate::world::solid::Pointed, loot: Option<&Loot>, colors: &Colors, words: &HashMap<String, String>) -> Seen {
    let holder = what.holds.then(|| stack::holder(dim, what.at)).flatten();
    let name = holder.as_ref().and_then(|h| h.name.clone());
    let (of, coming) = match holder {
        Some(h) => (h.id.clone(), Some(h)),
        None => (what.name.clone(), None),
    };
    let (groups, coming) = summed(coming, loot, dim);
    let coming = coming.or_else(|| what.loot.then(Coming::default));
    let also: Vec<Stack> = what.vault.iter().map(super::vault_view::key).collect();
    seen(Of::Block(of, name), &also, groups, coming, false, colors, words)
}

/// The same of a cart or boat with a chest.
pub(super) fn peek_cart(b: &Being, loot: Option<&Loot>, dim: &Path, colors: &Colors, words: &HashMap<String, String>) -> Seen {
    let (groups, coming) = summed(Some(cart(b)), loot, dim);
    seen(Of::Block(b.id.clone(), b.name.clone()), &[], groups, coming, false, colors, words)
}

/// What a container holds, the same things together; then what the game will put there, the same way.
fn summed(h: Option<Holder>, loot: Option<&Loot>, dim: &Path) -> (Vec<Group>, Option<Coming>) {
    fn sum(all: impl Iterator<Item = Stack>) -> Vec<Stack> {
        let mut out: Vec<Stack> = Vec::new();
        for s in all {
            let same = |o: &&mut Stack| (&o.id, &o.name, &o.own, &o.potion, &o.enchants, &o.inside, o.dye) == (&s.id, &s.name, &s.own, &s.potion, &s.enchants, &s.inside, s.dye);
            match out.iter_mut().find(same) {
                Some(o) => o.n = o.n.saturating_add(s.n),
                None => out.push(s),
            }
        }
        out
    }
    let Some(h) = h else { return (Vec::new(), None) };
    let mut coming = h.loot.then(|| Coming::of(&h));
    let drawn = loot.filter(|_| !h.sealed.is_empty()).map(|l| drawn(l, dim, &h.sealed, &h.items));
    let all = sum(h.items.into_iter().chain(h.more.into_iter().flat_map(|m| m.items)));
    let mut groups = Vec::new();
    if !all.is_empty() {
        groups.push(grid(What::Plain, 9, all.into_iter().map(Some).collect()));
    }
    if let (Some(c), Some((got, told))) = (coming.as_mut(), drawn) {
        let got = sum(got.into_iter().map(|s| Stack { slot: 0, ..s }));
        if !got.is_empty() {
            let cells = got.into_iter().map(|s| Cell { stack: Some(s), coming: true, ..Default::default() }).collect();
            groups.push(rows(What::Plain, 9, cells));
        }
        c.told = Some(told);
    }
    (groups, coming)
}

impl Coming {
    fn of(h: &Holder) -> Coming {
        let brushed = h.sealed.iter().any(|s| s.1.kind == Kind::Brushed);
        Coming { brushed, tables: h.sealed.iter().map(|s| s.1.table.clone()).collect(), told: None }
    }
}

/// What the game will put in the halves of a container not filled yet (`sealed`: the first slot of each, and its loot),
/// each in its slot of the whole; `held`, what is there already. What is told of them.
fn drawn(l: &Loot, dim: &Path, sealed: &[(usize, Sealed)], held: &[Stack]) -> (Vec<Stack>, Told) {
    let biomes = std::cell::OnceCell::new();
    let biome = |at: [i32; 3]| biomes.get_or_init(|| l.engine.biomes(dim)).at(at);
    let mut told = Told { version: l.engine.version().to_string(), ..Default::default() };
    let mut out = Vec::new();
    for (from, s) in sealed {
        let from = *from as i32;
        let size = match s.kind {
            Kind::Slots(n) => i32::from(n),
            Kind::Pot => 1,
            Kind::Brushed | Kind::Mod => 0,
        };
        let taken: Vec<i32> = held.iter().map(|h| h.slot - from).filter(|k| (0..size).contains(k)).collect();
        told.loose |= s.kind == Kind::Mod;
        match l.engine.open(s, &taken, &l.dim, &biome) {
            Ok(d) => {
                told.notes.add(d.notes);
                out.extend(d.items.into_iter().map(|i| Stack { slot: i.slot.saturating_add(from), ..i }));
            }
            Err(u) => {
                if u == Untold::Seed {
                    told.could.extend(l.engine.could(&s.table).into_iter().filter(|c| !told.could.contains(c)).collect::<Vec<_>>());
                }
                told.untold = Some(u);
            }
        }
    }
    (out, told)
}

impl Seen {
    pub(super) fn take_image(&mut self) -> egui::ColorImage {
        std::mem::take(&mut self.image)
    }
}

impl Ask {
    pub(in crate::world) fn make(self, colors: &Colors, words: &HashMap<String, String>) -> Made {
        let (of, groups, coming) = match &self.at {
            At::Block(at) => match stack::holder(&self.dim, *at) {
                Some(h) if h.id.ends_with("ender_chest") => (Of::Block(h.id, h.name), ender(&self.world, &self.players), None),
                Some(h) => block(h, self.loot.as_ref(), &self.dim),
                None => return Made { id: self.id, seen: ender_here(&self, colors, words) },
            },
            At::Cart(b) => block(cart(b), self.loot.as_ref(), &self.dim),
            At::Player(id) => match stack::kit(&self.world, id) {
                Some(k) => {
                    let name = self.players.iter().find(|p| p.uuid == *id).map(|p| p.name.clone()).unwrap_or_default();
                    let code = crate::i18n::game_code();
                    let slots = colors.extras.get_or_init(|| extra::read(colors, &self.world, code));
                    // Slots saved that no file tells of: named as their mods name them.
                    let wanted = k.extra.iter().filter_map(|e| extra::other(&e.of, &e.key)).map(|o| o.0).collect::<HashSet<_>>();
                    let known = k.extra.iter().all(|e| e.of == "trinkets" && slots.iter().any(|s| s.key == e.key));
                    let named = if known { HashMap::new() } else { colors.words_of_any(code, &wanted) };
                    (Of::Player(name.clone()), kit(k, &name, slots, &named), None)
                }
                None => return Made { id: self.id, seen: None },
            },
        };
        Made { id: self.id, seen: Some(seen(of, &[], groups, coming, true, colors, words)) }
    }
}

/// An ender chest has nothing of its own: each player's is with them.
fn ender_here(ask: &Ask, colors: &Colors, words: &HashMap<String, String>) -> Option<Seen> {
    let At::Block(at) = ask.at else { return None };
    let what = crate::world::solid::pointed(&ask.dim, at).filter(|p| p.name.ends_with("ender_chest"))?;
    Some(seen(Of::Block(what.name, None), &[], ender(&ask.world, &ask.players), None, true, colors, words))
}

/// A container's slots; what the game will put in those it has not filled yet each in its slot, where it may be told (a
/// brushed block's one thing, a mod's listed after the rest: their slots are not known).
fn block(h: Holder, loot: Option<&Loot>, dim: &Path) -> (Of, Vec<Group>, Option<Coming>) {
    let mut coming = h.loot.then(|| Coming::of(&h));
    let drawn = loot.filter(|_| !h.sealed.is_empty()).map(|l| drawn(l, dim, &h.sealed, &h.items));
    let mut cells: Vec<Cell> = laid(h.items, h.slots).into_iter().map(|stack| Cell { stack, ..Default::default() }).collect();
    let mut loose = Vec::new();
    if let (Some(c), Some((got, told))) = (coming.as_mut(), drawn) {
        for s in got {
            let at = usize::try_from(s.slot).ok().filter(|_| !told.loose && !c.brushed);
            let cell = Cell { stack: Some(s), coming: true, ..Default::default() };
            match at.and_then(|k| cells.get_mut(k)).filter(|c| c.stack.is_none()) {
                Some(place) => *place = cell,
                None => loose.push(cell),
            }
        }
        c.told = Some(told);
    }
    let mut groups = Vec::new();
    if !cells.is_empty() {
        groups.push(rows(What::Plain, h.cols.max(1), cells));
    }
    if !loose.is_empty() {
        groups.push(rows(What::Plain, 9, loose));
    }
    for s in h.more {
        let (cols, slots) = stack::room("", &s.items);
        groups.push(grid(What::Plain, cols, laid(s.items, slots)));
    }
    (Of::Block(h.id, h.name), groups, coming)
}

/// A cart's or boat's things as a container's: its slots as the game has them.
fn cart(b: &Being) -> Holder {
    let (cols, slots) = if b.id.ends_with("hopper_minecart") { (5, 5) } else { (9, 27) };
    let sealed = b.sealed.iter().map(|s| (0, (**s).clone())).collect();
    Holder { id: b.id.clone(), name: b.name.clone(), cols, slots, items: b.inside.clone(), loot: b.is.loot || b.sealed.is_some(), sealed, ..Default::default() }
}

/// Whether a cart or boat opens as a container.
pub(super) fn is_cart(b: &Being) -> bool {
    let path = b.id.rsplit(':').next().unwrap_or(&b.id);
    b.sealed.is_some() || matches!(path, "chest_minecart" | "hopper_minecart") || path.ends_with("_chest_boat") || path.ends_with("_chest_raft")
}

/// The stacks each in its slot; one after another where they do not say (or say the same).
fn laid(items: Vec<Stack>, slots: usize) -> Vec<Option<Stack>> {
    let mut out = vec![None; slots];
    let mut taken = HashSet::new();
    let clear = items.iter().all(|s| taken.insert(s.slot));
    for (k, s) in items.into_iter().enumerate() {
        let n = if clear { usize::try_from(s.slot).ok() } else { Some(k) };
        if let Some(place) = n.and_then(|n| out.get_mut(n)) {
            *place = Some(s);
        }
    }
    out
}

fn grid(what: What, cols: usize, slots: Vec<Option<Stack>>) -> Group {
    rows(what, cols, slots.into_iter().map(|stack| Cell { stack, ..Default::default() }).collect())
}

fn rows(what: What, cols: usize, cells: Vec<Cell>) -> Group {
    Group { what, rows: cells.chunks(cols.max(1)).map(<[Cell]>::to_vec).collect() }
}

fn kit(mut k: Kit, name: &str, slots: &[Slot], named: &HashMap<String, String>) -> Vec<Group> {
    let mut carried = laid(std::mem::take(&mut k.items), 36);
    let hotbar: Vec<Option<Stack>> = carried.drain(..9).collect();
    let ender = std::mem::take(&mut k.ender);
    let mut groups = worn(k, slots, named);
    groups.push(grid(What::Carried, 9, carried));
    groups.push(grid(What::Hotbar, 9, hotbar));
    if !ender.is_empty() {
        groups.push(grid(What::Ender(name.to_string()), 9, laid(ender, 27)));
    }
    groups
}

/// What is worn: part of the body by part, each with the slots mods add to it; beside it the hands and the rest. Without such
/// slots in a row, as there are four.
fn worn(k: Kit, slots: &[Slot], named: &HashMap<String, String>) -> Vec<Group> {
    let mut left = k.extra;
    let mut more: Vec<(Place, Cell)> = Vec::new();
    let mut put = |place: Place, name: String, outline: Vec<String>, count: usize, items: Vec<Stack>| {
        let most = items.iter().map(|s| s.slot.saturating_add(1)).max().unwrap_or(0).clamp(0, 64) as usize;
        more.extend(laid(items, count.max(most)).into_iter().map(|stack| (place, Cell { stack, name: name.clone(), outline: outline.clone(), coming: false })));
    };
    let own = |e: &Extra, s: &Slot| e.of == "trinkets" && e.key == s.key;
    for s in slots {
        let name = s.name.clone().unwrap_or_else(|| plain(s.key.rsplit('/').next().unwrap_or(&s.key)));
        let mut take = |look: bool| {
            let at = left.iter().position(|e| own(e, s) && e.look == look);
            at.map(|at| left.remove(at).items).unwrap_or_default()
        };
        let (items, seen) = (take(false), take(true));
        put(s.place, capital(&name), textures(&s.icon), s.count, items);
        if !seen.is_empty() {
            put(s.place, t!("world_map-3d-chest-look", name = capital(&name)), textures(&s.icon), 0, seen);
        }
    }
    for e in left {
        let known = extra::other(&e.of, &e.key);
        // A mod that keeps much in the player's file keeps it for itself (what was lost at a death, say): not worn.
        if known.is_none() && (e.items.len() > 4 || ["death", "grave", "corpse", "history", "backup"].iter().any(|w| e.key.to_ascii_lowercase().contains(w) || e.of.contains(w))) {
            continue;
        }
        let (word, icon) = known.unwrap_or_default();
        let last = e.key.rsplit('/').next().filter(|n| !n.is_empty()).unwrap_or(&e.of);
        let name = capital(&named.get(&word).cloned().unwrap_or_else(|| plain(last)));
        put(extra::place(&e.key), if e.look { t!("world_map-3d-chest-look", name = name) } else { name }, textures(&icon), 0, e.items);
    }
    let of = |p: Place| more.iter().filter(move |m| m.0 == p).map(|m| m.1.clone());
    let [head, chest, legs, feet] = k.worn;
    let body = [(Place::Head, "head", "helmet", head), (Place::Chest, "chest", "chestplate", chest), (Place::Legs, "legs", "leggings", legs), (Place::Feet, "feet", "boots", feet)];
    let own = |name: &str, piece: &str, stack: Option<Stack>| {
        let outline = vec![format!("minecraft:gui/sprites/container/slot/{piece}"), format!("minecraft:item/empty_armor_slot_{piece}")];
        Cell { stack, name: t!("world_map-3d-chest-place", place = name), outline, coming: false }
    };
    let other = own("hand", "shield", k.hand);
    if more.is_empty() {
        let row = body.into_iter().map(|(_, name, piece, s)| own(name, piece, s)).collect();
        return vec![Group { what: What::Worn, rows: vec![row] }, Group { what: What::Hands, rows: vec![vec![other]] }];
    }
    let mut rows = Vec::new();
    for (place, name, piece, s) in body {
        let row: Vec<Cell> = std::iter::once(own(name, piece, s)).chain(of(place)).collect();
        rows.extend(row.chunks(5).map(<[Cell]>::to_vec));
    }
    let wide = 8 - rows.iter().map(Vec::len).max().unwrap_or(1);
    let mut hands = Vec::new();
    for row in [std::iter::once(other).chain(of(Place::Offhand)).collect::<Vec<_>>(), of(Place::Hand).collect(), of(Place::Other).collect()] {
        hands.extend(row.chunks(wide).map(<[Cell]>::to_vec));
    }
    vec![Group { what: What::Worn, rows }, Group { what: What::Hands, rows: hands }]
}

/// Where a slot's picture may be: a sprite since 1.21.4, a texture before.
fn textures(icon: &str) -> Vec<String> {
    if icon.is_empty() {
        return Vec::new();
    }
    let (ns, path) = icon.split_once(':').unwrap_or(("minecraft", icon));
    let path = path.trim_start_matches("textures/").trim_end_matches(".png");
    vec![format!("{ns}:gui/sprites/{path}"), format!("{ns}:{path}")]
}

/// Mods name their slots with a small letter at times.
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The players' ender chests with something in them.
fn ender(world: &std::path::Path, players: &[Player]) -> Vec<Group> {
    let of = |p: &Player| stack::kit(world, &p.uuid).filter(|k| !k.ender.is_empty()).map(|k| grid(What::Ender(p.name.clone()), 9, laid(k.ender, 27)));
    players.iter().filter_map(of).take(4).collect()
}

/// The window's things with their pictures (`deep`: what is in them too; `also`: of what is told beside them), and the
/// names the game's own words do not have.
fn seen(of: Of, also: &[Stack], groups: Vec<Group>, coming: Option<Coming>, deep: bool, colors: &Colors, words: &HashMap<String, String>) -> Seen {
    fn all<'a>(s: &'a Stack, out: &mut Vec<&'a Stack>) {
        out.push(s);
        s.inside.iter().flat_map(|i| &i.items).for_each(|i| all(i, out));
    }
    // The block itself has a picture too.
    let itself = match &of {
        Of::Block(id, _) => Some(Stack { id: id.clone(), n: 1, ..Default::default() }),
        Of::Player(_) => None,
    };
    let cells = || groups.iter().flat_map(|g| g.rows.iter().flatten());
    let mut stacks: Vec<&Stack> = itself.iter().chain(also).collect(); // and what is told beside it (a vault's key)
    // What is seen at once first: there may not be room for all that is inside.
    stacks.extend(cells().filter_map(|c| c.stack.as_ref()));
    let first = stacks.len();
    for k in 0..if deep { first } else { 0 } {
        stacks[k].inside.iter().flat_map(|i| &i.items).for_each(|i| all(i, &mut stacks));
    }
    let ids: Vec<&str> = stacks.iter().map(|s| s.id.as_str()).collect();
    let code = crate::i18n::game_code();
    // What may be in it, where what is is not known: named too.
    let could = coming.as_ref().and_then(|c| c.told.as_ref()).map_or(&[][..], |t| &t.could[..]);
    let ids: Vec<&str> = ids.into_iter().chain(could.iter().map(String::as_str)).collect();
    let names = colors.mod_names(code, &ids);
    // Enchantments of mods and data packs, songs, things with a name of their own: as their mod names them.
    let of_mod = |s: &&Stack| {
        let enchants = s.enchants.iter().filter_map(|(id, _)| id.split_once(':').map(|(ns, p)| (ns.to_string(), enchant_key(ns, p))));
        let own = s.own.iter().filter_map(|k| Some((k.split('.').nth(1)?.to_string(), k.clone())));
        let song = song(s).and_then(|k| Some((k.split('.').nth(1)?.to_string(), k)));
        enchants.chain(own).chain(song).collect::<Vec<_>>()
    };
    let keys: Vec<(String, String)> = stacks.iter().flat_map(of_mod).filter(|(_, k)| !words.contains_key(k)).collect();
    let own = colors.mod_words(code, &keys);
    // Each thing's picture once, in one texture.
    let (game, mods) = colors.jars();
    let mut pictures = Pictures::new(game, mods);
    let mut icons = HashMap::new();
    let mut made: Vec<Vec<u8>> = Vec::new();
    for c in cells() {
        if let Some(k) = outline_key(c).filter(|k| !icons.contains_key(k))
            && let Some(px) = item_icon::outline(&mut pictures, &c.outline)
        {
            icons.insert(k, made.len());
            made.push(px);
        }
    }
    let mut tried = HashSet::new(); // one with no picture is not looked for again
    for s in &stacks {
        let k = key(s);
        if made.len() < MOST
            && tried.insert(k.clone())
            && let Some(px) = item_icon::icon(&mut pictures, s)
        {
            icons.insert(k, made.len());
            made.push(px);
        }
    }
    let rows = made.len().div_ceil(ROW).max(1);
    let (wide, high) = (ROW * SIDE, rows * SIDE);
    let mut px = vec![0u8; wide * high * 4];
    for (n, icon) in made.iter().enumerate() {
        for y in 0..SIDE {
            let from = ((n / ROW * SIDE + y) * wide + n % ROW * SIDE) * 4;
            px[from..from + SIDE * 4].copy_from_slice(&icon[y * SIDE * 4..(y + 1) * SIDE * 4]);
        }
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([wide, high], &px);
    Seen { of, groups, coming, names, words: own, icons, image }
}

/// What was read: to the window, if it is still wanted.
pub(in crate::world) fn arrived(w: &mut Win, ctx: &egui::Context, made: Made) {
    if let Some(l) = w.solid.look.as_mut().filter(|l| l.id == made.id) {
        l.seen = made.seen.map(|mut s| {
            let image = s.take_image();
            (s, ctx.load_texture("world-things-peek", image, egui::TextureOptions::LINEAR))
        });
        return;
    }
    let Some(c) = w.solid.chest.as_mut().filter(|c| c.id == made.id) else { return };
    match made.seen {
        Some(mut s) => {
            let image = s.take_image();
            let texture = ctx.load_texture("world-things", image, egui::TextureOptions::LINEAR);
            c.seen = Some((s, texture));
        }
        None => c.empty = true,
    }
}

pub(super) fn title(s: &Seen, words: &HashMap<String, String>) -> String {
    match &s.of {
        Of::Block(_, Some(name)) => name.clone(),
        Of::Block(id, None) => s.names.get(id).cloned().unwrap_or_else(|| item_name(words, id)),
        Of::Player(name) if name.is_empty() => t!("world_map-3d-chest-player"),
        Of::Player(name) => name.clone(),
    }
}

impl Seen {
    pub(super) fn names<'a>(&'a self, words: &'a HashMap<String, String>) -> Names<'a> {
        Names { things: &self.names, own: &self.words, game: words }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Things each in its slot (one after another where they say the same); a player's kit in the game's order.
    #[test]
    fn slots_and_words() {
        let at = |slot, id: &str| Stack { slot, id: id.into(), n: 1, ..Default::default() };
        let l = laid(vec![at(2, "a"), at(9, "b"), at(-1, "c")], 5);
        assert_eq!(l.iter().map(|s| s.is_some()).collect::<Vec<_>>(), [false, false, true, false, false]);
        assert_eq!(laid(vec![at(0, "a"), at(0, "b")], 3).iter().flatten().count(), 2);
        let size = |g: &Group| (g.what.clone(), g.rows.iter().map(Vec::len).collect::<Vec<_>>());
        let groups = kit(Kit { items: vec![at(0, "hot"), at(9, "first")], ender: vec![at(1, "e")], ..Default::default() }, "Steve", &[], &HashMap::new());
        assert_eq!(groups.iter().map(size).collect::<Vec<_>>(), [(What::Worn, vec![4]), (What::Hands, vec![1]), (What::Carried, vec![9; 3]), (What::Hotbar, vec![9]), (What::Ender("Steve".into()), vec![9; 3])]);
        assert!(groups[2].rows[0][0].stack.is_some() && groups[3].rows[0][0].stack.is_some());
    }

    /// A body with the slots mods add: each part with its own, the hands and the rest beside; what a mod keeps that is not worn
    /// left out.
    #[test]
    fn a_body_with_slots_of_mods() {
        let item = |slot, id: &str| Stack { slot, id: id.into(), n: 1, ..Default::default() };
        let had = |of: &str, key: &str, look, items| Extra { of: of.into(), key: key.into(), look, items };
        let slot = |key: &str, place, count| extra::tests::slot(key, place, count);
        let slots = [slot("chest/necklace", Place::Chest, 1), slot("chest/cape", Place::Chest, 1), slot("hand/ring", Place::Hand, 2), slot("spell/book", Place::Other, 1)];
        let k = Kit {
            extra: vec![had("trinkets", "chest/cape", false, vec![item(0, "m:cape")]), had("trinkets", "hand/ring", false, vec![item(2, "m:ring")]), had("curios", "charm", false, vec![item(0, "m:charm")]), had("graves", "death_items", false, vec![item(0, "m:lost")])],
            ..Default::default()
        };
        let groups = worn(k, &slots, &HashMap::from([("curios.identifier.charm".to_string(), "charm".to_string())]));
        assert_eq!(groups[0].rows.iter().map(Vec::len).collect::<Vec<_>>(), [1, 3, 1, 1]);
        assert_eq!(groups[1].rows.iter().map(Vec::len).collect::<Vec<_>>(), [1, 3, 2]);
        assert!(groups[0].rows[1][1].stack.is_none() && groups[0].rows[1][2].stack.as_ref().is_some_and(|s| s.id == "m:cape"));
        assert_eq!((groups[0].rows[1][1].name.as_str(), groups[1].rows[2][1].name.as_str()), ("Necklace", "Charm"));
        assert_eq!(textures("trinkets:container/slots/cape")[0], "trinkets:gui/sprites/container/slots/cape");
    }

    /// A bag opens as a page of its own; its things have pictures too.
    #[test]
    fn a_thing_with_things() {
        let dir = crate::testkit::temp("chest-bag");
        let colors = Colors::new(Some(crate::world::textures::tests::jar(&dir)), Vec::new(), &dir);
        let stone = Stack { slot: 1, id: "minecraft:stone".into(), n: 5, ..Default::default() };
        let bag = Stack { id: "minecraft:bundle".into(), n: 1, inside: vec![stack::Store { key: "bundle_contents".into(), items: vec![Stack { slot: 0, ..stone.clone() }, stone] }], ..Default::default() };
        let (of, groups, coming) = block(Holder { id: "minecraft:chest".into(), cols: 9, slots: 27, items: vec![bag.clone()], ..Default::default() }, None, &dir);
        let s = seen(of, &[], groups, coming, true, &colors, &HashMap::new());
        assert!(s.icons.contains_key(&key(&bag.inside[0].items[0])));
        assert_eq!(Inner::new(&bag).groups[0].rows.iter().map(Vec::len).collect::<Vec<_>>(), [2]);
        assert!(s.names(&HashMap::new()).told(&bag).contains('5'));
        let words = HashMap::from([("jukebox_song.minecraft.cat".to_string(), "C418 - cat".to_string()), ("item.m.book".to_string(), "Book of Fire".to_string())]);
        let disc = Stack { id: "minecraft:music_disc_cat".into(), n: 1, ..Default::default() };
        assert_eq!(s.names(&words).lines(&disc), [("C418 - cat".to_string(), true)]);
        let book = |own: &str| s.names(&words).thing(&Stack { id: "m:spell_book".into(), own: Some(own.into()), ..Default::default() });
        assert_eq!((book("item.m.book"), book("Old tome"), book("item.m.unknown")), ("Book of Fire".into(), "Old tome".into(), "Spell book".into()));
    }

    /// What is in a chest, with its pictures in one texture.
    #[test]
    fn things_and_their_pictures() {
        let dir = crate::testkit::temp("chest-window");
        let jar = crate::world::textures::tests::jar(&dir);
        let colors = Colors::new(Some(jar), Vec::new(), &dir);
        let h = Holder { id: "minecraft:chest".into(), cols: 9, slots: 27, items: vec![Stack { slot: 3, id: "minecraft:stone".into(), n: 64, ..Default::default() }, Stack { slot: 4, id: "minecraft:no_such".into(), n: 1, ..Default::default() }], ..Default::default() };
        let (of, groups, coming) = block(h, None, &dir);
        let s = seen(of, &[], groups, coming, true, &colors, &HashMap::new());
        assert_eq!((s.icons.len(), s.image.size, s.groups[0].rows.len()), (2, [ROW * SIDE, SIDE], 3), "the stone's and the chest's own");
        assert_eq!(title(&s, &HashMap::new()), "Chest");
    }
}
