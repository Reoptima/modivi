//! The mobs and the other things of the world that are not blocks, in 3D: read from the world (`being.rs`), in the shapes the
//! player's game and mods give them (`shapes.rs`, whose code `java.rs` runs; `gecko.rs`), in their skins (`skins.rs`), in what
//! they wear (`wear.rs`), as faces (`place.rs`).

pub mod being;
mod gecko;
mod java;
pub mod place;
pub mod ride;
mod shapes;
pub(super) mod skins;
mod wear;

use shapes::Shapes;
pub(in crate::world) use skins::DYES;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// The game's shapes, read when first asked for: of the game read last.
static KNOWN: Mutex<Option<(PathBuf, Arc<Shapes>)>> = Mutex::new(None);
/// How many times they were let go (`forget`).
static ERA: AtomicU64 = AtomicU64::new(0);

/// The shapes of the game in `jar`, for what was asked when they were let go `era` times (`era()`): let go since, they
/// are read for it but not kept (a square made after the 3D view or the window closed).
pub fn shapes_of(jar: Option<&Path>, era: u64) -> Arc<Shapes> {
    let Some(path) = jar else { return Arc::default() };
    let Ok(mut known) = KNOWN.lock() else { return Arc::default() };
    if let Some((of, s)) = known.as_ref()
        && of == path
    {
        return s.clone();
    }
    let s = Arc::new(crate::game::jar::open_jar(path).map(|mut j| shapes::read(&mut j)).unwrap_or_default());
    if era == ERA.load(Ordering::Relaxed) {
        *known = Some((path.to_path_buf(), s.clone()));
    }
    s
}

/// How many times they were let go so far.
pub fn era() -> u64 {
    ERA.load(Ordering::Relaxed)
}

/// Lets them go.
pub fn forget() {
    if let Ok(mut known) = KNOWN.lock() {
        *known = None;
        ERA.fetch_add(1, Ordering::Relaxed); // under the lock: a square that reads them meanwhile sees it
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether the shapes of `jar` are kept.
    fn kept(jar: &Path) -> bool {
        KNOWN.lock().is_ok_and(|k| k.as_ref().is_some_and(|(of, _)| of == jar))
    }

    /// What a square asked before they were let go reads is not kept; what one asked since reads is.
    #[test]
    fn a_stale_square_does_not_keep_them() {
        let dir = crate::testkit::temp("mob-shapes");
        let jar = dir.join("game.jar");
        let before = era();
        forget();
        shapes_of(Some(&jar), before);
        assert!(!kept(&jar), "asked before they were let go");
        let now = era();
        shapes_of(Some(&jar), now);
        assert!(kept(&jar) || era() != now, "asked since: kept, unless another test let them go meanwhile");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The world's window closed from 3D lets them go, as leaving 3D does.
    #[test]
    fn they_go_with_the_window() {
        let root = crate::testkit::game_folder("mob-window");
        let world = root.join("saves/W");
        std::fs::create_dir_all(world.join("region")).unwrap();
        std::fs::write(world.join("level.dat"), b"x").unwrap();
        let ctx = eframe::egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&world);
        let jar = root.join("game.jar");
        shapes_of(Some(&jar), era());
        app.world.win = None;
        assert!(!kept(&jar));
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }
}
