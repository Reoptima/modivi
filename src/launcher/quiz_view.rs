//! «Подобрать моды», the page: the mod loader (only while the game has none), how one plays and what one wants, and
//! «Что поставлю» beside them, with «Поставить N модов» in a bar that stays in sight; and the offer of it on the
//! first page. What it picks and what that puts in is `quiz.rs`.

use super::quiz::{self, Answers, Facts, Found, Here, Pick, State, Who, Wish};
use super::starter_view::Steps;
use crate::apply::Fix;
use crate::net::modrinth::FABRIC_API;
use crate::game::model::{Profile, loader_name};
use crate::screens::dialogs::Confirm;
use crate::screens::mod_page::Page;
use crate::ui::*;
use crate::{App, Msg as AppMsg, Tab};
use eframe::egui::{self, Button, Color32, RichText, Sense, Stroke, WidgetInfo, accesskit::Role, vec2};

/// What the page keeps (`App::quiz`).
#[derive(Default)]
pub struct Quiz {
    answers: Option<Answers>,                       // read when first needed
    wishes: bool,                                   // on the second step
    others: bool,                                   // Quilt and Forge are shown
    facts: Option<Result<Facts, String>>,           // the numbers of the loaders' cards
    facts_asked: Option<String>,                    // the game version they are, or will be, for
    found: Option<(String, Result<Found, String>)>, // what fits, and the game it was asked for (`key`)
    asking: Option<String>,
    here: Option<(u64, Here)>,                      // what the game has, as of report `App::scans`
    pending: Option<Profile>,                       // the installation a first start goes to
    waiting: bool,                                  // gone to put in NeoForge or Forge: back on the list once it is in
    later: bool,                                    // «Не сейчас», or the page found: not offered again until Modivi opens next
    to_list: bool,                                  // «Посмотреть список»: the list is scrolled to
    for_mod: Option<String>,                        // the mod whose «Поставить» led here: a loader goes in first
}

/// What the background brings.
pub enum Msg {
    Facts(String, Result<Facts, String>), // for this game version
    Found(String, Box<Result<Found, String>>), // boxed: what is found is big, the other messages small
}

impl Quiz {
    /// The game a batch of changes is for, when it starts a new installation: the one «Поставить» was for, while the
    /// game shown has no loader yet. Its loader and version pick the mods' versions, and the launcher gets it.
    pub fn batch(&self, shown: &Profile, fixes: &[Fix]) -> Option<Profile> {
        let t = self.pending.as_ref().filter(|_| shown.official() && shown.loader.is_empty())?;
        fixes.iter().any(|f| matches!(f, Fix::Loader { version, mc } if *version == t.loader_ver && *mc == t.mc)).then(|| t.clone())
    }
}

/// The widest the second step gets with its two columns, the questions and the list.
const WIDE: f32 = 1200.0;

/// The wishes with a set, in the order of the page's questions about them.
const SETS: [Wish; 4] = [Wish::Host, Wish::Faster, Wish::Prettier, Wish::Handier];

fn wish_name(w: Wish) -> String {
    match w {
        Wish::Faster => t!("quiz-faster"),
        Wish::Prettier => t!("quiz-prettier"),
        Wish::Handier => t!("quiz-handier"),
        Wish::Host => t!("quiz-host"),
    }
}

/// The loaders' sites, as the cards link them.
const FABRIC_SITE: &str = "https://fabricmc.net/";
const FABRIC_PLAYERS: &str = "https://docs.fabricmc.net/players/";
const NEOFORGE_SITE: &str = "https://neoforged.net/";
const QUILT_SITE: &str = "https://quiltmc.org/";
const FORGE_SITE: &str = "https://files.minecraftforge.net/";

/// What a ticked mod is to the list: what it is, and whether ticking it puts something in.
struct Row {
    pick: &'static Pick,
    state: State,
    needs_shader_mod: bool,
    on: bool, // ticked, and it goes
}

impl App {
    /// Opens the page. `wishes`: at «Что нужно в игре» even for a first start (from «Модов пока нет», or once a loader
    /// put in by its own installer is in).
    pub(crate) fn open_quiz(&mut self, wishes: bool) {
        self.finder_leave();
        self.sub_page(Tab::Quiz);
        self.quiz_answers();
        self.quiz.wishes = wishes || !self.quiz_start();
        self.quiz.later = true; // found: not offered on the first page again this time
        self.quiz.for_mod = None;
    }

    /// «Поставить» on the mod `name` in a game with no loader: nothing would come of it, so the loader is asked first.
    pub(crate) fn quiz_before_mod(&mut self, name: String) {
        self.open_quiz(false);
        self.quiz.for_mod = Some(name);
    }

    fn quiz_answers(&mut self) -> &mut Answers {
        let root = self.root.clone();
        self.quiz.answers.get_or_insert_with(|| Answers::load(&root))
    }

    /// The answers changed: kept at once, so they are there next time even if nothing was put in.
    pub(crate) fn quiz_accepted(&mut self) {
        self.quiz_answers().ask = false;
        self.quiz_keep();
    }

    pub(crate) fn quiz_cancel(&mut self) {
        self.quiz.pending = None;
    }

    fn quiz_keep(&mut self) {
        if let Some(a) = &self.quiz.answers {
            a.save(&self.root);
        }
    }

    /// A first start: the official launcher's game shown has no loader, so the loader is asked first.
    fn quiz_start(&self) -> bool {
        self.report.as_ref().is_some_and(|r| r.profile.official() && r.profile.loader.is_empty())
    }

    /// Which game what is found is asked for: the first start with this loader, or the game shown.
    fn quiz_key(&self, start: bool, loader: &str) -> String {
        let r = self.report.as_ref();
        let channel = r.map_or("", |r| r.channel.as_str());
        match r {
            Some(r) if !start => format!("{}|{}|{channel}", r.profile.launcher, r.profile.id),
            _ => format!("new|{loader}|{}|{channel}", r.map_or("", |r| r.profile.mc.as_str())),
        }
    }

    /// Asks what fits, unless it is known or being asked (or `again`: after it failed).
    fn quiz_look(&mut self, start: bool, loader: &str, again: bool) {
        let key = self.quiz_key(start, loader);
        let known = self.quiz.found.as_ref().is_some_and(|(k, f)| *k == key && (f.is_ok() || !again));
        if known || self.quiz.asking.as_ref() == Some(&key) {
            return;
        }
        let Some(r) = self.report.as_ref() else { return };
        let (shown, loader, channel) = (r.profile.clone(), loader.to_string(), r.channel.clone());
        self.quiz.asking = Some(key.clone());
        self.spawn(move || AppMsg::Quiz(Msg::Found(key, Box::new(quiz::look(&loader, shown, start, &channel, crate::os::mac())))));
    }

    /// What the background brought.
    pub(crate) fn quiz_msg(&mut self, m: Msg) {
        match m {
            Msg::Facts(mc, f) if self.quiz.facts_asked.as_ref() == Some(&mc) => self.quiz.facts = Some(f),
            Msg::Facts(..) => {} // another version is shown by now
            Msg::Found(key, found) => {
                if self.quiz.asking.as_ref() == Some(&key) {
                    self.quiz.asking = None;
                }
                self.quiz.found = Some((key, *found));
            }
        }
    }

    /// A check of the game is done: someone who went to put in NeoForge or Forge, back with it in, finds the list.
    pub(crate) fn quiz_scanned(&mut self) {
        let loader = self.quiz.answers.as_ref().map(|a| a.loader.clone()).unwrap_or_default();
        if self.quiz.waiting && self.report.as_ref().is_some_and(|r| r.profile.official() && r.profile.loader == loader) {
            self.quiz.waiting = false;
            self.open_quiz(true);
        }
    }

    /// What the game has, worked out again only when the report changes.
    fn quiz_here(&mut self) -> &Here {
        let scans = self.scans;
        if self.quiz.here.as_ref().is_none_or(|(s, _)| *s != scans) {
            let h = self.report.as_ref().map(quiz::here).unwrap_or_default();
            self.quiz.here = Some((scans, h));
        }
        &self.quiz.here.as_ref().expect("just made").1
    }

    /// The page: its head, then the step it is at, or what to do first where it cannot help yet.
    pub(crate) fn quiz_page(&mut self, ui: &mut egui::Ui) {
        let back = sub_page_head(ui, Icon::Choose, &t!("quiz-title"), &t!("quiz-about"));
        let start = self.quiz_start();
        if back {
            if start && self.quiz.wishes {
                self.quiz.wishes = false; // «Назад» on the second step: the first, with its answer
            } else {
                self.sub_back();
            }
            return;
        }
        let Some(p) = self.report.as_ref().map(|r| r.profile.clone()) else {
            spinner(ui);
            return;
        };
        self.quiz_answers();
        if start && self.starter_steps() == Some(Steps::Fresh) {
            // The launcher has never been opened here: nothing to put a loader in yet.
            self.starter_cards(ui);
            return;
        }
        if !p.official() && p.loader.is_empty() {
            let launcher = crate::launcher::others::title(&p.launcher);
            tinted(ui, BLUE, |ui| {
                ui.add(egui::Label::new(t!("quiz-other-no-loader", launcher = launcher)).wrap());
            });
            return;
        }
        if start {
            let (n, name) = if self.quiz.wishes { (2, t!("quiz-step-wishes")) } else { (1, t!("quiz-step-loader")) };
            ui.label(RichText::new(t!("quiz-step", n = n, name = name)).weak());
            ui.add_space(4.0);
        }
        if start && !self.quiz.wishes {
            self.quiz_loader(ui, &p.mc);
        } else {
            self.quiz_wishes(ui, &p, start);
        }
    }

    // ---------- the first step: the loader ----------

    fn quiz_loader(&mut self, ui: &mut egui::Ui, mc: &str) {
        if self.quiz.facts_asked.as_deref() != Some(mc) {
            (self.quiz.facts, self.quiz.facts_asked) = (None, Some(mc.to_string()));
            let mc = mc.to_string();
            self.spawn(move || {
                let facts = quiz::facts(&mc);
                AppMsg::Quiz(Msg::Facts(mc, facts))
            });
        }
        let picked = self.quiz_answers().loader.clone();
        let mut next = false;
        bottom_bar(ui, "quiz-bar-loader", PAGE_MAX, |ui| {
            egui::Sides::new().height(BAR).shrink_left().show(
                ui,
                |ui| {
                    icons::show(ui, Icon::Cube, 20.0, GREEN);
                    ui.add(egui::Label::new(RichText::new(t!("quiz-loader-bar", loader = loader_name(&picked))).strong()).truncate());
                },
                |ui| next = ui.add(green_button(Icon::Next, 16.0, t!("quiz-next")).min_size(vec2(0.0, BAR)).corner_radius(10.0)).clicked(),
            );
        });
        let facts = self.quiz.facts.as_ref().and_then(|f| f.as_ref().ok()).cloned();
        let mut pick = None;
        let mut others = self.quiz.others;
        page_scroll(ui, "quiz-loader", |ui| {
            page_width(ui, PAGE_MAX);
            if let Some(name) = &self.quiz.for_mod {
                tinted(ui, BLUE, |ui| {
                    ui.add(egui::Label::new(t!("quiz-mod-first", name = name)).wrap());
                });
                ui.add_space(8.0);
            }
            let words = ui.label(RichText::new(t!("quiz-loader-question")).size(18.0).strong());
            as_heading(&words, 2);
            hint(ui, &t!("quiz-loader-about"));
            ui.add_space(8.0);
            for l in ["fabric", "neoforge"] {
                if loader_card(ui, l, picked == l, facts.as_ref()) {
                    pick = Some(l);
                }
            }
            // Quilt and Forge under a fold: two choices to think about, not four.
            let fold = ui.add(Button::new((icons::atom(if others { Icon::Up } else { Icon::Down }, 14.0), t!("quiz-more-loaders"))).frame(false));
            fold.ctx.accesskit_node_builder(fold.id, |n| n.set_expanded(others));
            if fold.clicked() {
                others = !others;
            }
            if others {
                ui.add_space(4.0);
                for l in ["quilt", "forge"] {
                    if loader_card(ui, l, picked == l, facts.as_ref()) {
                        pick = Some(l);
                    }
                }
            }
            if let Some(Err(e)) = &self.quiz.facts {
                ui.label(RichText::new(t!("quiz-no-numbers")).small().weak()).tip(e.as_str());
            }
            ui.add_space(8.0);
        });
        self.quiz.others = others || matches!(picked.as_str(), "quilt" | "forge");
        if let Some(l) = pick {
            self.quiz_answers().loader = l.to_string();
            self.quiz_keep();
        }
        if next {
            self.quiz.wishes = true;
        }
    }

    // ---------- the second step: what one wants ----------

    fn quiz_wishes(&mut self, ui: &mut egui::Ui, p: &Profile, start: bool) {
        let answers = self.quiz_answers().clone();
        let loader = if start { answers.loader.clone() } else { p.loader.clone() };
        self.quiz_look(start, &loader, false);
        let key = self.quiz_key(start, &loader);
        let found = self.quiz.found.as_ref().filter(|(k, _)| *k == key).map(|(_, f)| f.clone());
        let busy = self.checking(); // a mod checked before it goes in: one at a time
        self.quiz_here(); // made anew if the report changed; lent to the page while it is drawn
        let here = self.quiz.here.take().expect("just made");
        let here_now = &here.1;
        let rows = match &found {
            Some(Ok(f)) => rows(f, here_now, &answers),
            _ => Vec::new(),
        };
        let going: Vec<&Row> = rows.iter().filter(|r| r.on && answers.wants(r.pick.wish)).collect();
        let api = match &found {
            Some(Ok(f)) => f.api.is_some() && !here_now.api && (start || !going.is_empty()),
            _ => false,
        };
        let n = going.len() + api as usize;
        // NeoForge and Forge go in by their own installers: what to do first, in place of «Поставить».
        let by_hand = start && !matches!(loader.as_str(), "fabric" | "quilt");
        let game = match &found {
            Some(Ok(f)) => f.game.clone(),
            _ => Profile { loader: loader.clone(), ..p.clone() },
        };
        let mc = game.mc.clone();
        let wide = ui.available_width() >= 900.0;
        let width = if wide { WIDE } else { PAGE_MAX };
        let already = |w: Wish| {
            let names = here_now.already(w, &game, crate::os::mac());
            (!names.is_empty()).then(|| t!("quiz-already", names = names.join(&t!("common-list-sep"))))
        };
        let mut act = Act::default();

        bottom_bar(ui, "quiz-bar", width, |ui| {
            egui::Sides::new().height(BAR).shrink_left().show(
                ui,
                |ui| {
                    icons::show(ui, Icon::Choose, 20.0, GREEN);
                    let text = match &found {
                        _ if by_hand => t!("quiz-bar-first", loader = loader_name(&loader)),
                        Some(Ok(_)) if n == 0 => t!("quiz-bar-none"),
                        _ => t!("quiz-bar", n = n, loader = loader_name(&loader), mc = mc.as_str()),
                    };
                    ui.add(egui::Label::new(RichText::new(text).strong()).truncate());
                },
                |ui| {
                    in_order(ui, |ui| {
                        if !wide && !by_hand && ui.link(t!("quiz-see-list")).clicked() {
                            act.to_list = true;
                        }
                        if by_hand {
                            act.fabric = ui.button(t!("quiz-pick-fabric")).clicked();
                            act.site = ui.add(green_button(Icon::Out, 15.0, t!("quiz-site", site = loader_name(&loader))).min_size(vec2(0.0, BAR)).corner_radius(10.0)).clicked();
                        } else {
                            let ok = matches!(found, Some(Ok(_))) && n > 0 && !busy;
                            let label = if n > 0 { t!("quiz-install", n = n) } else { t!("quiz-ok") };
                            let b = green_button(Icon::Down, 16.0, label).min_size(vec2(0.0, BAR)).corner_radius(10.0);
                            act.install = ui.add_enabled(ok, b).tip(t!("quiz-install.tip")).clicked();
                        }
                    });
                },
            );
        });

        let to_list = std::mem::take(&mut self.quiz.to_list);
        page_scroll(ui, "quiz", |ui| {
            page_width(ui, width);
            if !start {
                let mut line = t!("quiz-has-loader", loader = loader_name(&p.loader), version = p.loader_ver.as_str(), mc = p.mc.as_str());
                if !p.official() {
                    line = format!("{line} {}", t!("quiz-loader-there", launcher = crate::launcher::others::title(&p.launcher)));
                }
                ui.add(egui::Label::new(RichText::new(line).weak()).wrap());
                ui.add_space(6.0);
            }
            let list = |ui: &mut egui::Ui, act: &mut Act| {
                let head = ui.label(RichText::new(t!("quiz-list")).size(18.0).strong());
                as_heading(&head, 2);
                if to_list {
                    head.scroll_to_me(Some(egui::Align::Min));
                }
                if by_hand {
                    first_by_hand(ui, &loader);
                }
                match &found {
                    None => waiting(ui, &if start { t!("quiz-looking-new") } else { t!("quiz-looking", mc = p.mc.as_str()) }),
                    Some(Err(e)) => {
                        act.again = crate::ui::failure(ui, &t!("quiz-failed", error = crate::net::say(e, "Modrinth")), e, true);
                    }
                    Some(Ok(f)) => {
                        if start && !by_hand && f.game.mc != p.mc {
                            tinted(ui, BLUE, |ui| {
                                ui.add(egui::Label::new(t!("quiz-other-game", loader = loader_name(&loader), shown = p.mc.as_str(), mc = f.game.mc.as_str())).wrap());
                            });
                            ui.add_space(6.0);
                        }
                        list_of(ui, f, &rows, &answers, api, act);
                    }
                }
                after(ui, act);
            };
            if wide {
                let w = ui.available_width();
                let left = (w * 0.46).clamp(380.0, 520.0);
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(vec2(left, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| questions(ui, &answers, &already, &mut act));
                    ui.add_space(20.0);
                    ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), egui::Layout::top_down(egui::Align::Min), |ui| list(ui, &mut act));
                });
            } else {
                questions(ui, &answers, &already, &mut act);
                ui.add_space(14.0);
                list(ui, &mut act);
            }
            ui.add_space(8.0);
        });
        self.quiz.here = Some(here);

        // What was pressed.
        if let Some(a) = &mut self.quiz.answers {
            let mut changed = false;
            if let Some(w) = act.wish {
                match w {
                    Ask::Host => a.host = !a.host,
                    Ask::Server => a.server = !a.server,
                    Ask::Faster => a.faster = !a.faster,
                    Ask::Prettier => a.prettier = !a.prettier,
                    Ask::Handier => a.handier = !a.handier,
                    Ask::New => a.new = !a.new,
                }
                changed = true;
            }
            if let Some((pick, on)) = act.tick {
                a.tick(pick, on);
                changed = true;
            }
            if changed {
                self.quiz_keep();
            }
        }
        if act.to_list {
            self.quiz.to_list = true;
        }
        if let Some(p) = act.page {
            // Its page as from «Найти новое»: «Назад» comes back here, the answers and ticks as they were.
            self.open_page(Page { item: None, project: p.project.into(), kind: p.kind, author: String::new(), back: Tab::Quiz, from: None });
        }
        if act.again {
            self.quiz_look(start, &loader, true);
        }
        if act.fabric {
            self.quiz_answers().loader = "fabric".into();
            self.quiz_keep();
        }
        if act.site {
            let url = if loader == "forge" { FORGE_SITE } else { NEOFORGE_SITE };
            crate::os::open(url);
            self.quiz.waiting = true;
        }
        match act.go {
            Some(Go::Catalog) => {
                self.finder_leave();
                self.tab = Tab::Catalog;
            }
            Some(Go::Share) => self.sub_page(Tab::Share),
            Some(Go::Server) => self.open_servers(),
            Some(Go::Speed) => self.open_options(crate::game::options::Screen::Speed),
            None => {}
        }
        if act.install
            && let Some(Ok(f)) = found
        {
            self.quiz_install(&f, going.iter().map(|r| (r.pick, r.state.clone())).collect());
        }
    }

    /// «Поставить N модов»: always a question first, with the mods as the page lists them, under their answers (and
    /// Fabric API, when it comes along). A first start says too what goes into the launcher. Into a game with mods,
    /// the set is checked once «Поставить» is pressed there, as one mod from the catalog is, and the check asks again
    /// only if it finds something.
    fn quiz_install(&mut self, f: &Found, going: Vec<(&'static Pick, State)>) {
        let refs: Vec<(&Pick, &State)> = going.iter().map(|(p, s)| (*p, s)).collect();
        let here = self.quiz_here();
        let fixes = quiz::fixes(f, here, &refs);
        // Each mod as the page showed it: the list scrolls, the buttons stay in sight.
        let mut faces: Vec<(String, crate::ui::Face)> = Vec::new();
        let api = f.api.as_ref().filter(|_| fixes.iter().any(|x| matches!(x, Fix::Install { project, .. } if project == FABRIC_API)));
        if let Some(api) = api {
            let icon = f.icons.get(FABRIC_API).cloned().unwrap_or_default();
            faces.push((t!("quiz-api-group"), crate::ui::Face { letter: String::new(), icon, title: "Fabric API".into(), version: tag(&api.channel).into(), job: t!("quiz-api-row") }));
        }
        faces.extend(going.iter().map(|(p, s)| (wish_name(p.wish), f.face(p, if let State::Out(v) = s { tag(&v.channel) } else { "" }))));
        let (mut notes, mut warn) = (Vec::new(), Vec::new());
        let (title, mut check) = (t!("quiz-ask-set", n = faces.len()), None);
        let title = if f.new {
            let g = &f.game;
            let name = crate::launcher::starter::install_name(&g.loader, &g.mc);
            notes.push(t!("quiz-ask-what", loader = loader_name(&g.loader), version = g.loader_ver.as_str(), mc = g.mc.as_str(), name = name));
            if !self.root.join("versions").join(&g.mc).join(format!("{}.jar", g.mc)).is_file() {
                notes.push(t!("quiz-ask-download", mc = g.mc.as_str()));
            }
            if crate::launcher::starter::launcher_open() == Some(true) {
                warn.push(t!("quiz-ask-open"));
            } else {
                notes.push(t!("quiz-ask-close"));
            }
            self.quiz.pending = Some(g.clone());
            t!("quiz-ask-new")
        } else {
            let mods: Vec<String> = going.iter().filter(|(p, s)| p.kind == crate::game::model::Kind::Mod && matches!(s, State::Out(_))).map(|(p, _)| p.project.to_string()).collect();
            if !mods.is_empty() && self.ask.precheck {
                check = Some((mods, self.quiz_here().have()));
            }
            title
        };
        notes.push(t!("quiz-ask-safe"));
        self.ask.open = Some(Confirm { title, ok: t!("quiz-ok"), warn, notes, faces, fixes, check, from: crate::screens::dialogs::Asker::Quiz, ..Default::default() });
    }

    // ---------- the offer on the first page ----------

    /// After the tour: the offer waits until Modivi opens next, so a newcomer meets one new thing at a time.
    pub(crate) fn quiz_after_tour(&mut self) {
        self.quiz.later = true;
    }

    /// The offer on the first page, for a game that has mods already: it is never opened by itself. Not while the
    /// welcome or the tour is on, not after «Не сейчас» or the tour until Modivi opens next, never after «Больше не
    /// спрашивать».
    /// A game with no mods has its own card that leads here (`starter_view`).
    pub(crate) fn quiz_offer(&mut self, ui: &mut egui::Ui) -> bool {
        if self.quiz.later || self.tour.is_some() || self.access.welcoming() || self.starter_steps().is_some() {
            return false;
        }
        if self.report.as_ref().is_none_or(|r| r.profile.loader.is_empty()) || !self.quiz_answers().ask {
            return false;
        }
        let (mut go, mut later, mut never) = (false, false, false);
        ui.add_space(14.0);
        tinted(ui, ACCENT, |ui| {
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                tinted_icon(ui.painter(), r, Icon::Choose, 0.0);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.add(egui::Label::new(RichText::new(t!("quiz-offer")).strong().size(17.0)).wrap());
                    ui.add(egui::Label::new(RichText::new(t!("quiz-offer.text")).weak()).wrap());
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        go = soft_button(ui, true, Some(Icon::Choose), &t!("quiz-title"), ACCENT).clicked();
                        later = ui.button(t!("quiz-offer.later")).clicked();
                        never = ui.add(Button::new(RichText::new(t!("quiz-offer.never")).small().weak()).frame(false)).clicked();
                    });
                });
            });
        });
        if go {
            self.open_quiz(false);
        }
        self.quiz.later |= later || never;
        if never {
            self.quiz_answers().ask = false;
            self.quiz_keep();
        }
        true
    }
}

/// What a frame of the second step asks for, once it is drawn.
#[derive(Default)]
struct Act {
    wish: Option<Ask>,
    tick: Option<(&'static Pick, bool)>,
    page: Option<&'static Pick>, // «Подробнее»: its page here
    install: bool,
    again: bool,
    to_list: bool,
    fabric: bool, // «Выбрать Fabric» instead of NeoForge or Forge
    site: bool,   // their site
    go: Option<Go>,
}

/// The answers of the second step.
#[derive(Clone, Copy)]
enum Ask {
    Host,
    Server,
    Faster,
    Prettier,
    Handier,
    New,
}

/// Where a button of the list leads.
#[derive(Clone, Copy)]
enum Go {
    Catalog,
    Share,
    Server,
    Speed,
}

/// The mods of the sets for this game, ticked as the answers say; one that cannot go is never ticked. A shader pack
/// goes only with something that shows it.
fn rows(f: &Found, here: &Here, a: &Answers) -> Vec<Row> {
    let mut rows: Vec<Row> = quiz::offers(f, here).into_iter().map(|(pick, state)| Row { needs_shader_mod: false, on: state.goes() && a.ticked(pick), pick, state }).collect();
    let shown = {
        let going: Vec<&Pick> = rows.iter().filter(|r| r.on && a.wants(r.pick.wish)).map(|r| r.pick).collect();
        quiz::shaders_shown(here, &going)
    };
    for r in rows.iter_mut().filter(|r| r.pick.kind == crate::game::model::Kind::Shader) {
        r.needs_shader_mod = !shown;
        r.on &= shown;
    }
    rows
}

/// How high the button in the bar at the page's foot is: the words beside it stand in its middle.
const BAR: f32 = 36.0;

/// A bar at the page's foot that stays there however far the page is scrolled, as the settings' «Сохранить»; as
/// wide as the page above it (`width` at most).
fn bottom_bar(ui: &mut egui::Ui, id: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::new().inner_margin(egui::Margin { left: 0, right: 0, top: 8, bottom: 0 });
    egui::Panel::bottom(id.to_string()).frame(frame).show_separator_line(false).show(ui, |ui| {
        // A panel stretches what is in it to its whole width: the bar goes into a part of it as wide as the page.
        let w = ui.available_width().min(width);
        ui.allocate_ui_with_layout(vec2(w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            egui::Frame::new()
                .fill(ui.visuals().faint_bg_color)
                .stroke(Stroke::new(1.0, ACCENT.gamma_multiply(0.6)))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    add(ui);
                });
        });
    });
}

/// A choice on the page: all of it is pressed (Space and Enter too), a round mark for one of several (`radio`) or a
/// tick box, its title with a pill, its lines; links under it, each a stop of its own. For a screen reader a radio
/// button or a tick box named by the title, its lines the description. True when pressed.
#[allow(clippy::too_many_arguments)]
fn choice(ui: &mut egui::Ui, salt: &str, radio: bool, on: bool, title: &str, pill_text: Option<&str>, lines: &[String], links: &[(String, &'static str)]) -> bool {
    let scope = ui.scope_builder(egui::UiBuilder::new().id_salt(("quiz-choice", salt)).sense(Sense::click()), |ui| {
        let glow = ui.ctx().animate_bool_with_time(ui.scope_id().with("glow"), ui.response().hovered(), anim(0.12));
        let v = ui.visuals();
        let fill = if on { chosen_fill(v) } else { mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, glow * 0.8) };
        let line = if on { soft(ACCENT, 0.8) } else if contrast() { v.widgets.inactive.bg_stroke.color } else { mix(v.widgets.inactive.weak_bg_fill, soft(ACCENT, 0.6), glow) };
        egui::Frame::new().fill(fill).stroke(Stroke::new(if on { 1.5 } else { 1.0 }, line)).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                mark(ui, radio, on);
                ui.add(egui::Label::new(RichText::new(title).strong().size(16.0)).selectable(false));
                if let Some(text) = pill_text {
                    pill(ui, text, ACCENT.gamma_multiply(0.25), ui.visuals().strong_text_color());
                }
            });
            for l in lines {
                ui.add(egui::Label::new(RichText::new(l).weak()).wrap().selectable(false));
            }
            if !links.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    for (label, url) in links {
                        if ui.link(label.as_str()).tip(*url).clicked() {
                            crate::os::open(url);
                        }
                    }
                });
            }
        });
    });
    ui.add_space(6.0);
    let resp = scope.response.on_hover_cursor(egui::CursorIcon::PointingHand);
    resp.widget_info(|| WidgetInfo::selected(if radio { Role::RadioButton } else { Role::CheckBox }, true, on, title));
    if !lines.is_empty() {
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(lines.join(" ")));
    }
    resp.clicked()
}

/// A round mark (one of several) or a tick box, painted: the whole card is the widget.
fn mark(ui: &mut egui::Ui, radio: bool, on: bool) {
    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
    let v = ui.visuals();
    let edge = if on { ACCENT } else { v.widgets.inactive.fg_stroke.color };
    if radio {
        ui.painter().circle_stroke(r.center(), 8.0, Stroke::new(1.5, edge));
        if on {
            ui.painter().circle_filled(r.center(), 4.5, ACCENT);
        }
    } else {
        ui.painter().rect(r.shrink(1.0), 4.0, if on { ACCENT } else { Color32::TRANSPARENT }, Stroke::new(1.5, edge), egui::StrokeKind::Inside);
        if on {
            icons::paint(ui.painter(), r.shrink(3.0), Icon::Check, Color32::WHITE);
        }
    }
}

/// One loader's card: what it is, in facts, with the live numbers when they came, and its sites. True when picked.
fn loader_card(ui: &mut egui::Ui, l: &'static str, on: bool, facts: Option<&Facts>) -> bool {
    let n = |loader: &str, v: &str| facts.and_then(|f| f.of(loader, v)).map(grouped);
    let mc = facts.map_or("", |f| f.mc.as_str());
    let count = |loader: &str| {
        let most = facts.is_some_and(|f| ["neoforge", "quilt", "forge", "fabric"].iter().filter(|x| **x != loader).all(|x| f.of(x, "") <= f.of(loader, "")));
        n(loader, "").map(|c| if most { t!("quiz-count-most", mc = mc, count = c) } else { t!("quiz-count", mc = mc, count = c) })
    };
    let mut lines: Vec<String> = count(l).into_iter().collect();
    let links: Vec<(String, &'static str)> = match l {
        "fabric" => {
            lines.extend([t!("quiz-fabric-first"), t!("quiz-fabric-modivi")]);
            vec![(t!("quiz-site", site = "fabricmc.net"), FABRIC_SITE), (t!("quiz-fabric-guide"), FABRIC_PLAYERS)]
        }
        "neoforge" => {
            lines.extend(n("neoforge", "1.21.1").map(|c| t!("quiz-neoforge-old", count = c)));
            lines.extend([t!("quiz-neoforge-big"), t!("quiz-neoforge-how")]);
            vec![(t!("quiz-site", site = "neoforged.net"), NEOFORGE_SITE)]
        }
        "quilt" => {
            lines.push(t!("quiz-quilt"));
            vec![(t!("quiz-site", site = "quiltmc.org"), QUILT_SITE)]
        }
        _ => {
            lines.push(t!("quiz-forge"));
            lines.extend(n("forge", "1.20.1").map(|c| t!("quiz-forge-old", count = c)));
            vec![(t!("quiz-site", site = "minecraftforge.net"), FORGE_SITE)]
        }
    };
    let recommended = (l == "fabric").then(|| t!("quiz-recommended"));
    choice(ui, l, true, on, loader_name(l), recommended.as_deref(), &lines, &links)
}

/// The two questions of the second step, each answer a card with a tick; under an answer with a set, what does its
/// jobs in the game already (`already`).
fn questions(ui: &mut egui::Ui, a: &Answers, already: &dyn Fn(Wish) -> Option<String>, act: &mut Act) {
    let ask = |ui: &mut egui::Ui, title: String, hint_text: String| {
        let words = ui.label(RichText::new(title).size(18.0).strong());
        as_heading(&words, 2);
        hint(ui, &hint_text);
        ui.add_space(6.0);
    };
    ask(ui, t!("quiz-with"), t!("quiz-with.hint"));
    for (k, w, on, title, text) in [(Ask::Host, Some(Wish::Host), a.host, t!("quiz-host"), t!("quiz-host.text")), (Ask::Server, None, a.server, t!("quiz-server"), t!("quiz-server.text"))] {
        let lines: Vec<String> = [Some(text), w.and_then(already)].into_iter().flatten().collect();
        if choice(ui, &title, false, on, &title, None, &lines, &[]) {
            act.wish = Some(k);
        }
    }
    ui.add_space(10.0);
    ask(ui, t!("quiz-what"), t!("quiz-what.hint"));
    for (k, w, on, title, text) in [
        (Ask::Faster, Some(Wish::Faster), a.faster, t!("quiz-faster"), t!("quiz-faster.text")),
        (Ask::Prettier, Some(Wish::Prettier), a.prettier, t!("quiz-prettier"), t!("quiz-prettier.text")),
        (Ask::Handier, Some(Wish::Handier), a.handier, t!("quiz-handier"), t!("quiz-handier.text")),
        (Ask::New, None, a.new, t!("quiz-new"), t!("quiz-new.text")),
    ] {
        let lines: Vec<String> = [Some(text), w.and_then(already)].into_iter().flatten().collect();
        if choice(ui, &title, false, on, &title, None, &lines, &[]) {
            act.wish = Some(k);
        }
    }
}

/// «Что поставлю»: a fold for each wish with a set, its line the names of what goes in; under it each mod with a
/// tick, what it does, who needs it; then the wishes without a set. Fabric API, when it goes in, under all of them.
fn list_of(ui: &mut egui::Ui, f: &Found, rows: &[Row], a: &Answers, api: bool, act: &mut Act) {
    let loader = f.game.loader.as_str();
    let mut any = false;
    for w in SETS.iter().copied().filter(|w| a.wants(*w)) {
        any = true;
        let group: Vec<&Row> = rows.iter().filter(|r| r.pick.wish == w).collect();
        let names: Vec<&str> = group.iter().filter(|r| r.on).map(|r| r.pick.title).collect();
        // Open at first, each mod with its picture and what it does; folded, its line names them.
        let salt = ("quiz-group", w as u8);
        // Whether it is open, from its state of the frame before: egui keeps it under the header's own id.
        let key = ui.make_persistent_id(salt);
        let open = ui.data(|d| d.get_temp::<egui::Id>(key)).and_then(|id| egui::collapsing_header::CollapsingState::load(ui.ctx(), id)).is_none_or(|s| s.is_open());
        let head = if names.is_empty() {
            t!("quiz-group-none", wish = wish_name(w))
        } else if open {
            t!("quiz-group-open", wish = wish_name(w), n = names.len(), all = group.len())
        } else {
            t!("quiz-group", wish = wish_name(w), n = names.len(), all = group.len(), names = names.join(&t!("common-list-sep")))
        };
        let fold = egui::CollapsingHeader::new(RichText::new(head).strong()).id_salt(salt).default_open(true).show(ui, |ui| {
            for r in &group {
                mod_row(ui, r, f, a, act);
            }
            if group.is_empty() || group.iter().all(|r| r.state == State::NotOut) {
                hint(ui, &t!("quiz-none-out", loader = loader_name(loader), mc = f.game.mc.as_str()));
                if w == Wish::Faster && ui.link(t!("quiz-speed-page")).clicked() {
                    act.go = Some(Go::Speed);
                }
            }
        });
        ui.data_mut(|d| d.insert_temp(key, fold.header_response.id));
    }
    if a.server {
        any = true;
        ui.add_space(4.0);
        point(ui, BLUE, RichText::new(t!("quiz-server")).strong());
        ui.add(egui::Label::new(RichText::new(t!("quiz-server-about")).weak()).wrap());
    }
    if a.new {
        any = true;
        ui.add_space(4.0);
        point(ui, BLUE, RichText::new(t!("quiz-new")).strong());
        ui.add(egui::Label::new(RichText::new(t!("quiz-new-about")).weak()).wrap());
        if ui.link(t!("quiz-new-find")).clicked() {
            act.go = Some(Go::Catalog);
        }
    }
    if api {
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(t!("quiz-api")).small().weak()).wrap());
    }
    if !any {
        hint(ui, &t!("quiz-nothing-asked"));
    }
}

/// One mod of a set: its tick (only when it can go in), its version or why it does not go, what it does, who needs
/// it, and what a server changes for it.
fn mod_row(ui: &mut egui::Ui, r: &Row, f: &Found, a: &Answers, act: &mut Act) {
    let p = r.pick;
    let goes = r.state.goes() && !r.needs_shader_mod;
    let face = f.face(p, if let State::Out(v) = &r.state { tag(&v.channel) } else { "" });
    let why = match &r.state {
        State::Off(_) => Some(t!("quiz-is-off")),
        State::Taken(by) => Some(t!("quiz-taken", name = by.as_str())),
        State::Refused(by) => Some(t!("quiz-refused", name = by.as_str())),
        State::NotOut => Some(t!("quiz-not-out", mc = f.game.mc.as_str())),
        State::Unasked => Some(t!("quiz-unasked")),
        State::Out(_) if r.needs_shader_mod => Some(t!("quiz-needs-shaders")),
        State::Out(_) => None,
    };
    let who = match p.who {
        Who::Host => Some((t!("quiz-who-host"), t!("quiz-who-host.tip"))),
        Who::Everyone => Some((t!("quiz-who-all"), t!("quiz-who-all.tip"))),
        Who::Mine => None,
    };
    let server = if a.server { p.on_servers() } else { None };
    let small = |ui: &mut egui::Ui, text: RichText| ui.add(egui::Label::new(text.small()).wrap().selectable(false));
    ui.add_space(4.0);
    egui::Sides::new().shrink_left().show(
        ui,
        |ui| {
            // The whole row is the tick, as the answers' cards are: the name is what one clicks first.
            let sense = if goes { Sense::click() } else { Sense::hover() };
            let row = ui.scope_builder(egui::UiBuilder::new().id_salt(("quiz-mod", p.project)).sense(sense), |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.add_space(9.0); // the tick level with the middle of the picture
                        ui.add_enabled_ui(goes, |ui| mark(ui, false, r.on));
                    });
                    mod_face(ui, &face, 36.0, |ui| {
                        if let Some(why) = &why {
                            small(ui, RichText::new(why).color(ORANGE));
                        }
                        if let Some((text, tip)) = &who {
                            ui.horizontal(|ui| {
                                pill(ui, text, BLUE.gamma_multiply(0.22), ui.visuals().strong_text_color());
                                small(ui, RichText::new(tip).weak());
                            });
                        }
                        if let Some(note) = &server {
                            small(ui, RichText::new(note).weak());
                        }
                    });
                });
            });
            let resp = if goes { row.response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { row.response };
            resp.widget_info(|| WidgetInfo::selected(Role::CheckBox, goes, r.on, p.title));
            let about: Vec<&str> = [Some(face.job.as_str()), why.as_deref()].into_iter().flatten().collect();
            resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(about.join(" ")));
            if resp.clicked() {
                act.tick = Some((p, !r.on));
            }
        },
        |ui| {
            let more = ui.button(t!("common-more")).tip(t!("quiz-about-mod", name = p.title));
            crate::ui::choice_name(&more, p.title, &t!("common-more"));
            if more.clicked() {
                act.page = Some(p);
            }
        },
    );
}

/// NeoForge or Forge picked for a first start: what to do on its site first. Modivi sees it once it is in.
fn first_by_hand(ui: &mut egui::Ui, loader: &str) {
    tinted(ui, BLUE, |ui| {
        ui.label(RichText::new(t!("quiz-bar-first", loader = loader_name(loader))).strong());
        ui.add(egui::Label::new(t!("quiz-by-hand", loader = loader_name(loader))).wrap());
    });
    ui.add_space(6.0);
}

/// «Когда моды встанут»: where to go on from here.
fn after(ui: &mut egui::Ui, act: &mut Act) {
    ui.add_space(12.0);
    let head = ui.label(RichText::new(t!("quiz-after")).size(16.0).strong());
    as_heading(&head, 3);
    ui.add_space(2.0);
    ui.horizontal_wrapped(|ui| {
        if ui.add(Button::new((icons::atom(Icon::Search, 14.0), t!("quiz-after.catalog")))).clicked() {
            act.go = Some(Go::Catalog);
        }
        if ui.add(Button::new((icons::atom(Icon::Share, 14.0), t!("quiz-after.share")))).clicked() {
            act.go = Some(Go::Share);
        }
        if ui.add(Button::new((icons::atom(Icon::Friends, 14.0), t!("quiz-after.server")))).clicked() {
            act.go = Some(Go::Server);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::model::{Remote, Report};
    use eframe::egui::accesskit::{Action, ActionRequest, Node, Toggled, TreeId, TreeUpdate};

    /// The batch of a first start is for the new installation only while the game shown has no loader.
    #[test]
    fn first_start_batch() {
        let q = Quiz { pending: Some(crate::launcher::starter::target("fabric", "26.3", "0.20.1")), ..Default::default() };
        let fixes = vec![Fix::Loader { version: "0.20.1".into(), mc: "26.3".into() }];
        let plain = Profile { id: "26.3".into(), mc: "26.3".into(), ..Default::default() };
        assert_eq!(q.batch(&plain, &fixes).map(|p| p.id), Some("fabric-loader-0.20.1-26.3".to_string()));
        let fabric = Profile { loader: "fabric".into(), ..plain.clone() };
        assert_eq!(q.batch(&fabric, &fixes), None, "a loader update keeps its own game");
        assert_eq!(q.batch(&plain, &[Fix::Loader { version: "0.19.0".into(), mc: "26.3".into() }]), None);
    }

    /// Everything of the sets for `game`'s loader out for it: what Modrinth would say, without asking it.
    fn found(game: Profile, new: bool) -> Found {
        let remote = |id: &str| Remote { project: id.into(), file: format!("{id}.jar"), version: "1.0".into(), channel: "release".into(), ..Default::default() };
        let out = quiz::PICKS.iter().filter(|p| p.fits(&game, None)).map(|p| (p.project, Some(remote(p.project)))).collect();
        let api = matches!(game.loader.as_str(), "fabric" | "quilt").then(|| remote(crate::net::modrinth::FABRIC_API));
        Found { game, new, api, out, error: None, icons: Default::default(), mac: None }
    }

    /// The page by the keyboard and a screen reader. A game with a loader: each answer a tick box named by its title,
    /// «Поставить N модов» named with its number, nothing unnamed; a tick by the reader's click. A first start: the
    /// loaders are radio buttons, Fabric picked; «Дальше» goes on, and «Назад» (Alt+←) from the second step comes back
    /// to the first, not off the page. Nothing is asked of the internet: what it would say is put in first.
    #[test]
    fn the_page_by_keyboard_and_reader() {
        crate::i18n::set("ru");
        let root = crate::testkit::temp("quiz-page");
        std::fs::create_dir_all(root.join("modivi")).unwrap();
        std::fs::write(root.join("modivi/settings.json"), r#"{"game":"-","tour":1,"update_auto":false,"news_seen":"99.0","access":{"welcomed":true}}"#).unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut sodium = crate::testkit::item("mods/sodium.jar", crate::testkit::fabric("sodium", "0.8"));
        sodium.local.name = "Sodium".into();
        app.report = Some(Report { profile: crate::testkit::fabric_game(), items: vec![sodium], online: Some(String::new()), ..Default::default() });
        let key = app.quiz_key(false, "fabric");
        app.quiz.found = Some((key, Ok(found(crate::testkit::fabric_game(), false))));
        ctx.enable_accesskit();
        let mut frame = eframe::Frame::_new_kittest();
        let mut time = 0.0;
        let mut draw = |app: &mut App, events: Vec<egui::Event>| -> TreeUpdate {
            time += 0.1;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1707.0, 996.0));
            let input = egui::RawInput { time: Some(time), screen_rect: Some(screen), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let named = |n: &Node| n.label().is_some_and(|l| !l.trim().is_empty()) || !n.labelled_by().is_empty() || (n.role() == Role::Label && n.value().is_some());
        let unnamed = |t: &TreeUpdate| t.nodes.iter().filter(|(_, n)| n.supports_action(Action::Focus) && !named(n)).map(|(_, n)| format!("{:?} at {:?}", n.role(), n.bounds())).collect::<Vec<_>>();
        let find = |t: &TreeUpdate, role: Role, name: &str| t.nodes.iter().find(|(_, n)| n.role() == role && n.label() == Some(name)).map(|(id, n)| (*id, n.toggled()));
        let click = |id| egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None });

        app.open_quiz(false);
        for _ in 0..3 {
            draw(&mut app, Vec::new());
        }
        let page = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&page), Vec::<String>::new(), "the second step");
        assert!(page.nodes.iter().any(|(_, n)| n.role() == Role::Heading && n.label() == Some("Подобрать моды")));
        let faster = find(&page, Role::CheckBox, "Быстрее").expect("«Быстрее» is a tick box");
        assert_eq!(faster.1, Some(Toggled::True), "ticked at first");
        // Lithium, FerriteCore and Mod Menu (Sodium is here), and Fabric API.
        assert!(find(&page, Role::Button, "Поставить 4 мода").is_some(), "the button says how many");
        let bar = t!("quiz-bar", n = 4, loader = "Fabric", mc = app.report.as_ref().unwrap().profile.mc.as_str());
        assert!(crate::testkit::level(&page, &bar, "Поставить 4 мода"), "the words are in the button's middle");
        let handier = find(&page, Role::CheckBox, "Удобнее").unwrap().0;
        draw(&mut app, vec![click(handier)]);
        draw(&mut app, Vec::new());
        assert!(app.quiz.answers.as_ref().unwrap().handier, "ticked by the reader's click");
        let page = draw(&mut app, Vec::new());
        assert!(find(&page, Role::Button, "Поставить 11 модов").is_some(), "seven more for «Удобнее»");

        // Each mod is a row: a tick box named by the mod, ticked by a click on the row; «Подробнее» opens its page,
        // and «Назад» there comes back here. A group folded names its mods in its line.
        let lithium = find(&page, Role::CheckBox, "Lithium").expect("a mod's row is a tick box");
        assert_eq!(lithium.1, Some(Toggled::True));
        assert_eq!(find(&page, Role::CheckBox, "Sodium").map(|s| s.1), Some(Some(Toggled::False)), "here already: not ticked");
        draw(&mut app, vec![click(lithium.0)]);
        draw(&mut app, Vec::new());
        assert!(!app.quiz.answers.as_ref().unwrap().ticked(quiz::PICKS.iter().find(|p| p.title == "Lithium").unwrap()));
        let page = draw(&mut app, Vec::new());
        let more = page.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some("Lithium: Подробнее")).expect("«Подробнее»").0;
        draw(&mut app, vec![click(more)]);
        let shown = app.page.shown.as_ref().expect("its page");
        assert!(!shown.project.is_empty() && shown.back == Tab::Quiz, "{}", shown.project);
        app.close_page();
        assert!(app.tab == Tab::Quiz && app.page.shown.is_none());
        let page = draw(&mut app, Vec::new());
        let faster = page.nodes.iter().find(|(_, n)| n.label().is_some_and(|l| l.starts_with("Быстрее: 2 из 4"))).expect("the group's line").0;
        draw(&mut app, vec![click(faster)]);
        draw(&mut app, Vec::new());
        let page = draw(&mut app, Vec::new());
        assert!(page.nodes.iter().any(|(_, n)| n.label() == Some("Быстрее: 2 из 4 — FerriteCore, Mod Menu")), "folded: its mods named");
        // «Поставить N модов» asks first, in a game with mods too: the same mods as rows, and Fabric API with them.
        let button = |n: &Node| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Поставить "));
        let (install, label) = page.nodes.iter().find(|(_, n)| button(n)).map(|(id, n)| (*id, n.label().unwrap_or_default().to_string())).expect("«Поставить N модов»");
        let n: usize = label.split(' ').nth(1).and_then(|n| n.parse().ok()).expect("a number");
        draw(&mut app, vec![click(install)]);
        let ask = app.ask.open.take().expect("a question first");
        assert!(matches!(ask.from, crate::screens::dialogs::Asker::Quiz));
        assert!(app.quiz_answers().ask, "no answer yet");
        assert_eq!(ask.faces.len(), n, "{}", ask.title);
        assert!(ask.title.starts_with(&format!("Поставить {n} ")) && ask.title.ends_with('?'), "{}", ask.title);
        assert!(ask.faces.iter().any(|(_, f)| f.title == "Fabric API") && ask.faces.iter().any(|(_, f)| f.title == "Mod Menu"));

        // A first start: the official launcher's game shown has no loader (a Fabric version is there too, so the
        // first page has no card of its own; the launcher's own files are not asked about).
        let plain = Profile { id: "26.3".into(), mc: "26.3".into(), ..Default::default() };
        (app.profiles, app.sel) = (vec![crate::testkit::fabric_game(), plain.clone()], 1);
        app.report = Some(Report { profile: plain, online: Some(String::new()), ..Default::default() });
        app.quiz.facts = Some(Ok(Facts { mc: "26.3".into(), counts: vec![("fabric", "", 10_557), ("neoforge", "", 5_933), ("quilt", "", 2_941), ("forge", "", 2_892)] }));
        app.quiz.facts_asked = Some("26.3".into());
        app.tab = Tab::More;
        app.open_quiz(false);
        draw(&mut app, Vec::new());
        let step1 = draw(&mut app, Vec::new());
        assert_eq!(unnamed(&step1), Vec::<String>::new(), "the first step");
        assert_eq!(find(&step1, Role::RadioButton, "Fabric").map(|f| f.1), Some(Some(Toggled::True)));
        let neo = find(&step1, Role::RadioButton, "NeoForge").expect("NeoForge is a radio button");
        assert!(find(&step1, Role::RadioButton, "Quilt").is_none(), "Quilt is under the fold");
        draw(&mut app, vec![click(neo.0)]);
        assert_eq!(app.quiz.answers.as_ref().unwrap().loader, "neoforge");
        let key = app.quiz_key(true, "neoforge");
        app.quiz.found = Some((key, Ok(found(Profile { mc: "26.3".into(), loader: "neoforge".into(), ..Default::default() }, true))));
        let step1 = draw(&mut app, Vec::new());
        draw(&mut app, vec![click(find(&step1, Role::Button, "Дальше").unwrap().0)]);
        draw(&mut app, Vec::new());
        let step2 = draw(&mut app, Vec::new());
        assert!(app.quiz.wishes && find(&step2, Role::Button, "Сайт NeoForge").is_some(), "NeoForge: its site in place of «Поставить»");
        assert_eq!(unnamed(&step2), Vec::<String>::new(), "the second step of a first start");
        let back = egui::Event::Key { key: egui::Key::ArrowLeft, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::ALT };
        draw(&mut app, vec![back]);
        draw(&mut app, Vec::new());
        assert!(app.tab == Tab::Quiz && !app.quiz.wishes, "«Назад» from the second step: the first one");

        // What is asked is for the version shown: another one is asked anew. A loader not out for it goes to another
        // game, and the list says so.
        let said = |t: &TreeUpdate, text: &str| t.nodes.iter().any(|(_, n)| n.label() == Some(text) || n.value() == Some(text));
        let other = t!("quiz-other-game", loader = "Fabric", shown = "26.3", mc = "26.2");
        app.quiz_answers().loader = "fabric".into();
        let key = app.quiz_key(true, "fabric");
        assert!(key.contains("|26.3|"), "{key}");
        for (mc, told) in [("26.3", false), ("26.2", true)] {
            app.quiz.found = Some((key.clone(), Ok(found(crate::launcher::starter::target("fabric", mc, "0.20.1"), true))));
            app.quiz.wishes = true;
            draw(&mut app, Vec::new());
            assert_eq!(said(&draw(&mut app, Vec::new()), &other), told, "{mc}");
        }

        // «Поставить» on a mod in this game: the loader first, and why; no task that cannot go through.
        app.tab = Tab::Catalog;
        let mut fixes = Vec::new();
        app.install_checked("demo".into(), crate::game::model::Kind::Mod, "Demo".into(), None, &mut fixes);
        assert!(fixes.is_empty() && app.ask.open.is_none() && app.tab == Tab::Quiz && !app.quiz.wishes);
        draw(&mut app, Vec::new());
        let why = t!("quiz-mod-first", name = "Demo");
        assert!(said(&draw(&mut app, Vec::new()), &why));
        app.open_quiz(false);
        draw(&mut app, Vec::new());
        assert!(!said(&draw(&mut app, Vec::new()), &why), "opened by itself: no mod to tell of");
        let _ = std::fs::remove_dir_all(&root);
    }
}
