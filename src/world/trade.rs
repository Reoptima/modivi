//! Traders as the game saves them: what a villager (or a wandering trader) gives and takes, what it thinks of each player, and
//! the prices that follow from that. The rules are the game's own (`MerchantOffer`, `Villager.updateSpecialPrices`,
//! `GossipType`).

use super::nbt::Tag;
use super::stack::{self, Stack};

/// One offer: what is taken for it, what is given.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offer {
    pub buy: Stack,
    pub also: Option<Stack>, // taken too (a book)
    pub sell: Stack,
    pub uses: i64, // since it was filled up
    pub most: i64,
    pub by: f32, // how much the price moves with the demand and with what is thought of the player
    pub demand: i64,
}

/// What a trader heard of a player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gossip {
    pub kind: Heard,
    pub of: [i32; 4], // their UUID
    pub value: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    MajorNegative,
    MinorNegative,
    MinorPositive,
    MajorPositive,
    Trading,
}

impl Heard {
    fn of(s: &str) -> Option<Heard> {
        Some(match s {
            "major_negative" => Heard::MajorNegative,
            "minor_negative" => Heard::MinorNegative,
            "minor_positive" => Heard::MinorPositive,
            "major_positive" => Heard::MajorPositive,
            "trading" => Heard::Trading,
            _ => return None,
        })
    }

    /// How much one point of it weighs, and the most points there are.
    fn weight(self) -> (i64, i64) {
        match self {
            Heard::MajorNegative => (-5, 100),
            Heard::MinorNegative => (-1, 200),
            Heard::MinorPositive => (1, 25),
            Heard::MajorPositive => (5, 20),
            Heard::Trading => (1, 25),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Who {
    #[default]
    Villager,
    Zombie, // it keeps what it offered, and offers it again once cured
    Wandering,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trader {
    pub who: Who,
    pub land: String, // "plains", "snow"
    pub work: String, // "minecraft:librarian"; "minecraft:none" for one who does not trade
    pub level: u8,    // 1..=5
    pub xp: i64,
    pub offers: Option<Vec<Offer>>, // none: nobody traded with it yet, the game has not chosen them
    pub heard: Vec<Gossip>,
}

/// How much experience each level begins at.
pub const LEVELS: [i64; 5] = [0, 10, 70, 150, 250];

/// No more offers or words of gossip of one trader are kept.
const MOST: usize = 256;

impl Trader {
    /// Of a saved mob; None: it does not trade at all.
    pub fn of(id: &str, e: &Tag) -> Option<Trader> {
        let who = match id.rsplit(':').next().unwrap_or(id) {
            "villager" => Who::Villager,
            "zombie_villager" => Who::Zombie,
            "wandering_trader" => Who::Wandering,
            _ if e.get("Offers").is_some() => Who::Wandering, // a mod's
            _ => return None,
        };
        let data = e.get("VillagerData");
        let word = |k: &str| data.and_then(|d| d.get(k)).and_then(Tag::text).map(|t| t.into_owned()).filter(|t| t.len() <= 256).unwrap_or_default();
        let offers = e.get("Offers").map(|o| o.get("Recipes").unwrap_or(o).items().iter().take(MOST).filter_map(offer).collect::<Vec<_>>());
        Some(Trader {
            who,
            land: word("type"),
            work: word("profession"),
            level: data.and_then(|d| d.get("level")).and_then(Tag::int).unwrap_or(1).clamp(1, 5) as u8,
            xp: e.get("Xp").and_then(Tag::int).unwrap_or(0),
            offers: offers.filter(|o| !o.is_empty()),
            heard: e.get("Gossips").map_or(&[][..], Tag::items).iter().take(MOST).filter_map(gossip).collect(),
        })
    }

    /// Whether it trades, or may.
    pub fn trades(&self) -> bool {
        self.who == Who::Wandering || self.offers.is_some() || !matches!(self.work.rsplit(':').next(), None | Some("" | "none" | "nitwit"))
    }

    /// What it thinks of a player; `cured`: as if they cured it of being a zombie just now, `kept`: what stays of that in a month.
    pub fn thinks(&self, of: Option<[i32; 4]>, cured: Cured) -> i64 {
        let of_them = |k: Heard| self.heard.iter().filter(|g| g.kind == k && Some(g.of) == of).map(|g| g.value).sum::<i64>();
        [Heard::MajorNegative, Heard::MinorNegative, Heard::MinorPositive, Heard::MajorPositive, Heard::Trading]
            .into_iter()
            .map(|k| {
                let (weight, most) = k.weight();
                let add = match (k, cured) {
                    (Heard::MajorPositive, Cured::Now | Cured::Kept) => 20,
                    (Heard::MinorPositive, Cured::Now) => 25,
                    _ => 0,
                };
                let now = of_them(k).clamp(0, most);
                let was = if k == Heard::MinorPositive && cured == Cured::Kept { 0 } else { now };
                (was + add).min(most) * weight
            })
            .sum()
    }
}

/// With what it thinks of one after a cure.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cured {
    #[default]
    No,
    Now,
    Kept, // what stays for good: the rest of it fades a point a day
}

fn offer(t: &Tag) -> Option<Offer> {
    let int = |k: &str| t.get(k).and_then(Tag::int);
    Some(Offer {
        buy: stack::stack(t.get("buy")?, 0, 0)?,
        also: t.get("buyB").and_then(|b| stack::stack(b, 0, 0)).filter(|b| b.id != "minecraft:air"),
        sell: stack::stack(t.get("sell")?, 0, 0)?,
        uses: int("uses").unwrap_or(0),
        most: int("maxUses").unwrap_or(4),
        by: t.get("priceMultiplier").and_then(Tag::num).unwrap_or(0.0) as f32,
        demand: int("demand").unwrap_or(0),
    })
}

fn gossip(t: &Tag) -> Option<Gossip> {
    let of: [i32; 4] = t.get("Target")?.ints()?.try_into().ok()?;
    let kind = t.get("Type")?.text()?;
    Some(Gossip { kind: Heard::of(kind.rsplit(':').next()?)?, of, value: t.get("Value")?.int()? })
}

/// A player's UUID as the game writes it into gossip.
pub fn uuid(s: &str) -> Option<[i32; 4]> {
    let hex: String = s.chars().filter(|c| *c != '-').collect();
    let part = |k: usize| u32::from_str_radix(hex.get(k * 8..k * 8 + 8)?, 16).ok().map(|v| v as i32);
    (hex.len() == 32 && hex.is_ascii()).then_some(())?;
    Some([part(0)?, part(1)?, part(2)?, part(3)?])
}

impl Offer {
    /// How many of `buy` are taken by one that thinks so of the player.
    pub fn price(&self, thinks: i64) -> i64 {
        let base = self.buy.n.clamp(1, MAX_STACK);
        let demand = ((base as f32 * self.demand as f32 * self.by).floor() as i64).max(0);
        let special = -((thinks as f32 * self.by).floor() as i64);
        (base + demand + special).clamp(1, MAX_STACK.min(super::stack::most(&self.buy.id) as i64))
    }

    /// The price asked of anyone, nothing heard and nothing in demand.
    pub fn base(&self) -> i64 {
        self.buy.n.clamp(1, MAX_STACK)
    }

    /// Nothing left till it is filled up again.
    pub fn gone(&self) -> bool {
        self.most > 0 && self.uses >= self.most
    }
}

const MAX_STACK: i64 = 64;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::nbt::{self, write::{V, file}};

    fn offer_of(base: i64, by: f32, demand: i64) -> Offer {
        Offer { buy: Stack { id: "minecraft:emerald".into(), n: base, ..Default::default() }, by, demand, most: 12, ..Default::default() }
    }

    /// The game's own prices: the demand raises them, what is thought of one lowers them, never under one; a cure is worth
    /// 125 points at once and 100 for good, and a second one nothing more.
    #[test]
    fn prices() {
        assert_eq!(offer_of(24, 0.05, 0).price(0), 24);
        assert_eq!((offer_of(28, 0.2, 0).price(125), offer_of(28, 0.2, 0).price(100)), (3, 8));
        assert_eq!((offer_of(24, 0.05, 0).price(125), offer_of(3, 0.05, 0).price(125)), (18, 1));
        assert_eq!((offer_of(10, 0.2, 4).price(0), offer_of(10, 0.2, -4).price(0)), (18, 10));
        assert_eq!(offer_of(20, 0.05, 0).price(-75), 24, "worse for one who hit them");
        assert_eq!(offer_of(60, 0.2, 10).price(0), 64);
        let me = [1, 2, 3, 4];
        let mut t = Trader { heard: vec![Gossip { kind: Heard::Trading, of: me, value: 10 }, Gossip { kind: Heard::MinorNegative, of: [9; 4], value: 25 }], ..Default::default() };
        assert_eq!((t.thinks(Some(me), Cured::No), t.thinks(Some(me), Cured::Now), t.thinks(Some(me), Cured::Kept)), (10, 135, 110));
        assert_eq!((t.thinks(Some([9; 4]), Cured::No), t.thinks(None, Cured::No)), (-25, 0));
        t.heard.push(Gossip { kind: Heard::MajorPositive, of: me, value: 20 });
        assert_eq!(t.thinks(Some(me), Cured::Now), 135, "a second cure adds nothing");
    }

    /// A villager as the game saves it; one with no offers yet; a cow.
    #[test]
    fn as_saved() {
        let stack = |id: &'static str, n: i32| V::C(vec![("id", V::S(id)), ("count", V::I(n))]);
        let e = file(V::C(vec![
            ("VillagerData", V::C(vec![("profession", V::S("minecraft:librarian")), ("type", V::S("minecraft:snow")), ("level", V::I(2))])),
            ("Xp", V::I(12)),
            ("Offers", V::C(vec![(
                "Recipes",
                V::List(10, vec![V::C(vec![
                    ("buy", stack("minecraft:emerald", 17)),
                    ("buyB", stack("minecraft:book", 1)),
                    ("sell", stack("minecraft:enchanted_book", 1)),
                    ("maxUses", V::I(12)),
                    ("uses", V::I(12)),
                    ("priceMultiplier", V::D(0.2)),
                ])]),
            )])),
            ("Gossips", V::List(10, vec![V::C(vec![("Type", V::S("minor_negative")), ("Value", V::I(25)), ("Target", V::Ints(vec![1, 2, 3, 4]))])])),
        ]));
        let tag = nbt::read(&e).unwrap();
        let t = Trader::of("minecraft:villager", &tag).unwrap();
        assert_eq!((t.work.as_str(), t.land.as_str(), t.level, t.xp, t.trades()), ("minecraft:librarian", "minecraft:snow", 2, 12, true));
        let o = &t.offers.as_ref().unwrap()[0];
        assert_eq!((o.buy.n, o.also.as_ref().unwrap().id.as_str(), o.gone(), o.price(0)), (17, "minecraft:book", true, 17));
        assert_eq!(t.thinks(uuid("00000001-0000-0002-0000-000300000004"), Cured::No), -25);
        assert!(Trader::of("minecraft:cow", &tag).is_some_and(|t| t.who == Who::Wandering), "a mod's, with offers");
        let none = file(V::C(vec![("VillagerData", V::C(vec![("profession", V::S("minecraft:none"))]))]));
        let t = Trader::of("minecraft:villager", &nbt::read(&none).unwrap()).unwrap();
        assert!(!t.trades() && t.offers.is_none() && t.level == 1);
        assert!(Trader::of("minecraft:cow", &nbt::read(&none).unwrap()).is_none());
    }
}
