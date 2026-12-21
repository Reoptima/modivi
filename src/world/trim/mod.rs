//! The world window's trim (`world/mod.rs`), in three steps: a way to trim (`trim/ways.rs`: gentle, usual, strong;
//! the settings folded under «Настроить»), a look at the map, where what goes is greyed (a chunk's card and marking by
//! hand change its fate, `trim/hand.rs`, with Ctrl+Z), then the summary, the button and the question with a wait.
//! The trim itself runs in the background; its old files go to the backup and come back from the history.

mod hand;
mod trimflow;
mod ways;

pub(super) use hand::{card, draw_hand, flash, hand, painting, undo, framing, frame_target};
pub(super) use ways::DAYS;

use super::map::plate;
use super::{Win, count, dim_name, finds_text, mark_text, minutes_text};
use crate::App;
use crate::apply::Fix;
use crate::game::changes;
use crate::game::space::Maker;
use crate::ui::icons::Icon;
use crate::ui::*;
use crate::world::cut::{self, Area, Pos, Rules};
use crate::world::draw::{self, Colors, Dim};
use crate::world::marks::Mark;
use eframe::egui::{self, Color32, Rect, RichText, vec2};
use hand::{Flash, History, Tool, tools, undo_buttons};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use ways::{Set, put, tune, usual, way_of, ways};

/// How long the main button of the question waits before it can be pressed.
const WAIT: f64 = 3.0;

/// Why a chunk stays, in `Trim::codes` beside `draw::GOES` and the rest (for the line under the pointer); the
/// map draws these as they are.
const LONGER: u8 = 16; // players were there at least the time chosen
const RECENT: u8 = 17; // someone was there lately
const FINISHED: u8 = 18; // only the unfinished edges go, and the game finished this one
const UNREAD: u8 = 19; // it could not be read: nobody knows what is in it
const NEAR_PLAY: u8 = 20; // within the margin of where players stayed

/// The trim's state while the window is open.
pub(super) struct Trim {
    pub(super) rules: Rules,
    own: Option<Set>,         // the player's own way, kept to come back to after trying another
    pub(super) changed: u64, // the rules or the data changed: the plan is worked out again
    planned: (u64, f64),     // what the plan was worked out for, and when
    pub(super) plan: Option<cut::Plan>,
    land: u64,                // how much smaller the plan makes the land, as the window's head counts it (`land_freed`)
    pub(super) codes: draw::Codes,
    tool: Tool,
    brush: i32,                                   // around the chunk under the pointer, in chunks
    pub(super) asking: Option<f64>,               // the question before trimming: when it opened
    flow: trimflow::Flow,
    stop: Arc<AtomicBool>,
    pub(super) discard: bool,
    pub(super) trimming: Option<(usize, usize)>,  // region files done, of all
    result: Option<(String, bool)>,               // how the last trim went, and whether all of it went well
    began: Option<usize>,                         // the dimension the trim running began in (`Win::dim`)
    pub(super) foot: f32,                         // the height of the trim's summary and button, last frame
    pub(super) all_dims: bool,                    // the trim takes in every dimension of the world, not only the one shown
    pub(super) frame: Option<(Pos, Pos)>,                    // a frame being drawn to mark chunks by hand: where it began, where it is
    pub(super) anchor: Option<Pos>, // first click/Enter of a frame, until confirmed or cancelled
    more: Option<(Rect, bool, bool)>,             // the side's view, and whether what is in it goes on above, below it
    history: History,                             // the steps taken (and taken back) while the window is open
    shown: Option<usize>,                         // the dimension whose marks by hand are in `rules` (`Win::dim`)
    others: HashMap<usize, (HashSet<Pos>, HashSet<Pos>)>, // the other dimensions' marks by hand (pinned, picked)
    trimmed: bool,                                // a trim was done in this window: it is undone in the history of changes
    flash: Option<Flash>,                         // what a step taken back or again changed, said for a moment
    map_at: Rect,                                 // where the map was last frame: «Показать» fits the chunks in it
    pub(super) far: (i32, Maker),                 // how far finished land is made around a player here, and by whom
}

impl Default for Trim {
    fn default() -> Self {
        let far = chunks(crate::game::space::Far::default().land()); // the game's own until the game's settings are read
        let mut rules = Rules::default();
        put(&mut rules, usual(far.0));
        Trim {
            rules,
            own: None,
            changed: 1,
            planned: (0, 0.0),
            plan: None,
            land: 0,
            codes: HashMap::new(),
            tool: Tool::Look,
            brush: 0,
            asking: None,
            flow: Default::default(),
            stop: Arc::default(),
            discard: false,
            trimming: None,
            result: None,
            began: None,
            foot: 160.0,
            all_dims: false,
            frame: None,
            anchor: None,
            more: None,
            history: History::default(),
            shown: None,
            others: HashMap::new(),
            trimmed: false,
            flash: None,
            map_at: Rect::from_min_size(egui::Pos2::ZERO, vec2(800.0, 600.0)),
            far,
        }
    }
}

/// `Far::land` in the trim's numbers.
fn chunks((n, who): (u64, Maker)) -> (i32, Maker) {
    (n.min(i32::MAX as u64) as i32, who)
}

fn undo_note() -> String { t!("world_trim-ask-undo") }
fn progress_label(n: usize, all: usize) -> String { t!("world_trim-trimming", done = n, all = all) }
fn finishing() -> String { t!("world_trim-finishing") }

impl Trim {
    pub(super) fn cancel_frame(&mut self) -> bool {
        self.frame = None;
        self.anchor.take().is_some()
    }

    pub(super) fn marked_anywhere(&self) -> bool {
        !self.rules.keep.is_empty() || !self.rules.cut.is_empty() ||
            self.others.values().any(|(keep, cut)| !keep.is_empty() || !cut.is_empty())
    }

    fn other_rules(&self, dim: usize) -> Rules {
        let mut r = Rules { today: self.rules.today, ..Default::default() };
        put(&mut r, ways::set_of(&self.rules));
        r.keep = self.others.get(&dim).map(|m| m.0.clone()).unwrap_or_default();
        r
    }

    pub(super) fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub(super) fn reading(&mut self, dim: String) {
        self.flow = trimflow::Flow::start(dim);
        self.trimming = Some((0, 0));
    }

    pub(super) fn progress_step(&mut self, n: usize, all: usize) {
        self.trimming = Some((n, all));
        self.flow.phase = trimflow::Phase::Writing;
        (self.flow.processed, self.flow.total) = (n, all);
    }

    pub(super) fn confirm(ctx: &egui::Context, running: bool, world: &str) -> Option<bool> {
        let mut answer = None;
        let text = if running { t!("world_trim-close") } else { t!("world_trim-discard") };
        let (title, cancel, accept) = if running { trimflow::exit_labels() } else { (t!("world-tab-trim"), t!("common-cancel"), t!("common-close")) };
        let gone = dismissible(ctx, "trim-close", (ctx.content_rect().width() - 70.0).clamp(270.0, 590.0), &title, |ui| {
            ui.add(egui::Label::new(world).truncate());
            tinted(ui, ORANGE, |ui| point(ui, ORANGE, text));
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if primary(ui, true, &cancel, ACCENT).clicked() {
                    answer = Some(false);
                }
                if ui.button(accept).clicked() {
                    answer = Some(true);
                }
            });
        });
        answer.or(gone.then_some(false))
    }

    /// How far this game makes finished land around a player, once read (`game::space::Far::land`): a way chosen follows
    /// it, so the usual way keeps that much; the player's own settings stay as they are.
    pub(in crate::world) fn set_far(&mut self, far: (u64, Maker)) {
        let way = way_of(&self.rules, self.far.0);
        self.far = chunks(far);
        if let Some(s) = way.set(self.far.0) {
            put(&mut self.rules, s);
            self.changed += 1;
        }
    }
}

/// What the trim does with the chunk at `at`, and why, in words: on the trim's tab (`trimming`), once there is a
/// plan and the chunk's region is read. A mark by hand counts at once; the plan follows it a moment later.
pub(super) fn here(t: &Trim, trimming: bool, at: Pos) -> Option<String> {
    let p = t.plan.as_ref().filter(|_| trimming)?;
    let (region, i) = cut::split(at);
    let why = t.codes.get(&region)?[i];
    let r = &t.rules;
    if why == 0 {
        return None; // no chunk there
    }
    Some(if r.keep.contains(&at) {
        t!("world_trim-here-pinned")
    } else if p.goes(at) {
        match (r.cut.contains(&at), why) {
            (true, draw::IMPORTANT) => t!("world_trim-here-important"),
            (true, _) => t!("world_trim-here-picked"),
            _ => t!("world_trim-here-goes"),
        }
    } else if why == UNREAD {
        t!("world_trim-here-unreadable")
    } else if p.guarded(at) {
        t!("world_trim-here-guarded")
    } else {
        match why {
            FINISHED => t!("world_trim-here-finished"),
            RECENT => t!("world_trim-here-recent"),
            NEAR_PLAY => t!("world_trim-here-played", n = r.margin),
            _ => t!("world_trim-here-stays", n = r.minutes),
        }
    })
}

/// The trim's colours for the map: what it does with each chunk, while its tab is shown (`trimming`).
pub(super) fn codes(t: &Trim, trimming: bool) -> Option<&draw::Codes> {
    (trimming && !t.codes.is_empty()).then_some(&t.codes)
}

/// Land to show the map's colours on in the legend: grass, stone, sand, and water a few blocks deep.
const LAND: [Color32; 4] = [Color32::from_rgb(92, 148, 60), Color32::from_rgb(128, 128, 128), Color32::from_rgb(218, 206, 160), Color32::from_rgb(46, 86, 166)];

/// The trim's plate over the map, on its tab, where the map's tab has the layers and finding: «Отменить» and
/// «Повторить», then what its colours mean, each shown on a little land the way the map draws it. The marks by hand
/// only once there are any.
pub(super) fn over_map(ui: &mut egui::Ui, w: &mut Win, rect: Rect, space: Rect) {
    let back = if ui.visuals().dark_mode { Color32::from_rgb(22, 24, 28) } else { Color32::from_rgb(214, 218, 224) }; // as `world/map.rs` paints under the map
    w.trim.map_at = rect;
    let t = &w.trim;
    let by_hand = !t.rules.keep.is_empty() || !t.rules.cut.is_empty() || t.tool != Tool::Look;
    let mut keys = vec![(0, t!("world_trim-key-stays")), (draw::GOES, t!("world_trim-key-goes")), (draw::GUARDED, t!("world_trim-key-guarded"))];
    if by_hand {
        keys.extend([(draw::PINNED, t!("world_trim-key-pinned")), (draw::PICKED, t!("world_trim-key-picked"))]);
    }
    if t.plan.as_ref().is_some_and(|p| p.warned() > 0) {
        keys.push((draw::IMPORTANT, t!("world_trim-key-important")));
    }
    if t.plan.is_none() {
        keys.clear();
    }
    let mut press = None;
    plate(
        ui,
        "trim-key",
        |_| space.min,
        |ui| {
            ui.set_max_width((space.width() - 14.0).clamp(150.0, 255.0));
            // All of it scrolls in its space where that is lower than it (a low window, big text, long words).
            let height = (space.height() - 14.0).max(20.0);
            egui::ScrollArea::vertical().id_salt("trim-legend").min_scrolled_height(0.0).max_height(height).show(ui, |ui| {
                press = undo_buttons(ui, t);
                ui.spacing_mut().item_spacing.y = 4.0;
                for (code, text) in keys {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(10.0 * LAND.len() as f32, 16.0), egui::Sense::hover());
                        for (k, land) in LAND.iter().enumerate() {
                            let part = Rect::from_min_size(egui::pos2(r.left() + 10.0 * k as f32, r.top()), vec2(10.0, 16.0));
                            ui.painter().rect_filled(part, 0.0, draw::trim_look(code, *land, back));
                        }
                        ui.painter().rect_stroke(r, 2.0, egui::Stroke::new(1.0, Color32::from_gray(if ui.visuals().dark_mode { 140 } else { 115 })), egui::StrokeKind::Outside);
                        // On two lines where the map is narrow (the trim's, big text), not past its width.
                        ui.add(egui::Label::new(text).wrap());
                    });
                }
            });
        },
    );
    if let Some(back) = press {
        let now = ui.input(|i| i.time);
        undo(w, rect, back, now);
        ui.ctx().request_repaint();
    }
}

/// Each region file's size and time when it was read: a file changed since is left alone by the trim.
fn seen_of(areas: &HashMap<(i32, i32), Box<Area>>) -> HashMap<(i32, i32), (u64, Option<std::time::SystemTime>)> {
    areas.iter().map(|(k, a)| (*k, (a.len, a.modified))).collect()
}

/// All of a dimension the window does not show, for a trim of every dimension: the regions kept from the last time
/// (`worldcache`), the others read by several threads (one while the game is open would be the game's own world,
/// which the trim refuses anyway).
fn read_dim(d: &Dim, slice: Option<i32>, world: &Path, colors: &Colors, summary: Option<&(PathBuf, u64)>, stop: &AtomicBool) -> HashMap<(i32, i32), Box<Area>> {
    let mut areas: HashMap<(i32, i32), Box<Area>> = HashMap::new();
    if let Some((home, key)) = summary {
        let biome = |b: &str| colors.biomes.lock().map_or(0, |mut l| l.id(b)).checked_add(1).filter(|&k| k < 256).map_or(0, |k| k as u8);
        let structure = |s: &str| colors.structures.lock().map_or(0, |mut l| l.id(s));
        if let Some((kept, _)) = crate::world::cache::load(&crate::world::cache::path(home, world, &d.id), *key, slice, &d.dir, biome, structure) {
            areas.extend(kept.into_iter().map(|e| (e.key, e.area)));
        }
    }
    let rest: Vec<(i32, i32)> = d.regions.iter().copied().filter(|k| !areas.contains_key(k)).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let read = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 8) {
            s.spawn(|| {
                while let Some(&(rx, rz)) = rest.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    if stop.load(Ordering::Relaxed) { break; }
                    let a = Area::scan(&d.dir, rx, rz, Some(&colors.blueprints), |_, _, _, _| {});
                    if let Ok(mut r) = read.lock() {
                        r.push(((rx, rz), Box::new(a)));
                    }
                }
                cut::let_go();
            });
        }
    });
    areas.extend(read.into_inner().unwrap_or_default());
    areas
}

impl App {
    /// Starts the trim of the dimension shown, in the background. Whether the game is open, or the world in it, is
    /// asked there first, not in the window's thread: Windows' Restart Manager, asked who holds the game's jar, takes
    /// a tenth of a second. While it is, nothing is changed (`cut::Done::open`).
    pub(super) fn world_trim(&mut self) {
        let p = self.profile().cloned().unwrap_or_default();
        let (root, send) = (self.root.clone(), self.sender());
        let Some(w) = self.world.win.as_mut() else { return };
        let (Some(map), Some(plan)) = (&w.map, &w.trim.plan) else { return };
        if w.trim.trimming.is_some() || self.queue.busy() || !w.own || plan.chunks == 0 || w.trim.changed != w.trim.planned.0 {
            // The backup and the history are the game shown's: they keep files by their place in it. And only the plan
            // of the marks as they are now (the question can change them: «Не убирать важное»).
            return;
        }
        let seen = seen_of(&map.areas);
        let (dim, world, gone) = (map.dim.dir.clone(), w.dir.clone(), plan.gone.clone());
        // The other dimensions, if asked: by the same rules (pins count everywhere).
        let others: Vec<(Dim, Option<i32>, Vec<Mark>, usize)> = match (&w.dims, w.trim.all_dims) {
            (Some(ds), true) => ds.iter().enumerate().filter(|(_, d)| d.dir != dim).map(|(k, d)| (d.clone(), w.starts.get(&d.id).copied().flatten(), w.layer.marks.iter().filter(|m| m.dim == d.id).cloned().collect(), k)).collect(),
            _ => Vec::new(),
        };
        let rules: Vec<_> = others.iter().map(|o| w.trim.other_rules(o.3)).collect();
        w.trim.stop = Arc::default();
        let stop = w.trim.stop.clone();
        let (colors, summary) = (w.colors.clone(), w.summary.clone());
        w.trim.reading(map.dim.id.clone());
        (w.trim.result, w.trim.began) = (None, Some(w.dim));
        self.world.worker = Some(std::thread::spawn(move || {
            if crate::game::scan::game_running(&root, &p) || crate::share::world_pack::world_open(&world) {
                let done = cut::Done { open: true, ..Default::default() };
                return send(crate::Msg::World(super::Msg::Trimmed(world, Box::new(done), Vec::new())));
            }
            let step = |n, all| {
                send(crate::Msg::World(super::Msg::Step(world.clone(), n, all)));
                stop.load(Ordering::Relaxed)
            };
            // Session locks are cheap. Recheck the more expensive game probe periodically,
            // including after a long write or a slow read of another dimension.
            let checked = std::cell::Cell::new(std::time::Instant::now());
            let open = || {
                if crate::share::world_pack::world_open(&world) {
                    return true;
                }
                if checked.get().elapsed().as_secs() >= 3 {
                    checked.set(std::time::Instant::now());
                    return crate::game::scan::game_running(&root, &p);
                }
                false
            };
            // Each dimension a batch of its own in the history, in a folder no other batch has (`stamp_in`): one of the
            // same second would have its journal written over.
            let stamp = crate::apply::stamp_in(&root);
            let mut done = cut::apply(&root, &dim, &gone, &seen, &stamp, open, step);
            let mut stamps = Vec::new();
            if !done.steps.is_empty() {
                stamps.push(stamp);
            }
            for ((d, slice, marks, _), rules) in others.into_iter().zip(rules) {
                if done.stopped || done.cancelled {
                    break;
                }
                if stop.load(Ordering::Relaxed) {
                    done.cancelled = true;
                    break;
                }
                send(crate::Msg::World(super::Msg::TrimReading(world.clone(), d.id.clone())));
                let areas = read_dim(&d, slice, &world, &colors, summary.as_ref(), &stop);
                if stop.load(Ordering::Relaxed) {
                    done.cancelled = true;
                    break;
                }
                if crate::share::world_pack::world_open(&world) || crate::game::scan::game_running(&root, &p) {
                    done.stopped = true;
                    break;
                }
                let plan = cut::plan(&areas, &marks.iter().collect::<Vec<_>>(), &rules);
                if plan.chunks == 0 {
                    continue;
                }
                let s = crate::apply::stamp_in(&root);
                let more = cut::apply(&root, &d.dir, &plan.gone, &seen_of(&areas), &s, open, step);
                (done.chunks, done.freed, done.stopped) = (done.chunks + more.chunks, done.freed + more.freed, more.stopped);
                done.cancelled = more.cancelled;
                done.skipped.extend(more.skipped);
                if !more.steps.is_empty() {
                    done.steps.extend(more.steps);
                    stamps.push(s);
                }
            }
            // Count only bytes removed by this worker. A later game save must not change the result.
            send(crate::Msg::World(super::Msg::Trimmed(world, Box::new(done), stamps)));
        }));
    }

    pub(super) fn world_trimmed(&mut self, dir: &Path, done: cut::Done, stamps: &[String], now: f64) {
        self.world.worker.take();
        // A question about stopping no longer applies. Leave failures visible for review.
        self.world.ask_exit = false;
        if done.open || done.stopped || !done.skipped.is_empty() {
            self.world.after_stop = false;
        }
        if done.open {
            if let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) {
                w.trim.flow.finish(&done, Vec::new());
                (w.trim.trimming, w.trim.result) = (None, Some((t!("world_trim-game-open"), false)));
            }
            return;
        }
        let batches: Vec<PathBuf> = stamps.iter().map(|s| changes::backup_dir(&self.root).join(s)).filter(|b| b.is_dir()).collect();
        if let Some(b) = batches.last() {
            self.home.last = changes::batch(b).map(|b| (b, now));
        }
        let mut lines = vec![t!("world_trim-done", n = done.chunks, size = size_text(done.freed))];
        if !done.skipped.is_empty() {
            lines.push(t!("world_trim-skipped", n = done.skipped.len()));
        }
        if done.stopped {
            lines.push(t!("world_trim-stopped"));
        }
        if done.cancelled {
            lines.push(t!("world_trim-cancelled"));
        }
        let Some(w) = self.world.win.as_mut().filter(|w| w.dir == dir) else {
            let undo = batches.into_iter().map(Fix::Restore).collect();
            self.toast.push(crate::screens::dialogs::Toast::new(!done.skipped.is_empty() || done.stopped || done.cancelled, lines, undo, ts!("windows-undo")));
            return;
        };
        w.trim.flow.finish(&done, batches);
        let wrote = !done.steps.is_empty();
        w.trim.trimming = None;
        w.trim.result = Some((lines.join("\n"), done.skipped.is_empty() && !done.stopped && !done.cancelled));
        let began = w.trim.began.take();
        if done.chunks == 0 && done.skipped.is_empty() {
            return;
        }
        if wrote {
            let remains = |at: &Pos| {
                let (r, i) = cut::split(*at);
                !done.removed.get(&r).is_some_and(|b| b.get(i))
            };
            // The chunks picked by hand in the dimension trimmed are gone now; another dimension's picks (the map went
            // there meanwhile) were not trimmed and stay.
            match began.filter(|k| w.trim.shown != Some(*k)) {
                Some(k) => {
                    if let Some(o) = w.trim.others.get_mut(&k) {
                        o.1.retain(remains);
                    }
                }
                None => w.trim.rules.cut.retain(remains),
            }
            // What is written is undone in the history of changes, with its question; the steps before it are of a world
            // that is no more (as iD starts its history again once the edits are saved). Nothing written: the world is
            // as it was, and so are the steps.
            w.trim.history = History::default();
        }
        w.trim.trimmed |= wrote;
        Self::refresh_land(w);
    }

    fn refresh_land(w: &mut Win) {
        // The land's size in the head, as it is now: every dimension, as a trim of all of them changed the others too.
        for d in w.dims.iter_mut().flatten() {
            let files = crate::world::region::files(&d.dir.join("region"));
            (d.regions, d.bytes) = (files.iter().map(|f| (f.0, f.1)).collect(), draw::land_bytes(&d.dir));
        }
        // The regions trimmed are read again: what the map and the plan know of them is old. Known by their files, not
        // by the plan: the plan may be of other rules, or of another dimension, by now.
        if let Some(map) = w.map.as_mut() {
            let folder = map.dim.dir.join("region");
            let now = |(x, z): (i32, i32)| std::fs::metadata(folder.join(format!("r.{x}.{z}.mca"))).ok().map(|m| (m.len(), m.modified().ok()));
            let changed: Vec<(i32, i32)> = map.areas.iter().filter(|(k, a)| now(**k) != Some((a.len, a.modified))).map(|(k, _)| *k).collect();
            for k in changed {
                // Its finds are counted again when it is read again; its outline is old.
                if let Some(a) = map.areas.remove(&k) {
                    count(map, &a, false);
                }
                map.tiles.remove(&k);
                map.outline.remove(&k);
            }
            let files = crate::world::region::files(&map.dim.dir.join("region"));
            map.present = files.iter().map(|f| (f.0, f.1)).collect();
            (map.dim.regions, map.dim.bytes) = (files.iter().map(|f| (f.0, f.1)).collect(), draw::land_bytes(&map.dim.dir));
            (map.dirty, map.requeue) = (true, true);
        }
        w.space_checked = false;
        w.trim.plan = None;
        w.trim.changed += 1;
        // So are its things, mobs and traders: what was read is compared with the files.
        crate::world::things::written(w, "", &[], false);
    }
}

/// The trim's side, its steps from the top: the way to trim, its settings folded under «Настроить», marking by
/// hand. The plan is worked out here.
pub(super) fn side(ui: &mut egui::Ui, w: &mut Win, now: f64) {
    w.trim.more = None;
    section(ui, Icon::Trash, &t!("world_trim-title"));
    hint(ui, &t!("world_trim-title.text"));
    ui.add_space(8.0);
    if w.map.is_none() {
        return;
    }
    let dims = w.dims.as_ref().is_some_and(|d| d.len() > 1);
    let t = &mut w.trim;
    ways(ui, t);
    ui.add_space(4.0);
    tune(ui, t, dims);
    ui.add_space(6.0);
    tools(ui, t);
    plan(ui, w, now);
    // What is in the side goes on above or below what is seen of it (with «Настроить» open it does in a low window):
    // the foot fades that edge out, so a line cut there reads as "there is more", not as a line cut short.
    // A scroll area that moves up and down clips only along that: the side's own width is its `max_rect`'s.
    let (all, clip) = (ui.min_rect(), ui.clip_rect());
    let seen = Rect::from_x_y_ranges(ui.max_rect().x_range(), clip.y_range());
    let (above, below) = (all.top() < seen.top() - 1.0, all.bottom() > seen.bottom() + 1.0);
    w.trim.more = (above || below).then_some((seen, above, below));
}

/// The plan, worked out again when something changed (at most a few times a second while marking). While the world
/// is still being read, the plan of what is read so far is worked out every two seconds.
fn plan(ui: &egui::Ui, w: &mut Win, now: f64) {
    let Some(map) = w.map.as_mut() else { return };
    let t = &mut w.trim;
    let read = map.areas.len() == map.present.len();
    let wait = if read { 0.3 } else { 2.0 };
    if t.changed != t.planned.0 && now - t.planned.1 > wait {
        let marks: Vec<&Mark> = w.layer.marks.iter().filter(|m| m.dim == map.dim.id).collect();
        t.rules.today = draw::today();
        let plan = cut::plan(&map.areas, &marks, &t.rules);
        t.codes = codes_of(&map.areas, &plan, &t.rules);
        t.land = land_freed(&map.areas, &plan, &map.dim.dir);
        t.plan = Some(plan);
        t.planned = (t.changed, now);
        map.dirty = true;
    } else if t.changed != t.planned.0 {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait));
    }
}

/// Under the trim's settings: what would go and how much smaller the world gets, what speaks against it, and the
/// button. True: ask before trimming.
pub(super) fn foot(ui: &mut egui::Ui, w: &mut Win, running: bool, busy: bool) -> bool {
    let mut go = false;
    if let Some((seen, above, below)) = w.trim.more {
        let (fill, edge) = (ui.visuals().window_fill, 40.0);
        if below {
            fade(ui.painter(), Rect::from_min_max(egui::pos2(seen.left(), seen.bottom() - edge), seen.right_bottom()), fill);
        }
        if above {
            // The same fade upside down: clear at the bottom, the window's colour at the top.
            let r = Rect::from_min_max(seen.left_top(), egui::pos2(seen.right(), seen.top() + edge));
            let mut mesh = egui::Mesh::default();
            for (pos, c) in [(r.left_top(), fill), (r.right_top(), fill), (r.right_bottom(), Color32::TRANSPARENT), (r.left_bottom(), Color32::TRANSPARENT)] {
                mesh.colored_vertex(pos, c);
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(0, 2, 3);
            ui.painter().add(egui::Shape::mesh(mesh));
        }
    }
    let (Some(map), Some(plan)) = (w.map.as_ref(), &w.trim.plan) else { return false };
    let read = map.areas.len() == map.present.len();
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if !read {
            ui.horizontal(|ui| {
                crate::ui::spinner(ui);
                ui.add(egui::Label::new(t!("world-reading-n", done = map.areas.len(), all = map.present.len())).wrap());
            });
        }
        ui.label(RichText::new(t!("world_trim-plan-chunks", n = plan.chunks, all = plan.all)).strong());
        ui.label(t!("world_trim-plan-size", size = size_text(w.trim.land)));
        if w.trim.all_dims && w.dims.as_ref().is_some_and(|d| d.len() > 1) {
            ui.add(egui::Label::new(t!("world_trim-ask-all")).wrap()); // set under «Настроить», which may be folded
        }
        hint(ui, &t!("world_trim-plan-backup"));
        if plan.unreadable > 0 {
            hint(ui, &t!("world_trim-plan-unreadable", n = plan.unreadable));
        }
    });
    let mut act = None;
    if !plan.warnings.is_empty() {
        ui.add_space(6.0);
        let marks: Vec<&Mark> = w.layer.marks.iter().filter(|m| m.dim == map.dim.id).collect();
        act = important(ui, plan, &marks, w.trim.trimming.is_none());
    }
    if let Some((r, well)) = &w.trim.result {
        // Not green when something was left: the game open, files skipped, the trim stopped.
        ui.add(egui::Label::new(RichText::new(r).color(if *well { *GREEN } else { *ORANGE })).wrap());
    }
    ui.add_space(6.0);
    // The plan shown is the one the question shows and the trim does: not one a moment old.
    let ready = w.trim.anchor.is_none() && read && plan.chunks > 0 && !running && !busy && w.own && w.trim.changed == w.trim.planned.0;
    let b = green_button(Icon::Trash, 16.0, t!("world_trim-go")).min_size(vec2(0.0, 36.0)).corner_radius(10.0);
    let tip = if w.trim.anchor.is_some() {
        t!("world_trim-brush-frame.tip")
    } else if !w.own {
        t!("world_trim-go.elsewhere")
    } else if running {
        t!("world_trim-go.game")
    } else if busy {
        t!("world_trim-busy")
    } else if !read {
        t!("world_trim-go.reading")
    } else {
        t!("world_trim-go.none")
    };
    if ui.add_enabled(ready, b).on_disabled_hover_text(tip).clicked() {
        go = true;
    }
    let now = ui.input(|i| i.time);
    match act {
        Some(Act::Spare) => hand::spare(&mut w.trim, now),
        Some(Act::Show) => hand::show_important(w, now),
        None => {}
    }
    go
}

/// What a button of the warning about the chunks picked by hand asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Spare, // «Не убирать важное»
    Show,  // «Показать»
}

/// The warning about the chunks picked by hand that have something important (as `ui::banner` draws a warning): what
/// is there, then «Не убирать важное», which leaves them to the rules (so they stay), and «Показать», which takes the
/// map to them. `can`: the buttons may be pressed.
fn important(ui: &mut egui::Ui, plan: &cut::Plan, marks: &[&Mark], can: bool) -> Option<Act> {
    let color: Color32 = ORANGE.into();
    let mut act = None;
    egui::Frame::new()
        .fill(color.gamma_multiply(0.14))
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.55)))
        .corner_radius(12.0)
        .inner_margin(egui::Margin::symmetric(18, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(t!("world_trim-warn", n = plan.warned())).size(20.0).strong().color(color)).wrap());
            ui.add(egui::Label::new(warnings(plan, marks).join("\n")).wrap());
            ui.add_space(6.0);
            ui.add_enabled_ui(can, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().button_padding.x = 10.0; // both in one line of the side, in Russian at least
                    let spare = egui::Button::new((crate::ui::icons::atom(Icon::Pin, 16.0), t!("world_trim-spare"))).min_size(vec2(0.0, 30.0));
                    if ui.add(spare).tip(t!("world_trim-spare.tip")).clicked() {
                        act = Some(Act::Spare);
                    }
                    let show = egui::Button::new((crate::ui::icons::atom(Icon::Target, 16.0), t!("world_trim-show"))).min_size(vec2(0.0, 30.0));
                    if ui.add(show).tip(t!("world_trim-show.tip")).clicked() {
                        act = Some(Act::Show);
                    }
                });
            });
        });
    ui.add_space(8.0);
    act
}

/// How much smaller a plan makes the dimension's land, as the window's head counts it (`draw::land_bytes`): each
/// file of the region, of its creatures and of its villagers' places (`entities`, `poi`) keeps its header and the chunks
/// that stay, packed, or goes whole, as `cut::apply` writes it; a big chunk's own file goes with it. (`Plan::freed`
/// counts the big chunks' files by a share of their sum: this side tells the head's loss to the byte.)
fn land_freed(areas: &HashMap<(i32, i32), Box<Area>>, plan: &cut::Plan, dir: &Path) -> u64 {
    let sector = crate::world::region::SECTOR as u64;
    let shrink = |len: u64, here: &dyn Fn(usize) -> bool, sectors: &[u8; 1024], gone: &cut::Bits| {
        if !(0..1024).any(|i| here(i) && gone.get(i)) {
            return 0;
        }
        let kept: u64 = (0..1024).filter(|&i| here(i) && !gone.get(i)).map(|i| sectors[i] as u64).sum();
        if kept == 0 { len } else { len.saturating_sub((2 + kept) * sector) }
    };
    let mut freed = 0;
    for (&(rx, rz), gone) in &plan.gone {
        let Some(a) = areas.get(&(rx, rz)) else { continue };
        freed += shrink(a.len, &|i| a.state[i] & cut::HERE != 0, &a.sectors, gone);
        for (len, sectors) in &a.beside {
            freed += shrink(*len, &|i| sectors[i] > 0, sectors, gone);
        }
        for i in (0..1024).filter(|&i| a.state[i] & cut::BIG != 0 && gone.get(i)) {
            let (cx, cz) = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
            freed += std::fs::metadata(crate::world::region::external(&dir.join("region"), cx, cz)).map_or(0, |m| m.len());
        }
    }
    freed
}

/// What the trim does with each chunk of each region read, and why a chunk stays: for the map's colours and the line
/// under the pointer.
fn codes_of(areas: &HashMap<(i32, i32), Box<Area>>, plan: &cut::Plan, rules: &Rules) -> draw::Codes {
    let mut out = HashMap::new();
    let limit = rules.minutes as u64 * cut::MINUTE;
    for (&(rx, rz), a) in areas {
        let mut c = Box::new([0u8; 1024]);
        let gone = plan.gone.get(&(rx, rz));
        let guarded = plan.protected.get(&(rx, rz));
        let important = plan.important.get(&(rx, rz));
        let played = plan.played.get(&(rx, rz));
        for i in (0..1024).filter(|&i| a.state[i] & cut::HERE != 0) {
            let at = (rx * 32 + (i % 32) as i32, rz * 32 + (i / 32) as i32);
            c[i] = if rules.keep.contains(&at) {
                draw::PINNED
            } else if gone.is_some_and(|g| g.get(i)) {
                if important.is_some_and(|b| b.get(i)) {
                    draw::IMPORTANT
                } else if rules.cut.contains(&at) {
                    draw::PICKED
                } else {
                    draw::GOES
                }
            } else if a.state[i] & cut::READ == 0 {
                UNREAD
            } else if guarded.is_some_and(|g| g.get(i)) {
                draw::GUARDED
            } else if rules.edges {
                FINISHED
            } else if a.inhabited[i] as u64 >= limit {
                LONGER
            } else if played.is_some_and(|p| p.get(i)) {
                NEAR_PLAY
            } else {
                RECENT // under the time, so kept by the age
            };
        }
        out.insert((rx, rz), c);
    }
    out
}

/// What speaks against the chunks picked by hand, a line each.
fn warnings(plan: &cut::Plan, marks: &[&Mark]) -> Vec<String> {
    plan.warnings
        .iter()
        .map(|r| match r {
            cut::Reason::Time(t) => t!("world_trim-warn-time", time = minutes_text(*t)),
            cut::Reason::Mark(k) => marks.get(*k).map_or_else(String::new, |m| t!("world_trim-warn-mark", what = mark_text(m))),
            cut::Reason::Finds(f) if *f == 0 => t!("world_trim-warn-near"),
            cut::Reason::Finds(f) => t!("world_trim-warn-finds", what = finds_text(*f).join(", ")),
        })
        .collect()
}

/// The question before trimming: what goes, what speaks against it, where the old files go; the main button
/// waits a few seconds. Some(true): trim, Some(false): no, None: still asking. «Не убирать важное» in the warning
/// changes the plan: the question stays, with the new numbers, and its wait starts again; «Показать» closes it.
/// `waits`: whether a trim waits («Больше не ждать» under the button changes it).
pub(super) fn ask(ctx: &egui::Context, w: &mut Win, age: f64, waits: &mut Waits) -> Option<bool> {
    let (Some(plan), Some(map)) = (&w.trim.plan, &w.map) else { return Some(false) };
    if w.trim.changed == w.trim.planned.0 && plan.chunks == 0 {
        // Nothing left to take («Не убирать важное» kept every chunk picked): no question about taking none. The side
        // says why there is nothing to trim.
        return Some(false);
    }
    let (title, go, why, cancel) = (t!("world_trim-ask", name = &w.name), t!("world_trim-ask-go"), t!("world_trim-ask-wait"), t!("common-cancel"));
    let mut ask = WaitAsk {
        id: "world-ask",
        icon: (Icon::Trash, *ORANGE),
        title: &title,
        go: (Icon::Trash, &go, ACCENT),
        can: w.trim.changed == w.trim.planned.0 && plan.chunks > 0, // the plan of the marks as they are now
        left: (WAIT - age).max(0.0),
        wait: WAIT,
        why: &why,
        back: (&cancel, None),
        skip: Some((Waiting::Trim, *waits)),
    };
    let mut act = None;
    let answer = wait_ask(ctx, &mut ask, |ui| {
        ui.add_space(4.0);
        ui.add(egui::Label::new(t!("world_trim-ask-what", n = plan.chunks, place = dim_name(&map.dim.id), size = size_text(w.trim.land))).wrap());
        if w.trim.all_dims && w.dims.as_ref().is_some_and(|d| d.len() > 1) {
            ui.add(egui::Label::new(t!("world_trim-ask-all")).wrap());
        }
        ui.add_space(4.0);
        ui.add(egui::Label::new(t!("world_trim-ask-again")).wrap());
        if !plan.warnings.is_empty() {
            ui.add_space(6.0);
            let marks: Vec<&Mark> = w.layer.marks.iter().filter(|m| m.dim == map.dim.id).collect();
            act = important(ui, plan, &marks, true);
        }
        ui.add_space(4.0);
        hint(ui, &t!("world_trim-ask-backup"));
        hint(ui, &t!("world_trim-ask-undo"));
    });
    if let Some((_, w)) = ask.skip {
        *waits = w;
    }
    let now = ctx.input(|i| i.time);
    match act {
        Some(Act::Spare) => {
            hand::spare(&mut w.trim, now);
            w.trim.asking = Some(now);
            None
        }
        Some(Act::Show) => {
            hand::show_important(w, now);
            Some(false)
        }
        None => answer,
    }
}

#[cfg(test)]
mod tests {
    use super::hand::mark_chunk;
    use super::ways::{Way, way_of};
    use super::*;
    use crate::world::chunk;
    use crate::world::marks::Kind;
    use crate::world::nbt::write::{V, file};
    use crate::world::region::tests::{region, zlib};

    /// A made-up world in a temporary folder, read as the window reads it and planned by each way: the gentle one
    /// takes only the unfinished chunk; the usual one also what players hardly saw far from where they stayed; the
    /// strong one also what they hardly saw near it; the stronger one also what they saw for a few minutes, lately or
    /// long ago. Each takes at least what the one before takes. None takes what is near a player, what players spent
    /// long in, or what could not be read. Each chunk's reason is what the line under the pointer says; an age set by
    /// hand keeps what someone saw lately.
    #[test]
    fn ways_on_a_made_up_world() {
        let root = crate::testkit::temp("trim-ways");
        let dim = root.join("saves/W");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        let today: u16 = 20_000;
        let (old, lately) = ((today as u32 - 200) * 86_400, (today as u32 - 10) * 86_400);
        let chunk = |status: &'static str, minutes: i64| zlib(&file(V::C(vec![("DataVersion", V::I(3953)), ("Status", V::S(status)), ("InhabitedTime", V::L(minutes * 1200))])));
        let full = "minecraft:full";
        let chunks = [
            (0, chunk(full, 0), old),                     // nobody, next to where players stayed: strongly
            (1, chunk(full, 5), old),                     // five minutes long ago: only the stronger way takes it
            (2, chunk(full, 5), lately),                  // five minutes lately: the stronger way too; kept by an age
            (3, chunk("minecraft:features", 0), old),     // unfinished: every way takes it, by where players stayed too
            (4, chunk(full, 30), old),                    // half an hour: stays
            (5, chunk(full, 0), lately),                  // nobody, saved lately, near: strongly; kept by an age
            (6, zlib(b"not a chunk"), old),               // unreadable: stays
            (10, chunk(full, 0), old),                    // nobody, far from where players stayed: goes but gently
            (20 * 32 + 20, chunk(full, 0), old),          // where the player is
            (21 * 32 + 21, chunk("minecraft:features", 0), old), // unfinished, next to the player
        ];
        let made: Vec<(usize, u8, Vec<u8>, u32)> = chunks.iter().map(|(i, c, t)| (*i, 2, c.clone(), *t)).collect();
        std::fs::write(dim.join("region/r.0.0.mca"), region(&made)).unwrap();
        // The creatures beside: in the chunk that goes and in one that stays (they count as the world's land too).
        std::fs::create_dir_all(dim.join("entities")).unwrap();
        std::fs::write(dim.join("entities/r.0.0.mca"), region(&[(0, 2, zlib(b"a cow"), 7), (4, 2, zlib(b"a sheep and a cow"), 7)])).unwrap();
        // The region east of it: two chunks too big for it, each in its own file of a different size; the first goes
        // (nobody was there), the second stays (half an hour), so its share of their sum is not what goes.
        let big = |minutes: i64, pad: &str| zlib(&file(V::C(vec![("DataVersion", V::I(3953)), ("Status", V::S(full)), ("InhabitedTime", V::L(minutes * 1200)), ("Pad", V::S(pad))])));
        std::fs::write(dim.join("region/r.1.0.mca"), region(&[(0, 2 | 0x80, Vec::new(), old), (2, 2 | 0x80, Vec::new(), old)])).unwrap();
        std::fs::write(dim.join("region/c.32.0.mcc"), big(0, "x")).unwrap();
        std::fs::write(dim.join("region/c.34.0.mcc"), big(30, &"y".repeat(5000))).unwrap();
        let areas: HashMap<(i32, i32), Box<Area>> = [(0, 0), (1, 0)].into_iter().map(|(x, z)| ((x, z), Box::new(Area::scan(&dim, x, z, None, |_, _, _, _| {})))).collect();
        assert_eq!(areas[&(1, 0)].state[0] & (cut::BIG | cut::READ), cut::BIG | cut::READ, "the big chunk is read from its own file");
        let player = Mark { kind: Kind::Player, x: 20 * 16 + 5, y: 64, z: 20 * 16 + 5, ..Default::default() };
        let plan_of = |set: Set| {
            let mut rules = Rules { today, ..Default::default() };
            put(&mut rules, set);
            let p = cut::plan(&areas, &[&player], &rules);
            let codes = codes_of(&areas, &p, &rules);
            let gone: Vec<i32> = (0..32).filter(|&x| p.goes((x, 0))).collect();
            (p, codes, gone)
        };
        // The usual way with the land made two chunks around a player: what is within two chunks of the minutes stays.
        let (gentle, g_codes, g_gone) = plan_of(Way::Gentle.set(2).unwrap());
        let (usual, u_codes, u_gone) = plan_of(Way::Usual.set(2).unwrap());
        let (strong, s_codes, s_gone) = plan_of(Way::Strong.set(2).unwrap());
        let (stronger, st_codes, st_gone) = plan_of(Way::Stronger.set(2).unwrap());
        assert_eq!(g_gone, [3]);
        assert_eq!(u_gone, [3, 10]);
        assert_eq!(s_gone, [0, 3, 5, 10]);
        assert_eq!(st_gone, [0, 1, 2, 3, 5, 10]);
        for (weaker, stronger) in [(&gentle, &usual), (&usual, &strong), (&strong, &stronger)] {
            assert!(weaker.gone.iter().all(|(r, b)| (0..1024).filter(|&i| b.get(i)).all(|i| stronger.gone[r].get(i))), "each way takes at least what the one before takes");
        }
        // An age set by hand under «Настроить»: what someone saw lately stays, for that reason.
        let (_, a_codes, a_gone) = plan_of(Set { age: 90, ..Way::Stronger.set(2).unwrap() });
        assert_eq!(a_gone, [0, 1, 3, 10]);
        for p in [&gentle, &usual, &strong, &stronger] {
            assert!(!p.goes((20, 20)) && !p.goes((21, 21)), "near the player: kept, the unfinished chunk too");
        }
        // The unreadable chunk: by time it would go, so it is counted as kept for that; the edges never take it, nor
        // the margin around the half hour next to it.
        assert_eq!((gentle.unreadable, usual.unreadable, strong.unreadable, stronger.unreadable), (0, 0, 1, 1));
        let code = |c: &draw::Codes, i: usize| c[&(0, 0)][i];
        assert_eq!((code(&g_codes, 0), code(&g_codes, 3), code(&g_codes, 21 * 32 + 21)), (FINISHED, draw::GOES, draw::GUARDED));
        assert_eq!((code(&u_codes, 0), code(&u_codes, 5), code(&u_codes, 1), code(&u_codes, 3), code(&u_codes, 10)), (NEAR_PLAY, NEAR_PLAY, LONGER, draw::GOES, draw::GOES));
        let mut t = Trim::default();
        put(&mut t.rules, Way::Usual.set(2).unwrap());
        (t.plan, t.codes) = (Some(usual), u_codes);
        assert_eq!(here(&t, true, (0, 0)), Some(t!("world_trim-here-played", n = 2)));
        assert_eq!((code(&s_codes, 1), code(&s_codes, 4), code(&s_codes, 6), code(&s_codes, 20 * 32 + 20)), (LONGER, LONGER, UNREAD, draw::GUARDED));
        assert_eq!((code(&st_codes, 2), code(&st_codes, 5), code(&st_codes, 4)), (draw::GOES, draw::GOES, LONGER));
        assert_eq!((code(&a_codes, 2), code(&a_codes, 5), code(&a_codes, 4)), (RECENT, RECENT, LONGER));
        assert_eq!(code(&s_codes, 7), 0, "no chunk there");
        // What the side says the land loses is what the head loses once the trim is done: the region files, the
        // creatures' files beside them and the big chunk's own file, to the byte.
        assert!(strong.goes((32, 0)) && !strong.goes((34, 0)));
        let before = draw::land_bytes(&dim);
        assert_eq!(before, draw::land_bytes(&dim));
        let estimate = land_freed(&areas, &strong, &dim);
        assert!(estimate > 0 && estimate < before);
        assert_ne!(estimate, strong.freed, "a share of the big chunks' files would be off here");
        let done = cut::apply(&root, &dim, &strong.gone, &seen_of(&areas), "2026-11-16_10-00-00", || false, |_, _| false);
        assert!(done.skipped.is_empty() && done.chunks == strong.chunks);
        assert!(!dim.join("region/c.32.0.mcc").exists() && dim.join("region/c.34.0.mcc").exists());
        assert!(crate::world::region::read_slots(&dim.join("entities/r.0.0.mca")).is_ok_and(|s| !s[0].here() && s[4].here()), "the cow of the chunk that went went with it");
        assert_eq!(before - draw::land_bytes(&dim), estimate);
        assert_eq!(done.freed, estimate);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The line under the pointer and the chunk's card: the reason of the plan, and a choice by hand counts at once.
    #[test]
    fn here_and_the_card() {
        let mut a = Area::default();
        for i in [0, 31, 2, 25] {
            a.state[i] = cut::HERE | cut::READ | cut::FULL;
        }
        a.inhabited[31] = 10 * cut::MINUTE as u32; // farther than the usual margin (the game's own 12) from (0, 0)
        a.state[2] = cut::HERE; // unreadable
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        let mut t = Trim::default();
        let plan = cut::plan(&areas, &[], &t.rules);
        t.codes = codes_of(&areas, &plan, &t.rules);
        t.plan = Some(plan);
        assert_eq!(here(&t, false, (0, 0)), None, "only on the trim's tab");
        assert_eq!(here(&t, true, (0, 0)), Some(t!("world_trim-here-goes")));
        assert_eq!(here(&t, true, (31, 0)), Some(t!("world_trim-here-stays", n = 1)));
        assert_eq!(here(&t, true, (25, 0)), Some(t!("world_trim-here-played", n = 12)), "near where players stayed");
        assert_eq!(here(&t, true, (2, 0)), Some(t!("world_trim-here-unreadable")));
        assert_eq!(here(&t, true, (3, 0)), None, "no chunk there");
        assert_eq!(here(&t, true, (40, 0)), None, "a region not read");
        // «Не трогать» on the chunk that goes, then «Убрать» on the one that stays, then back to the rules.
        assert!(mark_chunk(&mut t.rules, (0, 0), Tool::Keep) && !mark_chunk(&mut t.rules, (0, 0), Tool::Keep));
        assert_eq!(here(&t, true, (0, 0)), Some(t!("world_trim-here-pinned")), "before the plan is made again");
        assert!(mark_chunk(&mut t.rules, (31, 0), Tool::Cut));
        assert!(mark_chunk(&mut t.rules, (0, 0), Tool::Cut) && t.rules.cut.contains(&(0, 0)) && !t.rules.keep.contains(&(0, 0)));
        let plan = cut::plan(&areas, &[], &t.rules);
        t.codes = codes_of(&areas, &plan, &t.rules);
        t.plan = Some(plan);
        assert_eq!(here(&t, true, (0, 0)), Some(t!("world_trim-here-picked")));
        assert_eq!(here(&t, true, (31, 0)), Some(t!("world_trim-here-important")), "players stayed 10 minutes there: important");
        assert!(mark_chunk(&mut t.rules, (31, 0), Tool::Erase) && t.rules.cut.len() == 1);
        assert_eq!(way_of(&t.rules, t.far.0), Way::Usual, "marking by hand leaves the way as it is");
    }

    /// The owner's case: a big piece of land picked by hand where nobody ever came, and a mod's buildings there with
    /// chests full of things and empty barrels to look at. A made-up world in a temporary folder, read as the window
    /// reads it: the same chests where players spent a minute are a warning, where they spent none they are not (the
    /// warning used to say «a chest with things, an opened chest» there). A shulker box is a warning anyway.
    #[test]
    fn no_warning_where_nobody_came() {
        let root = crate::testkit::temp("trim-nobody");
        let dim = root.join("saves/W");
        std::fs::create_dir_all(dim.join("region")).unwrap();
        let chest = || V::C(vec![("id", V::S("minecraft:chest")), ("x", V::I(3)), ("y", V::I(64)), ("z", V::I(3)), ("Items", V::List(10, vec![V::C(vec![("Slot", V::B(0)), ("id", V::S("minecraft:bread")), ("count", V::I(3))])]))]);
        let barrel = || V::C(vec![("id", V::S("minecraft:barrel")), ("x", V::I(5)), ("y", V::I(64)), ("z", V::I(5))]);
        let shulker = || V::C(vec![("id", V::S("minecraft:shulker_box")), ("x", V::I(7)), ("y", V::I(64)), ("z", V::I(7))]);
        let chunk = |ticks: i64, things: Vec<V<'static>>| zlib(&file(V::C(vec![("DataVersion", V::I(3953)), ("Status", V::S("minecraft:full")), ("InhabitedTime", V::L(ticks)), ("block_entities", V::List(10, things))])));
        let made = [
            (0, chunk(0, vec![chest(), barrel()])),    // a mod's house nobody came near
            (1, chunk(1200, vec![chest(), barrel()])), // the same, a minute of players near it
            (10, chunk(0, vec![shulker()])),           // a shulker box: never by itself
            (3, chunk(0, vec![])),                     // land
        ];
        std::fs::write(dim.join("region/r.0.0.mca"), region(&made.iter().map(|(i, c)| (*i, 2, c.clone(), 7)).collect::<Vec<_>>())).unwrap();
        let a = Area::scan(&dim, 0, 0, None, |_, _, _, _| {});
        assert_eq!((a.finds[0], a.finds[1], a.finds[10], a.finds[3]), (0, chunk::ITEMS | chunk::OPENED, chunk::SHULKER, 0));
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        let mut t = Trim::default();
        let pick = |t: &mut Trim, chunks: &[Pos]| {
            for &at in chunks {
                mark_chunk(&mut t.rules, at, Tool::Cut);
            }
            let p = cut::plan(&areas, &[], &t.rules);
            let warned: Vec<Pos> = p.important().collect();
            (p, warned)
        };
        let (p, warned) = pick(&mut t, &[(0, 0), (3, 0)]);
        assert!(p.warnings.is_empty() && warned.is_empty() && p.goes((0, 0)) && p.goes((3, 0)), "nobody came: no warning");
        let (p, mut warned) = pick(&mut t, &[(1, 0), (10, 0)]);
        warned.sort();
        assert_eq!(warned, [(1, 0), (10, 0)]);
        // The minute is the usual way's time too: that is said as well.
        assert_eq!(p.warnings, vec![cut::Reason::Time(cut::MINUTE), cut::Reason::Finds(chunk::ITEMS | chunk::OPENED | chunk::SHULKER)]);
        // Not picked by hand: the rules keep the chest's own chunk where players came, and the land around the shulker
        // box; the mod's house nobody came near goes like the land.
        // Without the margin around the minute, which would keep all of this little world.
        (t.rules.cut, t.rules.margin) = (HashSet::new(), 0);
        let p = cut::plan(&areas, &[], &t.rules);
        assert!(!p.goes((1, 0)) && !p.goes((10, 0)) && p.guarded((7, 0)), "kept");
        assert!(p.goes((0, 0)) && p.goes((3, 0)), "gone");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Не убирать важное»: of the chunks picked by hand, those with something important go back to the rules, which
    /// keep them; the others stay picked. One step: Ctrl+Z picks them again. On the map they are orange until then.
    #[test]
    fn sparing_the_important() {
        let mut a = Area::default();
        for i in 0..6 {
            a.state[i] = cut::HERE | cut::READ | cut::FULL;
        }
        a.inhabited[1] = 30 * cut::MINUTE as u32; // players stayed long
        a.finds[3] = chunk::BEACON;
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        let mut t = Trim::default();
        t.new_dim(0);
        let replan = |t: &mut Trim| {
            let p = cut::plan(&areas, &[], &t.rules);
            t.codes = codes_of(&areas, &p, &t.rules);
            (t.plan, t.planned.0) = (Some(p), t.changed);
        };
        for x in 0..6 {
            mark_chunk(&mut t.rules, (x, 0), Tool::Cut);
        }
        replan(&mut t);
        let p = t.plan.as_ref().unwrap();
        // The beacon guards 3 chunks around it: (0, 0) to (5, 0) are all near it, (1, 0) and (3, 0) have more.
        assert_eq!(p.warned(), 6);
        assert!((0..6).all(|x| t.codes[&(0, 0)][x] == draw::IMPORTANT));
        t.rules.radius = 0;
        replan(&mut t);
        let mut warned: Vec<Pos> = t.plan.as_ref().unwrap().important().collect();
        warned.sort();
        assert_eq!(warned, [(1, 0), (3, 0)]);
        assert_eq!((t.codes[&(0, 0)][0], t.codes[&(0, 0)][1], t.codes[&(0, 0)][3]), (draw::PICKED, draw::IMPORTANT, draw::IMPORTANT));
        hand::spare(&mut t, 1.0);
        assert!(!t.rules.cut.contains(&(1, 0)) && !t.rules.cut.contains(&(3, 0)) && t.rules.cut.len() == 4);
        assert_ne!(t.changed, t.planned.0, "the plan is old until it is made again: the trim waits for it");
        assert_eq!(t.flash.as_ref().map(|f| (f.text.clone(), f.area)), Some((t!("world_trim-spared", n = 2), Some((0, (1, 0), (3, 0))))));
        replan(&mut t);
        let p = t.plan.as_ref().unwrap();
        assert!(p.warnings.is_empty() && p.warned() == 0, "nothing left to warn of");
        assert!(!p.goes((1, 0)) && !p.goes((3, 0)) && p.goes((0, 0)) && p.chunks == 4, "the rules keep them");
        assert_eq!(t.step(true).0, t!("world_trim-undone", step = t!("world_trim-step-spare", n = 2)));
        assert!(t.rules.cut.contains(&(1, 0)) && t.rules.cut.contains(&(3, 0)), "picked again");
    }

    /// The warning about what was picked by hand and «Не убирать важное» are the same at every way: a beacon guards its
    /// land, players' half hour is important, the picked chunks are warned of, and spared they stay by the rules.
    #[test]
    fn the_warning_at_every_way() {
        let mut a = Area::default();
        for i in 0..6 {
            a.state[i] = cut::HERE | cut::READ | cut::FULL;
        }
        a.inhabited[1] = 30 * cut::MINUTE as u32;
        a.finds[3] = chunk::BEACON;
        a.state[5] = cut::HERE | cut::READ; // unfinished
        let areas: HashMap<(i32, i32), Box<Area>> = [((0, 0), Box::new(a))].into();
        for way in Way::ALL {
            let mut t = Trim::default();
            t.new_dim(0);
            put(&mut t.rules, way.set(t.far.0).unwrap());
            for x in 0..6 {
                mark_chunk(&mut t.rules, (x, 0), Tool::Cut);
            }
            let replan = |t: &mut Trim| {
                let p = cut::plan(&areas, &[], &t.rules);
                t.codes = codes_of(&areas, &p, &t.rules);
                (t.plan, t.planned.0) = (Some(p), t.changed);
            };
            replan(&mut t);
            let p = t.plan.as_ref().unwrap();
            assert_eq!((p.warned(), p.chunks), (6, 6), "{way:?}: all picked, all near the beacon");
            assert!(p.warnings.contains(&cut::Reason::Finds(chunk::BEACON)), "{way:?}");
            assert!(p.warnings.contains(&cut::Reason::Time(30 * cut::MINUTE)), "{way:?}: the half hour too");
            hand::spare(&mut t, 1.0);
            replan(&mut t);
            let p = t.plan.as_ref().unwrap();
            assert!(p.warnings.is_empty() && p.chunks == 0 && t.rules.cut.is_empty(), "{way:?}: spared, all stay");
            assert_eq!(way_of(&t.rules, t.far.0), way, "sparing leaves the way as it is");
        }
    }

    /// On the map, what stays is drawn as it is; what goes still shows its land, but dark (pale in the light
    /// theme) and a little red, and water there stays bluish, so the shore shows; what is kept by hand or for
    /// something near shows its land under a light tint.
    #[test]
    fn the_plan_on_the_land() {
        let apart = |a: Color32, b: Color32| (a.r() as i32 - b.r() as i32).abs() + (a.g() as i32 - b.g() as i32).abs() + (a.b() as i32 - b.b() as i32).abs();
        let deep = Color32::from_rgb(29, 54, 105); // `draw::WATER` twelve blocks deep
        for back in [Color32::from_rgb(22, 24, 28), Color32::from_rgb(214, 218, 224)] {
            for land in LAND {
                assert_eq!(draw::trim_look(0, land, back), land);
                assert_eq!(draw::trim_look(LONGER, land, back), land, "a reason to stay is no colour");
                let goes = draw::trim_look(draw::GOES, land, back);
                assert!(apart(goes, land) > 40, "told apart from the land that stays: {land:?} {goes:?}");
            }
            for land in &LAND[..3] {
                let goes = draw::trim_look(draw::GOES, *land, back);
                assert!(goes.r() > goes.g() && goes.r() > goes.b(), "a little red: {goes:?}");
            }
            for water in [LAND[3], deep] {
                let goes = draw::trim_look(draw::GOES, water, back);
                assert!(goes.b() > goes.r() && goes.b() > goes.g(), "water that goes is still bluish: {water:?} {goes:?}");
                for land in &LAND[..3] {
                    assert!(apart(goes, draw::trim_look(draw::GOES, *land, back)) > 30, "the shore shows: {water:?} by {land:?}");
                }
            }
            // What is picked by hand though something important is there: the warning's orange, told apart from the rest
            // that goes, on land and on water.
            for land in LAND {
                let important = draw::trim_look(draw::IMPORTANT, land, back);
                for other in [draw::PICKED, draw::GOES] {
                    assert!(apart(important, draw::trim_look(other, land, back)) > 30, "{other} on {land:?}: {important:?}");
                }
            }
            // The land shows through: two kinds of land stay two colours whatever the plan.
            for code in [draw::GOES, draw::PICKED, draw::IMPORTANT, draw::PINNED, draw::GUARDED] {
                assert_ne!(draw::trim_look(code, LAND[0], back), draw::trim_look(code, LAND[2], back), "{code}");
            }
        }
    }
    #[test]
    fn pinned_in_another_dimension() {
        let mut trim = Trim::default();
        trim.new_dim(1);
        trim.rules.keep.insert((0, 0));
        trim.rules.cut.insert((1, 0));
        trim.new_dim(0);
        assert!(trim.marked_anywhere());
        let mut area = Box::new(Area::default());
        area.state[..3].fill(cut::HERE | cut::READ);
        let areas = [((0, 0), area)].into();
        let plan = cut::plan(&areas, &[], &trim.other_rules(1));
        assert!(!plan.goes((0, 0)) && plan.goes((2, 0)));
        assert!(trim.other_rules(1).cut.is_empty());
        trim.new_dim(1);
        assert!(trim.rules.keep.contains(&(0, 0)) && trim.rules.cut.contains(&(1, 0)));
    }

}
