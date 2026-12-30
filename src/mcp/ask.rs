//! What an AI app asks of Modivi's window: a plan that only the player can agree to, or one made while the window is open,
//! which then makes all changes itself (`start::turn`). It lies in a file in Modivi's folder and says what the AI app
//! asked for, not the steps: the window works them out anew (`plan::work_out`). So whoever writes that file can do no more
//! with it than an AI app may ask for.
//!
//! The window takes the file away once it is through with it. If the plan was carried out, there is a batch with its id
//! by then (`changes::mark_ai`); if there is none, the player did not agree.

use crate::game::{changes, prefs, scan};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Ask {
    pub id: String,          // the plan's
    pub at: u64,             // when, in seconds since 1970
    pub from: String,        // the AI app, as it calls itself
    pub what: Option<Value>, // what `make_plan` was given; None: that plan was carried out and is to be taken back
}

/// Only so much is read of the file.
const BIG: u64 = 256 << 10;

fn path(root: &Path) -> PathBuf {
    prefs::home(root).join("ai-ask.json")
}

/// Leaves it for the window, in place of an older one, and tells the window if it is open.
pub(super) fn leave(root: &Path, ask: &Ask) -> Result<(), String> {
    let put = || prefs::write_whole(&path(root), &serde_json::to_vec(ask)?);
    put().map_err(|_| "The plan could not be handed to Modivi's window: its folder cannot be written to.")?;
    crate::start::ring(root);
    Ok(())
}

/// The one that waits.
pub(super) fn read(root: &Path) -> Option<Ask> {
    let path = path(root);
    std::fs::metadata(&path).ok().filter(|m| m.len() <= BIG)?;
    scan::read_json(&path)
}

/// Whether the plan `id` waits there to be carried out, or (`back`) to be taken back.
pub(super) fn waits(root: &Path, id: &str, back: bool) -> bool {
    read(root).is_some_and(|a| a.id == id && a.what.is_none() == back)
}

/// The window is through with this one: it goes, unless another one took its place.
pub(super) fn over(root: &Path, id: &str, back: bool) {
    if waits(root, id, back) {
        drop(root);
    }
}

/// Whatever waits there goes: the player lets no AI app change the game.
pub(super) fn drop(root: &Path) {
    let _ = std::fs::remove_file(path(root));
}

/// What came of a plan handed over.
pub(super) enum Came {
    Waits,
    Done(PathBuf), // its batch
    Not,           // the player did not agree, took it back since, or another one took its place
}

pub(super) fn came(root: &Path, id: &str) -> Came {
    if waits(root, id, false) {
        return Came::Waits;
    }
    changes::by_ai(root, Some(id)).map_or(Came::Not, |(batch, _)| Came::Done(batch))
}
