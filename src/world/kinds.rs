//! Structures as kinds, not ids (the world window's lists, finding and map): the variants of one (a village of the
//! plains, of the desert…, a mod's tavern of each wood) are one kind that opens on its variants, grouped by where
//! they come from (the game, a mod, a datapack, or none found any more), named as the game's words, the mod's
//! language files, or neatly from the id. The mods' and datapacks' files are read for that in the background.

use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Words as they are compared: in small letters, "ё" as "е" (as most people type it).
pub(super) fn fold(s: &str) -> String {
    s.to_lowercase().replace('ё', "е")
}

/// The game's own kind of a structure ("minecraft:village_plains" -> ("village", "village")): the start of its id that
/// tells the kind, and the kind as `world-structure` names it. None: not one of the game's (a mod's, or a datapack's
/// that puts its own in the game's namespace).
pub(super) fn game_kind(id: &str) -> Option<(&'static str, &'static str)> {
    const KINDS: [(&str, &str); 22] = [
        ("village", "village"),
        ("mineshaft", "mineshaft"),
        ("stronghold", "stronghold"),
        ("fortress", "fortress"),
        ("bastion", "bastion"),
        ("end_city", "end_city"),
        ("mansion", "mansion"),
        ("monument", "monument"),
        ("desert_pyramid", "temple"),
        ("jungle_pyramid", "temple"),
        ("swamp_hut", "hut"),
        ("igloo", "igloo"),
        ("shipwreck", "shipwreck"),
        ("ocean_ruin", "ruins"),
        ("trail_ruins", "trail_ruins"),
        ("pillager_outpost", "outpost"),
        ("ancient_city", "ancient_city"),
        ("trial_chambers", "trial_chambers"),
        ("ruined_portal", "portal"),
        ("buried_treasure", "treasure"),
        ("nether_fossil", "fossil"),
        ("abandoned_camp", "camp"),
    ];
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    KINDS.into_iter().find(|(p, _)| ns == "minecraft" && path.starts_with(p))
}

/// Where structures come from: their section in the lists.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Source {
    Game,
    Mod(String),  // a mod's name
    Pack(String), // a datapack's name
    Unknown,      // none in the game folder has it any more (they stay in the world)
}

impl Source {
    /// The sections' order: the game's, the mods' and the datapacks' by name, the unknown last.
    fn order(&self) -> (u8, String) {
        match self {
            Source::Game => (0, String::new()),
            Source::Mod(n) => (1, fold(n)),
            Source::Pack(n) => (2, fold(n)),
            Source::Unknown => (3, String::new()),
        }
    }

    pub(super) fn key(&self) -> String {
        format!("{self:?}")
    }

    pub(super) fn title(&self) -> String {
        match self {
            Source::Game => t!("world_find-source-game"),
            Source::Mod(n) => n.clone(),
            Source::Pack(n) => t!("world_find-source-pack", name = n),
            Source::Unknown => t!("world_find-source-unknown"),
        }
    }

    pub(super) fn tip(&self) -> Option<String> {
        (*self == Source::Unknown).then(|| t!("world_find-source-unknown.tip"))
    }
}

/// What the mods' and datapacks' files tell of their structures.
#[derive(Default, Debug)]
pub(super) struct Files {
    pub(super) names: HashMap<String, (Option<String>, Option<String>)>, // an id -> its name in the language shown, in English
    pub(super) from: HashMap<String, Source>, // an id -> whose files have it (for the game's namespace and namespaces no mod is known by)
    pub(super) biomes: HashMap<String, String>, // "biome.terralith.alpine_highlands" -> its name (the language shown, else English)
}

/// One kind of structure in the lists.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct KindOf {
    pub(super) key: String,     // what it is known by while the window is open
    pub(super) name: String,    // "Деревня", "Таверна", "Abandoned camp"
    pub(super) from_id: bool,   // named from its id: neither the game nor its mod has words for it
    pub(super) source: Source,  // its section
    pub(super) ids: Vec<u16>,   // in `Colors::structures`
    pub(super) n: usize,        // how many there are
    pub(super) variants: Vec<Variant>, // when it has more than one id: the plain one first, then by name
}

/// One variant of a kind (one id): by biome, wood, warmth, number.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Variant {
    pub(super) key: String,   // its id
    pub(super) name: String,  // under its kind: "Равнины", "Берёзовая таверна", "Обычный вид"
    pub(super) full: String,  // alone (lit, found): "Деревня: Равнины", "Берёзовая таверна"
    pub(super) from_id: bool, // named from its id
    pub(super) ids: Vec<u16>,
    pub(super) n: usize,
}

/// What naming structures takes beside their ids.
pub(super) struct Words<'a> {
    pub(super) files: &'a Files,
    pub(super) mods: &'a HashMap<String, String>, // a namespace -> its mod's name
    pub(super) biomes: &'a HashSet<String>,       // the biomes known, by path ("alpine_highlands"): met in the world, and the game's own
    pub(super) game: &'a HashMap<String, String>, // the game's words ("biome.minecraft.plains" -> "Равнины")
}

/// Words that tell a variant of a structure rather than what it is: biomes, woods, warmth, seasons. Mods put them
/// before, after or inside the rest ("tavern_birch", "desert_pyramid", "overrun_plains_village").
const VARIANT_WORDS: [&str; 51] = [
    "plains", "desert", "savanna", "snowy", "snow", "taiga", "jungle", "swamp", "mesa", "badlands", "beach", "beached", "mountain", "mountains", "cold", "warm", "lukewarm", "frozen",
    "ocean", "forest", "birch", "oak", "spruce", "acacia", "dark", "cherry", "mangrove", "bamboo", "pale", "garden", "crimson", "warped", "soul", "basalt", "meadow", "dappled",
    "sparse", "old", "growth", "pine", "grassy", "default", "ice", "icy", "sand", "sandy", "summer", "winter", "autumn", "standard", "regular",
];

/// The game's own biomes: a variant may be named after one not met in this world.
pub(super) const GAME_BIOMES: [&str; 64] = [
    "plains", "sunflower_plains", "snowy_plains", "ice_spikes", "desert", "swamp", "mangrove_swamp", "forest", "flower_forest", "birch_forest", "dark_forest", "pale_garden",
    "old_growth_birch_forest", "old_growth_pine_taiga", "old_growth_spruce_taiga", "taiga", "snowy_taiga", "savanna", "savanna_plateau", "windswept_hills",
    "windswept_gravelly_hills", "windswept_forest", "windswept_savanna", "jungle", "sparse_jungle", "bamboo_jungle", "badlands", "eroded_badlands", "wooded_badlands",
    "meadow", "cherry_grove", "grove", "snowy_slopes", "frozen_peaks", "jagged_peaks", "stony_peaks", "river", "frozen_river", "beach", "snowy_beach", "stony_shore",
    "warm_ocean", "lukewarm_ocean", "deep_lukewarm_ocean", "ocean", "deep_ocean", "cold_ocean", "deep_cold_ocean", "frozen_ocean", "deep_frozen_ocean", "mushroom_fields",
    "dripstone_caves", "lush_caves", "deep_dark", "nether_wastes", "warped_forest", "crimson_forest", "soul_sand_valley", "basalt_deltas", "the_end", "end_highlands",
    "end_midlands", "small_end_islands", "end_barrens",
];

/// A variant's word -> the biome it means, for its name in the game's words.
fn biome_of(word: &str) -> Option<&'static str> {
    Some(match word {
        "snowy" | "snow" | "ice" | "icy" => "snowy_plains",
        "mesa" => "badlands",
        "cold" => "cold_ocean",
        "warm" => "warm_ocean",
        "lukewarm" => "lukewarm_ocean",
        "frozen" => "frozen_ocean",
        "beached" => "beach",
        "birch" => "birch_forest",
        "oak" => "forest",
        "spruce" => "taiga",
        "acacia" => "savanna",
        "dark_oak" => "dark_forest",
        "cherry" => "cherry_grove",
        "mangrove" => "mangrove_swamp",
        "pale" => "pale_garden",
        "crimson" => "crimson_forest",
        "warped" => "warped_forest",
        "soul" => "soul_sand_valley",
        "sand" | "sandy" => "desert",
        "bamboo" => "bamboo_jungle",
        "nether" => "nether_wastes",
        "grassy" => "plains",
        _ => return None,
    })
}

/// The words of an id's path: "abandoned_camp/alpine_highlands" -> abandoned, camp, alpine, highlands; a number
/// at a word's end apart ("remnant2" -> remnant, 2).
fn tokens(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in path.split(['_', '/']).filter(|t| !t.is_empty()) {
        let digits = t.len() - t.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        if digits > 0 && digits < t.len() {
            out.push(t[..t.len() - digits].to_string());
            out.push(t[t.len() - digits..].to_string());
        } else {
            out.push(t.to_string());
        }
    }
    out
}

/// Whether these words tell a variant: a biome known, or all of them variant words or a number.
fn variant_run(run: &[String], biomes: &HashSet<String>) -> bool {
    let joined = run.join("_");
    biomes.contains(&joined) || GAME_BIOMES.contains(&joined.as_str()) || run.iter().all(|t| VARIANT_WORDS.contains(&t.as_str()) || t.chars().all(|c| c.is_ascii_digit()))
}

/// What an id's words may be the variant of: each (the rest, the variant) with one run of variant words taken out
/// (the rest never empty), and the whole id as it is.
fn candidates(words: &[String], biomes: &HashSet<String>) -> Vec<(String, Vec<String>)> {
    let mut out = vec![(words.join("_"), Vec::new())];
    for i in 0..words.len() {
        for j in i + 1..=words.len() {
            if j - i < words.len() && variant_run(&words[i..j], biomes) {
                let rest: Vec<&str> = words[..i].iter().chain(&words[j..]).map(|s| s.as_str()).collect();
                out.push((rest.join("_"), words[i..j].to_vec()));
            }
        }
    }
    out
}

/// The words of an id a name is made of: its last part ("exclusives/village_tudor" -> village, tudor), or the one before
/// it when the last is a biome ("abandoned_camp/alpine_highlands" -> abandoned, camp).
fn name_words(id: &str, biomes: &HashSet<String>) -> Vec<String> {
    let path = id.split_once(':').map_or(id, |p| p.1);
    let mut parts = path.rsplit('/');
    let last = tokens(parts.next().unwrap_or(path));
    match parts.next() {
        Some(head) if variant_run(&last, biomes) => tokens(head),
        _ => last,
    }
}

/// Words made into a name: "abandoned camp" -> "Abandoned camp".
fn pretty(words: &[String]) -> String {
    let s = words.join(" ");
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The longest run of words that all the names have (whole words, in a row, big or small letters alike), as the
/// first one writes it: "Берёзовая таверна", "Таверна джунглей" -> "Таверна". Short words at its ends ("из", "of")
/// go. None: nothing in common.
fn common_run(names: &[&str]) -> Option<String> {
    let all: Vec<Vec<&str>> = names.iter().map(|n| n.split_whitespace().collect()).collect();
    let folded: Vec<Vec<String>> = all.iter().map(|w| w.iter().map(|x| fold(x)).collect()).collect();
    let first = all.first()?;
    let mut best: Option<(usize, usize)> = None;
    for i in 0..first.len() {
        for j in (i + 1..=first.len()).rev() {
            let run = &folded[0][i..j];
            if best.is_some_and(|(a, b)| b - a >= j - i) {
                break;
            }
            if folded[1..].iter().all(|o| o.windows(run.len()).any(|w| w == run)) {
                best = Some((i, j));
                break;
            }
        }
    }
    let (mut i, mut j) = best?;
    while i < j && first[i].chars().count() <= 2 {
        i += 1;
    }
    while j > i && first[j - 1].chars().count() <= 2 {
        j -= 1;
    }
    (i < j).then(|| {
        let s = first[i..j].join(" ");
        let mut c = s.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
    })
}

/// A variant's name from its words: a biome's name in the game's or its mod's words ("plains" -> "Равнины",
/// "cold" -> "Холодный океан"). None: no biome is named so.
fn biome_label(run: &[String], ns: &str, w: &Words) -> Option<String> {
    let joined = run.join("_");
    let mut paths = vec![joined.clone()];
    if run.len() == 2 {
        paths.push(format!("{}_{}", run[1], run[0])); // "ocean_cold" -> cold_ocean
    }
    paths.extend(biome_of(&joined).map(str::to_string));
    paths.iter().find_map(|p| {
        let keys = [format!("biome.minecraft.{p}"), format!("biome.{ns}.{}", p.replace('/', "."))];
        keys.iter().find_map(|k| w.game.get(k).or_else(|| w.files.biomes.get(k)).cloned())
    })
}

/// A variant's name when nothing names it better: a number, mountains, or its words.
fn plain_label(run: &[String]) -> String {
    match run {
        [] => t!("world_find-variant-plain"),
        [n] if n.chars().all(|c| c.is_ascii_digit()) => t!("world_find-variant-n", n = n.parse::<u64>().unwrap_or(0)),
        [m] if m == "mountain" || m == "mountains" => t!("world_find-variant-mountain"),
        [s] if matches!(s.as_str(), "summer" | "winter" | "autumn" | "spring") => t!("world_find-variant-season", season = s.as_str()),
        [d] if d == "default" || d == "standard" || d == "regular" => t!("world_find-variant-plain"),
        _ => pretty(run),
    }
}

/// The structures there are (`list`: the number in `Colors::structures`, the id, how many) as kinds: by where they
/// come from, the game's own by the game's kinds, the others by what is left of their ids without a variant's words
/// (the base most of them share: "tavern_birch", "tavern_jungle" -> tavern); each named, its variants named, the
/// sections in order and each by name.
pub(super) fn group(list: &[(u16, String, usize)], w: &Words) -> Vec<KindOf> {
    struct One<'a> {
        k: u16,
        id: &'a str,
        ns: &'a str,
        n: usize,
        words: Vec<String>,
        options: Vec<(String, Vec<String>)>,
    }
    let source = |id: &str| -> Source {
        if game_kind(id).is_some() {
            return Source::Game;
        }
        if let Some(s) = w.files.from.get(id) {
            return s.clone();
        }
        let ns = id.split_once(':').map_or("minecraft", |p| p.0);
        match w.mods.get(ns) {
            Some(m) if ns != "minecraft" => Source::Mod(m.clone()),
            _ => Source::Unknown,
        }
    };
    // Each structure with where it comes from and what it may be a variant of.
    let mut by: HashMap<Source, Vec<One>> = HashMap::new();
    for (k, id, n) in list {
        let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
        let words = tokens(path);
        let options = candidates(&words, w.biomes);
        by.entry(source(id)).or_default().push(One { k: *k, id, ns, n: *n, words, options });
    }
    let mut out = Vec::new();
    for (src, ones) in by {
        // Into kinds: the game's by its kinds; the rest by the base most of their namespace share.
        let mut kinds: HashMap<String, Vec<(&One, Vec<String>)>> = HashMap::new();
        if src == Source::Game {
            for o in &ones {
                let (start, kind) = game_kind(o.id).unwrap_or(("", ""));
                let path = o.id.split_once(':').map_or(o.id, |p| p.1);
                let rest = tokens(path.strip_prefix(start).unwrap_or(""));
                // "desert_pyramid" is all the kind's start: its variant is its variant word.
                let run = if rest.is_empty() { o.options.iter().skip(1).max_by_key(|c| c.1.len()).map(|c| c.1.clone()).unwrap_or_default() } else { rest };
                kinds.entry(kind.to_string()).or_default().push((o, run));
            }
        } else {
            let mut shared: HashMap<(&str, &str), usize> = HashMap::new();
            for o in &ones {
                for (base, _) in &o.options {
                    *shared.entry((o.ns, base.as_str())).or_default() += 1;
                }
            }
            for o in &ones {
                let best = o.options.iter().max_by_key(|(base, run)| (shared[&(o.ns, base.as_str())], usize::MAX - run.len())).cloned().unwrap_or_default();
                let (base, run) = if shared[&(o.ns, best.0.as_str())] >= 2 { best } else { (o.words.join("_"), Vec::new()) };
                kinds.entry(format!("{}:{base}", o.ns)).or_default().push((o, run));
            }
        }
        for (base, mut members) in kinds {
            members.sort_by_key(|(o, _)| o.id);
            out.push(kind(&src, &base, &members.iter().map(|(o, run)| (o.k, o.id, o.ns, o.n, run.as_slice(), o.words.as_slice())).collect::<Vec<_>>(), w));
        }
    }
    out.sort_by_cached_key(|k| (k.source.order(), fold(&k.name)));
    out
}

/// A member of a kind: its number in `Colors::structures`, its id, its namespace, how many there are, the words
/// that make it a variant, all its words.
type Member<'a> = (u16, &'a str, &'a str, usize, &'a [String], &'a [String]);

/// One kind from its members: its name and its variants' names.
fn kind(src: &Source, base: &str, members: &[Member], w: &Words) -> KindOf {
    let shown = |id: &str| w.files.names.get(id).and_then(|n| n.0.clone());
    let english = |id: &str| w.files.names.get(id).and_then(|n| n.1.clone());
    let ids: Vec<u16> = members.iter().map(|m| m.0).collect();
    let n = members.iter().map(|m| m.3).sum();
    if members.len() == 1 {
        let (k, id, _, n, _, _) = members[0];
        let game = (*src == Source::Game).then(|| t!("world-structure", kind = base));
        let named = game.or_else(|| shown(id)).or_else(|| english(id));
        return KindOf { key: id.to_string(), from_id: named.is_none(), name: named.unwrap_or_else(|| pretty(&name_words(id, w.biomes))), source: src.clone(), ids: vec![k], n, variants: Vec::new() };
    }
    // The kind's name: the game's word; the plain one's name in its mod's words; what its variants' names share.
    let plain = members.iter().find(|m| m.4.is_empty()).map(|m| m.1);
    let shared = |name: &dyn Fn(&str) -> Option<String>| {
        let names: Vec<String> = members.iter().filter_map(|m| name(m.1)).collect();
        (names.len() >= 2).then(|| common_run(&names.iter().map(|s| s.as_str()).collect::<Vec<_>>())).flatten()
    };
    let named = if *src == Source::Game {
        Some(t!("world-structure", kind = base))
    } else {
        plain.and_then(shown).or_else(|| shared(&shown)).or_else(|| plain.and_then(english)).or_else(|| shared(&english))
    };
    let from_id = named.is_none();
    let name = named.unwrap_or_else(|| pretty(&tokens(base.split_once(':').map_or(base, |b| b.1))));
    let mut variants: Vec<Variant> = members
        .iter()
        .map(|&(k, id, ns, n, run, _)| {
            let own = shown(id).filter(|s| fold(s) != fold(&name) && !run.is_empty());
            let (label, alone, from_id) = match own {
                Some(s) => (s.clone(), s, false),
                None => {
                    let found = if run.is_empty() { None } else { biome_label(run, ns, w) };
                    let english = english(id).filter(|s| fold(s) != fold(&name) && !run.is_empty() && found.is_none());
                    match (found, english) {
                        (Some(b), _) => (b.clone(), t!("world_find-kind-variant", kind = &name, variant = b), false),
                        (None, Some(e)) => (e.clone(), e, false),
                        (None, None) => {
                            let l = plain_label(run);
                            let from_id = !run.is_empty() && !run.iter().all(|t| t.chars().all(|c| c.is_ascii_digit()));
                            (l.clone(), t!("world_find-kind-variant", kind = &name, variant = l), from_id)
                        }
                    }
                }
            };
            Variant { key: id.to_string(), name: label, full: alone, from_id, ids: vec![k], n }
        })
        .collect();
    // The plain one first, then by name; two of one name (an oak's and a forest's both "Лес") keep their ids apart.
    variants.sort_by_cached_key(|v| (v.key != plain.unwrap_or(""), fold(&v.name)));
    KindOf { key: format!("{}|{base}", src.key()), name, from_id, source: src.clone(), ids, n, variants }
}

/// What each structure (by its number in `Colors::structures`) is called on the map: its kind's name in its box, as
/// the lists have it; and in words for hovering it and its chunk's card, with its variant and where it comes from
/// ("Таверна джунглей · Dungeons and Taverns"; the game's own without).
pub(super) fn labels(kinds: &[KindOf]) -> HashMap<u16, (String, String, String)> {
    let about = |name: &str, k: &KindOf| if k.source == Source::Game { name.to_string() } else { t!("world_find-about", name = name, source = k.source.title()) };
    // Under the name in a chunk's card: the variant and the source, without the kind's name said again.
    let more = |variant: Option<&str>, k: &KindOf| {
        let source = (k.source != Source::Game).then(|| k.source.title());
        variant.map(str::to_string).into_iter().chain(source).collect::<Vec<_>>().join(" · ")
    };
    let (mut out, plain) = (HashMap::new(), t!("world_find-variant-plain"));
    for k in kinds {
        if k.variants.is_empty() {
            out.extend(k.ids.iter().map(|&i| (i, (k.name.clone(), about(&k.name, k), more(None, k)))));
        }
        for v in &k.variants {
            // The plain one is the kind itself in words ("Заброшенная шахта", not "…: Обычный вид").
            let (name, variant) = if v.name == plain { (&k.name, None) } else { (&v.full, Some(v.name.as_str())) };
            out.extend(v.ids.iter().map(|&i| (i, (k.name.clone(), about(name, k), more(variant, k)))));
        }
    }
    out
}

/// Reads what the mods (`mods`: the game folder's) and the world's datapacks (`packs`) tell of their structures:
/// which they have, their names in the language `code` and in English, their biomes' names. Only the files that
/// have structures are read further than their list of entries.
pub(super) fn read_files(mods: &Path, packs: &Path, code: &str, known: &HashMap<String, String>) -> Files {
    let mut f = Files::default();
    let mut found: Vec<(std::path::PathBuf, bool)> = Vec::new();
    for (dir, pack) in [(mods, false), (packs, true)] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            found.extend(rd.flatten().map(|e| (e.path(), pack)));
        }
    }
    for (path, pack) in found {
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if path.is_dir() {
            if pack {
                let mut ids = Vec::new();
                folder_structures(&path.join("data"), &mut ids);
                take(&mut f, ids, Source::Pack(stem), (HashMap::new(), HashMap::new()));
            }
            continue;
        }
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if ext != "jar" && !(pack && ext == "zip") {
            continue;
        }
        let Some(mut zip) = crate::game::jar::open_jar(&path) else { continue };
        let entries: Vec<String> = zip.file_names().flatten().map(|n| n.into_owned()).collect();
        let ids: Vec<(String, String)> = entries.iter().filter_map(|n| structure_file(n)).collect();
        if ids.is_empty() {
            continue;
        }
        let who = if pack {
            Source::Pack(stem)
        } else {
            // The mod's name as it says it (mods of one maker may share a namespace), else as the game folder's list
            // has it by one of its namespaces, else its file's.
            let mut local = crate::game::model::Local::default();
            crate::game::jar::read_mod(&mut zip, &mut local, 0, 0, "");
            let spaces = entries.iter().filter_map(|n| n.strip_prefix("assets/").or_else(|| n.strip_prefix("data/"))?.split('/').next());
            let listed = spaces.filter(|s| *s != "minecraft").find_map(|s| known.get(s)).cloned();
            Source::Mod(Some(local.name).filter(|n| !n.trim().is_empty()).or(listed).unwrap_or(stem))
        };
        let keep = |m: HashMap<String, String>| -> HashMap<String, String> { m.into_iter().filter(|(k, _)| k.starts_with("structure.") || k.starts_with("biome.")).collect() };
        let shown = keep(crate::game::jar::jar_lang(&mut zip, code));
        let english = if code == "en_us" { HashMap::new() } else { keep(crate::game::jar::jar_lang(&mut zip, "en_us")) };
        take(&mut f, ids, who, (shown, english));
    }
    f
}

/// "data/<ns>/worldgen/structure/<path>.json" -> (ns, path).
fn structure_file(name: &str) -> Option<(String, String)> {
    let rest = name.strip_prefix("data/")?;
    let (ns, rest) = rest.split_once('/')?;
    let path = rest.strip_prefix("worldgen/structure/")?.strip_suffix(".json")?;
    Some((ns.to_string(), path.to_string()))
}

/// The structures of a datapack's folder (`data`): its `<ns>/worldgen/structure/**.json`.
fn folder_structures(data: &Path, out: &mut Vec<(String, String)>) {
    fn walk(dir: &Path, ns: &str, at: &str, out: &mut Vec<(String, String)>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let path = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
            if e.path().is_dir() {
                walk(&e.path(), ns, &path, out);
            } else if let Some(p) = path.strip_suffix(".json") {
                out.push((ns.to_string(), p.to_string()));
            }
        }
    }
    let Ok(rd) = std::fs::read_dir(data) else { return };
    for e in rd.flatten() {
        let ns = e.file_name().to_string_lossy().into_owned();
        walk(&e.path().join("worldgen").join("structure"), &ns, "", out);
    }
}

/// One file's structures into what is known: who has them, their names ("structure.<ns>.<path>", by any namespace of the file: a mod may name them under another), the
/// biomes' names.
fn take(f: &mut Files, ids: Vec<(String, String)>, who: Source, (shown, english): (HashMap<String, String>, HashMap<String, String>)) {
    let by_path = |m: &HashMap<String, String>| -> HashMap<String, String> {
        m.iter().filter_map(|(k, v)| Some((k.strip_prefix("structure.")?.split_once('.')?.1.to_string(), v.clone()))).collect()
    };
    let (sp, ep) = (by_path(&shown), by_path(&english));
    for (ns, path) in ids {
        let id = format!("{ns}:{path}");
        f.from.entry(id.clone()).or_insert_with(|| who.clone());
        let name = (sp.get(&path).cloned(), ep.get(&path).cloned());
        if name.0.is_some() || name.1.is_some() {
            f.names.entry(id).or_insert(name);
        }
    }
    for (k, v) in english.into_iter().filter(|(k, _)| k.starts_with("biome.")) {
        f.biomes.entry(k).or_insert(v);
    }
    for (k, v) in shown.into_iter().filter(|(k, _)| k.starts_with("biome.")) {
        f.biomes.insert(k, v);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    #[test]
    fn names_shared_by_variants() {
        assert_eq!(common_run(&["Берёзовая таверна", "Таверна джунглей", "Таверна из тёмного дуба"]).as_deref(), Some("Таверна"));
        assert_eq!(common_run(&["Берёзовая наблюдательная башня", "Наблюдательная башня из тёмного дуба"]).as_deref(), Some("Наблюдательная башня"));
        assert_eq!(common_run(&["Святилище биома I уровня", "Святилище биома II уровня"]).as_deref(), Some("Святилище биома"), "the longest run, not all the shared words");
        assert_eq!(common_run(&["Таверна из дуба", "Таверна из тёмного дуба"]).as_deref(), Some("Таверна"), "no short word at the end");
        assert_eq!(common_run(&["Crimson Nether Camp", "Soul Nether Camp"]).as_deref(), Some("Nether Camp"));
        assert_eq!(common_run(&["Колодец", "Еловая таверна"]), None);
        assert_eq!(tokens("remnant_big_remnant2"), ["remnant", "big", "remnant", "2"]);
        assert_eq!(tokens("abandoned_camp/alpine_highlands"), ["abandoned", "camp", "alpine", "highlands"]);
        let biomes: HashSet<String> = ["alpine_highlands".to_string()].into();
        assert_eq!(name_words("towns_and_towers:exclusives/village_tudor", &biomes), ["village", "tudor"], "a folder is no part of the name");
        assert_eq!(name_words("terralith:abandoned_camp/alpine_highlands", &biomes), ["abandoned", "camp"], "nor a biome after it");
        assert_eq!(name_words("grim_kingdoms:camp1", &biomes), ["camp", "1"]);
    }

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    /// Names for the tests: the game's biomes, a mod's structures (one with words in the language shown, one only in
    /// English, one with none), a datapack's.
    pub(in crate::world) fn files() -> (Files, HashMap<String, String>, HashMap<String, String>) {
        let mut f = Files::default();
        for (id, ru, en) in [
            ("nova_structures:tavern_birch", Some("Берёзовая таверна"), Some("Birch Tavern")),
            ("nova_structures:tavern_jungle", Some("Таверна джунглей"), Some("Jungle Tavern")),
            ("nova_structures:tavern_dark_oak", Some("Таверна из тёмного дуба"), Some("Dark Oak Tavern")),
            ("nova_structures:tavern_dappled", None, Some("Dappled Tavern")),
            ("nova_structures:remnant_big_remnant", Some("Большие развалины"), None),
            ("nova_structures:remnant_big_remnant2", Some("Крупные развалины"), None),
        ] {
            f.names.insert(id.into(), (ru.map(String::from), en.map(String::from)));
        }
        f.from.insert("pack:obelisk_sand".into(), Source::Pack("Мой датапак".into()));
        f.from.insert("pack:obelisk_ice".into(), Source::Pack("Мой датапак".into()));
        let game: HashMap<String, String> =
            [("plains", "Равнины"), ("desert", "Пустыня"), ("jungle", "Джунгли"), ("snowy_plains", "Заснеженные равнины"), ("cold_ocean", "Холодный океан"), ("birch_forest", "Березняк"), ("taiga", "Тайга"), ("snowy_taiga", "Заснеженная тайга")]
                .into_iter()
                .map(|(k, v)| (format!("biome.minecraft.{k}"), v.to_string()))
                .collect();
        let mods: HashMap<String, String> = [("nova_structures", "Dungeons and Taverns"), ("dnt", "Dungeons and Taverns"), ("grim_kingdoms", "Grim Kingdoms")].into_iter().map(|(a, b)| (a.into(), b.into())).collect();
        (f, game, mods)
    }

    #[test]
    fn kinds_by_source_with_variants() {
        let (f, game, mods) = files();
        let biomes: HashSet<String> = GAME_BIOMES.iter().map(|b| b.to_string()).collect();
        let w = Words { files: &f, mods: &mods, biomes: &biomes, game: &game };
        let ids = [
            "minecraft:village_plains",
            "minecraft:village_snowy",
            "minecraft:desert_pyramid",
            "minecraft:jungle_pyramid",
            "minecraft:ocean_ruin_cold",
            "minecraft:trail_ruins",
            "minecraft:stronghold",
            "minecraft:abandoned_camp_birch_forest",
            "minecraft:abandoned_camp_taiga",
            "minecraft:abandoned_camp_snowy_taiga",
            "nova_structures:tavern_birch",
            "nova_structures:tavern_jungle",
            "nova_structures:tavern_dark_oak",
            "nova_structures:tavern_dappled",
            "nova_structures:remnant_big_remnant",
            "nova_structures:remnant_big_remnant2",
            "nova_structures:dappled_witch_hut",
            "grim_kingdoms:frozen_onion_fort",
            "grim_kingdoms:frozen_onion_fort_taiga",
            "grim_kingdoms:dark_keep",
            "pack:obelisk_sand",
            "pack:obelisk_ice",
            "minecraft:old_tower",
        ];
        let list: Vec<(u16, String, usize)> = ids.iter().enumerate().map(|(k, id)| (k as u16, id.to_string(), k + 1)).collect();
        let kinds = group(&list, &w);
        let got: Vec<(Source, &str, usize, usize)> = kinds.iter().map(|k| (k.source.clone(), k.name.as_str(), k.ids.len(), k.variants.len())).collect();
        let m = |n: &str| Source::Mod(n.into());
        assert_eq!(
            got,
            [
                (Source::Game, "Деревня", 2, 2),
                (Source::Game, "Заброшенный лагерь", 3, 3),
                (Source::Game, "Засыпанные руины", 1, 0),
                (Source::Game, "Крепость", 1, 0),
                (Source::Game, "Подводные руины", 1, 0),
                (Source::Game, "Храм", 2, 2),
                (m("Dungeons and Taverns"), "Dappled witch hut", 1, 0),
                (m("Dungeons and Taverns"), "Большие развалины", 2, 2),
                (m("Dungeons and Taverns"), "Таверна", 4, 4),
                (m("Grim Kingdoms"), "Dark keep", 1, 0),
                (m("Grim Kingdoms"), "Frozen onion fort", 2, 2),
                (Source::Pack("Мой датапак".into()), "Obelisk", 2, 2),
                (Source::Unknown, "Old tower", 1, 0),
            ],
            "sections in order (the game's, the mods', the datapacks', none found), kinds by name (Latin letters first)"
        );
        let names = |name: &str| -> Vec<(String, String)> { kinds.iter().find(|k| k.name == name).unwrap().variants.iter().map(|v| (v.name.clone(), v.full.clone())).collect() };
        let pair = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(names("Деревня"), [pair("Заснеженные равнины", "Деревня: Заснеженные равнины"), pair("Равнины", "Деревня: Равнины")], "the game's variants by the biomes' names");
        assert_eq!(names("Храм"), [pair("Джунгли", "Храм: Джунгли"), pair("Пустыня", "Храм: Пустыня")]);
        assert_eq!(
            names("Таверна"),
            [pair("Dappled Tavern", "Dappled Tavern"), pair("Берёзовая таверна", "Берёзовая таверна"), pair("Таверна джунглей", "Таверна джунглей"), pair("Таверна из тёмного дуба", "Таверна из тёмного дуба")],
            "a mod's own names; English where the mod has no other"
        );
        assert_eq!(names("Большие развалины")[0], pair("Обычный вид", "Большие развалины: Обычный вид"), "the plain one first");
        assert_eq!(names("Заброшенный лагерь"), [pair("Березняк", "Заброшенный лагерь: Березняк"), pair("Заснеженная тайга", "Заброшенный лагерь: Заснеженная тайга"), pair("Тайга", "Заброшенный лагерь: Тайга")]);
        assert!(kinds.iter().find(|k| k.name == "Old tower").unwrap().from_id, "named from its id: a hint says so");
        assert!(!kinds.iter().find(|k| k.name == "Таверна").unwrap().from_id);
        let camp = kinds.iter().find(|k| k.name == "Заброшенный лагерь").unwrap();
        assert_eq!((camp.n, camp.ids.len()), (8 + 9 + 10, 3), "how many: all its variants");
        // Lit by a variant: only its id.
        assert_eq!(kinds.iter().find(|k| k.name == "Деревня").unwrap().variants[1].ids, [0]);
        // On the map: the kind's name in the box; hovered, the variant and the mod (not for the game's own).
        let l = labels(&kinds);
        let on_map = |k: u16| l.get(&k).map(|(a, b, _)| (a.as_str(), b.as_str()));
        let under = |k: u16| l.get(&k).map(|l| l.2.as_str());
        assert_eq!(under(0), Some("Равнины"), "a chunk's card: the variant under the kind's name");
        assert_eq!(under(10), Some("Берёзовая таверна · Dungeons and Taverns"));
        assert_eq!(under(6), Some(""), "the game's own plain kind: nothing more to say");
        assert_eq!(under(14), Some("Dungeons and Taverns"), "the plain variant: only the source");
        assert_eq!(on_map(0), Some(("Деревня", "Деревня: Равнины")));
        assert_eq!(on_map(10), Some(("Таверна", "Берёзовая таверна · Dungeons and Taverns")));
        assert_eq!(on_map(6), Some(("Крепость", "Крепость")));
        assert_eq!(on_map(14), Some(("Большие развалины", "Большие развалины · Dungeons and Taverns")), "the plain variant: the kind itself");
        assert_eq!(on_map(7), Some(("Заброшенный лагерь", "Заброшенный лагерь: Березняк")), "the game's own since 26.3");
        assert_eq!(on_map(22), Some(("Old tower", "Old tower · Мод или датапак не найден")));
        assert_eq!(plain_label(&s(&["2"])), "Вариант 2");
        assert_eq!(biome_label(&s(&["ocean", "cold"]), "minecraft", &w).as_deref(), Some("Холодный океан"));
        assert_eq!(biome_label(&s(&["snowy"]), "minecraft", &w).as_deref(), Some("Заснеженные равнины"));
    }
}
