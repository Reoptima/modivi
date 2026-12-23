//! What comes into the window from outside: files dropped onto it or picked in the system's window (`os::Picker`),
//! and a pack's picture pasted, by Ctrl+V or by a button. Each goes the same way on: mods to their check before they
//! go in (`game/dropped.rs`), resource packs and shader packs to a question before they are copied in, a pack or a
//! world with its mods to the question what it would change, a pack's picture read for the pack in it
//! (`share/view.rs`). A .zip is told by what is in it (`scan::zip_kind`).

use crate::App;
use crate::apply::Fix;
use crate::game::model::Kind;
use crate::game::scan::{Zip, zip_kind_of};
use crate::os::Picker;
use crate::screens::dialogs::Confirm;
use eframe::egui::{self, Color32};
use std::path::{Path, PathBuf};

/// What the player picks files for: which of them the system's window shows, and what it says at its top.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum For {
    Mods,    // one or more of their own .jar
    Packs,   // resource packs, .zip
    Shaders, // shader packs, .zip
    Pack,    // a friend's pack
    Picture, // a friend's pack as a picture
    World,   // a friend's world with its mods
}

/// Picking and pasting under way.
#[derive(Default)]
pub struct Incoming {
    want: Option<For>,  // a button asked in this frame: the system's window opens at its end, over the window
    open: bool,         // the system's window is open
    paste: Option<u64>, // the pass a picture was asked for by the button: it comes a pass or two later, or there is none
    pub given: Vec<PathBuf>, // files Modivi was opened with (dropped onto its icon): taken in once the game is read
}

const PACKS: &[&str] = &["mrpack", "zip"];
const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif"];

/// What came in, by what it is.
#[derive(Debug, PartialEq)]
pub enum Came {
    Mods(Vec<PathBuf>),
    Files(Vec<(Kind, PathBuf)>), // resource packs and shader packs: copied in as they are
    Pack(PathBuf),               // or a world with its mods: the pack itself says which
    Datapack(PathBuf),           // it goes into a world: not done yet
    Picture(PathBuf),
    Other,
}

/// Mods first: dropped together with a pack, they are what the player means. Then resource packs and shader packs,
/// then the first pack (a .zip that tells nothing too: the pack's reading says what it lacks), then the first
/// picture. `zip` tells a .zip by what it holds.
pub fn sort(paths: Vec<PathBuf>, zip: impl Fn(&Path) -> Zip) -> Came {
    let of = |p: &PathBuf, list: &[&str]| p.extension().is_some_and(|e| list.iter().any(|x| e.eq_ignore_ascii_case(x)));
    let jars: Vec<PathBuf> = paths.iter().filter(|p| of(p, &["jar"])).cloned().collect();
    if !jars.is_empty() {
        return Came::Mods(jars);
    }
    let zips: Vec<(Zip, &PathBuf)> = paths.iter().filter(|p| of(p, &["zip"])).map(|p| (zip(p), p)).collect();
    let files: Vec<(Kind, PathBuf)> = zips
        .iter()
        .filter_map(|(z, p)| match z {
            Zip::Pack => Some((Kind::Pack, (*p).clone())),
            Zip::Shader => Some((Kind::Shader, (*p).clone())),
            _ => None,
        })
        .collect();
    if !files.is_empty() {
        return Came::Files(files);
    }
    let first = |kind: Zip| zips.iter().find(|(z, _)| *z == kind).map(|(_, p)| *p);
    let pack = paths.iter().find(|p| of(p, &["mrpack"])).or_else(|| first(Zip::Modpack)).or_else(|| first(Zip::Unknown));
    if let Some(p) = pack {
        return Came::Pack(p.clone());
    }
    if let Some((_, p)) = zips.first() {
        return Came::Datapack((*p).clone());
    }
    paths.into_iter().find(|p| of(p, PICTURES)).map_or(Came::Other, Came::Picture)
}

impl For {
    /// The kind of files the system's window shows, and its title.
    fn words(self) -> (String, &'static [&'static str], String) {
        match self {
            For::Mods => (t!("incoming-kind-mods"), &["jar"], t!("incoming-title-mods")),
            For::Packs => (t!("incoming-kind-packs"), &["zip"], t!("incoming-title-packs")),
            For::Shaders => (t!("incoming-kind-shaders"), &["zip"], t!("incoming-title-shaders")),
            For::Pack => (t!("incoming-kind-pack"), PACKS, t!("incoming-title-pack")),
            For::Picture => (t!("incoming-kind-picture"), PICTURES, t!("incoming-title-picture")),
            For::World => (t!("incoming-kind-world"), PACKS, t!("incoming-title-world")),
        }
    }
}

impl App {
    /// The system's window for picking files, for `what` (a button of a page or a window asks).
    pub(crate) fn pick_files(&mut self, what: For) {
        if !self.incoming.open {
            self.incoming.want = Some(what);
        }
    }

    /// Whether the system's window is open now: its buttons wait.
    pub(crate) fn picking(&self) -> bool {
        self.incoming.open
    }

    /// «Вставить картинку»: what Ctrl+V does, asked of the window; the picture comes in a later frame.
    pub(crate) fn paste_picture(&mut self, ctx: &egui::Context) {
        self.incoming.paste = Some(ctx.cumulative_pass_nr());
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        ctx.request_repaint();
    }

    /// Each frame, before the page: files dropped onto the window, a picture pasted.
    pub(crate) fn incoming_frame(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() {
            self.take_in(dropped);
        }
        // As if dropped, once there is a game to take them into and no window of the first start over the page.
        if !self.incoming.given.is_empty() && self.report.is_some() && self.tour.is_none() && self.ask.open.is_none() && !self.access.welcoming() {
            let given = std::mem::take(&mut self.incoming.given);
            self.take_in(given);
        }
        // egui hands over a picture only when there is no text to paste.
        if let Some(shot) = ctx.input(|i| i.events.iter().find_map(|e| if let egui::Event::PasteImage(img) = e { Some(img.clone()) } else { None })) {
            self.incoming.paste = None;
            self.import_picture(Ok(shot));
        } else if let Some(asked) = self.incoming.paste {
            if ctx.cumulative_pass_nr() > asked + 3 {
                self.incoming.paste = None;
                self.log.push(t!("incoming-no-picture"));
            } else {
                ctx.request_repaint();
            }
        }
    }

    /// At the end of the frame: the system's window a button asked for, over Modivi. It waits for the player off the
    /// window's thread; the window goes on being drawn.
    pub(crate) fn incoming_pick(&mut self, frame: &eframe::Frame) {
        let Some(what) = self.incoming.want.take() else { return };
        let (kind, ext, title) = what.words();
        let picker = Picker::new(Some(frame), &title, &crate::share::pack::downloads_dir(), &[(kind, ext)]);
        self.incoming.open = true;
        let many = matches!(what, For::Mods | For::Packs | For::Shaders);
        self.spawn(move || crate::Msg::Incoming(Got { picked: true, came: sort(picker.pick(many), zip_kind_of) }));
    }

    /// Files dropped: sorted in the background, as a .zip is opened to tell what it is.
    fn take_in(&mut self, paths: Vec<PathBuf>) {
        self.spawn(move || crate::Msg::Incoming(Got { picked: false, came: sort(paths, zip_kind_of) }));
    }

    /// What came in, sorted: each to its way on.
    pub(crate) fn incoming_got(&mut self, got: Got) {
        if got.picked {
            self.incoming.open = false;
        }
        match got.came {
            Came::Mods(jars) => self.care_drop(jars),
            Came::Files(files) => self.files_question(files),
            Came::Pack(p) => self.import(&p),
            Came::Datapack(p) => self.log.push(t!("incoming-datapack", file = crate::game::changes::name(&p))),
            Came::Picture(p) => self.import_picture(Err(p)),
            // Dropped, and nothing to do with it (a folder, a text): said, after "let go and I'll see". From the
            // system's window it is only the window closed.
            Came::Other if !got.picked => self.log.push(t!("incoming-other")),
            Came::Other => {}
        }
    }

    /// Resource packs and shader packs, before they are copied into the game's folders; the player's own files stay
    /// where they are. Each copy is a change with its backup, so it can be undone.
    fn files_question(&mut self, files: Vec<(Kind, PathBuf)>) {
        let n = files.len();
        let all = |k: Kind| files.iter().all(|(f, _)| *f == k);
        let (title, kind) = if all(Kind::Pack) {
            (t!("incoming-put-packs", n = n), "pack")
        } else if all(Kind::Shader) {
            (t!("incoming-put-shaders", n = n), "shader")
        } else {
            (t!("incoming-put-files", n = n), "both")
        };
        // Each goes in switched on; of shader packs only one can be on: the first.
        let first_shader = files.iter().position(|(k, _)| *k == Kind::Shader);
        let fixes = files
            .iter()
            .enumerate()
            .filter_map(|(i, (k, p))| {
                let (dir, file) = (p.parent()?, p.file_name()?.to_string_lossy().into_owned());
                let on = (*k == Kind::Pack || Some(i) == first_shader).then(|| Fix::On { kind: *k, file: file.clone() });
                Some([Some(Fix::Extract { pack: dir.to_path_buf(), entry: file, kind: *k, old: None }), on])
            })
            .flatten()
            .flatten()
            .collect();
        let lines = files.iter().map(|(_, p)| (crate::game::changes::name(p), String::new())).collect();
        let notes = vec![t!("incoming-put-note", kind = kind)];
        self.ask.open = Some(Confirm { title, ok: t!("incoming-put"), notes, lines, fixes, ..Default::default() });
    }
}

/// What the background brings: what came in, sorted; `picked`: from the system's window, which has closed.
pub struct Got {
    picked: bool,
    came: Came,
}

/// While files are dragged over the window: it darkens and says what letting go would do.
pub fn drop_shade(ctx: &egui::Context) {
    if ctx.input(|i| i.raw.hovered_files.is_empty()) {
        return;
    }
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("drop")));
    let rect = ctx.content_rect();
    painter.rect_filled(rect, 0.0, Color32::from_black_alpha(190));
    let font = egui::FontId::proportional(26.0);
    let text = ctx.input(|i| crate::game::dropped::hover_text(&i.raw.hovered_files)).unwrap_or_else(|| t!("incoming-drop"));
    painter.text(rect.center(), egui::Align2::CENTER_CENTER, text, font, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made-up archives, told by what is in them: a resource pack (with shaders of its own), a shader pack in a folder,
    /// a data pack, a Modrinth pack, a .zip that tells nothing. Mods go first, then resource packs and shader packs,
    /// then the first pack, a data pack alone, then the first picture; letters' case does not matter.
    #[test]
    fn what_came_in() {
        let dir = crate::testkit::temp("incoming-sort");
        let zip = |name: &str, files: &[(&str, &str)]| {
            let path = dir.join(name);
            crate::testkit::zip(&path, files);
            path
        };
        let meta = ("pack.mcmeta", r#"{"pack":{"pack_format":46,"description":"x"}}"#);
        let pack = zip("Faithful.zip", &[meta, ("assets/minecraft/textures/block/stone.png", "png"), ("assets/minecraft/shaders/core/x.fsh", "glsl")]);
        let shader = zip("BSL.ZIP", &[("BSL/shaders/final.fsh", "glsl"), ("BSL/shaders/shaders.properties", "")]);
        let data = zip("Terralith.zip", &[meta, ("data/terralith/worldgen/biome/x.json", "{}")]);
        let modpack = zip("Pack.zip", &[("modrinth.index.json", "{}"), ("overrides/config/a.txt", "")]);
        let odd = zip("notes.zip", &[("readme.txt", "hi")]);
        let p = |s: &str| PathBuf::from(s);
        let sort = |v: Vec<PathBuf>| sort(v, zip_kind_of);
        assert_eq!(sort(vec![p("a.mrpack"), p("b.JAR"), pack.clone()]), Came::Mods(vec![p("b.JAR")]));
        assert_eq!(sort(vec![data.clone(), pack.clone(), shader.clone(), modpack.clone()]), Came::Files(vec![(Kind::Pack, pack.clone()), (Kind::Shader, shader)]));
        assert_eq!(sort(vec![data.clone(), odd.clone(), modpack.clone()]), Came::Pack(modpack.clone()));
        assert_eq!(sort(vec![modpack, p("w.mrpack")]), Came::Pack(p("w.mrpack")));
        assert_eq!(sort(vec![data.clone(), odd.clone()]), Came::Pack(odd), "tells nothing: the pack's reading says so");
        assert_eq!(sort(vec![data.clone(), p("shot.png")]), Came::Datapack(data));
        assert_eq!(sort(vec![p("missing.zip")]), Came::Pack(p("missing.zip")), "not an archive at all");
        assert_eq!(sort(vec![p("notes.txt"), p("Card.WEBP"), p("x.gif")]), Came::Picture(p("Card.WEBP")));
        assert_eq!(sort(vec![p("notes.txt"), p("jar"), p("folder")]), Came::Other);
        assert_eq!(sort(Vec::new()), Came::Other);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Picked from a folder, a resource pack is copied into the game's and switched on: the player's file stays; the
    /// undo takes the copy to the backup and puts the game's list of packs back as it was.
    #[test]
    fn a_pack_from_a_file() {
        let root = crate::testkit::temp("incoming-put");
        let downloads = root.join("Downloads");
        crate::testkit::zip(&downloads.join("Faithful.zip"), &[("pack.mcmeta", "{}")]);
        let options = "version:4556\nresourcePacks:[\"vanilla\"]\nlang:ru_ru\n";
        std::fs::write(root.join("options.txt"), options).unwrap();
        let p = crate::game::model::Profile::default();
        let mut steps = Vec::new();
        for fix in [Fix::Extract { pack: downloads.clone(), entry: "Faithful.zip".into(), kind: Kind::Pack, old: None }, Fix::On { kind: Kind::Pack, file: "Faithful.zip".into() }] {
            steps.extend(crate::apply::apply(&fix, &root, &p, "t", &Default::default()).unwrap().steps);
        }
        crate::game::changes::write_journal(&root, "t", &steps);
        assert!(root.join("resourcepacks/Faithful.zip").is_file() && downloads.join("Faithful.zip").is_file());
        let on = std::fs::read_to_string(root.join("options.txt")).unwrap();
        assert!(on.contains(r#"resourcePacks:["vanilla","file/Faithful.zip"]"#) && on.contains("lang:ru_ru"), "{on}");
        crate::apply::apply(&Fix::Restore(crate::game::changes::backup_dir(&root).join("t")), &root, &p, "u", &Default::default()).unwrap();
        assert!(!root.join("resourcepacks/Faithful.zip").exists() && downloads.join("Faithful.zip").is_file());
        assert_eq!(std::fs::read_to_string(root.join("options.txt")).unwrap(), options, "the list of packs as it was");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Something dropped that Modivi does not take says so; the system's window closed without a file says nothing.
    #[test]
    fn nothing_to_take_is_said() {
        let mut app = crate::App::before_check(&egui::Context::default(), crate::testkit::game_folder("incoming-other"));
        let before = app.log.len();
        app.incoming_got(Got { picked: true, came: Came::Other });
        assert_eq!(app.log.len(), before, "the picker closed");
        app.incoming_got(Got { picked: false, came: Came::Other });
        assert_eq!(app.log.len(), before + 1);
    }

    /// Several resource packs and shader packs from files: each copied in, the packs switched on, of the shader
    /// packs only the first (one is shown at a time).
    #[test]
    fn packs_from_files_go_in_switched_on() {
        let mut app = crate::App::before_check(&egui::Context::default(), crate::testkit::game_folder("incoming-on"));
        let files = vec![(Kind::Shader, PathBuf::from("d/BSL.zip")), (Kind::Pack, PathBuf::from("d/A.zip")), (Kind::Shader, PathBuf::from("d/Photon.zip"))];
        app.files_question(files);
        let fixes = &app.ask.open.as_ref().unwrap().fixes;
        let on: Vec<&str> = fixes.iter().filter_map(|f| if let Fix::On { file, .. } = f { Some(file.as_str()) } else { None }).collect();
        assert_eq!(on, ["BSL.zip", "A.zip"]);
        assert_eq!(fixes.len(), 5);
        assert!(matches!(&fixes[0], Fix::Extract { entry, .. } if entry == "BSL.zip") && matches!(&fixes[1], Fix::On { .. }), "each switched on after it is in");
    }
}
