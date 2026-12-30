//! Modivi's own folders and its settings file (`settings.json`): what is kept for one game, and what for all.

use super::scan::{no_bom, read_json};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

// The keys of `settings.json`, and what each keeps.
/// Files the player called a library (true) or a mod (false): `{"<mark>": bool}` (`model::mark_key`).
const LIBRARY: &str = "library";
/// Which updates are offered: "release", "beta" or "alpha".
const CHANNEL: &str = "channel";
/// The window's language, a code; none: as the game and the system say.
pub const LANG: &str = "lang";
/// The window's size last time: `{"w", "h", "maximized"}`.
pub const WINDOW: &str = "window";
/// Another launcher's game shown last, its folder; none: not chosen yet; anything else: the official launcher's.
pub const GAME: &str = "game";
/// 1 once the tour opened by itself.
pub const TOUR: &str = "tour";
/// A separate, versioned resume point. Never reinterpret an older install's TOUR.
pub const LEARNING: &str = "learning_v2";
/// Whether an update window checks what the new versions would break.
pub const PRECHECK: &str = "precheck";
/// Whether the updates are counted ahead however much is to be read for it (`screens::ahead`); no key: up to 50 MB.
pub const PRECHECK_BIG: &str = "precheck_big";
/// «Загрузка по частям» (`net::auto`): false once the player turned it off; on, nothing is kept.
pub const PARTS: &str = "parts";
/// Whether Modivi looks for its own new version once a day; whether its betas count too (no key: they do not); and
/// when it last looked (unix seconds).
pub const UPDATE_AUTO: &str = "update_auto";
pub const UPDATE_BETAS: &str = "update_betas";
pub const UPDATE_CHECKED: &str = "update_checked";
/// The Modivi version whose article «Что нового» was shown.
pub const NEWS_SEEN: &str = "news_seen";
/// An AI app of the player's may ask Modivi about the game (`mcp`): true; anything else: it may not.
pub const AI_TOOLS: &str = "ai_tools";
/// The same may change the game by plans the player agrees to; and without asking the player each time.
pub const AI_DEEDS: &str = "ai_deeds";
pub const AI_ALONE: &str = "ai_alone";
/// Where Modivi's file lay when an AI app was connected to it.
pub const AI_EXE: &str = "ai_exe";
/// Digests of crash events hidden from Home, scoped to their installation.
pub const HIDDEN_CRASHES: &str = "hidden_crashes";
/// Whether the catalog hides the mods already installed.
pub const CATALOG_HIDE: &str = "catalog_hide";
/// «Подобрать моды»: the answers last given, and whether it may be offered when Modivi opens (`quiz::Answers`).
pub const QUIZ: &str = "quiz";
/// The note about supporting Modivi: `{"opened", "actions", "shown"}` (`support::Support`).
pub const SUPPORT: &str = "support";
/// The theme ("light", "dark"; none: as the system) and the text size (a step of `ui::TEXT_STEPS`; none: as the
/// system's text).
pub const THEME: &str = "theme";
pub const TEXT: &str = "text";
/// The playful touches of the window (`ui::motion`): `false` when switched off; no key means on.
pub const PLAYFUL: &str = "playful";
/// The winter look (`ui::festive`): `false` when switched off; no key means on.
pub const FESTIVE: &str = "festive";
/// Whether Modivi may offer itself for the Start menu (`place`): `false` once it was answered; no key: it may, one time.
pub const START_MENU: &str = "start_menu";
/// Which graphics card draws the window: "fast" or "light" (no key: as the system decides). `CARD_SEEN`: the one that did, or
/// "trying" while it is not known yet whether it can (`main`).
pub const CARD: &str = "card";
pub const CARD_SEEN: &str = "card_seen";
/// Which report of an error inside Modivi the player was told of (`own_crash`): when it was written, unix seconds.
pub const OWN_CRASH_TOLD: &str = "own_crash_told";
/// How the 3D view of a world's map shows the land (`world/view3d`): `{"side", "reach", "light", "moving"}`; no key: as
/// usual.
pub const MAP_3D: &str = "map_3d";
/// The numbers chosen for the picture of a world (`world/recap/numbers.rs`), for all worlds: `["time", "way"]`.
pub const RECAP_NUMBERS: &str = "recap_numbers";
/// The kinds of questions whose button does not wait (`ui::wait::Waits`): `{"copies", "space", "trim", "hints"}` true;
/// a kind not there waits.
pub const NO_WAIT: &str = "no_wait";
/// «Специальные возможности» (`access::Wish`): `{"contrast", "calm"}` "on" or "off" (none: as the system), and
/// `{"stay", "notices", "welcomed"}` true or false where they differ from the start.
pub const ACCESS: &str = "access";
/// «Свой сервер»: the servers' folders the player added, a list of paths (`own_server::saved`).
pub const OWN_SERVERS: &str = "own_servers";
/// A world's map: its colours and layers (`world::layers::Layers`); and whether the lists over it are open.
pub const WORLD_MAP: &str = "world_map";
pub const WORLD_LISTS: &str = "world_lists";
pub const WORLD_FAIR: &str = "world_fair"; // fair play on the world's map, by world: {"<world folder>": true}
/// The buttons that move the world's map and 3D view: true shown, false hidden, once the player chose (none: shown when
/// the player needs help to get about, `access::view::Access::needs`). The hint at the bottom of both: false once hidden.
pub const WORLD_MOVES: &str = "world_moves";
pub const WORLD_HINTS: &str = "world_hints";

/// The app's own folder inside the game folder: backups, caches, what it knows about the worlds.
pub fn home(root: &Path) -> PathBuf {
    root.join("modivi")
}

static MAIN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// The game folder Modivi was started with (the official launcher's, unless another was given).
pub fn set_main(root: &Path) {
    let _ = MAIN.set(root.to_path_buf());
}

/// The game folder Modivi was started with (`set_main`): the official launcher's, unless another was given.
pub fn main_root() -> PathBuf {
    MAIN.get().cloned().unwrap_or_default()
}

/// The games that are only looked at (`only_look`).
static LOOKED: std::sync::RwLock<Vec<PathBuf>> = std::sync::RwLock::new(Vec::new());

/// From now on nothing is written while the game in `root` is read, Modivi's own caches and copies too: for a Modivi
/// another program runs (`mcp`), beside the one with a window.
pub fn only_look(root: &Path) {
    LOOKED.write().unwrap_or_else(|e| e.into_inner()).push(root.to_path_buf());
}

pub fn looks(root: &Path) -> bool {
    LOOKED.read().unwrap_or_else(|e| e.into_inner()).iter().any(|r| r == root)
}

/// The app's folder for what is not about one game (the settings, the icon cache): in the folder it was started
/// with, also while another launcher's game is shown. Before that is set (tests), the game's own.
pub fn shared(root: &Path) -> PathBuf {
    home(MAIN.get().map_or(root, |m| m))
}

pub(crate) fn settings_path(root: &Path) -> PathBuf {
    shared(root).join("settings.json")
}

pub(crate) fn load_marks(root: &Path) -> HashMap<String, bool> {
    let j = read_json(&settings_path(root)).unwrap_or(Value::Null);
    j[LIBRARY].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.clone(), v.as_bool()?))).collect()
}

/// Puts a file of Modivi in the place of the old one, whole: written beside it (`tmp`), then renamed. A write cut short
/// (a full disk, a crash, the power gone) leaves the old one as it was: `fs::write` would have emptied it first. The bytes
/// are on the disk before the rename: after a power cut the new name could otherwise hold only zeros.
pub(crate) fn replace_by(tmp: &Path, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut f = fs::File::create_new(tmp)?; // never through a link, nor over what is there
    let wrote = f.write_all(bytes).and_then(|()| f.sync_all());
    drop(f);
    wrote.and_then(|()| fs::rename(tmp, path)).inspect_err(|_| {
        let _ = fs::remove_file(tmp);
    })
}

/// `replace_by` for the files Modivi keeps in its folder: what a cut write left beside it goes first, and a file held for a
/// moment by another program (an antivirus, a backup) is tried again.
pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_file_name(format!(".{}.part", super::changes::name(path)));
    let mut tries = 0;
    loop {
        let _ = fs::remove_file(&tmp);
        match replace_by(&tmp, path, bytes) {
            Err(e) if tries < 4 && (crate::os::held(&e) || e.kind() == std::io::ErrorKind::PermissionDenied) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => return other,
        }
    }
}

fn edit_settings(root: &Path, edit: impl FnOnce(&mut Value)) {
    // One at a time: two threads that read the same settings would each write them without the other's change.
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let path = settings_path(root);
    let mut j = match fs::read(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => serde_json::json!({}),
        Err(_) => return, // there, but not readable now: writing over it would lose every other setting
        Ok(b) => match serde_json::from_slice::<Value>(no_bom(&b)) {
            Ok(j) if j.is_object() => j,
            // Spoilt (cut off by a crash, edited by hand): kept aside, and the settings start anew.
            _ => {
                let _ = fs::copy(&path, path.with_file_name("settings.bad.json"));
                serde_json::json!({})
            }
        },
    };
    edit(&mut j);
    let _ = fs::create_dir_all(path.parent().unwrap_or(root));
    if let Ok(bytes) = serde_json::to_vec_pretty(&j) {
        let _ = write_whole(&path, &bytes);
    }
}

/// Saves "this is a library" (Some(true)), "this is a mod" (Some(false)), or "decide yourself" (None).
pub fn save_mark(root: &Path, key: &str, mark: Option<bool>) {
    edit_settings(root, |j| {
        if !j[LIBRARY].is_object() {
            j[LIBRARY] = serde_json::json!({});
        }
        match mark {
            Some(m) => j[LIBRARY][key] = m.into(),
            None => {
                j[LIBRARY].as_object_mut().map(|o| o.remove(key));
            }
        }
    });
}

/// Which updates to offer: "release" (default), "beta" (also betas) or "alpha" (everything).
pub fn load_channel(root: &Path) -> String {
    let j = read_json(&settings_path(root)).unwrap_or(Value::Null);
    j[CHANNEL].as_str().filter(|c| ["release", "beta", "alpha"].contains(c)).unwrap_or("release").to_string()
}

pub fn save_channel(root: &Path, channel: &str) {
    edit_settings(root, |j| j[CHANNEL] = channel.into());
}

/// The graphics card to ask for at this start: whether the fast one (`CARD`). It is marked till it has drawn the window
/// (`card_drew`); found still marked, it could not: it is asked for no more. Marked at every start, not only the first:
/// a new driver can break a card that drew yesterday, and Modivi would never open again.
pub fn card_to_ask(root: &Path) -> Option<bool> {
    let saved = |k: &str| setting(root, k).as_str().map(str::to_owned);
    let card = saved(CARD).filter(|c| c == "fast" || c == "light")?;
    if saved(CARD_SEEN).as_deref() == Some("trying") {
        card_failed(root);
        return None;
    }
    save_setting(root, CARD_SEEN, "trying".into());
    Some(card == "fast")
}

/// The card asked for could not draw the window: the system chooses again.
pub fn card_failed(root: &Path) {
    save_setting(root, CARD, Value::Null);
    save_setting(root, CARD_SEEN, Value::Null);
}

/// The card asked for drew the window: no mark any more.
pub fn card_drew(root: &Path) {
    if setting(root, CARD_SEEN).as_str() == Some("trying") {
        save_setting(root, CARD_SEEN, setting(root, CARD));
    }
}

/// Any other small setting (window size, tour seen), as JSON; null when not set.
pub fn setting(root: &Path, key: &str) -> Value {
    read_json::<Value>(&settings_path(root)).map_or(Value::Null, |j| j[key].clone())
}

pub fn save_setting(root: &Path, key: &str, value: Value) {
    edit_settings(root, |j| j[key] = value);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Settings saved from several threads at once: none is lost, and whoever reads the file meanwhile finds it whole.
    #[test]
    fn settings_are_never_cut() {
        let root = crate::testkit::temp("prefs-whole");
        save_setting(&root, "first", 1.into());
        let done = std::sync::atomic::AtomicBool::new(false);
        let cut = std::thread::scope(|s| {
            let reader = s.spawn(|| {
                let mut cut = 0;
                while !done.load(std::sync::atomic::Ordering::Relaxed) {
                    cut += fs::read(settings_path(&root)).is_ok_and(|b| serde_json::from_slice::<Value>(&b).is_err()) as u32;
                }
                cut
            });
            let writers: Vec<_> = (0..4).map(|t| (t, &root)).map(|(t, root)| s.spawn(move || (0..25).for_each(|i| save_setting(root, &format!("{t}-{i}"), i.into())))).collect();
            writers.into_iter().for_each(|w| w.join().unwrap());
            done.store(true, std::sync::atomic::Ordering::Relaxed);
            reader.join().unwrap()
        });
        assert_eq!(cut, 0, "read half-written");
        assert_eq!(setting(&root, "first"), 1);
        assert_eq!(read_json::<Value>(&settings_path(&root)).unwrap().as_object().unwrap().len(), 101, "every setting is there");
        assert!(!settings_path(&root).with_file_name("settings.bad.json").exists());
        assert_eq!(fs::read_dir(home(&root)).unwrap().count(), 1, "nothing left beside it");
        let _ = fs::remove_dir_all(&root);
    }

    /// A graphics card chosen is asked for; one that never drew a window is let go at the next start.
    #[test]
    fn a_card_that_cannot_draw() {
        let root = std::env::temp_dir().join(format!("modivi-test-card-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        assert_eq!(card_to_ask(&root), None, "nothing chosen");
        assert!(!settings_path(&root).exists(), "nor written");
        save_setting(&root, CARD, "fast".into());
        assert_eq!(card_to_ask(&root), Some(true));
        card_drew(&root);
        assert_eq!(card_to_ask(&root), Some(true), "it drew: asked for again");
        assert_eq!(card_to_ask(&root), None, "it drew before, and does not now");
        assert!(setting(&root, CARD).is_null() && setting(&root, CARD_SEEN).is_null());
        save_setting(&root, CARD, "fast".into());
        assert_eq!(card_to_ask(&root), Some(true));
        card_drew(&root);
        save_setting(&root, CARD, "light".into());
        assert_eq!(card_to_ask(&root), Some(false), "another one: not known yet");
        assert_eq!(card_to_ask(&root), None, "it did not draw");
        assert!(setting(&root, CARD).is_null() && setting(&root, CARD_SEEN).is_null());
        let _ = fs::remove_dir_all(&root);
    }
}
