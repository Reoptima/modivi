//! The game's own settings file, `options.txt`: a `name:value` a line. Read here for the keys (`keys.rs`) and for
//! "the game is slow" (`speed.rs`), and changed the way the game itself would change it: only the lines that
//! change are touched, every other line and the line endings stay as they were.
//!
//! A change is an ordinary change of Modivi (`Fix::Options`): the file as it was goes to the backup with the
//! journal, the history puts it back, and nothing is written while the game is open (`App::run`). The game
//! writes this file itself, so a change made under it would be lost anyway. The change carries only the values,
//! and the file is read when it is made: whatever the game wrote while Modivi waited for it to close stays.
//!
//! Also here: the state of the two screens, one field of `App`, and what the window does with them.

use crate::game::keys;
use crate::game::keys_view::Keys;
use crate::apply::Fix;
use crate::game::model::{Kind, Report};
use crate::game::speed::{self, Speed};
use crate::{App, Msg as AppMsg};
use eframe::egui;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

pub fn path(root: &Path) -> PathBuf {
    root.join("options.txt")
}

/// The file's text. None when there is none (the game was never started) or when it is not UTF-8: then a
/// change would spoil the letters it has.
pub fn read(root: &Path) -> Option<String> {
    String::from_utf8(std::fs::read(path(root)).ok()?).ok()
}

/// Each `name:value` line, in the file's order. The name ends at the first colon: the value may have more
/// (a key with a modifier on Forge: `key.keyboard.j:SHIFT`).
pub fn entries(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines().filter_map(|l| l.split_once(':'))
}

/// One value, as it is written.
pub fn get<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    entries(text).find(|(n, _)| *n == name).map(|(_, v)| v)
}

/// The resource packs that are on, the lowest first; and those of them made for another game version, which the
/// player agreed to in the game's own window. Both are lists of ids: `["vanilla","file/Faithful.zip"]`.
pub const PACKS: &str = "resourcePacks";
pub const AGREED: &str = "incompatibleResourcePacks";

/// One of these two lists.
pub fn packs(text: &str, list: &str) -> Vec<String> {
    get(text, list).and_then(|v| serde_json::from_str(v).ok()).unwrap_or_default()
}

/// A number setting: `renderDistance:12`.
pub fn number(text: &str, name: &str) -> Option<i64> {
    get(text, name)?.trim().parse().ok()
}

/// The text with these values set. A line with one of these names gets the new value and keeps its own line
/// ending; a name not there yet is added at the end, with the line ending the file uses. All else stays byte
/// for byte.
pub fn with(text: &str, set: &[(&str, &str)]) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + 64);
    let mut done = vec![false; set.len()];
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\r', '\n']);
        let end = &line[body.len()..];
        let name = body.split_once(':').map(|(n, _)| n);
        match set.iter().position(|(n, _)| Some(*n) == name) {
            Some(k) => {
                out.push_str(&format!("{}:{}{end}", set[k].0, set[k].1));
                done[k] = true;
            }
            None => out.push_str(line),
        }
    }
    for ((n, v), _) in set.iter().zip(&done).filter(|(_, done)| !**done) {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push_str(eol);
        }
        out.push_str(&format!("{n}:{v}{eol}"));
    }
    out
}

/// The change as a fix: these values, set in the file as it is when the fix is made (`apply`).
pub fn change(set: &[(&str, &str)]) -> Fix {
    Fix::Options(set.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect())
}

/// Makes a `Fix::Options`: reads the file now and writes it with the values set, the old one to the backup.
/// Refused when there is no file, or it is not UTF-8: a change would spoil the letters it has.
pub fn apply(root: &Path, set: &[(String, String)], stamp: &str) -> Result<crate::apply::Done, String> {
    let text = read(root).ok_or_else(|| t!("options-cannot"))?;
    let set: Vec<(&str, &str)> = set.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
    let step = crate::game::changes::write(root, &path(root), with(&text, &set), stamp)?;
    Ok(crate::apply::Done { log: t!("net-wrote", file = "options.txt"), steps: vec![step], freed: 0 })
}

// ---------- the two screens ----------

/// Which of the two screens is open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    Keys,
    Speed,
}

/// What the screens about the game's own settings keep: which is open, what was last read, and their own state.
#[derive(Default)]
pub struct Screens {
    pub open: Option<Screen>,
    pub seen: Option<Seen>,
    looking: bool,
    pub keys: Keys,
    pub speed: Speed,
}

/// What a look at `options.txt` found, and for which state of the game folder.
pub struct Seen {
    sig: Sig,
    pub text: Option<String>,
    pub keys: keys::Found,
}

/// What the look depends on: the file, the mods (they name the actions) and the window's language.
#[derive(Clone, Debug, Default, PartialEq)]
struct Sig {
    file: Option<(u64, u64)>, // size, time
    mods: u64,
    lang: &'static str,
    game: String, // the game version: its language files name its own actions
}

impl Sig {
    fn of(root: &Path, r: &Report) -> Sig {
        let file = std::fs::metadata(path(root)).ok().map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64)));
        let mut h = DefaultHasher::new();
        for it in r.items.iter().filter(|it| it.kind == Kind::Mod && it.enabled) {
            (&it.file, it.local.size).hash(&mut h);
        }
        Sig { file, mods: h.finish(), lang: crate::i18n::game_code(), game: r.profile.mc.clone() }
    }

    /// The game's names worked out before still hold: the same game, the same language.
    fn same_game(&self, other: &Sig) -> bool {
        self.lang == other.lang && self.game == other.game
    }
}

/// What comes back from the background.
pub enum Msg {
    Seen(Seen),
    Offers(speed::Offers),
}

impl App {
    /// After each check: `options.txt` is read again when it, the mods or the language changed. Cheap when nothing
    /// did: only the file's size and time are looked at.
    pub(crate) fn options_scanned(&mut self) {
        let Some(r) = &self.report else { return };
        let sig = Sig::of(&self.root, r);
        if self.opts.looking || self.opts.seen.as_ref().is_some_and(|s| s.sig == sig) {
            return;
        }
        self.opts.looking = true;
        let jars = keys::jars(r);
        // Other mods: what the mods still here named stays, only the rest is looked for in the jars.
        let words = match self.opts.seen.as_ref().filter(|s| s.sig.same_game(&sig)) {
            Some(s) if s.sig.mods == sig.mods => s.keys.words.clone(),
            Some(s) => s.keys.words.kept(&jars),
            None => Default::default(),
        };
        let (root, p, code) = (self.root.clone(), r.profile.clone(), sig.lang);
        self.spawn(move || {
            let text = read(&root);
            let keys = keys::look(&root, &p, &jars, code, text.as_deref().unwrap_or(""), words);
            AppMsg::Options(Msg::Seen(Seen { sig, text, keys }))
        });
    }

    pub(crate) fn options_msg(&mut self, m: Msg) {
        match m {
            Msg::Seen(seen) => {
                self.opts.seen = Some(seen);
                self.opts.looking = false;
                self.options_scanned(); // something changed meanwhile: look again
            }
            Msg::Offers(o) => self.speed_offers(o),
        }
    }

    /// Opens one of the two screens over the page.
    pub(crate) fn open_options(&mut self, screen: Screen) {
        self.close_page();
        self.tune_leave();
        self.opts.open = Some(screen);
        self.page_in();
        self.options_scanned(); // the game may have changed the file since the last check
        if screen == Screen::Speed {
            self.setup.memory.forget(); // it may have been changed in the launcher since
            self.speed_open();
        }
    }

    pub(crate) fn close_options(&mut self) {
        self.opts.open = None;
        self.page_in();
    }

    /// The page that shows now comes in softly, as a new page does (see `App::content`).
    fn page_in(&self) {
        self.ctx.data_mut(|d| d.remove::<(u32, f64)>(egui::Id::unique("page-in")));
    }

    pub(crate) fn options_view(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        match self.opts.open {
            Some(Screen::Keys) => self.keys_view(ui, fixes),
            Some(Screen::Speed) => self.speed_view(ui, fixes),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_changed_lines_change() {
        let text = "version:5023\r\nrenderDistance:12\r\nsimulationDistance:12\r\nkey_key.jump:key.keyboard.space\r\nlang:ru_ru";
        let out = with(text, &[("renderDistance", "8"), ("key_key.jump", "key.keyboard.j"), ("narrator", "0")]);
        assert_eq!(out, "version:5023\r\nrenderDistance:8\r\nsimulationDistance:12\r\nkey_key.jump:key.keyboard.j\r\nlang:ru_ru\r\nnarrator:0\r\n");
        // Unix line endings stay, and a file that ends with its line ending gets no empty line.
        assert_eq!(with("a:1\nb:2\n", &[("b", "3"), ("c", "4")]), "a:1\nb:3\nc:4\n");
        // Nothing to change: the very same text.
        let odd = "x:1\r\n\r\n  spaced : y\nresourcePacks:[\"vanilla\",\"file/a:b.zip\"]\n";
        assert_eq!(with(odd, &[]), odd);
        assert_eq!(get(odd, "resourcePacks"), Some("[\"vanilla\",\"file/a:b.zip\"]"));
        assert_eq!(number("renderDistance:16\n", "renderDistance"), Some(16));
    }

    /// A change is written through the history: the file as it was comes back with the undo, byte for byte.
    #[test]
    fn written_and_undone() {
        let root = crate::testkit::temp("options");
        let before = "version:5023\r\nrenderDistance:16\r\nsimulationDistance:12\r\n";
        std::fs::write(path(&root), before).unwrap();
        let fix = change(&[("renderDistance", "8")]);
        let done = crate::apply::apply(&fix, &root, &Default::default(), "o1", &Default::default()).unwrap();
        crate::game::changes::write_journal(&root, "o1", &done.steps);
        assert_eq!(std::fs::read_to_string(path(&root)).unwrap(), "version:5023\r\nrenderDistance:8\r\nsimulationDistance:12\r\n");
        let batch = crate::game::changes::batches(&root)[0].path.clone();
        crate::game::changes::restore(&root, &batch, "o2").unwrap();
        assert_eq!(std::fs::read_to_string(path(&root)).unwrap(), before);
        // Not UTF-8: not changed at all.
        std::fs::write(path(&root), b"lastServer:\xff\n").unwrap();
        assert!(crate::apply::apply(&fix, &root, &Default::default(), "o3", &Default::default()).is_err());
        assert_eq!(std::fs::read(path(&root)).unwrap(), b"lastServer:\xff\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A change asked for while the game was open is made once it is closed: what the game wrote meanwhile stays.
    #[test]
    fn what_the_game_wrote_meanwhile_stays() {
        let root = crate::testkit::temp("options-meanwhile");
        std::fs::write(path(&root), "fov:0.0\nrenderDistance:16\n").unwrap();
        let fix = change(&[("renderDistance", "8")]);
        std::fs::write(path(&root), "fov:0.5\nrenderDistance:16\nkey_key.jump:key.keyboard.j\n").unwrap(); // the game, closing
        crate::apply::apply(&fix, &root, &Default::default(), "m1", &Default::default()).unwrap();
        assert_eq!(std::fs::read_to_string(path(&root)).unwrap(), "fov:0.5\nrenderDistance:8\nkey_key.jump:key.keyboard.j\n");
        let _ = std::fs::remove_dir_all(&root);
    }
}
