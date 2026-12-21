//! What a mob one rides is like (horses, donkeys, mules, llamas, camels): how fast it goes, how high it jumps, its health
//! and its bag, from the attributes the world keeps of it, in blocks as the game moves it; and how near that is to the best
//! its kind can have. Read only for these mobs, a second time (`census.rs`): attributes are a big part of a mob's data.

use crate::world::nbt::Tag;

/// Whether one rides a mob of this id, or it carries a bag. Nautiluses (26.x) go in water, another way: not these.
pub fn rides(id: &str) -> bool {
    kind(id).is_some()
}

/// Which of these a mob of this id is.
pub fn kind(id: &str) -> Option<Kind> {
    Some(match id.strip_prefix("minecraft:")? {
        "horse" => Kind::Horse,
        "donkey" | "mule" => Kind::Donkey,
        "llama" | "trader_llama" => Kind::Llama,
        "skeleton_horse" => Kind::Skeleton,
        "zombie_horse" => Kind::Zombie,
        "camel" | "camel_husk" => Kind::Camel,
        _ => return None,
    })
}

/// Of the ways the game gives them their attributes (`randomizeAttributes` of each).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Horse,
    Donkey, // and the mule
    Llama,
    Skeleton,
    Zombie,
    Camel,
}

/// As the world keeps it: the attributes, the game's own numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    pub kind: Kind,
    pub speed: Option<f32>,
    pub jump: Option<f32>,
    pub health: Option<f32>,
    pub strength: u8, // a llama's
    pub chest: bool,
}

/// From a mob's data, if it is one of these.
pub fn read(e: &Tag) -> Option<Ride> {
    let kind = kind(&e.get("id").and_then(Tag::text)?)?;
    let all = e.any(&["attributes", "Attributes"]).map_or(&[][..], Tag::items);
    let value = |name: &str| all.iter().find(|a| a.any(&["id", "Name"]).and_then(Tag::text).is_some_and(|n| plain(&n) == name)).and_then(value);
    let flag = |k: &str| e.get(k).and_then(Tag::int).is_some_and(|n| n != 0);
    Some(Ride {
        kind,
        speed: value("movementspeed"),
        jump: value("jumpstrength"),
        health: value("maxhealth"),
        strength: e.get("Strength").and_then(Tag::int).map_or(0, |n| n.clamp(0, 255) as u8),
        chest: flag("ChestedHorse"),
    })
}

/// An attribute's name without its namespace, group and spelling: "minecraft:generic.movement_speed" (1.16–1.21.1),
/// "minecraft:movement_speed", "generic.movementSpeed" (before 1.16) are all "movementspeed".
fn plain(name: &str) -> String {
    let last = name.rsplit([':', '.']).next().unwrap_or(name);
    last.chars().filter(|&c| c != '_').flat_map(char::to_lowercase).collect()
}

/// The value as the game counts it (`AttributeInstance.calculateValue`): the base, the modifiers that add, then those that
/// multiply the base, then those that multiply all.
fn value(a: &Tag) -> Option<f32> {
    let base = a.any(&["base", "Base"]).and_then(Tag::num)?;
    let (mut add, mut times_base, mut times) = (0.0, 0.0, 1.0);
    for m in a.any(&["modifiers", "Modifiers"]).map_or(&[][..], Tag::items) {
        let Some(n) = m.any(&["amount", "Amount"]).and_then(Tag::num) else { continue };
        let how = m.any(&["operation", "Operation"]);
        match how.and_then(Tag::text).as_deref().map_or_else(|| how.and_then(Tag::int).unwrap_or(0), |o| ["add_value", "add_multiplied_base", "add_multiplied_total"].iter().position(|w| *w == o).unwrap_or(9) as i64) {
            0 => add += n,
            1 => times_base += n,
            2 => times *= 1.0 + n,
            _ => {}
        }
    }
    let v = base + add;
    Some(((v + v * times_base) * times) as f32)
}

/// Blocks a second for each of the speed attribute: as riding moves it on an ordinary block, the same as walking does
/// (`LivingEntity.travelInAir`: 20 ticks × 0.98 / (1 − 0.6 × 0.91)). A player's 0.1 is 4.317, as is known; Jade multiplies
/// by the same.
const BLOCKS_A_SECOND: f32 = 43.17;

/// How high a jump with all its strength takes it, in blocks (`AbstractHorse.executeRidersJump`): it goes up by its speed each
/// tick, then the speed loses 0.08 and keeps 0.98 of the rest, till it goes up no more.
fn high(strength: f32) -> f32 {
    let (mut v, mut y) = (strength, 0.0);
    for _ in 0..200 {
        if v <= 0.0 {
            break;
        }
        y += v;
        v = (v - 0.08) * 0.98;
    }
    y
}

/// One number as shown, and how near the best it is: from the worst of its kind to the best (`None`: all are alike).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stat {
    pub value: f32,
    pub scale: Option<(f32, f32)>,
}

impl Stat {
    /// Where it stands from the worst (0) to the best (1); above the best (a mod's) it is the best.
    pub fn share(&self) -> Option<f32> {
        self.scale.map(|(lo, hi)| ((self.value - lo) / (hi - lo).max(f32::EPSILON)).clamp(0.0, 1.0))
    }

    fn of(value: f32, scale: Option<(f32, f32)>) -> Stat {
        Stat { value, scale }
    }
}

/// What the card tells: blocks a second (and running, a camel's), blocks of a jump, health, places in the bag. A llama is
/// not steered: it has no speed or jump that one could use.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub speed: Option<Stat>,
    pub run: Option<f32>,
    pub jump: Option<Stat>,
    pub health: Option<Stat>,
    pub bag: Option<Stat>,
}

/// The game's bounds (`AbstractHorse.generateSpeed`, `generateJumpStrength`, `generateMaxHealth`): of a horse, and of a
/// donkey or a mule bred, a foal getting its parents' middle and a little more or less.
const HORSE_SPEED: (f32, f32) = (0.1125, 0.3375);
const HORSE_JUMP: (f32, f32) = (0.4, 1.0);
const HEALTH: (f32, f32) = (15.0, 30.0);
/// A zombie horse's (`ZombieHorse.generateZombieHorseSpeed`, `generateZombieHorseJumpStrength`).
const ZOMBIE_SPEED: (f32, f32) = (9.0 / 42.16, 12.0 / 42.16);
const ZOMBIE_JUMP: (f32, f32) = (0.5, 0.7);

impl Ride {
    pub fn stats(&self) -> Stats {
        let speed = |scale: Option<(f32, f32)>| self.speed.map(|v| Stat::of(v * BLOCKS_A_SECOND, scale.map(|(lo, hi)| (lo * BLOCKS_A_SECOND, hi * BLOCKS_A_SECOND))));
        let jump = |scale: Option<(f32, f32)>| self.jump.map(|v| Stat::of(high(v), scale.map(|(lo, hi)| (high(lo), high(hi)))));
        let health = |scale: Option<(f32, f32)>| self.health.map(|v| Stat::of(v.round(), scale));
        match self.kind {
            Kind::Horse => Stats { speed: speed(Some(HORSE_SPEED)), jump: jump(Some(HORSE_JUMP)), health: health(Some(HEALTH)), ..Stats::default() },
            Kind::Donkey => Stats {
                speed: speed(Some(HORSE_SPEED)),
                jump: jump(Some(HORSE_JUMP)),
                health: health(Some(HEALTH)),
                // Three rows of five (`AbstractChestedHorse.getInventoryColumns`).
                bag: self.chest.then_some(Stat::of(15.0, None)),
                ..Stats::default()
            },
            // Three places for each of its strength (`Llama.getInventoryColumns`), 1 to 5: what it would carry with a chest
            // put on, which is what one picks a llama by.
            Kind::Llama => Stats { health: health(Some(HEALTH)), bag: Some(Stat::of(3.0 * self.strength.max(1) as f32, Some((3.0, 15.0)))), ..Stats::default() },
            Kind::Skeleton => Stats { speed: speed(None), jump: jump(Some(HORSE_JUMP)), health: health(None), ..Stats::default() },
            Kind::Zombie => Stats { speed: speed(Some(ZOMBIE_SPEED)), jump: jump(Some(ZOMBIE_JUMP)), health: health(None), ..Stats::default() },
            // Running adds 0.1 (`Camel.getRiddenSpeed`).
            Kind::Camel => Stats { speed: speed(None), run: self.speed.map(|v| (v + 0.1) * BLOCKS_A_SECOND), jump: jump(None), health: health(None), ..Stats::default() },
        }
    }
}

/// How they can be put first in the list of their places.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Order {
    #[default]
    Near,
    Fast,
    High,
    Roomy, // a llama's bag
}

impl Order {
    /// The ways for this kind: none where all are alike (a camel).
    pub fn ways(kind: Kind) -> &'static [Order] {
        match kind {
            Kind::Llama => &[Order::Near, Order::Roomy],
            Kind::Camel => &[],
            Kind::Skeleton => &[Order::Near, Order::High],
            _ => &[Order::Near, Order::Fast, Order::High],
        }
    }

    /// The next way, for Enter on the line that chooses.
    pub fn next(self, kind: Kind) -> Order {
        let ways = Order::ways(kind);
        ways.iter().position(|&o| o == self).map_or(Order::Near, |k| ways[(k + 1) % ways.len()])
    }

    /// What it puts first by, then the other (the best first); `None`: as they lie.
    pub fn key(self, s: &Stats) -> Option<(f32, f32)> {
        let v = |s: Option<Stat>| s.map_or(f32::MIN, |s| s.value);
        match self {
            Order::Near => None,
            Order::Fast => Some((v(s.speed), v(s.jump))),
            Order::High => Some((v(s.jump), v(s.speed))),
            Order::Roomy => Some((v(s.bag), v(s.health))),
        }
    }
}

/// A number with one digit after the point, in two parts: the text puts its own sign between them.
fn tenths(x: f32) -> (u64, u64) {
    let t = (x.max(0.0) * 10.0).round() as u64;
    (t / 10, t % 10)
}

/// "12,4 блока/с".
pub fn speed_text(v: f32) -> String {
    let (whole, tenth) = tenths(v);
    t!("world_things-ride-speed", whole = whole, tenth = tenth)
}

/// "4,6 блока".
pub fn jump_text(v: f32) -> String {
    let (whole, tenth) = tenths(v);
    t!("world_things-ride-jump", whole = whole, tenth = tenth)
}

/// "9 мест".
pub fn bag_text(n: f32) -> String {
    t!("world_things-ride-bag", n = n as u32)
}

/// In one line, for a card in 3D: "12,4 блока/с · прыжок 4,6 блока · здоровье 21".
pub fn line(s: &Stats) -> String {
    let mut parts = Vec::new();
    if let Some(v) = s.speed {
        parts.push(match s.run {
            Some(r) => t!("world_things-ride-speed-run", speed = speed_text(v.value), run = speed_text(r)),
            None => speed_text(v.value),
        });
    }
    if let Some(v) = s.jump {
        parts.push(t!("world_things-ride-line-jump", jump = jump_text(v.value)));
    }
    if let Some(v) = s.health {
        parts.push(t!("world_things-ride-line-health", n = v.value as u32));
    }
    if let Some(v) = s.bag {
        parts.push(t!("world_things-ride-line-bag", bag = bag_text(v.value)));
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::{self, write::{V, file}};

    fn attribute(id: &'static str, base: f64, modifiers: Vec<V<'static>>) -> V<'static> {
        V::C(vec![("id", V::S(id)), ("base", V::D(base)), ("modifiers", V::List(10, modifiers))])
    }

    #[test]
    fn a_horse_in_blocks() {
        // Invented: a horse with its attributes as 26.x keeps them, a speed modifier as a mod might add.
        let boost = V::C(vec![("id", V::S("somemod:saddle")), ("amount", V::D(0.5)), ("operation", V::S("add_multiplied_base"))]);
        let horse = V::C(vec![
            ("id", V::S("minecraft:horse")),
            (
                "attributes",
                V::List(10, vec![attribute("minecraft:movement_speed", 0.2, vec![boost]), attribute("minecraft:jump_strength", 1.0, vec![]), attribute("minecraft:max_health", 21.4, vec![])]),
            ),
        ]);
        let bytes = file(horse);
        let r = read(&nbt::read(&bytes).unwrap()).unwrap();
        assert_eq!((r.kind, r.health, r.chest), (Kind::Horse, Some(21.4), false));
        assert!((r.speed.unwrap() - 0.3).abs() < 1e-6, "0.2 and half of it again");
        let s = r.stats();
        assert_eq!(speed_text(s.speed.unwrap().value), speed_text(12.95));
        assert!((s.jump.unwrap().value - 5.92).abs() < 0.01, "the best jump: {:?}", s.jump);
        assert_eq!(s.jump.unwrap().share(), Some(1.0));
        assert_eq!(s.health.unwrap().value, 21.0);
        assert_eq!(Stat::of(40.0, Some(HEALTH)).share(), Some(1.0), "above the best (a mod's): full");
        assert!((high(0.4) - 1.15).abs() < 0.01 && (high(0.7) - 3.12).abs() < 0.01);
        assert!(line(&s).contains(" · "));
    }

    #[test]
    fn old_names_llamas_and_camels() {
        // Before 1.16: "Attributes" with "Name" and a number for the operation.
        let old = V::C(vec![
            ("id", V::S("minecraft:donkey")),
            ("ChestedHorse", V::B(1)),
            (
                "Attributes",
                V::List(10, vec![V::C(vec![
                    ("Name", V::S("generic.movementSpeed")),
                    ("Base", V::D(0.175)),
                    ("Modifiers", V::List(10, vec![V::C(vec![("Amount", V::D(0.025)), ("Operation", V::I(0))])])),
                ])]),
            ),
        ]);
        let bytes = file(old);
        let d = read(&nbt::read(&bytes).unwrap()).unwrap();
        assert_eq!((d.kind, d.chest, d.jump), (Kind::Donkey, true, None));
        assert!((d.speed.unwrap() - 0.2).abs() < 1e-6);
        let s = d.stats();
        assert_eq!(s.bag, Some(Stat::of(15.0, None)));
        assert!(s.speed.unwrap().share().unwrap() < 0.4, "a donkey on a horse's scale");
        let llama = Ride { kind: Kind::Llama, speed: Some(0.175), jump: Some(0.5), health: Some(20.0), strength: 3, chest: true };
        let s = llama.stats();
        assert_eq!((s.speed, s.jump, s.bag.map(|b| b.value)), (None, None, Some(9.0)));
        assert_eq!(Order::Roomy.key(&s), Some((9.0, 20.0)));
        let camel = Ride { kind: Kind::Camel, speed: Some(0.09), jump: Some(0.42), health: Some(32.0), strength: 0, chest: false }.stats();
        assert!(camel.speed.unwrap().scale.is_none() && (camel.run.unwrap() - 8.2).abs() < 0.01);
        assert!(Order::ways(Kind::Camel).is_empty());
        assert!(rides("minecraft:trader_llama") && !rides("minecraft:nautilus"));
    }
}
