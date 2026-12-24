//! What the tests of several modules share: a fresh folder, a zip from its files, a mod as the scan makes it.

use crate::game::model::{Dep, Item, Kind, Local, Profile};
use eframe::egui::Color32;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// A new empty folder for one test, `<temp>/modivi-<name>-<process>`: tests write only in such folders. The name
/// is the test's own, so tests running at the same time do not meet.
pub fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("modivi-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Whether the disk of `dir` takes names that differ only in the case of their letters for one file: Windows does, and
/// most disks of a Mac. What the disk does is asked, not which system it is.
pub fn one_case(dir: &Path) -> bool {
    fs::write(dir.join("Case.probe"), "").unwrap();
    let one = dir.join("case.PROBE").exists();
    fs::remove_file(dir.join("Case.probe")).unwrap();
    one
}

/// The names in `dir` as the disk spells them, in order.
pub fn names(dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    all.sort();
    all
}

/// How well one colour reads on another (WCAG 2): from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let lum = |c: Color32| {
        let f = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    };
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A zip (a jar, a pack) at `path` with these files in it.
pub fn zip(path: &Path, files: &[(&str, &str)]) {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).unwrap();
    }
    let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
    for (name, text) in files {
        z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(text.as_bytes()).unwrap();
    }
    z.finish().unwrap();
}

/// A jar made of `files`, as bytes: to read, or to pack in another one.
pub fn jar(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, bytes) in files {
        z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(bytes).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// What a Fabric mod's own file says: its id (its name too) and version, for both sides, and that it provides
/// itself.
pub fn fabric(id: &str, version: &str) -> Local {
    Local { loaders: vec!["fabric".into()], id: id.into(), name: id.into(), version: version.into(), env: "*".into(), provides: vec![(id.into(), version.into())], ..Default::default() }
}

/// A game with Fabric Loader 0.20.1 on 26.3, as the official launcher lists it.
pub fn fabric_game() -> Profile {
    Profile { id: "fabric-loader-0.20.1-26.3".into(), mc: "26.3".into(), loader: "fabric".into(), loader_ver: "0.20.1".into(), ..Default::default() }
}

/// The file of a version of Mojang's own, by what tells it from a loader's: the game's class, and where its jar is.
pub const MOJANG: &str = r#"{"mainClass":"net.minecraft.client.main.Main","downloads":{"client":{}}}"#;

/// Puts version `id` with file `json` into the launcher's folder `root`.
pub fn version(root: &Path, id: &str, json: &str) {
    let dir = root.join("versions").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("{id}.json")), json).unwrap();
}

/// A switched-on mod of the list at `path`, as the scan makes it from what its file says.
pub fn item(path: &str, local: Local) -> Item {
    let file = Path::new(path).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
    Item { kind: Kind::Mod, path: path.into(), file, enabled: true, local, ..Default::default() }
}

/// A switched-on Fabric mod at `file`, with the mods it needs and breaks: (id, the versions that count).
pub fn fabric_mod(file: &str, id: &str, ver: &str, deps: &[(&str, &str)], breaks: &[(&str, &str)]) -> Item {
    let d = |l: &[(&str, &str)]| l.iter().map(|(i, r)| Dep { id: i.to_string(), any: vec![r.to_string()] }).collect();
    item(file, Local { depends: d(deps), breaks: d(breaks), ..fabric(id, ver) })
}

/// The window for a test: draws the app's frames as egui would, at a size in points, and gives what a screen reader
/// gets (AccessKit) from each.
pub struct Window {
    ctx: eframe::egui::Context,
    frame: eframe::Frame,
    time: f64,
    size: eframe::egui::Vec2,
    /// The display's scale (1.25: Windows' 125%).
    pub scale: f32,
    /// What the last frame painted.
    pub shapes: Vec<eframe::egui::epaint::ClippedShape>,
}

impl Window {
    pub fn new(ctx: &eframe::egui::Context, width: f32, height: f32) -> Window {
        ctx.enable_accesskit();
        Window { ctx: ctx.clone(), frame: eframe::Frame::_new_kittest(), time: 0.0, size: eframe::egui::vec2(width, height), scale: 1.0, shapes: Vec::new() }
    }

    /// One frame, with these events; what a screen reader is given.
    pub fn draw_with(&mut self, app: &mut crate::App, events: Vec<eframe::egui::Event>) -> eframe::egui::accesskit::TreeUpdate {
        self.time += 0.1;
        let screen = eframe::egui::Rect::from_min_size(eframe::egui::Pos2::ZERO, self.size);
        let mut input = eframe::egui::RawInput { time: Some(self.time), screen_rect: Some(screen), events, ..Default::default() };
        input.viewports.entry(eframe::egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(self.scale);
        let mut out = self.ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut self.frame));
        out.textures_delta.clear();
        self.shapes = std::mem::take(&mut out.shapes);
        out.platform_output.accesskit_update.take().expect("AccessKit is on")
    }

    pub fn draw(&mut self, app: &mut crate::App) -> eframe::egui::accesskit::TreeUpdate {
        self.draw_with(app, Vec::new())
    }

    pub fn ctx(&self) -> &eframe::egui::Context {
        &self.ctx
    }

    /// Time goes by without a frame (a message at the bottom grows older).
    pub fn later(&mut self, secs: f64) {
        self.time += secs;
    }

    /// Frames until `ready` finds in the tree what the test waits for (work done off the window's thread: the search's
    /// list, a folder read), or `secs` of real time went by; the last one's tree. A count of frames is no wait when the
    /// tests run side by side and the computer is busy.
    pub fn until(&mut self, app: &mut crate::App, secs: f64, ready: impl Fn(&eframe::egui::accesskit::TreeUpdate) -> bool) -> eframe::egui::accesskit::TreeUpdate {
        let start = std::time::Instant::now();
        loop {
            let t = self.draw(app);
            if ready(&t) || start.elapsed().as_secs_f64() > secs {
                return t;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Presses the button (or a card, or a folded group's heading) of this name, once the window has settled.
    pub fn press(&mut self, app: &mut crate::App, name: &str) {
        use eframe::egui::{Event, accesskit::{Action, ActionRequest, Role, TreeId}};
        let t = self.settle(app);
        let target_node = t.nodes.iter().find(|(_, n)| matches!(n.role(), Role::Button | Role::RadioButton | Role::DisclosureTriangle) && n.label() == Some(name)).unwrap_or_else(|| panic!("no «{name}»")).0;
        self.draw_with(app, vec![Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node, data: None })]);
    }

    /// A few frames (what moves settles), the last one's tree.
    pub fn settle(&mut self, app: &mut crate::App) -> eframe::egui::accesskit::TreeUpdate {
        for _ in 0..6 {
            self.draw(app);
        }
        self.draw(app)
    }
}

/// The node a screen reader hears by this name (a label, or a label's words).
pub fn node<'a>(t: &'a eframe::egui::accesskit::TreeUpdate, name: &str) -> Option<&'a eframe::egui::accesskit::Node> {
    t.nodes.iter().map(|(_, n)| n).find(|n| n.label() == Some(name) || n.value() == Some(name))
}

/// A world of `game_folder`, last played in game `version` at `played` (seconds), with a region of `size` bytes.
pub fn world(root: &Path, name: &str, version: &str, played: u64, size: usize) -> crate::world::mods::World {
    use crate::world::nbt::write::{V, file, gzip};
    let w = root.join("saves").join(name);
    fs::create_dir_all(w.join("region")).unwrap();
    let data = V::C(vec![("LastPlayed", V::L(played as i64 * 1000)), ("Version", V::C(vec![("Name", V::S(version))]))]);
    let level = w.join("level.dat");
    fs::write(&level, gzip(&file(V::C(vec![("Data", data)])))).unwrap();
    // The order of the worlds goes by the file's own time: written one by one, they would lie on both sides of a second.
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(played);
    fs::File::options().write(true).open(&level).unwrap().set_modified(at).unwrap();
    fs::write(w.join("region/r.0.0.mca"), vec![7; size]).unwrap();
    crate::world::mods::face(&w).unwrap()
}

/// A test game folder with Modivi's settings as a test wants them: never another launcher's game, no tour, no
/// update check, no welcome.
pub fn game_folder(name: &str) -> PathBuf {
    let root = temp(name);
    fs::create_dir_all(root.join("modivi")).unwrap();
    let settings = r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#;
    fs::write(root.join("modivi/settings.json"), settings).unwrap();
    root
}
