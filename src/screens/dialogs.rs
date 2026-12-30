//! Windows that open over the page: questions before changes, the note after them, and screenshots at full size.

use crate::apply::Fix;
use crate::game::install::Order;
use crate::game::model::{Choice, Item, Kind};
use crate::ui::*;
use crate::{App, game::changes};
use crate::game::{model, prefs};
use eframe::egui::{self, Button, RichText, vec2};
use std::path::PathBuf;

/// A question asked before doing something that matters. `fixes` always run; `choices` only when ticked.
#[derive(Default)]
pub(crate) struct Confirm {
    pub(crate) title: String,
    pub(crate) counted: Option<fn(usize) -> String>, // the question follows the ticks
    pub(crate) ok: String,
    pub(crate) danger: bool,
    pub(crate) warn: Vec<String>,
    pub(crate) notes: Vec<String>,
    pub(crate) lines: Vec<(String, String)>, // (what happens, more text such as a changelog)
    pub(crate) faces: Vec<(String, Face)>,   // mods that go in, with their pictures and what they do, under a heading each
    pub(crate) choices: Vec<Choice>,
    pub(crate) updates: Option<super::updating::Updates>, // updates among them: a window of its own (`updates_window`)
    pub(crate) kept: Vec<String>, // what stays as it is, and why
    pub(crate) files: Vec<String>, // the files it touches, a line each, under a fold («Что именно»)
    pub(crate) fixes: Vec<Fix>,
    pub(crate) agreed: Vec<String>, // the problems it tells of (`checks::key`): a yes takes them
    pub(crate) switch: Option<crate::screens::upgrade::Switch>, // a move to another game version: its own middle, no count on the button
    pub(crate) worlds: Option<crate::world::copies_move::Worlds>, // worlds to copy or put back on undo
    pub(crate) played: Option<(String, Vec<crate::world::mods::World>)>, // a game taken away: the worlds played there since it was put beside the one of this version
    pub(crate) lan: Option<crate::share::view::LanCtx>, // a pack from a friend over Wi-Fi: its files come first, then the fixes run
    pub(crate) at: Option<crate::own_server::Server>, // the fixes are for this server's folder («Свой сервер»), not the game
    pub(crate) game: Option<crate::queue::Game>, // the fixes are for this game, which may not be the one shown (an undo)
    pub(crate) strange: Option<Strange>, // mods Modrinth does not know among the choices: asked about once, if ticked
    #[allow(clippy::type_complexity)] // spelled out, with what each part is beside it: an alias would only hide them
    pub(crate) check: Option<(Vec<String>, Vec<String>)>, // after «yes», checked as from the catalog (the mods, what is here): asked again only if it finds something
    pub(crate) way: Option<Way>, // a pack that can also go in as an installation of its own: the two ways to pick from
    /// Several undos at once: the fixes go a task each, in their order, with these titles, each after the one before
    /// went whole (`App::run_each`). Empty: one task.
    pub(crate) each: Vec<String>,
    pub(crate) from: Asker, // where it was asked from: «Отмена» leaves all there as it was
}

impl Confirm {
    // An external launcher gets the original file, not the selection hidden by the handoff.
    fn whole_archive(&self) -> bool {
        self.way.as_ref().is_some_and(|w| w.own && w.handed().is_some() && w.pack.is_some())
    }

    fn unknown_files(&self) -> Vec<&str> {
        let Some(s) = &self.strange else { return Vec::new() };
        let whole = self.whole_archive();
        self.choices.iter().filter(|ch| (whole || ch.on) && ch.group == s.group).map(|ch| ch.text.as_str()).collect()
    }
}

/// Where a question was asked from, when asking changes it: «Отмена» puts that back (`App::asked_back`), so ticks
/// and windows are not lost to a question one said no to.
#[derive(Default)]
pub(crate) enum Asker {
    #[default]
    Other,
    Quiz,
    Pack,
    History,           // «Что менял Modivi», open under the question: on «yes» it closes, and its ticks go
    Games,             // «Какую игру показать», drawn over questions, so closed while asking: it opens again
    Toast(Box<Toast>), // a message's «Вернуть»: the message comes back
    /// «Доставить остальные» on the first page: the work left from last time, and the version of the game it is
    /// for. «Отмена» brings the card back; only «yes» forgets it on the disk.
    Left(Box<crate::queue::Left>, String),
    Updates(Box<Confirm>), // «Обновить N файлов?»: a button in it for what the updates lack; it is back after either answer
}

/// A pack that can go in two ways: into the game shown, or as a new installation of the official launcher with a game
/// folder of its own (`share::pack::Plan::alone`). The way not shown keeps its own list (`other`): picking swaps them.
pub(crate) struct Way {
    pub(crate) own: bool,     // «Отдельной установкой» is picked
    pub(crate) why: String,   // why the window picked it itself; empty: it did not
    pub(crate) other: Side,   // the choices, notes and warnings of the way not picked
    pub(crate) name: String,  // the new installation's name, as typed
    pub(crate) place: PathBuf, // the folder its game folder goes into (`.minecraft/games` unless another is picked)
    pub(crate) mine: bool,    // «Взять мои настройки игры»: the shown game's options and servers' list are copied in
    pub(crate) game: model::Profile, // the pack's game
    pub(crate) home: PathBuf, // the official launcher's folder
    pub(crate) into: String,  // the game shown, by its name: where «Добавить к моим модам» puts it
    pub(crate) pick: bool,    // «Другая папка…» asked for the system's window (opened at the end of the frame)
    /// «Где играть»: the official launcher (None) or another one (`others::PRISM`, `MODRINTH`).
    pub(crate) at: Option<&'static str>,
    pub(crate) official: bool, // the official launcher can have it (`share::pack::official_can`)
    /// The other launchers on this computer: where Modivi makes a new instance in each (`others::new_places`), or
    /// None for Modrinth App with a database Modivi does not know, which is handed the pack to make it itself.
    pub(crate) launchers: Vec<(&'static str, Option<PathBuf>)>,
    pub(crate) pack: Option<PathBuf>, // the pack's own .mrpack, when it came as a file (a picture's is written first)
    /// The new installation's folder, and what it was found for (name, launcher, place): worked out again only when
    /// one of them changes, not every frame (it looks at the disk).
    pub(crate) dir: (PathBuf, (String, Option<&'static str>, PathBuf)),
}

/// What a way of a pack brings along, kept while the other way is shown.
#[derive(Default)]
pub(crate) struct Side {
    pub(crate) choices: Vec<Choice>,
    pub(crate) notes: Vec<String>,
    pub(crate) kept: Vec<String>,
    pub(crate) warn: Vec<String>,
    pub(crate) danger: bool,
    pub(crate) strange: Option<Strange>,
}

impl Way {
    /// Where the new installation's folder goes: the official launcher's place (another can be picked), or the other
    /// launcher's own. None: that launcher is handed the pack and makes it itself.
    fn place_of(&self) -> Option<&PathBuf> {
        match self.at {
            None => Some(&self.place),
            Some(l) => self.launchers.iter().find(|(x, _)| *x == l).and_then(|(_, p)| p.as_ref()),
        }
    }

    /// The other launcher the pack is handed to, if it is.
    pub(crate) fn handed(&self) -> Option<&'static str> {
        self.at.filter(|_| self.place_of().is_none())
    }

    /// The new installation's folder (`dir`), worked out again when its name, launcher or place changed.
    pub(crate) fn refresh(&mut self) {
        let key = (self.name.clone(), self.at, self.place_of().cloned().unwrap_or_default());
        if self.dir.1 != key {
            self.dir = (self.find_folder(), key);
        }
    }

    /// The new installation's folder as last worked out (`refresh`).
    pub(crate) fn folder(&self) -> PathBuf {
        self.dir.0.clone()
    }

    /// The name made a folder name, not one there already.
    fn find_folder(&self) -> PathBuf {
        let place = self.place_of().cloned().unwrap_or_default();
        let clean: String = self.name.trim().chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '-' } else { c }).collect();
        let clean = clean.trim_matches(|c: char| c == '.' || c == ' ').to_string();
        let clean = if crate::game::scan::plain_name(&clean) { clean } else { "Minecraft".into() };
        place.join(crate::share::pack::free_name(&clean, |n| place.join(n).exists()))
    }

    /// The new installation: its game folder, its key in the launcher's list, and its game.
    pub(crate) fn target(&self) -> (PathBuf, String, model::Profile) {
        use crate::launcher::others::{MODRINTH, PRISM};
        let folder = self.folder();
        match self.at {
            // Prism plays in "minecraft" inside its instance's folder; the folder's name is the instance's id.
            Some(PRISM) => {
                let id = folder.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
                (folder.join("minecraft"), id.clone(), model::Profile { id, launcher: PRISM.into(), ..self.game.clone() })
            }
            Some(MODRINTH) => {
                let id = format!("local:{}", crate::launcher::starter::new_uuid(self.name.trim()));
                (folder, id.clone(), model::Profile { id, launcher: MODRINTH.into(), ..self.game.clone() })
            }
            _ => {
                let key = crate::launcher::starter::new_key(self.name.trim());
                let jar = self.home.join("versions").join(&self.game.mc).join(format!("{}.jar", self.game.mc));
                (folder, key.clone(), model::Profile { install: key, launcher_dir: Some(self.home.clone()), jar: Some(jar), ..self.game.clone() })
            }
        }
    }

    /// Where it goes, as the window shows it: from the launcher's own folder (`.minecraft`, `ModrinthApp`,
    /// `PrismLauncher`) when inside it, without the user's folders above.
    fn shown_folder(&self) -> String {
        let f = self.folder();
        let top = match self.at {
            None => Some(self.home.clone()),
            Some(_) => self.place_of().and_then(|p| p.parent()).map(PathBuf::from),
        };
        let shown = match top.as_ref().and_then(|t| Some((f.strip_prefix(t).ok()?, t.file_name()?))) {
            Some((rest, name)) => std::path::Path::new(name).join(rest),
            None => f,
        };
        shown.to_string_lossy().into_owned()
    }
}

/// Swaps the way shown: its choices, notes and warnings trade places with the other way's.
pub(crate) fn swap_way(c: &mut Confirm) {
    let Some(w) = c.way.as_mut() else { return };
    w.own = !w.own;
    let o = &mut w.other;
    std::mem::swap(&mut c.choices, &mut o.choices);
    std::mem::swap(&mut c.notes, &mut o.notes);
    std::mem::swap(&mut c.kept, &mut o.kept);
    std::mem::swap(&mut c.warn, &mut o.warn);
    std::mem::swap(&mut c.danger, &mut o.danger);
    std::mem::swap(&mut c.strange, &mut o.strange);
}

/// A way to go in `way_cards`: picked or not, its name, a line about it, and whether Modivi advises it.
pub(crate) type WayCard = (bool, String, String, bool);

/// Two ways as two cards side by side, the picked one framed; true when the other one was clicked. For a screen
/// reader, two buttons of one choice, the picked one said so.
pub(crate) fn way_cards(ui: &mut egui::Ui, ways: [WayCard; 2]) -> bool {
    let mut flip = false;
    ui.columns(2, |c| {
        for (ui, (picked, title, sub, advised)) in c.iter_mut().zip(ways) {
            let fill = if picked { ACCENT.gamma_multiply(0.16) } else { ui.visuals().faint_bg_color };
            let stroke = egui::Stroke::new(1.5, if picked { ACCENT } else { ui.visuals().widgets.inactive.bg_stroke.color });
            let card = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()).layout(egui::Layout::top_down(egui::Align::Min)), |ui| {
                egui::Frame::new().fill(fill).stroke(stroke).corner_radius(12.0).inner_margin(egui::Margin::symmetric(12, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                        let ink = ui.visuals().text_color();
                        ui.painter().circle_stroke(r.center(), 8.0, egui::Stroke::new(1.5, if picked { ACCENT } else { ink }));
                        if picked {
                            ui.painter().circle_filled(r.center(), 4.5, ACCENT);
                        }
                        ui.add(egui::Label::new(RichText::new(&title).strong()).selectable(false));
                        if advised {
                            pill(ui, &t!("windows-way-advice"), ACCENT.gamma_multiply(0.25), ui.visuals().text_color());
                        }
                    });
                    ui.add(egui::Label::new(RichText::new(&sub).small().weak()).wrap().selectable(false));
                });
            });
            let r = card.response.on_hover_cursor(egui::CursorIcon::PointingHand);
            r.widget_info(|| egui::WidgetInfo::selected(egui::accesskit::Role::RadioButton, true, picked, &title));
            if keyboard_focus(&r) {
                ui.painter().rect_stroke(r.rect, 12.0, ui.visuals().selection.stroke, egui::StrokeKind::Outside);
            }
            flip |= r.clicked() && !picked;
        }
    });
    flip
}

/// The ways of a pack: an installation of its own, or into the mods there are.
fn pack_ways(w: &Way) -> [WayCard; 2] {
    let add = t!("windows-way-add.tip", game = &w.into);
    [(w.own, t!("windows-way-own"), t!("windows-way-own.tip"), !w.why.is_empty()), (!w.own, t!("windows-way-add"), add, false)]
}

/// A new installation's name and folder, as two rows of a grid.
pub(crate) fn name_rows(ui: &mut egui::Ui, w: &mut Way) {
    let label = ui.label(t!("windows-way-name"));
    ui.add(egui::TextEdit::singleline(&mut w.name).desired_width(320.0)).labelled_by(label.id);
    ui.end_row();
    ui.label(t!("windows-way-folder"));
    ui.horizontal(|ui| {
        icons::show(ui, Icon::Folder, 14.0, ui.visuals().weak_text_color());
        ui.add(egui::Label::new(RichText::new(w.shown_folder()).weak()).truncate());
        if w.at.is_none() {
            w.pick |= crate::ui::small_button(ui, t!("windows-way-other-folder")).clicked();
        }
    });
    ui.end_row();
}

/// «Отдельной установкой»: why it was picked, the new installation's name and folder, whether to take one's own
/// settings, and what will happen. True: the list of what to take is unfolded.
/// How many of the mods a folded list shows by their pictures.
const ICONS_SHOWN: usize = 10;

fn way_own(ui: &mut egui::Ui, w: &mut Way, picked: usize, total: usize, icons: &[(String, String)]) -> bool {
    w.refresh();
    if !w.why.is_empty() {
        ui.add(egui::Label::new(RichText::new(&w.why).weak()).wrap());
        ui.add_space(6.0);
    }
    egui::Grid::new("way-own").num_columns(2).spacing(vec2(12.0, 8.0)).show(ui, |ui| {
        if !w.launchers.is_empty() {
            ui.label(t!("windows-way-where"));
            ui.horizontal_wrapped(|ui| {
                if w.official && chip_icon(ui, w.at.is_none(), Some(Icon::Cube), t!("windows-way-official")).clicked() {
                    w.at = None;
                }
                for l in w.launchers.iter().map(|(l, _)| *l).collect::<Vec<_>>() {
                    if chip_icon(ui, w.at == Some(l), None, crate::launcher::others::title(l)).clicked() {
                        w.at = Some(l);
                    }
                }
            });
            ui.end_row();
        }
        // Handed to the other launcher: its name and folder are its own business.
        if w.handed().is_some() {
            return;
        }
        name_rows(ui, w);
    });
    if let Some(l) = w.handed() {
        let name = crate::launcher::others::title(l);
        ui.add_space(6.0);
        ui.label(RichText::new(t!("windows-way-will")).strong());
        for line in [t!("windows-way-will-modrinth"), t!("windows-way-will-theirs", launcher = name)] {
            ui.add(egui::Label::new(t!("windows-way-line", line = line)).wrap());
        }
        return false;
    }
    ui.add_space(4.0);
    crate::ui::tick(ui, &mut w.mine, t!("windows-way-mine").as_str());
    ui.add_space(6.0);
    ui.label(RichText::new(t!("windows-way-will")).strong());
    let name = w.name.trim();
    let theirs = w.at.map(crate::launcher::others::title);
    let loader = model::loader_name(&w.game.loader);
    let mut lines = vec![match theirs {
        Some(l) => t!("windows-way-will-install-in", name = name, launcher = l),
        None => t!("windows-way-will-install", name = name),
    }];
    lines.push(match (theirs, w.game.loader.is_empty()) {
        (None, true) => t!("windows-way-will-plain"),
        (None, false) => t!("windows-way-will-loader", loader = loader, version = &w.game.loader_ver, mc = &w.game.mc),
        (Some(l), true) => t!("windows-way-will-their-plain", launcher = l),
        // Modrinth App is offered only for a game it has already (`others::modrinth_ready`): nothing left to install.
        (Some(l), false) if w.at == Some(crate::launcher::others::MODRINTH) => t!("windows-way-will-their-ready", loader = loader, version = &w.game.loader_ver, mc = &w.game.mc, launcher = l),
        (Some(l), false) => t!("windows-way-will-their-loader", loader = loader, version = &w.game.loader_ver, mc = &w.game.mc, launcher = l),
    });
    lines.push(t!("windows-way-will-files", n = picked));
    lines.push(match theirs {
        Some(l) => t!("windows-way-will-remove-in", launcher = l),
        None => t!("windows-way-will-remove"),
    });
    for l in lines {
        ui.add(egui::Label::new(t!("windows-way-line", line = l)).wrap());
    }
    ui.add_space(4.0);
    let id = ui.make_persistent_id("way-what");
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
    ui.horizontal(|ui| {
        let b = state.show_toggle_button(ui, egui::collapsing_header::paint_default_icon);
        let l = ui.add(egui::Label::new(t!("windows-way-what", n = picked, total = total)).sense(egui::Sense::CLICK));
        if l.clicked() {
            state.toggle(ui);
        }
        b.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("windows-way-what", n = picked, total = total)));
        // Folded, it still shows what it takes: the first mods by their pictures, as a pack's picture does.
        if !state.is_open() {
            for (icon, name) in icons {
                crate::ui::icon(ui, icon, name, 20.0);
            }
        }
    });
    let open = state.is_open();
    state.store(ui.ctx());
    open
}

/// Mods Modrinth does not know, in a pack's choices (`pack::Plan::strange`): a program nobody can vouch for. Ticking
/// any of them is fine, but before they go in one question for them all says so (`App::strange_question`).
pub(crate) struct Strange {
    pub(crate) group: &'static str,
    pub(crate) antivirus: Option<bool>, // as `os::antivirus` said when the pack was read
    pub(crate) asked: Option<f64>,      // when the question opened; None: not open
}

/// How long the question about mods Modrinth does not know keeps its main button off: its words are read first.
const STRANGE_WAIT: f64 = 3.0;

/// The question open, if any; the setting for looking into the updates (`updating::Check`), and the newest look asked for.
#[derive(Default)]
pub(crate) struct Ask {
    pub(crate) open: Option<Confirm>,
    pub(crate) danger: Vec<String>, // mods the antivirus kept out of the last batch: their window, until it is closed
    pub(crate) not_moved: Option<crate::world::copies_move::NotMoved>, // a move that did not start: its window, until it is answered
    pub(crate) precheck: bool,
    pub(crate) agreed: Vec<String>, // what the question being answered told of, for the task it makes (`App::agreeing`)
    pub(crate) ai: Option<crate::mcp::plan_view::Going>, // the task being made is an AI app's
    pub(crate) seq: u64,
}

/// The toast shown, and how many log lines were shown in one already.
#[derive(Default)]
pub(crate) struct Toasts {
    pub(crate) now: Option<Toast>,
    pending: std::collections::VecDeque<Toast>,
    number: u64,
    held: bool,
    pub(crate) seen: usize,
    failures: std::collections::HashSet<String>, // the log's lines about failures (`App::failed`)
    pub(crate) raw: Option<(String, String)>, // a failure's log line and the error as it came, for its «Подробности»
    after: Option<(u64, Toast)>, // of a task whose game is being read again: said once it is known what came of it
}

impl Toasts {
    pub(crate) fn push(&mut self, t: Toast) {
        if self.now.is_none() && self.pending.is_empty() {
            self.now = Some(t);
        } else {
            self.pending.push_back(t);
        }
    }
}

fn changelog(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(t!("windows-news")).weak());
    ui.add(egui::Label::new(text.chars().take(3000).collect::<String>().trim()).wrap());
}

/// "Done, undo" at the bottom of the window for a few seconds after a change, so there is no need to look
/// for it in the history. Also tells other news (the launcher opened, a pack saved, something failed).
pub(crate) struct Toast {
    warn: bool,
    lines: Vec<String>,  // what was done, a line each
    undo: Vec<Fix>,      // what the button does; empty: no button
    label: &'static str, // the button's word
    back: bool,          // «Вернуть», with its arrow; not «Отменить» after a way back: some languages have one word for both
    since: f64,          // when it appeared; negative: not drawn yet
    failure: Option<String>, // the first of `lines` about a failure
    raw: String,         // a failure's error as it came, under «Подробности»; empty: none
    game: Option<crate::queue::Game>, // the game (or server's folder) the undo is for: the task's, maybe not the one shown
    freed: u64,          // what a cleaning freed, in bytes: then it says the sum, counting up to it
    first: String,       // the line to say of them; empty: the failure, or the only one
    fix: Option<(String, Fix)>, // what sets right the problem it tells of
}

impl Toast {
    pub(crate) fn new(warn: bool, lines: Vec<String>, undo: Vec<Fix>, label: &'static str) -> Self {
        Toast { warn, lines, undo, label, back: true, since: -1.0, failure: None, raw: String::new(), game: None, freed: 0, first: String::new(), fix: None }
    }

    fn say(&self) -> String {
        match (self.lines.len(), &self.failure) {
            _ if self.freed > 0 => crate::game::space::freed(self.freed),
            _ if !self.first.is_empty() => self.first.clone(),
            (0, _) => t!("windows-toast-done"),
            (1, _) => self.lines[0].clone(),
            (n, Some(f)) => t!("windows-toast-failed", line = f, n = n),
            (n, None) => t!("windows-toast-done-n", n = n),
        }
    }
}

/// Switching on or off is undone by switching back (it is not in the journal). A mod's file gets ".disabled"
/// added or taken off, so the way back starts from its new name. A shader that replaced another (in `items`,
/// as things were before) gives the old one back.
pub(crate) fn switch_back(f: &Fix, items: &[Item]) -> Option<Fix> {
    let Fix::Toggle { kind, path, on } = f else { return None };
    let (kind, on) = (*kind, *on);
    Some(match kind {
        Kind::Mod | Kind::Plugin => {
            let file = changes::name(path);
            let base = file.strip_suffix(".disabled").unwrap_or(&file);
            let now = if on { base.to_string() } else { format!("{base}.disabled") };
            Fix::Toggle { kind, path: path.with_file_name(now), on: !on }
        }
        Kind::Shader if on => match items.iter().find(|it| it.kind == Kind::Shader && it.enabled && &it.path != path) {
            Some(before) => Fix::Toggle { kind, path: before.path.clone(), on: true },
            None => Fix::Toggle { kind, path: path.clone(), on: false },
        },
        _ => Fix::Toggle { kind, path: path.clone(), on: !on },
    })
}

impl App {
    /// Saves the chosen language (None: as the game and the system say) and says everything again in it.
    pub(crate) fn set_language(&mut self, ctx: &egui::Context, code: Option<&'static str>) {
        prefs::save_setting(&self.root, prefs::LANG, code.map_or(serde_json::Value::Null, |c| c.into()));
        self.setup.chosen = None;
        let now = code.unwrap_or_else(|| crate::i18n::auto(&self.root).0);
        crate::i18n::set(now);
        crate::i18n::fonts(ctx, now);
        // Keep the in-progress memory draft. The tour must not trigger a new game scan.
        if self.tour.is_none() {
            self.setup.memory.forget();
            self.run(Vec::new());
        }
    }

    /// A task is done: say what it did and offer to undo it, in the game (or server's folder) it ran in. `total`: its
    /// fixes; `undo`: what switches back what it switched, and whether it was itself an undo; `freed`: the bytes a
    /// cleaning freed.
    #[allow(clippy::too_many_arguments)] // each a fact of the task that ended, said where it is passed
    pub(crate) fn done_toast(&mut self, id: u64, batch: Option<PathBuf>, failed: usize, total: usize, undo: (Vec<Fix>, bool), game: crate::queue::Game, freed: u64) {
        let lines = self.log[self.toast.seen.min(self.log.len())..].to_vec();
        self.toast.seen = self.log.len();
        let (mut undo, undoing) = undo;
        if failed >= total {
            undo.clear(); // nothing changed
        }
        undo.extend(batch.map(Fix::Restore));
        // What stayed as it was says why; a failure alone does not.
        let (first, kept) = self.queue.get(id).map(|t| (t.kept.first().map(|k| k.text()).unwrap_or_default(), t.kept.len())).unwrap_or_default();
        let label = if undoing { ts!("windows-toast-cancel") } else { ts!("windows-undo") };
        let freed = if failed > 0 { 0 } else { freed };
        // «Подробности» of the failure the toast names: its first.
        let failure = lines.iter().find(|l| self.toast.failures.contains(*l)).cloned();
        let raw = self.toast.raw.take().filter(|(l, _)| Some(l) == failure.as_ref()).map(|(_, r)| r).unwrap_or_default();
        let toast = Toast { game: Some(game), freed, failure, raw, first, back: !undoing, ..Toast::new(failed > 0 || kept > 0, lines, undo, label) };
        // Whether the game has a problem now that it had not is known in a moment: not "done" till then.
        match self.queue.get(id).is_some_and(|t| t.before.is_some() && t.done.iter().any(|(_, ok)| *ok)) {
            true => self.toast.after = Some((id, toast)),
            false => self.toast.push(toast),
        }
    }

    /// The game a task changed was read again (`r`): what it brought that nobody was asked about is told, with what sets
    /// it right and the way back.
    pub(crate) fn told_after(&mut self, root: &std::path::Path, r: &crate::Report) {
        let Some(t) = self.queue.tasks.iter_mut().find(|t| t.state == crate::queue::State::Checking && t.game.root == root) else { return };
        if t.holds() {
            return; // paused half-way: it is not over
        }
        let news = t.brought(r);
        let (id, game) = (t.id, t.game.clone());
        let undo: Vec<Fix> = t.undo.0.iter().cloned().chain(t.batches().into_iter().map(Fix::Restore)).collect();
        let kept = self.toast.after.take_if(|(task, _)| *task == id).map(|(_, toast)| toast);
        let cards = crate::game::causes::cards(r, &news);
        let Some(one) = cards.first() else {
            if let Some(toast) = kept { self.toast.push(toast); }
            return;
        };
        let words = |c: &crate::game::causes::Card| format!("{}\n{}", c.title(r), c.line(r, false)).trim_end().to_string();
        let problem = crate::ui::term::plain(&words(one));
        let mut toast = kept.unwrap_or_else(|| Toast { game: Some(game), ..Toast::new(true, Vec::new(), undo, ts!("windows-undo")) });
        toast.warn = true;
        toast.first = match (toast.say(), cards.len()) {
            (said, 1) => t!("windows-toast-trouble", what = said, problem = problem),
            (said, n) => t!("windows-toast-troubles", what = said, problem = problem, n = n),
        };
        // Of several files each is asked about on the first page.
        toast.fix = one.of[0].fix.clone().filter(|_| cards.len() == 1 && one.fixes().len() == 1).map(|(_, f)| (one.button(r).unwrap_or_default(), f));
        toast.lines.extend(cards.iter().map(|c| crate::ui::term::plain(&words(c))));
        self.toast.push(toast);
    }

    /// Task `id` is over: what waited to be told of it is told, whatever became of the reading.
    pub(crate) fn told_over(&mut self, id: u64) {
        if let Some((_, toast)) = self.toast.after.take_if(|(task, _)| *task == id) {
            self.toast.push(toast);
        }
    }

    /// A failure for the log and the message at the bottom, with the error as it came under «Подробности». The first
    /// one not shown yet keeps them: a toast for many lines names its first failure.
    pub(crate) fn failed(&mut self, line: String, raw: String) {
        let unseen = &self.log[self.toast.seen.min(self.log.len())..];
        if !self.toast.raw.as_ref().is_some_and(|(l, _)| unseen.contains(l)) {
            self.toast.raw = Some((line.clone(), raw));
        }
        self.toast.failures.insert(line.clone());
        self.log.push(line);
    }

    pub(crate) fn toast_ui(&mut self, ctx: &egui::Context) {
        // A message from outside a batch (the launcher opened, a pack saved): a toast without "undo".
        if !self.busy() && self.log.len() > self.toast.seen {
            for text in self.log[self.toast.seen..].iter().cloned() {
                let raw = self.toast.raw.take_if(|(line, _)| line == &text).map(|(_, raw)| raw).unwrap_or_default();
                self.toast.push(Toast { raw, ..Toast::new(self.toast.failures.contains(&text), vec![text], Vec::new(), "") });
            }
            self.toast.seen = self.log.len();
        }
        if self.toast.now.is_none() && !self.toast.pending.is_empty() && self.ask.open.is_none() {
            self.toast.now = self.toast.pending.pop_front();
        }
        let lives = [self.access.message_life(false), self.access.message_life(true)];
        // A task done in another game than the one shown says which.
        let elsewhere = self.toast.now.as_ref().and_then(|t| t.game.as_ref()).filter(|g| g.at.is_none() && !self.shows(&g.root, &g.p.id)).map(|g| g.name.clone());
        // That game, when it is one of the list: «Показать» takes one there.
        let there = self.toast.now.as_ref().and_then(|t| t.game.as_ref()).filter(|_| elsewhere.is_some()).and_then(|g| self.games.iter().position(|x| x.dir == g.root));
        let Some(t) = &mut self.toast.now else { return };
        let now = ctx.input(|i| i.time);
        if t.since < 0.0 {
            t.since = now;
            self.toast.number += 1;
            self.toast.held = false;
        }
        let area_id = egui::Id::unique(("toast", self.toast.number));
        let layer = egui::LayerId::new(egui::Order::Foreground, area_id);
        let focus_here = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).is_some_and(|r| r.layer_id == layer);
        let hover_here = ctx.pointer_hover_pos().and_then(|p| ctx.layer_id_at(p)) == Some(layer);
        // An idle window may draw no frames for longer than the entire timeout.
        if self.toast.held || focus_here || hover_here {
            t.since = now - 0.2;
        }
        // Until it is closed, with «Сообщения не исчезают сами»; a failure always (it is read, not glanced at).
        let life = if t.warn { f64::INFINITY } else { lives[usize::from(!t.undo.is_empty())].unwrap_or(f64::INFINITY) };
        let age = now - t.since;
        if age > life {
            self.toast.now = None;
            ctx.request_repaint();
            return;
        }
        // It slides in and fades out, or just shows and goes when the system asks for no animations. Playful, it comes
        // a little past its place and settles back (a spring) as its tick draws itself.
        let springy = playful();
        let (come, go) = (anim(if springy { POP } else { 0.18 }) as f64, anim(0.3) as f64);
        let shown = if come == 0.0 { 1.0 } else { ((age / come).min((life - age) / go)).clamp(0.0, 1.0) as f32 };
        let arrived = if come == 0.0 { 1.0 } else { (age / come).clamp(0.0, 1.0) as f32 };
        let place = if springy && age < come { spring(arrived) } else { shown };
        let color = if t.warn { *ORANGE } else { ACCENT };
        let text = t.say();
        let text = match elsewhere {
            Some(game) => t!("windows-toast-in", what = text, game = game),
            None => text,
        };
        // Work going on («Открываю лаунчер…», «Сохраняю сборку…»): a clock, not the tick of something done.
        let going = !t.warn && text.trim_end().ends_with('…');
        // Playful: the room freed counts up to the sum (a reader hears the sum at once: the words it is given are it).
        let cheer = play(CHEER) as f64;
        let counting = (t.freed > 0 && cheer > 0.0 && age < cheer).then(|| crate::game::space::counted((t.freed as f64 * ease((age / cheer) as f32) as f64) as u64, t.freed));
        if counting.is_some() {
            ctx.request_repaint();
        }
        let (mut undo, mut close, mut go, mut fix) = (false, false, false, false);
        let menu = self.menu_width;
        let area = egui::Area::new(area_id)
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_BOTTOM, vec2(menu / 2.0, -22.0 + (1.0 - place) * 12.0)) // the middle of the page, not of the window
            .show(ctx, |ui| {
                ui.set_opacity(shown);
                egui::Frame::new()
                    .fill(ui.visuals().window_fill)
                    .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.6)))
                    .corner_radius(12.0)
                    .shadow(egui::Shadow { offset: [0, 6], blur: 20, spread: 0, color: egui::Color32::from_black_alpha(90) })
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .show(ui, |ui| {
                        // Not wider than the page, and a failure's words leave its buttons their room.
                        let most = (ui.ctx().content_rect().width() - menu - 48.0).clamp(280.0, 840.0);
                        ui.set_max_width(most);
                        let pad = 2.0 * ui.spacing().button_padding.x + ui.spacing().item_spacing.x;
                        let wide = |s: &str, more: f32| egui::WidgetText::from(s).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button).size().x + pad + more;
                        let buttons = t.fix.as_ref().map_or(0.0, |(label, _)| wide(label, 8.0))
                            + if t.undo.is_empty() { 0.0 } else { wide(t.label, 24.0) }
                            + if there.is_some() { wide(&t!("windows-toast-show"), 0.0) } else { 0.0 }
                            + wide(&t!("windows-toast-hide"), 0.0);
                        let whole = most - 18.0 - ui.spacing().item_spacing.x;
                        // Beside its buttons a long failure went down in a column of two words: they go under it there.
                        let words = ui.painter().layout_no_wrap(text.clone(), egui::TextStyle::Body.resolve(ui.style()), egui::Color32::WHITE).size().x;
                        let under = t.warn && whole - buttons < words.min(260.0);
                        let words_most = if under { whole } else { (whole - buttons).max(160.0) };
                        let mut answers = |ui: &mut egui::Ui| {
                            if let Some((label, _)) = &t.fix {
                                fix = primary(ui, true, label, ACCENT).clicked();
                            }
                            if !t.undo.is_empty() {
                                let tip = t!("windows-toast-undo-tip");
                                let add = |ui: &mut egui::Ui, k| {
                                    let words = RichText::new(t.label).strong();
                                    ui.add(if t.back { Button::new((undo_icon(15.0, k), words)) } else { Button::new(words) })
                                };
                                let b = turning(ui, add).tip(tip.as_str());
                                undo = b.clicked();
                            }
                            if there.is_some() {
                                go = ui.button(t!("windows-toast-show")).clicked();
                            }
                            close = ui.add(Button::new(RichText::new(t!("windows-toast-hide")).small().weak()).frame(false)).clicked();
                        };
                        ui.horizontal(|ui| {
                            if !t.warn && !going && springy && arrived < 1.0 {
                                let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                                crate::ui::icons::check(ui.painter(), r, ease(arrived), color);
                            } else {
                                let mark = match () {
                                    _ if t.warn => Icon::Alert,
                                    _ if going => Icon::Clock,
                                    _ => Icon::Check,
                                };
                                crate::ui::icons::show(ui, mark, 18.0, color);
                            }
                            // While the number counts up, the words keep the sum's place, drawn over by the count.
                            let words = if counting.is_some() { RichText::new(text).color(egui::Color32::TRANSPARENT) } else { RichText::new(text) };
                            // A failure is read whole: it wraps.
                            let label = ui.scope(|ui| {
                                ui.set_max_width(words_most);
                                ui.add(if t.warn { egui::Label::new(words).wrap() } else { egui::Label::new(words).truncate() })
                            }).inner;
                            if let Some(count) = &counting {
                                let font = egui::TextStyle::Body.resolve(ui.style());
                                ui.painter().with_clip_rect(label.rect).text(label.rect.left_center(), egui::Align2::LEFT_CENTER, count, font, ui.visuals().text_color());
                            }
                            // Said by a screen reader as it comes, wherever the focus is.
                            label.ctx.accesskit_node_builder(label.id, |n| n.set_live(egui::accesskit::Live::Polite));
                            if t.lines.len() > 1 {
                                label.tip(t.lines.join("\n"));
                            }
                            if !under {
                                answers(ui);
                            }
                        });
                        if under {
                            ui.horizontal(|ui| {
                                ui.add_space(18.0 + ui.spacing().item_spacing.x);
                                answers(ui);
                            });
                        }
                        crate::ui::details(ui, &t.lines.join("\n"), &t.raw);
                    });
            });
        // It stays while the pointer is on it, or the keyboard's focus (on «Вернуть»): one may read it at one's pace.
        let focused = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)).is_some_and(|r| r.layer_id == area.response.layer_id);
        self.toast.held = area.response.contains_pointer() || focused;
        if self.toast.held { t.since = now - 0.2; }
        if close || go || undo || fix { ctx.request_repaint(); }
        // Repaint only to move, or to go away on time (never, for one that stays).
        let wait = if shown < 1.0 { 0.016 } else { (life - age - 0.3).max(0.016) };
        if wait.is_finite() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        if close {
            self.toast.now = None;
        }
        if let Some(k) = there.filter(|_| go) {
            self.toast.now = None;
            self.pick_game((Some(k), self.sel));
        }
        if fix && let Some(Toast { fix: Some((_, fix)), game, .. }) = self.toast.now.take() {
            // In the game it is about: another one shown now is changed for it.
            let k = game.as_ref().filter(|g| g.at.is_none()).and_then(|g| self.games.iter().position(|x| x.dir == g.root));
            match game {
                Some(g) if g.at.is_none() && !self.shows(&g.root, &g.p.id) => if let Some(k) = k { self.pick_game((Some(k), self.sel)) },
                g => self.request_at(g.and_then(|g| g.at), vec![fix]),
            }
        }
        if undo {
            let Some(t) = self.toast.now.take() else { return };
            if self.moved_back(t.game.as_ref(), &t.undo) {
                if let Some(c) = &mut self.ask.open {
                    c.from = Asker::Toast(Box::new(t));
                }
            } else if t.lines.len() > 1 {
                // Several files at once: ask, as everywhere. «Отмена» brings the message back, «Вернуть» and all.
                self.ask.open = Some(Confirm {
                    title: t!("windows-undo-title"),
                    ok: t!("windows-undo"),
                    notes: vec![t!("windows-undo-toast-note")],
                    lines: t.lines.iter().map(|l| (l.clone(), String::new())).collect(),
                    fixes: t.undo.clone(),
                    at: t.game.as_ref().and_then(|g| g.at.clone()),
                    game: t.game.clone(),
                    from: Asker::Toast(Box::new(t)),
                    ..Default::default()
                });
            } else {
                self.undo_in(t.game, t.undo);
            }
        }
    }

    pub(crate) fn windows(&mut self, ctx: &egui::Context, fixes: &mut Vec<Fix>) {
        self.friends_windows(ctx); // first: the questions and versions they open come over them
        self.viewer_window(ctx);
        if self.ask.open.is_none() {
            if self.home.replacement.as_ref().is_some_and(|o| o.result.is_err()) {
                self.replacement_failure(ctx, fixes);
            } else {
                self.versions_window(ctx, fixes);
            }
        }
        self.update_window(ctx);
        self.place_window(ctx); // «Добавить Modivi в меню «Пуск»?»
        self.history_window(ctx); // under the question before deleting a backup, which it opens
        self.space_window(ctx); // «Место на диске»: the question before deleting
        self.install_waited(); // what a new mod would do came under another question
        if self.replacing() { self.replacement_window(ctx); } else { self.confirm_window(ctx); }
        self.danger_window(ctx);
        self.not_moved_window(ctx);
        self.wait_window(ctx); // «Жду»: the mods to wait for
        self.beside_window(ctx); // a newer version beside: its question, and what came of it
        self.sharing_windows(ctx);
        self.ai_windows(ctx); // an AI app's plan; the one that connects them
        self.welcome_window(ctx); // over everything: on a first start it comes before the rest
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let running = self.play.running;
        let Some(c) = &mut self.ask.open else { return };
        if c.strange.as_ref().is_some_and(|s| s.asked.is_some()) {
            return self.strange_question(ctx);
        }
        if c.updates.is_some() {
            return self.updates_window(ctx);
        }
        let plain = c.switch.is_some();
        let (mut answer, mut space, mut beside) = (None, false, false);
        let head = c.counted.map_or_else(|| c.title.clone(), |title| title(Some(c.choices.iter().filter(|ch| ch.on).count()).filter(|n| *n > 0).unwrap_or(c.choices.len()))); // the body borrows all of `c`
        let closed = dialog(ctx, "confirm", if plain { 760.0 } else { 640.0 }, None, &head, |ui| {
            if let Some(s) = c.switch.as_ref().filter(|s| !s.sub.is_empty()) {
                ui.add(egui::Label::new(RichText::new(s.sub.as_str()).color(ORANGE)).wrap());
            }
            let now = ctx.input(|i| i.time);
            let middle = |ui: &mut egui::Ui| {
                if plain {
                    beside = crate::screens::upgrade::switch_body(ui, c, now);
                    return;
                }
                if c.way.as_ref().is_some_and(|w| way_cards(ui, pack_ways(w))) {
                    swap_way(c);
                }
                if c.way.is_some() {
                    ui.add_space(6.0);
                }
                let picked = c.choices.iter().filter(|ch| ch.on).count();
                let icons: Vec<(String, String)> = c.choices.iter().filter(|ch| ch.on).filter_map(|ch| ch.look.as_ref()).map(|l| (l.icon.clone(), l.name.clone())).take(ICONS_SHOWN).collect();
                let listed = match c.way.as_mut().filter(|w| w.own) {
                    Some(w) => way_own(ui, w, picked, c.choices.len(), &icons),
                    None => true,
                };
                let removal = c.worlds.as_ref().is_some_and(|w| w.removal());
                if removal {
                    for (_, face) in &c.faces {
                        mod_face(ui, face, 28.0, |_| {});
                        ui.add_space(4.0);
                    }
                }
                for w in &c.warn {
                    banner(ui, ORANGE, &t!("windows-careful"), w);
                }
                // Handed to another launcher: what to take is its business, and so are the notes about it.
                let theirs = c.way.as_ref().is_some_and(|w| w.own && w.handed().is_some());
                if c.whole_archive() && c.strange.is_some() {
                    point(ui, ORANGE, t!("windows-way-archive"));
                }
                for n in c.notes.iter().filter(|_| !theirs) {
                    crate::ui::term::text(ui, n, |r| r);
                }
                crate::screens::beside::played_box(ui, &c.played);
                if let Some(w) = &mut c.worlds {
                    ui.add_space(4.0);
                    crate::world::copies_move::worlds_box(ui, w, &[]);
                }
                if listed && c.choices.len() > 1 {
                    ui.horizontal(|ui| {
                        if crate::ui::small_button(ui, t!("windows-tick-all")).clicked() {
                            c.choices.iter_mut().for_each(|ch| ch.on = true);
                        }
                        if crate::ui::small_button(ui, t!("windows-untick-all")).clicked() {
                            c.choices.iter_mut().for_each(|ch| ch.on = false);
                        }
                    });
                }
                if !c.files.is_empty() {
                    egui::CollapsingHeader::new(RichText::new(t!("history-what-exactly", n = c.files.len())).weak()).id_salt("files").show(ui, |ui| {
                        egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(220.0).roomy(ui, |ui| {
                            for f in &c.files {
                                ui.add(egui::Label::new(RichText::new(f).small()).wrap());
                            }
                        });
                    });
                }
                if listed && (!c.lines.is_empty() || !c.choices.is_empty() || !c.kept.is_empty() || !c.faces.is_empty()) {
                    ui.add_space(4.0);
                    {
                        let mut group = "";
                        let single = c.choices.len() == 1;
                        for (n, ch) in c.choices.iter_mut().enumerate() {
                            if ch.group != group {
                                group = ch.group;
                                ui.add_space(6.0);
                                ui.label(RichText::new(group).strong());
                            }
                            if let Some(look) = &ch.look {
                                let (text, more) = (ch.text.clone(), ch.more.clone());
                                ui.horizontal_top(|ui| {
                                    let t = crate::ui::tick(ui, &mut ch.on, "");
                                    t.ctx.accesskit_node_builder(t.id, |n| n.set_label(text.as_str()));
                                    mod_face(ui, &face_of(look), 32.0, |ui| {
                                        if more.trim().is_empty() {
                                            return;
                                        }
                                        let fold = egui::CollapsingHeader::new(RichText::new(t!("windows-news-fold")).small().color(ACCENT_TEXT)).id_salt(("choice-news", n)).default_open(single).show(ui, |ui| changelog(ui, &more));
                                        fold.header_response.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("windows-news-of", name = &text)));
                                    });
                                });
                                ui.add_space(4.0);
                                continue;
                            }
                            if matches!(ch.fix, Fix::Update { .. }) || ch.more.trim().is_empty() {
                                // An older version going back in: nothing new to tell (what it takes away, the versions window said).
                                crate::ui::tick(ui, &mut ch.on, ch.text.as_str());
                            } else {
                                // A tick and the name in the header, what is new under it.
                                let (arrow, ..) = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), ui.make_persistent_id(("choice", n)), false)
                                    .show_header(ui, |ui| crate::ui::tick(ui, &mut ch.on, ch.text.as_str()))
                                    .body(|ui| changelog(ui, &ch.more));
                                arrow.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, t!("windows-news-of", name = &ch.text)));
                            }
                        }
                        let mut heading = "";
                        for (h, face) in c.faces.iter().filter(|_| !removal) {
                            if h != heading {
                                heading = h;
                                ui.add_space(6.0);
                                ui.label(RichText::new(h).strong());
                            }
                            mod_face(ui, face, 28.0, |_| {});
                            ui.add_space(4.0);
                        }
                        for (head, more) in &c.lines {
                            if more.trim().is_empty() {
                                ui.label(head);
                            } else {
                                egui::CollapsingHeader::new(head.as_str()).id_salt(head).show(ui, |ui| changelog(ui, more));
                            }
                        }
                        if !c.kept.is_empty() {
                            ui.add_space(6.0);
                            egui::CollapsingHeader::new(RichText::new(t!("windows-kept", n = c.kept.len())).strong()).id_salt("kept").show(ui, |ui| {
                                for k in &c.kept {
                                    ui.label(k);
                                }
                            });
                        }
                    }
                }
            };
            // The whole middle scrolls, so the title and the buttons always fit: with big text, in a small window, with a
            // long list.
            let out = giving_way(ui, f32::INFINITY, |ui, room| egui::ScrollArea::vertical().id_salt("whole").max_height(room).roomy(ui, middle));
            fade_below(ui, &out);
            ui.add_space(6.0);
            let own = c.way.as_ref().is_some_and(|w| w.own);
            let short = c.worlds.as_ref().filter(|w| w.short());
            let close = if short.is_some() {
                String::new()
            } else if plain || c.worlds.as_ref().is_some_and(|w| !w.removal()) {
                t!("windows-close-launcher") // its list of installations changes
            } else if let Some(w) = c.way.as_ref().filter(|w| w.own && w.at.is_some()) {
                // Modrinth App keeps its list in memory: closed, it reads the new one. Prism finds a new folder itself.
                match w.at.filter(|l| *l == crate::launcher::others::MODRINTH && w.handed().is_none()) {
                    Some(l) => t!("windows-way-close", launcher = crate::launcher::others::title(l)),
                    None => String::new(),
                }
            } else if own {
                t!("windows-way-launcher")
            } else if c.at.is_some() {
                t!("windows-close-server")
            } else if running {
                t!("windows-close-game")
            } else {
                t!("windows-back-anytime")
            };
            if !close.is_empty() {
                hint(ui, &close);
            }
            if let Some(w) = short {
                space = crate::world::copies_move::short_line(ui, w);
            }
            ui.add_space(6.0);
            let picked = c.choices.iter().filter(|ch| ch.on).count();
            let named = c.way.as_ref().is_none_or(|w| !w.own || w.handed().is_some() || !w.name.trim().is_empty());
            let known = c.worlds.as_ref().is_none_or(|w| w.known());
            let can = (!c.fixes.is_empty() || picked > 0 || own) && named && known && short.is_none();
            let theirs = c.way.as_ref().filter(|w| w.own).and_then(Way::handed);
            let ok = if let Some(l) = theirs {
                t!("windows-way-open", launcher = crate::launcher::others::title(l))
            } else if own {
                t!("windows-way-ok")
            } else if c.choices.is_empty() || plain {
                c.ok.clone()
            } else {
                t!("windows-ok-count", ok = &c.ok, n = picked)
            };
            ui.horizontal(|ui| {
                if primary(ui, can, &ok, if c.danger { *RED } else { ACCENT }).clicked() {
                    answer = Some(true);
                }
                let removal = c.worlds.as_ref().is_some_and(|w| w.removal());
                let cancel = ui.button(if can || !known || removal { t!("common-cancel") } else { t!("common-close") });
                if removal { focus_first(ui, &cancel); }
                if cancel.clicked() {
                    answer = Some(false);
                }
            });
        });
        if space {
            self.ask.open = None;
            return self.open_space();
        }
        if beside {
            let back = self.ask.open.take();
            return self.beside_question(back);
        }
        if closed && answer.is_none() {
            answer = Some(false);
        }
        match answer {
            Some(true) => {
                // Mods Modrinth does not know are ticked: one question for them all first.
                let now = ctx.input(|i| i.time);
                let unknown = !c.unknown_files().is_empty();
                let strange = c.strange.as_mut().filter(|_| unknown);
                match strange {
                    Some(s) => s.asked = Some(now),
                    None => self.confirm_go(),
                }
            }
            Some(false) => {
                if let Some(c) = self.ask.open.take() {
                    self.asked_back(c.from);
                }
            }
            None => {}
        }
    }

    /// «Отмена»: what asking changed is put back as it was (`Asker`).
    pub(super) fn asked_back(&mut self, from: Asker) {
        match from {
            Asker::Quiz => self.quiz_cancel(),
            Asker::Games => self.picker.open = true,
            // The cancelled question returns to its message before later news.
            Asker::Toast(mut t) => {
                t.since = -1.0;
                if let Some(other) = self.toast.now.replace(*t) {
                    self.toast.pending.push_front(other);
                }
            }
            Asker::Left(l, _) => self.queue.left = Some(*l),
            Asker::Updates(c) => self.updates_back(*c),
            _ => {}
        }
    }

    /// The question said yes: its fixes and ticked choices run (a friend's files are taken first). The rows they
    /// change lose their ticks as the fixes go (`lists::untick`).
    pub(super) fn confirm_go(&mut self) {
        let Some(c) = self.ask.open.take() else { return };
        let mut agreed = c.agreed.clone();
        agreed.extend(c.updates.iter().flat_map(|u| u.agreed(&c.choices)));
        if let (Some(_), Some(r)) = (&c.switch, &self.report) {
            agreed.extend(crate::screens::upgrade::left_as_is(r, &self.upgrade.plan, &c.choices));
        }
        self.agreeing(agreed, |app| app.confirmed(c));
    }

    /// `go`, with the tasks it makes knowing the problems the player has just taken.
    pub(crate) fn agreeing(&mut self, agreed: Vec<String>, go: impl FnOnce(&mut App)) {
        self.ask.agreed = agreed;
        go(self);
        self.ask.agreed.clear();
    }

    fn confirmed(&mut self, mut c: Confirm) {
        if let Asker::Updates(back) = &mut c.from {
            self.updates_back(std::mem::take(back));
        }
        match &c.from {
            Asker::Quiz if c.check.is_none() || self.checking() => self.quiz_accepted(),
            Asker::History => self.history.done(),
            // The work left from last time goes into the queue now: it is not to be offered again.
            Asker::Left(l, profile) => {
                let (l, profile) = ((**l).clone(), profile.clone());
                std::thread::spawn(move || crate::queue::forget(&l, &profile));
            }
            _ => {}
        }
        if !c.each.is_empty() {
            return self.run_each(c.at, c.game.filter(|g| g.root != self.root), c.each.into_iter().zip(c.fixes).collect());
        }
        let title = c.updates.as_ref().and_then(|u| Some(u.add.as_ref()?.title(u, &c)));
        let mut fixes = c.fixes;
        fixes.extend(c.updates.iter().flat_map(|u| u.fixes()));
        fixes.extend(c.choices.into_iter().filter(|ch| ch.on).map(|ch| ch.fix));
        fixes.extend(c.worlds.into_iter().flat_map(|w| w.fixes())); // copies go first all the same (`apply::run`)
        if matches!(c.from, Asker::Pack) && c.lan.is_none() {
            crate::share::view::enable_packs(&mut fixes);
        }
        if let Some(mut w) = c.way.filter(|w| w.own) {
            w.refresh();
            return match w.handed() {
                Some(l) => self.open_in(l, &w, &fixes),
                None => self.make_install(w, fixes),
            };
        }
        match (c.lan, c.check) {
            (Some(lan), _) => self.start_getting(lan, fixes),
            // One check at a time: while the catalog checks a mod, the set goes in as it always could.
            (None, Some((mods, have))) if !self.checking() => self.check_first(super::installing::For::Quiz, String::new(), Order { kind: Kind::Mod, projects: mods.into_iter().map(|m| (m, None)).collect(), have }, fixes),
            (None, _) => match c.game {
                Some(g) if g.at.is_none() && !self.shows(&g.root, &g.p.id) => self.enqueue(g, fixes),
                _ if title.is_some() => {
                    let game = self.game_at(None, &fixes);
                    self.enqueue_as(game, fixes, title, None);
                }
                _ => self.run_at(c.at, fixes),
            },
        }
    }

    /// «Отдельной установкой» said yes to: one task in the new installation's game folder makes it (the folder, its
    /// entry in the launcher's list, the pack's loader if the launcher has not got it) and puts the pack in. The game
    /// shown stays as it is; the message at the end offers the new one.
    fn make_install(&mut self, w: Way, files: Vec<Fix>) {
        let name = w.name.trim().to_string();
        let (root, key, p) = w.target();
        let from = w.mine.then(|| self.root.clone());
        let mut fixes = vec![Fix::NewInstall { key, name: name.clone(), version: p.id.clone(), from }];
        fixes.extend(files);
        let game = crate::queue::Game { name: t!("main-game-instance", name = &name, launcher = crate::screens::games::whose(&p)), root, p, at: None };
        self.enqueue(game, fixes);
    }

    /// «Где играть: Prism Launcher» (or Modrinth App) said yes to: the pack goes to that launcher, which makes the new
    /// installation itself; Modivi changes no file of it. A pack from a picture is written as an .mrpack into the
    /// downloads first. Prism shows its own window for it; Modrinth App makes it at once.
    fn open_in(&mut self, launcher: &'static str, w: &Way, fixes: &[Fix]) {
        let name = crate::launcher::others::title(launcher);
        let gets: Vec<(model::Kind, model::Remote)> = fixes.iter().filter_map(|f| if let Fix::Get { kind, new } = f { Some((*kind, new.clone())) } else { None }).collect();
        let pack = match &w.pack {
            Some(p) => Ok(p.clone()),
            None => crate::share::pack::write_remotes(&crate::share::pack::downloads_dir(), w.name.trim(), &w.game, &gets),
        };
        let opened = pack.and_then(|pack| {
            let (exe, mut args) = crate::launcher::others::program(launcher).ok_or_else(String::new)?;
            args.push(pack.to_string_lossy().into_owned());
            std::process::Command::new(exe).args(args).spawn().map(|_| ()).map_err(|e| e.to_string())
        });
        match opened {
            Ok(()) => self.log.push(t!("windows-way-opened", launcher = name)),
            Err(e) => self.failed(t!("windows-way-not-opened", launcher = name), e),
        }
    }

    /// «Вернуть» on a message of a task: asked about as any change in the game shown (or its server); in another game
    /// (it was switched meanwhile), it goes straight into the queue.
    pub(crate) fn undo_in(&mut self, game: Option<crate::queue::Game>, undo: Vec<Fix>) {
        if self.moved_back(game.as_ref(), &undo) {
            return;
        }
        match game {
            Some(g) if g.at.is_none() && !self.shows(&g.root, &g.p.id) => self.enqueue(g, undo),
            g => self.request_at(g.and_then(|g| g.at), undo),
        }
    }

    /// Mods Modrinth does not know were ticked: what that means, once for them all, with the main button after a wait.
    /// «Назад» goes back to the ticks as they were.
    fn strange_question(&mut self, ctx: &egui::Context) {
        let Some(c) = &mut self.ask.open else { return };
        let Some(s) = &c.strange else { return };
        let whole = c.whole_archive();
        let names = c.unknown_files();
        let left = (STRANGE_WAIT - (ctx.input(|i| i.time) - s.asked.unwrap_or_default())).max(0.0);
        let (title, ok, why, back) = (t!("windows-strange", n = names.len()), t!("windows-strange.ok"), t!("windows-strange.wait"), t!("common-back"));
        // Not a deleting: what it says about the mods is read every time.
        let mut ask = WaitAsk { id: "strange", icon: (Icon::Alert, *ORANGE), title: &title, go: (Icon::Check, &ok, ACCENT), can: true, left, wait: STRANGE_WAIT, why: &why, back: (&back, None), skip: None };
        let antivirus = match s.antivirus {
            _ if whole => t!("windows-way-archive"),
            Some(true) => t!("windows-strange.antivirus"),
            Some(false) => t!("windows-strange.antivirus-off"),
            None => t!("windows-strange.antivirus-none"),
        };
        let answer = wait_ask(ctx, &mut ask, |ui| {
            ui.add(egui::Label::new(t!("windows-strange.text", n = names.len())).wrap());
            ui.add_space(6.0);
            egui::ScrollArea::vertical().auto_shrink([false, true]).max_height(160.0).roomy(ui, |ui| {
                for n in &names {
                    point(ui, ORANGE, *n);
                }
            });
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(t!("windows-strange.trust", n = names.len())).strong()).wrap());
            hint(ui, &antivirus);
        });
        match answer {
            Some(true) => self.confirm_go(),
            Some(false) => {
                if let Some(s) = self.ask.open.as_mut().and_then(|c| c.strange.as_mut()) {
                    s.asked = None;
                }
            }
            None => {}
        }
    }

    /// The antivirus found a threat in mods from someone else and they did not go in: said in words, until closed.
    fn danger_window(&mut self, ctx: &egui::Context) {
        let n = self.ask.danger.len();
        if n == 0 {
            return;
        }
        let mut ok = false;
        let closed = dialog(ctx, "danger", 540.0, Some((Icon::Alert, *RED)), &t!("windows-danger", n = n), |ui| {
            ui.add(egui::Label::new(t!("windows-danger.text", n = n)).wrap());
            ui.add_space(4.0);
            for f in &self.ask.danger {
                point(ui, RED, f.as_str());
            }
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(t!("windows-danger.advice", n = n)).strong()).wrap());
            ui.add_space(10.0);
            ok = primary(ui, true, &t!("windows-danger.ok"), ACCENT).clicked();
        });
        if ok || closed {
            self.ask.danger.clear();
        }
    }

    /// A screenshot at full size, with "back" and "next".
    fn viewer_window(&mut self, ctx: &egui::Context) {
        let Some((shots, n)) = &self.viewer else { return };
        let n = (*n).min(shots.len().saturating_sub(1));
        let (mut step, mut close) = (0i32, false);
        let max = ctx.content_rect().size() * 0.85;
        let (url, caption) = &shots[n];
        let resp = egui::Modal::new(egui::Id::unique("viewer")).area(modal_area(ctx, "viewer", caption)).show(ctx, |ui| {
            ui.set_max_width(max.x);
            let size = vec2(max.x, max.y - 80.0);
            let shot = egui::Image::new(url.as_str()).max_size(size).corner_radius(10.0);
            match shot.load_for_size(ctx, size) {
                Ok(_) => _ = ui.add(shot),
                // In words: egui's own sign for it is one no window here has.
                Err(e) => {
                    let why = if let egui::load::LoadError::Loading(why) = e { why } else { t!("images-error") };
                    ui.add(egui::Label::new(t!("main-failed-error", error = why)).wrap());
                }
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(n > 0, Button::new(t!("common-back"))).clicked() {
                    step = -1;
                }
                ui.label(RichText::new(t!("windows-viewer-count", n = n + 1, all = shots.len())).weak());
                if ui.add_enabled(n + 1 < shots.len(), Button::new(t!("windows-viewer-next"))).clicked() {
                    step = 1;
                }
                if !caption.is_empty() {
                    // A long one is cut short, not «Закрыть» pushed out of the window.
                    let button = ui.painter().layout_no_wrap(t!("common-close"), egui::TextStyle::Button.resolve(ui.style()), egui::Color32::WHITE).size().x;
                    let room = ui.available_width() - button - 2.0 * ui.spacing().button_padding.x - ui.spacing().item_spacing.x;
                    ui.scope(|ui| {
                        ui.set_max_width(room.max(60.0));
                        ui.add(egui::Label::new(caption).truncate());
                    });
                }
                close = ui.button(t!("common-close")).clicked();
            });
        });
        if resp.should_close() || close {
            self.viewer = None;
        } else if step != 0 && let Some((_, i)) = &mut self.viewer {
            *i = (n as i32 + step).max(0) as usize;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A change after which the game, or a server, has a problem nobody was asked about: the message names it and has
    /// its button and the way back. One the player took, and one there was before, are not told.
    #[test]
    fn a_new_problem_is_told_after_a_change() {
        use crate::game::{checks, model::Report};
        use crate::testkit;
        crate::i18n::set("ru");
        let home = testkit::game_folder("toast-trouble");
        let ctx = egui::Context::default();
        let p = testkit::fabric_game();
        let game = |lib: bool| {
            let mut items = vec![testkit::fabric_mod("end.jar", "end", "1", &[("wunderlib", "*")], &[]), testkit::fabric_mod("alone.jar", "alone", "1", &[("nobody", "*")], &[])];
            items.extend(lib.then(|| testkit::fabric_mod("wover.jar", "wunderlib", "1", &[], &[])));
            let mut r = Report { profile: p.clone(), items, online: Some(String::new()), ..Default::default() };
            crate::game::scan::relations(&mut r);
            r.issues = checks::check(&r, &Default::default()).0;
            r
        };
        for (server, agreed) in [(false, false), (false, true), (true, false)] {
            let mut app = App::before_check(&ctx, home.clone());
            let mut win = testkit::Window::new(&ctx, 1280., 820.);
            let root = if server { home.join("server") } else { home.clone() };
            let at = server.then(|| crate::own_server::Server { root: root.clone(), profile: p.clone(), port: 25565, ..Default::default() });
            (app.profiles, app.sel, app.report) = (vec![p.clone()], 0, Some(game(true)));
            app.queue.pause();
            let gone = Fix::Backup("mods/wover.jar".into());
            app.enqueue(crate::queue::Game { name: "26.3".into(), root: root.clone(), p: p.clone(), at }, vec![gone.clone()]);
            let id = app.queue.tasks[0].id;
            let t = app.queue.get(id).unwrap();
            t.before = Some(checks::keys(&game(true)).into_iter().map(|(k, _)| k).collect());
            (t.state, t.done) = (crate::queue::State::Checking, vec![(gone, true)]);
            t.agreed.extend(agreed.then(|| "missing|end|wunderlib".into()));
            let of = t.game.clone();
            app.log.push("Убран wover".into());
            app.done_toast(id, Some(root.join("modivi/backup/s")), 0, 1, (Vec::new(), false), of, 0);
            assert!(app.toast.after.is_some(), "not said to be done yet");
            app.told_after(&root, &game(false));
            let tree = win.settle(&mut app);
            let told = tree.nodes.iter().filter_map(|(_, n)| n.label().or(n.value())).any(|l| l.contains("Появилась новая проблема") && l.contains("wunderlib") && !l.contains("nobody"));
            assert_eq!(told, !agreed, "server {server}");
            assert!(testkit::node(&tree, &t!("windows-undo")).is_some());
            // In the smallest window it is within the page, its buttons too.
            let mut small = testkit::Window::new(&ctx, 900., 560.);
            let tree = small.settle(&mut app);
            for b in [t!("windows-undo"), t!("windows-toast-hide")] {
                let b = testkit::node(&tree, &b).unwrap().bounds().unwrap();
                assert!(b.x0 >= app.menu_width.into() && b.x1 <= 900.0, "{b:?}");
            }
        }
        let _ = std::fs::remove_dir_all(home);
    }

    /// What a message is does not hang on its words: a failure is one in every language, and «Вернуть» is told from
    /// «Отменить» where they are one word.
    #[test]
    fn a_failure_by_its_mark() {
        use crate::testkit;
        let root = testkit::game_folder("toast-mark");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut win = testkit::Window::new(&ctx, 1280., 820.);
        app.failed("Nope".into(), String::new());
        win.settle(&mut app);
        assert!(app.toast.now.take().is_some_and(|t| t.warn));
        let p = testkit::fabric_game();
        let game = crate::queue::Game { root: root.clone(), p, at: None, name: String::new() };
        for undoing in [false, true] {
            app.log.push("Done".into());
            app.failed("Nope".into(), "raw".into());
            app.done_toast(9, Some(root.join("modivi/backup/s")), 1, 2, (Vec::new(), undoing), game.clone(), 0);
            let t = app.toast.now.take().unwrap();
            assert_eq!((t.failure.as_deref(), t.raw.as_str(), t.back), (Some("Nope"), "raw", !undoing));
            assert!(t.say().contains("Nope"));
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// A long failure with buttons, in a narrow window: the words take the whole width, the buttons are under them. They
    /// went down beside the buttons, two words a line. And a screenshot's long caption does not push «Закрыть» away.
    #[test]
    fn long_words_leave_the_buttons_in_place() {
        use crate::testkit::{Window, game_folder, node};
        crate::i18n::set("ru");
        let root = game_folder("toast-long");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let long = "Не получилось скачать мод: Modrinth сейчас не отвечает, попробуй ещё раз через несколько минут или поставь мод из файла.";
        let gone = Fix::Backup("a.jar".into());
        app.toast.now = Some(Toast { fix: Some((t!("sharing-import.ok"), gone.clone())), ..Toast::new(true, vec![long.into()], vec![gone], ts!("windows-undo")) });
        let mut w = Window::new(&ctx, 813.0, 418.0);
        let t = w.settle(&mut app);
        let at = |t: &egui::accesskit::TreeUpdate, name: &str| node(t, name).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("«{name}»"));
        let (words, hide) = (at(&t, long), at(&t, &t!("windows-toast-hide")));
        assert!(words.x1 - words.x0 > 350.0 && hide.x1 <= 813.0 && hide.y1 <= 418.0, "{words:?}, {hide:?}");
        app.toast.now = None;
        app.viewer = Some((vec![("file://none.png".into(), "A caption longer than the window is wide. ".repeat(12))], 0));
        let t = w.settle(&mut app);
        let close = at(&t, &t!("common-close"));
        at(&t, &t!("main-failed-error", error = t!("images-error"))); // no such picture
        assert!(close.x0 >= 0.0 && close.x1 <= 813.0, "{close:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn risk_toast_survives_holds_and_orders_arrivals() {
        use crate::testkit::{Window, game_folder, node};
        for hold in ["pointer", "focus", "stay"] {
            let root = game_folder(&format!("risk-toast-{hold}"));
            if hold == "stay" {
                crate::game::prefs::save_setting(&root, crate::game::prefs::ACCESS, serde_json::json!({"welcomed":true,"stay":true}));
            }
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root);
            let mut win = Window::new(&ctx, 1280., 820.);
            app.log.push("first".into());
            let t = win.settle(&mut app);
            let (id, button) = t.nodes.iter().find(|(_, n)| n.label() == Some(&t!("windows-toast-hide"))).unwrap();
            let b = button.bounds().unwrap();
            let action = |action| egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                action, target_tree: egui::accesskit::TreeId::ROOT, target_node: *id, data: None,
            });
            match hold {
                "pointer" => { win.draw_with(&mut app, vec![egui::Event::PointerMoved(egui::pos2((b.x0 + 3.) as f32, (b.y0 + 3.) as f32))]); }
                "focus" => { win.draw_with(&mut app, vec![action(egui::accesskit::Action::Focus)]); }
                _ => {}
            }
            win.settle(&mut app);
            win.later(40.);
            assert!(node(&win.draw(&mut app), "first").is_some(), "{hold} after a frame gap");
            app.log.extend(["second".into(), "third".into()]);
            let tree = win.settle(&mut app);
            assert!(node(&tree, "first").is_some(), "a new event displaced {hold}");
            win.draw_with(&mut app, vec![action(egui::accesskit::Action::Click), egui::Event::PointerGone]);
            let tree = win.settle(&mut app);
            assert!(node(&tree, "second").is_some(), "lost a message in a burst");
            let id = t!("windows-toast-hide");
            let next = tree.nodes.iter().find(|(_, n)| n.label() == Some(&id)).unwrap().0;
            win.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Click, target_tree: egui::accesskit::TreeId::ROOT, target_node: next, data: None,
            })]);
            assert!(node(&win.settle(&mut app), "third").is_some());
            win.later(40.);
            assert_eq!(node(&win.draw(&mut app), "third").is_some(), hold == "stay");
        }
    }

    /// «Отмена» leaves all as it was: the mods ticked in «Мои моды» keep their ticks, so more can be ticked and asked
    /// again; a change that goes unticks only the rows it changes. The window or the message a question was asked
    /// from comes back too.
    #[test]
    fn no_keeps_the_ticks() {
        use eframe::egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("dialogs-no-keeps");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause(); // nothing is changed here
        app.ask.precheck = false;
        let mut items: Vec<model::Item> = ["a", "b", "c"]
            .iter()
            .map(|id| {
                let mut it = crate::testkit::item(&format!("mods/{id}.jar"), crate::testkit::fabric(id, "1.0"));
                it.current = Some(model::Remote { project: format!("p{id}"), ..Default::default() });
                it
            })
            .collect();
        for it in &mut items[..2] {
            let project = it.current.as_ref().map(|c| c.project.clone()).unwrap_or_default();
            it.update = Some(model::Remote { project, version: "1.1".into(), changelog: "Новее.".into(), ..Default::default() });
        }
        let paths: Vec<PathBuf> = items.iter().map(|it| it.path.clone()).collect();
        app.report = Some(model::Report { profile: crate::testkit::fabric_game(), copy_of: vec![None; 3], items, online: Some(String::new()), ..Default::default() });
        (app.tab, app.lists.tab) = (crate::Tab::Mods, crate::Tab::Mods);
        app.lists.checked = paths.iter().cloned().collect();
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        let press = |t: &TreeUpdate, name: &str| {
            let id = t.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(name)).unwrap_or_else(|| panic!("«{name}»")).0;
            vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]
        };
        let update = t!("pages-update-picked.button", n = 2);
        let t = win.settle(&mut app);
        win.draw_with(&mut app, press(&t, &update));
        assert!(app.ask.open.is_some(), "a question first");
        assert_eq!(app.lists.checked.len(), 3, "asking unticks nothing");
        let t = win.settle(&mut app);
        win.draw_with(&mut app, press(&t, &t!("common-cancel")));
        assert!(app.ask.open.is_none());
        assert_eq!(app.lists.checked.len(), 3, "«Отмена» keeps the ticks");
        // Asked again, and yes: the two updated lose their ticks, the third keeps its own.
        let t = win.settle(&mut app);
        win.draw_with(&mut app, press(&t, &update));
        app.confirm_go();
        assert_eq!(app.lists.checked, std::collections::HashSet::from([paths[2].clone()]));
        // What a question took away comes back on «Отмена»: «Какую игру показать», a message with its «Вернуть».
        app.picker.open = false;
        app.asked_back(Asker::Games);
        assert!(app.picker.open);
        app.toast.now = None;
        app.asked_back(Asker::Toast(Box::new(Toast::new(false, vec!["a".into(), "b".into()], vec![Fix::Restore(root.join("x"))], "Вернуть"))));
        assert!(app.toast.now.as_ref().is_some_and(|t| !t.undo.is_empty() && t.since < 0.0), "the message, shown afresh");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A new installation's folder is found from its name once, then kept: the window does not look at the disk every
    /// frame. A new name (or launcher, or place) finds it again, not one there already.
    #[test]
    fn a_new_installations_folder() {
        let place = crate::testkit::temp("dialogs-way-folder");
        let mut w = Way {
            own: true, why: String::new(), other: Side::default(), name: "Пак: «лето»".into(), place: place.clone(), mine: true,
            game: model::Profile::default(), home: place.clone(), into: String::new(), pick: false, at: None, official: true,
            launchers: Vec::new(), pack: None, dir: Default::default(),
        };
        w.refresh();
        assert_eq!(w.folder(), place.join("Пак- «лето»"), "a name made a folder's name");
        std::fs::create_dir_all(w.folder()).unwrap();
        w.refresh();
        assert_eq!(w.folder(), place.join("Пак- «лето»"), "kept while nothing changed");
        w.name = "Пак: «лето» ".into();
        w.refresh();
        assert_ne!(w.folder(), place.join("Пак- «лето»"), "one there already is not taken");
        let _ = std::fs::remove_dir_all(&place);
    }

    /// A pack's question, at its longest (its own installation, notes, a warning, a long list), in the smallest window
    /// (813×418 points: 200 % text on a 1707×996 screen): its title and its buttons are on screen; the middle scrolls.
    #[test]
    fn a_question_fits_the_window() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("dialogs-fits");
        let ctx = egui::Context::default();
        let mut app = crate::App::before_check(&ctx, root.clone());
        app.report = Some(model::Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        let choices: Vec<Choice> = (0..40).map(|k| Choice { look: None, group: "Нет у тебя — скачать", text: format!("Мод {k}"), more: String::new(), fix: Fix::Backup(root.join(format!("mods/{k}.jar"))), on: true }).collect();
        let mut way = Way {
            own: true, why: "В «26.3 — Fabric 0.19.2» уже есть свои моды, а сборку собирали без них: поэтому отдельной установкой.".into(),
            other: Side { choices: choices.clone(), ..Default::default() }, name: "Летнее выживание 26.3".into(), place: root.join("games"), mine: true,
            game: crate::testkit::fabric_game(), home: root.clone(), into: "26.3 — Fabric 0.19.2".into(), pick: false, at: None, official: true,
            launchers: vec![(crate::launcher::others::PRISM, Some(root.join("prism")))], pack: None, dir: Default::default(),
        };
        way.at = Some(crate::launcher::others::PRISM);
        assert!(way.handed().is_none());
        way.at = Some(crate::launcher::others::MODRINTH);
        assert!(way.handed().is_some());
        way.pack = Some(root.join("test.mrpack"));
        let mut handoff = Confirm {
            strange: Some(Strange { group: "unverified", antivirus: None, asked: None }),
            choices: vec![Choice { group: "unverified", text: "external.jar".into(), on: false, ..choices[0].clone() }],
            way: Some(way), ..Default::default()
        };
        assert_eq!(handoff.unknown_files(), ["external.jar"]);
        handoff.way.as_mut().unwrap().at = None;
        assert!(handoff.unknown_files().is_empty());
        let mut way = handoff.way.take().unwrap();
        way.pack = None;
        let long = "Мод — это программа. Моды без галочки не с Modrinth: Modrinth таких файлов не знает, и проверить их не с чем. Отметь их, если доверяешь тому, от кого они.".to_string();
        let title = t!("sharing-import", name = "Летнее выживание");
        app.ask.open = Some(Confirm { title: title.clone(), ok: t!("sharing-import.ok"), warn: vec![long.clone()], notes: vec![long.clone(), long], choices, way: Some(way), ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 813.0, 418.0);
        for own in [true, false] {
            if !own {
                swap_way(app.ask.open.as_mut().unwrap());
            }
            let t = win.settle(&mut app);
            let ok = if own { t!("windows-way-ok") } else { t!("windows-ok-count", ok = t!("sharing-import.ok"), n = 40) };
            let inside = |name: &str| crate::testkit::node(&t, name).and_then(|n| n.bounds()).is_some_and(|b| b.y0 >= 0.0 && b.y1 <= 418.0);
            let at = |name: &str| crate::testkit::node(&t, name).and_then(|n| n.bounds());
            assert!(inside(&ok), "«{ok}» on screen (own: {own}): {:?}, title {:?}", at(&ok), at(&title));
            assert!(inside(&t!("common-cancel")), "«Отмена» on screen (own: {own})");
            assert!(inside(&title), "the title on screen (own: {own})");
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn switching_back_undoes_a_switch() {
        let root = crate::testkit::temp("switch-back");
        std::fs::create_dir_all(root.join("mods")).unwrap();
        let jar = root.join("mods").join("a.jar");
        std::fs::write(&jar, b"x").unwrap();
        let off = Fix::Toggle { kind: Kind::Mod, path: jar.clone(), on: false };
        let back = switch_back(&off, &[]).unwrap();
        changes::toggle(&root, Kind::Mod, &jar, false).unwrap();
        assert!(!jar.exists() && root.join("mods/a.jar.disabled").exists());
        let Fix::Toggle { kind, path, on } = &back else { panic!() };
        changes::toggle(&root, *kind, path, *on).unwrap();
        assert!(jar.exists() && !root.join("mods/a.jar.disabled").exists());
        // A shader that replaced another gives the old one back; with none before, it is switched off.
        let old = Item { kind: Kind::Shader, path: root.join("shaderpacks/old.zip"), enabled: true, ..Default::default() };
        let new = Fix::Toggle { kind: Kind::Shader, path: root.join("shaderpacks/new.zip"), on: true };
        assert!(matches!(switch_back(&new, std::slice::from_ref(&old)), Some(Fix::Toggle { path, on: true, .. }) if path == old.path));
        assert!(matches!(switch_back(&new, &[]), Some(Fix::Toggle { on: false, .. })));
        let _ = std::fs::remove_dir_all(&root);
    }
}
