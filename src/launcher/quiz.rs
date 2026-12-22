//! «Подобрать моды»: the mod loader, how one plays, what one wants, and the mods that fit — for an empty game or for
//! one with mods already, where only what is missing is offered.
//!
//! - **The sets** are a short table here: well-known mods, one for each job only one mod should do (a map, recipes,
//!   shaders…: its `place`). Each is asked of Modrinth for the very game before it is offered (`look`): a mod may be
//!   late for a new game version, or out only as a beta. Nothing here adds blocks or items, so no world comes to
//!   depend on them.
//! - **What is here already** is told by the places taken (`here`): by a mod of the sets, by another mod for the same
//!   job (`OTHERS`, and the mods for speed of `game::speed`), by OptiFine. A mod of the sets that is here but
//!   switched off is switched on instead of being downloaded again.
//! - **Who must have a mod** when playing together is this table's word (`Who`), not Modrinth's fields: e4mc says
//!   "needed on both sides" and is the host's alone; Simple Voice Chat says "optional" and works only when everyone
//!   has it.
//!
//! The page is `quiz_view.rs`; what it puts in goes as one batch through `Fix`.

use crate::apply::Fix;
use crate::game::model::{Item, Kind, Profile, Remote, Report, runs_on};
use crate::game::speed::{GLA, SLIPSTREAM};
use crate::net::{self, modrinth::FABRIC_API};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// What one wants of the mods: a group of «Что поставлю» each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wish {
    Faster,
    Prettier,
    Handier,
    Host, // «Мой мир для друзей»: a world of one's own opened to others
}

/// Who has to have a mod when people play together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Mine,     // the player alone: any server lets one in with it
    Host,     // the one whose world it is (e4mc): the others join without it
    Everyone, // everyone playing together, and the server too (a voice chat)
}

/// A mod (or a shader pack) of the sets.
#[derive(Debug)]
pub struct Pick {
    pub project: &'static str,        // Modrinth's id
    pub title: &'static str,          // its own name: the same in every language
    ids: &'static [&'static str],     // its mod ids, to know it among the files when Modrinth does not
    pub kind: Kind,
    pub wish: Wish,
    loaders: &'static [&'static str], // the sets it is in (Fabric's are Quilt's too)
    place: &'static str,              // its job, where one mod is enough; "" for none
    pub who: Who,
    pub on: bool,                     // ticked at first
}

const fn pick(project: &'static str, title: &'static str, ids: &'static [&'static str], wish: Wish, loaders: &'static [&'static str], place: &'static str) -> Pick {
    Pick { project, title, ids, kind: Kind::Mod, wish, loaders, place, who: Who::Mine, on: true }
}

const FABRIC_ONLY: &[&str] = &["fabric"];
const BOTH: &[&str] = &["fabric", "neoforge"];
const ALL: &[&str] = &["fabric", "neoforge", "forge"];
const FORGE: &[&str] = &["forge"];
const NEO_FORGE: &[&str] = &["neoforge", "forge"];

/// Iris and the shader pack it shows.
const IRIS: &str = "YL57xq9U";
const SHADER_MODS: &str = "shaders"; // the place of Iris and Oculus: a shader pack needs one of them

/// The sets, in the order they are shown. «Быстрее» is the starting set Modivi has given since its first start with
/// mods; Embeddium stands in for Sodium on Forge, and it and the others for Forge are out for its older game versions
/// only. Slipstream and GLA are only for a Mac (`game::speed::for_system`).
pub const PICKS: [Pick; 23] = [
    pick("AANobbMI", "Sodium", &["sodium"], Wish::Faster, BOTH, "render"),
    pick("gvQqBUqZ", "Lithium", &["lithium"], Wish::Faster, BOTH, "logic"),
    pick("sk9rgfiA", "Embeddium", &["embeddium"], Wish::Faster, FORGE, "render"),
    pick("uXXizFIs", "FerriteCore", &["ferritecore"], Wish::Faster, ALL, ""),
    pick("nmDcB62a", "ModernFix", &["modernfix"], Wish::Faster, NEO_FORGE, ""),
    pick("NNAgCjsB", "Entity Culling", &["entityculling"], Wish::Faster, NEO_FORGE, ""),
    pick("5ZwdcRci", "ImmediatelyFast", &["immediatelyfast"], Wish::Faster, FORGE, ""),
    pick(SLIPSTREAM, "Slipstream", &["slipstream"], Wish::Faster, ALL, ""),
    // Part of it is closed code: never ticked by itself.
    Pick { on: false, ..pick(GLA, "GLA", &["gla"], Wish::Faster, ALL, "") },
    pick("mOgUt4GM", "Mod Menu", &["modmenu"], Wish::Faster, FABRIC_ONLY, "menu"),
    pick(IRIS, "Iris", &["iris"], Wish::Prettier, BOTH, SHADER_MODS),
    pick("GchcoXML", "Oculus", &["oculus"], Wish::Prettier, FORGE, SHADER_MODS),
    Pick { kind: Kind::Shader, ..pick("HVnmMxH1", "Complementary Reimagined", &[], Wish::Prettier, ALL, "shaderpack") },
    pick("yBW8D80W", "LambDynamicLights", &["lambdynlights"], Wish::Prettier, BOTH, "lights"),
    pick("1bokaNcj", "Xaero's Minimap", &["xaerominimap"], Wish::Handier, ALL, "map"),
    pick("NcUtCpym", "Xaero's World Map", &["xaeroworldmap"], Wish::Handier, ALL, "worldmap"),
    pick("u6dRKJwZ", "JEI", &["jei"], Wish::Handier, ALL, "recipes"),
    pick("nvQzSEkH", "Jade", &["jade"], Wish::Handier, BOTH, "info"),
    pick("EsAfCjCV", "AppleSkin", &["appleskin"], Wish::Handier, BOTH, "food"),
    pick("aC3cM3Vq", "Mouse Tweaks", &["mousetweaks"], Wish::Handier, ALL, "inventory"),
    pick("w7ThoJFB", "Zoomify", &["zoomify"], Wish::Handier, BOTH, "zoom"),
    Pick { who: Who::Host, ..pick("qANg5Jrr", "e4mc", &["e4mc_minecraft", "e4mc"], Wish::Host, BOTH, "lan") },
    // A voice to people one may not know: never ticked by itself.
    Pick { who: Who::Everyone, on: false, ..pick("9eGKb6K1", "Simple Voice Chat", &["voicechat"], Wish::Host, ALL, "voice") },
];

/// Other mods for the places of the sets: known only to tell that the job is done here already.
const OTHERS: [(&str, &str, &[&str], &[&str]); 14] = [
    ("lfHFW1mp", "JourneyMap", &["journeymap"], &["map", "worldmap"]),
    ("wkzK5379", "VoxelMap", &["voxelmap"], &["map", "worldmap"]),
    ("", "FTB Chunks", &["ftbchunks"], &["map", "worldmap"]),
    ("nfn13YXA", "REI", &["roughlyenoughitems"], &["recipes"]),
    ("fRiHVvU7", "EMI", &["emi"], &["recipes"]),
    ("6AQIaxuO", "WTHIT", &["wthit"], &["info"]),
    ("Eyw0UxEx", "The One Probe", &["theoneprobe"], &["info"]),
    ("1bZhdhsH", "Plasmo Voice", &["plasmovoice"], &["voice"]),
    ("2AIZDfYo", "World Host", &["world-host"], &["lan"]),
    ("k2ZPuTBm", "Essential", &["essential"], &["lan"]),
    ("aXf2OSFU", "Ok Zoomer", &["ok_zoomer"], &["zoom"]),
    ("8bOImuGU", "Logical Zoom", &["logical_zoom"], &["zoom"]),
    ("O7RBXm3n", "Inventory Profiles Next", &["inventoryprofilesnext"], &["inventory"]),
    ("4ZqxOvjD", "Rubidium", &["rubidium"], &["render"]),
];

impl Pick {
    /// Whether it is in the set of a game with `loader` (Quilt takes Fabric's) on this computer (`mac`: macOS's
    /// version on a Mac, `os::mac`).
    pub fn fits(&self, loader: &str, mac: Option<(u32, u32)>) -> bool {
        self.loaders.iter().any(|l| runs_on(l, loader)) && crate::game::speed::for_system(self.project, mac)
    }

    fn is(&self, it: &Item) -> bool {
        it.kind == self.kind && (it.current.as_ref().is_some_and(|c| c.project == self.project) || (!it.local.id.is_empty() && self.ids.contains(&it.local.id.as_str())))
    }

    /// What it does, in the window's words. The mods for speed are told as on «Игра тормозит?».
    pub fn job(&self) -> String {
        match self.project {
            "mOgUt4GM" => t!("quiz-mod-menu"),
            IRIS => t!("quiz-mod-iris"),
            "GchcoXML" => t!("quiz-mod-oculus"),
            "HVnmMxH1" => t!("quiz-mod-complementary"),
            "yBW8D80W" => t!("quiz-mod-lights"),
            "1bokaNcj" => t!("quiz-mod-minimap"),
            "NcUtCpym" => t!("quiz-mod-worldmap"),
            "u6dRKJwZ" => t!("quiz-mod-jei"),
            "nvQzSEkH" => t!("quiz-mod-jade"),
            "EsAfCjCV" => t!("quiz-mod-appleskin"),
            "aC3cM3Vq" => t!("quiz-mod-mousetweaks"),
            "w7ThoJFB" => t!("quiz-mod-zoomify"),
            "qANg5Jrr" => t!("quiz-mod-e4mc"),
            "9eGKb6K1" => t!("quiz-mod-voice"),
            p => crate::game::speed::known(p).map(|k| k.1).unwrap_or_default(),
        }
    }

    /// What playing on a server changes for it, when that is not just "only you need it".
    pub fn on_servers(&self) -> Option<String> {
        match self.project {
            "u6dRKJwZ" => Some(t!("quiz-server-jei")),
            "1bokaNcj" => Some(t!("quiz-server-minimap")),
            _ => None,
        }
    }
}

/// The answers, kept in `settings.json` (`prefs::QUIZ`), so the page opens with them next time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answers {
    pub loader: String, // the one picked for a first start
    pub host: bool,     // «Мой мир для друзей»
    pub server: bool,   // «На сервере»
    pub faster: bool,
    pub prettier: bool,
    pub handier: bool,
    pub new: bool,          // «Новое в игре»: no set, «Найти новое»
    pub flipped: Vec<String>, // the mods whose tick was changed by hand
    pub ask: bool,          // it may be offered when Modivi opens (false: «Больше не спрашивать»)
}

impl Default for Answers {
    /// What one button gave before there were questions: Fabric and mods for speed.
    fn default() -> Answers {
        Answers { loader: "fabric".into(), host: false, server: false, faster: true, prettier: false, handier: false, new: false, flipped: Vec::new(), ask: true }
    }
}

impl Answers {
    pub fn load(root: &Path) -> Answers {
        serde_json::from_value(crate::game::prefs::setting(root, crate::game::prefs::QUIZ)).unwrap_or_default()
    }

    pub fn save(&self, root: &Path) {
        crate::game::prefs::save_setting(root, crate::game::prefs::QUIZ, serde_json::to_value(self).unwrap_or_default());
    }

    pub fn wants(&self, w: Wish) -> bool {
        match w {
            Wish::Faster => self.faster,
            Wish::Prettier => self.prettier,
            Wish::Handier => self.handier,
            Wish::Host => self.host,
        }
    }

    /// Whether a mod is ticked: as the set has it, unless changed by hand.
    pub fn ticked(&self, p: &Pick) -> bool {
        p.on != self.flipped.iter().any(|f| f == p.project)
    }

    pub fn tick(&mut self, p: &Pick, on: bool) {
        self.flipped.retain(|f| f != p.project);
        if on != p.on {
            self.flipped.push(p.project.to_string());
        }
    }
}

// ---------- what is here ----------

/// What the game has of what the sets do.
#[derive(Debug, Default)]
pub struct Here {
    places: Vec<(&'static str, String)>, // a job done already, and by what (its name)
    off: Vec<(&'static str, PathBuf)>,   // a mod of the sets that is here but switched off, and its file
    mods: Vec<(String, String)>,         // Modrinth's projects switched on in the game, with their names
    refused: Vec<(String, String)>,      // projects a mod here does not go with, and that mod
    metal: Option<String>,               // a mod that draws through Metal itself: no Slipstream or GLA next to it
    pub api: bool,                       // Fabric API is in
}

/// What is in the game of report `r`.
pub fn here(r: &Report) -> Here {
    let mut h = Here::default();
    let on = |it: &&Item| it.enabled;
    for p in &PICKS {
        if let Some(it) = r.items.iter().filter(on).find(|it| p.is(it)) {
            h.places.push((if p.place.is_empty() { p.project } else { p.place }, it.name().to_string()));
        } else if let Some(it) = r.items.iter().find(|it| p.is(it)) {
            h.off.push((p.project, it.path.clone()));
        }
    }
    for (project, title, ids, places) in OTHERS {
        let is = |it: &Item| it.kind == Kind::Mod && (it.current.as_ref().is_some_and(|c| !project.is_empty() && c.project == project) || ids.contains(&it.local.id.as_str()));
        if r.items.iter().filter(on).any(is) {
            h.places.extend(places.iter().map(|&place| (place, title.to_string())));
        }
    }
    h.places.extend(crate::game::speed::slots_here(r));
    if r.items.iter().filter(on).any(crate::game::care::is_optifine) {
        // OptiFine draws the game itself, with its own shaders and lights (its file is named by its version).
        h.places.extend([SHADER_MODS, "lights"].map(|place| (place, "OptiFine".to_string())));
    }
    if let Some(it) = r.items.iter().find(|it| it.kind == Kind::Shader) {
        h.places.push(("shaderpack", it.name().to_string()));
    }
    let mods = r.items.iter().filter(on).filter(|it| it.kind == Kind::Mod);
    for it in mods {
        if let Some(c) = &it.current {
            h.mods.push((c.project.clone(), it.name().to_string()));
            h.refused.extend(c.incompatible.iter().map(|p| (p.clone(), it.name().to_string())));
        }
        h.api |= it.local.id == "fabric-api" || it.current.as_ref().is_some_and(|c| c.project == FABRIC_API);
    }
    h.metal = crate::game::speed::metal_here(r);
    h
}

impl Here {
    /// Modrinth's projects in the game: `Fix::Install` brings none of them again. Fabric API counts when it is known
    /// only by its mod id.
    pub fn have(&self) -> Vec<String> {
        let mut have: Vec<String> = self.mods.iter().map(|(id, _)| id.clone()).collect();
        if self.api && !have.iter().any(|x| x == FABRIC_API) {
            have.push(FABRIC_API.into());
        }
        have
    }

    /// What does this job here already.
    fn taken(&self, place: &str) -> Option<&str> {
        self.places.iter().find(|(p, _)| *p == place).map(|(_, name)| name.as_str())
    }

    /// The names of what does the jobs of a wish here already: «Уже есть: JourneyMap».
    pub fn already(&self, w: Wish, loader: &str, mac: Option<(u32, u32)>) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for p in PICKS.iter().filter(|p| p.wish == w && p.fits(loader, mac)) {
            if let Some(n) = self.taken(if p.place.is_empty() { p.project } else { p.place }).filter(|n| !names.iter().any(|x| x == n)) {
                names.push(n.to_string());
            }
        }
        names
    }
}

// ---------- what Modrinth has ----------

/// What fits the game, as the loader's site and Modrinth said.
#[derive(Clone, Debug)]
pub struct Found {
    pub game: Profile,                        // the game the mods are for (a first start: the installation to come)
    pub new: bool,                            // a first start: the loader and its installation go in too
    pub api: Option<Remote>,                  // Fabric API, which the mods for Fabric and Quilt stand on
    pub out: Vec<(&'static str, Option<Remote>)>, // each mod of the sets for this loader: its newest version for the game
    pub error: Option<String>,                // why some could not be asked
    pub icons: HashMap<String, String>,       // project -> its picture; none when Modrinth did not say (a letter then)
    pub mac: Option<(u32, u32)>,              // the computer the sets are for (`Pick::fits`)
}

impl Found {
    fn of(&self, p: &Pick) -> Option<&Remote> {
        self.out.iter().find(|(id, _)| *id == p.project).and_then(|(_, r)| r.as_ref())
    }

    /// A mod of the sets as the lists show it: its picture, name, version tag and what it does.
    pub fn face(&self, p: &Pick, version: &str) -> crate::ui::Face {
        let icon = self.icons.get(p.project).cloned().unwrap_or_default();
        crate::ui::Face { icon, title: p.title.into(), version: version.into(), job: p.job(), letter: String::new() }
    }
}

/// Finds out what fits the game shown, off the window's thread. `new`: it has no loader, a first start with `loader`
/// — for Fabric and Quilt the installation it will be (`starter::first_game`), for NeoForge and Forge (put in by
/// their own installers) its version (`release`), only to tell what is out for it. `channel`: an alpha is offered
/// only to those who asked for alphas in the settings; a beta is, marked as one. `mac`: as `Pick::fits` takes it.
pub fn look(loader: &str, shown: Profile, new: bool, channel: &str, mac: Option<(u32, u32)>) -> Result<Found, String> {
    let game = match loader {
        _ if !new => shown,
        "fabric" | "quilt" => crate::launcher::starter::first_game(loader, &shown.mc)?,
        _ => Profile { mc: release(&shown.mc)?, loader: loader.into(), ..Default::default() },
    };
    let base = matches!(game.loader.as_str(), "fabric" | "quilt");
    let wanted: Vec<&Pick> = PICKS.iter().filter(|p| p.fits(&game.loader, mac)).collect();
    let mut asks: Vec<(&str, Kind)> = wanted.iter().map(|p| (p.project, p.kind)).collect();
    if base {
        asks.push((FABRIC_API, Kind::Mod));
    }
    // Their pictures, by one search beside the versions: a picture missing is only a letter in its place.
    let (got, icons) = std::thread::scope(|s| {
        let ids: Vec<String> = asks.iter().map(|(id, _)| format!("project_id:{id}")).collect();
        let icons = s.spawn(move || net::modrinth::search_by("", &serde_json::json!([ids]), "relevance", ids.len(), 0));
        let got = net::each(&asks, 6, |&(id, kind)| (id, net::modrinth::versions_only(id, kind, &game)));
        (got, icons.join().ok().and_then(Result::ok))
    });
    let icons: HashMap<String, String> = icons.into_iter().flat_map(|(hits, _)| hits).filter(|h| !h.icon.is_empty()).map(|h| (h.id, h.icon)).collect();
    let error = got.iter().find_map(|(_, r)| r.as_ref().err().cloned());
    if let Some(e) = &error
        && got.iter().all(|(_, r)| r.is_err())
    {
        return Err(e.clone());
    }
    let newest = |r: Result<Vec<Remote>, String>| r.ok()?.into_iter().find(|v| v.channel != "alpha" || channel == "alpha");
    let mut out: Vec<(&'static str, Option<Remote>)> = Vec::new();
    let mut api = None;
    for (id, r) in got {
        match PICKS.iter().find(|p| p.project == id) {
            Some(p) => out.push((p.project, newest(r))),
            None => api = newest(r),
        }
    }
    Ok(Found { game, new, api, out, error, icons, mac })
}

/// How many mods Modrinth has for `loader` and game version `mc`: the loader's cards say it.
pub fn count(loader: &str, mc: &str) -> Result<usize, String> {
    let facets = serde_json::json!([["project_type:mod"], [format!("versions:{mc}")], [format!("categories:{loader}")]]);
    Ok(net::modrinth::search_by("", &facets, "relevance", 0, 0)?.1)
}

/// The game version shown if it is a full release (numbers and dots only), else the newest one.
fn release(shown: &str) -> Result<String, String> {
    if !shown.is_empty() && shown.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Ok(shown.into());
    }
    crate::launcher::starter::releases("fabric")?.into_iter().next().ok_or_else(|| t!("starter-not-ready", loader = "Fabric"))
}

/// The numbers the loaders' cards show: mods for the game version shown (`mc`) for each loader, and for the game
/// versions where NeoForge and Forge have the most.
#[derive(Clone, Debug)]
pub struct Facts {
    pub mc: String,
    pub counts: Vec<(&'static str, &'static str, usize)>, // loader, game version ("" for `mc`), how many
}

/// Off the window's thread: seven small questions.
pub fn facts(shown: &str) -> Result<Facts, String> {
    let mc = release(shown)?;
    let asks = [("fabric", ""), ("neoforge", ""), ("quilt", ""), ("forge", ""), ("neoforge", "1.21.1"), ("forge", "1.20.1")];
    let got = net::each(&asks, 6, |&(l, v)| count(l, if v.is_empty() { &mc } else { v }).map(|n| (l, v, n)));
    let counts: Vec<_> = got.into_iter().collect::<Result<_, _>>()?;
    Ok(Facts { mc, counts })
}

impl Facts {
    pub fn of(&self, loader: &str, version: &str) -> Option<usize> {
        self.counts.iter().find(|(l, v, _)| *l == loader && *v == version).map(|c| c.2)
    }
}

// ---------- what to offer ----------

/// What a mod of the sets is for this game.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Out(Box<Remote>),    // out for it: it goes in (boxed: the other answers are small)
    Off(PathBuf),        // here, switched off: it is switched on
    Taken(String),       // its job is done here already, by this (perhaps itself)
    Refused(String),     // this mod here does not go with it
    NotOut,              // nothing for this game yet
    Unasked,             // Modrinth could not be asked
}

impl State {
    /// Whether ticking it puts something in.
    pub fn goes(&self) -> bool {
        matches!(self, State::Out(_) | State::Off(_))
    }
}

/// Each mod of the sets for this game's loader, and what it is here. Slipstream and GLA are not offered next to a mod
/// that draws through Metal itself.
pub fn offers(found: &Found, here: &Here) -> Vec<(&'static Pick, State)> {
    PICKS
        .iter()
        .filter(|p| p.fits(&found.game.loader, found.mac) && !(here.metal.is_some() && matches!(p.project, SLIPSTREAM | GLA)))
        .map(|p| {
            let place = if p.place.is_empty() { p.project } else { p.place };
            let state = if let Some(by) = here.taken(place) {
                State::Taken(by.to_string())
            } else if let Some((_, path)) = here.off.iter().find(|(id, _)| *id == p.project) {
                State::Off(path.clone())
            } else if let Some((_, by)) = here.refused.iter().find(|(id, _)| id == p.project) {
                State::Refused(by.clone())
            } else {
                match (found.of(p), found.out.iter().any(|(id, _)| *id == p.project)) {
                    (Some(r), _) if let Some((_, by)) = here.mods.iter().find(|(id, _)| r.incompatible.contains(id)) => State::Refused(by.clone()),
                    (Some(r), _) => State::Out(Box::new(r.clone())),
                    (None, true) if found.error.is_none() => State::NotOut,
                    _ => State::Unasked,
                }
            };
            (p, state)
        })
        .collect()
}

/// Whether a shader pack can go in: a mod that shows shaders is here, or goes in with it.
pub fn shaders_shown(here: &Here, going: &[&Pick]) -> bool {
    here.taken(SHADER_MODS).is_some() || going.iter().any(|p| p.place == SHADER_MODS)
}

/// What the picked ones go in by, as one batch: for a first start the loader and its installation first (the rest
/// waits for it), then Fabric API, then the mods — each leaving the others of the set to their own lines, so none
/// comes twice as what another needs — and a shader pack switched on. A mod here but switched off is switched on.
pub fn fixes(found: &Found, here: &Here, going: &[(&Pick, &State)]) -> Vec<Fix> {
    let mut fixes = Vec::new();
    let g = &found.game;
    if found.new {
        fixes.push(Fix::Loader { version: g.loader_ver.clone(), mc: g.mc.clone() });
    }
    let api = found.api.is_some() && !here.api;
    let mut set = here.have();
    set.extend(going.iter().filter(|(p, _)| p.kind == Kind::Mod).map(|(p, _)| p.project.to_string()));
    if api {
        set.push(FABRIC_API.into());
    }
    let install = |id: &str| Fix::Install { project: id.into(), kind: Kind::Mod, have: set.iter().filter(|x| *x != id).cloned().collect(), version: None };
    if api {
        fixes.push(install(FABRIC_API));
    }
    for (p, state) in going {
        match state {
            State::Off(path) => fixes.push(Fix::Toggle { kind: p.kind, path: path.clone(), on: true }),
            State::Out(r) if p.kind == Kind::Shader => {
                fixes.push(Fix::Get { kind: Kind::Shader, new: (**r).clone() });
                fixes.push(Fix::On { kind: Kind::Shader, file: r.file.clone() });
            }
            State::Out(_) => fixes.push(install(p.project)),
            _ => {}
        }
    }
    fixes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::Local;

    fn item(file: &str, id: &str, project: &str, enabled: bool) -> Item {
        let mut it = Item { enabled, ..crate::testkit::item(&format!("mods/{file}"), Local { id: id.into(), name: id.into(), ..Default::default() }) };
        if !project.is_empty() {
            it.current = Some(Remote { project: project.into(), ..Default::default() });
        }
        it
    }

    fn remote(project: &str, file: &str) -> Remote {
        Remote { project: project.into(), file: file.into(), version: "1.0".into(), channel: "release".into(), ..Default::default() }
    }

    fn at(project: &str) -> &'static Pick {
        PICKS.iter().find(|p| p.project == project).unwrap()
    }

    /// Everything of the sets for this loader out for the game, on a computer that is not a Mac.
    fn all_out(game: Profile, new: bool) -> Found {
        out_on(game, new, None)
    }

    fn out_on(game: Profile, new: bool, mac: Option<(u32, u32)>) -> Found {
        let out = PICKS.iter().filter(|p| p.fits(&game.loader, mac)).map(|p| (p.project, Some(remote(p.project, &format!("{}.jar", p.title))))).collect();
        let api = matches!(game.loader.as_str(), "fabric" | "quilt").then(|| remote(FABRIC_API, "fabric-api.jar"));
        Found { game, new, api, out, error: None, icons: HashMap::new(), mac }
    }

    fn titles(list: &[(&Pick, State)], w: Wish) -> Vec<&'static str> {
        list.iter().filter(|(p, _)| p.wish == w).map(|(p, _)| p.title).collect()
    }

    /// The sets by loader: Fabric's are Quilt's; Mod Menu only there; Forge has its own mods for speed and Oculus.
    #[test]
    fn sets_by_loader() {
        let game = |loader: &str| Profile { mc: "26.3".into(), loader: loader.into(), ..Default::default() };
        let here = Here::default();
        let fabric = offers(&all_out(game("fabric"), false), &here);
        assert_eq!(titles(&fabric, Wish::Faster), ["Sodium", "Lithium", "FerriteCore", "Mod Menu"], "the starting set as it was");
        assert_eq!(titles(&fabric, Wish::Prettier), ["Iris", "Complementary Reimagined", "LambDynamicLights"]);
        assert_eq!(titles(&fabric, Wish::Handier), ["Xaero's Minimap", "Xaero's World Map", "JEI", "Jade", "AppleSkin", "Mouse Tweaks", "Zoomify"]);
        assert_eq!(titles(&fabric, Wish::Host), ["e4mc", "Simple Voice Chat"]);
        assert_eq!(titles(&offers(&all_out(game("quilt"), false), &here), Wish::Faster), titles(&fabric, Wish::Faster));
        let neo = offers(&all_out(game("neoforge"), false), &here);
        assert_eq!(titles(&neo, Wish::Faster), ["Sodium", "Lithium", "FerriteCore", "ModernFix", "Entity Culling"]);
        let forge = offers(&all_out(game("forge"), false), &here);
        assert_eq!(titles(&forge, Wish::Faster), ["Embeddium", "FerriteCore", "ModernFix", "Entity Culling", "ImmediatelyFast"]);
        assert_eq!(titles(&forge, Wish::Prettier), ["Oculus", "Complementary Reimagined"]);
        assert_eq!(titles(&forge, Wish::Host), ["Simple Voice Chat"], "e4mc has no Forge build");
        assert!(PICKS.iter().all(|p| p.on || matches!(p.title, "Simple Voice Chat" | "GLA")), "only the voice chat and GLA wait for a tick");
        assert_eq!((at("qANg5Jrr").who, at("9eGKb6K1").who, at("AANobbMI").who), (Who::Host, Who::Everyone, Who::Mine));
    }

    /// On a Mac «Быстрее» has Slipstream, ticked, and GLA beside it, not ticked; GLA from macOS 15.4. Neither on
    /// Windows and Linux, nor next to a mod that draws through Metal itself. Here already, Slipstream is told as such
    /// only on a Mac.
    #[test]
    fn mods_for_a_mac() {
        let fabric = crate::testkit::fabric_game();
        let faster = |mac, here: &Here| titles(&offers(&out_on(fabric.clone(), false, mac), here), Wish::Faster);
        let none = Here::default();
        assert_eq!(faster(Some((26, 0)), &none), ["Sodium", "Lithium", "FerriteCore", "Slipstream", "GLA", "Mod Menu"]);
        assert_eq!(faster(Some((15, 3)), &none), ["Sodium", "Lithium", "FerriteCore", "Slipstream", "Mod Menu"]);
        assert_eq!(faster(None, &none), ["Sodium", "Lithium", "FerriteCore", "Mod Menu"]);
        let neo = Profile { loader: "neoforge".into(), ..fabric.clone() };
        assert!(titles(&offers(&out_on(neo, false, Some((26, 0))), &none), Wish::Faster).ends_with(&["Slipstream", "GLA"]));
        assert!(at(SLIPSTREAM).on && !at(GLA).on);
        for id in ["metallum", "metalrender", "puremetal"] {
            let h = here(&Report { items: vec![item(&format!("{id}.jar"), id, "", true)], ..Default::default() });
            assert_eq!(faster(Some((26, 0)), &h), ["Sodium", "Lithium", "FerriteCore", "Mod Menu"], "{id}");
        }
        let h = here(&Report { items: vec![item("slipstream.jar", "slipstream", "", true)], ..Default::default() });
        assert_eq!(h.already(Wish::Faster, "fabric", Some((26, 0))), ["slipstream"], "by its file's name");
        assert!(h.already(Wish::Faster, "fabric", None).is_empty(), "a pack made on a Mac, on Windows");
    }

    /// What is here: a job done by another mod (JourneyMap draws both maps), OptiFine (no Sodium, no Iris next to it),
    /// a shader pack of one's own, a mod of the sets switched off (switched on, not downloaded), one a mod here refuses.
    #[test]
    fn only_what_is_missing() {
        crate::i18n::set("ru");
        let mut optifine = item("OptiFine_26.3.jar", "", "", true);
        optifine.local.packages = vec!["net.optifine".into()];
        let mut hates = item("hates-jade.jar", "hates", "XXXX", true);
        hates.current.as_mut().unwrap().incompatible = vec!["nvQzSEkH".into()];
        let mut shader = Item { kind: Kind::Shader, ..item("BSL.zip", "", "", true) };
        shader.local.name = "BSL".into();
        let r = Report {
            items: vec![item("journeymap.jar", "journeymap", "lfHFW1mp", true), item("appleskin.jar.disabled", "appleskin", "", false), optifine, hates, item("fabric-api.jar", "fabric-api", "", true), shader],
            ..Default::default()
        };
        let h = here(&r);
        assert!(h.api);
        let found = all_out(crate::testkit::fabric_game(), false);
        let list = offers(&found, &h);
        let state = |title: &str| list.iter().find(|(p, _)| p.title == title).unwrap().1.clone();
        assert_eq!(state("Xaero's Minimap"), State::Taken("JourneyMap".into()));
        assert_eq!(state("Xaero's World Map"), State::Taken("JourneyMap".into()));
        assert_eq!(state("Sodium"), State::Taken("OptiFine".into()));
        assert_eq!(state("Iris"), State::Taken("OptiFine".into()));
        assert_eq!(state("Complementary Reimagined"), State::Taken("BSL".into()));
        assert_eq!(state("AppleSkin"), State::Off(PathBuf::from("mods/appleskin.jar.disabled")));
        assert_eq!(state("Jade"), State::Refused("hates".into()));
        assert!(matches!(state("Lithium"), State::Out(_)));
        assert_eq!(h.already(Wish::Handier, "fabric", None), ["JourneyMap"]);
        assert_eq!(h.already(Wish::Prettier, "fabric", None), ["OptiFine", "BSL"]);
        // A mod Modrinth has nothing for: not out; one that could not be asked: said so.
        let mut found = found;
        found.out.retain(|(id, _)| *id != "gvQqBUqZ");
        found.out.push(("gvQqBUqZ", None));
        assert_eq!(offers(&found, &h).into_iter().find(|(p, _)| p.title == "Lithium").unwrap().1, State::NotOut);
        found.error = Some("no network".into());
        assert_eq!(offers(&found, &h).into_iter().find(|(p, _)| p.title == "Lithium").unwrap().1, State::Unasked);
    }

    /// A first start: the loader first, Fabric API, each mod leaving the others to their own lines, the shader pack
    /// downloaded and switched on; a mod switched off is switched on. With Fabric API here it is not brought again.
    #[test]
    fn one_batch() {
        let found = all_out(crate::launcher::starter::target("fabric", "26.3", "0.20.1"), true);
        let list = offers(&found, &Here::default());
        let going: Vec<(&Pick, &State)> = list.iter().filter(|(p, _)| matches!(p.title, "Sodium" | "Iris" | "Complementary Reimagined")).map(|(p, s)| (*p, s)).collect();
        let batch = fixes(&found, &Here::default(), &going);
        assert!(matches!(&batch[0], Fix::Loader { version, mc } if version == "0.20.1" && mc == "26.3"));
        assert!(matches!(&batch[1], Fix::Install { project, have, .. } if project == FABRIC_API && have.len() == 2));
        assert!(matches!(&batch[2], Fix::Install { project, have, .. } if project == "AANobbMI" && have.contains(&IRIS.to_string()) && have.contains(&FABRIC_API.to_string())));
        assert!(matches!(&batch[4], Fix::Get { kind: Kind::Shader, new } if new.file == "Complementary Reimagined.jar"));
        assert!(matches!(&batch[5], Fix::On { kind: Kind::Shader, file } if file == "Complementary Reimagined.jar"));
        assert_eq!(batch.len(), 6);
        assert!(shaders_shown(&Here::default(), &going.iter().map(|g| g.0).collect::<Vec<_>>()));
        assert!(!shaders_shown(&Here::default(), &[at("AANobbMI")]), "a shader pack alone shows nothing");

        let r = Report { items: vec![item("fabric-api.jar", "fabric-api", "", true), item("sodium.jar.disabled", "sodium", "AANobbMI", false)], ..Default::default() };
        let h = here(&r);
        assert_eq!(h.have(), [FABRIC_API], "Fabric API known only by its mod id is not brought again");
        let found = all_out(crate::testkit::fabric_game(), false);
        let list = offers(&found, &h);
        let going: Vec<(&Pick, &State)> = list.iter().filter(|(p, _)| p.title == "Sodium").map(|(p, s)| (*p, s)).collect();
        let batch = fixes(&found, &h, &going);
        assert!(matches!(&batch[..], [Fix::Toggle { kind: Kind::Mod, path, on: true }] if path == Path::new("mods/sodium.jar.disabled")), "{batch:?}");
    }

    /// The answers are kept: the ones by default are what one button gave before (Fabric, «Быстрее»); a tick changed
    /// by hand is kept as changed.
    #[test]
    fn answers_are_kept() {
        let root = crate::testkit::temp("quiz-answers");
        let first = Answers::load(&root);
        assert_eq!((first.loader.as_str(), first.faster, first.prettier, first.ask), ("fabric", true, false, true));
        let mut a = Answers { handier: true, host: true, ..first };
        a.tick(at("9eGKb6K1"), true);
        a.tick(at("u6dRKJwZ"), false);
        a.tick(at("u6dRKJwZ"), true);
        assert_eq!(a.flipped, ["9eGKb6K1"]);
        a.save(&root);
        let back = Answers::load(&root);
        assert_eq!(back, a);
        assert!(back.ticked(at("9eGKb6K1")) && back.ticked(at("u6dRKJwZ")) && back.wants(Wish::Host) && !back.wants(Wish::Prettier));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Every mod of the sets says what it does.
    #[test]
    fn every_mod_is_told() {
        crate::i18n::set("ru");
        for p in &PICKS {
            assert!(p.job().len() > 10, "{}", p.title);
        }
    }

    /// Real network: each mod of the sets is on Modrinth under this id and this name.
    #[test]
    #[ignore]
    fn the_sets_are_on_modrinth() {
        let plain = |s: &str| s.to_lowercase().replace(['\'', ' ', '-'], "");
        for p in &PICKS {
            let page = net::modrinth::project_page(p.project).unwrap_or_else(|e| panic!("{}: {e}", p.title));
            assert!(plain(&page.title).contains(&plain(p.title.trim_end_matches(" Reimagined"))), "{} is called {} now", p.title, page.title);
        }
        for (project, title, _, _) in OTHERS.iter().filter(|o| !o.0.is_empty()) {
            let page = net::modrinth::project_page(project).unwrap_or_else(|e| panic!("{title}: {e}"));
            assert!(plain(&page.title).contains(&plain(title)), "{title} is called {} now", page.title);
        }
        let f = facts("26.3").unwrap();
        assert_eq!(f.mc, "26.3");
        assert!(f.of("fabric", "").unwrap() > f.of("forge", "").unwrap(), "{f:?}");
    }

    /// Real network, temp folder: a first start with Fabric for the version shown, not the newest, as one batch (Iris
    /// and its shader pack switched on), then all of it undone at once: no installation, no version, no mods, Iris's settings gone.
    #[test]
    #[ignore]
    fn first_start_and_undo() {
        use crate::game::changes;
        use std::fs;
        let root = crate::testkit::temp("quiz-first");
        let profiles = serde_json::json!({"profiles": {"a1": {"name": "", "type": "latest-release", "lastVersionId": "latest-release", "lastUsed": "2026-11-13T15:29:27.964Z"}}, "version": 3});
        fs::write(root.join("launcher_profiles.json"), profiles.to_string()).unwrap();
        let before = fs::read(root.join("launcher_profiles.json")).unwrap();
        let shown = Profile { id: "26.3".into(), mc: "26.3".into(), ..Default::default() };
        let found = look("fabric", shown, true, "release", None).unwrap();
        assert!(found.new && found.api.is_some() && found.game.mc == "26.3", "{found:?}");
        let pictured = found.out.iter().filter(|(id, _)| found.icons.get(*id).is_some_and(|u| net::modrinth::on_cdn(u))).count();
        assert_eq!(pictured, found.out.len(), "every mod of the sets has its picture: {:?}", found.icons);
        let here = Here::default();
        let list = offers(&found, &here);
        let going: Vec<(&Pick, &State)> = list.iter().filter(|(p, s)| s.goes() && matches!(p.wish, Wish::Faster | Wish::Prettier)).map(|(p, s)| (*p, s)).collect();
        assert!(going.len() >= 5, "{list:?}");
        let g = found.game.clone();
        let mut steps = Vec::new();
        for f in &fixes(&found, &here, &going) {
            steps.extend(crate::apply::apply(f, &root, &g, "q1", &Default::default()).unwrap_or_else(|e| panic!("{f:?}: {e}")).steps);
        }
        changes::write_journal(&root, "q1", &steps);
        let (list, _) = crate::game::scan::profiles(&root);
        assert!(list.iter().any(|x| x.id == g.id), "the new version is there");
        assert!(fs::read_dir(root.join("mods")).unwrap().count() >= going.len());
        let iris = fs::read_to_string(root.join("config/iris.properties")).unwrap();
        assert!(iris.contains("enableShaders=true") && iris.contains("shaderPack=Complementary"), "{iris}");

        changes::restore(&root, &changes::batches(&root)[0].path, "q2").unwrap();
        assert_eq!(fs::read(root.join("launcher_profiles.json")).unwrap(), before, "the launcher's list as it was");
        assert!(crate::game::scan::profiles(&root).0.is_empty(), "no version left");
        assert_eq!(fs::read_dir(root.join("mods")).unwrap().count(), 0, "no mods left");
        assert!(!root.join("config/iris.properties").exists(), "Iris's settings were not there before");
        let _ = fs::remove_dir_all(&root);
    }
}
