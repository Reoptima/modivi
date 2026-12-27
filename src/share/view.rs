//! «Поделиться сборкой», a page: a pack as a file, as a picture, or over Wi-Fi to a friend nearby, and taking one the
//! same ways. What a pack holds and changes is `share/pack.rs`; the Wi-Fi itself is `lan.rs`.

#[path = "packflow.rs"]
mod packflow;

use crate::game::scan;
use crate::apply::Fix;
use crate::game::model::{Item, Kind};
use crate::ui::*;
use crate::screens::dialogs::Confirm;
use crate::screens::incoming::For;
use crate::{App, Tab, game::changes, in_tab, share::lan, os::open, share::picture, os::reveal, share::pack};
use crate::game::{model, prefs};
use eframe::egui::{self, Button, Color32, Rect, RichText, pos2, vec2};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// Everything about sharing that lives while Modivi runs.
#[derive(Default)]
pub(crate) struct Sharing {
    flow: packflow::Flow,
    review_wifi: bool,
    export_pick: Option<HashSet<PathBuf>>, // choosing what goes into a pack
    export_filter: String,
    exporting: bool,
    request: u64,
    pending: std::collections::VecDeque<Source>,
    answer: Option<Box<pack::Plan>>,
    receiving: u64,
    pick_for: PickFor,           // what those ticks are for
    pub(crate) share_take: bool, // «Поделиться сборкой» shows "take someone's", not "give mine"
    pub(crate) reading: bool,    // a pack (a file or a picture) is being read for its question: said in the line of work
    importing: Option<PathBuf>,  // the .mrpack being read for its question: handed as it is to another launcher
    picture: Option<Picture>,    // a pack's picture, shown before it is copied
    give: Option<Give>,          // sharing over Wi-Fi
    take: Option<Take>,          // looking for packs over Wi-Fi
    getting: Option<Getting>,    // taking a pack's files from a friend, kept on disk until it is done
    resumed: bool,               // the things left unfinished last time were looked for
    sought: Option<PathBuf>,     // the game folder whose packs half taken were looked for
    starting: bool,              // sharing over Wi-Fi is being started
}

enum Source {
    File(PathBuf),
    Picture(Result<std::sync::Arc<egui::ColorImage>, PathBuf>),
}

/// What the background work brings back.
pub(crate) enum Msg {
    Exported(Result<String, (String, String)>),
    Plan(u64, Result<Box<pack::Plan>, String>),         // what a dropped pack would change
    Shot(std::sync::Arc<egui::ColorImage>),         // the window as drawn: a pack's picture is cut out of it
    LanPlan(u64, Result<Box<(pack::Plan, LanCtx)>, String>), // what a pack from a friend over Wi-Fi would change
    Received(u64, lan::Event),
    Lan(lan::Event),                                // sharing and taking over Wi-Fi
    Given(Result<lan::Share, String>, lan::Offer, Vec<PathBuf>, PathBuf), // sharing started: the offer, the files, `share.json`
    Place(Option<PathBuf>), // «Другая папка…» for a pack's installation of its own: the folder picked, if any
}

/// A pack's picture looks like the app: its dark page, light words, and the code green like the grass on top of
/// the logo. Even the deepest green is bright enough to read as "on".
const CARD: Color32 = Color32::from_rgb(22, 24, 28);
const WORDS: Color32 = Color32::from_rgb(236, 238, 241);
const QUIET: Color32 = Color32::from_rgb(140, 147, 158);
const GRASS: Color32 = Color32::from_rgb(150, 235, 130);

/// The colour of a row of the code: light green on top, deeper below.
fn cell_color(row: usize, rows: usize) -> Color32 {
    mix(GRASS, Color32::from_rgb(80, 210, 120), row as f32 / rows.saturating_sub(1).max(1) as f32)
}

/// A pack's picture, shown before it is copied or saved.
struct Picture {
    grid: picture::Grid,
    counts: [usize; 3],           // mods, resource packs and shaders in it
    icons: Vec<(String, String)>, // (icon, name) of the best-known mods in it
    left: Vec<String>,            // files not on Modrinth: not in the picture
    head: Rect,                   // where the words over and under the code were drawn,
    foot: Rect,                   // to cut them out of a screenshot
    waiting: Option<bool>,        // a screenshot is on its way: to copy (true) or to save (false)
}

/// What the ticks of the pick window are for.
#[derive(Clone, Copy, Default, PartialEq)]
enum PickFor {
    File,
    #[default]
    Picture,
    Wifi,
}

/// Sharing over Wi-Fi.
struct Give {
    share: Option<lan::Share>, // dropping it stops the sharing; None: asking whether to go on after a restart
    offer: lan::Offer,
    keep: Vec<PathBuf>,   // what is shared: kept on disk, so the sharing can go on after Modivi was closed
    served: (usize, u64), // files and bytes given to friends
    last: f64,            // when something last happened: it stops after a quiet quarter of an hour
}

/// What is shared, on disk (`lan/share.json`) while it is: the code and the files.
#[derive(Serialize, Deserialize)]
struct Shared {
    code: String,
    keep: Vec<PathBuf>,
}

/// Looking for packs over Wi-Fi.
struct Take {
    _look: lan::Look, // the looking goes on while this is kept
    found: Vec<(SocketAddr, lan::Offer)>,
    since: f64,
    asking: Option<String>, // the code of the pack whose list is on its way
}

/// A pack from a friend over Wi-Fi, from its list until it is put in.
#[derive(Clone)]
pub(crate) struct LanCtx {
    id: String,
    name: String,
    dir: PathBuf,                // where its files come, as <sha1>/<name>
    sizes: HashMap<String, u64>, // by SHA-1, from the list
}

/// Taking a friend's pack, on disk (`session.json` in its folder) until it is done: what to take, and what to do
/// with it then. So it goes on after Modivi was closed, on either computer.
#[derive(Clone, Serialize, Deserialize)]
struct Session {
    id: String,
    name: String,
    needs: Vec<lan::Need>,
    steps: Vec<Step>,
    #[serde(default)]
    blocked: usize,
}

#[derive(Clone, Serialize, Deserialize)]
enum Step {
    // A file taken, perhaps instead of `old`. `scan`: Modrinth does not know it, so the antivirus looks at it first;
    // a list kept from before this was written has it on, to be safe.
    Take {
        kind: String,
        sha1: String,
        file: String,
        old: Option<PathBuf>,
        #[serde(default = "yes")]
        scan: bool,
    },
    SwitchOn { kind: String, path: PathBuf },
}

fn yes() -> bool {
    true
}

impl Session {
    fn save(&self, dir: &Path) {
        let _ = std::fs::create_dir_all(dir);
        let _ = prefs::write_whole(&dir.join("session.json"), &serde_json::to_vec_pretty(self).unwrap_or_default());
    }

    fn progress(&self, dir: &Path) -> lan::Progress {
        let here = self.needs.iter().filter(|n| n.path(dir).is_file()).count();
        let bytes = (self.needs.iter().map(|n| n.here(dir)).sum(), self.needs.iter().map(|n| n.size).sum());
        lan::Progress { files: (here, self.needs.len()), bytes, now: String::new() }
    }

    fn taken(&self) -> impl Iterator<Item = (&str, &str)> {
        self.steps.iter().filter_map(|s| if let Step::Take { sha1, file, .. } = s { Some((sha1.as_str(), file.as_str())) } else { None })
    }
}

/// Taking a friend's pack: its files first, then putting them in, then checking that they are all there.
struct Getting {
    session: Session,
    dir: PathBuf,
    job: Option<lan::Job>,
    progress: lan::Progress,
    stage: Stage,
    waiting: bool,     // the friend's computer is not there just now
    shown: bool,       // the window is open (it can be hidden while the files come)
    task: Option<u64>, // the queue's task putting the files in: they are checked once it is over
}

#[derive(Clone, PartialEq)]
enum Stage {
    Paused,  // left unfinished: go on?
    Taking,  // the files are coming
    Putting, // being put in place
    Done(usize),
    Missing(Vec<String>), // put in, but these are not in their place
    Failed(String),
}

/// What a button of the sharing window asked for.
#[derive(Clone, Copy, PartialEq)]
enum Go {
    Picture,       // the pack as a picture
    Wifi,          // share it over Wi-Fi
    World,         // a world with its mods
    Save,          // the pack as a file
    Copy,          // the list of mods, as text
    Server,        // a folder for a server
    OwnServer,     // «Свой сервер»: the server is on this computer
    Pick(PickFor), // tick what goes in first, for that
    Resume,        // a friend's pack left half taken
    Find,          // a friend's pack over Wi-Fi
    Choose(For),   // a friend's pack, its picture or a world, picked in the system's window
    Paste,         // a friend's pack's picture from the clipboard, as Ctrl+V
}

/// The ways of a side as cards: two across while each card has room for 380 points (as «Ещё» has it), else one under
/// another. The cards of a row are as tall as the tallest: its height is taken from the pass before, and when it
/// changes (the first pass, another language) the pass is drawn again (egui's discard), so the guess is never seen.
fn ways(ui: &mut egui::Ui, id: &str, count: usize, mut draw: impl FnMut(&mut egui::Ui, usize)) {
    let n = columns(ui.available_width(), 8.0, 380.0, 2);
    let all: Vec<usize> = (0..count).collect();
    for (r, row) in all.chunks(n).enumerate() {
        let key = egui::Id::unique((id, r, n));
        let tall = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
        let mut most = 0.0f32;
        ui.columns(n, |cols| {
            for (col, &k) in cols.iter_mut().zip(row) {
                // Not justified: inside columns egui would spread the words of a wrapped line to the full width.
                col.scope_builder(egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
                    card(ui, |ui| {
                        ui.set_min_height(tall); // from the card's top: egui counts it from where the next widget goes
                        most = most.max(ui.vertical(|ui| draw(ui, k)).response.rect.height());
                    });
                });
            }
        });
        if (most - tall).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(key, most));
            ui.ctx().request_discard("the ways' cards: their height");
        }
    }
}

/// A way's card: its icon and name, a line about it, then its buttons.
fn way(ui: &mut egui::Ui, icon: Icon, name: &str, about: &str, buttons: impl FnOnce(&mut egui::Ui)) {
    section(ui, icon, name);
    hint(ui, about);
    ui.add_space(6.0);
    ui.horizontal_wrapped(buttons);
}

fn too_big() -> String {
    t!("sharing-picture-too-big")
}

/// A single selection for all transports. The draft never starts a transfer.
fn give_side(ui: &mut egui::Ui, r: &model::Report, sharing: &mut Sharing, ready: bool) -> Option<Go> {
    let mut go = None;
    let flow = &mut sharing.flow;
    let method = &mut sharing.pick_for;
    let tips = [t!("sharing-picture-hint", keys = paste_keys()), t!("sharing-file-hint"), t!("sharing-wifi-hint")];
    let methods = ui.scope(|ui| packflow::methods(ui, method, tips));
    if !ui.is_enabled() {
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("tour-methods"), methods.response.rect));
    }
    if methods.inner {
        flow.preview = None;
    }
    ui.add_space(10.);
    if flow.preview.is_none() {
        flow.preview = Some(packflow::Preview::new(r, &flow.keep, *method));
    }
    let preview = flow.preview.as_ref()?;
    let count = preview.sent.len();
    let heading = packflow::heading(*method);
    let name = match method {
        PickFor::Picture => t!("sharing-picture"),
        PickFor::File => t!("sharing-file"),
        PickFor::Wifi => t!("sharing-wifi"),
    };
    card(ui, |ui| {
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.add(egui::Label::new(RichText::new(heading).strong().size(19.)).wrap());
            },
            |ui| {
                let label = t!("sharing-pick");
                let b = ui
                    .add_enabled(ready && !flow.all.is_empty(), Button::new((icons::atom(Icon::List, 15.), label.as_str())))
                    .tip(t!("sharing-pick.tip"));
                name_for_reader(&b, || t!("common-pick", group = &name, choice = &label));
                if b.clicked() {
                    go = Some(Go::Pick(*method));
                }
            },
        );
        ui.add_space(8.);
        packflow::summary(ui, r, flow, preview, *method);
        ui.add_space(10.);
        let (icon, label, action, tip) = match method {
            PickFor::Picture => (Icon::Picture, t!("sharing-picture-make"), Go::Picture, t!("sharing-pick-picture", n = count)),
            PickFor::File => (
                Icon::Folder,
                if count == flow.all.len() { t!("sharing-save") } else { t!("sharing-pick-save", n = count) },
                Go::Save,
                t!("sharing-file-hint"),
            ),
            PickFor::Wifi => (Icon::Wifi, t!("sharing-wifi-start"), Go::Wifi, t!("sharing-pick-wifi", n = count)),
        };
        let can = ready && count > 0 && preview.blocked.is_none() && (*method != PickFor::Wifi || !sharing.starting && sharing.give.is_none());
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| hint(ui, &packflow::explanation(*method)),
            |ui| {
                if ui.add_enabled(can, green_button(icon, 15., label)).tip(tip).clicked() {
                    go = Some(action);
                }
            },
        );
    });
    ui.add_space(16.);
    caption(ui, &packflow::other());
    ui.horizontal_wrapped(|ui| {
        for (icon, label, tip, action) in [
            (Icon::Map, t!("world_share-title"), t!("sharing-world-card-hint"), Go::World),
            (Icon::List, t!("sharing-list"), t!("sharing-list-hint"), Go::Copy),
            (Icon::Server, t!("sharing-server"), t!("sharing-server-hint"), Go::Server),
        ] {
            let words = match action {
                Go::World => t!("sharing-world-card-button"),
                Go::Copy => t!("sharing-copy"),
                _ => t!("sharing-server-make"),
            };
            let b = ui.add_enabled(ready, Button::new((icons::atom(icon, 16.), label.as_str())).min_size(vec2(0., 42.))).tip(tip);
            name_for_reader(&b, || t!("common-pick", group = &label, choice = words));
            if b.clicked() {
                go = Some(action);
            }
        }
    });
    if link_button(ui, t!("sharing-server-own")).tip(t!("sharing-server-own.tip")).clicked() {
        go = Some(Go::OwnServer);
    }
    go
}

/// Which mods of a pack Modrinth does not know: a friend gets them unticked, to decide on. They stay in the pack.
pub(crate) fn strangers_line(ui: &mut egui::Ui, strangers: &[String]) {
    if strangers.is_empty() {
        return;
    }
    let names: Vec<&str> = strangers.iter().map(String::as_str).collect();
    ui.add_space(6.0);
    point(ui, ORANGE, t!("sharing-strangers", n = names.len(), names = short_list(&names, 5)));
}

/// The side «take someone's» of «Поделиться сборкой»: a friend's pack left half taken, Wi-Fi, and the other ways, each
/// with its buttons (a file can be dropped onto the window too). What a button asked for; `picking`: the system's
/// window for files is open.
fn take_side(ui: &mut egui::Ui, ready: bool, picking: bool, unfinished: Option<(usize, usize)>) -> Option<Go> {
    let mut go = None;
    if let Some((done, total)) = unfinished {
        tinted(ui, ORANGE, |ui| {
            point(ui, ORANGE, t!("sharing-take-unfinished", done = done, total = total));
            if primary(ui, true, &t!("sharing-get-continue"), ACCENT).clicked() {
                go = Some(Go::Resume);
            }
        });
        ui.add_space(8.0);
    }
    let can = ready && !picking;
    let choose = |ui: &mut egui::Ui, text: String| ui.add_enabled(can, Button::new((crate::ui::icons::atom(Icon::Folder, 15.0), text))).tip(t!("sharing-take-where"));
    ways(ui, "share-take", 4, |ui, k| match k {
        0 => way(ui, Icon::Wifi, &t!("sharing-take-wifi"), &t!("sharing-take-wifi-hint"), |ui| {
            if ui.add_enabled(ready && unfinished.is_none(), green_button(Icon::Wifi, 16.0, t!("sharing-take-wifi-find"))).clicked() {
                go = Some(Go::Find);
            }
        }),
        1 => way(ui, Icon::Picture, &t!("sharing-take-picture"), &t!("sharing-take-picture-hint", keys = paste_keys()), |ui| {
            if ui.add_enabled(ready, Button::new((crate::ui::icons::atom(Icon::Picture, 15.0), t!("sharing-take-paste")))).tip(t!("sharing-take-paste.tip", keys = paste_keys())).clicked() {
                go = Some(Go::Paste);
            }
            if choose(ui, t!("sharing-take-picture-choose")).clicked() {
                go = Some(Go::Choose(For::Picture));
            }
        }),
        2 => way(ui, Icon::Cube, &t!("sharing-take-file"), &t!("sharing-take-file-hint"), |ui| {
            if choose(ui, t!("sharing-take-file-choose")).clicked() {
                go = Some(Go::Choose(For::Pack));
            }
        }),
        _ => way(ui, Icon::Map, &t!("sharing-world-take"), &t!("sharing-world-take-hint"), |ui| {
            if choose(ui, t!("sharing-world-take-choose")).clicked() {
                go = Some(Go::Choose(For::World));
            }
        }),
    });
    go
}

/// Words for why taking did not work.
fn trouble(t: lan::Trouble) -> String {
    match t {
        lan::Trouble::Unreachable => t!("sharing-take-unreachable"),
        lan::Trouble::Cut => t!("sharing-take-cut"),
        lan::Trouble::TooBig => t!("sharing-take-too-big"),
        lan::Trouble::Wrong(file) => t!("sharing-take-wrong", file = file),
        lan::Trouble::Disk(e) => e, // told in words where it is shown, as it came under «Подробности»
        lan::Trouble::Stopped => String::new(), // asked for: never told (`lan::receive`)
    }
}

/// What a button of the window taking a friend's pack asked for.
#[derive(PartialEq)]
enum Do {
    Nothing,
    GoOn,
    Stop,
    Cancel,
    Hide,
    Close,
}

/// Where taking a friend's pack has got: the list (done before), the files, putting in, the check.
fn getting_steps(ui: &mut egui::Ui, stage: &Stage) {
    let at = match stage {
        Stage::Paused | Stage::Taking | Stage::Failed(_) => 1,
        Stage::Putting => 2,
        Stage::Missing(_) => 3,
        Stage::Done(_) => 4,
    };
    // Not by the colour alone: a step done has a tick, the step now an arrow, a step to come an empty ring; a reader
    // hears which is which.
    ui.horizontal(|ui| {
        for (k, step) in [t!("sharing-get-step-list"), t!("sharing-get-step-files"), t!("sharing-get-step-put"), t!("sharing-get-step-check")].into_iter().enumerate() {
            let color = if k < at { *GREEN } else if k == at { *BLUE } else { ui.visuals().weak_text_color() };
            match k.cmp(&at) {
                std::cmp::Ordering::Less => _ = icons::show(ui, Icon::Check, 14.0, color),
                std::cmp::Ordering::Equal => _ = icons::show(ui, Icon::Play, 12.0, color),
                std::cmp::Ordering::Greater => {
                    let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
                    ui.painter().circle_stroke(r.center(), 4.5, egui::Stroke::new(1.5, color));
                }
            }
            let label = ui.label(RichText::new(&step).color(color));
            label.ctx.accesskit_node_builder(label.id, |n| match k.cmp(&at) {
                std::cmp::Ordering::Less => n.set_value(t!("sharing-get-step-done", step = step.as_str())),
                std::cmp::Ordering::Equal => n.set_value(t!("sharing-get-step-now", step = step.as_str())),
                std::cmp::Ordering::Greater => {}
            });
            ui.add_space(8.0);
        }
    });
}

/// The stage taking a friend's pack is at, and its buttons. What a button asked for.
fn getting_stage(ui: &mut egui::Ui, g: &Getting) -> Do {
    let mut act = Do::Nothing;
    let mut on = |r: egui::Response, a: Do| {
        if r.clicked() {
            act = a;
        }
    };
    let p = &g.progress;
    let files = t!("sharing-get-files", done = p.files.0, total = p.files.1, size = size_text(p.bytes.0), all = size_text(p.bytes.1));
    if g.session.blocked > 0 {
        point(ui, ORANGE, t!("sharing-get-blocked", n = g.session.blocked));
    }
    match &g.stage {
        Stage::Paused => {
            if g.waiting {
                ui.add(egui::Label::new(t!("sharing-get-paused", done = p.files.0, total = p.files.1)).wrap());
            } else {
                ui.label(&files);
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                on(primary(ui, true, &t!("sharing-get-continue"), ACCENT), Do::GoOn);
                on(ui.button(t!("sharing-get-cancel")), Do::Cancel);
            });
        }
        Stage::Taking => {
            let part = p.bytes.0 as f32 / p.bytes.1.max(1) as f32;
            crate::ui::progress(ui, part, &files);
            if !p.now.is_empty() {
                ui.label(RichText::new(t!("sharing-get-now", file = p.now.as_str())).small().weak());
            }
            if g.waiting {
                point(ui, ORANGE, t!("sharing-get-waiting"));
                hint(ui, &t!("sharing-changed-pack"));
            }
            hint(ui, &t!("sharing-get-later"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                on(ui.button((crate::ui::icons::atom(Icon::Pause, 12.0), t!("common-pause").as_str())), Do::Stop);
                on(ui.button(t!("sharing-get-cancel")), Do::Cancel);
            });
        }
        Stage::Failed(why) => {
            crate::ui::failure(ui, &t!("sharing-take-failed", why = crate::fault::told(why)), why, false);
            ui.label(RichText::new(files).weak());
            hint(ui, &t!("sharing-changed-pack"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                on(primary(ui, true, &t!("sharing-get-continue"), ACCENT), Do::GoOn);
                on(ui.button(t!("sharing-get-cancel")), Do::Cancel);
            });
        }
        Stage::Putting => {
            ui.label(t!("sharing-get-putting"));
        }
        Stage::Done(n) => {
            if g.session.blocked == 0 {
                ui.horizontal(|ui| {
                    crate::ui::icons::show(ui, Icon::Check, 20.0, GREEN);
                    ui.label(RichText::new(t!("sharing-get-done", n = *n)).strong().color(GREEN));
                });
            }
            ui.add_space(8.0);
            on(ui.button(t!("common-close")), Do::Close);
        }
        Stage::Missing(names) => {
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            ui.add(egui::Label::new(RichText::new(t!("sharing-get-missing", n = names.len(), names = short_list(&names, 5))).color(ORANGE)).wrap());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                on(primary(ui, true, &t!("sharing-get-continue"), ACCENT), Do::GoOn);
                on(ui.button(t!("sharing-get-cancel")), Do::Cancel);
                on(ui.button(t!("common-close")), Do::Hide);
            });
        }
    }
    act
}

/// Packs left half taken last time: their folders in `received/`.
fn sessions(root: &Path) -> Vec<(PathBuf, Session)> {
    let dir = prefs::home(root).join("received");
    let mut out: Vec<(PathBuf, Session)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((e.path(), scan::read_json::<Session>(&e.path().join("session.json"))?)))
        .filter(|(_, s)| s.needs.iter().all(lan::Need::fine)) // a list changed by hand could name files outside
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// Seconds of looking with nothing found before the tips come.
const TIPS_AFTER: f64 = 6.0;

/// "135 модов", "8 ресурспаков", "2 шейдера": what a pack has, the ones it has none of left out.
fn count_words([mods, packs, shaders]: [usize; 3]) -> Vec<String> {
    let all = [(mods, t!("sharing-picture-mods", n = mods)), (packs, t!("sharing-picture-packs", n = packs)), (shaders, t!("sharing-picture-shaders", n = shaders))];
    all.into_iter().filter(|(n, _)| *n > 0).map(|(_, s)| s).collect()
}

/// The keys that paste, as the texts about the picture name them: Ctrl+V, Cmd+V on a Mac.
fn paste_keys() -> String {
    shortcut(egui::Modifiers::COMMAND, egui::Key::V)
}

/// The faces of a pack: (icon, name) of the mods picked by hand that most people know.
fn faces(r: &model::Report, keep: &HashSet<PathBuf>) -> Vec<(String, String)> {
    let mut known: Vec<&Item> = r.items.iter().filter(|it| it.kind == Kind::Mod && !model::is_library(it) && keep.contains(&it.path) && !icon_of(it).is_empty()).collect();
    known.sort_by_key(|it| std::cmp::Reverse(it.project.as_ref().map_or(0, |p| p.downloads)));
    known.iter().take(14).map(|it| (icon_of(it).to_string(), it.name().to_string())).collect()
}

/// A pack in one look: its game version, how many of each, and its faces.
fn pack_face(ui: &mut egui::Ui, mc: &str, counts: [usize; 3], icons: &[String]) {
    ui.label(RichText::new(t!("sharing-picture-name", mc = mc)).strong());
    ui.horizontal_wrapped(|ui| {
        for text in count_words(counts) {
            pill(ui, &text, ACCENT.gamma_multiply(0.25), GREEN);
        }
    });
    if !icons.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for url in icons {
                icon(ui, url, "", 26.0);
            }
        });
    }
}

/// The code as it will be in the picture, made small enough for the window: `most` high at the most.
fn code_preview(ui: &mut egui::Ui, g: &picture::Grid, most: f32) {
    let (tw, th) = g.size();
    let width = ui.available_width();
    let cell = (width / (tw + 2) as f32).min(most / (th + 2) as f32);
    let (rect, _) = ui.allocate_exact_size(vec2(width, (th + 2) as f32 * cell), egui::Sense::hover());
    let (left, top) = (rect.center().x - tw as f32 * cell / 2.0, rect.top() + cell);
    let p = ui.painter();
    for y in 0..th {
        for x in (0..tw).filter(|&x| g.at(x, y)) {
            let gap = if tile(x, y, tw, th) { cell * 0.17 } else { 0.0 };
            let r = Rect::from_min_size(pos2(left + x as f32 * cell, top + y as f32 * cell), vec2(cell - gap, cell - gap));
            p.rect_filled(r, 0.0, cell_color(y, th));
        }
    }
}

/// Cells of the grid are drawn as tiles with a thin gap, like the pixels of the logo; the frame is whole.
fn tile(x: usize, y: usize, tw: usize, th: usize) -> bool {
    x > 0 && y > 0 && x < tw - 1 && y < th - 1
}

/// The picture to send: the words over and under the code, cut out of a screenshot of the window, and between them
/// the code, drawn here in whole pixels so it stays sharp at any window size.
fn card_image(shot: &egui::ColorImage, head: Rect, foot: Rect, ppp: f32, g: &picture::Grid) -> egui::ColorImage {
    let [sw, sh] = shot.size;
    let px = |v: f32, max: usize| ((v * ppp).round().max(0.0) as usize).min(max);
    let cut = |r: Rect| {
        let (x0, y0) = (px(r.left(), sw), px(r.top(), sh));
        (x0, y0, px(r.right(), sw) - x0, px(r.bottom(), sh) - y0)
    };
    let (head, foot) = (cut(head), cut(foot));
    let (tw, th) = g.size();
    let (cw, ch) = (tw + 2 * picture::MARGIN, th + 2 * picture::MARGIN);
    // About as wide as the words, but never less than 6 pixels a cell: a messenger may shrink it a little.
    let cell = (head.2.max(foot.2) / cw).clamp(6, 12);
    let pad = (10.0 * ppp).round() as usize;
    let width = head.2.max(foot.2).max(cw * cell);
    let mut out = egui::ColorImage::filled([width, pad + head.3 + ch * cell + foot.3 + pad], CARD);
    let left = (width - cw * cell) / 2 + picture::MARGIN * cell;
    // The words start where the frame starts (each cut-out has 8 points of the card before them).
    let mut paste = |(x0, y0, w, h): (usize, usize, usize, usize), top: usize| {
        let x = left.saturating_sub((8.0 * ppp).round() as usize).min(width - w);
        for y in 0..h {
            let to = (top + y) * width + x;
            out.pixels[to..to + w].copy_from_slice(&shot.pixels[(y0 + y) * sw + x0..(y0 + y) * sw + x0 + w]);
        }
    };
    paste(head, pad);
    paste(foot, pad + head.3 + ch * cell);
    let top = pad + head.3 + picture::MARGIN * cell;
    let gap = (cell / 6).max(1);
    for y in 0..th {
        let color = cell_color(y, th);
        for x in (0..tw).filter(|&x| g.at(x, y)) {
            let size = if tile(x, y, tw, th) { cell - gap } else { cell };
            for yy in 0..size {
                let row = (top + y * cell + yy) * width + left + x * cell;
                out.pixels[row..row + size].fill(color);
            }
        }
    }
    out
}

impl App {
    pub(crate) fn sharing_msg(&mut self, m: Msg) {
        match m {
            Msg::Exported(result) => {
                self.sharing.exporting = false;
                match result {
                    Ok(line) => self.log.push(line),
                    Err((line, raw)) => self.failed(line, raw),
                }
            }
            Msg::Plan(id, _) | Msg::LanPlan(id, _) if id != self.sharing.request => {}
            Msg::Received(id, event) => {
                if self.sharing.receiving == id {
                    self.lan_event(event);
                }
            }
            Msg::Plan(_, Ok(plan)) => {
                self.sharing.reading = false;
                if self.ask.open.is_some() {
                    self.sharing.answer = Some(plan);
                } else {
                    self.import_question(*plan);
                }
            }
            Msg::Plan(_, Err(e)) => {
                self.sharing.importing = None;
                self.sharing.reading = false;
                self.failed(t!("sharing-import-failed", error = crate::net::say(&e, "Modrinth")), e);
            }
            Msg::Shot(shot) => self.picture_shot(&shot),
            Msg::LanPlan(_, plan) => self.lan_plan(plan),
            Msg::Lan(e) => self.lan_event(e),
            Msg::Given(got, offer, keep, path) => self.given(got, offer, keep, path),
            Msg::Place(Some(dir)) => {
                if let Some(w) = self.way_asked() {
                    w.place = dir;
                }
            }
            Msg::Place(None) => {}
        }
    }

    /// At the end of the frame: the system's window for a folder, if «Другая папка…» asked for it. It waits for the
    /// player off the window's thread.
    pub(crate) fn way_pick(&mut self, frame: &eframe::Frame) {
        let Some(w) = self.way_asked().filter(|w| w.pick) else { return };
        w.pick = false;
        let picker = crate::os::Picker::new(Some(frame), &t!("sharing-way-pick"), &w.place, &[]);
        self.spawn(move || crate::Msg::Sharing(Msg::Place(picker.folder())));
    }

    /// The new installation asked about: a pack's, or a newer version beside.
    fn way_asked(&mut self) -> Option<&mut crate::screens::dialogs::Way> {
        match self.ask.open.as_mut().and_then(|c| c.way.as_mut()) {
            Some(w) => Some(w),
            None => self.beside.way(),
        }
    }

    /// The sharing windows, in the order they stack.
    pub(crate) fn sharing_windows(&mut self, ctx: &egui::Context) {
        if self.ask.open.is_none() && let Some(plan) = self.sharing.answer.take() {
            self.import_question(*plan);
        }
        if self.report.is_some() && self.ask.open.is_none() && self.sharing.take.is_none() && !self.sharing.reading && let Some(source) = self.sharing.pending.pop_front() {
            match source {
                Source::File(path) => self.import(&path),
                Source::Picture(from) => self.import_picture(from),
            }
        }
        if self.ask.open.is_none() {
            self.pick_window(ctx);
            self.wifi_review(ctx);
        }
        self.picture_window(ctx);
        self.give_window(ctx);
        self.take_window(ctx);
        self.getting_window(ctx);
    }

    /// A pack was dropped onto the window: work out what it would change (this asks Modrinth), then ask.
    fn begin_import(&mut self, source: Source) -> Option<u64> {
        if self.report.is_none() || self.ask.open.is_some() || self.sharing.reading || self.sharing.answer.is_some() || self.sharing.take.is_some() {
            self.sharing.pending.push_back(source);
            return None;
        }
        self.sharing.request += 1;
        Some(self.sharing.request)
    }

    pub(crate) fn import(&mut self, pack: &Path) {
        let Some(id) = self.begin_import(Source::File(pack.to_owned())) else { return };
        let (r, pack) = (self.report.clone().unwrap(), pack.to_path_buf());
        self.sharing.importing = Some(pack.clone()); // the file itself goes to another launcher, if one is picked
        self.sharing.reading = true;
        self.spawn(move || crate::Msg::Sharing(Msg::Plan(id, pack::plan_import(&pack, &r).map(Box::new))));
    }

    /// A pack's picture, pasted (`Ok`) or dropped as a file (`Err`): find the pack in it, then as for a file.
    pub(crate) fn import_picture(&mut self, from: Result<std::sync::Arc<egui::ColorImage>, PathBuf>) {
        let Some(id) = self.begin_import(Source::Picture(from.clone())) else { return };
        self.sharing.importing = None;
        let r = self.report.clone().unwrap();
        self.sharing.reading = true;
        self.spawn(move || {
            let (w, h, gray): (usize, usize, Vec<u8>) = match &from {
                Ok(img) => (img.size[0], img.size[1], img.pixels.iter().map(|c| picture::brightness(c.r(), c.g(), c.b(), c.a())).collect()),
                Err(path) => match picture_file(path) {
                    Ok(g) => g,
                    Err(e) => return crate::Msg::Sharing(Msg::Plan(id, Err(e))),
                },
            };
            crate::Msg::Sharing(Msg::Plan(id, pack::plan_picture(w, h, &gray, &r).map(Box::new)))
        });
    }

    /// How a pack may go in: as an installation of its own too (`Plan::alone`), and which of the two ways the question
    /// opens with. «Отдельной установкой» when the pack is for another game or loader (its mods would not start here)
    /// or when the game shown has mods of its own and the pack brings mods (it was put together without them);
    /// «Добавить к моим модам» when the game shown is the same and has no mods yet.
    fn way(&self, plan: &mut pack::Plan, file: Option<PathBuf>) -> Option<crate::screens::dialogs::Way> {
        let alone = *plan.alone.take()?;
        // Where it can be made: read with the pack, off the window's thread (`pack::places`).
        let pack::Places { home, official, launchers } = alone.places.clone();
        if !official && launchers.is_empty() {
            return None;
        }
        // Where one plays: the launcher of the game shown, when Modivi knows it; else the official one.
        let shown = self.profile().map(|p| p.launcher.as_str()).and_then(|l| launchers.iter().map(|(x, _)| *x).find(|x| *x == l));
        let at = shown.or_else(|| (!official).then(|| launchers[0].0));
        let r = self.report.as_ref()?;
        let theirs = &plan.game;
        let mods = |items: &[Item]| items.iter().any(|it| it.kind == Kind::Mod);
        let why = if !plan.warn.is_empty() {
            t!("sharing-way-why-game", theirs = theirs.label(), mine = r.profile.label())
        } else if mods(&r.items) && alone.choices.iter().any(|c| matches!(c.fix, Fix::Get { kind: Kind::Mod, .. } | Fix::Extract { kind: Kind::Mod, .. } | Fix::Foreign { kind: Kind::Mod, .. })) {
            t!("sharing-way-why-mods", game = self.game_name())
        } else {
            String::new()
        };
        let name = if plan.name.contains(theirs.mc.as_str()) { plan.name.clone() } else { t!("sharing-way-name", name = &plan.name, mc = &theirs.mc) };
        let other = crate::screens::dialogs::Side { choices: alone.choices, notes: alone.notes, kept: alone.kept, warn: alone.warn, danger: false, strange: alone.strange.map(|group| crate::screens::dialogs::Strange { group, antivirus: alone.antivirus, asked: None }) };
        let mut way = crate::screens::dialogs::Way { own: false, why, other, name, place: home.join("games"), mine: true, game: theirs.clone(), home, into: self.game_name(), pick: false, at, official, launchers, pack: file, dir: Default::default() };
        way.refresh();
        Some(way)
    }

    fn import_question(&mut self, mut plan: pack::Plan) {
        let file = self.sharing.importing.take();
        let way = self.way(&mut plan, file);
        // A world alone (a map from a site): nothing of mods, nor "with its mods".
        let alone = plan.world.is_some() && plan.choices.iter().all(|c| matches!(c.fix, Fix::World { .. }));
        let mut notes = match () {
            _ if plan.choices.is_empty() => vec![t!("sharing-import.nothing")],
            _ if alone => Vec::new(),
            _ => vec![t!("sharing-import.pick")],
        };
        notes.extend(plan.notes);
        self.ask.open = Some(Confirm {
            agreed: vec![crate::stage::AS_IT_IS.into()],
            from: crate::screens::dialogs::Asker::Pack,
            title: match &plan.world {
                Some(w) if alone => t!("sharing-world-import.alone", world = w),
                Some(w) => t!("sharing-world-import", world = w),
                None => t!("sharing-import", name = &plan.name),
            },
            ok: t!("sharing-import.ok"),
            danger: !plan.warn.is_empty(),
            warn: plan.warn,
            notes,
            choices: plan.choices,
            strange: plan.strange.map(|group| crate::screens::dialogs::Strange { group, antivirus: plan.antivirus, asked: None }),
            kept: plan.kept,
            way,
            ..Default::default()
        });
        // Opened on the way it advises: its list is the one shown.
        if let Some(c) = self.ask.open.as_mut().filter(|c| c.way.as_ref().is_some_and(|w| !w.why.is_empty())) {
            crate::screens::dialogs::swap_way(c);
        }
    }

    /// «Поделиться сборкой», a page behind «Ещё»: giving one's pack away, or taking someone else's, each way a card. The
    /// windows a way opens (its picture, Wi-Fi, ticking what goes in) come over the page.
    pub(crate) fn share_page(&mut self, ui: &mut egui::Ui) {
        let about = self.report.as_ref().map_or_else(|| t!("sharing-about"), |r| r.profile.label());
        if sub_page_head(ui, Icon::Share, &t!("sharing-title"), &about) {
            self.sub_back();
        }
        page_width(ui, PAGE_MAX);
        let ready = self.report.is_some() && !self.sharing.reading && !self.sharing.exporting;
        // A friend's pack left half taken, its window closed: it can be opened again from here.
        let unfinished = self.sharing.getting.as_ref().filter(|g| !g.shown).map(|g| (g.progress.files.0, g.progress.files.1));
        let (mut take, picking) = (self.sharing.share_take, self.picking());
        ui.horizontal(|ui| {
            let give = chip_icon(ui, !take, Some(Icon::Up), t!("sharing-give"));
            let receive = chip_icon(ui, take, Some(Icon::Down), t!("sharing-take"));
            if give.clicked() || (receive.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft))) {
                take = false;
                ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                give.request_focus();
            } else if receive.clicked() || (give.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight))) {
                take = true;
                ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                receive.request_focus();
            }
        });
        ui.add_space(8.0);
        if let Some(r) = &self.report && self.sharing.flow.scan != Some(self.scans) {
            self.sharing.review_wifi = false;
            self.sharing.flow.sync(r, self.scans, self.sharing.export_pick.as_mut());
        }
        if !take { self.learning.inline(ui, crate::screens::tour::Advice::Share); }
        let go = if take {
            take_side(ui, ready, picking, unfinished)
        } else if let Some(r) = &self.report {
            give_side(ui, r, &mut self.sharing, ready)
        } else {
            spinner(ui);
            None
        };
        self.sharing.share_take = take;
        let ctx = ui.ctx().clone();
        match go {
            Some(Go::Save) => self.save_pack(self.sharing.flow.keep.clone()),
            Some(Go::Picture) => self.make_picture(self.sharing.flow.keep.clone()),
            Some(Go::Wifi) => self.sharing.review_wifi = true,
            Some(Go::Pick(what)) => {
                self.sharing.export_pick = Some(self.sharing.flow.keep.clone());
                self.sharing.pick_for = what;
                self.sharing.export_filter.clear();
            }
            Some(Go::Find) if self.report.is_some() => self.start_take(),
            Some(Go::Copy) => {
                if let Some(r) = &self.report {
                    ctx.copy_text(pack::text_list(r));
                    self.log.push(t!("sharing-copied"));
                }
            }
            Some(Go::Server) => {
                if let Some(r) = &self.report {
                    let r = r.clone();
                    if std::mem::replace(&mut self.sharing.exporting, true) { return; }
                    self.spawn(move || crate::Msg::Sharing(Msg::Exported(match pack::server_folder(&r, &pack::downloads_dir()) {
                        Ok(path) => {
                            open(&path);
                            Ok(t!("sharing-server-done", folder = changes::name(&path)))
                        }
                        Err(e) => Err((t!("sharing-server-failed", error = crate::fault::told(&e)), e)),
                    })));
                }
            }
            Some(Go::OwnServer) => self.open_own_server(),
            Some(Go::Resume) => {
                if let Some(g) = &mut self.sharing.getting {
                    g.shown = true;
                }
            }
            Some(Go::World) => self.open_world_share(),
            Some(Go::Choose(what)) => self.pick_files(what),
            Some(Go::Paste) => self.paste_picture(&ctx),
            Some(Go::Find) | None => {}
        }
    }

    /// Tells the window what happens on the network.
    fn lan_tell(&self) -> lan::Tell {
        let send = self.sender();
        std::sync::Arc::new(move |e| send(crate::Msg::Sharing(Msg::Lan(e))))
    }

    fn shared_file(&self) -> PathBuf {
        prefs::home(&self.root).join("lan").join("share.json")
    }

    fn wifi_review(&mut self, ctx: &egui::Context) {
        if !self.sharing.review_wifi {
            return;
        }
        let flow = &self.sharing.flow;
        let (Some(r), Some(preview)) = (&self.report, &flow.preview) else {
            self.sharing.review_wifi = false;
            return;
        };
        if flow.scan != Some(self.scans) || self.sharing.pick_for != PickFor::Wifi || self.sharing.starting || self.sharing.give.is_some() {
            self.sharing.review_wifi = false;
            return;
        }
        let (mut cancel, mut start) = (false, false);
        let closed = dismissible(ctx, "wifi-review", (ctx.content_rect().width() - 72.).min(620.), &packflow::confirm_title(), |ui| {
            hint(ui, &packflow::review());
            crate::ui::giving_way(ui, 380.0, |ui, room| {
                egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(room).roomy(ui, |ui| {
                    for it in r.items.iter().filter(|it| preview.sent.contains(&it.path)) {
                        ui.horizontal_top(|ui| {
                            icon(ui, icon_of(it), it.name(), 24.);
                            ui.add(egui::Label::new(format!("{} · {}", it.name(), it.file)).wrap());
                        });
                    }
                });
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                start = primary(ui, !preview.sent.is_empty() && preview.blocked.is_none(), &t!("sharing-wifi-start"), ACCENT).clicked();
                cancel = ui.button(t!("common-cancel")).clicked();
            });
        });
        if closed || cancel || start {
            self.sharing.review_wifi = false;
        }
        if start && !cancel && !closed {
            self.start_give(flow.keep.clone(), None);
        }
    }

    /// Shares the files in `keep` (and whatever they need) over Wi-Fi, with `code` when going on after a restart.
    fn start_give(&mut self, keep: HashSet<PathBuf>, code: Option<String>) {
        let Some(r) = &self.report else { return };
        if self.sharing.starting {
            return;
        }
        if let Err(why) = pack::check_selection(r, &keep) {
            self.failed(why, String::new());
            return;
        }
        let (list, files) = pack::lan_list(r, &keep);
        let counts = pack::counts(r,&keep);
        if list.files.is_empty() || list.files.len()!=counts.iter().sum::<usize>() {
            self.log.push(packflow::empty());
            return;
        }
        let icons = faces(r, &keep).into_iter().take(8).map(|(url, _)| url).collect();
        let size = list.files.iter().map(|f| f.size).sum();
        let offer = lan::Offer { code: code.unwrap_or_else(lan::new_code), id: list.id.clone(), mc: r.profile.mc.clone(), counts, icons, size, port: 0 };
        let (keep, path, tell) = (keep.into_iter().collect(), self.shared_file(), self.lan_tell());
        self.sharing.starting = true;
        // Off the window's thread: the port of a sharing stopped a moment ago can take seconds to come free.
        self.spawn(move || {
            let got = lan::share(serde_json::to_vec(&list).unwrap_or_default(), files, offer.clone(), tell);
            crate::Msg::Sharing(Msg::Given(got, offer, keep, path))
        });
    }

    /// Sharing over Wi-Fi started (or not): it is noted in `share.json`, to go on after Modivi was closed.
    fn given(&mut self, got: Result<lan::Share, String>, offer: lan::Offer, keep: Vec<PathBuf>, path: PathBuf) {
        self.sharing.starting = false;
        match got {
            Ok(s) => {
                let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
                let _ = prefs::write_whole(&path, &serde_json::to_vec(&Shared { code: offer.code.clone(), keep: keep.clone() }).unwrap_or_default());
                let last = self.ctx.input(|i| i.time);
                self.sharing.give = Some(Give { share: Some(s), offer, keep, served: (0, 0), last });
            }
            Err(e) => self.failed(t!("sharing-give-failed", error = crate::fault::told(&e)), e),
        }
    }

    /// Stops sharing for good: nothing to go on with after a restart.
    fn stop_give(&mut self) {
        self.sharing.give = None;
        let _ = std::fs::remove_file(self.shared_file());
    }

    fn start_take(&mut self) {
        if self.sharing.getting.is_some() || self.sharing.reading { return; }
        self.sharing.request += 1;
        match lan::look(self.lan_tell()) {
            Ok(look) => {
                let since = self.ctx.input(|i| i.time);
                self.sharing.take = Some(Take { _look: look, found: Vec::new(), since, asking: None });
            }
            Err(e) => self.failed(t!("sharing-take-failed", why = crate::fault::told(&e)), e),
        }
    }

    /// Asks a friend's computer for the list of its pack, then works out what it would change, as for a file.
    fn take_pack(&mut self, from: SocketAddr, offer: lan::Offer) {
        let Some(k) = self.sharing.take.as_mut().filter(|k| k.asking.is_none()) else { return };
        let Some(r) = self.report.clone() else { return };
        let id = self.sharing.request;
        k.asking = Some(offer.code.clone());
        let base = prefs::home(&self.root).join("received");
        self.spawn(move || {
            let list = lan::fetch_list(from, &offer.code).map_err(trouble).and_then(|b| serde_json::from_slice::<pack::LanList>(&b).map_err(|e| e.to_string()));
            let list = list.and_then(|list| if list.matches_offer(&offer.id) { Ok(list) } else { Err(t!("sharing-changed-pack")) });
            crate::Msg::Sharing(Msg::LanPlan(id, list.map(|list| {
                // The id came over the network: only hex digits make the folder's name.
                let safe: String = list.id.chars().filter(|c| c.is_ascii_hexdigit()).take(32).collect();
                let dir = base.join(if safe.is_empty() { "pack".into() } else { safe });
                let plan = pack::plan_lan(&list, &dir, &r);
                let sizes = list.files.iter().map(|f| (f.sha1.to_lowercase(), f.size)).collect();
                Box::new((plan, LanCtx { id: list.id, name: list.name, dir, sizes }))
            })))
        });
    }

    fn lan_plan(&mut self, got: Result<Box<(pack::Plan, LanCtx)>, String>) {
        let Some(k) = &mut self.sharing.take else { return };
        k.asking = None;
        if self.ask.open.is_some() { return; }
        match got {
            Ok(got) => {
                let (plan, ctx) = *got;
                self.sharing.take = None;
                self.import_question(plan);
                if let Some(c) = &mut self.ask.open {
                    c.notes.push(t!("sharing-get-from-friend"));
                    c.lan = Some(ctx);
                }
            }
            Err(e) => self.failed(t!("sharing-take-failed", why = crate::fault::told(&e)), e),
        }
    }

    /// The player said yes to a friend's pack: its chosen files are taken first (kept on disk, so this goes on
    /// after a restart), then put in.
    pub(crate) fn start_getting(&mut self, ctx: LanCtx, fixes: Vec<Fix>) {
        if self.sharing.getting.is_some() { return; }
        let (mut needs, mut steps) = (Vec::new(), Vec::new());
        for f in fixes {
            let scan = matches!(f, Fix::Foreign { .. });
            match f {
                Fix::Extract { entry, kind, old, .. } | Fix::Foreign { entry, kind, old, .. } => {
                    let Some((sha1, file)) = entry.split_once('/') else { continue };
                    needs.push(lan::Need { sha1: sha1.into(), file: file.into(), size: ctx.sizes.get(sha1).copied().unwrap_or(0) });
                    steps.push(Step::Take { kind: kind.dir().into(), sha1: sha1.into(), file: file.into(), old, scan });
                }
                Fix::Toggle { kind, path, on: true } => steps.push(Step::SwitchOn { kind: kind.dir().into(), path }),
                _ => {}
            }
        }
        let session = Session { blocked: 0, id: ctx.id, name: ctx.name, needs, steps };
        session.save(&ctx.dir);
        let progress = session.progress(&ctx.dir);
        self.sharing.getting = Some(Getting { session, dir: ctx.dir, job: None, progress, stage: Stage::Taking, waiting: false, shown: true, task: None });
        self.go_on_getting();
    }

    /// Takes what is still missing, from whoever shares that pack now.
    fn go_on_getting(&mut self) {
        self.sharing.receiving += 1;
        let id = self.sharing.receiving;
        let send = self.sender();
        let tell: lan::Tell = std::sync::Arc::new(move |e| send(crate::Msg::Sharing(Msg::Received(id, e))));
        let Some(g) = &mut self.sharing.getting else { return };
        (g.progress, g.stage, g.waiting, g.shown) = (g.session.progress(&g.dir), Stage::Taking, false, true);
        g.job = Some(lan::receive(g.dir.clone(), g.session.id.clone(), g.session.needs.clone(), tell));
    }

    /// Another game shown: a pack being taken goes into its own game only, the one its files wait in. Here it stops, and
    /// waits there as after a restart: that game shown again offers to go on (`lan_scanned`). It went into whatever game
    /// was shown when its last file came, and the file it replaced went into that game's backup.
    pub(crate) fn lan_game_shown(&mut self) {
        self.sharing.flow = Default::default();
        self.sharing.review_wifi = false;
        self.sharing.export_pick = None;
        self.sharing.request += 1;
        self.sharing.take = None;
        self.sharing.pending.clear();
        self.sharing.answer = None;
        self.sharing.importing = None;
        self.sharing.reading = false;
        if self.sharing.getting.as_ref().is_some_and(|g| !g.dir.starts_with(prefs::home(&self.root))) {
            self.sharing.getting = None; // its taking stops with it (`lan::Job`)
        }
    }

    /// All the files are here: put them in place, through the usual way (backup, history, undo).
    fn put_in(&mut self) {
        let Some(g) = &mut self.sharing.getting else { return };
        g.job = None;
        let have: HashSet<&str> = self.report.as_ref().map(|r| r.items.iter().map(|it| it.local.sha1.as_str()).collect()).unwrap_or_default();
        let mut fixes = Vec::new();
        for s in &g.session.steps {
            match s {
                // Already in place, from a try before this one.
                Step::Take { sha1, .. } if have.contains(sha1.as_str()) => {}
                Step::Take { kind, sha1, file, old, scan } => {
                    if let Some(kind) = Kind::from_dir(kind) {
                        let (pack, entry, old) = (g.dir.clone(), format!("{sha1}/{file}"), old.clone().filter(|o| o.exists()));
                        fixes.push(if *scan { Fix::Foreign { pack, entry, kind, old } } else { Fix::Extract { pack, entry, kind, old } });
                    }
                }
                Step::SwitchOn { kind, path } => {
                    if let (Some(kind), true) = (Kind::from_dir(kind), path.exists()) {
                        fixes.push(Fix::Toggle { kind, path: path.clone(), on: true });
                    }
                }
            }
        }
        g.stage = Stage::Putting;
        let some = !fixes.is_empty();
        enable_packs(&mut fixes);
        self.agreeing(vec![crate::stage::AS_IT_IS.into()], |app| app.run(fixes));
        // The files are checked once the task that puts them in is over (with nothing to put in: the next reading).
        let task = self.queue.tasks.last().filter(|t| some && t.active()).map(|t| t.id);
        if let Some(g) = &mut self.sharing.getting {
            g.task = task;
        }
    }

    // The warning can be dismissed before the scan ends. Keep the result with this transfer, including on retry.
    pub(crate) fn lan_blocked(&mut self, task: u64, files: &[String]) {
        let Some(g) = self.sharing.getting.as_mut().filter(|g| g.task == Some(task) && !files.is_empty()) else { return };
        let s = &mut g.session;
        let before = s.needs.len();
        s.needs.retain(|n| !files.contains(&n.file));
        s.steps.retain(|step| !matches!(step, Step::Take { file, .. } if files.contains(file)));
        s.blocked += before - s.needs.len();
        s.save(&g.dir);
    }

    /// After every full scan: once, what was left unfinished last time; and after putting a pack in, the check
    /// that every one of its files is in its place.
    pub(crate) fn lan_scanned(&mut self) {
        // A pack half taken in this game folder (last time, or before another game was shown): offered to go on.
        if self.sharing.sought.as_ref() != Some(&self.root) {
            self.sharing.sought = Some(self.root.clone());
            if self.sharing.getting.is_none()
                && let Some((dir, session)) = sessions(&self.root).into_iter().next()
            {
                let progress = session.progress(&dir);
                self.sharing.getting = Some(Getting { session, dir, job: None, progress, stage: Stage::Paused, waiting: true, shown: true, task: None });
            }
        }
        if !self.sharing.resumed {
            self.sharing.resumed = true;
            if let Some(s) = scan::read_json::<Shared>(&self.shared_file()) {
                let offer = lan::Offer { code: s.code, ..Default::default() };
                self.sharing.give = Some(Give { share: None, offer, keep: s.keep, served: (0, 0), last: 0.0 });
            }
        }
        let queue = &self.queue;
        let Some(g) = self.sharing.getting.as_mut().filter(|g| g.stage == Stage::Putting && g.task.is_none_or(|id| queue.over(id))) else { return };
        let have: HashSet<&str> = self.report.as_ref().map(|r| r.items.iter().map(|it| it.local.sha1.as_str()).collect()).unwrap_or_default();
        let missing: Vec<String> = g.session.taken().filter(|(sha1, _)| !have.contains(sha1)).map(|(_, file)| file.to_string()).collect();
        g.shown = true;
        if missing.is_empty() {
            // Our own copies are of no use now.
            lan::discard(&g.dir);
            g.stage = Stage::Done(g.session.taken().count());
        } else {
            g.stage = Stage::Missing(missing);
        }
    }

    fn lan_event(&mut self, e: lan::Event) {
        let now = self.ctx.input(|i| i.time);
        match e {
            lan::Event::Served(files, bytes) => {
                if let Some(g) = &mut self.sharing.give {
                    (g.served, g.last) = ((files, bytes), now);
                }
            }
            lan::Event::Found(list) => {
                if let Some(k) = &mut self.sharing.take {
                    k.found = list;
                }
            }
            lan::Event::Getting(p) => {
                if let Some(g) = self.sharing.getting.as_mut().filter(|g| g.stage == Stage::Taking) {
                    (g.progress, g.waiting) = (p, false);
                }
            }
            lan::Event::Waiting => {
                if let Some(g) = &mut self.sharing.getting {
                    g.waiting = true;
                }
            }
            lan::Event::Got(Ok(())) => {
                if self.sharing.getting.as_ref().is_some_and(|g| g.stage == Stage::Taking) {
                    self.put_in();
                }
            }
            lan::Event::Got(Err(t)) => {
                if let Some(g) = &mut self.sharing.getting {
                    (g.job, g.stage, g.shown) = (None, Stage::Failed(trouble(t)), true);
                }
            }
        }
    }

    fn give_window(&mut self, ctx: &egui::Context) {
        let Some(g) = &mut self.sharing.give else { return };
        // Nobody took anything for a quarter of an hour: the sharing stops by itself.
        let now = ctx.input(|i| i.time);
        if g.share.is_some() && now - g.last > 15.0 * 60.0 {
            self.stop_give();
            self.log.push(t!("sharing-give-stopped"));
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(30));
        let mc = self.report.as_ref().map(|r| r.profile.mc.clone()).unwrap_or_default();
        let (mut stop, mut settings, mut again) = (false, false, false);
        let head = if g.share.is_none() { t!("sharing-give-resume-title") } else { t!("sharing-give-title") };
        let closed = dialog(ctx, "give", 560.0, Some((Icon::Wifi, *GREEN)), &head, |ui| {
            if g.share.is_none() {
                // Modivi was closed while sharing: a friend may be waiting to take the rest.
                ui.add(egui::Label::new(t!("sharing-give-resume")).wrap());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    again = primary(ui, true, &t!("sharing-give-resume-ok"), ACCENT).clicked();
                    stop = ui.button(t!("sharing-give-resume-no")).clicked();
                });
                return;
            }
            card(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(t!("sharing-give-code")).weak());
                    // The size of the big numbers of the first page: their letters are made already.
                    ui.label(RichText::new(&g.offer.code).size(34.0).strong().color(GREEN));
                });
            });
            pack_face(ui, &mc, g.offer.counts, &g.offer.icons);
            ui.add_space(4.0);
            hint(ui, &t!("sharing-give-how", code = g.offer.code.as_str()));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let (color, text) = match g.served {
                    (0, 0) => (ORANGE, t!("sharing-give-waiting")),
                    (n, bytes) => (GREEN, t!("sharing-give-served", n = n, size = size_text(bytes))),
                };
                dot(ui, color);
                ui.label(RichText::new(text).strong());
            });
            point(ui, ORANGE, t!("sharing-give-firewall", os = crate::os::NAME, allow = sys!("sharing-allow-access")));
            egui::CollapsingHeader::new(t!("sharing-give-trouble")).id_salt("give-trouble").show(ui, |ui| {
                ui.add(egui::Label::new(t!("sharing-give-trouble-text", os = crate::os::NAME, cancel = sys!("sharing-cancel"))).wrap());
                if cfg!(windows) {
                    settings = ui.button(t!("sharing-give-settings")).clicked();
                }
            });
            ui.add_space(6.0);
            stop = ui.button(t!("common-stop")).clicked();
        });
        if settings {
            crate::os::firewall_settings();
        }
        if again {
            let (keep, code) = self.sharing.give.as_ref().map(|g| (g.keep.iter().cloned().collect(), g.offer.code.clone())).unwrap_or_default();
            self.sharing.give = None;
            self.start_give(keep, Some(code));
        } else if stop || (closed && g.share.is_none()) {
            self.stop_give();
        }
    }

    fn take_window(&mut self, ctx: &egui::Context) {
        let Some(k) = &mut self.sharing.take else { return };
        let now = ctx.input(|i| i.time);
        // The tips come after a few seconds with nothing found: a repaint then shows them.
        if k.found.is_empty() && now - k.since < TIPS_AFTER {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(TIPS_AFTER - (now - k.since)));
        }
        let mine = self.report.as_ref().map(|r| r.profile.mc.clone()).unwrap_or_default();
        let (mut get, mut close) = (None, false);
        let closed = dialog(ctx, "take", 600.0, Some((Icon::Wifi, *GREEN)), &t!("sharing-take-title"), |ui| {
            if k.found.is_empty() {
                hint(ui, &t!("sharing-take-looking"));
                if now - k.since >= TIPS_AFTER {
                    ui.add_space(6.0);
                    ui.label(RichText::new(t!("sharing-take-none")).strong());
                    for tip in [t!("sharing-take-none-shared"), t!("sharing-take-none-network"), t!("sharing-take-none-allowed")] {
                        point(ui, ORANGE, tip);
                    }
                }
            } else {
                hint(ui, &t!("sharing-take-found"));
                let list = giving_way(ui, 420.0, |ui, room| egui::ScrollArea::vertical().max_height(room).roomy(ui, |ui| {
                    for (addr, o) in &k.found {
                        card(ui, |ui| {
                            egui::Sides::new().show(
                                ui,
                                |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(&o.code).size(22.0).strong().color(GREEN));
                                        pack_face(ui, &o.mc, o.counts, &o.icons);
                                        ui.label(RichText::new(size_text(o.size)).small().weak());
                                        if o.mc != mine && !mine.is_empty() {
                                            ui.label(RichText::new(t!("sharing-take-other-game", theirs = o.mc.as_str(), mine = mine.as_str())).color(ORANGE));
                                        }
                                    });
                                },
                                |ui| match &k.asking {
                                    Some(code) if *code == o.code => {
                                        ui.label(RichText::new(t!("sharing-take-listing")).weak());
                                    }
                                    _ => {
                                        let get_pack = primary(ui, k.asking.is_none(), &t!("sharing-take-get"), ACCENT);
                                        crate::ui::choice_name(&get_pack, &t!("sharing-take-get"), &o.code);
                                        if get_pack.clicked() {
                                            get = Some((*addr, o.clone()));
                                        }
                                    }
                                },
                            );
                        });
                    }
                }));
                fade_below(ui, &list);
            }
            ui.add_space(6.0);
            close = ui.button(t!("common-close")).clicked();
        });
        if let Some((addr, offer)) = get {
            self.take_pack(addr, offer);
        } else if close || closed {
            self.sharing.take = None;
        }
    }

    /// Taking a friend's pack: list, files, putting in, checking — with how far it has got.
    fn getting_window(&mut self, ctx: &egui::Context) {
        let Some(g) = self.sharing.getting.as_mut().filter(|g| g.shown) else { return };
        let mut act = Do::Nothing;
        let closed = dialog(ctx, "getting", 600.0, Some((Icon::Wifi, *GREEN)), &t!("sharing-get-title"), |ui| {
            hint(ui, &g.session.name);
            ui.add_space(6.0);
            getting_steps(ui, &g.stage);
            ui.add_space(8.0);
            act = getting_stage(ui, g);
        });
        if act == Do::Nothing && closed {
            // Esc or a click outside: the window goes, the work does not (the sharing window can bring it back).
            act = if matches!(g.stage, Stage::Done(_)) { Do::Close } else { Do::Hide };
        }
        match act {
            Do::Nothing => {}
            Do::GoOn => self.go_on_getting(),
            Do::Stop => {
                self.sharing.receiving += 1;
                g.waiting = false;
                (g.job, g.stage) = (None, Stage::Paused);
                g.progress = g.session.progress(&g.dir);
            }
            Do::Hide => g.shown = false,
            Do::Close => self.sharing.getting = None,
            Do::Cancel => {
                self.sharing.receiving += 1;
                g.job = None;
                lan::discard(&g.dir);
                self.sharing.getting = None;
            }
        }
    }

    /// The picture of the files in `keep` (and of whatever they need), shown in its own window.
    fn make_picture(&mut self, keep: HashSet<PathBuf>) {
        let Some(r) = &self.report else { return };
        if let Err(why) = pack::check_selection(r, &keep) {
            self.failed(why, String::new());
            return;
        }
        let (bytes, left, counts) = pack::picture_bytes(r, &keep);
        if counts.iter().sum::<usize>() == 0 {
            self.failed(t!("sharing-picture-empty"), String::new());
        } else if let Some(grid) = picture::encode(&bytes) {
            let sent = pack::picture_paths(r,&keep);
            let icons = faces(r, &sent);
            self.sharing.picture = Some(Picture { grid, counts, icons, left, head: Rect::NOTHING, foot: Rect::NOTHING, waiting: None });
        } else {
            self.failed(t!("sharing-picture-too-big"), String::new());
        }
    }

    fn picture_window(&mut self, ctx: &egui::Context) {
        let Some(p) = &mut self.sharing.picture else { return };
        let mc = self.report.as_ref().map(|r| r.profile.mc.clone()).unwrap_or_default();
        let (mut copy, mut save, mut close) = (false, false, false);
        let closed = dialog(ctx, "picture", 640.0, None, &t!("sharing-picture"), |ui| {
            // As it will look in a chat: the app's own dark colours, whatever the window's theme.
            let edge = egui::Stroke::new(1.0, Color32::from_rgb(58, 63, 72));
            egui::Frame::new().fill(CARD).stroke(edge).corner_radius(12.0).inner_margin(egui::Margin::same(18)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let head = ui.scope(|ui| {
                    ui.horizontal(|ui| {
                        logo(ui, 3.0);
                        ui.add_space(10.0);
                        ui.label(RichText::new(t!("sharing-picture-name", mc = mc.as_str())).size(20.0).strong().color(WORDS));
                    });
                    ui.horizontal(|ui| {
                        for text in count_words(p.counts) {
                            pill(ui, &text, ACCENT.gamma_multiply(0.25), GRASS);
                        }
                    });
                    if !p.icons.is_empty() {
                        ui.horizontal(|ui| {
                            for (url, name) in &p.icons {
                                icon(ui, url, name, 26.0).tip(name.as_str());
                            }
                        });
                    }
                });
                p.head = head.response.rect.expand(8.0);
                ui.add_space(10.0);
                // Only the code can be smaller: the words are cut out of the window's own picture, so they stay whole in sight.
                giving_way(ui, 330.0, |ui, room| code_preview(ui, &p.grid, room));
                ui.add_space(10.0);
                let foot = ui.scope(|ui| ui.label(RichText::new(t!("sharing-picture-how", keys = paste_keys())).small().color(QUIET)));
                p.foot = foot.response.rect.expand(8.0);
            });
            if !p.left.is_empty() {
                ui.add_space(6.0);
                let names: Vec<&str> = p.left.iter().map(String::as_str).collect();
                point(ui, ORANGE, t!("sharing-picture-left", n = names.len(), names = short_list(&names, 5)));
            }
            ui.add_space(8.0);
            let free = p.waiting.is_none();
            ui.horizontal(|ui| {
                copy = primary(ui, free, &t!("sharing-picture-copy"), ACCENT).clicked();
                save = ui.add_enabled(free, Button::new(t!("sharing-picture-save"))).clicked();
                close = ui.button(t!("common-close")).clicked();
            });
        });
        if close || closed {
            self.sharing.picture = None;
        } else if copy || save {
            self.shoot_picture(ctx, copy);
        }
    }

    /// "Copy" or "save": the words come from the window as drawn, in the window's language and font, so the
    /// window is photographed first (`picture_shot` goes on).
    fn shoot_picture(&mut self, ctx: &egui::Context, copy: bool) {
        let Some(p) = self.sharing.picture.as_mut().filter(|p| p.waiting.is_none()) else { return };
        p.waiting = Some(copy);
        let send = self.sender();
        ctx.request_screenshot(move |shot| send(crate::Msg::Sharing(Msg::Shot(shot))));
    }

    /// The screenshot asked for by "copy" or "save" has come: make the picture from it.
    fn picture_shot(&mut self, shot: &egui::ColorImage) {
        let Some(p) = &mut self.sharing.picture else { return };
        let Some(copy) = p.waiting.take() else { return };
        let image = card_image(shot, p.head, p.foot, self.ctx.pixels_per_point(), &p.grid);
        if copy {
            self.ctx.copy_image(image);
            self.log.push(t!("sharing-picture-copied", keys = paste_keys()));
            return;
        }
        let mc = self.report.as_ref().map(|r| r.profile.mc.clone()).unwrap_or_default();
        let (w, h) = (image.size[0] as u32, image.size[1] as u32);
        let rgba: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
        self.spawn(move || match pack::save_picture(&pack::downloads_dir(), &mc, w, h, &rgba) {
            Ok(path) => {
                reveal(&path);
                crate::Msg::Log(t!("sharing-picture-saved", file = changes::name(&path)))
            }
            Err(e) => crate::Msg::Failed(t!("sharing-picture-save-failed", error = crate::fault::told(&e)), e),
        });
    }

    fn save_pack(&mut self, keep: HashSet<PathBuf>) {
        let Some(r) = self.report.clone() else { return };
        if std::mem::replace(&mut self.sharing.exporting, true) { return; }
        self.spawn(move || crate::Msg::Sharing(Msg::Exported(match pack::export(&r, &pack::downloads_dir(), &keep) {
            Ok(path) => {
                reveal(&path);
                Ok(t!("sharing-pack-saved", file = changes::name(&path)))
            }
            Err(e) => Err((t!("sharing-pack-failed", error = crate::fault::told(&e)), e)),
        })));
        self.log.push(t!("sharing-pack-saving"));
    }

    /// Ticks for what goes into the pack. What the ticked mods need goes in too, and cannot be unticked.
    fn pick_window(&mut self, ctx: &egui::Context) {
        let (Some(r), Some(pick)) = (&self.report, &mut self.sharing.export_pick) else {
            self.sharing.export_pick = None;
            return;
        };
        let extra = pack::needed(r, pick);
        let what = self.sharing.pick_for;
        let (mut save, mut back) = (false, false);
        let closed = dismissible(ctx, "pick", (ctx.content_rect().width() - 72.0).min(660.0), &t!("sharing-pick-title"), |ui| {
            hint(ui, &t!("sharing-pick-hint"));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let field =
                    ui.add(egui::TextEdit::singleline(&mut self.sharing.export_filter).hint_text(t!("sharing-pick-find")).desired_width(220.0));
                name_for_reader(&field, || t!("sharing-pick-find")); // the grey words go once one types
                let find = self.sharing.export_filter.to_lowercase();
                let visible = || r.items.iter().filter(|it| self.sharing.flow.all.contains(&it.path) && it.name().to_lowercase().contains(&find));
                if crate::ui::small_button(ui, t!("windows-tick-all")).clicked() {
                    pick.extend(visible().map(|it| it.path.clone()));
                }
                if crate::ui::small_button(ui, t!("windows-untick-all")).clicked() {
                    for it in visible() {
                        pick.remove(&it.path);
                    }
                }
            });
            let find = self.sharing.export_filter.to_lowercase();
            // The list takes what the screen leaves, so the buttons below always fit.
            crate::ui::giving_way(ui, 410.0, |ui, room| {
                egui::ScrollArea::vertical().max_height(room).auto_shrink([false, true]).roomy(ui, |ui| {
                    for tab in [Tab::Mods, Tab::Libraries, Tab::Packs, Tab::Shaders] {
                        let mut list: Vec<&Item> = r
                            .items
                            .iter()
                            .filter(|it| in_tab(tab, it) && self.sharing.flow.all.contains(&it.path) && it.name().to_lowercase().contains(&find))
                            .collect();
                        if list.is_empty() {
                            continue;
                        }
                        list.sort_by_key(|it| it.name().to_lowercase());
                        ui.add_space(6.0);
                        let head = match tab {
                            Tab::Mods => t!("sharing-pick-mods", n = list.len()),
                            Tab::Libraries => t!("sharing-pick-libraries", n = list.len()),
                            Tab::Packs => t!("sharing-pick-packs", n = list.len()),
                            _ => t!("sharing-pick-shaders", n = list.len()),
                        };
                        ui.label(RichText::new(head).strong());
                        for it in list {
                            let by = extra.get(&it.path);
                            let mut on = by.is_some() || pick.contains(&it.path);
                            let note = if what == PickFor::Picture && pack::picture_key(it).is_none() {
                                if r.online.as_deref() == Some("") && pack::stranger(r, it) {
                                    t!("sharing-pick-strange-picture")
                                } else {
                                    packflow::not_in_picture()
                                }
                            } else if r.online.as_deref() == Some("") && pack::stranger(r, it) {
                                t!("sharing-pick-strange")
                            } else if it.current.is_some() {
                                "Modrinth".to_string()
                            } else {
                                String::new()
                            };
                            let needed = by.map(|name| t!("sharing-pick-needed", name = name));
                            let changed = packflow::pick_row(ui, it, &mut on, &note, needed.as_deref());
                            if changed {
                                if on {
                                    pick.insert(it.path.clone());
                                } else {
                                    pick.remove(&it.path);
                                }
                            }
                        }
                    }
                });
            });
            ui.add_space(6.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                save = primary(ui, true, &packflow::apply_label(), ACCENT).clicked();
                back = ui.button(t!("common-cancel")).clicked();
            });
        });
        if save {
            if let Some(keep) = self.sharing.export_pick.take() {
                self.sharing.flow.commit(keep);
            }
        } else if back || closed {
            self.sharing.export_pick = None;
        }
    }

}

/// The widest and tallest picture of a pack that is read: more than any screen's screenshot.
const PICTURE_SIDE: u32 = 16_384;

pub(crate) fn enable_packs(fixes: &mut Vec<Fix>) {
    // Only new, selected resource packs. A replacement keeps the state of the file it replaces.
    let files: Vec<_> = fixes.iter().filter_map(|fix| match fix {
        Fix::Get { kind: Kind::Pack, new } => Some(new.file.clone()),
        Fix::Extract { kind: Kind::Pack, entry, old: None, .. } => Some(entry.rsplit('/').next()?.to_owned()),
        _ => None,
    }).collect();
    fixes.extend(files.into_iter().map(|file| Fix::On { kind: Kind::Pack, file }));
}

/// A pack's picture from a file, in shades of grey: width, height, a brightness a pixel. Told by what is in the file,
/// not by its name: a picture saved from a chat often has another kind's extension (a PNG as ".jpg"). Why not, in
/// words for the window.
fn picture_file(path: &Path) -> Result<(usize, usize, Vec<u8>), String> {
    let mut limits = image::Limits::default();
    (limits.max_image_width, limits.max_image_height) = (Some(PICTURE_SIDE), Some(PICTURE_SIDE));
    let read = || {
        let mut r = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?;
        r.limits(limits);
        r.decode().ok()
    };
    let i = read().ok_or_else(|| t!("sharing-picture-unreadable"))?.to_rgba8();
    let pre = |v: u8, a: u8| (v as u32 * a as u32 / 255) as u8;
    let gray = i.pixels().map(|p| picture::brightness(pre(p[0], p[3]), pre(p[1], p[3]), pre(p[2], p[3]), p[3])).collect();
    Ok((i.width() as usize, i.height() as usize, gray))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pack's picture in the smallest window, and with text at 200 % in a usual one: the title and the buttons are on
    /// screen (the code gives way); they were cut off at both edges.
    #[test]
    fn the_pack_picture_fits_a_low_window() {
        use crate::testkit::{self, Window};
        let (root, ctx, mut app) = packed("picture-low");
        let keep = app.report.as_ref().unwrap().items.iter().map(|it| it.path.clone()).collect();
        app.make_picture(keep);
        assert!(app.sharing.picture.is_some(), "{:?}", app.log);
        for (wide, tall) in [(900.0, 560.0), (813.0, 418.0)] {
            let t = Window::new(&ctx, wide, tall).settle(&mut app);
            testkit::on_screen(&t, tall, &[t!("sharing-picture"), t!("common-close")]);
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// The three ways to send are cards of one height. What goes in (to pick, or to look over before Wi-Fi) in the
    /// lowest window: the title and the buttons are on screen, and the list's bar is at the window's edge.
    #[test]
    fn the_pack_windows_fit_a_low_window() {
        use crate::testkit::{self, Window};
        let (root, ctx, mut app) = packed("pick-low");
        app.sub_page(Tab::Share);
        let mut w = Window::new(&ctx, 900.0, 560.0);
        let t = w.until(&mut app, 20.0, |t| t.nodes.iter().any(|(_, n)| n.label() == Some(&t!("sharing-pick")) && !n.is_disabled()));
        let ways: Vec<_> = t.nodes.iter().filter(|(_, n)| n.role() == egui::accesskit::Role::RadioButton).filter_map(|(_, n)| n.bounds()).map(|b| (b.y0, b.y1)).collect();
        assert!(ways.len() == 3 && ways.iter().all(|w| (w.0 - ways[0].0).abs() < 1.0 && (w.1 - ways[0].1).abs() < 1.0), "{ways:?}");
        app.sharing.pick_for = PickFor::Wifi;
        let mut w = Window::new(&ctx, 813.0, 418.0);
        w.until(&mut app, 20.0, |_| false);
        app.sharing.export_pick = Some(Default::default());
        testkit::on_screen(&w.settle(&mut app), 418.0, &[t!("sharing-pick-title"), t!("common-cancel"), packflow::apply_label()]);
        app.sharing.export_pick = None;
        app.sharing.review_wifi = true;
        let t = w.settle(&mut app);
        testkit::on_screen(&t, 418.0, &[packflow::confirm_title(), t!("common-cancel")]);
        // The page behind has a button with the same words: the question's is the one in the row of «Отмена», before it.
        let cancel = testkit::place(&t, &t!("common-cancel")).unwrap();
        let go = t!("sharing-wifi-start");
        assert!(t.nodes.iter().filter(|(_, n)| n.label() == Some(&go)).filter_map(|(_, n)| n.bounds()).any(|b| (b.y0 - cancel.y0).abs() < 1.5 && b.x1 <= cancel.x0), "«{go}» before «Отмена»");
        let edge = testkit::place(&t, &t!("common-close")).unwrap().x1 as f32;
        let bar = |s: &egui::Shape| matches!(s, egui::Shape::Rect(r) if r.rect.width() < 10.0 && r.rect.height() > 40.0 && (r.rect.right() - edge).abs() < 4.0);
        assert!(w.shapes.iter().any(|s| bar(&s.shape)), "the list's bar is not at {edge}");
        let _ = std::fs::remove_dir_all(root);
    }

    /// A game with fifteen mods that Modrinth knows.
    fn packed(name: &str) -> (PathBuf, egui::Context, App) {
        use crate::testkit;
        crate::i18n::set("ru");
        let root = testkit::game_folder(name);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let items: Vec<_> = (0..15)
            .map(|k| {
                let mut it = testkit::item(&format!("mods/m{k}.jar"), testkit::fabric(&format!("m{k}"), "1"));
                it.current = Some(model::Remote { version_id: format!("abcd12{k:02}"), ..Default::default() });
                it.local.sha1 = format!("{k:040x}");
                it.path = root.join("mods").join(&it.file);
                testkit::zip(&it.path, &[("fabric.mod.json", "{}")]);
                it
            })
            .collect();
        app.report = Some(model::Report { profile: testkit::fabric_game(), copy_of: vec![None; 15], items, online: Some(String::new()), ..Default::default() });
        (root, ctx, app)
    }

    /// A world alone (a map from a site) is asked about without "with its mods"; a world with mods, with them.
    #[test]
    fn a_world_alone_is_asked_as_such() {
        crate::i18n::set("ru");
        let mut app = App::before_check(&egui::Context::default(), crate::testkit::game_folder("sharing-world-title"));
        let world = model::Choice { look: None, group: "w", text: String::new(), more: String::new(), fix: Fix::World { pack: "m.zip".into(), folder: "Остров".into() }, on: true };
        let plan = |choices: Vec<model::Choice>| pack::Plan { name: "Остров".into(), choices, strange: None, antivirus: None, kept: Vec::new(), warn: Vec::new(), notes: Vec::new(), world: Some("Остров".into()), game: Default::default(), alone: None, places: Default::default() };
        app.import_question(plan(vec![world.clone()]));
        assert_eq!(app.ask.open.as_ref().unwrap().title, "Поставить мир «Остров»?");
        assert!(!app.ask.open.as_ref().unwrap().notes.contains(&t!("sharing-import.pick")), "nothing of mods");
        let a_mod = model::Choice { look: None, fix: Fix::Toggle { kind: Kind::Mod, path: "mods/a.jar".into(), on: true }, ..world.clone() };
        app.import_question(plan(vec![world, a_mod]));
        assert_eq!(app.ask.open.as_ref().unwrap().title, t!("sharing-world-import", world = "Остров"));
    }

    /// A picture is told by what is in it: a PNG saved as ".jpg" reads as well as one named right; a file that is no
    /// picture says so in the window's words, not in the image library's.
    #[test]
    fn a_picture_by_what_it_holds() {
        let dir = crate::testkit::temp("picture-file");
        let img = image::RgbaImage::from_fn(40, 30, |x, _| image::Rgba([if x < 20 { 0 } else { 255 }, 0, 0, 255]));
        img.save_with_format(dir.join("right.png"), image::ImageFormat::Png).unwrap();
        img.save_with_format(dir.join("chat.jpg"), image::ImageFormat::Png).unwrap();
        std::fs::write(dir.join("notes.png"), "not a picture").unwrap();
        let right = picture_file(&dir.join("right.png")).unwrap();
        assert_eq!((right.0, right.1, right.2.len()), (40, 30, 1200));
        assert_eq!(picture_file(&dir.join("chat.jpg")), Ok(right));
        assert_eq!(picture_file(&dir.join("notes.png")), Err(t!("sharing-picture-unreadable")));
        assert_eq!(picture_file(&dir.join("gone.png")), Err(t!("sharing-picture-unreadable")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn selected_resource_packs_turn_on_together_and_undo_once() {
        let root = crate::testkit::game_folder("pack-enable");
        let dir = root.join("source");
        std::fs::create_dir_all(&dir).unwrap();
        let before = "resourcePacks:[\"vanilla\"]\n";
        std::fs::write(root.join("options.txt"), before).unwrap();
        let mut fixes = Vec::new();
        for file in ["blue.zip", "green.zip"] {
            std::fs::write(dir.join(file), "pack").unwrap();
            fixes.push(Fix::Extract { pack: dir.clone(), entry: file.into(), kind: Kind::Pack, old: None });
        }
        enable_packs(&mut fixes);
        let mut steps = Vec::new();
        for fix in fixes {
            steps.extend(crate::apply::apply(&fix, &root, &Default::default(), "test", &Default::default()).unwrap().steps);
        }
        let text = std::fs::read_to_string(root.join("options.txt")).unwrap();
        assert!(text.contains("blue.zip") && text.contains("green.zip"));
        changes::write_journal(&root, "test", &steps);
        changes::restore(&root, &changes::backup_dir(&root).join("test"), "back").unwrap();
        assert_eq!(std::fs::read_to_string(root.join("options.txt")).unwrap(), before);
    }

    #[test]
    fn early_and_stale_imports_stay_separate() {
        let root = crate::testkit::game_folder("early-import");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        app.import(&root.join("first.mrpack"));
        app.import(&root.join("second.mrpack"));
        assert!(matches!(app.sharing.pending.front(), Some(Source::File(p)) if p.ends_with("first.mrpack")));
        app.sharing.reading = true;
        app.sharing.request = 3;
        app.sharing_msg(Msg::Plan(2, Err("old".into())));
        assert!(app.sharing.reading);
        app.lan_plan(Err("cancelled".into()));
        assert!(app.log.is_empty() && app.ask.open.is_none());
        app.sharing.exporting = true;
        app.sharing_msg(Msg::Exported(Ok("done".into())));
        assert!(!app.sharing.exporting);
    }

    /// A pack being taken over Wi-Fi goes into its own game only: another game shown stops it (it went into whatever
    /// game was shown when its last file came). It waits in its game's folder, and that game shown again offers it.
    #[test]
    fn a_pack_taken_stays_with_its_game() {
        let (a, b) = (crate::testkit::game_folder("sharing-game-a"), crate::testkit::game_folder("sharing-game-b"));
        let mut app = App::before_check(&egui::Context::default(), a.clone());
        let need = lan::Need { sha1: "a".repeat(40), file: "a.jar".into(), size: 10 };
        let session = Session { blocked: 0, id: "1".into(), name: "Миша".into(), needs: vec![need], steps: Vec::new() };
        let dir = prefs::home(&a).join("received").join("1");
        session.save(&dir);
        app.lan_scanned();
        assert!(app.sharing.getting.is_some(), "found in its game");
        let g = app.sharing.getting.as_mut().unwrap();
        g.task = Some(7);
        g.session.steps.push(Step::Take { kind: "mods".into(), sha1: "a".repeat(40), file: "a.jar".into(), old: None, scan: true });
        app.lan_blocked(7, &["a.jar".into()]);
        let saved: Session = scan::read_json(&dir.join("session.json")).unwrap();
        assert_eq!((saved.blocked, saved.needs.len(), saved.taken().count()), (1, 0, 0));
        app.root = b.clone(); // another game shown (`switch_game`)
        app.lan_game_shown();
        assert!(app.sharing.getting.is_none(), "not put into the other game");
        app.lan_scanned();
        assert!(app.sharing.getting.is_none(), "that game has none of its own");
        app.root = a.clone();
        app.lan_game_shown();
        app.lan_scanned();
        assert!(app.sharing.getting.as_ref().is_some_and(|g| g.dir == dir && g.stage == Stage::Paused), "its game again: offered to go on");
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    /// A pack half taken last time is found again with how far it got; a list changed by hand so that it names
    /// a file outside its folder is not taken up.
    #[test]
    fn half_taken_packs_go_on() {
        let root = crate::testkit::temp("sharing-sessions");
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let need = |sha1: &str, file: &str, size| lan::Need { sha1: sha1.into(), file: file.into(), size };
        let taken = Step::Take { kind: "mod".into(), sha1: a.clone(), file: "a.jar".into(), old: None, scan: true };
        let session = Session { blocked: 0, id: "1".into(), name: "Миша".into(), needs: vec![need(&a, "a.jar", 10), need(&b, "b.jar", 20)], steps: vec![taken] };
        let dir = prefs::home(&root).join("received").join("1");
        session.save(&dir);
        std::fs::create_dir_all(dir.join(&a)).unwrap();
        std::fs::write(dir.join(&a).join("a.jar"), [0u8; 10]).unwrap();
        std::fs::create_dir_all(dir.join(&b)).unwrap();
        std::fs::write(dir.join(&b).join("b.jar.part"), [0u8; 5]).unwrap(); // half of it came
        let odd = Session { needs: vec![need(&"c".repeat(40), "../c.jar", 1)], ..session.clone() };
        odd.save(&prefs::home(&root).join("received").join("2"));
        let found = sessions(&root);
        assert_eq!(found.len(), 1, "the list naming a file outside is left alone");
        let (at, s) = &found[0];
        assert_eq!(at, &dir);
        let p = s.progress(at);
        assert_eq!((p.files, p.bytes), ((1, 2), (15, 30)));
        assert_eq!(s.taken().collect::<Vec<_>>(), vec![(a.as_str(), "a.jar")]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
