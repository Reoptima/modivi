//! A world being played while one looks at it. Nothing is written to it here, and the game's files are opened as readers
//! only; what the game saves meanwhile is seen by the times in its region files' headers, every few seconds while the world is
//! open in the game (and once more after it closes): the map draws those regions again, the 3D view's square is made again in
//! the background and takes the old one's place in one frame, the players are read again. A chunk caught in the middle of
//! being written is read once more (`solid::each_chunk`), or stays as it was till the next time.

use super::cut::Pos;
use super::marks::{self, Layer};
use super::region;
use crate::share::world_pack::world_open;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// How often the world is looked at while it is played, and while it is not (only whether it is).
const PLAYED: f64 = 4.0;
const CLOSED: f64 = 12.0;
/// No more regions are looked into at a time, the nearest to where one looks first.
const MOST: usize = 64;

/// The watch over the world whose window is open.
#[derive(Default)]
pub(super) struct Live {
    pub open: bool,     // it is open in the game
    pub game: bool,     // the game is open, in this world or not
    busy: bool,
    asked: Option<f64>, // when it was last looked at
    since: u64,         // and when that was (seconds since 1970)
}

impl Live {
    /// What is made in the background leaves the computer to the game.
    pub(super) fn gives_way(&self) -> bool {
        self.open || self.game
    }
}

/// What to look at, in the background.
pub(super) struct Ask {
    world: PathBuf,
    game: PathBuf,           // whose players' names are known there: the game folder, or the server's
    server: bool,
    dim: PathBuf,
    near: Vec<(i32, i32)>, // the regions known, the nearest first
    since: u64,
    was: bool,
}

/// What changed.
pub struct Changes {
    world: PathBuf,
    dim: PathBuf,
    open: bool,
    at: u64,
    regions: Vec<(Pos, Vec<Pos>)>, // each with its chunks written since
    beings: Vec<Pos>,              // chunks whose mobs and things were written since
    fresh: Vec<Pos>,               // regions written that were not among them: new ones too
    layer: Option<Layer>,
}

/// Whether the world is open: in the game, or in its server (`server`: its folder), which holds the same lock. Where a lock
/// cannot be seen (`world_open`), the server is found by its folder.
fn played(world: &Path, server: Option<&PathBuf>) -> bool {
    match server {
        Some(root) if !cfg!(windows) => crate::os::game_running(root, Path::new("")),
        _ => world_open(world),
    }
}

fn seconds(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Asks for a look, if it is time for one.
pub(super) fn ask(w: &mut super::Win, now: f64) -> Option<Ask> {
    let map = w.map.as_ref().filter(|m| m.ready)?;
    let l = &mut w.live;
    let each = if l.open { PLAYED } else { CLOSED };
    if l.busy || l.asked.is_some_and(|t| now - t < each) {
        return None;
    }
    if l.since == 0 {
        l.since = seconds(SystemTime::now());
    }
    (l.busy, l.asked) = (true, Some(now));
    let (x, z) = ((map.view.x / 512.0).floor() as i32, (map.view.z / 512.0).floor() as i32);
    let mut near: Vec<(i32, i32)> = map.present.iter().copied().collect();
    near.sort_by_key(|k| (k.0 - x).abs().max((k.1 - z).abs()));
    near.truncate(MOST);
    let (since, was, (game, server)) = (l.since, l.open, w.whose());
    Some(Ask { world: w.dir.clone(), game: game.to_path_buf(), server, dim: map.dim.dir.clone(), near, since, was })
}

impl Ask {
    pub(super) fn look(self) -> Changes {
        let at = seconds(SystemTime::now());
        let open = played(&self.world, self.server.then_some(&self.game));
        let mut c = Changes { world: self.world.clone(), dim: self.dim.clone(), open, at, regions: Vec::new(), beings: Vec::new(), fresh: Vec::new(), layer: None };
        if !open && !self.was {
            return c;
        }
        // Asked of the file itself: the folder's listing may be late with the time of a file that is still open.
        let newer = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t + Duration::from_secs(2) >= UNIX_EPOCH + Duration::from_secs(self.since));
        let dir = self.dim.join("region");
        for f in region::files(&dir) {
            let k = (f.0, f.1);
            if !self.near.contains(&k) && newer(&dir.join(format!("r.{}.{}.mca", k.0, k.1))) {
                c.fresh.push(k);
            }
        }
        let written = |dir: &Path, k: Pos| -> Vec<Pos> {
            let path = dir.join(format!("r.{}.{}.mca", k.0, k.1));
            let Some(slots) = newer(&path).then(|| region::read_slots(&path).ok()).flatten() else { return Vec::new() };
            (0..1024).filter(|&i| slots[i].here() && slots[i].time as u64 + 1 >= self.since).map(|i| (k.0 * 32 + (i % 32) as i32, k.1 * 32 + (i / 32) as i32)).collect()
        };
        for k in self.near.iter().chain(&c.fresh) {
            let chunks = written(&dir, *k);
            if !chunks.is_empty() {
                c.regions.push((*k, chunks));
            }
        }
        // Mobs and things have files of their own: those round where one looks.
        c.beings = self.near.iter().take(4).flat_map(|k| written(&self.dim.join("entities"), *k)).collect();
        let players = ["players/data", "playerdata"].iter().flat_map(|d| std::fs::read_dir(self.world.join(d)).into_iter().flatten().flatten());
        if players.map(|e| e.path()).any(|p| newer(&p)) {
            c.layer = Some(marks::read(&self.world, &self.game, self.server));
        }
        c
    }
}

/// What changed: to the map and the 3D view.
pub(super) fn changed(w: &mut super::Win, c: Changes) {
    // A look at a world whose window is closed by now: another world's window is open (its players, its look).
    if c.world != w.dir {
        return;
    }
    w.live.busy = false;
    let (was, players) = (w.live.open, c.layer.is_some());
    (w.live.open, w.live.since) = (c.open, c.at);
    if let Some(layer) = c.layer {
        w.layer = layer;
    }
    // The things and mobs of the files written, read again where they are known: while it is played, and once after.
    if players || !(c.regions.is_empty() && c.beings.is_empty() && c.fresh.is_empty()) || (was && !c.open) {
        let dim = w.dims.iter().flatten().find(|d| d.dir == c.dim).map(|d| d.id.clone()).unwrap_or_default();
        super::things::written(w, &dim, &c.fresh, players);
    }
    let Some(map) = w.map.as_mut().filter(|m| m.dim.dir == c.dim) else { return };
    for k in c.fresh {
        map.present.insert(k);
    }
    super::view3d::moved(&mut w.solid, &c.beings);
    for (k, chunks) in c.regions {
        map.stale.insert(k);
        map.requeue = true;
        super::view3d::written(&mut w.solid, &chunks);
        super::spawn_view::written(&mut w.spawn_tops, &chunks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the game wrote to world A, told after A's window was closed and B's opened, changes nothing of B's.
    #[test]
    fn a_look_at_another_world_is_not_this_ones() {
        let root = crate::testkit::game_folder("live-other");
        for w in ["A", "B"] {
            std::fs::create_dir_all(root.join("saves").join(w).join("region")).unwrap();
        }
        let ctx = eframe::egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.open_world(&root.join("saves/B"));
        let w = app.world.win.as_mut().unwrap();
        w.live.busy = true;
        let mut layer = Layer::default();
        layer.players.push(Default::default());
        let from = |world: &str, layer: Layer| Changes { world: root.join("saves").join(world), dim: root.join("saves").join(world), open: true, at: 1, regions: Vec::new(), beings: Vec::new(), fresh: Vec::new(), layer: Some(layer) };
        changed(w, from("A", layer.clone()));
        assert!(w.layer.players.is_empty() && !w.live.open && w.live.busy, "A's look, B's window: nothing of it");
        changed(w, from("B", layer));
        assert!(w.layer.players.len() == 1 && w.live.open && !w.live.busy);
        drop(app);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Chunks written since are found by their times in the region's header; nothing while the world is closed.
    #[test]
    fn what_the_game_wrote() {
        let dir = crate::testkit::temp("live-world");
        let (dim, now) = (dir.join("w"), seconds(SystemTime::now()));
        std::fs::create_dir_all(dim.join("region")).unwrap();
        let mut header = vec![0u8; 8192 + 4096];
        // Chunk 5 written now, chunk 7 long ago.
        for (i, time) in [(5usize, now as u32), (7, 1000)] {
            header[i * 4..i * 4 + 4].copy_from_slice(&[0, 0, 2, 1]);
            header[4096 + i * 4..4096 + i * 4 + 4].copy_from_slice(&time.to_be_bytes());
        }
        std::fs::write(dim.join("region/r.-1.0.mca"), &header).unwrap();
        let ask = |was| Ask { world: dim.clone(), game: dir.clone(), server: false, dim: dim.clone(), near: vec![(-1, 0)], since: now - 60, was };
        assert!(ask(false).look().regions.is_empty());
        let c = ask(true).look();
        assert_eq!((c.open, c.regions, c.fresh.len()), (false, vec![((-1, 0), vec![(-27, 0)])], 0));
        let c = Ask { near: Vec::new(), ..ask(true) }.look();
        assert_eq!((c.fresh, c.regions.len()), (vec![(-1, 0)], 1));
    }

    /// A server that runs holds its world as the game does: what it saves is seen, with its own players' names, and once it
    /// has stopped nothing is looked at any more.
    #[cfg(windows)]
    #[test]
    fn what_a_running_server_wrote() {
        use crate::world::nbt::write::{V, file, gzip};
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("live-server");
        let (world, id) = (root.join("world"), "00000000-0000-0000-0000-000000000001");
        std::fs::create_dir_all(world.join("playerdata")).unwrap();
        std::fs::write(world.join("playerdata").join(format!("{id}.dat")), gzip(&file(V::C(vec![("Pos", V::List(6, vec![V::D(1.0), V::D(2.0), V::D(3.0)]))])))).unwrap();
        std::fs::write(root.join("usercache.json"), format!(r#"[{{"uuid":"{id}","name":"Ada"}}]"#)).unwrap();
        let ask = || Ask { world: world.clone(), game: root.clone(), server: true, dim: world.clone(), near: Vec::new(), since: seconds(SystemTime::now()) - 60, was: false };
        let lock = std::fs::OpenOptions::new().create_new(true).write(true).share_mode(0).open(world.join("session.lock")).unwrap();
        let c = ask().look();
        assert!(c.open);
        let layer = c.layer.expect("the players are read again");
        assert_eq!((layer.players[0].name.as_str(), layer.server), ("Ada", true));
        drop(lock);
        let c = ask().look();
        assert!(!c.open && c.layer.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}
