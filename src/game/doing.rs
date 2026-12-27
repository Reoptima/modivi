//! What a batch of changes is about to do, written down before it is done. The journal tells of a step only afterwards:
//! the power gone (or Modivi killed) in between left a file, a whole world, in the backup and nobody knowing of it, and
//! an undo broken off could never be finished. The next start looks how far it came and puts it into the journal
//! (`settle`); so does a change that failed and could not take itself back (`begun`).

use super::changes::{self, Undo, kept_dir};
use crate::launcher::official;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// In the batch's folder, a line a step; gone when the batch is over.
pub(super) const FILE: &str = "doing.jsonl";

#[derive(Serialize, Deserialize)]
struct Line {
    step: Undo,
    /// The batch it undoes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    from: Option<PathBuf>,
}

/// The batches running now: not to be settled under their hands.
static AT_WORK: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

thread_local! {
    /// What the change this thread makes wrote down: six mods go in at a time, and one that failed knows only its own.
    static MINE: RefCell<Vec<Undo>> = const { RefCell::new(Vec::new()) };
}

/// A batch runs until this is dropped.
pub(crate) struct Work(PathBuf);

impl Work {
    pub fn begin(root: &Path, stamp: &str) -> Work {
        let batch = changes::backup_dir(root).join(stamp);
        AT_WORK.lock().unwrap_or_else(|e| e.into_inner()).push(batch.clone());
        begin(); // the thread may have done another batch before
        Work(batch)
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        AT_WORK.lock().unwrap_or_else(|e| e.into_inner()).retain(|b| *b != self.0);
    }
}

/// Whether batch `batch` runs now.
pub(super) fn at_work(batch: &Path) -> bool {
    AT_WORK.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|b| b == batch)
}

/// This thread begins another change.
pub(crate) fn begin() {
    MINE.take();
}

/// Writes down that batch `stamp` is about to do `steps`. Only a batch with a journal does (`changes::start_journal`), and
/// none for a game half made: that one is found and finished by its own signs (`launcher::fresh`).
pub(crate) fn intend(root: &Path, stamp: &str, steps: impl IntoIterator<Item = Undo>) -> Result<(), String> {
    write(root, stamp, steps, None)
}

/// The same for the undo of the batch in folder `from`.
pub(super) fn undoing(root: &Path, stamp: &str, steps: impl IntoIterator<Item = Undo>, from: &Path) -> Result<(), String> {
    write(root, stamp, steps, Some(from))
}

fn write(root: &Path, stamp: &str, steps: impl IntoIterator<Item = Undo>, from: Option<&Path>) -> Result<(), String> {
    let batch = changes::backup_dir(root).join(stamp);
    if !changes::journal_path(&batch).exists() || crate::launcher::fresh::begun(root) {
        return Ok(());
    }
    let mut text = Vec::new();
    for step in steps {
        MINE.with_borrow_mut(|m| m.push(step.clone()));
        serde_json::to_writer(&mut text, &Line { step, from: from.map(Path::to_path_buf) }).map_err(|e| e.to_string())?;
        text.push(b'\n');
    }
    let put = || -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new().create(true).append(true).open(batch.join(FILE))?;
        file.write_all(&text)?;
        file.sync_data()
    };
    put().map_err(|e| changes::busy("journal.json", &e))
}

/// The lines of a batch; one cut off at its end is no line.
fn lines(batch: &Path) -> Vec<Line> {
    let text = fs::read(batch.join(FILE)).unwrap_or_default();
    text.split(|b| *b == b'\n').filter_map(|l| serde_json::from_slice(l).ok()).collect()
}

/// What the change of this thread did and is not among `steps`.
pub(crate) fn begun(root: &Path, stamp: &str, steps: &[Undo]) -> Vec<Undo> {
    done(root, &changes::backup_dir(root).join(stamp), MINE.with_borrow(Vec::clone), steps)
}

/// What of the written down is done and not among `steps`, as the disk tells: a file that went is in the batch, one that
/// came is in the game, unless it is one that is still to go.
fn done(root: &Path, batch: &Path, doing: Vec<Undo>, steps: &[Undo]) -> Vec<Undo> {
    let place = |s: &Undo| s.base.as_deref().unwrap_or(root).join(&s.dir);
    let kept = |s: &Undo, file: &str| batch.join(kept_dir(s)).join(file).exists();
    let one = |s: &Undo, file: &str| place(s).join(file).to_string_lossy().to_lowercase(); // a new name may differ in the case of a letter alone
    let waits: HashSet<String> = doing.iter().filter(|s| !s.renamed).filter_map(|s| s.old.as_deref().filter(|o| !kept(s, o)).map(|o| one(s, o))).collect();
    let mut out: Vec<Undo> = Vec::new();
    for mut s in doing {
        let dir = place(&s);
        let told = |of: fn(&Undo) -> &Option<String>, file: &str| steps.iter().chain(&out).any(|t| t.base == s.base && t.dir == s.dir && of(t).as_deref() == Some(file));
        if s.dir == changes::INSTALL_STEP {
            // An entry of the launcher's list.
            let home = s.base.as_deref().unwrap_or(root);
            let went = |key: &str| !told(|t| &t.old, key) && official::has_entry(home, key) == Some(false);
            let came = |key: &str| !told(|t| &t.new, key) && official::has_entry(home, key) == Some(true);
            if s.old.as_deref().is_some_and(went) || s.new.as_deref().is_some_and(came) {
                out.push(s);
            }
            continue;
        }
        let old = s.old.take().filter(|o| !told(|t| &t.old, o));
        let new = s.new.take().filter(|n| !told(|t| &t.new, n) && dir.join(n).exists());
        (s.old, s.new) = if s.renamed {
            match (old, new) {
                (Some(o), Some(n)) if !dir.join(&o).exists() => (Some(o), Some(n)),
                _ => continue,
            }
        } else {
            (old.filter(|o| kept(&s, o)), new.filter(|n| !waits.contains(&one(&s, n))))
        };
        if s.old.is_some() || s.new.is_some() {
            out.push(s);
        }
    }
    out
}

/// Batch `stamp` is over, and its journal tells all of it.
pub(crate) fn over(root: &Path, stamp: &str) {
    let _ = fs::remove_file(changes::backup_dir(root).join(stamp).join(FILE));
}

/// The batches of the game `root` that were broken off: what was done and not written into their journals goes there now,
/// and a batch that one of them was undoing keeps only what is still to be undone. Only Modivi's own files change.
pub(crate) fn settle(root: &Path) {
    for batch in changes::batch_dirs(root).into_iter().rev().filter(|b| b.join(FILE).exists()) {
        if at_work(&batch) {
            continue;
        }
        let lines = lines(&batch);
        let mut undone: Vec<PathBuf> = lines.iter().filter_map(|l| l.from.clone()).collect();
        undone.dedup();
        let Some(mut j) = changes::read_journal(&batch) else { continue };
        let Ok(mut steps) = serde_json::from_value::<Vec<Undo>>(j["steps"].clone()) else { continue };
        // Written to its end, it knows better.
        if steps.is_empty() || j["unfinished"] == true {
            steps.extend(done(root, &batch, lines.into_iter().map(|l| l.step).collect(), &steps));
        }
        if !undone.is_empty() && j["what"].is_null() {
            j["what"] = serde_json::json!(changes::What::Undo);
        }
        undone.retain(|from| changes::undone_by(from, &steps));
        // Done to its end, so not left to do: only the steps tell it.
        let over = |f: &serde_json::Value| {
            f["Restore"].as_str().is_some_and(|b| undone.iter().any(|u| u == Path::new(b)))
                || f["World"]["folder"].as_str().is_some_and(|w| steps.iter().any(|s| s.dir == "saves" && s.old.is_none() && s.new.as_deref().is_some_and(|n| n.starts_with(w))))
                || f["Unmake"]["key"].as_str().is_some_and(|k| steps.iter().any(|s| s.dir == changes::INSTALL_STEP && s.old.as_deref() == Some(k)))
        };
        if let Some(left) = j.get_mut("left").and_then(|l| l["fixes"].as_array_mut()) {
            left.retain(|f| !over(f));
        }
        if !steps.is_empty() {
            j["steps"] = serde_json::json!(steps);
            if j["time"].is_null() {
                j["time"] = crate::time::now().into();
            }
            if changes::commit_journal(&batch, &j).is_err() {
                continue;
            }
        }
        let _ = fs::remove_file(batch.join(FILE));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apply::{self, Fix, Job, Shared};
    use crate::game::changes::{What, backup_dir, batch, restore};
    use crate::game::model::{Kind, Profile, Remote};
    use crate::testkit;

    /// A batch `stamp` begun with `left` to do; what it does next is not told in its journal, as when Modivi is killed.
    fn begun_batch(root: &Path, stamp: &str, left: &[Fix]) -> PathBuf {
        changes::start_journal(root, stamp, Some(serde_json::json!({ "profile": "", "fixes": left }))).unwrap();
        backup_dir(root).join(stamp)
    }

    /// Killed between a change of a file and the line of the journal about it: at the next start the history knows the
    /// change and takes it back, and it is not offered to be done again. An updated mod is in the game at every moment.
    #[test]
    fn a_change_killed_before_the_journal_is_known() {
        for moment in ["update", "beside", "remove", "off", "world"] {
            let root = testkit::game_folder(&format!("doing-{moment}"));
            fs::create_dir_all(root.join("saves/Дом/region")).unwrap();
            fs::write(root.join("saves/Дом/level.dat"), "home").unwrap();
            fs::create_dir_all(root.join("mods")).unwrap();
            let (old, tmp) = (root.join("mods/a-1.jar"), root.join("new.part"));
            fs::write(&old, "old").unwrap();
            fs::write(&tmp, "new").unwrap();
            let update = Fix::Update { kind: Kind::Mod, old: old.clone(), new: Remote { file: "a-2.jar".into(), ..Default::default() } };
            let fix = match moment {
                "update" | "beside" => update,
                "off" => Fix::Disable(old.clone()),
                "remove" => Fix::Backup(old.clone()),
                _ => Fix::Backup(root.join("saves/Дом")),
            };
            let cut = begun_batch(&root, "cut", std::slice::from_ref(&fix));
            match moment {
                "update" => drop(apply::swap(&root, Kind::Mod, &old, &tmp, "a-2.jar", None, "cut").unwrap()),
                "beside" => {
                    intend(&root, "cut", [Undo { dir: "mods".into(), old: Some("a-1.jar".into()), new: Some("a-2.jar".into()), ..Default::default() }]).unwrap();
                    fs::rename(&tmp, root.join("mods/a-2.jar")).unwrap();
                }
                _ => drop(apply::apply(&fix, &root, &Profile::default(), "cut", &Shared::default()).unwrap()),
            }
            assert!(batch(&cut).is_none_or(|b| b.steps.is_empty()), "{moment}: the journal does not tell of it");
            settle(&root);
            let b = batch(&cut).unwrap_or_else(|| panic!("{moment}: the history does not know it"));
            assert!(b.steps.len() == 1 && b.unfinished && !cut.join(FILE).exists(), "{moment}: {:?}", b.steps);
            if moment != "beside" {
                let r = crate::game::scan::scan_local(&root, &Profile::default());
                assert_eq!(crate::queue::replan(std::slice::from_ref(&fix), &r).len(), 0, "{moment}: done already");
            }
            restore(&root, &cut, "back").unwrap();
            assert_eq!(testkit::names(&root.join("mods")), ["a-1.jar"], "{moment}");
            assert_eq!(fs::read(&old).unwrap(), b"old", "{moment}");
            assert_eq!(fs::read(root.join("saves/Дом/level.dat")).unwrap(), b"home", "{moment}");
        }
    }

    /// Another game is shown while a batch runs, then this one again: its work goes on, and is not offered as left over.
    #[test]
    fn a_batch_at_work_is_not_left_over() {
        let root = testkit::game_folder("doing-at-work");
        let work = Work::begin(&root, "now");
        begun_batch(&root, "now", &[Fix::Backup(root.join("mods/a.jar"))]);
        assert!(crate::queue::left(&root).is_none(), "asked to do it a second time");
        drop(work);
        assert_eq!(crate::queue::left(&root).map(|l| l.tasks.len()), Some(1), "cut short, it is");
    }

    /// An undo killed halfway goes on: what it brought back already is not asked for again.
    #[test]
    fn an_undo_killed_halfway_is_finished() {
        let root = testkit::game_folder("doing-undo");
        fs::create_dir_all(root.join("mods")).unwrap();
        for f in ["a.jar", "b.jar"] {
            fs::write(root.join("mods").join(f), f).unwrap();
        }
        let p = Profile::default();
        let job = |stamp: &str, what: What, fixes: Vec<Fix>| Job { root: root.clone(), p: p.clone(), stamp: stamp.into(), what, fixes };
        let all = vec![Fix::Backup(root.join("mods/a.jar")), Fix::Backup(root.join("mods/b.jar"))];
        assert_eq!(apply::run(&job("one", What::Change, all), &Shared::default(), &|_, _| ()).failed, 0);
        let one = backup_dir(&root).join("one");
        let undo = Fix::Restore(one.clone());
        let cut = begun_batch(&root, "undo", std::slice::from_ref(&undo));
        let steps = batch(&one).unwrap().steps;
        undoing(&root, "undo", steps.iter().rev().map(|s| Undo { dir: s.dir.clone(), new: s.old.clone(), ..Default::default() }), &one).unwrap();
        fs::rename(one.join("mods/b.jar"), root.join("mods/b.jar")).unwrap();

        settle(&root);
        assert_eq!(batch(&one).unwrap().steps.iter().map(|s| s.old.as_deref()).collect::<Vec<_>>(), [Some("a.jar")], "only it is still to come back");
        assert!(matches!(batch(&cut), Some(b) if b.what == What::Undo && b.steps.len() == 1));
        assert_eq!(apply::run(&job("rest", What::Undo, vec![undo]), &Shared::default(), &|_, r| assert!(r.is_ok(), "{r:?}")).failed, 0);
        assert_eq!(testkit::names(&root.join("mods")), ["a.jar", "b.jar"]);

        // In a game of Prism's the old version comes back before the new one goes: cut in between, that one still is to go.
        let step = Undo { dir: "mods".into(), old: Some("c-1.jar".into()), new: Some("c-2.jar".into()), ..Default::default() };
        let up = begun_batch(&root, "up", &[]);
        changes::write_journal(&root, "up", std::slice::from_ref(&step));
        let back = Fix::Restore(up.clone());
        begun_batch(&root, "v", std::slice::from_ref(&back));
        for f in ["c-1.jar", "c-2.jar"] {
            fs::write(root.join("mods").join(f), f).unwrap();
        }
        undoing(&root, "v", [Undo { old: step.new.clone(), new: step.old.clone(), ..step }], &up).unwrap();
        settle(&root);
        assert_eq!(apply::run(&job("w", What::Undo, vec![back]), &Shared::default(), &|_, r| assert!(r.is_ok(), "{r:?}")).failed, 0);
        assert_eq!(testkit::names(&root.join("mods")), ["a.jar", "b.jar", "c-1.jar"]);
    }

    /// A change that did a part and failed is undone too: the first of a pack's settings files was in the game, and
    /// nothing told of it.
    #[test]
    fn what_a_failed_change_did_is_undone() {
        let root = testkit::game_folder("doing-failed");
        let pack = root.join("modivi/p.mrpack");
        testkit::zip(&pack, &[("overrides/config/a.toml", "x = 2"), ("overrides/config/b/c.toml", "y = 2")]);
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/a.toml"), "x = 1").unwrap();
        fs::write(root.join("config/b"), "a file where the folder is to be").unwrap();
        let fix = Fix::Settings { pack, entries: vec!["overrides/config/a.toml".into(), "overrides/config/b/c.toml".into()] };
        let job = Job { root: root.clone(), p: Profile::default(), stamp: "s".into(), what: What::Change, fixes: vec![fix] };
        let ran = apply::run(&job, &Shared::default(), &|_, r| assert!(r.is_err()));
        assert!(ran.failed == 1 && ran.changed);
        assert_eq!(fs::read(root.join("config/a.toml")).unwrap(), b"x = 2");
        restore(&root, &backup_dir(&root).join("s"), "back").unwrap();
        assert_eq!(fs::read(root.join("config/a.toml")).unwrap(), b"x = 1");
        // A batch on the same thread does not take for its own what the one before it did.
        let next = |stamp: &str, fix| Job { root: root.clone(), p: Profile::default(), stamp: stamp.into(), what: What::Change, fixes: vec![fix] };
        testkit::zip(&root.join("modivi/n.mrpack"), &[("overrides/config/n.toml", "z = 1")]);
        let new = Fix::Settings { pack: root.join("modivi/n.mrpack"), entries: vec!["overrides/config/n.toml".into()] };
        assert_eq!(apply::run(&next("t", new), &Shared::default(), &|_, _| ()).failed, 0);
        let gone = Fix::Extract { pack: root.join("no.mrpack"), entry: "overrides/mods/a.jar".into(), kind: Kind::Mod, old: None };
        let ran = apply::run(&next("u", gone), &Shared::default(), &|_, r| assert!(r.is_err()));
        assert!(!ran.changed && !backup_dir(&root).join("u").exists(), "its undo would take the settings away");
    }
}
