//! What there is to achieve in a world: the advancements of the game, of the mods turned on and of the world's own data packs,
//! each file as the game takes it (`loot/packs.rs`: a later pack over an earlier one). One the game would not load is not here:
//! a condition of its mod loader says no, its parent is not there, its file is broken. A condition not known here is taken as
//! met and told of (`Set::unsure`). Only those with words and a picture are shown (`display`): recipes the game gives have none.

use super::land::Home;
use super::parts::{self, About, Names, Part};
use crate::game::jar;
use crate::world::loot::packs::{Kinds, Mod, Packs};
use crate::world::loot::table::Data;
use crate::world::marks::{END, NETHER, OVERWORLD};
use crate::world::stack::Stack;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The files read: of 1.21 and later, of the games before; the tags conditions and criteria name, in both spellings.
const KINDS: Kinds = Kinds {
    files: &["advancement", "advancements"],
    tags: &["item", "block", "entity_type", "worldgen/biome", "worldgen/structure", "items", "blocks", "entity_types"],
    format: None,
};

/// No more advancements with a picture are kept, nor longer words of one.
const MOST: usize = 8192;
const LETTERS: usize = 600;

/// The frame an advancement has in the game: an ordinary one, a goal, a challenge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Frame {
    #[default]
    Task,
    Goal,
    Challenge,
}

#[derive(Clone, Debug, Default)]
pub struct Def {
    pub source: usize,
    pub title: String,
    pub about: String,
    pub icon: Stack,
    pub frame: Frame,
    pub hidden: bool,
    pub section: usize, // its page in the game (`Set::sections`)
    pub first: bool,    // the page's own: the one it starts from
    pub parts: Vec<Part>,
    pub needs: Vec<Vec<u16>>, // what is to be done: of each group any one of `parts`
}

/// A page of the game's window: its name and the picture behind it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub name: String,
    pub back: String, // a texture ("minecraft:block/bricks"); empty: none
}

/// Whose advancements: the game's, a mod's, a data pack's.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub name: String,
    pub defs: Vec<usize>, // in `Set::defs`, page by page, each after the one it goes on from
    pub section: usize,   // whose picture stands for it: its own first page's, else that of the page most of its are on
    pub face: usize,      // and whose icon
}

#[derive(Debug, Default)]
pub struct Set {
    pub defs: Vec<Def>,
    pub sections: Vec<Section>,
    pub sources: Vec<Source>, // the game's first, then those with the most
    pub by_id: HashMap<String, usize>,
    /// Those with no words, by their ids: known, so a player's file that has them holds nothing unknown.
    pub plain: HashSet<Box<str>>,
    /// Conditions nothing is known of, and what stands under them.
    pub unsure: Vec<(String, String)>,
    /// Where the biomes the parts name are (`land.rs`).
    pub homes: HashMap<String, Home>,
    /// The game has none: it is from before 1.12.
    pub none: bool,
}

/// Where all is read from.
pub struct Where<'a> {
    pub game: &'a Path,
    pub format: Option<jar::Format>, // of the game's data packs
    pub mods: &'a [Mod],
    pub loaded: &'a HashSet<String>, // the ids of all mods there are, those packed in others too
    pub titles: &'a HashMap<String, String>, // what mods are called, by their ids
    pub jars: &'a HashMap<String, Vec<PathBuf>>, // the mods' files by their namespaces
    pub world: &'a Path,
    pub lang: &'a str, // the game's code of the language shown
    pub words: &'a [HashMap<String, String>], // the game's own words: in that language, in English
}

/// A file as it was read: its words not looked up yet.
struct Raw {
    id: String,
    of: String,
    json: Value,
}

pub fn read(w: &Where) -> Option<Set> {
    let none = Set { none: true, ..Set::default() };
    let Some(packs) = Packs::of(w.game, w.mods, w.world, Kinds { format: w.format, ..KINDS }) else {
        return jar::open_jar(w.game).map(|_| none); // the game is there, nothing of the kind in it
    };
    // The folder of the game's own files is the one the game reads (`advancements` till 1.21); a mod may have both.
    let kind = if packs.game_has("advancement") { "advancement" } else { "advancements" };
    if !packs.game_has(kind) {
        return Some(none);
    }
    let mut set = Set::default();
    let mut all: HashMap<String, Raw> = HashMap::new();
    for (id, of) in packs.whose(kind) {
        let Some(json) = packs.bytes(kind, &id).and_then(|(_, b)| jar::json(&b)) else { continue };
        let Some(json) = loaded(json, &packs, w, &id, &mut set.unsure) else { continue };
        if json["criteria"].as_object().is_some_and(|c| !c.is_empty()) {
            // Thousands are there for the recipes alone: of those only what they go on from is of use.
            let json = if shown(&json) { json } else { serde_json::json!({ "parent": json["parent"] }) };
            all.insert(id.clone(), Raw { id, of: of.to_string(), json });
        }
    }
    // The game leaves out one whose parent it has not got, and then those that go on from it.
    let up = |r: &Raw| r.json["parent"].as_str().map(full);
    let mut good: HashMap<&str, bool> = HashMap::new();
    for start in all.values() {
        let (mut way, mut at, mut there) = (Vec::new(), start, true);
        loop {
            if let Some(&known) = good.get(at.id.as_str()) {
                there = known;
                break;
            }
            way.push(at.id.as_str());
            match up(at) {
                None => break,
                Some(p) => match all.get(&p).filter(|p| !way.contains(&p.id.as_str())) {
                    Some(p) => at = p,
                    None => {
                        there = false;
                        break;
                    }
                },
            }
        }
        way.into_iter().for_each(|id| {
            good.insert(id, there);
        });
    }
    let good: HashSet<String> = good.into_iter().filter(|g| g.1).map(|g| g.0.to_string()).collect();
    all.retain(|id, _| good.contains(id));
    set.plain = all.values().filter(|r| !shown(&r.json)).map(|r| r.id.as_str().into()).collect();
    lay_out(&mut set, &all, &packs, w);
    let biomes = set.defs.iter().flat_map(|d| &d.parts).filter_map(|p| if let About::Biome(b) = &p.about { Some(b.clone()) } else { None });
    set.homes = biomes.collect::<HashSet<String>>().into_iter().map(|b| (b.clone(), home(&b, &packs))).collect();
    Some(set)
}

/// Which dimension a biome is of and whether it is under the ground: by the tags of the game and of the mod loaders. The
/// game's own have none for being under it: it calls them caves, all but one.
fn home(biome: &str, packs: &Packs) -> Home {
    let within = |tag: &str| ["minecraft:is_", "c:is_"].iter().any(|t| packs.tag("worldgen/biome", &format!("{t}{tag}")).is_some_and(|l| l.iter().any(|b| b == biome)));
    let dim = [("nether", NETHER), ("end", END), ("overworld", OVERWORLD)].into_iter().find(|d| within(d.0)).map(|d| d.1);
    let named = biome == "minecraft:deep_dark" || biome.split([':', '_', '/']).any(|w| w == "cave" || w == "caves" || w == "cavern" || w == "caverns");
    Home { dim, under: named || ["underground", "cave"].iter().any(|t| within(t)) }
}

/// Whether the game shows it: with words and a picture.
fn shown(j: &Value) -> bool {
    j["display"].is_object()
}

/// "stick" -> "minecraft:stick".
pub fn full(id: &str) -> String {
    let id = id.trim_start_matches('#');
    if id.contains(':') { id.to_string() } else { format!("minecraft:{id}") }
}

/// Those with words in the order they are shown, page by page, and whose they are.
fn lay_out(set: &mut Set, all: &HashMap<String, Raw>, packs: &Packs, w: &Where) {
    let mut under: HashMap<Option<String>, Vec<&Raw>> = HashMap::new();
    for r in all.values() {
        under.entry(r.json["parent"].as_str().map(full)).or_default().push(r);
    }
    // The game's pages first, in the order it has them; mods' by their ids; so are those that go on from the same one.
    let place = |r: &Raw| {
        const PAGES: [&str; 5] = ["minecraft:story/root", "minecraft:nether/root", "minecraft:end/root", "minecraft:adventure/root", "minecraft:husbandry/root"];
        PAGES.iter().position(|p| *p == r.id).unwrap_or(PAGES.len())
    };
    under.values_mut().for_each(|v| v.sort_by(|a, b| (place(a), &a.id).cmp(&(place(b), &b.id))));
    let mut order: Vec<(&Raw, usize)> = Vec::new();
    let mut roots: Vec<&Raw> = Vec::new();
    for root in under.get(&None).into_iter().flatten() {
        let section = roots.len();
        roots.push(root);
        let mut left = vec![*root];
        while let Some(r) = left.pop() {
            if shown(&r.json) && order.len() < MOST {
                order.push((r, section));
            }
            left.extend(under.get(&Some(r.id.clone())).into_iter().flatten().rev());
        }
    }
    let words = Tongue::of(&order, w);
    let names = Names { packs, words: &words };
    let mut whose: Vec<&str> = Vec::new();
    for (r, section) in order {
        // A pack the game itself carries for trying what is to come is the game's.
        let of = if r.of == "vanilla" || w.titles.contains_key(&r.of) || r.of.starts_with("file/") { r.of.as_str() } else { "vanilla" };
        let source = whose.iter().position(|o| *o == of).unwrap_or_else(|| {
            whose.push(of);
            set.sources.push(Source { name: called(of, w.titles), ..Source::default() });
            whose.len() - 1
        });
        let d = &r.json["display"];
        let (parts, needs) = parts::read(&r.json, &names);
        let frame = match d["frame"].as_str() {
            Some("challenge") => Frame::Challenge,
            Some("goal") => Frame::Goal,
            _ => Frame::Task,
        };
        set.by_id.insert(r.id.clone(), set.defs.len());
        set.sources[source].defs.push(set.defs.len());
        set.defs.push(Def {
            source,
            title: words.text(&d["title"]),
            about: words.text(&d["description"]),
            icon: icon(&d["icon"]),
            frame,
            hidden: d["hidden"].as_bool().unwrap_or(false),
            section,
            first: r.json["parent"].is_null(),
            parts,
            needs,
        });
    }
    set.sections = roots.iter().map(|r| Section { name: words.text(&r.json["display"]["title"]), back: back(r.json["display"]["background"].as_str().unwrap_or("")) }).collect();
    for s in &mut set.sources {
        let own = s.defs.iter().copied().find(|&d| set.defs[d].first);
        let mut on: HashMap<usize, usize> = HashMap::new();
        s.defs.iter().for_each(|&d| *on.entry(set.defs[d].section).or_default() += 1);
        s.face = own.or(s.defs.first().copied()).unwrap_or(0);
        s.section = own.map(|d| set.defs[d].section).or_else(|| on.into_iter().max_by_key(|&(k, n)| (n, std::cmp::Reverse(k))).map(|m| m.0)).unwrap_or(0);
    }
    // The game's first, then those with the most.
    let mut by: Vec<usize> = (0..set.sources.len()).collect();
    by.sort_by_key(|&s| (whose[s] != "vanilla", std::cmp::Reverse(set.sources[s].defs.len()), set.sources[s].name.to_lowercase()));
    set.sources = by.iter().map(|&s| std::mem::take(&mut set.sources[s])).collect();
    for (n, s) in set.sources.iter().enumerate() {
        s.defs.iter().for_each(|&d| set.defs[d].source = n);
    }
}

/// What a source is called: the game, a mod by its name, a data pack by its file's.
fn called(of: &str, titles: &HashMap<String, String>) -> String {
    match of.strip_prefix("file/") {
        Some(f) => f.strip_suffix(".zip").unwrap_or(f).to_string(),
        None if of == "vanilla" => "Minecraft".to_string(),
        None => titles.get(of).cloned().unwrap_or_else(|| super::super::plain(of)),
    }
}

/// The texture behind a page: written whole, with its folder and ending, before 1.21.5.
fn back(id: &str) -> String {
    if id.is_empty() {
        return String::new();
    }
    let id = full(id);
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", &id));
    let path = path.strip_prefix("textures/").unwrap_or(path);
    format!("{ns}:{}", path.strip_suffix(".png").unwrap_or(path))
}

/// The thing on an advancement: named `item` before 1.20.5, `id` since; with the looks the pictures know.
fn icon(j: &Value) -> Stack {
    let id = j["id"].as_str().or(j["item"].as_str()).or(j.as_str()).unwrap_or("");
    let own = |k: &str| j["components"].get(format!("minecraft:{k}")).or_else(|| j["components"].get(k));
    let text = |v: Option<&Value>| v.and_then(Value::as_str).map(full);
    let dye = own("dyed_color").and_then(|c| c.as_u64().or(c["rgb"].as_u64())).map(|c| c as u32);
    let potion = text(own("potion_contents").and_then(|p| p.get("potion").or(Some(p))));
    Stack { id: full(id), n: 1, model: text(own("item_model")), dye, potion, ..Default::default() }
}

// ---------- conditions ----------

/// The file as the mod loader leaves it: None, it would not load it. Forge had several in one file, each with conditions of
/// its own, the first whose are met taken.
fn loaded(mut j: Value, packs: &Packs, w: &Where, id: &str, unsure: &mut Vec<(String, String)>) -> Option<Value> {
    let mut met = |j: &Value| {
        ["fabric:load_conditions", "neoforge:conditions", "forge:conditions", "conditions"].iter().filter_map(|k| j.get(*k)).all(|c| {
            each(c).iter().all(|c| {
                condition(c, packs, w).unwrap_or_else(|| {
                    let name = c["condition"].as_str().or(c["type"].as_str()).unwrap_or("?");
                    unsure.push((name.to_string(), id.to_string()));
                    true
                })
            })
        })
    };
    if let Some(Value::Array(several)) = j.get_mut("advancements").map(Value::take) {
        return several.into_iter().find(|v| met(v)).map(|mut v| v["advancement"].take());
    }
    met(&j).then_some(j)
}

/// One value or a list of them.
fn each(v: &Value) -> &[Value] {
    match v {
        Value::Array(a) => a,
        Value::Null => &[],
        v => std::slice::from_ref(v),
    }
}

/// Whether a condition of Fabric, Forge or NeoForge is met; None: not known here.
fn condition(c: &Value, packs: &Packs, w: &Where) -> Option<bool> {
    let name = c["condition"].as_str().or(c["type"].as_str())?;
    let ids = |v: &Value| -> Vec<String> { each(v).iter().filter_map(Value::as_str).map(str::to_string).collect() };
    let mod_there = |id: &String| w.loaded.contains(id);
    // All of them, any of them: known as soon as one settles it.
    let all = |of: &Value| settled(each(of).iter().map(|c| condition(c, packs, w)), false);
    let any = |of: &Value| settled(each(of).iter().map(|c| condition(c, packs, w)), true);
    let of = |keys: [&str; 2]| c.get(keys[0]).or_else(|| c.get(keys[1])).unwrap_or(&Value::Null);
    match name.split_once(':')? {
        (_, "true" | "always") => Some(true),
        (_, "false" | "never") => Some(false),
        (_, "not") => condition(&c["value"], packs, w).map(|v| !v),
        (_, "and") => all(of(["values", "children"])),
        (_, "or") => any(of(["values", "children"])),
        ("fabric", "all_mods_loaded") => Some(ids(&c["values"]).iter().all(mod_there)),
        ("fabric", "any_mods_loaded" | "any_mod_loaded") => Some(ids(&c["values"]).iter().any(mod_there)),
        ("forge" | "neoforge", "mod_loaded") => c["modid"].as_str().map(|m| w.loaded.contains(m)),
        ("forge" | "neoforge", "item_exists") => thing(c["item"].as_str()?, packs, w),
        ("fabric", "registry_contains") if things(&c["registry"]) => settled(ids(&c["values"]).iter().map(|i| thing(i, packs, w)), false),
        ("neoforge", "registered") if things(&c["registry"]) => thing(c["value"].as_str()?, packs, w),
        // Tags: only those of things are put together here.
        ("fabric", "item_tags_populated") => Some(ids(&c["values"]).iter().all(|t| filled(t, packs))),
        ("fabric", "tags_populated") if things(&c["registry"]) => Some(ids(&c["values"]).iter().all(|t| filled(t, packs))),
        ("forge" | "neoforge", "tag_empty") if things(&c["registry"]) => c["tag"].as_str().map(|t| !filled(t, packs)),
        _ => None,
    }
}

/// Whether a condition's registry is that of things: the one meant when none is named.
fn things(registry: &Value) -> bool {
    registry.as_str().is_none_or(|r| r.trim_start_matches("minecraft:") == "item")
}

fn filled(tag: &str, packs: &Packs) -> bool {
    ["item", "items"].iter().any(|k| packs.tag(k, &full(tag)).is_some_and(|t| !t.is_empty()))
}

/// Of several answers: any that says `ends` settles it, one not known leaves it open.
fn settled(mut all: impl Iterator<Item = Option<bool>>, ends: bool) -> Option<bool> {
    let mut open = false;
    let hit = all.any(|a| {
        open |= a.is_none();
        a == Some(ends)
    });
    if hit { Some(ends) } else { (!open).then_some(!ends) }
}

/// Whether a thing is there: known by its model; of a mod that is not there, none is. Before 1.21.4 things have no such file.
fn thing(id: &str, packs: &Packs, w: &Where) -> Option<bool> {
    let id = full(id);
    let ns = id.split(':').next().unwrap_or("");
    if packs.is_thing(&id) {
        Some(true)
    } else if packs.is_thing("minecraft:stick") || ns != "minecraft" && !w.jars.contains_key(ns) {
        Some(false)
    } else {
        None
    }
}

// ---------- words ----------

/// The words of the advancements, in the language shown and in English.
pub struct Tongue<'a> {
    game: &'a [HashMap<String, String>],
    mods: [HashMap<String, String>; 2],
}

impl Tongue<'_> {
    /// Looks up all the words asked for: the game's own are at hand, a mod's are in its file.
    fn of<'a>(all: &[(&Raw, usize)], w: &Where<'a>) -> Tongue<'a> {
        let mut out = Tongue { game: w.words, mods: Default::default() };
        let mut files: HashSet<&Path> = HashSet::new();
        let mut keys: HashSet<String> = HashSet::new();
        for (r, _) in all {
            let d = &r.json["display"];
            [&d["title"], &d["description"]].into_iter().for_each(|t| keys_of(t, &mut keys));
            files.extend(w.mods.iter().filter(|m| m.id == r.of).map(|m| m.path.as_path()));
            for id in parts::ids(&r.json) {
                let Some((ns, path)) = id.split_once(':') else { continue };
                if let Some(jars) = w.jars.get(ns) {
                    files.extend(jars.iter().map(PathBuf::as_path));
                    let path = path.replace('/', ".");
                    keys.extend(["item", "block", "entity", "biome"].map(|k| format!("{k}.{ns}.{path}")));
                }
            }
        }
        keys.retain(|k| !out.game.iter().any(|g| g.contains_key(k)));
        for file in files {
            let Some(mut z) = jar::open_jar(file) else { continue };
            for (n, code) in [w.lang, "en_us"].into_iter().enumerate() {
                out.mods[n].extend(jar::jar_lang(&mut z, code).into_iter().filter(|(k, _)| keys.contains(k)));
            }
            // A mod that is a few put together has their words in the jars packed in it.
            let ends = [w.lang, "en_us"].map(|c| format!("/lang/{c}.json"));
            for mut z in jar::packed(&mut z, &|n| ends.iter().any(|e| n.ends_with(e)), 1) {
                for (n, end) in ends.iter().enumerate() {
                    let names: Vec<String> = z.file_names().flatten().filter(|f| f.starts_with("assets/") && f.ends_with(end)).map(|f| f.into_owned()).collect();
                    for b in names.iter().filter_map(|f| jar::entry(&mut z, f)) {
                        out.mods[n].extend(jar::lang_map(&b).into_iter().filter(|(k, _)| keys.contains(k)));
                    }
                }
            }
        }
        out
    }

    /// The word of a key.
    pub fn word(&self, key: &str) -> Option<&str> {
        let (own, english) = (self.game.first(), self.game.get(1));
        [Some(&self.mods[0]), own, Some(&self.mods[1]), english].into_iter().flatten().find_map(|m| m.get(key)).map(String::as_str)
    }

    /// The words of a text as the game writes them in its files, without its signs for colours.
    pub fn text(&self, v: &Value) -> String {
        let mut out = String::new();
        self.put(v, &mut out, 0);
        let mut plain = String::with_capacity(out.len());
        let mut it = out.chars();
        while let Some(c) = it.next() {
            match c {
                '§' => drop(it.next()),
                c => plain.push(c),
            }
        }
        plain.chars().take(LETTERS).collect::<String>().trim().to_string()
    }

    fn put(&self, v: &Value, out: &mut String, deep: usize) {
        if deep > 8 || out.len() > LETTERS * 4 {
            return;
        }
        match v {
            Value::String(s) => out.push_str(s),
            Value::Number(n) => out.push_str(&n.to_string()),
            Value::Array(a) => a.iter().for_each(|v| self.put(v, out, deep + 1)),
            Value::Object(o) => {
                if let Some(t) = o.get("text").and_then(Value::as_str) {
                    out.push_str(t);
                } else if let Some(k) = o.get("translate").and_then(Value::as_str) {
                    let words = self.word(k).or_else(|| o.get("fallback").and_then(Value::as_str)).unwrap_or(k);
                    let with: Vec<String> = each(o.get("with").unwrap_or(&Value::Null)).iter().map(|w| {
                        let mut s = String::new();
                        self.put(w, &mut s, deep + 1);
                        s
                    }).collect();
                    out.push_str(&filled_in(words, &with));
                }
                each(o.get("extra").unwrap_or(&Value::Null)).iter().for_each(|v| self.put(v, out, deep + 1));
            }
            _ => {}
        }
    }
}

/// The keys of the words a text is made of.
fn keys_of(v: &Value, out: &mut HashSet<String>) {
    match v {
        Value::Array(a) => a.iter().for_each(|v| keys_of(v, out)),
        Value::Object(o) => {
            out.extend(o.get("translate").and_then(Value::as_str).map(str::to_string));
            ["with", "extra"].iter().filter_map(|k| o.get(*k)).for_each(|v| keys_of(v, out));
        }
        _ => {}
    }
}

/// "%s of %2$s" with its places filled in, as the game's language files have them.
fn filled_in(words: &str, with: &[String]) -> String {
    let (mut out, mut rest, mut next) = (String::new(), words, 0);
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        if let Some(r) = rest.strip_prefix('%') {
            out.push('%');
            rest = r;
        } else if let Some(r) = rest.strip_prefix(['s', 'd']) {
            out.push_str(with.get(next).map_or("", String::as_str));
            (next, rest) = (next + 1, r);
        } else if let Some((n, r)) = rest.split_once('$').and_then(|(n, r)| Some((n.parse::<usize>().ok()?, r.strip_prefix(['s', 'd'])?))) {
            out.push_str(n.checked_sub(1).and_then(|n| with.get(n)).map_or("", String::as_str));
            rest = r;
        } else {
            out.push('%');
        }
    }
    out + rest
}
