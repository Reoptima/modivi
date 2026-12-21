//! The far land's tiles of blocks (`world/lod.rs`) round the square: which are wanted, which are being made, which are on the
//! graphics card. A tile is shown once the rings behind it (`far.rs`) are made without the land under it, so that the two do
//! not lie one over the other.

use super::{NETHER, Solid, Win};
use crate::world::draw::Colors;
use crate::world::lod::{self, Key, Library, Shared, TILE, Tile};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// How far tiles of 2 and of 4 blocks a cell go from the square's middle, for each choice of how fine the far land is (the
/// first: none, the rings alone).
pub(super) const REACH: [(i32, i32); 3] = [(0, 0), (320, 832), (576, 1344)];
/// How many are made at once; while the game is open, one, and none beside a square.
const BUSY: usize = 3;

/// A tile's way: being made, nothing there, or on the card (its height from and to).
#[derive(Clone, Copy, PartialEq)]
enum State {
    Asked,
    Empty,
    Made(i32, i32),
}

/// What the paint callback takes to the card.
#[derive(Default)]
pub(super) struct Card {
    put: Vec<Tile>,
    drop: Vec<Key>,
    pub lods: Option<crate::os::Lods>,
}

impl Card {
    /// A tile is let go. One made and not on the card yet is not put there; its pictures are: those after it count on them.
    fn gone(&mut self, k: Key) {
        self.put.iter_mut().filter(|t| t.key == k).for_each(|t| t.faces.clear());
        self.drop.push(k);
    }
}

/// The tiles of the view.
#[derive(Default)]
pub(super) struct Tiles {
    view: u64, // of which opening of the view (`super::fresh`, set by `clear` before the first ask): what comes for another is thrown away
    dim: String,
    lib: Option<Shared>,
    have: HashMap<Key, State>,
    stale: HashSet<Key>, // written by the game since: made again
    pub shown: HashSet<(i32, i32)>, // the places the rings leave out: shown of blocks
    pub changed: bool, // a tile came or went: the rings are to be made again
    pub focus: Option<((i32, i32), u8, f64)>, // looked at from near: where, how fine, till when
    pub card: Arc<Mutex<Card>>,
}

/// A tile to make in the background.
pub(in crate::world) struct Ask {
    pub view: u64,
    pub key: Key,
    dim: PathBuf,
    lib: Shared,
}

impl Ask {
    pub(in crate::world) fn make(&self, colors: &Colors) -> Option<Tile> {
        lod::build(&self.dim, self.key, colors, &self.lib)
    }
}

impl Tiles {
    /// All let go: the view is closed, or another dimension's.
    pub fn clear(&mut self) {
        *self = Tiles { view: super::fresh(), ..Default::default() };
    }

    /// The places of those that are made: what the rings leave out.
    pub fn made(&self) -> HashSet<(i32, i32)> {
        self.have.iter().filter(|(_, s)| **s != State::Asked).map(|(k, _)| (k.0, k.1)).collect()
    }

    /// Whether there is any on the card.
    pub fn any(&self) -> bool {
        self.have.values().any(|s| matches!(s, State::Made(..)))
    }

    /// The game wrote these chunks.
    pub fn written(&mut self, chunks: &[(i32, i32)]) {
        for k in self.have.keys() {
            if chunks.iter().any(|c| (c.0 >> 4, c.1 >> 4) == (k.0, k.1)) {
                self.stale.insert(*k);
            }
        }
    }

    /// The ones in sight: their places, for the card. `out`: which side of the view's planes a box is wholly on the far side of.
    pub fn in_sight(&self, out: &dyn Fn([f32; 3], [f32; 3]) -> bool) -> Vec<Key> {
        // Of a place made in two sizes, the finer.
        let finer = |k: &Key| (0..k.2).any(|v| matches!(self.have.get(&(k.0, k.1, v)), Some(State::Made(..))));
        let seen = |(k, s): (&Key, &State)| match s {
            State::Made(low, high) if self.shown.contains(&(k.0, k.1)) && !finer(k) => {
                let min = [(k.0 * TILE) as f32, *low as f32, (k.1 * TILE) as f32];
                let max = [min[0] + TILE as f32, *high as f32, min[2] + TILE as f32];
                (!out(min, max)).then_some(*k)
            }
            _ => None,
        };
        self.have.iter().filter_map(seen).collect()
    }
}

/// What to make next, the nearest to the square first; what is far from it goes.
pub(in crate::world) fn asks(w: &mut Win, now: f64) -> Vec<Ask> {
    let fine = w.solid.looks.fine.min(REACH.len() - 1);
    let (near, far) = REACH[fine];
    let Some(map) = w.map.as_ref() else { return Vec::new() };
    let Solid { open, tiles, .. } = &mut w.solid;
    let here = open.as_ref().filter(|o| o.dim == map.dim.id && o.shape.is_some() && !o.closing);
    let Some(o) = here.filter(|_| far > 0 && map.dim.id != NETHER) else {
        if !tiles.have.is_empty() && (open.is_none() || far == 0) {
            tiles.clear();
            tiles.changed = true;
        }
        return Vec::new();
    };
    if tiles.dim != o.dim {
        tiles.clear();
        tiles.dim = o.dim.clone();
    }
    let span = o.span();
    let mut want = lod::wanted(span, near, far);
    tiles.focus = tiles.focus.filter(|f| now < f.2);
    if let Some((at, v, _)) = tiles.focus {
        lod::focused(&mut want, span, at, v);
    }
    // Those a little out of reach stay: one turns back as often as not. So does one whose place is being made in another size.
    let want_of: HashMap<(i32, i32), u8> = want.iter().map(|k| ((k.0, k.1), k.2)).collect();
    let about: HashSet<(i32, i32)> = lod::wanted(span, 0, far + TILE / 2).iter().map(|k| (k.0, k.1)).collect();
    let made = |k: &Key| matches!(tiles.have.get(k), Some(s) if *s != State::Asked);
    let stays = |k: &Key| match want_of.get(&(k.0, k.1)) {
        Some(&v) => v == k.2 || !made(&(k.0, k.1, v)),
        None => about.contains(&(k.0, k.1)) || under(*k, span),
    };
    let gone: Vec<Key> = tiles.have.keys().filter(|k| !stays(k)).copied().collect();
    for k in gone {
        tiles.have.remove(&k);
        if !tiles.have.keys().any(|o| (o.0, o.1) == (k.0, k.1)) {
            tiles.changed |= tiles.shown.remove(&(k.0, k.1));
        }
        if let Ok(mut c) = tiles.card.lock() {
            c.gone(k);
        }
    }
    let busy = tiles.have.values().filter(|s| **s == State::Asked).count();
    let making = o.next.as_ref().is_some_and(|n| n.made.is_none());
    let most = most(w.live.gives_way(), making);
    let lib = tiles.lib.get_or_insert_with(|| Arc::new(Library::new(&w.colors))).clone();
    let mut todo: Vec<Key> = want.into_iter().filter(|k| !tiles.have.contains_key(k)).collect();
    todo.extend(tiles.stale.iter().filter(|k| matches!(tiles.have.get(k), Some(s) if *s != State::Asked)).copied());
    let mut out = Vec::new();
    for key in todo.into_iter().take(most.saturating_sub(busy)) {
        if !tiles.stale.remove(&key) {
            tiles.have.insert(key, State::Asked);
        }
        out.push(Ask { view: tiles.view, key, dim: map.dim.dir.clone(), lib: lib.clone() });
    }
    out
}

/// How many tiles may be in the making: `game` — the game is open, `making` — a square is being made.
fn most(game: bool, making: bool) -> usize {
    match (game, making) {
        (false, _) => BUSY,
        (true, making) => !making as usize,
    }
}

/// Whether a tile is wholly under the square.
fn under(k: Key, span: [i32; 4]) -> bool {
    let (x, z) = (k.0 * TILE, k.1 * TILE);
    x >= span[0] && z >= span[1] && x + TILE <= span[2] && z + TILE <= span[3]
}

/// A tile made: to the card, if it is still wanted.
pub(in crate::world) fn arrived(w: &mut Win, view: u64, key: Key, tile: Option<Tile>) {
    let t = &mut w.solid.tiles;
    if view != t.view || !t.have.contains_key(&key) {
        return;
    }
    let state = match &tile {
        Some(tile) if !tile.faces.is_empty() => State::Made(tile.low, tile.low + ((tile.high as i32) << key.2)),
        _ => State::Empty,
    };
    t.have.insert(key, state);
    t.changed = true;
    if let (Some(tile), Ok(mut c)) = (tile, t.card.lock()) {
        c.put.push(tile);
    }
}

/// In the paint callback: what came goes to the card, what went is taken off it.
pub(super) fn to_card(card: &mut Card, gl: &Arc<eframe::glow::Context>) {
    if card.put.is_empty() && card.drop.is_empty() {
        return;
    }
    let lods = card.lods.get_or_insert_with(|| crate::os::Lods::new(gl));
    // What went first: it may have come again since.
    for k in card.drop.drain(..) {
        lods.drop_tile(k);
    }
    for t in card.put.drain(..) {
        if let Some((levels, from)) = &t.pictures {
            lods.add_pictures(levels, *from);
        }
        let at = [(t.key.0 * TILE) as f32, t.low as f32, (t.key.1 * TILE) as f32];
        lods.put(t.key, &t.faces, at, (1 << t.key.2) as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tile let go and made again before it is drawn is there; one let go before it was drawn is not, but its pictures are.
    #[test]
    fn gone_and_back() {
        let tile = |key: Key| Tile { key, faces: vec![1; 16], low: 0, high: 1, pictures: Some((Vec::new(), 1)) };
        let mut c = Card::default();
        c.put.push(tile((0, 0, 1)));
        c.gone((0, 0, 1));
        c.gone((1, 0, 1));
        c.put.push(tile((1, 0, 1)));
        assert_eq!(c.drop, [(0, 0, 1), (1, 0, 1)]);
        assert_eq!(c.put.iter().map(|t| (t.faces.len(), t.pictures.is_some())).collect::<Vec<_>>(), [(0, true), (16, true)]);
        assert_eq!([most(false, false), most(false, true), most(true, false), most(true, true)], [BUSY, BUSY, 1, 0]);
    }

    /// Each opening of the view counts apart in every window: a tile made for a closed window's is not taken by the next.
    #[test]
    fn views_apart() {
        let (mut before, mut after) = (Tiles::default(), Tiles::default());
        before.clear();
        after.clear();
        assert_ne!(before.view, after.view);
    }
}
