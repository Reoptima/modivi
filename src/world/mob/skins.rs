//! Which picture and which shape a mob has: by what it keeps of its look, and by the names of the files there are — the game
//! has renamed them over the years ("cow_cold", "cold_cow"), so they are found by their words.

use super::being::Being;
use crate::world::textures::Pictures;
use std::collections::HashMap;

/// The entity pictures of each namespace: the folder, the file's words, its texture's id.
#[derive(Default)]
pub struct Skins {
    of: HashMap<String, Vec<Skin>>,
}

struct Skin {
    dir: String,
    words: Vec<String>, // in the order of letters
    joined: String,
    id: String,
}

fn words(s: &str) -> Vec<String> {
    let mut w: Vec<String> = s.split(['_', '/']).filter(|w| !w.is_empty()).map(str::to_string).collect();
    w.sort();
    w
}

impl Skins {
    fn index(&mut self, p: &mut Pictures, ns: &str) -> &[Skin] {
        if !self.of.contains_key(ns) {
            let root = format!("assets/{ns}/textures/");
            let list = p.files(ns, &format!("{root}entity/")).into_iter().filter_map(|f| {
                let id = f.strip_prefix(&root)?.strip_suffix(".png")?;
                let (dir, stem) = id.strip_prefix("entity/")?.rsplit_once('/').unwrap_or(("", id.strip_prefix("entity/")?));
                Some(Skin { dir: dir.rsplit('/').next().unwrap_or("").to_string(), words: words(stem), joined: stem.replace('_', ""), id: format!("{ns}:{id}") })
            }).collect();
            self.of.insert(ns.to_string(), list);
        }
        &self.of[ns]
    }

    /// The picture with just these words in its name; or, in folder `dir`, with just the rest of them.
    fn named(&mut self, p: &mut Pictures, ns: &str, name: &str, dir: Option<&str>) -> Option<String> {
        let (w, joined) = (words(name), name.replace('_', ""));
        let all = self.index(p, ns);
        let fits = |s: &&Skin| s.words == w || s.joined == joined;
        match dir {
            Some(d) => all.iter().find(|s| s.dir == d && fits(s)),
            None => all.iter().filter(fits).min_by_key(|s| s.id.len()),
        }
        .map(|s| s.id.clone())
    }

    /// A picture for a name, in the mob's own folder (its variants alone: "tabby") or anywhere.
    pub fn find(&mut self, p: &mut Pictures, ns: &str, names: &[String], dir: &str) -> Option<String> {
        names.iter().find_map(|n| self.named(p, ns, n, Some(dir)).or_else(|| self.named(p, ns, n, None)))
    }

    /// Any of a mob's folder, or that starts with its name: a mod's mob whose variant is not known.
    fn any(&mut self, p: &mut Pictures, ns: &str, path: &str) -> Option<String> {
        let w = words(path);
        let all = self.index(p, ns);
        let of = |s: &&Skin| s.dir == path || w.iter().all(|x| s.words.contains(x));
        all.iter().filter(of).min_by_key(|s| (s.dir != path, s.words.len(), s.id.len())).map(|s| s.id.clone())
    }

    /// The main picture of a mob.
    pub fn of(&mut self, p: &mut Pictures, b: &Being) -> Option<String> {
        let (ns, path) = b.id.split_once(':')?;
        let names = names(b, path);
        let dir = names.last().cloned().unwrap_or_default();
        let dir = match path {
            "trader_llama" => "llama".to_string(),
            p if p.ends_with("boat") || p.ends_with("raft") => if p.contains("chest") { "chest_boat" } else { "boat" }.to_string(),
            _ => dir,
        };
        self.find(p, ns, &names, &dir).or_else(|| if ns == "minecraft" { None } else { self.any(p, ns, path) })
    }
}

pub const DYES: [&str; 16] = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"];

/// The players' skins the game has of its own, in its order (`DefaultPlayerSkin`): with slim arms first, then the same with
/// wide ones.
const OWN: [&str; 9] = ["alex", "ari", "efe", "kai", "makena", "noor", "steve", "sunny", "zuri"];

/// The skin the game gives a player whose own it does not know, by their UUID, and whether its arms are slim. The first is of
/// 1.19.3 and later, the second of those before.
pub fn of_player(uuid: &str) -> [(String, bool); 2] {
    // Java's `UUID.hashCode`.
    let hash = crate::world::trade::uuid(uuid).map_or(0, |u| u.into_iter().fold(0, |a, v| a ^ v));
    let (n, odd) = (hash.rem_euclid(18) as usize, hash & 1 == 1);
    let slim = n < 9;
    [
        (format!("minecraft:entity/player/{}/{}", if slim { "slim" } else { "wide" }, OWN[n % 9]), slim),
        (format!("minecraft:entity/{}", if odd { "alex" } else { "steve" }), odd),
    ]
}

/// The names a mob's main picture may have, the best first, its plain name last.
fn names(b: &Being, path: &str) -> Vec<String> {
    let look = b.looks.first().map(String::as_str);
    let of = |all: &[&str]| b.number.and_then(|n| all.get(n.clamp(0, 255) as usize)).copied().map(str::to_string);
    let (base, variant): (&str, Vec<String>) = match path {
        "cow" | "pig" | "chicken" | "frog" => (path, vec![look.unwrap_or("temperate").to_string()]),
        "mooshroom" => (path, vec![look.unwrap_or("red").to_string()]),
        "cat" => (path, vec![look.unwrap_or("tabby").to_string()]),
        "axolotl" => (path, of(&["lucy", "wild", "gold", "cyan", "blue"]).into_iter().chain(look.map(str::to_string)).chain(["lucy".to_string()]).collect()),
        "rabbit" => (path, of(&["brown", "white", "black", "white_splotched", "gold", "salt"]).into_iter().chain(["brown".to_string()]).collect()),
        "horse" => (path, vec![["white", "creamy", "chestnut", "brown", "black", "gray", "darkbrown"][(b.number.unwrap_or(3) & 255).clamp(0, 6) as usize].to_string()]),
        "llama" | "trader_llama" => ("llama", of(&["creamy", "white", "brown", "gray"]).into_iter().chain(["creamy".to_string()]).collect()),
        "parrot" => (path, of(&["red_blue", "blue", "green", "yellow_blue", "grey"]).into_iter().chain(["red_blue".to_string()]).collect()),
        "fox" if look == Some("snow") => (path, vec!["snow".into()]),
        "wolf" => {
            let v = look.filter(|v| *v != "pale").map(|v| format!("{v}_")).unwrap_or_default();
            let mood = if b.is.tame { "tame" } else if b.is.angry { "angry" } else { "" };
            (path, vec![format!("{v}{mood}").trim_end_matches('_').to_string()])
        }
        "panda" => (path, look.filter(|g| *g != "normal").map(str::to_string).into_iter().collect()),
        "shulker" => (path, b.color.filter(|c| *c < 16).map(|c| DYES[c as usize].to_string()).into_iter().collect()),
        "bee" if b.is.angry => (path, vec!["angry".into()]),
        "copper_golem" => (path, look.filter(|l| *l != "unaffected").map(str::to_string).into_iter().collect()),
        "cushion" => (path, b.color.map(|c| DYES[c as usize].to_string()).into_iter().chain(b.looks.iter().cloned()).collect()),
        "tropical_fish" => (if b.number.unwrap_or(0) & 255 == 0 { "tropical_a" } else { "tropical_b" }, Vec::new()),
        "ender_dragon" => ("dragon", Vec::new()),
        "elder_guardian" => ("guardian_elder", Vec::new()),
        "giant" => ("zombie", Vec::new()),
        "cave_spider" | "spider" | "armor_stand" => (path, Vec::new()),
        p if p.ends_with("minecart") => ("minecart", Vec::new()),
        "boat" | "chest_boat" => (look.unwrap_or("oak"), Vec::new()),
        p if p.ends_with("boat") || p.ends_with("raft") => {
            let wood = p.trim_end_matches("_boat").trim_end_matches("_raft").trim_end_matches("_chest");
            (wood, Vec::new())
        }
        _ => (path, b.looks.clone()),
    };
    let mut out = Vec::new();
    for v in variant.iter().filter(|v| !v.is_empty()) {
        if b.baby {
            out.push(format!("{base}_{v}_baby"));
        }
        out.push(format!("{base}_{v}"));
        out.push(v.clone()); // in its folder
    }
    if b.baby {
        out.push(format!("{base}_baby"));
    }
    out.push(base.to_string());
    out
}

/// The names its shape may have in the game's list, the best first.
pub fn shapes(b: &Being, path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let look = b.looks.first().map(String::as_str).unwrap_or_default();
    let mut add = |n: &str| {
        if b.baby {
            out.push(format!("{n}_baby#main"));
        }
        out.push(format!("{n}#main"));
    };
    match path {
        "armor_stand" if b.is.small => add("armor_stand_small"),
        "pufferfish" => add(["pufferfish_small", "pufferfish_medium", "pufferfish_big"][b.size.clamp(0, 2) as usize]),
        "tropical_fish" => add(if b.number.unwrap_or(0) & 255 == 0 { "tropical_fish_small" } else { "tropical_fish_large" }),
        "salmon" => {
            add(&format!("salmon_{look}"));
            add("salmon");
        }
        "boat" | "chest_boat" => add(&format!("{path}/{}", if look.is_empty() { "oak" } else { look })),
        p if p.ends_with("boat") || p.ends_with("raft") => {
            let wood = p.trim_end_matches("_boat").trim_end_matches("_raft").trim_end_matches("_chest");
            add(&format!("{}/{wood}", if p.contains("chest") { "chest_boat" } else { "boat" }));
        }
        p if p.ends_with("minecart") => add("minecart"),
        "spectral_arrow" => add("arrow"),
        _ => {
            if !look.is_empty() {
                add(&format!("{look}_{path}"));
            }
            add(path);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn being(id: &str) -> Being {
        Being { id: format!("minecraft:{id}"), ..Default::default() }
    }

    #[test]
    fn what_a_mob_is_called() {
        let mut cow = being("cow");
        cow.looks = vec!["cold".into()];
        cow.baby = true;
        assert_eq!(names(&cow, "cow"), ["cow_cold_baby", "cow_cold", "cold", "cow_baby", "cow"]);
        assert_eq!(shapes(&cow, "cow"), ["cold_cow_baby#main", "cold_cow#main", "cow_baby#main", "cow#main"]);
        let mut wolf = being("wolf");
        wolf.looks = vec!["ashen".into()];
        wolf.is.tame = true;
        assert_eq!(names(&wolf, "wolf")[0], "wolf_ashen_tame");
        assert_eq!(shapes(&being("oak_chest_boat"), "oak_chest_boat"), ["chest_boat/oak#main"]);
        assert_eq!(words("cow_cold"), words("cold_cow"));
    }

    /// As the game's own code answers (`DefaultPlayerSkin.get` of 26.3, run for these UUIDs).
    #[test]
    fn a_player_without_a_skin() {
        for (uuid, skin) in [
            ("00000000-0000-0000-0000-000000000000", "slim/alex"),
            ("00000000-0000-0000-0000-000000000006", "slim/steve"),
            ("00000000-0000-0000-0000-000000000008", "slim/zuri"),
            ("00000000-0000-0000-0000-000000000009", "wide/alex"),
            ("00000000-0000-0000-0000-00000000000f", "wide/steve"),
            ("00000000-0000-0000-0000-000000000012", "slim/alex"),
            ("80000000-0000-0000-0000-000000000000", "wide/sunny"),
            ("7fffffff-0000-0000-0000-000000000000", "slim/ari"),
            ("ffffffff-ffff-ffff-0000-000000000000", "slim/alex"),
            ("f84c6a79-0a4e-45e0-879b-cd49ebd4c4e2", "slim/makena"),
            ("a01e3843-e521-3998-958a-f459800e4d11", "wide/makena"),
            ("380df991-f603-344c-a090-369bad2a924a", "slim/efe"),
        ] {
            assert_eq!(of_player(uuid)[0], (format!("minecraft:entity/player/{skin}"), skin.starts_with("slim")), "{uuid}");
        }
        assert_eq!(of_player("no uuid").map(|s| s.0), ["minecraft:entity/player/slim/alex", "minecraft:entity/steve"]);
    }
}
