//! What an advancement asks for, part by part: the criteria of its file. A part is about a biome, a mob, a thing, a structure
//! or a look of a mob, and that is read from its conditions, the same for the game and for mods: the parts of one advancement
//! differ in what each is about, so that is what they are told apart by. A part whose conditions name nothing (a mod's own
//! trigger) is called by its name in the file.

use super::defs::{Tongue, full};
use crate::world::loot::packs::Packs;
use crate::world::loot::table::Data;
use crate::world::{kinds, plain};
use serde_json::Value;
use std::collections::HashSet;

/// What a part is about.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum About {
    Biome(String),
    Mob(String),
    Look { mob: String, look: String }, // a kind of cat, of wolf
    Thing(String),                      // a thing or a block
    Place(String),                      // a structure
    #[default]
    Word, // nothing known: its name alone
}

/// What is to be done with it, for the words by one still to do.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Deed {
    Eat,
    Beat,
    Breed,
    Tame,
    Get,
    Make,
    Put,
    Visit,
    #[default]
    Other,
}

impl Deed {
    /// The word texts choose by.
    pub fn word(self) -> &'static str {
        match self {
            Deed::Eat => "eat",
            Deed::Beat => "beat",
            Deed::Breed => "breed",
            Deed::Tame => "tame",
            Deed::Get => "get",
            Deed::Make => "make",
            Deed::Put => "put",
            Deed::Visit => "visit",
            Deed::Other => "other",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub key: Box<str>, // the criterion's name, as a player's file has it
    pub about: About,
    pub name: String,
    pub deed: Deed,
}

/// What parts are named by: the packs (what is in a tag) and the words.
pub struct Names<'a> {
    pub packs: &'a Packs,
    pub words: &'a Tongue<'a>,
}

/// The kinds of what conditions name, in the order one is preferred to another that tells the parts apart as well.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Look,
    Biome,
    Mob,
    Place,
    Thing,
    Block,
    Recipe,
}

const ORDER: [Kind; 7] = [Kind::Look, Kind::Biome, Kind::Mob, Kind::Place, Kind::Thing, Kind::Block, Kind::Recipe];

/// No more parts of one advancement are read, nor names of one part.
const MOST: usize = 1024;
const NAMED: usize = 64;

type Named = Vec<(Kind, String)>;

/// An advancement's parts and how they are wanted: groups, any one part of each.
pub fn read(j: &Value, names: &Names) -> (Vec<Part>, Vec<Vec<u16>>) {
    let Some(criteria) = j["criteria"].as_object() else { return Default::default() };
    let keys: Vec<&String> = criteria.keys().take(MOST).collect();
    let at = |k: &str| keys.iter().position(|n| *n == k).map(|n| n as u16);
    let mut needs: Vec<Vec<u16>> = j["requirements"].as_array().into_iter().flatten().map(|g| g.as_array().into_iter().flatten().filter_map(Value::as_str).filter_map(at).collect()).filter(|g: &Vec<u16>| !g.is_empty()).collect();
    if needs.is_empty() {
        needs = (0..keys.len() as u16).map(|n| vec![n]).collect();
    }
    let known: Vec<Named> = keys.iter().map(|k| named(&criteria[*k])).collect();
    // The kind the parts differ by the most in.
    let differ = |kind: Kind| known.iter().filter_map(|n| n.iter().find(|n| n.0 == kind)).map(|n| &n.1).collect::<HashSet<_>>().len();
    let best = ORDER.into_iter().map(|k| (differ(k), k)).reduce(|a, b| if b.0 > a.0 { b } else { a }).filter(|b| b.0 > 0).map(|b| b.1);
    let parts = keys.iter().zip(&known).map(|(key, named)| {
        let c = &criteria[*key];
        let trigger = c["trigger"].as_str().unwrap_or("");
        let of = |kind| named.iter().find(|n| n.0 == kind);
        // Several that ask the same of all (one thing, given in two ways) are told apart by their names.
        let hit = best.and_then(of).filter(|_| keys.len() == 1 || differ(best.unwrap_or(Kind::Look)) > 1).or_else(|| ORDER.into_iter().filter(|_| keys.len() == 1).find_map(of));
        let (about, name) = hit.and_then(|(kind, id)| names.about(*kind, id)).unwrap_or_else(|| (About::Word, plain(key)));
        Part { key: key.as_str().into(), deed: deed(trigger, &about), about, name }
    });
    let mut parts: Vec<Part> = parts.collect();
    // Two of one name: the file's own names tell them apart, without the words they all begin with ("got handle", "got plate").
    let twice: HashSet<String> = parts.iter().enumerate().filter(|(n, p)| parts[..*n].iter().any(|o| o.name == p.name)).map(|(_, p)| p.name.clone()).collect();
    for name in twice {
        let same: Vec<usize> = (0..parts.len()).filter(|&n| parts[n].name == name && parts[n].about != About::Word).collect();
        let own: Vec<String> = same.iter().map(|&n| plain(&parts[n].key).to_lowercase()).collect();
        let words: Vec<Vec<&str>> = own.iter().map(|o| o.split(' ').collect()).collect();
        let least = words.iter().map(Vec::len).min().unwrap_or(1) - 1;
        let begin = (0..least).take_while(|&k| words.iter().all(|w| w[k] == words[0][k])).count();
        for (n, w) in same.into_iter().zip(&words) {
            parts[n].name = format!("{name} ({})", w[begin..].join(" "));
        }
    }
    (parts, needs)
}

/// All a file names, for the words to look up: ids of any kind, what is on its icon left out (it is not told of).
pub fn ids(j: &Value) -> HashSet<String> {
    j["criteria"].as_object().into_iter().flat_map(|c| c.values().take(MOST)).flat_map(named).map(|(_, id)| full(&id)).collect()
}

fn deed(trigger: &str, about: &About) -> Deed {
    match trigger.trim_start_matches("minecraft:") {
        "consume_item" => Deed::Eat,
        "player_killed_entity" => Deed::Beat,
        "bred_animals" => Deed::Breed,
        "tame_animal" => Deed::Tame,
        "inventory_changed" => Deed::Get,
        "recipe_crafted" => Deed::Make,
        "placed_block" => Deed::Put,
        _ if matches!(about, About::Biome(_) | About::Place(_)) => Deed::Visit,
        _ => Deed::Other,
    }
}

/// What a criterion's conditions name.
fn named(c: &Value) -> Named {
    let mut out = Named::new();
    walk(&c["conditions"], "conditions", &mut out, 0);
    out
}

fn walk(v: &Value, key: &str, out: &mut Named, deep: usize) {
    if deep > 24 || out.len() >= NAMED {
        return;
    }
    match v {
        Value::Array(a) => a.iter().for_each(|v| walk(v, key, out, deep + 1)),
        Value::Object(o) => {
            // What must not be is not what is asked for.
            if [o.get("type"), o.get("condition")].into_iter().flatten().any(|t| t == "minecraft:inverted" || t == "inverted") {
                return;
            }
            for (k, x) in o {
                let k = k.strip_prefix("minecraft:").unwrap_or(k);
                let mut put = |kind| match x {
                    Value::String(s) => out.push((kind, s.clone())),
                    Value::Array(a) if a.iter().all(Value::is_string) => out.extend(a.iter().take(NAMED).filter_map(Value::as_str).map(|s| (kind, s.to_string()))),
                    x => walk(x, k, out, deep + 1),
                };
                match k {
                    "biome" | "biomes" => put(Kind::Biome),
                    "structure" | "structures" | "feature" => put(Kind::Place),
                    "entity_type" => put(Kind::Mob),
                    // A mob in the files before 26.1; there a loot condition is named so too, and its own parts are beside it.
                    "type" if !x.is_object() => {
                        const WHO: [&str; 16] = [
                            "predicate", "entity", "child", "parent", "partner", "vehicle", "passenger", "targeted_entity", "source_entity", "direct_entity", "victims", "victim",
                            "villager", "zombie", "projectile", "source",
                        ];
                        const NOT: [&str; 6] = ["predicate", "term", "terms", "condition", "entity", "blocks"];
                        if WHO.contains(&key) && !NOT.iter().any(|n| o.contains_key(*n)) {
                            put(Kind::Mob);
                        }
                    }
                    "items" | "item" => put(Kind::Thing),
                    "tag" if key == "item" || key == "items" => out.extend(x.as_str().map(|t| (Kind::Thing, format!("#{t}")))),
                    "blocks" | "block" => put(Kind::Block),
                    "recipe" | "recipes" | "recipe_id" => put(Kind::Recipe),
                    // A look: "cat/variant" among a mob's components, `variant` beside its type before 1.21.5.
                    "variant" => {
                        let mob = o.get("type").and_then(Value::as_str).unwrap_or("");
                        out.extend(x.as_str().map(|l| (Kind::Look, format!("{} {}", full(mob), full(l)))));
                    }
                    "catType" => out.extend(x.as_str().and_then(|t| t.rsplit('/').next()).map(|l| (Kind::Look, format!("minecraft:cat {}", full(l.trim_end_matches(".png")))))),
                    k if k.ends_with("/variant") => out.extend(x.as_str().map(|l| (Kind::Look, format!("{} {}", full(k.trim_end_matches("/variant")), full(l))))),
                    "nbt" | "state" | "flags" | "properties" => {}
                    k => walk(x, k, out, deep + 1),
                }
            }
        }
        _ => {}
    }
}

impl Names<'_> {
    /// What a part names, with its name; None: nothing one could call it by.
    fn about(&self, kind: Kind, id: &str) -> Option<(About, String)> {
        let tag = id.starts_with('#');
        if kind == Kind::Look {
            let (mob, look) = id.split_once(' ')?;
            let word = look.split(':').nth(1).unwrap_or(look).to_string();
            return Some((About::Look { mob: mob.to_string(), look: look.to_string() }, t!("advancements-look", look = format!("{}-{word}", mob.rsplit(':').next().unwrap_or("")), name = plain(&word))));
        }
        let (id, whole) = (full(id), full(id));
        // Of a tag, its first: that is its picture; its own name stands for all.
        let id = if tag { self.first(kind, &id)? } else { id };
        let (ns, path) = whole.split_once(':')?;
        let key = path.replace('/', ".");
        let own = || match kind {
            Kind::Thing | Kind::Block | Kind::Recipe => self.words.word(&format!("tag.item.{ns}.{key}")).or_else(|| self.words.word(&format!("tag.block.{ns}.{key}"))),
            _ => None,
        };
        let group = tag.then(|| own().map_or_else(|| plain(path), str::to_string));
        let word = |k: &str| self.words.word(&format!("{k}.{ns}.{key}")).map(str::to_string);
        Some(match kind {
            Kind::Biome => (About::Biome(id), group.or_else(|| word("biome")).unwrap_or_else(|| plain(path))),
            Kind::Mob => (About::Mob(id), group.or_else(|| word("entity")).unwrap_or_else(|| plain(path))),
            Kind::Place => {
                let game = kinds::game_kind(&whole).filter(|_| !tag).map(|(_, kind)| t!("world-structure", kind = kind));
                (About::Place(id), group.or(game).unwrap_or_else(|| plain(path)))
            }
            Kind::Recipe => {
                let id = self.made(&id)?;
                let name = self.thing(&id)?;
                (About::Thing(id), name)
            }
            _ => {
                let name = group.or_else(|| self.thing(&id)).unwrap_or_else(|| plain(path));
                (About::Thing(id), name)
            }
        })
    }

    /// A thing's or a block's name. Smithing templates and banner patterns have one name for all; `.new` is the one by which
    /// the game itself tells them apart.
    fn thing(&self, id: &str) -> Option<String> {
        let (ns, path) = id.split_once(':')?;
        let path = path.replace('/', ".");
        ["item", "block"].iter().find_map(|k| self.words.word(&format!("{k}.{ns}.{path}.new")).or_else(|| self.words.word(&format!("{k}.{ns}.{path}")))).map(str::to_string)
    }

    /// The thing a recipe is about, by the recipe's name: the longest beginning of it that is a thing's.
    fn made(&self, recipe: &str) -> Option<String> {
        let (ns, path) = recipe.split_once(':')?;
        let mut path = path.rsplit('/').next()?;
        loop {
            let id = format!("{ns}:{path}");
            if self.packs.is_thing(&id) || self.thing(&id).is_some() {
                return Some(id);
            }
            path = path.rsplit_once('_')?.0;
        }
    }

    /// The first of a tag.
    fn first(&self, kind: Kind, id: &str) -> Option<String> {
        let folders: &[&str] = match kind {
            Kind::Biome => &["worldgen/biome"],
            Kind::Place => &["worldgen/structure"],
            Kind::Mob => &["entity_type", "entity_types"],
            Kind::Block => &["block", "blocks"],
            _ => &["item", "items"],
        };
        folders.iter().find_map(|f| self.packs.tag(f, id)?.first().cloned())
    }
}
