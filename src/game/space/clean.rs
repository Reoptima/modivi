//! Deleting for good what may go.

use super::DH_FILE;
use crate::apply::Clean;
use crate::game::prefs;
use crate::ui::size_as;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Whether `path` is one of the mods' folders this file knows to come back by itself (or to be a removed mod's),
/// inside the game folder `root`: nothing else is ever deleted from a list of paths, whatever asked for it.
pub fn may_remove(root: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(root) else { return false };
    let parts: Vec<String> = rel.components().map(|c| match c {
        std::path::Component::Normal(n) => n.to_string_lossy().to_ascii_lowercase(),
        _ => String::from("/"), // `..`, a drive: never
    }).collect();
    let p: Vec<&str> = parts.iter().map(String::as_str).collect();
    match p.as_slice() {
        [".voxy"] | [".bobby"] | ["distant_horizons_server_data"] | [".fabric", "processedmods"] | [".mixin.out", "class"] | [".vss"] | [".lss"] | [".replay_cache"] | ["farsightpreview"] => true,
        ["saves", w, "voxy" | "vss-lod" | "lss-lod" | "voxyworldgenv3"] => *w != "/",
        ["saves", w, rest @ .., file] => *w != "/" && file.starts_with(&DH_FILE.to_ascii_lowercase()) && rest.last() == Some(&"data") && !rest.contains(&"/"),
        _ => false,
    }
}

/// Whether `path` is the folder of one batch of this game's backups: right inside `changes::backup_dir`, and a
/// folder itself, not a link to one elsewhere. Nothing else is deleted as a batch, whatever asked for it.
fn is_batch(root: &Path, path: &Path) -> bool {
    let Ok(rel) = path.strip_prefix(crate::game::changes::backup_dir(root)) else { return false };
    let mut parts = rel.components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(_)), None)) && fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink())
}

/// Deletes for good (a cleaning is not in the history). Returns how many bytes went (`freed` says it).
pub fn clean(root: &Path, what: &Clean) -> Result<u64, String> {
    // A file with names in two backups (`changes::share`) is freed only with its last name: backups are counted as
    // the disk holds them, before and after.
    let kept = || crate::game::changes::Room::of(&crate::game::changes::batch_dirs(root)).total();
    let backups = matches!(what, Clean::OldBackups | Clean::Batch(_)).then(kept);
    let mut freed = 0u64;
    let mut stuck = 0;
    let mut remove = |p: &Path| {
        let before = if p.is_dir() { crate::game::changes::size_of(p).0 } else { fs::metadata(p).map_or(0, |m| m.len()) };
        let ok = if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) };
        // A file held open stays: what went is what is no more.
        let after = if ok.is_ok() { 0 } else if p.is_dir() { crate::game::changes::size_of(p).0 } else { fs::metadata(p).map_or(0, |m| m.len()) };
        if ok.is_err() {
            stuck += 1;
        }
        freed += before.saturating_sub(after);
    };
    match what {
        Clean::OldBackups => {
            for b in crate::game::changes::batches(root).into_iter().filter(|b| b.age > 30 * 86400) {
                remove(&b.path);
            }
        }
        Clean::Batch(dir) if is_batch(root, dir) => remove(dir),
        Clean::Batch(dir) if dir.parent() == Some(crate::game::changes::backup_dir(root).as_path())
            && matches!(fs::symlink_metadata(dir), Err(e) if e.kind() == std::io::ErrorKind::NotFound) => return Err(t!("common-backup-missing")),
        // A world's copy has rules of its own (`world::copies_all::remove`).
        Clean::Batch(_) | Clean::WorldCopy { .. } => return Err(t!("space-not-batch")),
        Clean::OldCrashes => {
            let mut files: Vec<PathBuf> = fs::read_dir(root.join("crash-reports")).into_iter().flatten().flatten()
                .map(|e| e.path()).filter(|p| super::crash_report(&crate::game::changes::name(p)) && p.is_file()).collect();
            files.sort(); // the names carry the date
            for f in files.iter().rev().skip(10) {
                remove(f);
            }
        }
        Clean::OldLogs => {
            for e in fs::read_dir(root.join("logs")).into_iter().flatten().flatten() {
                if e.file_name().to_string_lossy().ends_with(".log.gz") {
                    remove(&e.path());
                }
            }
        }
        Clean::Icons => {
            for e in fs::read_dir(prefs::shared(root).join("icons")).into_iter().flatten().flatten() {
                remove(&e.path());
            }
        }
        Clean::Downloads => {
            for e in fs::read_dir(crate::apply::downloads(root)).into_iter().flatten().flatten() {
                remove(&e.path());
            }
        }
        Clean::Paths(list) => {
            for p in list.iter().filter(|p| may_remove(root, p) && p.exists()) {
                remove(p);
            }
        }
    }
    if let Some(before) = backups {
        freed = before.saturating_sub(kept());
    }
    if stuck > 0 && freed == 0 {
        return Err(t!("space-locked"));
    }
    Ok(freed)
}

/// The line for the log after a cleaning: «Освобождено 1,2 ГБ».
pub fn freed(bytes: u64) -> String {
    counted(bytes, bytes)
}

/// The same line while its number counts up to `total` (`bytes` of it so far), in the unit of the total, so the line
/// does not get wider on its way.
pub fn counted(bytes: u64, total: u64) -> String {
    t!("space-freed", size = size_as(bytes, total))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::space::tests::*;
    use crate::testkit::temp;

    /// Only the known caches inside the game folder may go; never a world, its land, a map or a path outside.
    #[test]
    fn only_known_caches_may_go() {
        let root = Path::new("/game");
        for ok in [".voxy", ".bobby", "Distant_Horizons_server_data", ".fabric/processedMods", ".mixin.out/class", "saves/Дом/voxy", "saves/Дом/vss-lod", "saves/Дом/voxyworldgenv3", "saves/Дом/dimensions/minecraft/overworld/data/DistantHorizons.sqlite", "saves/Дом/data/DistantHorizons.sqlite-wal"] {
            assert!(may_remove(root, &root.join(ok)), "{ok}");
        }
        for no in ["saves", "saves/Дом", "saves/Дом/region", "saves/Дом/players", "saves/Дом/level.dat", "screenshots", "xaero/world-map", ".fabric", "mods", "saves/../voxy", "saves/Дом/data/raids.dat", "saves/Дом/region/DistantHorizons.sqlite"] {
            assert!(!may_remove(root, &root.join(no)), "{no}");
        }
        assert!(!may_remove(root, Path::new("/elsewhere/.voxy")));
    }

    /// A cleaning frees what it says, and leaves the rest of the world.
    #[test]
    fn cleaning_frees_caches_only() {
        let root = game("space-clean");
        let w = root.join("saves").join("Дом");
        let list = vec![w.join("vss-lod"), w.join("dimensions/minecraft/overworld/data/DistantHorizons.sqlite"), w.join("region"), root.join("mods")];
        crate::i18n::set("ru");
        let freed = clean(&root, &Clean::Paths(list)).unwrap();
        assert_eq!(freed, 8000, "5000 + 3000 bytes");
        assert!(super::freed(freed).contains("7\u{a0}КБ"), "{}", super::freed(freed));
        // Counting up to it, the line keeps the sum's unit.
        assert_eq!((counted(0, 5 << 30), counted(1 << 29, 5 << 30), counted(3 << 19, 1 << 20)), ("Освобождено 0,0\u{a0}ГБ".into(), "Освобождено 0,5\u{a0}ГБ".into(), "Освобождено 2\u{a0}МБ".into()));
        assert!(!w.join("vss-lod").exists() && root.join("mods/voxy.jar").is_file() && w.join("level.dat").is_file());
        assert!(w.join("dimensions/minecraft/overworld/data/raids.dat").is_file());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }

    /// A backup deleted for good from «Что менял Modivi»: only a batch's own folder right inside this game's
    /// `modivi/backup` goes. Nothing outside it, not the backup folder itself, not a part of a batch, not another
    /// game's; the other batches and the game's files stay, and the history still reads.
    #[test]
    fn only_a_batch_may_go() {
        use crate::game::changes::{backup, backup_dir, batches, write_journal};
        let root = temp("space-batch");
        let other = temp("space-batch-other");
        for r in [&root, &other] {
            fs::create_dir_all(r.join("mods")).unwrap();
            fs::create_dir_all(r.join("saves/Дом")).unwrap();
            fs::write(r.join("saves/Дом/level.dat"), "world").unwrap();
            fs::write(r.join("options.txt"), "fov:0.5").unwrap();
            for (stamp, file) in [("2026-11-01_10-00-00", "a.jar"), ("2026-11-02_10-00-00", "b.jar")] {
                fs::write(r.join("mods").join(file), "old").unwrap();
                let step = backup(r, &r.join("mods").join(file), stamp).unwrap();
                write_journal(r, stamp, &[step]);
            }
            fs::write(r.join("mods/c.jar"), "c").unwrap();
        }
        let (b1, b2) = (backup_dir(&root).join("2026-11-01_10-00-00"), backup_dir(&root).join("2026-11-02_10-00-00"));
        let refused = [
            root.clone(),
            root.join("mods"),
            root.join("saves/Дом"),
            root.join("modivi"),
            backup_dir(&root),
            b1.join("mods"),
            b1.join("journal.json"),
            backup_dir(&root).join("..").join("..").join("mods"),
            backup_dir(&root).join("..").join("backup").join("2026-11-01_10-00-00"), // the same folder, by a way round
            backup_dir(&root).join("2026-11-09_10-00-00"),                          // no such batch
            PathBuf::from("modivi/backup/2026-11-01_10-00-00"),                      // not inside this game's folder
            backup_dir(&other).join("2026-11-01_10-00-00"),                          // another game's
        ];
        for p in &refused {
            assert!(clean(&root, &Clean::Batch(p.clone())).is_err(), "{}", p.display());
        }
        let left = |r: &Path| (r.join("mods/c.jar").is_file(), r.join("saves/Дом/level.dat").is_file(), r.join("options.txt").is_file(), batches(r).len());
        assert_eq!(left(&root), (true, true, true, 2));
        assert_eq!(left(&other), (true, true, true, 2));

        assert!(Clean::Batch(b1.clone()).anytime(), "a backup is not the game's: it may go while the game is open");
        clean(&root, &Clean::Batch(b1.clone())).unwrap();
        assert!(!b1.exists() && b2.join("mods/b.jar").is_file());
        assert_eq!(clean(&root, &Clean::Batch(b1.clone())).unwrap_err(), t!("common-backup-missing"));
        assert_eq!(left(&root), (true, true, true, 1));
        assert_eq!(left(&other), (true, true, true, 2));
        let rest = batches(&root);
        assert_eq!((rest[0].path.clone(), rest[0].steps[0].old.as_deref()), (b2, Some("b.jar")), "the other journal still reads");
        for r in [&root, &other] {
            let _ = fs::remove_dir_all(r);
        }
    }

    /// The old cleaning keeps its rules: the ten newest crash reports stay, and so does what the player keeps there.
    #[test]
    fn keeps_ten_crash_reports() {
        let root = temp("space-crashes");
        fs::create_dir_all(root.join("crash-reports")).unwrap();
        for d in 10..22 {
            fs::write(root.join(format!("crash-reports/crash-2026-10-{d}_10.00.00-client.txt")), "x").unwrap();
        }
        fs::create_dir_all(root.join("crash-reports/archive")).unwrap();
        fs::write(root.join("crash-reports/archive/note.txt"), "mine").unwrap();
        let job = super::super::Job { root: root.clone(), cache: root.with_extension("tsv"), mods: Default::default(), others: Vec::new(), fresh: true };
        let old = |c: super::super::Counted| c.freeable().find(|p| p.what == super::super::What::OldCrashes).map(|p| p.size.bytes);
        assert_eq!(old(super::super::count(&job)), Some(2), "two reports, not the folder");
        clean(&root, &Clean::OldCrashes).unwrap();
        let left: Vec<String> = fs::read_dir(root.join("crash-reports")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(root.join("crash-reports/archive/note.txt").is_file(), "the player's own");
        assert_eq!(left.len(), 11);
        assert!(!left.iter().any(|f| f.contains("10-10") || f.contains("10-11")), "the oldest go: {left:?}");
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_file(root.with_extension("tsv"));
    }
}
