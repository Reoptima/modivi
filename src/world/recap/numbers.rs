//! The numbers a world's picture may have, from what the game counted of the player: those chosen are kept for all worlds.

use crate::ui::grouped;
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Time,
    Way,
    Foot,
    Swum,
    Elytra,
    Horse,
    Boat,
    Rail,
    Mined,
    Diamonds,
    Mobs,
    Deaths,
    Jumps,
    Bred,
    Fish,
    Trades,
    Slept,
}

/// In the list's order, each with its name in the settings.
const ALL: [(What, &str); 17] = [
    (What::Time, "time"),
    (What::Way, "way"),
    (What::Foot, "foot"),
    (What::Swum, "swum"),
    (What::Elytra, "elytra"),
    (What::Horse, "horse"),
    (What::Boat, "boat"),
    (What::Rail, "rail"),
    (What::Mined, "mined"),
    (What::Diamonds, "diamonds"),
    (What::Mobs, "mobs"),
    (What::Deaths, "deaths"),
    (What::Jumps, "jumps"),
    (What::Bred, "bred"),
    (What::Fish, "fish"),
    (What::Trades, "trades"),
    (What::Slept, "slept"),
];

/// Chosen till the player chooses.
const FIRST: [What; 5] = [What::Time, What::Way, What::Mined, What::Mobs, What::Deaths];

/// No more find room on the picture.
pub const MOST: usize = 6;

/// A number of the player's, never nought.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Number {
    pub what: What,
    n: u64, // ticks, centimetres or how many
}

/// What the game counted of a player (`marks::stats`), in the list's order.
pub fn read(stats: &Value) -> Vec<Number> {
    let (custom, mined) = (&stats["stats"]["minecraft:custom"], &stats["stats"]["minecraft:mined"]);
    let n = |k: &str| custom[format!("minecraft:{k}")].as_u64().unwrap_or(0);
    let of = |v: &Value, take: &dyn Fn(&str) -> bool| v.as_object().map_or(0, |o| o.iter().filter(|(k, _)| take(k)).filter_map(|(_, v)| v.as_u64()).sum());
    let one = |what: What| match what {
        What::Time => n("play_time").max(n("play_one_minute")), // named so before 1.17
        What::Way => of(custom, &|k| k.ends_with("_one_cm") && !k.contains("fall")),
        What::Foot => n("walk_one_cm") + n("sprint_one_cm") + n("crouch_one_cm"),
        What::Swum => n("swim_one_cm"),
        What::Elytra => n("aviate_one_cm"),
        What::Horse => n("horse_one_cm"),
        What::Boat => n("boat_one_cm"),
        What::Rail => n("minecart_one_cm"),
        What::Mined => of(mined, &|_| true),
        What::Diamonds => of(mined, &|k| matches!(k, "minecraft:diamond_ore" | "minecraft:deepslate_diamond_ore")),
        What::Mobs => n("mob_kills"),
        What::Deaths => n("deaths"),
        What::Jumps => n("jump"),
        What::Bred => n("animals_bred"),
        What::Fish => n("fish_caught"),
        What::Trades => n("traded_with_villager"),
        What::Slept => n("sleep_in_bed") + n("sleep_in_straw_bed"),
    };
    // What would read as nought is not told: less than a minute, than a metre.
    ALL.iter().map(|&(what, _)| Number { what, n: one(what) }).filter(|n| n.whole().0 > 0).collect()
}

impl Number {
    /// As it is written, and in what: hours or minutes, kilometres or metres.
    fn whole(&self) -> (u64, &'static str) {
        match self.what {
            What::Time if self.n >= 72_000 => (self.n / 72_000, "hours"),
            What::Time => (self.n / 1200, "minutes"),
            What::Way | What::Foot | What::Swum | What::Elytra | What::Horse | What::Boat | What::Rail if self.n >= 100_000 => (self.n / 100_000, "km"),
            What::Way | What::Foot | What::Swum | What::Elytra | What::Horse | What::Boat | What::Rail => (self.n / 100, "m"),
            _ => (self.n, "all"),
        }
    }

    fn id(&self) -> &'static str {
        ALL.iter().find(|a| a.0 == self.what).map_or("", |a| a.1)
    }

    /// In the list: what it is.
    pub fn name(&self) -> String {
        t!("recap-number", what = self.id(), unit = self.whole().1)
    }

    /// And how much.
    pub fn value(&self) -> String {
        let (n, unit) = self.whole();
        match unit {
            "km" => t!("recap-km", n = grouped(n as usize)),
            "m" => t!("recap-m", n = grouped(n as usize)),
            _ => grouped(n as usize),
        }
    }

    /// On the picture: the number, and the words under it.
    pub fn big(&self) -> (String, String) {
        let (n, unit) = self.whole();
        (grouped(n as usize), t!("recap-under", what = self.id(), unit = unit, n = n))
    }
}

/// Those chosen as the settings keep them, also such as this player has none of; what is not known there is passed over.
pub fn chosen(kept: &Value) -> Vec<What> {
    let Some(all) = kept.as_array() else { return FIRST.to_vec() };
    ALL.iter().filter(|a| all.iter().any(|k| k == a.1)).map(|a| a.0).collect()
}

pub fn keep(all: &[What]) -> Value {
    ALL.iter().filter(|a| all.contains(&a.0)).map(|a| Value::from(a.1)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_of_a_player() {
        let stats = json!({"stats": {
            "minecraft:custom": {"minecraft:play_time": 142 * 72_000 + 5, "minecraft:walk_one_cm": 30_000_000, "minecraft:sprint_one_cm": 1_200_000, "minecraft:aviate_one_cm": 7_400_000,
                "minecraft:fall_one_cm": 900_000, "minecraft:horse_one_cm": 74_000, "minecraft:boat_one_cm": 50, "minecraft:jump": 0, "minecraft:sleep_in_bed": 50, "minecraft:sleep_in_straw_bed": 1},
            "minecraft:mined": {"minecraft:stone": 1000, "minecraft:diamond_ore": 3, "minecraft:deepslate_diamond_ore": 4}}});
        let all = read(&stats);
        let get = |w: What| all.iter().find(|n| n.what == w).map(|n| n.whole());
        assert_eq!(get(What::Time), Some((142, "hours")));
        assert_eq!(get(What::Way), Some((386, "km")), "falling is no way gone");
        assert_eq!((get(What::Foot), get(What::Elytra), get(What::Horse)), (Some((312, "km")), Some((74, "km")), Some((740, "m"))));
        assert_eq!((get(What::Mined), get(What::Diamonds), get(What::Slept)), (Some((1007, "all")), Some((7, "all")), Some((51, "all"))));
        assert_eq!((get(What::Boat), get(What::Jumps), get(What::Deaths)), (None, None, None), "nought is not told");
        assert_eq!(read(&json!({"stats": {"minecraft:custom": {"minecraft:play_one_minute": 24_000}}})).iter().map(|n| n.whole()).collect::<Vec<_>>(), [(20, "minutes")]);
        assert!(read(&Value::Null).is_empty());
    }

    /// The choice goes to the settings and back; one never made is the usual one, all taken away stays so.
    #[test]
    fn the_choice_is_kept() {
        assert_eq!(chosen(&Value::Null), FIRST);
        assert_eq!(chosen(&json!([])), []);
        assert_eq!(keep(&[What::Slept, What::Time]), json!(["time", "slept"]));
        assert_eq!(chosen(&json!(["slept", "time", "of a later version"])), [What::Time, What::Slept]);
    }
}
