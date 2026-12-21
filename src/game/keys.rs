//! Two actions on one key. `options.txt` keeps the key of every action, the game's and the mods' alike
//! (`key_<action>:<key>`). When two of them share a key, one press does both: a roll and the shaders reloaded
//! with one R. Found here, named as the game names them (its language files and the mods' own), and set apart on a
//! screen of their own (`keys_view.rs`): press the new key, and it is written the way the game writes it.
//!
//! Not every shared key gets in the way, and the window does not scare anyone with those. They are listed apart,
//! each with why it is fine:
//! - F3 combinations (`key.debug.*`) work only while F3 is held, so they share letters with everything by design;
//!   they are left out entirely;
//! - the game's actions for creative or spectator mode only (keeping a hotbar, the spectator's menu);
//! - a helper on Shift or Ctrl next to sneaking or sprinting: mods put "hold to see more" there on purpose
//!   (Jade's details, Carry On);
//! - two actions of one mod: its author put them there, and often one works in a menu, the other in the world;
//! - the game's own pair: F3 opens the debug screen and also starts the F3 combinations;
//! - an action no language file names: its mod is switched off or taken out. The game keeps its line in
//!   `options.txt` only until it saves the file again, without that mod.

use crate::game::config;
use crate::game::model::{Kind, Profile, Report};
use crate::game::options::{self, Screens};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// What the game writes for an action without a key.
pub const NONE: &str = "key.keyboard.unknown";

/// Actions of the game for creative or spectator mode only.
const SOMETIMES: [&str; 5] = ["key.saveToolbarActivator", "key.loadToolbarActivator", "key.spectatorOutlines", "key.spectatorHotbar", "key.toggleSpectatorShaderEffects"];

/// Actions the game itself puts on one key.
const DESIGN: [[&str; 2]; 1] = [["key.debug.overlay", "key.debug.modifier"]];

/// Shift and Ctrl: a mod's helper here is meant to be held while sneaking or sprinting.
const HELD: [&str; 4] = ["key.keyboard.left.shift", "key.keyboard.right.shift", "key.keyboard.left.control", "key.keyboard.right.control"];

/// Keys offered as free ones, the handiest first: letters away from W, A, S, D, then the rest of the keyboard.
const SUGGEST: [&str; 40] = [
    "key.keyboard.j", "key.keyboard.h", "key.keyboard.n", "key.keyboard.v", "key.keyboard.b", "key.keyboard.g", "key.keyboard.y", "key.keyboard.u", "key.keyboard.i",
    "key.keyboard.o", "key.keyboard.k", "key.keyboard.m", "key.keyboard.z", "key.keyboard.x", "key.keyboard.c", "key.keyboard.r", "key.keyboard.p", "key.keyboard.l",
    "key.keyboard.semicolon", "key.keyboard.apostrophe", "key.keyboard.comma", "key.keyboard.period", "key.keyboard.left.bracket", "key.keyboard.right.bracket",
    "key.keyboard.minus", "key.keyboard.equal", "key.keyboard.backslash", "key.keyboard.grave.accent", "key.keyboard.f7", "key.keyboard.f8", "key.keyboard.f9",
    "key.keyboard.f10", "key.keyboard.f12", "key.keyboard.keypad.0", "key.keyboard.keypad.1", "key.keyboard.keypad.2", "key.keyboard.keypad.3",
    "key.keyboard.home", "key.keyboard.end", "key.keyboard.insert",
];

/// The number pad. egui tells only its "+" from the main keys: Num 5 comes as 5, so the pad is offered by hand.
const KEYPAD: [&str; 13] = [
    "key.keyboard.keypad.0", "key.keyboard.keypad.1", "key.keyboard.keypad.2", "key.keyboard.keypad.3", "key.keyboard.keypad.4", "key.keyboard.keypad.5",
    "key.keyboard.keypad.6", "key.keyboard.keypad.7", "key.keyboard.keypad.8", "key.keyboard.keypad.9", "key.keyboard.keypad.subtract",
    "key.keyboard.keypad.divide", "key.keyboard.keypad.enter",
];

/// The key of the number pad that egui gives as this one (Num 5 as 5, the pad's Enter as Enter).
pub(super) fn keypad_twin(key: &str) -> Option<&'static str> {
    let k = key.strip_prefix("key.keyboard.")?;
    let pad = match k {
        "minus" => "subtract",
        "slash" => "divide",
        "enter" => "enter",
        d if d.len() == 1 && d.as_bytes()[0].is_ascii_digit() => d,
        _ => return None,
    };
    KEYPAD.iter().copied().find(|p| p.strip_prefix("key.keyboard.keypad.") == Some(pad))
}

/// An action's key, as `options.txt` has it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bind {
    pub action: String,   // its name in the language files: "key.jump", "iris.keybind.reload"
    pub key: String,      // "key.keyboard.r", "key.mouse.left"
    pub modifier: String, // Forge and NeoForge only: "SHIFT", "CONTROL" or "ALT" held with it; else empty
}

pub fn binds(text: &str) -> Vec<Bind> {
    options::entries(text)
        .filter_map(|(name, value)| {
            let action = name.strip_prefix("key_")?;
            let (key, modifier) = value.trim().split_once(':').unwrap_or((value.trim(), ""));
            let modifier = if modifier.eq_ignore_ascii_case("none") { "" } else { modifier };
            Some(Bind { action: action.to_string(), key: key.to_string(), modifier: modifier.to_ascii_uppercase() })
        })
        .collect()
}

fn bound(b: &Bind) -> bool {
    !b.key.is_empty() && b.key != NONE
}

/// F3 together with a key: only while F3 is held. F3 itself (`overlay`, `modifier`) is an ordinary key.
fn combo(action: &str) -> bool {
    action.strip_prefix("key.debug.").is_some_and(|a| a != "overlay" && a != "modifier")
}

/// Whose an action is.
#[derive(Clone, Debug, PartialEq)]
pub enum Whose {
    Game,
    Mod { name: String, file: PathBuf },
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Named {
    pub name: Option<String>, // as its language file says it; None: none says it
    pub whose: Whose,
}

/// The names worked out so far: kept while the mods, the game and the language stay the same.
#[derive(Clone, Default)]
pub struct Words {
    actions: HashMap<String, Named>,
    keys: HashMap<String, String>, // "key.keyboard.space" -> "Пробел"; empty: the game names it by its letter
}

impl Words {
    /// What still holds after the mods changed: the game's names, and those of mods whose jar is still here.
    /// Actions nobody named are looked for again: a new mod may name them.
    pub fn kept(&self, jars: &[Jar]) -> Words {
        let here: HashSet<&Path> = jars.iter().map(|j| j.path.as_path()).collect();
        let still = |n: &Named| match &n.whose {
            Whose::Game => true,
            Whose::Mod { file, .. } => here.contains(file.as_path()),
            Whose::Unknown => false,
        };
        Words { actions: self.actions.iter().filter(|(_, n)| still(n)).map(|(a, n)| (a.clone(), n.clone())).collect(), keys: self.keys.clone() }
    }
}

/// Why keys shared are fine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Calm {
    Game,      // the game's own pair
    Sometimes, // one of them only in creative or spectator mode
    Held,      // a helper held while sneaking or sprinting
    OneMod,    // both of one mod
    Gone,      // one of them is of a mod not here (switched off or taken out)
}

/// Several actions on one key. `calm`: None when they get in each other's way.
#[derive(Clone, Debug)]
pub struct Clash {
    pub key: String,
    pub modifier: String,
    pub actions: Vec<String>,
    pub calm: Option<Calm>,
}

/// What a look at the keys found.
#[derive(Default)]
pub struct Found {
    pub binds: Vec<Bind>,
    pub words: Words,
    pub clashes: Vec<Clash>,
}

/// A mod's jar, as far as naming its actions needs it.
pub struct Jar {
    path: PathBuf,
    name: String,
    spaces: Vec<String>, // its id and the folders under assets/: an action's name often has one of them
}

/// The mods switched on: theirs are the actions in `options.txt` besides the game's.
pub fn jars(r: &Report) -> Vec<Jar> {
    let common = ["minecraft", "c", "fabric", "forge", "neoforge", "common", "realms"];
    r.items
        .iter()
        .filter(|it| it.kind == Kind::Mod && it.enabled)
        .map(|it| {
            let mut spaces: Vec<String> = it.local.content.iter().chain([&it.local.id]).map(|s| s.to_lowercase()).filter(|s| !s.is_empty() && !common.contains(&s.as_str())).collect();
            spaces.sort();
            spaces.dedup();
            Jar { path: it.path.clone(), name: it.name().to_string(), spaces }
        })
        .collect()
}

/// Reads the keys and names what is on them. Off the window's thread: the names come from language files in jars.
/// `words`: the names known from the last look, worked out again only for what is new.
pub fn look(root: &Path, p: &Profile, jars: &[Jar], code: &str, text: &str, mut words: Words) -> Found {
    let binds = binds(text);
    let mut actions: Vec<String> = binds.iter().filter(|b| bound(b) && !combo(&b.action) && !words.actions.contains_key(&b.action)).map(|b| b.action.clone()).collect();
    actions.sort();
    actions.dedup();
    let mut keys: Vec<String> = binds.iter().filter(|b| bound(b)).map(|b| b.key.clone()).chain(SUGGEST.iter().chain(&KEYPAD).map(|k| k.to_string())).chain(["key.mouse".into()]).collect();
    keys.retain(|k| !words.keys.contains_key(k));
    keys.sort();
    keys.dedup();
    if !actions.is_empty() || !keys.is_empty() {
        let (own, en) = vanilla(root, p, code);
        let game = |k: &str| own.get(k).or_else(|| en.get(k)).map(|s| config::strip_codes(s));
        for k in keys {
            let name = game(&k).unwrap_or_default();
            words.keys.insert(k, name);
        }
        let mut rest = Vec::new();
        for a in actions {
            match game(&a) {
                Some(name) => {
                    words.actions.insert(a, Named { name: Some(name), whose: Whose::Game });
                }
                None => rest.push(a),
            }
        }
        let mut found = in_mods(jars, &rest, code);
        for a in rest {
            // Without the game's own words (a game the launcher keeps elsewhere), the game's actions are told by
            // their look: "key.jump", "key.hotbar.1".
            let whose = if en.is_empty() && looks_vanilla(&a) { Whose::Game } else { Whose::Unknown };
            let named = found.remove(&a).unwrap_or(Named { name: None, whose });
            words.actions.insert(a, named);
        }
    }
    let clashes = clashes(&binds, &words);
    Found { binds, words, clashes }
}

fn looks_vanilla(a: &str) -> bool {
    a.strip_prefix("key.").is_some_and(|r| !r.contains('.') || r.starts_with("hotbar.") || r.starts_with("debug."))
}

/// The game's language file for `code` and its English one (`crate::game::jar::game_lang`).
fn vanilla(root: &Path, p: &Profile, code: &str) -> (HashMap<String, String>, HashMap<String, String>) {
    let read = |code: &str| crate::game::jar::game_lang(root, p, code).map(|b| crate::game::jar::lang_map(&b)).unwrap_or_default();
    let own = if code == "en_us" { HashMap::new() } else { read(code) };
    (own, read("en_us"))
}

/// Does an action's name have one of a mod's namespaces in it ("key.toms_storage.open_terminal", "gui.xaero_…")?
fn hinted(action: &str, spaces: &[String]) -> bool {
    let a = action.to_lowercase();
    let near = |part: &str| part.len() >= 4 && spaces.iter().any(|s| s == part || (s.len() >= 4 && (s.starts_with(part) || part.starts_with(s.as_str()))));
    a.split('.').any(|seg| spaces.iter().any(|s| s == seg) || near(seg) || seg.split('_').any(near))
}

/// Names of mods' actions from their own language files: the window's language, else English. The jar whose
/// English file names an action is the mod it belongs to (a translation pack names others' actions only in other
/// languages). Jars whose namespaces show in the actions' names are opened first, the others only while some
/// action is still not found.
fn in_mods(jars: &[Jar], wanted: &[String], code: &str) -> HashMap<String, Named> {
    let mut owner: HashMap<&str, (usize, String)> = HashMap::new();
    let mut own: HashMap<&str, String> = HashMap::new();
    let mut order: Vec<usize> = (0..jars.len()).collect();
    order.sort_by_key(|&i| !wanted.iter().any(|a| hinted(a, &jars[i].spaces)));
    let langs: Vec<&str> = if code == "en_us" { vec!["en_us"] } else { vec!["en_us", code] };
    for i in order {
        if wanted.iter().all(|a| owner.contains_key(a.as_str())) {
            break;
        }
        let Some(mut z) = crate::game::jar::open_jar(&jars[i].path) else { continue };
        for &l in &langs {
            let words = crate::game::jar::jar_lang(&mut z, l);
            for a in wanted {
                let Some(v) = words.get(a) else { continue };
                if l == "en_us" {
                    owner.entry(a.as_str()).or_insert_with(|| (i, config::strip_codes(v)));
                } else {
                    own.entry(a.as_str()).or_insert_with(|| config::strip_codes(v));
                }
            }
        }
    }
    owner
        .into_iter()
        .map(|(a, (i, en))| {
            let name = own.remove(a).unwrap_or(en);
            (a.to_string(), Named { name: Some(name), whose: Whose::Mod { name: jars[i].name.clone(), file: jars[i].path.clone() } })
        })
        .collect()
}

/// Who an action belongs to, to tell one mod from two.
fn source(words: &Words, action: &str) -> String {
    match words.actions.get(action).map(|n| &n.whose) {
        Some(Whose::Game) => "minecraft".into(),
        Some(Whose::Mod { file, .. }) => file.to_string_lossy().into_owned(),
        _ => action.to_string(),
    }
}

fn is_game(words: &Words, action: &str) -> bool {
    matches!(words.actions.get(action).map(|n| &n.whose), Some(Whose::Game))
}

/// Groups the actions on one key (and modifier). F3 combinations are left out. Those that get in each other's
/// way come first, each group in the file's order.
pub fn clashes(binds: &[Bind], words: &Words) -> Vec<Clash> {
    let mut groups: Vec<Clash> = Vec::new();
    for b in binds.iter().filter(|b| bound(b) && !combo(&b.action)) {
        match groups.iter_mut().find(|g| g.key == b.key && g.modifier == b.modifier) {
            Some(g) if g.actions.contains(&b.action) => {} // the same line twice in the file
            Some(g) => g.actions.push(b.action.clone()),
            None => groups.push(Clash { key: b.key.clone(), modifier: b.modifier.clone(), actions: vec![b.action.clone()], calm: None }),
        }
    }
    groups.retain(|g| g.actions.len() > 1);
    for g in &mut groups {
        g.calm = judge(&g.key, &g.actions, words);
    }
    groups.sort_by_key(|g| g.calm.is_some());
    groups
}

/// Do these actions on this key get in each other's way? None: they do; else why not.
fn judge(key: &str, actions: &[String], words: &Words) -> Option<Calm> {
    let mut calm = None;
    let mut busy: Vec<&str> = actions.iter().map(String::as_str).filter(|a| !SOMETIMES.contains(a)).collect();
    if busy.len() < actions.len() {
        calm = Some(Calm::Sometimes);
    }
    let before = busy.len();
    busy.retain(|a| !matches!(words.actions.get(*a).map(|n| &n.whose), Some(Whose::Unknown)));
    if busy.len() < before {
        calm = Some(Calm::Gone);
    }
    if HELD.contains(&key) && busy.iter().any(|a| *a == "key.sneak" || *a == "key.sprint") {
        let before = busy.len();
        busy.retain(|a| is_game(words, a));
        if busy.len() < before {
            calm = Some(Calm::Held);
        }
    }
    let game: Vec<&str> = busy.iter().copied().filter(|a| is_game(words, a)).collect();
    let design = game.len() == 2 && DESIGN.iter().any(|d| d.iter().all(|x| game.contains(x)));
    if game.len() > 1 && !design {
        return None; // two of the game's own: the game marks them red too
    }
    let mut sources: Vec<String> = busy.iter().map(|a| source(words, a)).collect();
    sources.sort();
    sources.dedup();
    if sources.len() > 1 {
        return None;
    }
    Some(calm.unwrap_or(if game.is_empty() { Calm::OneMod } else { Calm::Game }))
}

impl Found {
    /// The ones that get in each other's way.
    pub fn real(&self) -> impl Iterator<Item = &Clash> {
        self.clashes.iter().filter(|c| c.calm.is_none())
    }

    /// An action as the game shows it; without a name anywhere, its own name made readable.
    pub fn name(&self, action: &str) -> String {
        self.words.actions.get(action).and_then(|n| n.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| {
            let last = action.rsplit('.').next().unwrap_or(action);
            config::readable(last)
        })
    }

    pub fn whose(&self, action: &str) -> Whose {
        self.words.actions.get(action).map_or(Whose::Unknown, |n| n.whose.clone())
    }

    /// A key as the game names it: from its language file, else as it is written on the key.
    pub fn key_name(&self, key: &str, modifier: &str) -> String {
        let named = self.words.keys.get(key).filter(|n| !n.is_empty()).cloned();
        let base = named.unwrap_or_else(|| {
            if let Some(n) = key.strip_prefix("key.mouse.") {
                match self.words.keys.get("key.mouse").filter(|f| f.contains('%')) {
                    Some(f) => f.replace("%1$s", n).replace("%s", n),
                    None => t!("keys-mouse", n = n),
                }
            } else {
                key.strip_prefix("key.keyboard.").unwrap_or(key).to_uppercase()
            }
        });
        match modifier {
            "" => base,
            m => t!("keys-with", modifier = modifier_name(m), key = base),
        }
    }

    /// The actions on a key, F3 combinations left out.
    pub fn users(&self, key: &str, modifier: &str) -> Vec<&str> {
        self.binds.iter().filter(|b| bound(b) && !combo(&b.action) && b.key == key && b.modifier == modifier).map(|b| b.action.as_str()).collect()
    }

    pub fn key_of(&self, action: &str) -> Option<&Bind> {
        self.binds.iter().find(|b| b.action == action)
    }

    /// Keys no action has (F3 combinations do not count: they need F3 held).
    pub fn free(&self, n: usize) -> Vec<&'static str> {
        let taken: HashSet<&str> = self.binds.iter().filter(|b| bound(b) && !combo(&b.action) && b.modifier.is_empty()).map(|b| b.key.as_str()).collect();
        SUGGEST.iter().copied().filter(|k| !taken.contains(k)).take(n).collect()
    }
}

fn modifier_name(m: &str) -> &str {
    match m {
        "CONTROL" => "Ctrl",
        "SHIFT" => "Shift",
        "ALT" => "Alt",
        other => other,
    }
}

// ---------- the first page ----------

/// The card on the first page: (title, line, button). None while no keys get in each other's way.
pub fn home_card(s: &Screens) -> Option<(String, String, String)> {
    let f = &s.seen.as_ref()?.keys;
    let first = f.real().next()?;
    let n = f.real().count();
    let text = t!("keys-home.text", key = f.key_name(&first.key, &first.modifier), first = f.name(&first.actions[0]), second = f.name(&first.actions[1]));
    Some((t!("keys-home", n = n), text, t!("keys-home.button")))
}

/// The card in «Ещё»: (name, line).
pub fn tile() -> (String, String) {
    (t!("keys-tile"), t!("keys-tile.text"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mod switched off keeps its key in `options.txt` until the game saves the file again: nobody names that
    /// action now, and its key shared with another mod is no trouble.
    #[test]
    fn a_mod_switched_off_is_no_trouble() {
        let text = "key_iris.keybind.reload:key.keyboard.r\nkey_keybinds.combat_roll.roll:key.keyboard.r\n";
        let mut words = Words::default();
        words.actions.insert("iris.keybind.reload".into(), Named { name: None, whose: Whose::Mod { name: "Iris".into(), file: "iris.jar".into() } });
        words.actions.insert("keybinds.combat_roll.roll".into(), Named { name: None, whose: Whose::Unknown });
        let found = clashes(&binds(text), &words);
        assert_eq!(found.iter().map(|c| c.calm).collect::<Vec<_>>(), [Some(Calm::Gone)]);
        // Mods changed: the names of those still here stay, the rest is looked for again.
        let jars = [Jar { path: "iris.jar".into(), name: "Iris".into(), spaces: vec![] }];
        let kept = words.kept(&jars);
        assert!(kept.actions.contains_key("iris.keybind.reload") && !kept.actions.contains_key("keybinds.combat_roll.roll"));
        assert!(words.kept(&[]).actions.is_empty());
    }

    /// egui gives Num 5 as 5: the number pad's own key is offered next to it.
    #[test]
    fn number_pad() {
        assert_eq!(keypad_twin("key.keyboard.5"), Some("key.keyboard.keypad.5"));
        assert_eq!(keypad_twin("key.keyboard.minus"), Some("key.keyboard.keypad.subtract"));
        assert_eq!(keypad_twin("key.keyboard.slash"), Some("key.keyboard.keypad.divide"));
        assert_eq!(keypad_twin("key.keyboard.enter"), Some("key.keyboard.keypad.enter"));
        assert_eq!(keypad_twin("key.keyboard.j"), None);
        assert_eq!(keypad_twin("key.keyboard.f5"), None);
    }

    fn named(list: &[(&str, Whose)]) -> Words {
        let mut w = Words::default();
        for (a, whose) in list {
            w.actions.insert(a.to_string(), Named { name: None, whose: whose.clone() });
        }
        w
    }

    fn of(file: &str) -> Whose {
        Whose::Mod { name: file.into(), file: PathBuf::from(file) }
    }

    /// A real case: what gets in the way is shown, what is fine by design is not.
    #[test]
    fn what_gets_in_the_way() {
        let text = "\
key_key.sneak:key.keyboard.left.shift\r\nkey_key.carry.desc:key.keyboard.left.shift\r\nkey_key.jade.show_details:key.keyboard.left.shift\r\n\
key_iris.keybind.reload:key.keyboard.r\r\nkey_keybinds.combat_roll.roll:key.keyboard.r\r\n\
key_key.debug.overlay:key.keyboard.f3\r\nkey_key.debug.modifier:key.keyboard.f3\r\n\
key_key.debug.showHitboxes:key.keyboard.b\r\nkey_key.toms_storage.open_terminal:key.keyboard.b\r\n\
key_key.saveToolbarActivator:key.keyboard.c\r\nkey_zoomify.key.zoom:key.keyboard.c\r\n\
key_gui.xaero_zoom_in:key.keyboard.unknown\r\nkey_gui.xaero_zoom_out:key.keyboard.unknown\r\n\
key_key.journeymap.a:key.keyboard.j\r\nkey_key.journeymap.b:key.keyboard.j\r\n\
key_key.jump:key.keyboard.space\r\nkey_key.attack:key.keyboard.space\r\n\
key_key.sprint:key.keyboard.left.alt\r\nkey_key.spell.bypass:key.keyboard.left.alt\r\n\
key_forge.a:key.keyboard.k:SHIFT\r\nkey_forge.b:key.keyboard.k\r\nkey_key.jade.show_details:key.keyboard.left.shift\r\n";
        let words = named(&[
            ("key.sneak", Whose::Game),
            ("key.jump", Whose::Game),
            ("key.attack", Whose::Game),
            ("key.sprint", Whose::Game),
            ("key.debug.overlay", Whose::Game),
            ("key.debug.modifier", Whose::Game),
            ("key.saveToolbarActivator", Whose::Game),
            ("key.carry.desc", of("carryon.jar")),
            ("key.jade.show_details", of("jade.jar")),
            ("iris.keybind.reload", of("iris.jar")),
            ("keybinds.combat_roll.roll", of("roll.jar")),
            ("key.toms_storage.open_terminal", of("toms.jar")),
            ("zoomify.key.zoom", of("zoomify.jar")),
            ("key.journeymap.a", of("journeymap.jar")),
            ("key.journeymap.b", of("journeymap.jar")),
            ("key.spell.bypass", of("spell.jar")),
        ]);
        let found = clashes(&binds(text), &words);
        let calm = |key: &str| found.iter().find(|c| c.key == key).map(|c| c.calm);
        assert_eq!(calm("key.keyboard.r"), Some(None), "a mod with another mod");
        assert_eq!(calm("key.keyboard.space"), Some(None), "two of the game's own");
        assert_eq!(calm("key.keyboard.left.alt"), Some(None), "Alt is no sneak or sprint key: the game's sprint moved there and a mod");
        assert_eq!(calm("key.keyboard.left.shift"), Some(Some(Calm::Held)));
        assert_eq!(found.iter().find(|c| c.key == "key.keyboard.left.shift").unwrap().actions.len(), 3, "a line twice counts once");
        assert_eq!(calm("key.keyboard.f3"), Some(Some(Calm::Game)));
        assert_eq!(calm("key.keyboard.c"), Some(Some(Calm::Sometimes)));
        assert_eq!(calm("key.keyboard.j"), Some(Some(Calm::OneMod)));
        assert_eq!(calm("key.keyboard.b"), None, "F3+B needs F3 held");
        assert_eq!(calm("key.keyboard.unknown"), None, "actions without a key share nothing");
        assert_eq!(calm("key.keyboard.k"), None, "K and Shift+K are two keys on Forge");
        assert!(found.iter().take_while(|c| c.calm.is_none()).count() == 3 && found[3..].iter().all(|c| c.calm.is_some()), "what gets in the way comes first");
    }

    /// Names come from the game's files (English in its jar, Russian in the launcher's asset store) and from the
    /// mods' jars; a translation pack does not make another mod's action its own.
    #[test]
    fn names_from_language_files() {
        let root = crate::testkit::temp("keys");
        let v = root.join("versions/26.3");
        std::fs::create_dir_all(&v).unwrap();
        std::fs::create_dir_all(root.join("mods")).unwrap();
        crate::testkit::zip(&v.join("26.3.jar"), &[("assets/minecraft/lang/en_us.json", r#"{"key.jump": "Jump", "key.keyboard.space": "Space", "key.mouse": "Button %1$s"}"#)]);
        std::fs::write(v.join("26.3.json"), r#"{"assetIndex": {"id": "34"}}"#).unwrap();
        std::fs::create_dir_all(root.join("assets/indexes")).unwrap();
        let hash = "ab12cd34ef";
        std::fs::write(root.join("assets/indexes/34.json"), format!(r#"{{"objects": {{"minecraft/lang/ru_ru.json": {{"hash": "{hash}", "size": 1}}}}}}"#)).unwrap();
        std::fs::create_dir_all(root.join("assets/objects/ab")).unwrap();
        std::fs::write(root.join("assets/objects/ab").join(hash), r#"{"key.jump": "Прыжок", "key.keyboard.space": "Пробел"}"#).unwrap();
        crate::testkit::zip(&root.join("mods/iris.jar"), &[
            ("assets/iris/lang/en_us.json", "// comments happen\n{\"iris.keybind.reload\": \"Reload Shaders\", 'iris.keybind.zoom': \"Zoom\",}"),
            ("assets/iris/lang/ru_ru.json", r#"{"iris.keybind.reload": "§eПерезагрузить шейдеры"}"#),
        ]);
        crate::testkit::zip(&root.join("mods/russian.jar"), &[("assets/roll/lang/ru_ru.json", r#"{"keybinds.combat_roll.roll": "Кувырок"}"#)]);
        // A raw line break inside a text: the game takes it, so do we.
        crate::testkit::zip(&root.join("mods/roll.jar"), &[("assets/combat_roll/lang/en_us.json", "{\"keybinds.combat_roll.roll\": \"Roll\", \"combat_roll.tip\": \"Two\nlines\"}")]);
        let jars = vec![
            Jar { path: root.join("mods/russian.jar"), name: "Translations".into(), spaces: vec!["roll".into()] },
            Jar { path: root.join("mods/iris.jar"), name: "Iris".into(), spaces: vec!["iris".into()] },
            Jar { path: root.join("mods/roll.jar"), name: "Combat Roll".into(), spaces: vec!["combat_roll".into()] },
        ];
        let p = Profile { mc: "26.3".into(), ..Default::default() };
        let text = "key_key.jump:key.keyboard.space\nkey_iris.keybind.reload:key.keyboard.r\nkey_keybinds.combat_roll.roll:key.keyboard.r\nkey_iris.keybind.zoom:key.mouse.4\nkey_some.thing.else:key.keyboard.y\n";
        let f = look(&root, &p, &jars, "ru_ru", text, Words::default());
        assert_eq!(f.name("key.jump"), "Прыжок");
        assert_eq!(f.whose("key.jump"), Whose::Game);
        assert_eq!(f.name("iris.keybind.reload"), "Перезагрузить шейдеры");
        assert_eq!(f.name("iris.keybind.zoom"), "Zoom", "English where the mod has no Russian");
        assert_eq!(f.name("keybinds.combat_roll.roll"), "Кувырок");
        assert_eq!(f.whose("keybinds.combat_roll.roll"), Whose::Mod { name: "Combat Roll".into(), file: root.join("mods/roll.jar") });
        assert_eq!((f.name("some.thing.else"), f.whose("some.thing.else")), ("Else".to_string(), Whose::Unknown));
        assert_eq!([f.key_name("key.keyboard.space", ""), f.key_name("key.keyboard.r", ""), f.key_name("key.mouse.4", ""), f.key_name("key.keyboard.f6", "")], ["Пробел", "R", "Button 4", "F6"]);
        assert_eq!(f.real().count(), 1);
        assert!(!f.free(3).contains(&"key.keyboard.y") && f.free(3).len() == 3);
        // The names known are kept: a second look opens no jar for them.
        let again = look(&root, &p, &[], "ru_ru", text, f.words.clone());
        assert_eq!(again.name("iris.keybind.reload"), "Перезагрузить шейдеры");
        let _ = std::fs::remove_dir_all(&root);
    }
}
