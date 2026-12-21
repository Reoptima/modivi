//! Enchanting as tables of loot and trades do it (26.3): one enchantment of a list at random (`EnchantRandomlyFunction`), or
//! what an enchanting table would put on a thing for so many levels (`EnchantmentHelper.selectEnchantment`).

use super::random::{Random, between};

pub const BOOK: &str = "minecraft:book";

/// An enchantment as its file has it (`enchantment/<id>.json`): what the drawing needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Enchant {
    pub id: String,
    pub most: i32, // max_level
    pub weight: i32,
    pub min: (i32, i32), // min_cost: at the first level, and for each level above it
    pub max: (i32, i32), // max_cost
    pub supported: Vec<String>,        // what it may be on
    pub primary: Option<Vec<String>>, // what a table puts it on; none: all it may be on
    pub against: Vec<String>,          // exclusive_set: not together with these
}

impl Enchant {
    /// `Enchantment.Cost.calculate`, as `int`s are counted.
    fn cost(c: (i32, i32), level: i32) -> i32 {
        c.0.wrapping_add(c.1.wrapping_mul(level.wrapping_sub(1)))
    }

    /// `Enchantment.isPrimaryItem`.
    fn primary_for(&self, item: &str) -> bool {
        self.supported.iter().any(|i| i == item) && self.primary.as_ref().is_none_or(|p| p.iter().any(|i| i == item))
    }

    /// `Enchantment.areCompatible`.
    fn with(&self, other: &Enchant) -> bool {
        self.id != other.id && !self.against.contains(&other.id) && !other.against.contains(&self.id)
    }
}

/// One of `options` and its level, as `enchant_randomly` draws them; none where none fits (the game leaves the thing as it
/// is). A book takes any; other things only what may be on them, unless the table says not to look (`only_compatible`).
pub fn randomly<R: Random + ?Sized>(item: &str, options: &[&Enchant], only_compatible: bool, r: &mut R) -> Option<(String, i32)> {
    let look = item != BOOK && only_compatible;
    let fit: Vec<&Enchant> = options.iter().copied().filter(|e| !look || e.supported.iter().any(|i| i == item)).collect();
    if fit.is_empty() {
        return None;
    }
    let e = fit[r.int(fit.len() as i32) as usize];
    Some((e.id.clone(), between(r, 1, e.most).unwrap_or(1)))
}

/// What an enchanting table puts on `item` for `levels`, as `enchant_with_levels` has it: `ease` is how easily the thing is
/// enchanted (its `enchantable`); none, it is not, and nothing is drawn. A book takes any of `options`.
pub fn at_table<R: Random + ?Sized>(item: &str, ease: Option<i32>, levels: i32, options: &[&Enchant], r: &mut R) -> Vec<(String, i32)> {
    let Some(ease) = ease.filter(|e| *e > 0) else { return Vec::new() };
    let first = r.int(ease / 4 + 1);
    let second = r.int(ease / 4 + 1);
    let mut cost = levels.wrapping_add(1).wrapping_add(first).wrapping_add(second);
    let span = (r.float() + r.float() - 1.0) * 0.15;
    cost = round(cost as f32 + cost as f32 * span).max(1);
    let book = item == BOOK;
    let mut may: Vec<(&Enchant, i32)> = Vec::new();
    for e in options.iter().copied().filter(|e| book || e.primary_for(item)) {
        if let Some(level) = (1..=e.most).rev().find(|&l| cost >= Enchant::cost(e.min, l) && cost <= Enchant::cost(e.max, l)) {
            may.push((e, level));
        }
    }
    let mut out: Vec<(&Enchant, i32)> = Vec::new();
    if may.is_empty() {
        return Vec::new();
    }
    out.extend(weighted(&may, r));
    while r.int(50) <= cost {
        if let Some((last, _)) = out.last() {
            may.retain(|(e, _)| last.with(e));
        }
        if may.is_empty() {
            break;
        }
        out.extend(weighted(&may, r));
        cost /= 2;
    }
    out.into_iter().map(|(e, l)| (e.id.clone(), l)).collect()
}

/// `WeightedRandom.getRandomItem`: nothing drawn where all weigh nothing.
fn weighted<'e, R: Random + ?Sized>(may: &[(&'e Enchant, i32)], r: &mut R) -> Option<(&'e Enchant, i32)> {
    let total: i64 = may.iter().map(|m| m.0.weight as i64).sum();
    if total <= 0 || total > i32::MAX as i64 {
        return None;
    }
    let mut at = r.int(total as i32);
    may.iter().copied().find(|m| {
        at -= m.0.weight;
        at < 0
    })
}

/// How easily one of the game's things is enchanted at a table (its `enchantable` part, in the game's code); none, it is
/// not.
pub fn ease(id: &str) -> Option<i32> {
    let path = id.strip_prefix("minecraft:")?;
    let (of, kind) = path.rsplit_once('_').unwrap_or((path, ""));
    Some(match (of, kind) {
        ("fishing", "rod") | ("bow" | "crossbow" | "book" | "trident", "") => 1,
        ("mace", "") => 15,
        (m, "sword" | "pickaxe" | "axe" | "shovel" | "hoe" | "spear") => match m {
            "wooden" | "netherite" => 15,
            "stone" => 5,
            "copper" => 13,
            "iron" => 14,
            "diamond" => 10,
            "golden" => 22,
            _ => return None,
        },
        (m, "helmet" | "chestplate" | "leggings" | "boots") => match m {
            "leather" | "netherite" => 15,
            "copper" => 8,
            "chainmail" => 12,
            "iron" | "turtle" => 9,
            "golden" => 25,
            "diamond" => 10,
            _ => return None,
        },
        _ => return None,
    })
}

/// `Math.round(float)`: the nearest whole number, halves up; saturated as Java's.
pub fn round(v: f32) -> i32 {
    ((v as f64) + 0.5).floor() as i32
}

#[cfg(test)]
mod tests {
    use super::super::random::Java;
    use super::*;

    fn e(id: &str, most: i32, weight: i32, min: (i32, i32), max: (i32, i32), on: &[&str], against: &[&str]) -> Enchant {
        let full = |s: &&str| format!("minecraft:{s}");
        Enchant { id: full(&id), most, weight, min, max, supported: on.iter().map(full).collect(), primary: None, against: against.iter().map(full).collect() }
    }

    /// Java's rounding: halves up, the largest float below a half down, NaN to nothing.
    #[test]
    fn rounding() {
        assert_eq!([round(2.5), round(-2.5), round(0.499_999_97), round(-0.5), round(f32::NAN), round(3e9)], [3, -2, 0, 0, 0, i32::MAX]);
    }

    /// A book takes any; a sword only what may be on it; nothing that fits, nothing drawn.
    #[test]
    fn one_at_random() {
        let sharp = e("sharpness", 5, 10, (1, 11), (21, 11), &["iron_sword"], &[]);
        let frost = e("frost_walker", 2, 2, (10, 10), (25, 10), &["iron_boots"], &[]);
        let all = [&sharp, &frost];
        let mut r = Java::new(3);
        let before = r;
        assert_eq!(randomly("minecraft:stick", &all, true, &mut r), None);
        assert_eq!(r, before);
        let (id, level) = randomly("minecraft:iron_sword", &all, true, &mut r).unwrap();
        assert!(id == "minecraft:sharpness" && (1..=5).contains(&level));
        assert!(randomly(BOOK, &all, true, &mut r).is_some());
        assert!(randomly("minecraft:stick", &all, false, &mut r).is_some());
    }

    #[test]
    fn how_easily() {
        assert_eq!((ease("minecraft:iron_axe"), ease("minecraft:diamond_boots"), ease("minecraft:fishing_rod"), ease("m:x")), (Some(14), Some(10), Some(1), None));
    }

    /// Not enchantable: nothing drawn. One that rules another out is not put with it.
    #[test]
    fn at_a_table() {
        let mut r = Java::new(11);
        let before = r;
        assert!(at_table("minecraft:stick", None, 30, &[], &mut r).is_empty());
        assert_eq!(r, before);
        let prot = e("protection", 4, 10, (1, 11), (12, 11), &["iron_boots"], &["fire_protection"]);
        let fire = e("fire_protection", 4, 5, (10, 8), (18, 8), &["iron_boots"], &["protection"]);
        let feather = e("feather_falling", 4, 5, (5, 6), (11, 6), &["iron_boots"], &[]);
        for seed in 0..200 {
            let got = at_table("minecraft:iron_boots", Some(9), 30, &[&prot, &fire, &feather], &mut Java::new(seed));
            assert!(!got.is_empty() && got.len() <= 2, "{got:?}");
            let ids: Vec<&str> = got.iter().map(|g| g.0.as_str()).collect();
            assert!(!(ids.contains(&"minecraft:protection") && ids.contains(&"minecraft:fire_protection")), "{ids:?}");
        }
    }
}
