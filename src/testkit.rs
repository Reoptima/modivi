//! What the tests of several modules share: a fresh folder, a zip from its files, a mod as the scan makes it.

use crate::game::model::{Dep, Item, Kind, Local, Profile};
use eframe::egui::Color32;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// A new empty folder for one test, `<temp>/modivi-<name>-<process>`: tests write only in such folders. The name
/// is the test's own, so tests running at the same time do not meet. It goes away with the test's thread.
pub fn temp(name: &str) -> PathBuf {
    struct Mine(Vec<PathBuf>);
    impl Drop for Mine {
        fn drop(&mut self) {
            for dir in &self.0 {
                // A thread the test left behind may still be reading there.
                for _ in 0..20 {
                    if fs::remove_dir_all(dir).is_ok() || !dir.exists() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        }
    }
    thread_local!(static MINE: std::cell::RefCell<Mine> = const { std::cell::RefCell::new(Mine(Vec::new())) });
    let dir = std::env::temp_dir().join(format!("modivi-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    MINE.with_borrow_mut(|m| m.0.push(dir.clone()));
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

/// A mod's jar with code: its description (`fabric.mod.json`), the classes it has, those each of them names, and the jars
/// packed inside.
pub fn coded(about: &str, has: &[&str], names: &[&str], inside: &[(&str, &[u8])]) -> Vec<u8> {
    let (code, files) = (compiled(names), has.iter().map(|n| format!("{n}.class")).collect::<Vec<_>>());
    let mut all: Vec<(&str, &[u8])> = vec![("fabric.mod.json", about.as_bytes())];
    all.extend(files.iter().map(|f| (f.as_str(), code.as_slice())));
    all.extend(inside);
    jar(&all)
}

/// A compiled class that names others, as far as the table of names it begins with: with a long number there too.
pub fn compiled(names: &[&str]) -> Vec<u8> {
    let mut b = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65];
    b.extend((names.len() as u16 * 2 + 3).to_be_bytes());
    b.extend([5, 0, 0, 0, 0, 0, 0, 0, 9]);
    for (i, n) in names.iter().enumerate() {
        b.push(1);
        b.extend((n.len() as u16).to_be_bytes());
        b.extend(n.as_bytes());
        b.push(7);
        b.extend((i as u16 * 2 + 3).to_be_bytes());
    }
    b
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
    /// How soon it asked for the next one.
    pub next: std::time::Duration,
}

impl Window {
    pub fn new(ctx: &eframe::egui::Context, width: f32, height: f32) -> Window {
        ctx.enable_accesskit();
        Window { ctx: ctx.clone(), frame: eframe::Frame::_new_kittest(), time: 0.0, size: eframe::egui::vec2(width, height), scale: 1.0, shapes: Vec::new(), next: Default::default() }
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
        self.next = out.viewport_output[&eframe::egui::ViewportId::ROOT].repaint_delay;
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
    /// list, a folder read), or `secs` of real time went by, never less than a minute; the last one's tree. A count of
    /// frames is no wait when the tests run side by side and the computer is busy.
    pub fn until(&mut self, app: &mut crate::App, secs: f64, ready: impl Fn(&eframe::egui::accesskit::TreeUpdate) -> bool) -> eframe::egui::accesskit::TreeUpdate {
        let start = std::time::Instant::now();
        loop {
            let t = self.draw(app);
            if ready(&t) || start.elapsed().as_secs_f64() > secs.max(60.0) {
                return t;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Whether the window comes to rest, within a minute: 20 frames in a row that ask for the next one in `least` seconds
    /// or later. What is read off its thread is to come first, and what moves to stand still. One frame would tell
    /// nothing: every few seconds the window asks whether the game is open (`App::upkeep`), and the answer wakes it in
    /// whichever frame it comes, on macOS a good many later.
    pub fn rests(&mut self, app: &mut crate::App, least: f64) -> bool {
        let start = std::time::Instant::now();
        let mut calm = 0;
        while calm < 20 && start.elapsed().as_secs() < 60 {
            self.draw(app);
            calm = if self.next.as_secs_f64() >= least { calm + 1 } else { 0 };
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        calm == 20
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

/// Where what is called so is drawn (a window's own node has its title's name, but no place).
pub fn place(t: &eframe::egui::accesskit::TreeUpdate, name: &str) -> Option<eframe::egui::accesskit::Rect> {
    t.nodes.iter().map(|(_, n)| n).filter(|n| n.label() == Some(name) || n.value() == Some(name)).find_map(|n| n.bounds())
}

/// Whether the words and the button of a row are at one height (their middles).
pub fn level(t: &eframe::egui::accesskit::TreeUpdate, words: &str, button: &str) -> bool {
    let mid = |name: &str| place(t, name).map(|r| (r.y0 + r.y1) / 2.0).unwrap_or_else(|| panic!("no «{name}»"));
    (mid(words) - mid(button)).abs() < 1.5
}

/// Whether all these are drawn whole in a window this high.
pub fn on_screen(t: &eframe::egui::accesskit::TreeUpdate, tall: f32, names: &[String]) {
    for name in names {
        let b = t.nodes.iter().rev().map(|(_, n)| n).filter(|n| n.label() == Some(name) || n.value() == Some(name)).find_map(|n| n.bounds()).unwrap_or_else(|| panic!("no «{name}»"));
        assert!(b.y0 >= 0.0 && b.y1 <= f64::from(tall), "«{name}» at {b:?} in {tall}");
    }
}

/// Goes round the window with Tab: along a line it never steps to the left, but from the last place to the first. `there`
/// is among what it passes.
pub fn read_in_order(w: &mut Window, app: &mut crate::App, there: &str) {
    use eframe::egui::{Event, Key, Modifiers, accesskit::Rect};
    let mut seen: Vec<(eframe::egui::accesskit::NodeId, String, Rect)> = Vec::new();
    w.settle(app);
    for _ in 0..200 {
        w.draw_with(app, vec![Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }]);
        let t = w.settle(app); // the page may have scrolled
        let Some((id, n)) = t.nodes.iter().find(|(id, _)| *id == t.focus) else { continue };
        if seen.first().is_some_and(|s| s.0 == *id) {
            break;
        }
        seen.push((*id, n.label().or(n.value()).unwrap_or_default().into(), n.bounds().unwrap_or_default()));
    }
    assert!(seen.iter().any(|s| s.1 == there), "no «{there}» among {:?}", seen.iter().map(|s| &s.1).collect::<Vec<_>>());
    let mid = |r: &Rect| ((r.x0 + r.x1) / 2.0, (r.y0 + r.y1) / 2.0);
    let first = seen.iter().min_by(|a, b| (mid(&a.2).1 / 10.0).round().total_cmp(&(mid(&b.2).1 / 10.0).round()).then(a.2.x0.total_cmp(&b.2.x0))).map(|s| s.0);
    for s in seen.windows(2).filter(|s| Some(s[1].0) != first) {
        let (a, b) = (mid(&s[0].2), mid(&s[1].2));
        assert!((a.1 - b.1).abs() > 8.0 || b.0 > a.0 - 5.0, "«{}» {:?}, then «{}» {:?}", s[0].1, s[0].2, s[1].1, s[1].2);
    }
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

// ---------- the internet ----------

/// Whether this run of the tests may ask the internet: only one that takes the ignored tests too. The others get no
/// answer at once, as on a computer that is not connected, or one that a test made up (`answers`).
fn online() -> bool {
    static YES: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::args().any(|a| a == "--ignored" || a == "--include-ignored"));
    *YES
}

/// The addresses of sites for `net::agent`: this computer's own always, the rest only when `online`.
#[derive(Debug, Default)]
pub struct NoNet(ureq::unversioned::resolver::DefaultResolver);

impl ureq::unversioned::resolver::Resolver for NoNet {
    fn resolve(&self, uri: &ureq::http::Uri, config: &ureq::config::Config, wait: ureq::unversioned::transport::NextTimeout) -> Result<ureq::unversioned::resolver::ResolvedSocketAddrs, ureq::Error> {
        if !online() && !matches!(uri.host(), Some("127.0.0.1" | "localhost")) {
            return Err(ureq::Error::HostNotFound);
        }
        self.0.resolve(uri, config, wait)
    }
}

type Site = dyn Fn(&str, &serde_json::Value) -> Option<Result<serde_json::Value, String>> + Send + Sync;
static SITES: std::sync::RwLock<Vec<(usize, std::sync::Arc<Site>)>> = std::sync::RwLock::new(Vec::new());

/// Answers made up until this is dropped.
pub struct Answers(usize);

/// `site` answers questions to Modrinth and the loaders' sites, by the address and what was sent there: None for one
/// that is not its own, as tests run at the same time.
pub fn answers(site: impl Fn(&str, &serde_json::Value) -> Option<Result<serde_json::Value, String>> + Send + Sync + 'static) -> Answers {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    SITES.write().unwrap_or_else(|e| e.into_inner()).push((n, std::sync::Arc::new(site)));
    Answers(n)
}

impl Drop for Answers {
    fn drop(&mut self) {
        SITES.write().unwrap_or_else(|e| e.into_inner()).retain(|(n, _)| *n != self.0);
    }
}

pub fn answer(url: &str, body: &serde_json::Value) -> Option<Result<serde_json::Value, String>> {
    let sites: Vec<_> = SITES.read().unwrap_or_else(|e| e.into_inner()).iter().map(|(_, s)| s.clone()).collect();
    sites.iter().find_map(|s| s(url, body))
}
