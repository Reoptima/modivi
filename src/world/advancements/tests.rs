//! Made-up games, mods, worlds and players, in a temporary folder.

use super::defs::{self, Frame, Set, Where};
use super::parts::{About, Deed};
use super::record;
use crate::testkit::{temp, zip};
use crate::world::loot::packs::Mod;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The nearest chunk of a biome, over the regions' edges, only of the land there is and only out of the fog.
#[test]
fn nearest_biome() {
    use super::land::{Home, dims, nearest};
    use crate::world::cut::{Area, HERE};
    let mut areas: HashMap<(i32, i32), Box<Area>> = HashMap::new();
    // Chunks by their places in the world, each with its biome.
    for (at, biome, here) in [((1, 0), 5, true), ((-3, -2), 5, true), ((40, 0), 5, true), ((10, 10), 7, true), ((0, 0), 9, false)] {
        let (x, z): (i32, i32) = at;
        let a = areas.entry((x >> 5, z >> 5)).or_default();
        let i = ((z & 31) * 32 + (x & 31)) as usize;
        (a.biome[i], a.state[i]) = (biome, if here { HERE } else { 0 });
    }
    let all = |from, shows: &dyn Fn((i32, i32)) -> bool| {
        let mut l: Vec<_> = nearest(areas.iter(), from, shows).into_iter().collect();
        l.sort();
        l
    };
    assert_eq!(all((0.0, 0.0), &|_| true), [(5, (1, 0)), (7, (10, 10))], "a chunk not saved yet is not told of");
    assert_eq!(all((-40.0, -40.0), &|_| true), [(5, (-3, -2)), (7, (10, 10))]);
    assert_eq!(all((0.0, 0.0), &|at| at.0 > 5), [(5, (40, 0)), (7, (10, 10))], "what the fog hides is not told");
    // Which dimensions are looked through: the one the tags say; else all but the game's other two.
    let there = ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end", "deeper:dark"];
    assert_eq!(dims(Home { dim: Some("minecraft:the_nether"), under: false }, there.into_iter()), ["minecraft:the_nether"]);
    assert_eq!(dims(Home::default(), there.into_iter()), ["minecraft:overworld", "deeper:dark"]);
}

/// What was read of a dimension before fair play was switched is not taken for the answer to what is asked after it,
/// whether it came to its end before that or was stopped.
#[test]
fn land_asked_anew() {
    use super::{Ask, land, land_anew};
    use crate::world::{Win, marks::NETHER};
    use eframe::egui;
    let root = temp("adv-land");
    let world = root.join("saves/W");
    std::fs::create_dir_all(&world).unwrap();
    let ctx = egui::Context::default();
    let mut app = crate::App::before_check(&ctx, root.clone());
    app.open_world(&world);
    let w = app.world.win.as_mut().unwrap();
    let ask = |w: &mut Win| {
        let l = &mut w.advancements.land;
        l.there.insert(NETHER.into(), (String::new(), None));
        let ask = land::Ask { dim: NETHER.into(), dir: root.clone(), regions: Vec::new(), cut: (None, None), kept: None, from: (0.0, 0.0), sight: None, threads: 1, stop: l.stop.0.clone() };
        Ask::Land(ask, w.colors.clone())
    };
    let there = |w: &Win| w.advancements.land.there[NETHER].1.is_some();
    let (ended, stopped) = (ask(w).make(), ask(w));
    land_anew(w);
    let next = ask(w);
    w.advancements.arrived(&ctx, ended);
    assert!(!there(w), "read by the rule before");
    w.advancements.arrived(&ctx, stopped.make());
    assert!(!there(w), "read in part");
    w.advancements.arrived(&ctx, next.make());
    assert!(there(w));
    let _ = std::fs::remove_dir_all(&root);
}

/// What a world is opened with.
struct Bench {
    dir: PathBuf,
    mods: Vec<Mod>,
    loaded: HashSet<String>,
    titles: HashMap<String, String>,
    jars: HashMap<String, Vec<PathBuf>>,
    words: Vec<HashMap<String, String>>,
}

impl Bench {
    fn new(name: &str) -> Bench {
        crate::i18n::set("ru");
        let words = [("item.minecraft.apple", "Яблоко"), ("item.minecraft.bread", "Хлеб"), ("biome.minecraft.plains", "Равнины"), ("entity.minecraft.zombie", "Зомби"), ("a.title", "Первое")];
        let english = [("item.minecraft.apple", "Apple"), ("a.title", "The First"), ("only.english", "Only %s of %2$s, 5%%")];
        let map = |w: &[(&str, &str)]| w.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        Bench { dir: temp(name), mods: Vec::new(), loaded: HashSet::new(), titles: HashMap::new(), jars: HashMap::new(), words: vec![map(&words), map(&english)] }
    }

    fn game(&self, files: &[(&str, &str)]) {
        zip(&self.dir.join("game.jar"), files);
    }

    fn add(&mut self, id: &str, title: &str, files: &[(&str, &str)]) {
        let path = self.dir.join(format!("{id}.jar"));
        zip(&path, files);
        self.mods.push(Mod { id: id.into(), path: path.clone() });
        self.loaded.insert(id.into());
        self.titles.insert(id.into(), title.into());
        self.jars.insert(id.into(), vec![path]);
    }

    /// A file of the world's own data pack.
    fn pack(&self, file: &str, text: &str) {
        self.write(&format!("world/datapacks/mine/{file}"), text);
        self.write("world/datapacks/mine/pack.mcmeta", r#"{"pack":{"pack_format":1,"description":""}}"#);
        crate::world::loot::packs::tests::level_dat(&self.dir.join("world"), &["vanilla", "m", "file/mine"], &[]);
    }

    fn write(&self, file: &str, text: &str) -> PathBuf {
        let path = self.dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, text).unwrap();
        path
    }

    fn read(&self) -> Set {
        std::fs::create_dir_all(self.dir.join("world")).unwrap();
        defs::read(&Where {
            game: &self.dir.join("game.jar"),
            format: None,
            mods: &self.mods,
            loaded: &self.loaded,
            titles: &self.titles,
            jars: &self.jars,
            world: &self.dir.join("world"),
            lang: "ru_ru",
            words: &self.words,
        })
        .unwrap()
    }

    fn player(&self, set: &Set, text: &str) -> record::Record {
        record::read(&self.write("world/players/advancements/p.json", text), set).unwrap()
    }
}

/// An advancement's file: its title, its parent, whatever else, its criteria.
fn adv(title: &str, parent: &str, more: &str, criteria: &str) -> String {
    let parent = if parent.is_empty() { String::new() } else { format!(r#""parent":"{parent}","#) };
    format!(r#"{{{parent}{more}"display":{{"title":"{title}","description":"","icon":{{"id":"minecraft:apple"}}}},"criteria":{{{criteria}}}}}"#)
}

const ONE: &str = r#""a":{"trigger":"minecraft:tick"}"#;

fn ids(s: &Set) -> Vec<&str> {
    let mut all: Vec<(&usize, &String)> = s.by_id.iter().map(|(id, n)| (n, id)).collect();
    all.sort();
    all.into_iter().map(|a| a.1.as_str()).collect()
}

/// `requirements`: all of the groups, any one of each; without them, all. The day is that of the last that was wanted, not of
/// one done after it.
#[test]
fn what_is_wanted() {
    let b = Bench::new("adv-needs");
    let three = r#""a":{"trigger":"minecraft:tick"},"b":{"trigger":"minecraft:tick"},"c":{"trigger":"minecraft:tick"}"#;
    b.game(&[
        ("data/minecraft/advancement/all.json", &adv("All", "", "", three)),
        ("data/minecraft/advancement/any.json", &adv("Any", "", r#""requirements":[["a","b","c"]],"#, three)),
        ("data/minecraft/advancement/two.json", &adv("Two", "", r#""requirements":[["a","b"],["c"]],"#, three)),
    ]);
    let set = b.read();
    assert_eq!(ids(&set), ["minecraft:all", "minecraft:any", "minecraft:two"]);
    let r = b.player(
        &set,
        r#"{"minecraft:all":{"criteria":{"a":"2026-11-01 10:00:00 +0400","c":"2026-11-02 10:00:00 +0400"},"done":false},
            "minecraft:any":{"criteria":{"b":"2026-11-03 10:00:00 +0000","a":"2026-11-04 10:00:00 +0000"},"done":true},
            "minecraft:two":{"criteria":{"c":"2026-11-05 23:30:00 -0330","a":"2026-11-01 10:00:00 +0400"},"done":true},"DataVersion":4000}"#,
    );
    let at = |s: &str| record::moment(s);
    assert_eq!((r.got[0].n, r.got[0].at), (2, None));
    assert_eq!((r.got[1].n, r.got[1].at), (1, at("2026-11-03 10:00:00 +0000")));
    assert_eq!((r.got[2].n, r.got[2].at), (2, at("2026-11-06 03:00:00 +0000")));
    assert_eq!((r.unknown, r.count().done), (0, 2));
    // The day as the computer's clock has it, wherever the file was written: late in the evening there is the next day here.
    let mut r = r;
    r.by_the_clock(|_| 4 * 3600);
    let days = record::days(&r, 0..3);
    assert_eq!(days.iter().map(|d| (crate::time::civil(d.day * 86_400)[1..3].to_vec(), d.defs.clone())).collect::<Vec<_>>(), [(vec![11, 6], vec![2]), (vec![11, 3], vec![1])]);
    assert_eq!(record::nearly(&set, &r), [0]);
}

/// Only what has words is shown; the hidden are known as such and not told of among those nearly done.
#[test]
fn hidden_and_plain() {
    let b = Bench::new("adv-hidden");
    let two = r#""a":{"trigger":"minecraft:tick"},"b":{"trigger":"minecraft:tick"}"#;
    b.game(&[
        ("data/minecraft/advancement/root.json", &adv("Root", "", "", two)),
        ("data/minecraft/advancement/secret.json", &adv("Secret", "minecraft:root", "", two).replace(r#""description""#, r#""hidden":true,"frame":"challenge","description""#)),
        ("data/minecraft/advancement/recipes/bread.json", r#"{"criteria":{"a":{"trigger":"minecraft:tick"}}}"#),
        ("data/minecraft/advancement/lost.json", &adv("Lost", "minecraft:nowhere", "", two)),
        ("data/minecraft/advancement/lost_too.json", &adv("Lost too", "minecraft:lost", "", two)),
        ("data/minecraft/advancement/loop_a.json", &adv("Loop", "minecraft:loop_b", "", two)),
        ("data/minecraft/advancement/loop_b.json", &adv("Loop", "minecraft:loop_a", "", two)),
        ("data/minecraft/advancement/broken.json", "{ not a file"),
    ]);
    let set = b.read();
    assert_eq!(ids(&set), ["minecraft:root", "minecraft:secret"]);
    assert_eq!((set.defs[1].hidden, set.defs[1].frame, set.defs[0].frame), (true, Frame::Challenge, Frame::Task));
    let r = b.player(
        &set,
        r#"{"minecraft:secret":{"criteria":{"a":"2026-11-01 10:00:00 +0400"},"done":false},"minecraft:root":{"criteria":{"a":"2026-11-01 10:00:00 +0400"},"done":false},
            "minecraft:recipes/bread":{"criteria":{"a":"2026-11-01 10:00:00 +0400"},"done":true},
            "gone:thing":{"criteria":{"a":"2026-11-01 10:00:00 +0400"},"done":true},"gone:begun":{"criteria":{},"done":false},"gone:recipes/food/x":{"criteria":{},"done":true}}"#,
    );
    assert_eq!(record::nearly(&set, &r), [0]);
    assert_eq!(r.unknown, 1); // the mod is not there: one thing done of which nothing is known
}

/// The world's data pack stands over a mod, a mod over the game; whose it is, the lowest one's.
#[test]
fn a_pack_over_another() {
    let mut b = Bench::new("adv-over");
    b.game(&[("data/minecraft/advancement/a.json", &adv("Game", "", "", ONE)), ("data/minecraft/advancement/b.json", &adv("Game", "", "", ONE))]);
    b.add("m", "The Mod", &[("data/minecraft/advancement/a.json", &adv("Mod", "", "", ONE)), ("data/m/advancement/own.json", &adv("Own", "", "", ONE))]);
    b.pack("data/minecraft/advancement/a.json", &adv("Pack", "", "", ONE));
    b.pack("data/mine/advancement/new.json", &adv("New", "minecraft:a", "", ONE));
    b.pack("data/m/advancement/own.json", "[]");
    let set = b.read();
    assert_eq!(ids(&set).into_iter().zip(&set.defs).map(|(id, d)| (id, d.title.as_str(), set.sources[d.source].name.as_str())).collect::<Vec<_>>(), [("minecraft:a", "Pack", "Minecraft"), ("mine:new", "New", "mine"), ("minecraft:b", "Game", "Minecraft")]);
    assert_eq!(set.sources.iter().map(|s| (s.name.as_str(), s.defs.len())).collect::<Vec<_>>(), [("Minecraft", 2), ("mine", 1)]);
}

/// What the mod loader would not load is not there; a condition not known here counts as met, and is told of.
#[test]
fn conditions() {
    let mut b = Bench::new("adv-conditions");
    b.game(&[("data/minecraft/advancement/a.json", &adv("Game", "", "", ONE)), ("assets/minecraft/items/stick.json", "{}")]);
    let with = |key: &str, c: &str| adv("With", "", &format!(r#""{key}":[{c}],"#), ONE);
    let yes = [
        ("fabric:load_conditions", r#"{"condition":"fabric:all_mods_loaded","values":["m"]}"#),
        ("fabric:load_conditions", r#"{"condition":"fabric:any_mods_loaded","values":["none","m"]}"#),
        ("fabric:load_conditions", r#"{"condition":"fabric:not","value":{"condition":"fabric:all_mods_loaded","values":["m","none"]}}"#),
        ("fabric:load_conditions", r#"{"condition":"fabric:or","values":[{"condition":"x:unknown"},{"condition":"fabric:true"}]}"#),
        ("fabric:load_conditions", r#"{"condition":"fabric:registry_contains","values":["minecraft:stick"]}"#),
        ("neoforge:conditions", r#"{"type":"neoforge:mod_loaded","modid":"m"}"#),
        ("neoforge:conditions", r#"{"type":"neoforge:item_exists","item":"minecraft:stick"}"#),
    ];
    let no = [
        ("fabric:load_conditions", r#"{"condition":"fabric:all_mods_loaded","values":["m","none"]}"#),
        ("fabric:load_conditions", r#"{"condition":"fabric:and","values":[{"condition":"x:unknown"},{"condition":"fabric:not","value":{"condition":"fabric:true"}}]}"#),
        ("neoforge:conditions", r#"{"type":"neoforge:not","value":{"type":"neoforge:mod_loaded","modid":"m"}}"#),
        ("neoforge:conditions", r#"{"type":"neoforge:item_exists","item":"none:thing"}"#),
        ("neoforge:conditions", r#"{"type":"neoforge:never"}"#),
    ];
    let mut files: Vec<(String, String)> = Vec::new();
    for (n, (k, c)) in yes.iter().enumerate() {
        files.push((format!("data/m/advancement/yes{n}.json"), with(k, c)));
    }
    for (n, (k, c)) in no.iter().enumerate() {
        files.push((format!("data/m/advancement/no{n}.json"), with(k, c)));
    }
    files.push(("data/m/advancement/open.json".into(), with("fabric:load_conditions", r#"{"condition":"m:in_its_settings"}"#)));
    files.push(("data/m/advancement/under.json".into(), adv("Under", "m:no0", "", ONE)));
    // Forge's way before: several in one file, the first that fits.
    let several = format!(r#"{{"advancements":[{{"conditions":[{{"type":"forge:mod_loaded","modid":"none"}}],"advancement":{}}},{{"conditions":[],"advancement":{}}}]}}"#, adv("One", "", "", ONE), adv("Two", "", "", ONE));
    files.push(("data/m/advancement/zz.json".into(), several));
    b.add("m", "The Mod", &files.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>());
    let set = b.read();
    let mut want: Vec<String> = (0..yes.len()).map(|n| format!("m:yes{n}")).collect();
    want.insert(0, "m:open".into());
    want.push("m:zz".into());
    want.push("minecraft:a".into());
    assert_eq!(ids(&set), want);
    assert_eq!(set.defs[set.by_id["m:zz"]].title, "Two");
    assert_eq!(set.unsure, [("m:in_its_settings".to_string(), "m:open".to_string())]);
}

/// The folder `advancements` of the games before 1.21, a frame's picture written whole; before 1.12 there is none at all.
#[test]
fn older_games() {
    let b = Bench::new("adv-old");
    b.game(&[
        (
            "data/minecraft/advancements/story/root.json",
            r#"{"display":{"title":{"translate":"a.title"},"description":{"translate":"only.english","with":["x",{"text":"y"}]},"icon":{"item":"minecraft:grass_block"},
                "background":"minecraft:textures/gui/advancements/backgrounds/stone.png"},"criteria":{"a":{"trigger":"minecraft:tick"}}}"#,
        ),
    ]);
    let set = b.read();
    let d = &set.defs[0];
    assert_eq!((d.title.as_str(), d.about.as_str(), d.icon.id.as_str()), ("Первое", "Only x of y, 5%", "minecraft:grass_block"));
    assert_eq!(set.sections[0].back, "minecraft:gui/advancements/backgrounds/stone");
    // The game of 1.12 keeps them among its pictures.
    let b = Bench::new("adv-1-12");
    b.game(&[("assets/minecraft/advancements/story/root.json", &adv("Root", "", "", ONE))]);
    assert_eq!(ids(&b.read()), ["minecraft:story/root"]);
    let b = Bench::new("adv-none");
    b.game(&[("assets/minecraft/lang/en_US.lang", "")]);
    assert!(b.read().none);
}

/// Parts are called by what their conditions name, whatever their own names; one that names nothing, by its name.
#[test]
fn parts_by_their_conditions() {
    let mut b = Bench::new("adv-parts");
    b.game(&[
        (
            "data/minecraft/advancement/food.json",
            &adv("Food", "", "", r#""first":{"trigger":"minecraft:consume_item","conditions":{"item":{"items":"minecraft:apple"}}},"second":{"trigger":"minecraft:consume_item","conditions":{"item":{"items":["minecraft:bread"]}}}"#),
        ),
        (
            "data/minecraft/advancement/lands.json",
            &adv(
                "Lands",
                "",
                "",
                r#""minecraft:plains":{"trigger":"minecraft:location","conditions":{"player":{"type":"minecraft:entity_properties","entity":"this","predicate":{"minecraft:location":{"biomes":"minecraft:plains"}}}}},
                   "x":{"trigger":"minecraft:location","conditions":{"player":[{"condition":"minecraft:entity_properties","entity":"this","predicate":{"location":{"biome":"m:red_hills"}}}]}}"#,
            ),
        ),
        (
            "data/minecraft/advancement/mobs.json",
            &adv(
                "Mobs",
                "",
                "",
                r#""z":{"trigger":"minecraft:player_killed_entity","conditions":{"entity":[{"condition":"minecraft:entity_properties","entity":"this","predicate":{"type":"minecraft:zombie"}}]}},
                   "y":{"trigger":"minecraft:player_killed_entity","conditions":{"entity":{"type":"minecraft:entity_properties","entity":"this","predicate":{"minecraft:entity_type":"m:ghost"}},
                        "player":{"type":"minecraft:inverted","term":{"type":"minecraft:entity_properties","predicate":{"minecraft:entity_type":"minecraft:pig"}}}}}"#,
            ),
        ),
        (
            "data/minecraft/advancement/cats.json",
            &adv(
                "Cats",
                "",
                "",
                r#""1":{"trigger":"minecraft:tame_animal","conditions":{"entity":{"predicate":{"minecraft:components":{"minecraft:cat/variant":"minecraft:red"}}}}},
                   "2":{"trigger":"minecraft:tame_animal","conditions":{"entity":{"predicate":{"type":"minecraft:cat","type_specific":{"type":"cat","variant":"minecraft:tabby"}}}}}"#,
            ),
        ),
        (
            "data/minecraft/advancement/two.json",
            &adv("Two", "", "", r#""got_big_apple":{"trigger":"m:x","conditions":{"item":{"items":"minecraft:apple"}}},"got_small":{"trigger":"m:x","conditions":{"item":{"items":"minecraft:apple"}}},"got_bread":{"trigger":"m:x","conditions":{"item":{"items":"minecraft:bread"}}}"#),
        ),
        ("data/minecraft/advancement/own.json", &adv("Own", "", "", r#""found_the_key":{"trigger":"m:own"},"m:rooms/last_room":{"trigger":"m:own"}"#)),
    ]);
    b.add("m", "The Mod", &[("assets/m/lang/en_us.json", r#"{"biome.m.red_hills":"Red Hills"}"#), ("assets/m/lang/ru_ru.json", r#"{"entity.m.ghost":"Призрак"}"#)]);
    let set = b.read();
    let of = |id: &str| set.defs[set.by_id[&format!("minecraft:{id}")]].parts.iter().map(|p| (p.name.as_str(), p.about.clone(), p.deed)).collect::<Vec<_>>();
    let thing = |t: &str| About::Thing(format!("minecraft:{t}"));
    assert_eq!(of("food"), [("Яблоко", thing("apple"), Deed::Eat), ("Хлеб", thing("bread"), Deed::Eat)]);
    assert_eq!(of("lands"), [("Равнины", About::Biome("minecraft:plains".into()), Deed::Visit), ("Red Hills", About::Biome("m:red_hills".into()), Deed::Visit)]);
    assert_eq!(of("mobs"), [("Призрак", About::Mob("m:ghost".into()), Deed::Beat), ("Зомби", About::Mob("minecraft:zombie".into()), Deed::Beat)]);
    let cat = |l: &str| About::Look { mob: "minecraft:cat".into(), look: format!("minecraft:{l}") };
    assert_eq!(of("cats"), [("Рыжая", cat("red"), Deed::Tame), ("Полосатая", cat("tabby"), Deed::Tame)]);
    assert_eq!(of("two").iter().map(|p| p.0).collect::<Vec<_>>(), ["Яблоко (big apple)", "Хлеб", "Яблоко (small)"]);
    assert_eq!(of("own"), [("Found the key", About::Word, Deed::Other), ("Last room", About::Word, Deed::Other)]);
}

/// Two players' files, the old folder and the new; broken, empty and foreign ones do no harm.
#[test]
fn players_files() {
    let b = Bench::new("adv-files");
    b.game(&[("data/minecraft/advancement/a.json", &adv("A", "", "", ONE))]);
    let set = b.read();
    let (one, two) = ("00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002");
    let good = r#"{"minecraft:a":{"criteria":{"a":"2026-11-01 10:00:00 +0400"},"done":true}}"#;
    b.write(&format!("world/players/advancements/{one}.json"), good);
    b.write(&format!("world/advancements/{one}.json"), "{}");
    b.write(&format!("world/advancements/{two}.json"), "{}");
    b.write("world/advancements/notes.json", good);
    let world = b.dir.join("world");
    let files = record::files(&world);
    assert_eq!(files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), [one, two]);
    let done = |p: &Path| record::read(p, &set).map(|r| r.count().done);
    assert_eq!([done(&files[0].1), done(&files[1].1)], [Some(1), Some(0)]);
    for bad in ["", "{", "[]", "null", "\0\0\0\0", r#"{"minecraft:a":{"criteria":{"a":1},"done":true}}x"#] {
        assert_eq!(done(&b.write("bad.json", bad)), None, "{bad:?}");
    }
    // Odd dates and names in a file that can be read: what is done stays done, its day unknown.
    let odd = record::read(&b.write("odd.json", r#"{"minecraft:a":{"criteria":{"a":"once","b":null},"done":true},"minecraft:b":7}"#), &set).unwrap();
    assert_eq!((odd.got[0].at, record::days(&odd, 0..1)), (Some(0), Vec::new()));
}

#[test]
fn moments() {
    let at = |s: &str| record::moment(s);
    assert_eq!(at("1970-01-02 00:00:00 +0000"), Some(86_400));
    assert_eq!(at("1970-01-02 04:00:00 +0400"), Some(86_400));
    assert_eq!(at("1970-01-01 20:30:00 -0330"), Some(86_400));
    assert_eq!([at(""), at("1970-01-02"), at("1970-01-02 00:00:00 +04"), at("1970-01-02 00:00:00 +ж")], [None; 4]);
    assert_eq!(at("1970-01-02 00:00:00"), Some(86_400)); // no shift: as it stands
}

/// The real game and mods of this computer, read only: how many there are, for a count made another way
/// (`MODIVI_GAME`: the game folder, `MODIVI_VERSION`: the version).
#[test]
#[ignore = "reads the game installed here"]
fn the_real_ones() {
    let Ok(root) = std::env::var("MODIVI_GAME").map(PathBuf::from) else { return };
    let version = std::env::var("MODIVI_VERSION").unwrap_or_else(|_| "26.3".into());
    crate::i18n::set("ru");
    let jars: Vec<PathBuf> = std::fs::read_dir(root.join("mods")).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jar")).collect();
    let (mut mods, mut loaded, mut titles, mut content) = (Vec::new(), HashSet::new(), HashMap::new(), HashMap::<String, Vec<PathBuf>>::new());
    for path in jars {
        let l = crate::game::scan::read_file(&path, "", "fabric");
        if l.id.is_empty() {
            continue;
        }
        loaded.insert(l.id.clone());
        loaded.extend(l.provides.iter().map(|p| p.0.clone()));
        titles.insert(l.id.clone(), l.name.clone());
        l.content.iter().for_each(|c| content.entry(c.clone()).or_default().push(path.clone()));
        mods.push(Mod { id: l.id.clone(), path });
    }
    let game = root.join("versions").join(&version).join(format!("{version}.jar"));
    let profile = crate::game::model::Profile { id: version.clone(), mc: version, ..Default::default() };
    let words = ["ru_ru", "en_us"].map(|c| crate::game::jar::game_lang(&root, &profile, c).map(|b| crate::game::jar::lang_map(&b)).unwrap_or_default());
    let world = temp("adv-real");
    let start = std::time::Instant::now();
    let set = defs::read(&Where { game: &game, format: crate::game::scan::game_info(&root, &profile).1, mods: &mods, loaded: &loaded, titles: &titles, jars: &content, world: &world, lang: "ru_ru", words: &words }).unwrap();
    println!("{} in {:?}, plain {}", set.defs.len(), start.elapsed(), set.plain.len());
    for s in &set.sources {
        println!("== {} {} hidden {} back {:?} face {}", s.name, s.defs.len(), s.defs.iter().filter(|&&d| set.defs[d].hidden).count(), set.sections[s.section], set.defs[s.face].title);
    }
    println!("unsure {:?}", set.unsure);
    for (id, d) in ids(&set).into_iter().zip(&set.defs).filter(|(_, d)| d.needs.len() > 1 || d.title.contains('.') || d.title.is_empty()) {
        println!("{} «{}» {:?} {}: {}", id, d.title, d.frame, d.needs.len(), d.parts.iter().map(|p| format!("{}{}", p.name, match &p.about { About::Biome(_) => "/б", About::Mob(_) => "/м", About::Look { .. } => "/в", About::Thing(_) => "/в", About::Place(_) => "/п", About::Word => "/-" })).collect::<Vec<_>>().join(", "));
    }
}

/// The tab itself: the players in their menu, one stop of Tab for a list and one for the parts, the arrows going through the
/// list, the days; the same in a narrow window with big letters; and nothing kept once the world is closed.
#[test]
fn the_tab() {
    use crate::testkit::{Window, node};
    use crate::world::nbt::write::{V, file, gzip};
    use eframe::egui::{self, Event, Key, Modifiers, accesskit::Action, accesskit::Role, accesskit::TreeUpdate};
    crate::i18n::set("ru");
    let root = crate::testkit::game_folder("adv-tab");
    let profile = crate::testkit::fabric_game();
    let jar = root.join(format!("versions/{0}/{0}.jar", profile.mc));
    std::fs::create_dir_all(jar.parent().unwrap()).unwrap();
    let food = r#""a":{"trigger":"minecraft:consume_item","conditions":{"item":{"items":"minecraft:apple"}}},"b":{"trigger":"minecraft:consume_item","conditions":{"item":{"items":"minecraft:bread"}}},"c":{"trigger":"minecraft:tick"}"#;
    zip(
        &jar,
        &[
            ("data/minecraft/advancement/food.json", &adv("Food", "", "", food)),
            ("data/minecraft/advancement/more.json", &adv("More", "minecraft:food", "", food)),
            ("data/minecraft/advancement/one.json", &adv("One", "minecraft:food", "", ONE)),
            ("assets/minecraft/lang/en_us.json", r#"{"item.minecraft.apple":"Apple","item.minecraft.bread":"Bread"}"#),
        ],
    );
    let (me, other) = ("00000000-0000-0000-0000-000000000001", "00000000-0000-0000-0000-000000000002");
    std::fs::write(root.join("usercache.json"), format!(r#"[{{"name":"Ada","uuid":"{me}"}},{{"name":"Kai","uuid":"{other}"}}]"#)).unwrap();
    let world = root.join("saves/W");
    std::fs::create_dir_all(world.join("players/advancements")).unwrap();
    std::fs::write(world.join("level.dat"), gzip(&file(V::C(vec![("Data", V::C(vec![("Version", V::C(vec![("Name", V::S("26.3"))]))]))])))).unwrap();
    let begun = |id: &str, parts: &str, done: bool| {
        let parts: Vec<String> = parts.chars().map(|c| format!(r#""{c}":"2026-11-0{} 12:00:00 +0000""#, c as u8 - b'a' + 1)).collect();
        format!(r#""minecraft:{id}":{{"criteria":{{{}}},"done":{done}}}"#, parts.join(","))
    };
    let save = |uuid: &str, all: &[String]| std::fs::write(world.join(format!("players/advancements/{uuid}.json")), format!("{{{}}}", all.join(","))).unwrap();
    save(me, &[begun("food", "ab", false), begun("more", "a", false), begun("one", "a", true)]);
    save(other, &[begun("food", "a", false)]);

    let ctx = egui::Context::default();
    let mut app = crate::App::before_check(&ctx, root.clone());
    (app.profiles, app.sel) = (vec![profile], 0);
    app.play.probed = 1e9;
    let has = |t: &TreeUpdate, name: &str| t.nodes.iter().any(|(_, n)| n.label().or(n.value()).is_some_and(|l| l.contains(name)));
    let stops = |t: &TreeUpdate, role: Role| t.nodes.iter().filter(|(_, n)| n.role() == role && n.supports_action(Action::Focus)).map(|(_, n)| n.label().unwrap_or_default().to_string()).collect::<Vec<_>>();
    for (w, h) in [(1280.0, 820.0), (600.0, 500.0)] {
        let mut win = Window::new(&ctx, w, h);
        app.open_world(&world);
        win.settle(&mut app);
        win.press(&mut app, &t!("world-tab-advancements"));
        let t = win.until(&mut app, 20.0, |t| has(t, "Чьи достижения"));
        assert!(has(&t, "Чьи достижения: Ada") || has(&t, "Чьи достижения: Kai"), "{w}");
        if has(&t, "Чьи достижения: Kai") {
            win.press(&mut app, "Чьи достижения: Kai");
            let t = win.settle(&mut app);
            let ada = t.nodes.iter().find_map(|(_, n)| n.label().filter(|l| l.starts_with("Ada."))).unwrap().to_string();
            win.press(&mut app, &ada);
            win.until(&mut app, 20.0, |t| has(t, "Чьи достижения: Ada"));
        }
        // Everything stands inside the window, the tabs in as many rows as they take.
        let t = win.settle(&mut app);
        for name in [t!("world-tab-space"), t!("advancements-page-days"), t!("common-close")] {
            let r = node(&t, &name).and_then(|n| n.bounds()).unwrap();
            assert!(r.x0 >= 0.0 && r.x1 <= w as f64 && r.y0 >= 0.0 && r.y1 <= h as f64, "{w}: {name} at {r:?}");
        }
        // The nearest to done is open; what it lacks is told in words, and its parts are one stop.
        let t = win.settle(&mut app);
        assert_eq!(stops(&t, Role::ListBoxOption), ["Food, Minecraft. 2 из 3"], "{w}");
        assert_eq!(stops(&t, Role::Image), ["Готово 2 из 3. Не хватает: C"], "{w}");
        let t = win.until(&mut app, 20.0, |t| has(t, "Другие игроки")); // the others are counted after
        assert!(has(&t, "Другие игроки. Kai: 1 из 3"), "{w}");
        // The arrows go through the list, and what is at the right follows.
        let id = t.nodes.iter().find(|(_, n)| n.role() == Role::ListBoxOption && n.supports_action(Action::Focus)).unwrap().0;
        let focus = egui::accesskit::ActionRequest { action: Action::Focus, target_tree: egui::accesskit::TreeId::ROOT, target_node: id, data: None };
        win.draw_with(&mut app, vec![Event::AccessKitActionRequest(focus)]);
        win.draw_with(&mut app, vec![Event::Key { key: Key::ArrowDown, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        let t = win.settle(&mut app);
        assert_eq!(stops(&t, Role::ListBoxOption), ["More, Minecraft. 1 из 3"], "{w}");
        assert!(has(&t, "Готово 1 из 3. Не хватает: Bread, C"), "{w}");
        // The other player's, then the days.
        win.press(&mut app, "Чьи достижения: Ada");
        let t = win.settle(&mut app);
        let kai = t.nodes.iter().find_map(|(_, n)| n.label().filter(|l| l.starts_with("Kai."))).unwrap().to_string();
        win.press(&mut app, &kai);
        // Till theirs is read, what was there stays: the buttons do not go and come back.
        let t = win.until(&mut app, 20.0, |t| {
            assert!(has(t, "Чьи достижения"), "{w}: gone");
            has(t, "Чьи достижения: Kai")
        });
        assert!(has(&t, "Чьи достижения: Kai"), "{w}");
        win.press(&mut app, &t!("advancements-page-days"));
        assert!(has(&win.settle(&mut app), &t!("advancements-days-none")), "{w}");
        win.press(&mut app, &t!("common-close"));
        assert!(!app.world.is_open() && node(&win.settle(&mut app), &t!("advancements-page-days")).is_none(), "{w}");
    }
    drop(app);
    let _ = std::fs::remove_dir_all(root);
}
