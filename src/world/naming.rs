//! What things are called: as a player named them, as the game and its mods do, in the language shown; and what is told of
//! them under their names.

use super::stack::Stack;
use super::{item_name, plain};
use std::collections::HashMap;

/// The words things are named by: mods' things' by their ids, mods' other words by their keys, the game's own.
#[derive(Clone, Copy)]
pub(super) struct Names<'a> {
    pub things: &'a HashMap<String, String>,
    pub own: &'a HashMap<String, String>,
    pub game: &'a HashMap<String, String>,
}

impl Names<'_> {
    fn word(&self, key: &str) -> Option<&String> {
        self.own.get(key).or_else(|| self.game.get(key))
    }

    /// A kind of thing or block, by its id.
    pub fn id(&self, id: &str) -> String {
        self.things.get(id).cloned().unwrap_or_else(|| item_name(self.game, id))
    }

    /// A thing's name: the player's, its potion's, its own.
    pub fn thing(&self, t: &Stack) -> String {
        if let Some(n) = &t.name {
            return n.clone();
        }
        if let Some(own) = &t.own {
            // Its words; a key no language file has is not one.
            if let Some(n) = self.word(own) {
                return n.clone();
            }
            if own.contains(' ') || !own.contains('.') {
                return own.clone();
            }
        }
        let path = t.id.rsplit(':').next().unwrap_or(&t.id);
        if let Some(p) = &t.potion {
            let effect = p.rsplit(':').next().unwrap_or(p).trim_start_matches("long_").trim_start_matches("strong_");
            if let Some(n) = self.game.get(&format!("item.minecraft.{path}.effect.{effect}")) {
                return n.clone();
            }
        }
        self.id(&t.id)
    }

    /// The same, with how many there are.
    pub fn many(&self, t: &Stack) -> String {
        let name = self.thing(t);
        if t.n > 1 { t!("world_map-3d-chest-many", name = name, n = t.n) } else { name }
    }

    /// All that is told of a thing under its name but what is in it, and which of it is in grey.
    pub fn lines(&self, t: &Stack) -> Vec<(String, bool)> {
        let mut out: Vec<(String, bool)> = t.enchants.iter().map(|(id, n)| (self.enchant(id, *n), false)).collect();
        if t.name.is_some() {
            out.push((self.id(&t.id), true));
        }
        out.extend(song(t).and_then(|k| self.word(&k)).map(|n| (n.clone(), true)));
        out.extend(t.lore.iter().map(|l| (l.clone(), true)));
        if let Some(all) = t.durability.filter(|_| t.damage > 0) {
            out.push((t!("world_map-3d-durability", left = (all - t.damage).max(0), all = all), true));
        }
        out
    }

    /// The same for a screen reader: what is in it by name, as its pictures are not told.
    pub fn told(&self, t: &Stack) -> String {
        const SHOWN: usize = 12;
        let mut all: Vec<String> = self.lines(t).into_iter().map(|l| l.0).collect();
        let inside: Vec<&Stack> = t.inside.iter().flat_map(|i| &i.items).collect();
        all.extend(inside.iter().take(SHOWN).map(|i| self.many(i)));
        if inside.len() > SHOWN {
            all.push(t!("world_map-3d-more", n = inside.len() - SHOWN));
        }
        all.join(", ")
    }

    /// An enchantment with its level, as the game writes it: those with one level have none.
    pub fn enchant(&self, id: &str, level: i64) -> String {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        let name = self.word(&enchant_key(ns, path)).cloned().unwrap_or_else(|| plain(path));
        const ONE: [&str; 9] = ["mending", "silk_touch", "infinity", "flame", "channeling", "multishot", "aqua_affinity", "binding_curse", "vanishing_curse"];
        if level == 1 && ONE.contains(&path) {
            return name;
        }
        let numeral = self.game.get(&format!("enchantment.level.{level}")).cloned().unwrap_or_else(|| level.to_string());
        format!("{name} {numeral}")
    }

    /// A mob, by its id.
    pub fn mob(&self, id: &str) -> String {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        self.word(&format!("entity.{ns}.{path}")).cloned().unwrap_or_else(|| plain(path))
    }

    /// A villager's work ("minecraft:librarian", a mod's).
    pub fn work(&self, id: &str) -> String {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        work_keys(ns, path).iter().find_map(|k| self.word(k)).cloned().unwrap_or_else(|| plain(path))
    }

    /// A villager's level, 1..=5.
    pub fn level(&self, n: u8) -> String {
        self.game.get(&format!("merchant.level.{n}")).cloned().unwrap_or_else(|| n.to_string())
    }
}

/// The keys a villager's work may be named by: the game's, and the ways mods have them.
pub(super) fn work_keys(ns: &str, path: &str) -> [String; 3] {
    let own = if ns == "minecraft" { format!("entity.minecraft.villager.{path}") } else { format!("entity.minecraft.villager.{ns}.{path}") };
    [own, format!("entity.{ns}.villager.{path}"), format!("entity.minecraft.villager.{path}")]
}

/// The word a music disc's song is named by.
pub(super) fn song(t: &Stack) -> Option<String> {
    let (ns, path) = t.id.split_once(':')?;
    Some(format!("jukebox_song.{ns}.{}", path.strip_prefix("music_disc_")?))
}

pub(super) fn enchant_key(ns: &str, path: &str) -> String {
    format!("enchantment.{ns}.{}", path.replace('/', "."))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An enchantment as the game writes it; a mod's by its own words; a villager's work.
    #[test]
    fn words_of_things() {
        let game = HashMap::from([("enchantment.minecraft.sharpness", "Sharpness"), ("enchantment.level.5", "V"), ("entity.minecraft.villager.librarian", "Librarian")].map(|(k, v)| (k.to_string(), v.to_string())));
        let own = HashMap::from([("enchantment.m.deep.cut".to_string(), "Deep Cut".to_string()), ("entity.m.villager.smelter".to_string(), "Smelter".to_string())]);
        let none = HashMap::new();
        let n = Names { things: &none, own: &none, game: &game };
        assert_eq!(n.enchant("minecraft:sharpness", 5), "Sharpness V");
        assert_eq!((n.enchant("minecraft:mending", 1), n.enchant("m:deep/cut", 12)), ("Mending".to_string(), "Cut 12".to_string()));
        assert_eq!((n.work("minecraft:librarian"), n.work("m:smelter")), ("Librarian".to_string(), "Smelter".to_string()));
        let n = Names { own: &own, ..n };
        assert_eq!((n.enchant("m:deep/cut", 2), n.work("m:smelter")), ("Deep Cut 2".to_string(), "Smelter".to_string()));
    }
}
