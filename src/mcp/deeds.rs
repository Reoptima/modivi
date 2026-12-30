//! What an AI app does to the game, with the player's leave (`prefs::AI_DEEDS`): the plan `plan::work_out` made is kept,
//! carried out as one batch of «Что менял Modivi» by the window's own steps (`apply::run`), and that batch, and no other,
//! may be taken back. Nothing here changes a file by itself. Only one Modivi changes the game at a time: with the window
//! open it is the window (`ask`), else this one, holding the folder as a window does (`start::turn`).

use super::ask::{self, Ask, Came};
use super::clean;
use super::plan::{self, Worked};
use super::tools::{Args, Desk, MOST, Said, Seen, fill, short};
use crate::apply::{self, Fix, Job, Shared, Watch};
use crate::game::changes::{self, What};
use crate::game::model::{Level, Profile, Report};
use crate::game::{checks, prefs, scan};
use crate::start::{self, Turn};
use crate::ui::term::plain;
use crate::world::{copies, copies_all, mods as things};
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// How long an answer waits for the game to be closed, for another AI app or for the window. An AI app gives up on a tool
/// that is silent for long.
const CLOSE: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 40 });

/// A plan that may be carried out.
pub(super) struct Made {
    id: String,
    mark: u64,   // the game's files as the plan knew them
    what: Value, // what it was made of
    plan: Worked,
}

pub(super) fn right(root: &Path, key: &str) -> bool {
    prefs::setting(root, key) == Value::Bool(true)
}

/// Whether the player lets AI apps change the game.
pub(super) fn may(root: &Path) -> bool {
    right(root, prefs::AI_DEEDS)
}

pub(super) fn make(desk: &mut Desk, a: &Args, what: &Value) -> Said {
    if a.nothing() {
        return Err("Say what the plan is to do: add, update, switch_on, switch_off, settings, copy_world, update_loader or as_last_good_game.".into());
    }
    if a.why.is_none() {
        return Err("Say in \"why\" what the plan is for, in the player's language: they see it in Modivi's history.".into());
    }
    let (root, peeks) = (desk.root().to_path_buf(), desk.peeks());
    let seen = desk.look()?;
    let mut plan = plan::work_out(&root, &seen.report, a, &peeks, true)?;
    let mark = seen.mark;
    let mut told = std::mem::take(&mut plan.told);
    if plan.bad || plan.steps.is_empty() {
        told["plan"] = Value::Null;
        told["next"] = if plan.bad { "Nothing can be applied: change the plan so that the problems go." } else { "Nothing is left to apply." }.into();
        return Ok(told);
    }
    // Its own among all plans of all AI apps: the history and the window know it by that.
    let mut h = DefaultHasher::new();
    (std::process::id(), SystemTime::now()).hash(&mut h);
    let id = format!("plan-{:08x}", h.finish() as u32);
    told["plan"] = id.as_str().into();
    told["next"] = format!("Nothing is changed yet. If this is what the player asked for, call apply_plan with \"{id}\"; else make another plan.").into();
    desk.plans.push(Made { id, mark, what: what.clone(), plan });
    if desk.plans.len() > 5 {
        desk.plans.remove(0);
    }
    Ok(told)
}

/// The batch does not begin, and none of its steps, while the game holds its files.
struct Closed {
    root: PathBuf,
    p: Profile,
    until: Instant,
}

impl Watch for Closed {
    fn stopped(&self) -> bool {
        Instant::now() > self.until && scan::game_running(&self.root, &self.p)
    }

    fn hold(&self) {
        while scan::game_running(&self.root, &self.p) && Instant::now() < self.until {
            std::thread::sleep(Duration::from_millis(500));
        }
    }
}

/// Waits until the game is closed; else what to tell the player. The launcher too, where the loader is changed. And nothing
/// is put on top of a change that was cut off halfway: an AI app that is closed ends its Modivi at once.
fn closed(root: &Path, r: &Report, fixes: &[Fix], until: Instant) -> Result<Arc<Closed>, Value> {
    if changes::left_over(root).is_some() {
        return Err(json!({"state": "waits for the player", "why": "The change before this one was cut off halfway, so nothing was changed now. Ask the player to open Modivi, which offers to finish that one; then call this again."}));
    }
    let ask = |what: &str, name: &str| json!({"state": format!("waits for the {what} to be closed"), "why": format!("The {what} is open, so nothing was changed. Ask the player to close {name}, then call this again.")});
    if fixes.iter().any(|f| matches!(f, Fix::Loader { .. })) && crate::launcher::starter::closed().is_err() {
        return Err(ask("launcher", "the Minecraft Launcher"));
    }
    let closed = Closed { root: root.to_path_buf(), p: r.profile.clone(), until };
    closed.hold();
    if closed.stopped() { Err(ask("game", "Minecraft")) } else { Ok(Arc::new(closed)) }
}

/// Why the player has to agree; None: the AI app may do it by itself.
fn consent(root: &Path, wait: &[String]) -> Option<Value> {
    if !right(root, prefs::AI_ALONE) {
        return Some("The player wants to agree to each change.".into());
    }
    (!wait.is_empty()).then(|| wait.into())
}

const AGREE: &str = "Nothing was changed: it waits in Modivi's window for the player. Tell them what it does and ask them to open Modivi and agree there. Then call this again to learn what came of it.";
const WINDOW: &str = "Modivi's window makes this change, and it is not through with it yet. If it asks the player, they have to agree there; if Modivi is closed, they have to open it. Call this again to learn what came of it.";

fn in_window() -> Value {
    json!({"state": "waits for Modivi's window", "next": WINDOW})
}

/// Leaves it to the window. `why`: the player has to agree; else the window does it at once, and is waited for a little.
fn hand(desk: &Desk, id: &str, what: Option<Value>, why: Option<Value>, until: Instant, over: impl Fn() -> bool) -> Result<Option<Value>, String> {
    ask::leave(desk.root(), &Ask { id: id.into(), at: crate::time::now(), from: desk.from.clone(), what })?;
    if let Some(why) = why {
        return Ok(Some(json!({"state": "waits for the player", "why": why, "next": AGREE})));
    }
    while !over() {
        if Instant::now() > until {
            return Ok(Some(in_window()));
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Ok(None)
}

const BUSY: &str = "Another AI app is changing the game at this moment, so nothing was changed. Call this again in a minute.";

/// The files are still as they were when the `k`th plan was made; else it goes.
fn still(desk: &mut Desk, k: usize) -> Result<(), String> {
    if desk.look()?.mark == desk.plans[k].mark {
        return Ok(());
    }
    desk.plans.remove(k);
    Err("The game's files changed since this plan was made, so it was not carried out and nothing was changed. Look at the game again and make a new plan.".into())
}

pub(super) fn apply(desk: &mut Desk, id: Option<&str>) -> Said {
    let id = id.ok_or("Say in \"plan\" which plan: its id from make_plan.")?;
    let root = desk.root().to_path_buf();
    let Some(k) = desk.plans.iter().position(|p| p.id == id) else { return handed(desk, id, &[]) };
    still(desk, k)?;
    let until = Instant::now() + CLOSE;
    let before = keys(&desk.seen()?.report);
    let over = || !matches!(ask::came(&root, id), Came::Waits);
    if let Some(why) = consent(&root, &desk.plans[k].plan.wait) {
        let made = desk.plans.remove(k);
        return Ok(hand(desk, id, Some(made.what), Some(why), until, over)?.unwrap_or_default());
    }
    let turn = match start::turn(&root, CLOSE) {
        Turn::Mine(held) => held,
        Turn::Busy => return Ok(json!({"state": "waits for another AI app", "why": BUSY})),
        Turn::Window => {
            let made = desk.plans.remove(k);
            return match hand(desk, id, Some(made.what), None, until, over)? {
                Some(waits) => Ok(waits),
                None => handed(desk, id, &before),
            };
        }
    };
    still(desk, k)?;
    let fixes: Vec<Fix> = desk.plans[k].plan.steps.iter().map(|(f, _)| f.clone()).collect();
    let closed = match closed(&root, &desk.seen()?.report, &fixes, until) {
        Ok(closed) => closed,
        Err(told) => return Ok(told),
    };
    let Worked { steps, removal, helps, .. } = desk.plans.remove(k).plan;
    let (ran, lines, batch) = run(&root, desk.seen()?, fixes, What::Change, closed, helps);
    let kept: Vec<Value> = ran.kept.iter().map(|k| short(&plain(&k.text()), 300).into()).collect();
    if ran.changed {
        let went = |f: &Fix| lines.iter().any(|(g, l)| g == f && l.is_ok()) && !ran.kept.iter().any(|k| k.fixes.contains(f));
        let (went, said): (Vec<Fix>, Vec<Vec<changes::Said>>) = steps.into_iter().filter(|(f, _)| went(f)).unzip();
        changes::add_said(&batch, &said.concat());
        changes::mark_ai(&batch, Some(id), true);
        copies::record_removal(&root, &batch, removal, &went);
    }
    drop(turn);
    let mut out = json!({"state": if ran.failed == 0 && kept.is_empty() && ran.held.is_empty() { "done" } else if ran.changed { "done in part" } else { "not done" }});
    let say = |l: &String| Value::from(clean::foreign(&plain(l), 200));
    let (good, bad): (Vec<_>, Vec<_>) = lines.iter().partition(|(_, l)| l.is_ok());
    let failed = bad.iter().filter_map(|(_, l)| l.as_ref().err()).map(say).chain(kept).chain((!ran.held.is_empty()).then(|| "The rest was not done, because a step before it failed.".into()));
    let failed: Vec<Value> = failed.collect();
    if !failed.is_empty() { out["not_done"] = failed.into(); }
    if ran.journal_failed { out["warning"] = "The record for taking it back could not be written whole.".into(); }
    fill(&mut out, "done", good.iter().filter_map(|(_, l)| l.as_ref().ok()).map(say), 1500);
    if ran.changed { out["undo"] = UNDO.into(); }
    problems(desk, &before, out)
}

const UNDO: &str = "The player finds it in Modivi under what Modivi changed; you can take it back with undo.";

/// What came of a plan that is not here any more: it was left to the window, or carried out already.
fn handed(desk: &mut Desk, id: &str, before: &[String]) -> Said {
    let batch = match ask::came(desk.root(), id) {
        Came::Waits => return Ok(in_window()),
        Came::Not => return Err("There is no such plan to carry out: the player did not agree to it or took it back, it could not be carried out, a newer plan took its place, or it was made long ago. Nothing is to be done with it; make it anew only if the player asks for that.".into()),
        Came::Done(batch) => batch,
    };
    let line = |s: &changes::Said| {
        let what = [&s.name, &s.setting].into_iter().filter(|x| !x.is_empty()).map(String::as_str).collect::<Vec<_>>().join(": ");
        let how = match (s.from.is_empty(), s.to.is_empty()) {
            (true, true) => String::new(),
            (true, _) => format!(": {} came in", s.to),
            (_, true) => format!(": {} went", s.from),
            _ => format!(": {} -> {}", s.from, s.to),
        };
        Value::from(clean::foreign(&(what + &how), 200))
    };
    let mut out = json!({"state": "done", "note": "This plan was carried out. What is not in this list was not done.", "undo": UNDO});
    fill(&mut out, "done", changes::batch(&batch).unwrap_or_default().said.iter().map(line), 1500);
    problems(desk, before, out)
}

fn keys(r: &Report) -> Vec<String> {
    checks::keys(r).into_iter().map(|(k, _)| k).collect()
}

/// The answer after a change, with what is wrong with the game now: first what was not before it.
fn problems(desk: &mut Desk, before: &[String], mut out: Value) -> Said {
    let (mut new, mut old) = (Vec::new(), Vec::new());
    for (key, i) in checks::keys(&desk.look()?.report).into_iter().filter(|(_, i)| i.level != Level::Info) {
        let text = Value::from(short(&plain(&i.text), 260));
        if before.contains(&key) { old.push(text) } else { new.push(text) }
    }
    if new.is_empty() && old.is_empty() {
        out["problems_now"] = "none that the files show. Only starting the game proves it works.".into();
    }
    if !new.is_empty() { fill(&mut out, "new_problems", new, MOST - 500); }
    if !old.is_empty() { fill(&mut out, "problems_that_were_there_before", old, MOST); }
    Ok(out)
}

type Lines = Vec<(Fix, Result<String, String>)>;

fn run(root: &Path, seen: &Seen, fixes: Vec<Fix>, what: What, closed: Arc<Closed>, helps: Vec<String>) -> (apply::Ran, Lines, PathBuf) {
    let stamp = apply::stamp_in(root);
    let batch = changes::backup_dir(root).join(&stamp);
    let lines: Mutex<Lines> = Mutex::default();
    let job = Job { root: root.to_path_buf(), p: seen.report.profile.clone(), stamp, what, fixes };
    let mut shared = Shared::of(&seen.report.items).watched(closed);
    shared.agreed = helps;
    let ran = apply::run(&job, &shared, &|f, l| {
        if let Ok(mut lines) = lines.lock() {
            lines.push((f.clone(), l));
        }
    });
    (ran, lines.into_inner().unwrap_or_default(), batch)
}

/// The worlds played since that change without the mods it switched off, and whether the copy made before it is there.
fn played(root: &Path, batch: &Path) -> Vec<Value> {
    let Some(b) = changes::batch(batch).filter(|b| !b.removal.is_empty()) else { return Vec::new() };
    let kept = copies::after_move(root, &b).into_iter().map(|s| format!("{}: its copy from before that change is there", clean::foreign(s.world.shown(), 40)));
    kept.chain(copies_all::lost(root, &b).iter().map(|w| format!("{}: its copy from before that change was deleted", clean::foreign(w, 40)))).map(Value::from).collect()
}

/// The worlds that by now have things of the mods that change put in, switched on or updated.
fn lose(r: &Report, batch: &Path) -> Vec<String> {
    let b = changes::batch(batch).unwrap_or_default();
    let (gone, older) = things::brought(r, &[&b]);
    things::losses(r, &gone, &older).0.iter().map(|l| clean::foreign(&plain(l), 400)).collect()
}

/// Takes back the newest change an AI app made; the player's own changes are never touched.
pub(super) fn undo(desk: &mut Desk) -> Said {
    const NO: &str = "The player did not agree to take it back, so it stays.";
    let root = desk.root().to_path_buf();
    // Asked about that one, not about the one before it, which is the newest once the window is through.
    if let Some((id, worlds)) = desk.back.take() {
        if ask::waits(&root, &id, true) {
            desk.back = Some((id, worlds));
            return Ok(in_window());
        }
        return if changes::by_ai(&root, Some(&id)).is_some() { Err(NO.into()) } else { back(desk, &[], worlds) };
    }
    let (batch, id) = changes::by_ai(&root, None).ok_or("There is nothing of yours to take back. The player's own changes only they can take back, in Modivi.")?;
    let until = Instant::now() + CLOSE;
    let r = &desk.look()?.report;
    let (before, consent) = (keys(r), consent(&root, &lose(r, &batch)));
    let worlds = played(&root, &batch);
    let turn = if consent.is_some() { Turn::Window } else { start::turn(&root, CLOSE) };
    match turn {
        Turn::Busy => return Ok(json!({"state": "waits for another AI app", "why": BUSY})),
        Turn::Window => {
            if let Some(waits) = hand(desk, &id, None, consent, until, || !ask::waits(&root, &id, true))? {
                desk.back = Some((id, worlds));
                return Ok(waits);
            }
            if changes::by_ai(&root, Some(&id)).is_some() {
                return Err(NO.into());
            }
        }
        Turn::Mine(_held) => {
            let fix = Fix::Restore(batch.clone());
            let closed = match closed(&root, &desk.look()?.report, std::slice::from_ref(&fix), until) {
                Ok(closed) => closed,
                Err(told) => return Ok(told),
            };
            let (ran, lines, _) = run(&root, desk.seen()?, vec![fix], What::Undo, closed, Vec::new());
            let why = lines.iter().find_map(|(_, l)| l.as_ref().err());
            if ran.failed > 0 || why.is_some() {
                return Err(format!("It was not taken back: {}", why.map_or("the files could not be changed".into(), |w| short(&plain(w), 300))));
            }
            changes::mark_ai(&batch, None, false);
        }
    }
    back(desk, &before, worlds)
}

fn back(desk: &mut Desk, before: &[String], worlds: Vec<Value>) -> Said {
    desk.plans.clear();
    let mut out = json!({"state": "taken back", "note": "The files are as they were before your last change. A copy of a world, if one was made, stays."});
    if !worlds.is_empty() {
        out["worlds_played_since"] = worlds.into();
        out["tell_the_player"] = "These worlds were opened without mods they have things of, so those things may be gone, and this does not bring them back. Only the player can put such a world back from its copy: in Modivi, the world, Copies. Then what was done in it since is gone.".into();
    }
    problems(desk, before, out)
}
