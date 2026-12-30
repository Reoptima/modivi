//! The files, which mod each belongs to, broken ones, and copies of good ones.

use super::{Broken, Format, Why, format_of, read, told_by_text};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

/// A file's time and size.
type Stamp = (SystemTime, u64);

/// The files under `dir` (and in folders down to `depth` more) that `keep` wants, each with its time and size.
/// They come from the folder's listing, which on Windows costs nothing more than reading the folder: asking each
/// file would open it. A link is followed, as the game would.
fn listed(dir: &Path, depth: usize, keep: &dyn Fn(&Path, u64) -> bool, out: &mut Vec<(PathBuf, Stamp)>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        let m = if e.file_type().is_ok_and(|t| t.is_symlink()) { fs::metadata(&p) } else { e.metadata() };
        let Ok(m) = m else { continue };
        if m.is_dir() {
            if depth > 0 {
                listed(&p, depth - 1, keep, out);
            }
        } else if keep(&p, m.len())
            && let Ok(time) = m.modified()
        {
            out.push((p, (time, m.len())));
        }
    }
}

/// The files of the game that may be settings, by path from `config/` (those of a name that does not say it are told
/// by their text in `check`), with their times and sizes.
fn files(root: &Path) -> Vec<(PathBuf, Stamp)> {
    let mut out = Vec::new();
    listed(&root.join("config"), 4, &|p, len| (format_of(p).is_some() || told_by_text(p)) && len <= LIMIT, &mut out);
    out.sort();
    out
}

/// Bigger files are not settings someone changes by hand (they are data): left alone.
const LIMIT: u64 = 2 << 20;

/// Which mod a settings file belongs to, by its place in `mods` (each installed mod's id and name):
/// - the mod whose id begins its name or its folder's ("sodium-options.json", "easyanvils-client.toml"), or its folder's
///   and the next one's together ("xaero/minimap/client.cfg": xaerominimap), the longest id that fits;
/// - else the mod whose name's first letters are its first word: "vss-server-config.yaml" is Voxy Server Side's,
///   whose id is "lss".
pub fn owner(root: &Path, path: &Path, mods: &[(&str, &str)]) -> Option<usize> {
    let rel = path.strip_prefix(root.join("config")).ok()?;
    let parts: Vec<String> = rel.components().take(2).map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    let stem = |s: &str| s.split('.').next().unwrap_or(s).to_string();
    let norm = |s: &str| s.replace(['-', '_'], "");
    let first = stem(parts.first()?);
    let mut names = vec![norm(&first)];
    if let [dir, next] = &parts[..] {
        names.push(norm(&format!("{dir}{}", stem(next))));
    }
    let by_id = mods.iter().enumerate().filter(|(_, (id, _))| id.len() > 2 && names.iter().any(|n| n.starts_with(&norm(&id.to_lowercase())))).max_by_key(|(_, (id, _))| id.len());
    by_id.map(|(i, _)| i).or_else(|| {
        let word = first.split(['-', '_']).next()?;
        mods.iter().position(|(_, name)| initials(name).as_deref() == Some(word))
    })
}

/// "Voxy Server Side" -> "vss"; None for a name of fewer than three words, whose letters would fit too many files.
fn initials(name: &str) -> Option<String> {
    let letters: String = name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphanumeric())).flat_map(char::to_lowercase).collect();
    (letters.chars().count() >= 3).then_some(letters)
}

/// Where the last good copy of a settings file is kept: `modivi/config-good/<the same path>`.
pub fn good_copy(root: &Path, path: &Path) -> Option<PathBuf> {
    let rel = path.strip_prefix(root).ok()?;
    Some(good_dir(root).join(rel))
}

fn good_dir(root: &Path) -> PathBuf {
    crate::game::prefs::home(root).join("config-good")
}

type Checked = (PathBuf, Option<Broken>, Option<[u8; 20]>);

/// What `check` found of the files it keeps no copy of — no settings at all, or settings Modivi reads only as text —
/// with the time and size they had then, and whether they are listed: while both stay, such a file is not read
/// again. Kept while Modivi runs: the first check after a start reads these few small files once.
static KNOWN: Mutex<Option<HashMap<PathBuf, (Stamp, bool)>>> = Mutex::new(None);

/// Every settings file, and on which line it is broken, if it is: a mod reading a broken one often stops the
/// game from starting. Each file that reads well is copied to Modivi's folder when it changed since the last
/// copy, so a broken one can be put back as it was (all of them are about 1 MB). The copy takes the file's
/// time: a file with the same time and size as its copy read well then, and is not read again. Nor is a file of
/// no settings, or of settings read only as text, while its time and size stay (`KNOWN`).
pub fn check(root: &Path) -> Vec<Checked> {
    use sha1::{Digest, Sha1};
    let mut copies = Vec::new();
    listed(&good_dir(root).join("config"), usize::MAX, &|_, _| true, &mut copies);
    let copies: HashMap<PathBuf, Stamp> = copies.into_iter().collect();
    // Held through the check: two checks at once wait for each other, and neither loses what the other found.
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let known = known.get_or_insert_with(HashMap::new);
    let mut out = Vec::new();
    for (p, stamp) in files(root) {
        let Some(copy) = good_copy(root, &p) else { continue };
        // A copy is kept only of settings that read: the same time and size, and it is settings that read.
        if copies.get(&copy) == Some(&stamp) {
            out.push((p, None, None));
            continue;
        }
        if let Some(&(_, listed)) = known.get(&p).filter(|(s, _)| *s == stamp) {
            if listed {
                out.push((p, None, None));
            }
            continue;
        }
        let Ok(bytes) = fs::read(&p) else {
            // A known config that cannot be opened is still a place the player can retry.
            if format_of(&p).is_some() { out.push((p, None, None)); }
            continue;
        };
        let Ok(text) = std::str::from_utf8(&bytes) else {
            if format_of(&p).is_some() { out.push((p, None, None)); }
            continue;
        };
        // A file whose name does not say what it is, and whose text does not either, is no settings.
        let Some((format, settings)) = read(&p, text) else {
            known.insert(p, (stamp, false));
            continue;
        };
        // An empty TOML or properties file is fine (the mod fills it in); an empty JSON one is not.
        let empty = bytes.iter().all(|b| b.is_ascii_whitespace());
        match settings {
            _ if empty && format == Format::Json => out.push((p, Some(Broken { line: 1, what: Why::Empty }), Some(Sha1::digest(&bytes).into()))),
            Ok(_) if !empty && crate::game::prefs::looks(root) => out.push((p, None, None)),
            Ok(_) if !empty => {
                if let Some(dir) = copy.parent() {
                    let _ = fs::create_dir_all(dir);
                }
                if fs::write(&copy, &bytes).is_ok()
                    && let Ok(f) = fs::File::options().write(true).open(&copy)
                {
                    let _ = f.set_modified(stamp.0);
                }
                out.push((p, None, None));
            }
            Err(_) if format == Format::Json && own_format(text) => {
                known.insert(p.clone(), (stamp, true));
                out.push((p, None, None));
            }
            Err(b) if !empty && format.sure() => out.push((p, Some(b), Some(Sha1::digest(&bytes).into()))),
            // Empty, or read only as far as Modivi is sure of it: shown as text, not called broken.
            _ => {
                known.insert(p.clone(), (stamp, true));
                out.push((p, None, None));
            }
        }
    }
    out
}

/// A `.json` that is no JSON: a mod's own format under that name (SolLib's `version: 1.0`), or plain notes. JSON's
/// settings begin with a bracket. A bracket without its pair is one lost: that file was JSON.
fn own_format(text: &str) -> bool {
    let first = text.lines().map(|l| l.trim_start_matches('\u{feff}').trim()).find(|l| !l.is_empty() && !l.starts_with("//") && !l.starts_with("/*"));
    let count = |open: char, close: char| text.matches(open).count() == text.matches(close).count();
    first.is_some_and(|l| l.starts_with(char::is_alphabetic)) && count('{', '}') && count('[', ']')
}

/// The text of a file's last good copy, if there is one and it still reads well.
pub fn good_text(root: &Path, path: &Path) -> Option<String> {
    let text = fs::read_to_string(good_copy(root, path)?).ok()?;
    read(path, &text)?.1.ok()?;
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_files_and_good_copies() {
        let root = crate::testkit::temp("config");
        std::fs::create_dir_all(root.join("config/xaero")).unwrap();
        std::fs::write(root.join("config/good.json5"), "{ a: true }").unwrap();
        std::fs::write(root.join("config/xaero/fine.toml"), "x = 1\n").unwrap();
        let bad = |root: &Path| -> Vec<(String, usize)> {
            check(root).into_iter().filter_map(|(p, b, _)| Some((p.file_name()?.to_string_lossy().into_owned(), b?.line))).collect()
        };
        assert!(bad(&root).is_empty());
        assert!(good_copy(&root, &root.join("config/xaero/fine.toml")).unwrap().exists(), "a copy of a good file");
        std::fs::write(root.join("config/good.json5"), "{\n a: tr").unwrap();
        std::fs::write(root.join("config/empty.json"), "").unwrap();
        assert_eq!(bad(&root), [("empty.json".to_string(), 1), ("good.json5".to_string(), 2)]);
        assert_eq!(good_text(&root, &root.join("config/good.json5")).as_deref(), Some("{ a: true }"), "the copy from before it broke");
        assert_eq!(bad(&root).len(), 2, "still broken the next time");
        assert_eq!(good_text(&root, &root.join("config/good.json5")).as_deref(), Some("{ a: true }"), "a broken file never replaces the good copy");
        // A broken file that comes back with an older time (from a backup) is still seen.
        std::fs::write(root.join("config/good.json5"), "{ a: false }").unwrap();
        assert_eq!(bad(&root).len(), 1);
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        std::fs::write(root.join("config/good.json5"), "{ a: fals").unwrap();
        std::fs::File::options().write(true).open(root.join("config/good.json5")).unwrap().set_modified(old).unwrap();
        assert_eq!(bad(&root).len(), 2);
        let mods = [("xaero", "Xaero"), ("good", "Good"), ("goo", "Goo")];
        assert_eq!(owner(&root, &root.join("config/xaero/fine.toml"), &mods), Some(0));
        assert_eq!(owner(&root, &root.join("config/good.json5"), &mods), Some(1), "the longest id that fits");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Which mod a settings file belongs to: by id, by two folders together, by the first letters of the mod's name.
    #[test]
    fn whose_settings() {
        let root = Path::new("/game");
        let mods = [("lss", "Voxy Server Side"), ("xaerominimap", "Xaero's Minimap"), ("xaeroworldmap", "Xaero's World Map"), ("sodium", "Sodium"), ("sodium-extra", "Sodium Extra")];
        let of = |p: &str| owner(root, &root.join("config").join(p), &mods);
        assert_eq!(of("vss-server-config.yaml"), Some(0), "the first letters of its name");
        assert_eq!(of("lss-client-config.yaml"), Some(0));
        assert_eq!(of("xaero/minimap/profiles/default.cfg"), Some(1));
        assert_eq!(of("xaero/world-map/client.cfg"), Some(2));
        assert_eq!(of("sodium-options.json"), Some(3));
        assert_eq!(of("sodium-extra.properties"), Some(4), "the longest id");
        assert_eq!(of("vssx.json"), None, "the letters are a whole word");
        assert_eq!(of("other.json"), None);
    }

    /// In the check, a file of a kind told by its text is never called broken, and no settings are not listed.
    #[test]
    fn check_tells_by_text() {
        let root = crate::testkit::temp("config-told");
        std::fs::create_dir_all(root.join("config/somemod")).unwrap();
        let w = |p: &str, t: &str| std::fs::write(root.join("config").join(p), t).unwrap();
        w("lanterns.cfg", include_str!("../../../data/test/made-up-old-forge.cfg"));
        w("somemod/tweaks.txt", include_str!("../../../data/test/made-up-tweaks.txt"));
        w("server.conf", include_str!("../../../data/test/made-up-server.conf"));
        w("gates.snbt", "# Default: 1\n{\n\ta: \n}\n"); // does not read: still not broken
        w("hud.txt", "module;id=somemod:map;x=0;\n");
        w("slots.txt", "0\n4\n");
        w("shader.spv", "\u{3}\u{2}#\u{7}");
        let listed = |root: &Path| -> Vec<(String, bool)> {
            check(root).into_iter().map(|(p, b, _)| (p.strip_prefix(root.join("config")).unwrap().to_string_lossy().replace('\\', "/"), b.is_some())).collect()
        };
        let want = [("gates.snbt", false), ("lanterns.cfg", false), ("server.conf", false), ("somemod/tweaks.txt", false)].map(|(p, b)| (p.to_string(), b));
        assert_eq!(listed(&root), want);
        assert!(good_copy(&root, &root.join("config/lanterns.cfg")).unwrap().exists() && !good_copy(&root, &root.join("config/gates.snbt")).unwrap().exists());
        assert_eq!(listed(&root), want, "the second time, from the copies");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A mod may keep a format of its own, or notes, in a file named .json: it is listed, and not called broken. JSON that
    /// lost its first bracket is, and so is a file of nothing but zeros, as a computer switched off leaves it.
    #[test]
    fn json_only_by_name() {
        let root = crate::testkit::temp("config-own");
        std::fs::create_dir_all(root.join("config")).unwrap();
        for (file, text) in [
            ("lib.sol.json", "// A format of its own\nversion: 1.0\n\"runtime\": {\n  \"list\": [\n  ]\n}\n"),
            ("_notes.json", "the editor thinks this is json\nlet it\n"),
            ("lost.json", "\"a\": 1,\n\"b\": 2\n}\n"),
            ("lost2.json", "a: 1,\nb: 2\n}\n"),
            ("zeros.json", "\0\0\0\0"),
        ] {
            std::fs::write(root.join("config").join(file), text).unwrap();
        }
        let broken = |root: &Path| -> Vec<(String, bool)> { check(root).into_iter().map(|(p, b, _)| (p.file_name().unwrap().to_string_lossy().into_owned(), b.is_some())).collect() };
        let want = [("_notes.json", false), ("lib.sol.json", false), ("lost.json", true), ("lost2.json", true), ("zeros.json", true)].map(|(f, b)| (f.to_string(), b));
        assert_eq!(broken(&root), want);
        assert_eq!(broken(&root), want, "and the next time");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A file of no settings is read once: while its time and size stay, it is not read again. Here it is made into
    /// settings of the same size and given back its time: still not listed, so it was not read. With another time,
    /// it is read and listed.
    #[test]
    fn no_settings_are_not_read_again() {
        let root = crate::testkit::temp("config-known");
        std::fs::create_dir_all(root.join("config")).unwrap();
        let hud = root.join("config/hud.txt");
        std::fs::write(&hud, "module;id=a:b;x=0;\n").unwrap();
        let time = std::fs::metadata(&hud).unwrap().modified().unwrap();
        assert!(check(&root).is_empty());
        let settings = "modul_id = 1234567\n";
        assert_eq!(settings.len(), "module;id=a:b;x=0;\n".len());
        std::fs::write(&hud, settings).unwrap();
        let set = |t| std::fs::File::options().write(true).open(&hud).unwrap().set_modified(t).unwrap();
        set(time);
        assert!(check(&root).is_empty(), "not read again");
        set(time + std::time::Duration::from_secs(5));
        assert_eq!(check(&root).len(), 1, "read again once its time is another");
        assert!(good_copy(&root, &hud).unwrap().exists());
        let _ = std::fs::remove_dir_all(&root);
    }
}
