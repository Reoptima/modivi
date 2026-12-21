//! How the game lays what a table gives in a container (26.3, `LootTable.fill`): the free slots are shuffled; stacks
//! are split while there are more free slots than stacks; all are shuffled again and put in the free slots from the
//! end of their list. What does not fit is lost (the game only warns of it).

use super::random::{Random, between, shuffle};
use crate::world::stack::{Stack, most};

/// `got` laid in a container of `size` slots, of which `taken` hold something already: each stack with its slot, in
/// the order the game puts them, and how many stacks found no room. A stack is no bigger than a slot holds
/// (`LootTable.createStackSplitter` saw to it).
pub fn lay<R: Random + ?Sized>(mut got: Vec<Stack>, size: usize, taken: &[i32], r: &mut R) -> (Vec<Stack>, usize) {
    let mut free: Vec<i32> = (0..size as i32).filter(|s| !taken.contains(s)).collect();
    shuffle(&mut free, r);
    split(&mut got, free.len(), r);
    let lost = got.len().saturating_sub(free.len());
    let mut out = Vec::with_capacity(got.len().min(free.len()));
    for mut s in got {
        let Some(slot) = free.pop() else { break };
        s.slot = slot;
        out.push(s);
    }
    (out, lost)
}

/// `LootTable.shuffleAndSplitItems`: stacks of more than one are taken aside; while free slots outnumber all stacks,
/// one of them is split in two, each part going back aside (if still more than one, by a coin) or to the rest.
fn split<R: Random + ?Sized>(got: &mut Vec<Stack>, slots: usize, r: &mut R) {
    let mut aside = Vec::new();
    let mut rest = Vec::with_capacity(got.len());
    for s in got.drain(..) {
        match s.n {
            ..=0 => {}
            1 => rest.push(s),
            _ => aside.push(s),
        }
    }
    while slots as i64 - rest.len() as i64 - aside.len() as i64 > 0 && !aside.is_empty() {
        let at = between(r, 0, aside.len() as i32 - 1).unwrap_or(0) as usize;
        let mut s = aside.remove(at);
        let taken = between(r, 1, (s.n / 2).min(i32::MAX as i64) as i32).unwrap_or(1) as i64;
        let mut part = s.clone();
        part.n = taken;
        s.n -= taken;
        for p in [s, part] {
            if p.n > 1 && r.boolean() { aside.push(p) } else { rest.push(p) }
        }
    }
    rest.append(&mut aside);
    shuffle(&mut rest, r);
    *got = rest;
}

/// `LootTable.createStackSplitter`: a stack bigger than a slot holds is handed over in full slots and the rest.
pub fn in_slots(s: Stack, out: &mut Vec<Stack>) {
    let most = most(&s.id).max(1) as i64;
    if s.n < most {
        out.push(s);
        return;
    }
    let mut left = s.n;
    while left > 0 {
        let mut one = s.clone();
        one.n = left.min(most);
        left -= one.n;
        out.push(one);
    }
}

#[cfg(test)]
mod tests {
    use super::super::random::Java;
    use super::*;

    fn stacks(of: &[(&str, i64)]) -> Vec<Stack> {
        of.iter().map(|&(id, n)| Stack { id: format!("minecraft:{id}"), n, ..Default::default() }).collect()
    }

    fn told(laid: &[Stack]) -> Vec<(i32, String, i64)> {
        laid.iter().map(|s| (s.slot, s.id.trim_start_matches("minecraft:").to_string(), s.n)).collect()
    }

    /// Laid by the game's own `getAvailableSlots` and `shuffleAndSplitItems` (jar 26.3), from a fresh generator: the
    /// slots, the parts stacks are split in, and the number drawn next (that is, as many drawn on the way).
    #[test]
    fn as_the_game_lays() {
        let mut r = Java::new(7);
        let (laid, lost) = lay(stacks(&[("bone", 5), ("golden_apple", 1), ("iron_ingot", 4), ("string", 8)]), 27, &[], &mut r);
        assert_eq!(lost, 0);
        let want = [(25, "string", 1), (12, "bone", 3), (10, "iron_ingot", 1), (4, "iron_ingot", 1), (9, "string", 5), (23, "golden_apple", 1),
            (19, "bone", 1), (22, "iron_ingot", 1), (14, "string", 1), (6, "bone", 1), (8, "iron_ingot", 1), (15, "string", 1)];
        assert_eq!(told(&laid), want.map(|(s, i, n)| (s, i.to_string(), n)));
        assert_eq!(r.int(1000), 844);

        let mut r = Java::new(-3);
        let (laid, _) = lay(stacks(&[("bone", 64), ("rotten_flesh", 3), ("name_tag", 1)]), 27, &[], &mut r);
        let want = [(15, "rotten_flesh", 1), (7, "name_tag", 1), (16, "rotten_flesh", 2), (18, "bone", 40), (3, "bone", 24)];
        assert_eq!(told(&laid), want.map(|(s, i, n)| (s, i.to_string(), n)));
        assert_eq!(r.int(1000), 621);

        // A hopper's five slots: one stack more than fits, lost.
        let mut r = Java::new(99);
        let (laid, lost) = lay(stacks(&[("bread", 2), ("coal", 4), ("wheat", 3), ("bucket", 1), ("redstone", 4), ("gunpowder", 6)]), 5, &[], &mut r);
        assert_eq!(lost, 1);
        let want = [(2, "gunpowder", 6), (1, "bread", 2), (0, "redstone", 4), (3, "wheat", 3), (4, "coal", 4)];
        assert_eq!(told(&laid), want.map(|(s, i, n)| (s, i.to_string(), n)));
        assert_eq!(r.int(1000), 599);

        // A pot's one slot: the first after shuffling.
        let mut r = Java::new(12345);
        let (laid, lost) = lay(stacks(&[("emerald", 3), ("diamond", 1)]), 1, &[], &mut r);
        assert_eq!((told(&laid), lost), (vec![(0, "emerald".to_string(), 3)], 1));
        assert_eq!(r.int(1000), 80);

        let mut r = Java::new(-777);
        assert_eq!(lay(Vec::new(), 27, &[], &mut r), (Vec::new(), 0));
        assert_eq!(r.int(1000), 743);
    }

    /// Slots holding something already are not given; nothing given where all are taken.
    #[test]
    fn taken_slots() {
        let (laid, lost) = lay(stacks(&[("bone", 1), ("coal", 1)]), 3, &[0, 2], &mut Java::new(5));
        assert_eq!((told(&laid).len(), lost), (1, 1));
        assert_eq!(lay(stacks(&[("bone", 1)]), 2, &[0, 1], &mut Java::new(5)), (Vec::new(), 1));
    }

    /// Handed over in full slots: 130 bones are 64, 64 and 2; a sword is one in a slot; 64 bones stay one stack.
    #[test]
    fn whole_slots() {
        let mut out = Vec::new();
        for s in stacks(&[("bone", 130), ("iron_sword", 2), ("bone", 64), ("coal", 0)]) {
            in_slots(s, &mut out);
        }
        assert_eq!(out.iter().map(|s| s.n).collect::<Vec<_>>(), [64, 64, 2, 1, 1, 64, 0]);
    }
}
