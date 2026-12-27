//! A world with its mods: a pack with the world in it and the mods it was played with (`export_world`), and such a
//! pack put into `saves` at a friend's (`put_world`); the window that picks the world. Packs themselves are
//! `share/pack.rs`.

use crate::game::changes::{self, Undo};
use crate::game::{doing, scan};
use crate::game::model::{Item, Kind, Report};
use crate::share::pack::{can_share, copy, copy_buf, downloads_dir, err, finish, free_name, link, needed, new_file, program, put_files, write_pack};
use crate::game::prefs;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek};
use std::path::{Path, PathBuf};

/// Puts world `folder` from a pack into `saves`: under its own name, or, when a world there has it, under a free
/// one ("Остров (2)"), never over another world. It is unpacked into Modivi's folder first and moved into `saves`
/// at the end, so a broken file or a full disk leaves no half world. Programs in it stay out (`pack::program`): the
/// game never runs them, but someone might open one from the world's folder. Its undo takes it into the backup.
pub fn put_world(root: &Path, pack: &Path, folder: &str, stamp: &str) -> Result<crate::apply::Done, String> {
    if !scan::plain_name(folder) {
        return Err(t!("world_share-odd"));
    }
    let saves = root.join("saves");
    let name = free_name(folder, |n| saves.join(n).exists());
    let tmp = prefs::home(root).join("unpacking").join(&name);
    let _ = fs::remove_dir_all(&tmp);
    let step = Undo { dir: "saves".into(), new: Some(name.clone()), ..Default::default() };
    let unpacked = unpack_world(pack, folder, &tmp).and_then(|skipped| {
        if !tmp.join("level.dat").is_file() {
            return Err(t!("world_share-odd"));
        }
        fs::create_dir_all(&saves).map_err(err)?;
        doing::intend(root, stamp, [step.clone()])?;
        changes::move_whole(&tmp, &saves.join(&name)).map_err(err)?;
        Ok(skipped)
    });
    if unpacked.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    let _ = fs::remove_dir(prefs::home(root).join("unpacking"));
    let skipped = unpacked?;
    let log = if skipped > 0 { t!("world_share-put-skipped", world = &name, n = skipped) } else { t!("world_share-put", world = &name) };
    Ok(crate::apply::Done { log, steps: vec![step], freed: 0 })
}

/// Unpacks world `folder` of a pack (`overrides/saves/<folder>/`, or where a map's archive keeps it: `world_roots`) into
/// `to`: `unpack`.
fn unpack_world(pack: &Path, folder: &str, to: &Path) -> Result<usize, String> {
    let mut zip = zip::ZipArchive::new(BufReader::new(File::open(pack).map_err(err)?)).map_err(crate::fault::zip)?;
    let roots = crate::share::pack::world_roots(&mut zip, &crate::share::pack::stem_of(pack));
    let prefix = roots.into_iter().find(|(f, _)| f == folder).ok_or_else(|| t!("world_share-odd"))?.1;
    unpack(&mut zip, &prefix, to, &mut |_| Ok(()))
}

/// The names in a zip, by their numbers, with '/' between the folders. A mod in Java on Windows may part them with '\'
/// (FTB Backups): so it is where no name has a '/' at all.
pub(crate) fn entry_names<R: Read + Seek>(zip: &zip::ZipArchive<R>) -> Vec<String> {
    let mut names: Vec<String> = zip.file_names().map(|n| n.map(|n| n.into_owned()).unwrap_or_default()).collect();
    if !names.iter().any(|n| n.contains('/')) {
        names.iter_mut().for_each(|n| *n = n.replace('\\', "/"));
    }
    names
}

/// Unpacks the world under `prefix` in a zip into `to`, but for the programs in it: how many were left out. Every part
/// of every path must be a plain name, a link in it comes out as a plain file, and no more comes out than the zip says it
/// holds. `step` hears of the bytes, and may stop it.
pub(crate) fn unpack<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, prefix: &str, to: &Path, step: &mut dyn FnMut(u64) -> Result<(), String>) -> Result<usize, String> {
    // The names first, without unpacking: the zip's other files are none of this.
    let names = entry_names(zip);
    let mine = || names.iter().enumerate().filter_map(|(k, n)| Some((k, n.strip_prefix(prefix)?)));
    let mut room: u64 = mine().filter_map(|(k, _)| zip.by_index_data(k).ok()).map(|f| f.size()).sum();
    let (mut buf, mut skipped) = (copy_buf(), 0);
    for (k, rest) in mine() {
        if rest.is_empty() || rest.ends_with('/') || rest == "session.lock" || rest.split('/').any(|p| p == "__MACOSX" || p.starts_with("._")) {
            continue;
        }
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.iter().any(|p| p.is_empty() || *p == "." || *p == ".." || p.contains(['\\', ':']) || p.chars().any(char::is_control)) {
            return Err(t!("world_share-odd"));
        }
        if program(rest) {
            skipped += 1;
            continue;
        }
        let mut f = zip.by_index(k).map_err(crate::fault::zip)?;
        let out = parts.iter().fold(to.to_path_buf(), |path, p| path.join(p));
        fs::create_dir_all(out.parent().unwrap_or(to)).map_err(err)?;
        let mut file = File::create(&out).map_err(err)?;
        copy(&mut f, &mut file, &mut buf, &mut |n| {
            room = room.checked_sub(n).ok_or_else(|| t!("world_share-odd"))?;
            step(n)
        })?;
    }
    Ok(skipped)
}

/// The mods to give with a world: those it was played with, of the switched-on ones here, and what they need in
/// turn. With `all`, or for a world that keeps no list of its mods, every switched-on mod. Also the names of the
/// mods it was played with that are not switched on here: those cannot go in.
pub fn world_mods(r: &Report, world: &str, all: bool) -> (HashSet<PathBuf>, Vec<String>) {
    let mods = |it: &Item| it.kind == Kind::Mod && can_share(it);
    let w = r.worlds.iter().find(|w| w.name == world && w.known);
    let Some(w) = w.filter(|_| !all) else {
        return (r.items.iter().filter(|it| mods(it)).map(|it| it.path.clone()).collect(), Vec::new());
    };
    let owners = crate::world::mods::Owners::new(&r.items);
    let (mut keep, mut lacking) = (HashSet::new(), Vec::new());
    for ns in &w.mods {
        let on: Vec<&PathBuf> = owners.of(ns).iter().map(|&i| &r.items[i]).filter(|it| mods(it)).map(|it| &it.path).collect();
        if on.is_empty() {
            lacking.push(owners.of(ns).first().map_or(ns.clone(), |&i| r.items[i].name().to_string()));
        }
        keep.extend(on.into_iter().cloned());
    }
    let extra: Vec<PathBuf> = needed(r, &keep).into_keys().collect();
    keep.extend(extra);
    lacking.sort();
    lacking.dedup();
    (keep, lacking)
}

/// Every file of a world but its lock: (its path inside the world, with '/'; where it is; how big). A folder that cannot
/// be read, or a link to somewhere else, is an error: the world would go out, or into a copy, without a part of it.
pub(crate) fn world_files(dir: &Path) -> Result<Vec<(String, PathBuf, u64)>, String> {
    let mut out = Vec::new();
    let mut todo = vec![(dir.to_path_buf(), String::new())];
    while let Some((at, inside)) = todo.pop() {
        for e in fs::read_dir(&at).map_err(err)? {
            let e = e.map_err(err)?;
            let kind = e.file_type().map_err(err)?;
            let name = e.file_name().to_string_lossy().into_owned();
            let rel = if inside.is_empty() { name } else { format!("{inside}/{name}") };
            if kind.is_dir() {
                todo.push((e.path(), rel));
            } else if kind.is_file() && rel != "session.lock" {
                out.push((rel, e.path(), e.metadata().map_err(err)?.len()));
            } else if kind.is_symlink() {
                return Err(t!("world_share-link", name = rel));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(out)
}

/// Is the world open in the game right now? The game locks the world's `session.lock` while it plays it, and Windows
/// holds others to that lock (`os::locked`). Elsewhere the lock only advises and cannot be seen, so a world counts as
/// open while the game runs in its game folder (`saves/<world>` in it) at all.
pub(crate) fn world_open(dir: &Path) -> bool {
    if cfg!(windows) {
        return crate::os::locked(&dir.join("session.lock"));
    }
    // There the game is found by its folder, not by its jar.
    dir.parent().and_then(Path::parent).is_some_and(|root| crate::os::game_running(root, Path::new("")))
}

/// Saves world `world` with the mods in `keep` as an .mrpack in `dir`: the mods as for a pack, the world's files
/// under `overrides/saves/<world>/`, where Prism and the Modrinth App look for worlds in a pack too. It is written
/// as a `.part` file and named only when whole. `step` hears (bytes done, bytes in all); `stop` stops it, and then
/// nothing is left behind (`Err(None)`).
pub fn export_world(r: &Report, root: &Path, world: &str, keep: &HashSet<PathBuf>, dir: &Path, stop: &std::sync::atomic::AtomicBool, step: &mut dyn FnMut(u64, u64)) -> Result<PathBuf, Option<String>> {
    if let Some(it) = r.busy_mod() {
        return Err(Some(t!("scan-unread", file = &it.file)));
    }
    let from = root.join("saves").join(world);
    if world_open(&from) {
        return Err(Some(t!("world_share-open", os = crate::os::NAME)));
    }
    if !from.is_dir() {
        return Err(Some(t!("world_share-gone")));
    }
    let files = world_files(&from).map_err(Some)?;
    if !files.iter().any(|f| f.0 == "level.dat") {
        return Err(Some(t!("world_share-gone")));
    }
    let items: Vec<&Item> = r.items.iter().filter(|it| keep.contains(&it.path) && can_share(it)).collect();
    let inside: u64 = items.iter().filter(|it| link(it).is_none()).map(|it| it.local.size).sum();
    let total = files.iter().map(|f| f.2).sum::<u64>() + inside;
    fs::create_dir_all(dir).map_err(|e| Some(err(e)))?;
    let path = new_file(dir, &t!("world_share-file", world = world, time = &crate::apply::stamp()[..16]), "mrpack");
    let mut done = 0u64;
    let mut tell = |n: u64| {
        if stop.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(String::new());
        }
        done += n;
        step(done, total);
        Ok(())
    };
    write_pack(path, |mut zip| {
        let list = put_files(&mut zip, items.iter().copied(), &mut tell)?;
        // The world's files are mostly packed already; the quickest packing still takes out the empty room in them.
        let (packed, mut buf) = (zip::write::SimpleFileOptions::default().compression_level(Some(1)), copy_buf());
        for (rel, at, size) in &files {
            zip.start_file(format!("overrides/saves/{world}/{rel}"), packed.large_file(*size >= u32::MAX as u64)).map_err(err)?;
            copy(&mut File::open(at).map_err(err)?, &mut zip, &mut buf, &mut tell)?;
        }
        finish(zip, world, &t!("world_share-summary", world = world), list, &r.profile)?;
        // Opened in the game while it was being saved: its files may have changed under the copy.
        if world_open(&from) {
            return Err(t!("world_share-open", os = crate::os::NAME));
        }
        Ok(())
    })
}

/// Giving a world with its mods: which world and which mods, then saving it, with how far it has got.
#[derive(Default)]
pub struct WorldOut {
    pick: Option<String>,                          // the world chosen
    all: bool,                                     // every switched-on mod goes in, not only the world's
    sizes: HashMap<String, (u64, usize)>,          // each world's size, measured in the background
    saving: Option<(std::sync::Arc<std::sync::atomic::AtomicBool>, u64, u64)>, // stop, bytes done, in all
    done: Option<Result<PathBuf, String>>,
}

/// A world being given, told to the window.
pub enum WorldEvent {
    Sizes(Vec<(String, u64, usize)>),
    Saving(u64, u64),
    Saved(Result<PathBuf, Option<String>>),
}

impl crate::App {
    /// Opens the window that gives a world with its mods, and measures the worlds in the background.
    pub(crate) fn open_world_share(&mut self) {
        let Some(r) = &self.report else { return };
        let pick = r.worlds.first().map(|w| w.name.clone());
        let (names, saves) = (r.worlds.iter().map(|w| w.name.clone()).collect::<Vec<_>>(), self.root.join("saves"));
        self.friends.world = Some(WorldOut { pick, ..Default::default() });
        self.spawn(move || {
            let sizes = names.into_iter().map(|n| {
                let (bytes, files) = crate::game::changes::size_of(&saves.join(&n));
                (n, bytes, files)
            });
            crate::Msg::Friends(crate::screens::server::Event::World(WorldEvent::Sizes(sizes.collect())))
        });
    }

    pub(crate) fn world_event(&mut self, e: WorldEvent) {
        let Some(w) = &mut self.friends.world else { return };
        match e {
            WorldEvent::Sizes(list) => w.sizes = list.into_iter().map(|(n, b, f)| (n, (b, f))).collect(),
            WorldEvent::Saving(done, total) => {
                if let Some(s) = &mut w.saving {
                    (s.1, s.2) = (done, total);
                }
            }
            WorldEvent::Saved(result) => {
                w.saving = None;
                match result {
                    Ok(path) => w.done = Some(Ok(path)),
                    Err(Some(e)) => w.done = Some(Err(e)),
                    Err(None) => {} // stopped by the player: back to choosing, nothing left behind
                }
            }
        }
    }

    /// Saves the chosen world with its mods into "Downloads", in the background.
    fn save_world(&mut self) {
        let (Some(r), Some(w)) = (&self.report, &mut self.friends.world) else { return };
        let Some(world) = w.pick.clone() else { return };
        let (keep, _) = world_mods(r, &world, w.all);
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        w.saving = Some((stop.clone(), 0, 0));
        w.done = None;
        let (r, root, tell) = (r.clone(), self.root.clone(), self.sender());
        std::thread::spawn(move || {
            let send = |e: WorldEvent| tell(crate::Msg::Friends(crate::screens::server::Event::World(e)));
            let mut told = std::time::Instant::now();
            let mut step = |done: u64, total: u64| {
                if told.elapsed() > std::time::Duration::from_millis(120) {
                    told = std::time::Instant::now();
                    send(WorldEvent::Saving(done, total));
                }
            };
            let result = export_world(&r, &root, &world, &keep, &downloads_dir(), &stop, &mut step);
            send(WorldEvent::Saved(result));
        });
    }

    pub(crate) fn world_window(&mut self, ctx: &eframe::egui::Context) {
        use crate::ui::*;
        use eframe::egui::{self, RichText};
        let (Some(r), Some(w)) = (&self.report, &mut self.friends.world) else { return };
        let (mut close, mut save, mut stop, mut show, mut back) = (false, false, false, None, false);
        let running = self.play.running;
        let closed = dialog(ctx, "world-share", 600.0, Some((Icon::Map, *GREEN)), &t!("world_share-title"), |ui| {
            hint(ui, &t!("world_share-about"));
            ui.add_space(6.0);
            if let Some((_, done, total)) = &w.saving {
                let part = *done as f32 / (*total).max(1) as f32;
                ui.add(egui::ProgressBar::new(part).text(t!("world_share-saving", done = size_text(*done), total = size_text(*total))).fill(ACCENT));
                ui.add_space(6.0);
                stop = ui.button(t!("common-stop")).clicked();
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
                return;
            }
            match &w.done {
                Some(Ok(path)) => {
                    ui.horizontal(|ui| {
                        crate::ui::icons::show(ui, Icon::Check, 20.0, GREEN);
                        ui.add(egui::Label::new(RichText::new(t!("world_share-saved", file = crate::game::changes::name(path))).strong().color(GREEN)).wrap());
                    });
                    ui.add(egui::Label::new(t!("world_share-send")).wrap());
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if primary(ui, true, &t!("world_share-show"), ACCENT).clicked() {
                            show = Some(path.clone());
                        }
                        close = ui.button(t!("common-close")).clicked();
                    });
                    return;
                }
                Some(Err(e)) => {
                    crate::ui::failure(ui, &t!("world_share-failed", error = crate::fault::told(e)), e, false);
                    ui.add_space(6.0);
                    back = ui.button(t!("common-back")).clicked();
                    return;
                }
                None => {}
            }
            if r.worlds.is_empty() {
                ui.label(t!("world_share-none"));
            }
            giving_way(ui, 220.0, |ui, room| egui::ScrollArea::vertical().max_height(room).roomy(ui, |ui| {
                for world in &r.worlds {
                    let size = w.sizes.get(&world.name).map_or_else(|| t!("world_share-measuring"), |(b, _)| size_text(*b));
                    if world_row(ui, world, &size, w.pick.as_ref() == Some(&world.name)).clicked() {
                        w.pick = Some(world.name.clone());
                    }
                }
            }));
            let Some(pick) = w.pick.clone() else {
                close = ui.button(t!("common-close")).clicked();
                return;
            };
            let known = r.worlds.iter().any(|x| x.name == pick && x.known);
            let (keep, lacking) = world_mods(r, &pick, w.all);
            let mut names: Vec<&str> = r.items.iter().filter(|it| keep.contains(&it.path)).map(|it| it.name()).collect();
            names.sort_by_cached_key(|n| n.to_lowercase());
            ui.add_space(6.0);
            card(ui, |ui| {
                let head = if known && !w.all { t!("world_share-mods", n = names.len()) } else { t!("world_share-mods-all", n = names.len()) };
                egui::CollapsingHeader::new(RichText::new(head).strong()).id_salt("world-mods").show(ui, |ui| {
                    ui.label(names.join(&t!("common-list-sep")));
                });
                if !known {
                    hint(ui, &t!("world_share-unknown"));
                } else {
                    crate::ui::tick(ui, &mut w.all, t!("world_share-all")).tip(t!("world_share-all.tip"));
                }
                if !lacking.is_empty() {
                    let lacking: Vec<&str> = lacking.iter().map(String::as_str).collect();
                    point(ui, ORANGE, RichText::new(t!("world_share-lacking", n = lacking.len(), names = short_list(&lacking, 6))).color(ORANGE));
                }
                crate::share::view::strangers_line(ui, &crate::share::pack::strangers(r, &keep));
            });
            if running {
                point(ui, ORANGE, t!("world_share-running"));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                save = primary(ui, true, &t!("world_share-save"), ACCENT).clicked();
                close = ui.button(t!("common-close")).clicked();
            });
        });
        if let Some(path) = show {
            crate::os::reveal(&path);
        }
        if stop {
            if let Some((s, _, _)) = &w.saving {
                s.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        } else if back {
            w.done = None;
        } else if save {
            self.save_world();
        } else if close || (closed && w.saving.is_none()) {
            self.friends.world = None;
        }
    }
}

#[test]
fn world_choice_for_reader() {
    use eframe::egui::{self, accesskit::{Role, Toggled}};
    let ctx = egui::Context::default();
    crate::ui::setup(&ctx);
    ctx.enable_accesskit();
    let mut out = ctx.run_ui(Default::default(), |ui| {
        world_row(ui, &crate::world::mods::World { name: "Sample".into(), ..Default::default() }, "2 MB", true);
    });
    out.textures_delta.clear();
    assert!(out.platform_output.accesskit_update.unwrap().nodes.iter().any(|(_, n)| {
        n.role() == Role::RadioButton && n.label() == Some("Sample") && n.toggled() == Some(Toggled::True)
    }));
}

/// A world to pick: its picture (as on the first page), its name and its size. The picked one is outlined green.
fn world_row(ui: &mut eframe::egui::Ui, world: &crate::world::mods::World, size: &str, picked: bool) -> eframe::egui::Response {
    use eframe::egui::{self, RichText, vec2};
    let resp = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()), |ui| {
        let v = ui.visuals();
        let hovered = ui.response().hovered();
        let fill = if picked { crate::ui::ACCENT.gamma_multiply(if v.dark_mode { 0.2 } else { 0.12 }) } else if hovered { v.widgets.hovered.weak_bg_fill } else { v.faint_bg_color };
        let line = if picked { crate::ui::ACCENT.gamma_multiply(0.8) } else { egui::Color32::TRANSPARENT };
        egui::Frame::new().fill(fill).stroke(egui::Stroke::new(1.5, line)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(32.0, 32.0), egui::Sense::hover());
                if world.picture.len() == crate::world::mods::BLOCKS * crate::world::mods::BLOCKS {
                    crate::screens::home::blocks(ui.painter(), r, &world.picture);
                } else {
                    crate::screens::home::landscape(ui.painter(), r, &world.name);
                }
                ui.add(egui::Label::new(RichText::new(world.shown()).strong()).truncate().selectable(false));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(size).small().weak()).selectable(false));
                });
            });
        });
    });
    ui.add_space(2.0);
    resp.response.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::RadioButton, ui.is_enabled(), picked, world.shown()));
    resp.response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::share::pack::{plan_import, worlds_in};
    use serde_json::json;
    use std::io::Write;

    /// A world as the game saves it: level.dat, a region file, a lock, and Fabric's list of the mods with things
    /// in it (here: "a").
    fn world(dir: &Path) {
        fs::create_dir_all(dir.join("region")).unwrap();
        fs::create_dir_all(dir.join("data/fabric")).unwrap();
        fs::write(dir.join("level.dat"), b"level").unwrap();
        fs::write(dir.join("session.lock"), "\u{2603}").unwrap();
        let region: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
        fs::write(dir.join("region/r.0.0.mca"), region).unwrap();
        let s = |b: &mut Vec<u8>, t: &str| {
            b.extend((t.len() as u16).to_be_bytes());
            b.extend(t.as_bytes());
        };
        let mut nbt = vec![10];
        s(&mut nbt, "");
        nbt.push(10);
        s(&mut nbt, "registries");
        nbt.push(9);
        s(&mut nbt, "block");
        nbt.push(8);
        nbt.extend(1i32.to_be_bytes());
        s(&mut nbt, "a:table");
        nbt.extend([0, 0]);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(&nbt).unwrap();
        fs::write(dir.join("data/fabric/registry_entries.dat"), gz.finish().unwrap()).unwrap();
    }

    /// A jar that needs other mods.
    fn jar_needing(path: &Path, id: &str, needs: &[&str]) {
        let depends: serde_json::Map<String, serde_json::Value> = needs.iter().map(|n| (n.to_string(), json!("*"))).collect();
        let meta = json!({"schemaVersion": 1, "id": id, "name": id.to_uppercase(), "version": "1.0.0", "depends": depends});
        crate::testkit::zip(path, &[("fabric.mod.json", &meta.to_string())]);
    }

    fn inside(pack: &Path) -> Vec<String> {
        let zip = crate::game::jar::open_jar(pack).unwrap();
        let mut names: Vec<String> = zip.file_names().map(|n| n.unwrap().into_owned()).collect();
        names.sort();
        names
    }

    /// A world goes out with the mods it was played with (and what they need), and comes in at a friend's next to
    /// his own world of the same name, mods and all, in one batch; undoing it takes the world away again.
    #[test]
    fn a_world_with_its_mods() {
        let base = crate::testkit::temp("world-share");
        let (from, to, out) = (base.join("from"), base.join("to"), base.join("out"));
        fs::create_dir_all(from.join("mods")).unwrap();
        fs::create_dir_all(to.join("mods")).unwrap();
        jar_needing(&from.join("mods/a.jar"), "a", &["lib"]); // its things are in the world
        jar_needing(&from.join("mods/lib.jar"), "lib", &[]); // a needs it
        jar_needing(&from.join("mods/minimap.jar"), "minimap", &[]); // not in the world
        world(&from.join("saves/Остров"));
        let p = crate::game::model::Profile { id: "t".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() };
        let mut r = scan::scan_local(&from, &p);
        scan::relations(&mut r);
        let names = |keep: &HashSet<PathBuf>| {
            let mut v: Vec<String> = keep.iter().map(|k| crate::game::changes::name(k)).collect();
            v.sort();
            v
        };
        let (keep, lacking) = world_mods(&r, "Остров", false);
        assert_eq!((names(&keep), lacking.len()), (vec!["a.jar".to_string(), "lib.jar".to_string()], 0));
        assert_eq!(names(&world_mods(&r, "Остров", true).0).len(), 3, "all the switched-on mods");

        // Saving: every byte counted, the lock left out, the mods not on Modrinth inside the file.
        let stop = std::sync::atomic::AtomicBool::new(false);
        let mut last = (0, 0);
        let pack = export_world(&r, &from, "Остров", &keep, &out, &stop, &mut |done, total| last = (done, total)).unwrap();
        assert!(last.0 == last.1 && last.1 > 300_000, "{last:?}");
        assert_eq!(
            inside(&pack),
            [
                "modrinth.index.json",
                "overrides/mods/a.jar",
                "overrides/mods/lib.jar",
                "overrides/saves/Остров/data/fabric/registry_entries.dat",
                "overrides/saves/Остров/level.dat",
                "overrides/saves/Остров/region/r.0.0.mca",
            ]
        );
        // Stopped halfway: nothing is left behind.
        let stopped = std::sync::atomic::AtomicBool::new(true);
        assert_eq!(export_world(&r, &from, "Остров", &keep, &base.join("out2"), &stopped, &mut |_, _| {}), Err(None));
        assert_eq!(fs::read_dir(base.join("out2")).unwrap().count(), 0);

        // Taking it: the friend has a world called «Остров» already, so this one becomes «Остров (2)».
        fs::create_dir_all(to.join("saves/Остров")).unwrap();
        fs::write(to.join("saves/Остров/level.dat"), b"mine").unwrap();
        let mine = scan::scan_local(&to, &p);
        let plan = plan_import(&pack, &mine).unwrap();
        assert_eq!(plan.world.as_deref(), Some("Остров"));
        let w = &plan.choices[0];
        assert!(w.group == ts!("share-group-world") && w.on && w.text.contains("«Остров (2)»"), "{w:?}");
        let mods: Vec<&str> = plan.choices[1..].iter().map(|c| c.text.as_str()).collect();
        assert_eq!(mods, ["A", "LIB"]);
        // «Отдельной установкой» brings the world too (it came without it), into a game folder of its own: there it
        // keeps its name.
        let alone = plan.alone.as_ref().expect("a way of its own");
        assert_eq!(alone.world.as_deref(), Some("Остров"));
        assert!(alone.choices.iter().any(|c| matches!(&c.fix, crate::apply::Fix::World { folder, .. } if folder == "Остров") && c.on), "{:?}", alone.choices);
        let new = base.join("new");
        let world_fix = &alone.choices.iter().find(|c| matches!(c.fix, crate::apply::Fix::World { .. })).unwrap().fix;
        crate::apply::apply(world_fix, &new, &p, "n", &Default::default()).unwrap();
        assert!(new.join("saves/Остров/level.dat").is_file(), "the world in the new installation");
        assert!(!plan.notes.iter().any(|n| n.contains("Настройки и прочие")), "the world's files are not «other files»: {:?}", plan.notes);
        let mut steps = Vec::new();
        for c in &plan.choices {
            steps.extend(crate::apply::apply(&c.fix, &to, &p, "s", &Default::default()).unwrap().steps);
        }
        crate::game::changes::write_journal(&to, "s", &steps);
        let theirs = to.join("saves/Остров (2)");
        assert_eq!(fs::read(theirs.join("region/r.0.0.mca")).unwrap(), fs::read(from.join("saves/Остров/region/r.0.0.mca")).unwrap());
        assert!(!theirs.join("session.lock").exists() && to.join("mods/a.jar").exists() && to.join("mods/lib.jar").exists());
        assert_eq!(fs::read(to.join("saves/Остров/level.dat")).unwrap(), b"mine", "his own world is untouched");
        assert!(!prefs::home(&to).join("unpacking").exists(), "nothing left halfway");

        // Undone: the world goes into the backup, his own stays.
        crate::game::changes::restore(&to, &crate::game::changes::backup_dir(&to).join("s"), "u").unwrap();
        assert!(!theirs.exists() && to.join("saves/Остров/level.dat").exists());
        assert!(crate::game::changes::backup_dir(&to).join("u/saves/Остров (2)/level.dat").exists());
        let _ = fs::remove_dir_all(&base);
    }

    /// A pack whose world tries to write outside its folder is refused, and leaves nothing behind; a folder
    /// without a level.dat is not a world.
    #[test]
    fn refuses_an_odd_world() {
        let base = crate::testkit::temp("world-odd");
        fs::create_dir_all(base.join("game")).unwrap();
        let pack = base.join("odd.mrpack");
        let mut z = zip::ZipWriter::new(File::create(&pack).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", opts).unwrap();
        z.write_all(json!({"formatVersion": 1, "name": "odd", "files": [], "dependencies": {"minecraft": "26.3"}}).to_string().as_bytes()).unwrap();
        for (name, body) in [("overrides/saves/W/level.dat", "x"), ("overrides/saves/W/../../../evil.txt", "evil"), ("overrides/saves/NoLevel/region/r.0.0.mca", "x")] {
            z.start_file(name, opts).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let mut zip = crate::game::jar::open_jar(&pack).unwrap();
        assert_eq!(worlds_in(&mut zip, "odd"), [("W".to_string(), 1 + 4, 0)]);
        assert!(put_world(&base.join("game"), &pack, "W", "w").is_err());
        assert!(put_world(&base.join("game"), &pack, "../W", "w").is_err());
        assert!(!base.join("evil.txt").exists() && !base.join("game/saves/W").exists());
        assert!(!prefs::home(&base.join("game")).join("unpacking").exists());
        assert_eq!(free_name("W", |n| ["W", "W (2)"].contains(&n)), "W (3)");
        for bad in ["", ".", "..", ".hidden", "a/b", "a\\b", "C:", "con."] {
            assert!(!scan::plain_name(bad), "{bad}");
        }
        let _ = fs::remove_dir_all(&base);
    }

    /// A world comes without the programs put into it (a game never runs them, someone might open one): the rest of
    /// it comes whole, and both the question before and the line after say how many were left out.
    #[test]
    fn a_world_comes_without_programs() {
        let base = crate::testkit::temp("world-programs");
        fs::create_dir_all(base.join("game")).unwrap();
        let pack = base.join("w.mrpack");
        let mut z = zip::ZipWriter::new(File::create(&pack).unwrap());
        let opts = zip::write::SimpleFileOptions::default();
        z.start_file("modrinth.index.json", opts).unwrap();
        z.write_all(json!({"formatVersion": 1, "name": "w", "files": [], "dependencies": {"minecraft": "26.3"}}).to_string().as_bytes()).unwrap();
        let files = [
            ("level.dat", "level"),
            ("region/r.0.0.mca", "region"),
            ("datapacks/d.zip", "pack"),
            ("Читы.exe", "MZ"),
            ("start.BAT", "@echo off"),
            ("mods/x.jar", "PK"),
            ("Tools/Evil.app/Contents/MacOS/evil", "\u{7f}ELF"),
        ];
        for (name, body) in files {
            z.start_file(format!("overrides/saves/W/{name}"), opts).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let mut zip = crate::game::jar::open_jar(&pack).unwrap();
        assert_eq!(worlds_in(&mut zip, "odd"), [("W".to_string(), (5 + 6 + 4) as u64, 4)], "the programs are not counted in its size");
        let plan = plan_import(&pack, &Report::default()).unwrap();
        assert!(plan.notes.contains(&t!("share-world-programs", world = "W", n = 4)), "{:?}", plan.notes);
        let done = put_world(&base.join("game"), &pack, "W", "w").unwrap();
        assert_eq!(done.log, t!("world_share-put-skipped", world = "W", n = 4));
        let w = base.join("game/saves/W");
        assert!(w.join("level.dat").is_file() && w.join("region/r.0.0.mca").is_file() && w.join("datapacks/d.zip").is_file());
        assert!(!w.join("Читы.exe").exists() && !w.join("start.BAT").exists() && !w.join("mods").exists() && !w.join("Tools").exists());
        let _ = fs::remove_dir_all(&base);
    }

    /// The game's `saves` may be a link to another disk: the world is copied there then. (Linux has such a disk always;
    /// elsewhere `MODIVI_FAR` names a folder on one.)
    #[test]
    fn a_world_goes_to_saves_on_another_disk() {
        let Some(far) = std::env::var_os("MODIVI_FAR").map(PathBuf::from).or_else(|| Some("/dev/shm".into()).filter(|p: &PathBuf| p.is_dir())) else { return };
        let base = crate::testkit::temp("world-far");
        let far = far.join(format!("modivi-world-far-{}", std::process::id()));
        fs::create_dir_all(&far).unwrap();
        fs::create_dir_all(base.join("game")).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&far, base.join("game/saves")).unwrap();
        #[cfg(windows)]
        assert!(std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(base.join("game").join("saves")).arg(&far).output().unwrap().status.success());
        let pack = base.join("W.zip");
        let mut z = zip::ZipWriter::new(File::create(&pack).unwrap());
        for f in ["W/level.dat", "W/region/r.0.0.mca"] {
            z.start_file(f, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"level").unwrap();
        }
        z.finish().unwrap();
        let put = put_world(&base.join("game"), &pack, "W", "w").map(|d| d.steps);
        let there = far.join("W/region/r.0.0.mca").is_file();
        let _ = fs::remove_dir_all(&far);
        assert!(put.is_ok() && there, "{put:?}");
        assert!(!base.join("game/modivi/unpacking").exists());
        let _ = fs::remove_dir_all(&base);
    }

    /// A world from a site of maps, a plain .zip: in a folder of the archive or at its top (then named after the file).
    /// It goes in as a world from a pack does: without programs, the Mac's leavings and what lies outside it; a copy of
    /// it kept in its folder comes with it. An archive with no world in it is not a pack, as before.
    #[test]
    fn a_world_from_a_site_of_maps() {
        let base = crate::testkit::temp("world-zip");
        let game = base.join("game");
        fs::create_dir_all(game.join("saves")).unwrap();
        let zip = |name: &str, files: &[(&str, &str)]| {
            let path = base.join(name);
            let mut z = zip::ZipWriter::new(File::create(&path).unwrap());
            for (n, body) in files {
                z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
                z.write_all(body.as_bytes()).unwrap();
            }
            z.finish().unwrap();
            path
        };
        let island = zip("Остров v1.2.zip", &[
            ("readme.txt", "how to play"),
            ("Остров/level.dat", "level"),
            ("Остров/region/r.0.0.mca", "region"),
            ("Остров/backup/Old/level.dat", "old"),
            ("Остров/start.bat", "@echo off"),
            ("__MACOSX/Остров/._level.dat", "mac"),
        ]);
        let plan = plan_import(&island, &Report::default()).unwrap();
        assert_eq!((plan.world.as_deref(), plan.choices.len()), (Some("Остров"), 1));
        assert!(matches!(&plan.choices[0].fix, crate::apply::Fix::World { folder, .. } if folder == "Остров"));
        assert!(plan.notes.contains(&t!("share-world-programs", world = "Остров", n = 1)), "{:?}", plan.notes);
        put_world(&game, &island, "Остров", "w").unwrap();
        let w = game.join("saves/Остров");
        assert!(w.join("level.dat").is_file() && w.join("region/r.0.0.mca").is_file() && w.join("backup/Old/level.dat").is_file());
        assert!(!w.join("start.bat").exists() && !w.join("readme.txt").exists() && !game.join("saves/__MACOSX").exists());

        let sky = zip("Sky Map.zip", &[("level.dat", "level"), ("region/r.0.0.mca", "region"), ("__MACOSX/._level.dat", "mac")]);
        let plan = plan_import(&sky, &Report::default()).unwrap();
        assert_eq!(plan.world.as_deref(), Some("Sky Map"));
        put_world(&game, &sky, "Sky Map", "w").unwrap();
        let w = game.join("saves/Sky Map");
        assert!(w.join("level.dat").is_file() && w.join("region/r.0.0.mca").is_file() && !w.join("__MACOSX").exists());

        let notes = zip("notes.zip", &[("readme.txt", "hi")]);
        assert_eq!(plan_import(&notes, &Report::default()).err(), Some(t!("share-no-index")));
        let _ = fs::remove_dir_all(&base);
    }

    /// A world open in the game is not packed: the game locks its session.lock, and Windows holds others to that.
    #[cfg(windows)]
    #[test]
    fn a_world_open_in_the_game_waits() {
        let base = crate::testkit::temp("world-open");
        world(&base.join("saves/W"));
        assert!(!world_open(&base.join("saves/W")));
        let lock = File::options().read(true).write(true).open(base.join("saves/W/session.lock")).unwrap();
        lock.lock().unwrap();
        assert!(world_open(&base.join("saves/W")));
        let r = Report::default();
        let stop = std::sync::atomic::AtomicBool::new(false);
        assert!(matches!(export_world(&r, &base, "W", &HashSet::new(), &base.join("out"), &stop, &mut |_, _| {}), Err(Some(_))));
        drop(lock);
        // Opened in the game while it is being saved: its copy may be torn, so nothing is left, as if it had been
        // open from the start.
        let (out, mut held) = (base.join("out-later"), None);
        let got = export_world(&r, &base, "W", &HashSet::new(), &out, &stop, &mut |_, _| {
            if held.is_none() {
                let f = File::options().read(true).write(true).open(base.join("saves/W/session.lock")).unwrap();
                f.lock().unwrap();
                held = Some(f);
            }
        });
        assert_eq!(got, Err(Some(t!("world_share-open", os = crate::os::NAME))));
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);
        drop(held);
        let _ = fs::remove_dir_all(&base);
    }
}
