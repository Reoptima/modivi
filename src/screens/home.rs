//! The first page with its problems, worlds and helpers. «Ещё» is `more.rs`, the lists are `lists.rs`, the crashes
//! `crashes.rs`, a mod's page `mod_page.rs`, the catalog `catalog.rs`, the new game version `upgrade.rs`.

use super::lists::{self, Show, Sort, View, Way, bulk_bar, intro, list, visible_items};
use crate::apply::Fix;
use crate::game::causes::{self, Card};
use crate::game::crash;
use crate::game::ahead::{Ups, called};
use crate::game::model::{Issue, Item, Level, Report, Site};
use crate::screens::incoming::For;
use crate::ui::find_box;
use crate::ui::*;
use crate::{App, Tab, again_button, game::changes, in_tab, on_page, os::open, safe_update};
use eframe::egui::{self, Align, Align2, Button, Color32, Layout, RichText, vec2};
use std::collections::HashMap;

/// What the first page keeps between frames: each world's mods the game would not load (as of report `scans` .0),
/// the newest change and when it was read, the problems before a batch of changes (to see which it fixed), and the
/// ones just fixed, whose cards fold away (since when). A problem: by what it is known (`Card::key`), and its words.
#[derive(Default)]
pub(crate) struct Home {
    pub(crate) replacement: Option<Box<super::replacement::Outcome>>,
    pub(crate) lacking: (u64, HashMap<String, Vec<String>>),
    pub(crate) last: Option<(changes::Batch, f64)>,
    pub(crate) fixing: Option<Vec<(String, String)>>,
    pub(crate) faded: Vec<(String, f64)>,
    pub(crate) notes: super::notes::Notes,
}

/// Two mods that clash, and an earlier version of one mends it, or may (Modrinth has not answered yet): chosen on its
/// own card, no mod goes for it unasked.
fn clash(i: &Issue) -> bool {
    i.off && i.clash().is_some()
}

/// What «Исправить всё» passes: the fixes of the problems, each once, but those a pinned version holds back and those in
/// the queue already. None when none of them mends: what is left only switches mods off, and that is pressed on its
/// own card, never unasked by this button (a single fix is done without a question).
pub(crate) fn fix_all(r: &crate::game::model::Report, queued: &[Fix]) -> Option<Vec<Fix>> {
    let mut all: Vec<Fix> = Vec::new();
    let waits = |i: &Issue| clash(i) || i.clash().is_some() && r.online.is_none();
    for i in r.issues.iter().filter(|i| i.level != Level::Info && !waits(i)) {
        if let Some((_, f)) = &i.fix
            && !crate::game::care::held_back(r, f)
            && !queued.contains(f)
            && !all.contains(f)
        {
            all.push(f.clone());
        }
    }
    let off = |f: &Fix| r.issues.iter().any(|i| i.off && i.fix.as_ref().is_some_and(|(_, g)| g == f));
    all.iter().any(|f| !off(f)).then_some(all)
}

/// A world on the first page, as far as the page needs it.
struct WorldCard {
    world: crate::world::mods::World,
    lacking: Vec<String>, // mods it needs that the game would not load now
    plain: bool,          // played with mods, and the game shown has no loader
}

impl App {
    /// The first page, «Моя игра»: whether one can play (with the big button), what to do, the worlds, and the
    /// last change with a way back.
    pub(crate) fn home(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        let Some(r) = self.report.as_ref() else { return };
        page_width(ui, HOME_MAX);
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        // Everything the page needs from the report first: the buttons below change `self`.
        let issues: Vec<Issue> = r.issues.iter().filter(|i| i.level != Level::Info).cloned().collect();
        let problems: Vec<Card> = causes::cards(r, &issues);
        let said: Vec<Said> = problems.iter().map(|c| Said::of(r, c)).collect();
        let errors = problems.iter().filter(|c| c.level() == Level::Error).count();
        let ups = r.ups(|_| true);
        let ups = (ups.all() > 0).then(|| UpCard::of(r, ups, |_| true, self.ask.precheck));
        let recent = r.crashes.iter().find(|g| g.on_home()).map(crash::Group::newest);
        let startup = recent.filter(|c| c.source == crash::Source::Startup);
        let failed_start = startup.is_some();
        let fresh = recent.map(|c| crash::when(&c.time));
        // «Исправить всё» is there for what Modivi mends; a button that only switches a mod off is no reason for it (it
        // comes unticked in its question).
        let mends = problems.iter().flat_map(|c| &c.of).any(|i| i.fix.is_some() && !i.off);
        if self.home.lacking.0 != self.scans {
            self.home.lacking = (self.scans, crate::world::mods::lacking_by_world(r));
        }
        let worlds: Vec<WorldCard> = r.worlds.iter().take(4).map(|w| WorldCard { world: w.clone(), lacking: self.home.lacking.1.get(&w.name).cloned().unwrap_or_default(), plain: r.profile.plain() && !w.mods.is_empty() }).collect();
        // What is in the queue already: its button is not pressed twice.
        let queued = self.queue.queued(&self.root);
        let is_queued = |f: &Fix| queued.contains(f);
        let fix_all = fix_all(r, &queued);
        // A card for the first steps (`starter.rs`) has the page's one green button; «Играть» steps back then.
        let steps = self.starter_steps().is_some();
        let speed = !steps && crate::game::speed::worth_it(r);
        // The parts of the page come in one after another when it opens.
        let (base, mut k) = (ui.opacity(), 0);
        arrive(ui, base, &mut k);

        // How things are: one headline, one sentence, and the main button.
        let crashed = errors == 0 && fresh.is_some();
        let missing = self.no_game();
        let uncertain = missing || r.profile.unconfirmed;
        // Said as it is: every problem has a button that mends it; some only switch a mod off; some have none.
        let how = if problems.iter().flat_map(|c| &c.of).any(|i| i.fix.is_none() || clash(i)) {
            "some"
        } else if problems.iter().flat_map(|c| &c.of).any(|i| i.off) {
            "off"
        } else {
            "all"
        };
        let (color, title, text) = if errors > 0 {
            // The only problem says it itself, when its card has its own buttons.
            let summary = match problems.iter().map(Card::one).collect::<Vec<_>>().as_slice() {
                [Some(one)] if super::replacement::minecraft(one).is_some() => t!("pages-mismatch"),
                [Some(one)] if clash(one) => t!("pages-clash"),
                _ => t!("pages-state-errors-text", n = problems.len(), how = how),
            };
            (RED, t!("pages-state-errors"), summary)
        } else if let Some(c) = startup {
            let detail = c.resolution.first().cloned().unwrap_or_else(|| t!("pages-crashes-new-startup"));
            (RED, t!("pages-crash-startup", n = 1), detail)
        } else if crashed {
            (RED, t!("pages-state-crashed"), t!("pages-state-crashed-text"))
        } else if missing {
            (ORANGE, t!("pages-state-missing"), t!("pages-state-missing-text"))
        } else if r.profile.unconfirmed {
            (ORANGE, t!("games-title"), t!("scan-choose-game"))
        } else if !problems.is_empty() {
            (ORANGE, t!("pages-state-warns"), t!("pages-state-warns-text", how = how))
        } else if r.profile.plain() && r.items.iter().any(|it| it.kind == crate::game::model::Kind::Mod && it.enabled) {
            (GREEN, t!("pages-state-ok"), t!("pages-state-ok-plain"))
        } else if r.items.iter().any(|it| it.kind == crate::game::model::Kind::Mod && it.enabled && r.profile.untold(&it.local)) {
            (GREEN, t!("pages-state-ok"), t!("pages-state-ok-old"))
        } else {
            (GREEN, t!("pages-state-ok"), t!("pages-state-ok-text"))
        };
        let color = glide(&ctx, egui::Id::unique("home-color"), color, 0.6);
        let featured = problems.iter().position(|c| c.one().is_some_and(|issue| issue.off && super::replacement::subject(issue, &r.items).is_some()));
        let mut go = None;
        let hero = egui::Frame::new()
            .fill(color.gamma_multiply(0.1))
            .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.45)))
            .corner_radius(18.0)
            .inner_margin(egui::Margin::symmetric(22, 18))
            .show(ui, |ui| {
                // Laid out by hand: the words first, then the circle and the buttons are centred on their height.
                // In a plain row egui centres each piece on the row as tall as it was when that piece came, so
                // the circle sat high and the words began from its middle.
                let full = ui.available_rect_before_wrap();
                // The buttons' column gives way in a narrow window, so the words keep room for a line.
                let (mark, side, gap) = (66.0, (full.width() * 0.34).clamp(170.0, 230.0), 20.0);
                // Too narrow even so (big text on a small screen): the buttons go under the words.
                let stacked = full.width() - mark - gap - side - gap < 260.0;
                let words_right = if stacked { full.right() } else { full.right() - side - gap };
                let words_rect = egui::Rect::from_min_max(egui::pos2(full.left() + mark + gap, full.top()), egui::pos2(words_right, full.bottom()));
                let mut words = ui.new_child(egui::UiBuilder::new().id_salt("hero-words").max_rect(words_rect).layout(Layout::top_down(Align::Min)));
                words.add(egui::Label::new(RichText::new(title).size(26.0).strong().color(color)).wrap());
                words.add(egui::Label::new(text).wrap());
                words.add_space(6.0);
                self.game_picker(&mut words);
                let two = crashed || mends; // a main button and «Всё равно играть» under it
                let side_h = if two { 52.0 + ui.spacing().item_spacing.y + 36.0 } else if steps { 40.0 } else { 58.0 };
                let said = words.min_rect().height();
                let (row, side_rect) = if stacked {
                    let width = (full.right() - words_rect.left()).min(side.max(230.0));
                    let top = full.top() + said + 10.0;
                    (said + 10.0 + side_h, egui::Rect::from_min_size(egui::pos2(words_rect.left(), top), vec2(width, side_h)))
                } else {
                    let row = said.max(side_h).max(mark);
                    (row, egui::Rect::from_min_size(egui::pos2(full.right() - side, full.top() + row / 2.0 - side_h / 2.0), vec2(side, side_h)))
                };
                let side = side_rect.width();
                let middle = full.top() + if stacked { said.max(mark) / 2.0 } else { row / 2.0 };
                // The game shown, so another game with nothing to fix is not taken for one just fixed.
                let game = egui::Id::unique(("home-sparkles", &self.root, self.profile().map(|p| p.id.as_str())));
                state_mark(ui, egui::pos2(full.left() + mark / 2.0, middle), color, problems.len(), if crashed { Some(Icon::Bolt) } else { uncertain.then_some(Icon::Help) }, game);
                let mut buttons = ui.new_child(egui::UiBuilder::new().id_salt("hero-buttons").max_rect(side_rect).layout(Layout::top_down(Align::Center)));
                let big = |text: String| crate::ui::filled(Button::new(RichText::new(text).size(19.0).strong().color(Color32::WHITE)), ACCENT).min_size(vec2(side, 52.0)).corner_radius(12.0);
                if crashed {
                    if buttons.add(big(t!("pages-home-crash-look"))).clicked() {
                        self.tab = Tab::Crashes;
                    }
                    self.play_button(&mut buttons, vec2(side, 36.0), t!("pages-home-play-anyway"), false);
                } else if two {
                    let b = buttons.add_enabled(fix_all.is_some(), big(if problems.len() == 1 { t!("pages-home-fix-one") } else { t!("pages-home-fix-all") })).tip(t!("pages-home-fix-all.tip")).on_disabled_hover_text(t!("pages-fix-wait"));
                    if b.clicked() {
                        fixes.extend(fix_all.iter().flatten().cloned());
                    }
                    self.play_button(&mut buttons, vec2(side, 36.0), t!("pages-home-play-anyway"), false);
                } else {
                    // While a card for the first steps shows, «Играть» is the quiet one: the card's button leads.
                    let label = if errors > 0 { t!("pages-home-play-anyway") } else { t!("pages-home-play") };
                    self.play_button(&mut buttons, vec2(side, if steps { 40.0 } else { 48.0 }), label, !steps && errors == 0);
                }
                ui.allocate_rect(egui::Rect::from_min_size(full.min, vec2(full.width(), row)), egui::Sense::hover());
                if let Some(issue) = featured.and_then(|n| problems[n].one())
                    && let Some(r) = &self.report
                    && let Some(i) = super::replacement::subject(issue, &r.items)
                    && let Some(it) = r.items.get(i)
                {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    let pending = self.queue.row(&self.root, &crate::queue::Key::Path(it.path.clone())).is_some() || issue.fix.as_ref().is_some_and(|(_, f)| is_queued(f));
                    go = Some((i, super::replacement::problem(ui, issue, it, r, true, pending, fixes)));
                }
            });
        self.spots.insert("home", hero.response.rect);
        if let (Some((i, action)), Some(r)) = (go, &self.report) {
            match action {
                super::replacement::Action::Versions => self.open_versions(r.items[i].path.clone()),
                super::replacement::Action::Page => self.open_page(super::mod_page::page_for(r,i,Tab::Home)),
                _ => {}
            }
        }
        if !ui.is_enabled() && self.tour.is_some() {
            let before = ui.cursor().top();
            self.starter_cards(ui);
            if ui.cursor().top() > before {
                let r = ui.min_rect().with_min_y(before + 12.0);
                self.spots.insert("starter", r);
            }
            if let Some(w) = worlds.first() {
                ui.add_space(16.0);
                ui.heading(t!("pages-home-worlds"));
                world_card(ui, w, crate::time::now(), false);
            }
            return;
        }
        self.own_crash_line(ui);
        self.learning_reminder(ui);
        let returned = self.replacement_success(ui);
        // Work Modivi did not finish last time (closed, or the computer off): finish it, or not.
        self.queue_left_card(ui);
        self.queue_unmade_card(ui);
        self.ai_card(ui);
        // A first start with mods, or a starting set; else, once, «Подобрать моды» offered.
        if errors == 0 { self.starter_cards(ui); }

        // What to do: the problems (each with its button), a crash, updates. Fixed ones fold away.
        // Playful, a fixed one's tick pops first (`gone_card`).
        let (pop, fold) = (play(RISE) as f64, 0.55);
        let ghosts: Vec<(String, f64)> = self.home.faded.iter().map(|(t, since)| (t.clone(), now - since)).filter(|g| g.1 < pop + fold).collect();
        self.home.faded.retain(|(_, since)| now - since < pop + fold);
        let keys = crate::game::keys::home_card(&self.opts); // two actions on one key
        let waited = self.wait_shown(); // the mods a move to a newer game waits for: all out, or not yet
        if problems.len() > usize::from(featured.is_some()) || !ghosts.is_empty() || ups.is_some() || (fresh.is_some() && !crashed) || keys.is_some() || waited == Some(true) {
            arrive(ui, base, &mut k);
            ui.add_space(22.0);
            caption(ui, &if problems.len() == 1 && featured.is_some() && fresh.is_none() && keys.is_none() { t!("pages-later") } else { t!("pages-home-todo") });
            ui.add_space(2.0);
            for (text, age) in &ghosts {
                gone_card(ui, text, ((age - pop) / fold) as f32, (pop > 0.0).then(|| (age / pop) as f32));
            }
            if !ghosts.is_empty() {
                ctx.request_repaint();
            }
            for (n, card) in problems.iter().enumerate() {
                if featured == Some(n) { continue; }
                arrive(ui, base, &mut k);
                let Some(i) = card.one() else {
                    named(ui, &said, n, |ui| cause_card(ui, card, &said[n], &queued, fixes));
                    continue;
                };
                let queued = i.fix.as_ref().is_some_and(|(_, f)| is_queued(f));
                if i.off
                    && let Some(r) = &self.report
                    && let Some(index) = super::replacement::subject(i, &r.items)
                    && let Some(it) = r.items.get(index).filter(|it| it.current.is_some())
                {
                    let pending = self.queue.row(&self.root, &crate::queue::Key::Path(it.path.clone())).is_some();
                    let mut action = super::replacement::Action::None;
                    named(ui, &said, n, |ui| tinted(ui, level_color(i.level), |ui| action = super::replacement::problem(ui, i, it, r, true, queued || pending, fixes)));
                    match action {
                        super::replacement::Action::Versions => self.open_versions(it.path.clone()),
                        super::replacement::Action::Page => self.open_page(super::mod_page::page_for(r,index,Tab::Home)),
                        _ => {}
                    }
                } else {
                    named(ui, &said, n, |ui| problem_card(ui, i, None, queued, fixes));
                }
            }
            arrive(ui, base, &mut k);
            if let (Some(when), false) = (&fresh, crashed) {
                let title = if failed_start { format!("{} · {when}", t!("pages-crash-startup", n = 1)) } else { t!("pages-home-crash", when = when) };
                if action_card(ui, Icon::Bolt, RED, &title, &t!("pages-home-crash.text"), &t!("pages-home-crash.button"), false, true).clicked() {
                    self.tab = Tab::Crashes;
                }
            }
            if let Some((title, text, button)) = &keys {
                arrive(ui, base, &mut k);
                if action_card(ui, Icon::Keyboard, ORANGE, title, text, button, false, true).clicked() {
                    self.open_options(crate::game::options::Screen::Keys);
                }
            }
            if let Some(card) = &ups {
                let b = action_card(ui, Icon::Up, card.color, &card.title, &card.text, &t!("pages-ups-look"), false, true);
                if b.clicked() {
                    self.ask_updates();
                }
            }
            if waited == Some(true) {
                arrive(ui, base, &mut k);
                self.wait_row(ui, true);
            }
        }
        if let Some(r) = self.report.as_ref().filter(|r| r.issues.iter().any(|i| i.level == Level::Info)) {
            arrive(ui, base, &mut k);
            ui.add_space(6.0);
            let open = super::notes::card(ui, r, &mut self.home.notes, &self.queue.rows(&self.root), &queued, fixes);
            if let Some(i) = open {
                self.open_page(super::mod_page::page_for(r, i, Tab::Home));
            }
        }

        // «Жду новую версию игры»: a calm line, while there is something to wait for.
        if waited == Some(false) {
            arrive(ui, base, &mut k);
            ui.add_space(14.0);
            self.wait_row(ui, false);
        }

        // The worlds, the last played first: each remembers the mods it was played with.
        if !worlds.is_empty() {
            arrive(ui, base, &mut k);
            ui.add_space(22.0);
            ui.horizontal(|ui| {
                caption(ui, &t!("pages-home-worlds"));
                ui.label(RichText::new(t!("pages-home-worlds.about")).small().weak());
            });
            ui.add_space(2.0);
            let unix = crate::time::now();
            // As many as fit in one row, from two to four: each keeps room for when it was played and how its mods are.
            let n = columns(ui.available_width(), 8.0, 230.0, 4).max(2);
            // A world Modivi knows nothing of the mods of is as tall as the others in its row.
            let lines = worlds.iter().take(n).any(|w| w.world.known);
            let (mut open, mut first) = (None, None);
            ui.columns(n, |cols| {
                for (col, w) in cols.iter_mut().zip(&worlds) {
                    arrive(col, base, &mut k);
                    let card = world_card(col, w, unix, lines);
                    first = first.or(Some(card.rect)); // the tour's tips light up the first world
                    if card.clicked() {
                        open = Some(w.world.name.clone());
                    }
                }
            });
            if let Some(rect) = first {
                self.spots.insert("world-0", rect);
            }
            if let Some(name) = open {
                self.open_world(&self.root.join("saves").join(name));
            }
        }
        if errors > 0 { self.starter_cards(ui); }
        let quiz = self.quiz_offer(ui);
        // How much room can be freed, when it is more than a gigabyte (`space.rs`).
        arrive(ui, base, &mut k);
        self.space_note(ui);

        // "Is the game slow?": only while it can help (`speed::worth_it`); else it waits in «Ещё».
        if speed {
            arrive(ui, base, &mut k);
            ui.add_space(20.0);
            if crate::game::speed::home_row(ui) {
                self.open_options(crate::game::options::Screen::Speed);
            }
        }

        // The last change, and the way back: said as «Что менял Modivi» says it — the deed, not a file.
        if !returned && let Some((b, read_at)) = self.home.last.clone() {
            arrive(ui, base, &mut k);
            let what = crate::screens::history::headline(&b, self.report.as_ref().map_or(&[][..], |r| &r.items));
            let line = t!("pages-home-last", what = what, when = ago(b.age + (now - read_at).max(0.0) as u64));
            let (mut undo, mut history) = (false, false);
            ui.add_space(20.0);
            egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        crate::ui::icons::show(ui, Icon::Clock, 18.0, ui.visuals().weak_text_color());
                        ui.add(egui::Label::new(line).truncate());
                    },
                    |ui| {
                        in_order(ui, |ui| {
                            let can = !self.queue.has(&self.root, &Fix::Restore(b.path.clone()));
                            let b = turning(ui, |ui, k| ui.add_enabled(can, Button::new((undo_icon(15.0, k), t!("pages-home-undo")))));
                            undo = b.tip(t!("pages-home-undo.tip")).clicked();
                            history = ui.add(Button::new(RichText::new(t!("pages-home-history")).color(GREEN)).frame(false)).clicked();
                        });
                    },
                );
            });
            if undo {
                self.undo_question(b, None);
            }
            if history {
                self.open_history();
            }
        }
        // One quiet word at a time, at a calm moment: once that Modivi can be in the Start menu (`place`), now and then
        // about supporting it (`support.rs`).
        let calm = errors == 0 && !crashed;
        if !self.place_note(ui, calm && !quiz) {
            self.support_note(ui, calm);
        }
        ui.set_opacity(base);
    }

    /// «Мои моды»: its list scrolls under its head. In a low window (big text, or a banner over the page) the head took
    /// all the height and left a part of one row: there the head scrolls away with the list.
    pub(crate) fn build(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        if ui.available_height() < LIST_LOW {
            page_scroll(ui, ("list-page", self.tab as u32), |ui| self.lists_page(ui, fixes, true));
        } else {
            self.lists_page(ui, fixes, false);
        }
    }

    /// The four lists behind one switch, with search and filters; under the mods, the helpers. `whole`: the page around
    /// it scrolls, not the list alone.
    fn lists_page(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>, whole: bool) {
        let Some(r) = self.report.as_ref() else { return };
        let mut tab = if self.tab == Tab::Libraries { Tab::Mods } else { self.tab };
        let (mut go_catalog, mut pick, mut again) = (false, None, false);
        // The words under the title wrap in a narrow window, so as not to run under the buttons.
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(t!("main-nav-build")).size(26.0).strong());
                    ui.add(egui::Label::new(RichText::new(if self.no_game() { t!("pages-state-missing") } else { t!("pages-build-about", game = r.profile.label()) }).weak()).wrap());
                });
            },
            |ui| {
                let picking = self.picking();
                // Left to right, as Tab goes.
                in_order(ui, |ui| {
                    // One's own file, picked as dropping it onto the window would bring it. Datapacks go into a world.
                    let from_file = match tab {
                        Tab::Mods => Some((For::Mods, t!("pages-build-file"), t!("pages-build-file.tip"))),
                        Tab::Packs => Some((For::Packs, t!("pages-build-file-pack"), t!("pages-build-file-pack.tip"))),
                        Tab::Shaders => Some((For::Shaders, t!("pages-build-file-shader"), t!("pages-build-file-shader.tip"))),
                        _ => None,
                    };
                    if let Some((what, text, tip)) = from_file {
                        let file = Button::new((crate::ui::icons::atom(Icon::Folder, 15.0), text)).min_size(vec2(0.0, 34.0));
                        if ui.add_enabled(!picking, file).tip(tip).clicked() {
                            pick = Some(what);
                        }
                    }
                    go_catalog = ui.add(Button::new((crate::ui::icons::atom(Icon::Plus, 15.0), t!("pages-build-add"))).min_size(vec2(0.0, 34.0))).clicked();
                });
            },
        );
        ui.add_space(10.0);
        let count = |t: Tab| r.items.iter().filter(|i| in_tab(t, i)).count();
        let kinds = lists::TABS.map(|t| (t, lists::tab_icon(t), intro(t).0.to_string(), count(t), r.ups(|it| on_page(t, it)).worth()));
        let tabs = segmented(ui, "kinds", &kinds, &mut tab);
        self.spots.insert("list-tabs", tabs.rect);
        if tabs.changed() {
            (self.tab, self.lists.tab) = (tab, tab);
        }
        // What is under the tabs comes in softly when the tab changes (the page itself stays: `App::content`).
        let since = since(ui.ctx(), egui::Id::unique("list-in"), tab);
        let secs = anim(0.15);
        let t = if secs > 0.0 { ((ui.input(|i| i.time) - since) as f32 / secs).min(1.0) } else { 1.0 };
        if t < 1.0 {
            ui.multiply_opacity(ease(t));
            ui.ctx().request_repaint();
        }
        // Over the search and the updates, there also when the list is empty or has nothing to update.
        level_row(ui, ui.spacing().interact_size.y, |_| {}, |ui| hint(ui, intro(tab).1), |ui| again = again_button(ui, self.reading));
        ui.add_space(4.0);

        // The search box, the filters and the order, in a row that wraps when the window is narrow: the box sits by
        // what narrows the list together with it.
        let in_kind = |it: &Item| on_page(tab, it);
        let ups: Vec<Fix> = r.items.iter().filter(|it| in_kind(it)).filter_map(safe_update).collect();
        let count = r.ups(in_kind);
        let problems = r.items.iter().enumerate().filter(|(i,it)| in_kind(it) && r.problems(*i).next().is_some()).count();
        // The chip in the colour of the worst of them, as their rows and the first page show them.
        let worst = r.items.iter().enumerate().filter(|(_, it)| in_kind(it)).flat_map(|(i, _)| r.problems(i)).map(|p| p.level).min_by_key(|l| matches!(l, Level::Warn));
        ui.horizontal_wrapped(|ui| {
            find_box::show(ui, &mut self.lists.filter, egui::Id::unique("search"), &lists::search_hint(tab), 230.0);
            ui.add_space(4.0);
            let updates = if count.worth() == 0 { t!("pages-show-updates") } else { t!("pages-show-updates-n", n = count.worth()) };
            for (s, label) in [(Show::All, t!("pages-show-all")), (Show::Problems, format!("{} · {problems}", t!("pages-problems"))), (Show::Updates, updates), (Show::Off, t!("pages-show-off")), (Show::Unknown, t!("pages-show-unknown"))] {
                let label = match worst.filter(|_| s == Show::Problems && problems > 0) {
                    Some(l) => RichText::new(label).color(level_color(l)),
                    None => RichText::new(label),
                };
                if chip_icon(ui, self.lists.show == s, None, label).clicked() {
                    self.lists.show = s;
                    self.lists.checked.clear();
                }
            }
            ui.add_space(6.0);
            let sort = egui::ComboBox::from_id_salt("sort").selected_text(self.lists.sort.label()).roomy(ui, |ui| {
                for s in [Sort::Problems, Sort::Name, Sort::Newest, Sort::Biggest] {
                    ui.selectable_value(&mut self.lists.sort, s, s.label());
                }
            });
            name_for_reader(&sort.response, || t!("common-sort"));
            if tab == Tab::Mods {
                let names = [(View::List, t!("pages-view-list")), (View::Series, t!("pages-view-series")), (View::Authors, t!("pages-view-authors")), (View::Categories, t!("pages-view-categories"))];
                let current = names.iter().find(|(v, _)| *v == self.lists.view).map_or(String::new(), |(_, n)| n.clone());
                let view = egui::ComboBox::from_id_salt("view").selected_text(current).roomy(ui, |ui| {
                    for (v, label) in names {
                        ui.selectable_value(&mut self.lists.view, v, label);
                    }
                });
                name_for_reader(&view.response, || t!("pages-view"));
            }
        });
        // The rows the words and the filter let through; the helpers (libraries) under the mods.
        let (q, other) = lists::query(r, tab, &self.lists.filter);
        let (show, sort) = (self.lists.show, self.lists.sort);
        let ids = visible_items(r, tab, &q, show, sort);
        let libs = if tab == Tab::Mods { visible_items(r, Tab::Libraries, &q, show, sort) } else { Vec::new() };
        let typed = !q.is_empty();
        let open_id = egui::Id::unique(("helpers-open", typed, show as u8));
        let open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(typed || show != Show::All);
        let rows = self.queue.rows(&self.root);
        let mut visible = lists::unfolded(ui.ctx(), r, &ids, tab, self.lists.view);
        if open { visible.extend_from_slice(&libs); }
        visible.retain(|&i| !rows.contains_key(&r.items[i].path));
        // The updates of this list and the one button for them: all, or those ticked. Seen at once, not only under the
        // filter. Not while searching: it would push what was found down.
        let shown = !ups.is_empty() && matches!(show, Show::All | Show::Updates) && !typed;
        if shown {
            ui.add_space(4.0);
            let new = |f: &&Fix| !self.queue.has(&self.root, f);
            let ticked = |f: &&Fix| matches!(f, Fix::Update { old, .. } if self.lists.checked.contains(old) && visible.iter().any(|&i| &r.items[i].path == old));
            let picked: Vec<Fix> = ups.iter().filter(ticked).filter(new).cloned().collect();
            let key = ui.scope_id().with(("updates-tall", ui.available_width() as i32));
            let top = ui.cursor().top();
            if picked.is_empty() {
                // The question is of all of them: it says of those that do not go in why.
                let card = UpCard::of(r, count, in_kind, self.ask.precheck);
                let all: Vec<Fix> = ups.iter().filter(new).cloned().collect();
                let tip = if card.goes { t!("pages-update-all.tip") } else { t!("pages-ups-held.tip") };
                if action_card(ui, Icon::Up, card.color, &card.title, &card.text, &card.button, card.goes, !all.is_empty()).tip(tip).clicked() {
                    fixes.extend(all);
                }
                let tall = ui.cursor().top() - top;
                ui.data_mut(|d| d.insert_temp(key, tall));
            } else {
                let n = r.ups(|it| picked.iter().any(|f| matches!(f, Fix::Update { old, .. } if *old == it.path))).worth();
                let button = if n == 0 { t!("pages-ups-held.button") } else { t!("pages-update-picked.button", n = n) };
                let title = t!("pages-update-picked", n = picked.len(), all = ups.len());
                if picked_card(ui, &title, &t!("pages-update-picked.text"), &button).clicked() {
                    fixes.extend(picked);
                }
                // As high as it was before: the list under it does not move as rows are ticked.
                let tall = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
                ui.add_space((tall - (ui.cursor().top() - top)).max(0.0));
            }
        }
        ui.add_space(2.0);
        let total = r.items.iter().filter(|it| in_kind(it)).count();
        let mut way = None;
        if total == 0 || (ids.is_empty() && libs.is_empty()) {
            // A second look, only now: what the words find with the filter «Все».
            let in_all = |t: Tab| if typed && show != Show::All { visible_items(r, t, &q, Show::All, sort).len() } else { 0 };
            let in_all = in_all(tab) + if tab == Tab::Mods { in_all(Tab::Libraries) } else { 0 };
            way = lists::empty(ui, tab, show, if typed { &self.lists.filter } else { "" }, total, in_all);
        } else if typed || show != Show::All {
            lists::counted(ui, ids.len() + libs.len(), total, other.then(|| q.words().join(" ")).as_deref());
        }
        if !visible.is_empty() {
            bulk_bar(ui, r, &visible, fixes, &mut self.lists.checked, !shown);
        }
        ui.add_space(4.0);

        // The helpers: folded, as there is nothing to do with them; open while searching. Shown only when some of
        // them fit the search and the filter, with how many.
        let lit = q.words();
        let (mut opened, mut flip) = (None, false);
        let mut rows = |ui: &mut egui::Ui| {
            opened = list(ui, r, &ids, tab, self.lists.view, &lit, &rows, fixes, &mut self.lists.checked).map(|i| (i, tab));
            if !libs.is_empty() {
                ui.add_space(8.0);
                flip = libraries_card(ui, libs.len(), open);
                self.learning.inline(ui, super::tour::Advice::Files);
                if open {
                    ui.add_space(4.0);
                    if let Some(i) = list(ui, r, &libs, Tab::Libraries, View::List, &lit, &rows, fixes, &mut self.lists.checked) {
                        opened = Some((i, Tab::Libraries));
                    }
                }
            }
        };
        if whole {
            rows(ui);
        } else {
            page_scroll(ui, ("list", tab as u32), rows);
        }
        if flip {
            ui.ctx().data_mut(|d| d.insert_temp(open_id, !open));
        }
        let page = opened.map(|(i, t)| crate::screens::mod_page::page_for(r, i, t));
        if let Some(page) = page {
            self.open_page(page);
        }
        match way {
            Some(Way::All) => self.lists.show = Show::All,
            Some(Way::Clear) => self.lists.filter.clear(),
            Some(Way::Catalog) => {
                // «Найти новое» for files of this kind, looking up the words typed (not under «Найти датапаки», which
                // names no words).
                let words = if total == 0 { String::new() } else { self.lists.filter.trim().to_string() };
                (self.catalog.query, self.catalog.kind, self.catalog.started) = (words, lists::kind_of(tab), false);
                go_catalog = true;
            }
            None => {}
        }
        if go_catalog {
            self.tab = Tab::Catalog;
        }
        if let Some(what) = pick {
            self.pick_files(what);
        }
        if again {
            self.games_again();
        }
    }
}

/// Under this height «Мои моды» scrolls whole: its head takes about 340 points, a row 50.
const LIST_LOW: f32 = 480.0;

/// The next part of the first page (`k`) fades in a little after the one before it, once the page opens (see
/// `App::content`, which notes when). `base`: the page's own opacity while it comes in.
fn arrive(ui: &mut egui::Ui, base: f32, k: &mut usize) {
    if !ui.is_enabled() { return; } // The inert tour has no page-in timestamp.
    let secs = anim(0.3);
    let t = if secs > 0.0 {
        let now = ui.input(|i| i.time);
        let since = ui.ctx().data(|d| d.get_temp::<(u32, f64)>(egui::Id::unique("page-in"))).map_or(now, |p| p.1);
        let t = ((now - since) as f32 - 0.06 * (*k).min(7) as f32) / secs;
        if t < 1.0 {
            ui.ctx().request_repaint();
        }
        ease(t.max(0.0))
    } else {
        1.0
    };
    ui.set_opacity(base * t);
    *k += 1;
}

/// The circle at the top of the first page: how many problems (the number rolls down as they are fixed), a
/// tick that draws itself once everything is fine, or a lightning after a crash. `game`: the game shown.
fn state_mark(ui: &egui::Ui, center: egui::Pos2, color: Color32, n: usize, symbol: Option<Icon>, game: egui::Id) {
    let rect = egui::Rect::from_center_size(center, vec2(66.0, 66.0));
    let ctx = ui.ctx().clone();
    let shown = ctx.animate_value_with_time(egui::Id::unique("home-count"), n as f32, anim(0.5));
    if symbol.is_none() { sparkles(ui, rect.center(), n, game); }
    let p = ui.painter_at(rect);
    p.circle_filled(rect.center(), 32.0, color.gamma_multiply(0.16));
    p.circle_stroke(rect.center(), 31.0, egui::Stroke::new(2.0, color.gamma_multiply(0.7)));
    if let Some(icon) = symbol && n == 0 {
        crate::ui::icons::paint(&p, egui::Rect::from_center_size(rect.center(), vec2(28.0, 28.0)), icon, color);
        return;
    }
    // Between two numbers: the bigger one leaves upwards, the smaller comes in from below (one font size,
    // so no new letters go into the font texture while it moves).
    let low = shown.floor();
    let t = shown - low; // 1: the bigger number, 0: the smaller
    let font = egui::FontId::proportional(32.0);
    let digit = |k: f32, dy: f32, alpha: f32| {
        if k >= 1.0 {
            p.text(rect.center() + vec2(0.0, dy), Align2::CENTER_CENTER, (k as usize).to_string(), font.clone(), color.gamma_multiply(alpha));
        } else {
            // Zero is a tick.
            let ok = ctx.animate_bool_with_time(egui::Id::unique("home-ok"), n == 0, anim(0.6));
            let box_ = egui::Rect::from_center_size(rect.center() + vec2(0.0, dy), vec2(30.0, 30.0));
            along(&p, &crate::ui::icons::check_in(box_), ok, egui::Stroke::new(3.0, color.gamma_multiply(alpha)));
        }
    };
    if t > 0.0 {
        digit(low + 1.0, -(1.0 - t) * 20.0, t);
    }
    digit(low, t * 20.0, 1.0 - t);
}

/// Playful: once the last problem is fixed while the window is open, a ring and eight sparks go out of the circle
/// and melt (`CHEER`), as its tick begins: a reward at the end of the job, and only then. Not at start, nor for
/// another game (`game`) with nothing to fix.
fn sparkles(ui: &egui::Ui, center: egui::Pos2, n: usize, game: egui::Id) {
    let ctx = ui.ctx();
    if changed(ctx, game, &n).is_some_and(|was| was > 0) && n == 0 {
        kick(ctx, game);
    }
    // They wait for the number to roll down (0.3 s): they are the tick's payoff, not a part of the roll.
    let wait = 0.3;
    let Some(k) = kicked(ctx, game, play(wait + CHEER)) else { return };
    let t = (k * (wait + CHEER) - wait) / CHEER;
    if t < 0.0 {
        return;
    }
    let (out, fade) = (ease(t), 1.0 - t * t);
    let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("home-sparkles-layer")));
    p.circle_stroke(center, 33.0 + 16.0 * out, egui::Stroke::new(2.5 * fade, GREEN.gamma_multiply(0.8 * fade)));
    let colors = [*GREEN, Color32::from_rgb(250, 204, 21), ACCENT, Color32::from_rgb(110, 200, 255)];
    for k in 0..8 {
        let a = std::f32::consts::TAU * (k as f32 / 8.0) + 0.3;
        let far = 36.0 + (24.0 + 6.0 * (k % 2) as f32) * out;
        let at = center + vec2(a.cos(), a.sin()) * far;
        let r = (3.4 - 1.2 * (k % 2) as f32) * (1.0 - t);
        p.circle_filled(at, r, colors[k % colors.len()].gamma_multiply(fade));
    }
}

/// A problem just fixed: a green tick and its words, folding away (`t` from 0 to 1; still whole below 0). Playful, the
/// tick pops first (`popped` from 0 to 1): from 0.6 of its size to its own, a little past it on the way.
fn gone_card(ui: &mut egui::Ui, text: &str, t: f32, popped: Option<f32>) {
    let t = t.clamp(0.0, 1.0);
    let k = 1.0 - ease(t);
    let tick = popped.filter(|p| *p < 1.0).map_or(1.0, |p| 0.6 + 0.4 * spring(p));
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0 * k), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let r = rect.translate(vec2(30.0 * ease(t), 0.0));
    p.rect_filled(r, 14.0, GREEN.gamma_multiply(0.14 * k));
    crate::ui::icons::paint(&p, egui::Rect::from_center_size(r.left_center() + vec2(26.0, 0.0), vec2(20.0, 20.0) * tick), Icon::Check, GREEN.gamma_multiply(k));
    p.text(r.left_center() + vec2(50.0, 0.0), Align2::LEFT_CENTER, text, egui::FontId::proportional(14.0), GREEN.gamma_multiply(k));
}

/// The card of `list[n]`, its widgets named by what it says and not by its place, as egui names them: when a card above
/// goes, the keyboard's focus stays on this one's button, and does not slip onto another mod's «Убрать».
fn named(ui: &mut egui::Ui, list: &[Said], n: usize, card: impl FnOnce(&mut egui::Ui)) {
    let key = &list[n].key;
    let twins = list[..n].iter().filter(|s| &s.key == key).count(); // two spare copies of one mod
    let id = ui.make_persistent_id(("issue", key, twins));
    ui.scope_builder(egui::UiBuilder::new().scope_id(id), card);
    ui.add_space(2.0);
}

/// A problem's button with its hint. A screen reader hears what it is for (`why`) as well: «Убрать старую» alone does
/// not say which. True on a click. Once its fix is in the queue (not `enabled`), the keyboard goes on to the next stop:
/// it would be nowhere, and Tab would begin at the window's top. So a key held down presses only once.
pub(crate) fn fix_button(ui: &mut egui::Ui, button: Button, enabled: bool, tip: Option<String>, why: &str) -> bool {
    let id = ui.next_auto_id();
    if !enabled && ui.memory(|m| m.has_focus(id)) {
        ui.memory_mut(|m| {
            m.surrender_focus(id);
            m.move_focus(egui::FocusDirection::Next);
        });
    }
    let mut b = ui.add_enabled(enabled, button);
    if let Some(tip) = &tip {
        b = b.tip(tip.as_str());
    }
    // egui does not scroll to what Tab has reached: below the window's edge the focus would go on unseen.
    if b.gained_focus() && keyboard_used(ui.ctx()) && !ui.clip_rect().contains_rect(b.rect) {
        b.scroll_to_me(None);
    }
    let about = tip.map_or_else(|| why.to_string(), |t| format!("{why} {t}"));
    b.ctx.accesskit_node_builder(b.id, |n| n.set_description(about));
    b.clicked() && !super::notes::held_down(ui)
}

/// The button to a page beside a problem or a note: its words, its hint and the address. A page the mod's own file
/// names: to see where it comes from (only https, see `model::mod_page`); or the site of a loader whose installer is
/// run by hand.
pub(crate) fn site(i: &Issue) -> Option<(String, String, &str)> {
    let url = i.link.as_deref().filter(|u| u.starts_with("https://"))?;
    Some(match &i.site {
        Some(Site { loader, server }) => {
            let own = crate::net::loaders::INSTALLER_SITES.contains(&url);
            let tip = if own {
                t!("pages-issue-loader-site-tip-own", loader = loader, url = url)
            } else {
                t!("pages-issue-loader-site-tip", loader = loader, place = if *server { "server" } else { "game" }, url = url)
            };
            (t!("pages-issue-loader-site", loader = loader), tip, url)
        }
        None => (t!("pages-issue-mod-page"), t!("pages-issue-mod-page-tip", url = url), url),
    })
}

/// The hint of a button that takes a file out: it can come back.
pub(crate) fn remove_tip(fix: &Fix) -> Option<String> {
    matches!(fix, Fix::Backup(_)).then(|| t!("pages-remove-tip", n = 1))
}

/// A problem on the first page: how bad it is, what it is, and the button that fixes it.
/// `button`: an icon for the button, where its words alone would not show what it does.
/// `queued`: its fix is in the queue already, so its button waits.
/// The words of a card for several problems with one cause (`game::causes`), worked out before it is drawn.
pub(crate) struct Said {
    pub key: String,
    pub title: String,
    pub line: String, // of whom, the first of them if there are many
    pub names: String,
    pub whole: String, // all of it, for a screen reader
    pub button: Option<String>,
}

impl Said {
    pub(crate) fn of(r: &crate::game::model::Report, c: &Card) -> Said {
        let (title, line) = (c.title(r), c.line(r, true));
        Said { key: c.key(), whole: format!("{title}\n{}", c.line(r, false)), names: t!("pages-rest", names = c.names(r).join("\n")), title, line, button: c.button(r) }
    }

    /// Its words in a card: the title and whom it is about.
    pub(crate) fn show(&self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.add(egui::Label::new(&self.title).wrap());
            if !self.line.is_empty() {
                term::explained(ui, &self.line, |t| t.weak(), |id| (id == "pages-rest").then(|| self.names.clone()));
            }
        });
    }
}

/// Several problems that one button mends. It does what it says with each file after a question with their ticks.
fn cause_card(ui: &mut egui::Ui, c: &Card, said: &Said, queued: &[Fix], fixes: &mut Vec<Fix>) {
    let color = level_color(c.level());
    let left: Vec<&Fix> = c.fixes().into_iter().filter(|f| !queued.contains(f)).collect();
    tinted(ui, color, |ui| {
        level_row(
            ui,
            32.0,
            |ui| _ = crate::ui::icons::show(ui, Icon::Alert, 22.0, color),
            |ui| said.show(ui),
            |ui| {
                if let Some((label, tip, url)) = site(c.of[0])
                    && ui.button(label).tip(tip).clicked()
                {
                    open(url);
                }
                if let Some(label) = &said.button {
                    let tip = matches!(left[..], [Fix::Backup(_), ..]).then(|| t!("pages-remove-tip", n = left.len()));
                    if fix_button(ui, Button::new(label).min_size(vec2(0.0, 32.0)), !left.is_empty(), tip, &said.whole) {
                        fixes.extend(left.iter().map(|f| (*f).clone()));
                    }
                }
            },
        );
    });
    ui.add_space(2.0);
}

pub(crate) fn problem_card(ui: &mut egui::Ui, i: &Issue, button: Option<Icon>, queued: bool, fixes: &mut Vec<Fix>) {
    let color = level_color(i.level);
    tinted(ui, color, |ui| {
        level_row(
            ui,
            32.0,
            |ui| _ = crate::ui::icons::show(ui, Icon::Alert, 22.0, color),
            |ui| _ = ui.add(egui::Label::new(&i.text).wrap()),
            |ui| {
                // Left to right, as Tab goes: the page to look at, then the fix.
                if let Some((label, tip, url)) = site(i)
                    && ui.button(label).tip(tip).clicked()
                {
                    open(url);
                }
                if let Some((label, fix)) = &i.fix {
                    let b = match button {
                        Some(icon) => Button::new((crate::ui::icons::atom(icon, 15.0), label.as_str())),
                        None => Button::new(label),
                    };
                    let tip = remove_tip(fix).or_else(|| i.off.then(|| t!("pages-off-tip")));
                    if fix_button(ui, b.min_size(vec2(0.0, 32.0)), !queued, tip, &i.text) {
                        fixes.push(fix.clone());
                    }
                }
            },
        );
    });
    ui.add_space(2.0);
}

/// Of an update that has nothing to do with the problem the card may stand under.
fn update_note(r: &Report) -> Option<String> {
    if let Some(it) = r.issues.iter().find_map(super::replacement::minecraft).and_then(|i| r.items.get(i))
        && it.update.is_none()
        && let Some((other, v)) = r.items.iter().find_map(|o| o.update.as_ref().filter(|_| o.enabled).map(|v| (o, v)))
    {
        return Some(format!("{} {} · {}", other.name(), v.version, t!("pages-separate", name = it.name())));
    }
    None
}

/// What the card of the updates says: how many go in, once that is known (`Report::ups`).
struct UpCard {
    title: String,
    text: String,
    button: String,
    color: Color32,
    goes: bool, // the button updates; else it only shows why nothing can go in
}

impl UpCard {
    /// `which`: the files `ups` counts; `checks`: the new versions are looked into before they go in.
    fn of(r: &Report, ups: Ups, which: impl Fn(&Item) -> bool, checks: bool) -> UpCard {
        let (title, text, button) = match ups {
            Ups::Known { can: 0, held } => {
                return UpCard { title: t!("pages-ups-held", n = held), text: t!("pages-ups-held.text"), button: t!("pages-ups-held.button"), color: *GRAY, goes: false };
            }
            Ups::Known { can, held } => {
                // Of what kind those are that go in: one that does not may be of another.
                let kind = called(r.items.iter().filter(|it| it.enabled && it.update.is_some() && which(it) && !r.held(it)).map(|it| it.kind));
                let button = if can == 1 { t!("pages-update", tag = "") } else { t!("pages-ups-can.button", n = can) };
                (t!("pages-ups-can", n = can, kind = kind), t!("pages-ups-can.text", held = held), button)
            }
            Ups::New(n) if checks => (t!("pages-ups-new", n = n), t!("pages-ups-new.text"), t!("pages-ups-new.button")),
            Ups::New(n) => (t!("pages-ups-new", n = n), t!("pages-update-picked.text"), if n == 1 { t!("pages-update", tag = "") } else { t!("pages-update-all", n = n) }),
        };
        UpCard { title, text: update_note(r).unwrap_or(text), button, color: *BLUE, goes: true }
    }
}

/// A card with an icon, a line, a grey line and one button (`main`: the green one). Returns the button.
#[allow(clippy::too_many_arguments)]
fn action_card(ui: &mut egui::Ui, icon: Icon, color: impl Into<Color32>, title: &str, text: &str, button: &str, main: bool, enabled: bool) -> egui::Response {
    let b = if main && icon == Icon::Up {
        let fill = BLUE.gamma_multiply(0.12);
        let ink = ink_over(ui.visuals(), *BLUE, BLUE.gamma_multiply(0.07).blend(fill)); // on the card's own tint (`tinted`)
        Button::new((icons::atom(Icon::Up, 15.0), RichText::new(button).color(ink))).fill(fill)
    } else if main { green_button(Icon::Up, 15.0, button) } else { Button::new(button) };
    card_with(ui, icon, color.into(), title, text, b, enabled, true)
}

/// The updates' card while some are ticked in the list: its button does those, and stands out more than when it does
/// all. Its grey line is one, so the card is no higher than that one: the rows under it do not move.
fn picked_card(ui: &mut egui::Ui, title: &str, text: &str, button: &str) -> egui::Response {
    let words = RichText::new(button).color(Color32::WHITE).strong();
    card_with(ui, Icon::Up, *BLUE, title, text, filled(Button::new((icons::atom_white(Icon::Up, 15.0), words)), BLUE), true, false)
}

#[allow(clippy::too_many_arguments)]
fn card_with(ui: &mut egui::Ui, icon: Icon, color: Color32, title: &str, text: &str, button: Button, enabled: bool, wrap: bool) -> egui::Response {
    let mut b = None;
    tinted(ui, color, |ui| {
        level_row(
            ui,
            34.0,
            |ui| _ = crate::ui::icons::show(ui, icon, 22.0, color),
            |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                let text = egui::Label::new(RichText::new(text).small().weak());
                ui.add(if wrap { text.wrap() } else { text.truncate() });
            },
            |ui| {
                b = Some(ui.add_enabled(enabled, button.min_size(vec2(0.0, 34.0))));
            },
        );
    });
    ui.add_space(2.0);
    b.unwrap_or_else(|| ui.label(""))
}

/// A world: its own picture (or a drawn one), its name, when it was played, and whether its mods are here. Under
/// the pointer a gear and «Настроить / проверить» show that a click opens the world's window. `whole`: as tall as with the
/// line about its mods, though there is nothing to say of them.
fn world_card(ui: &mut egui::Ui, card: &WorldCard, unix: u64, whole: bool) -> egui::Response {
    let w = &card.world;
    // Under the pointer the card lights up softly, its border in the colour of its state; playful, its picture lifts.
    let was_over = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::unique(("world-over", &w.name)))).unwrap_or(false);
    let hot = ui.ctx().animate_bool_with_time(egui::Id::unique(("world-hot", &w.name)), was_over, anim(0.15));
    let lift = lifted(ui.ctx(), egui::Id::unique(("world-hot", &w.name)), was_over);
    let v = ui.visuals();
    let state = if card.lacking.is_empty() && !card.plain { GREEN } else { ORANGE };
    let line = mix(v.widgets.inactive.weak_bg_fill, state.gamma_multiply(if w.known { 0.7 } else { 0.0 }), hot);
    let resp = egui::Frame::new()
        .fill(mix(v.faint_bg_color, v.widgets.hovered.weak_bg_fill, hot * 0.7))
        .stroke(egui::Stroke::new(1.0, line))
        .corner_radius(14.0)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(54.0, 54.0), egui::Sense::hover());
                let r = r.translate(vec2(0.0, -lift));
                if w.picture.len() == crate::world::mods::BLOCKS * crate::world::mods::BLOCKS {
                    blocks(ui.painter(), r, &w.picture);
                } else {
                    landscape(ui.painter(), r, &w.name);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(egui::Label::new(RichText::new(w.shown()).strong()).truncate().selectable(false));
                    ui.add(egui::Label::new(RichText::new(t!("pages-home-played", when = ago(unix.saturating_sub(w.played)))).small().weak()).truncate().selectable(false));
                    if w.known {
                        let (color, text) = if card.plain {
                            (ORANGE, t!("pages-home-world-plain"))
                        } else if card.lacking.is_empty() {
                            (GREEN, t!("pages-home-world-ok"))
                        } else {
                            (ORANGE, t!("pages-home-world-lacking", n = card.lacking.len()))
                        };
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            bullet(ui, color);
                            // Two lines of it are as high as the one with the room around it.
                            ui.add(egui::Label::new(RichText::new(text).small().color(color)).wrap().selectable(false));
                        });
                    } else if whole {
                        ui.add_space(ui.spacing().interact_size.y);
                    }
                });
            });
        })
        .response;
    let over = resp.contains_pointer();
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(("world-over", &w.name)), over));
    if hot > 0.0 {
        // The gear and its words in the card's lower right corner, under the name, on a backing of their own.
        let v = ui.visuals();
        let font = egui::FontId::proportional(12.5);
        let galley = ui.painter().layout_no_wrap(t!("pages-home-world-open"), font, v.strong_text_color().gamma_multiply(hot));
        let size = vec2(galley.size().x + 34.0, 26.0);
        let at = egui::Rect::from_min_size(resp.rect.right_bottom() - size - vec2(8.0, 8.0), size);
        ui.painter().rect_filled(at, 13.0, mix(v.window_fill, ACCENT, 0.25).gamma_multiply(hot));
        crate::ui::icons::paint(ui.painter(), egui::Rect::from_center_size(at.left_center() + vec2(15.0, 0.0), vec2(15.0, 15.0)), Icon::Gear, (*GREEN).gamma_multiply(hot));
        ui.painter().galley(at.left_center() + vec2(26.0, -galley.size().y / 2.0), galley, Color32::WHITE);
    }
    let click = ui.interact(resp.rect, egui::Id::unique(("world-card", &w.name)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    // For a reader a button named by the world; how its mods are is said after it (the tip).
    click.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, w.shown()));
    // Renamed in the game: its folder too, as the game's list shows it under the name.
    let folder = (w.shown() != w.name).then(|| t!("pages-home-worlds.folder", folder = &w.name));
    let mods = w.known.then(|| {
        let names: Vec<&str> = card.lacking.iter().map(String::as_str).collect();
        if card.plain { t!("pages-home-world-plain.tip") } else if names.is_empty() { t!("pages-home-world-ok.tip") } else { t!("pages-home-world-lacking.tip", names = short_list(&names, 6)) }
    });
    let tip: Vec<String> = folder.into_iter().chain(mods).collect();
    if tip.is_empty() { click } else { click.tip(tip.join("\n")) }
}

/// A world's own picture, painted as squares of colour.
pub(crate) fn blocks(p: &egui::Painter, r: egui::Rect, colours: &[[u8; 3]]) {
    let n = crate::world::mods::BLOCKS;
    let cell = r.width() / n as f32;
    for (k, [red, green, blue]) in colours.iter().enumerate() {
        let at = r.min + vec2((k % n) as f32 * cell, (k / n) as f32 * cell);
        // A little bigger than the cell, so no thin seams show between squares.
        p.rect_filled(egui::Rect::from_min_size(at, vec2(cell + 0.5, cell + 0.5)), 0.0, Color32::from_rgb(*red, *green, *blue));
    }
}

/// A world without its own picture: a little landscape of blocks, its colours picked by the name.
pub(crate) fn landscape(p: &egui::Painter, r: egui::Rect, name: &str) {
    let hash = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    // (sky, sun, ground, under it): day, sunset, night, snow.
    let looks = [
        ((121, 180, 238), (247, 226, 122), (95, 168, 60), (122, 82, 51)),
        ((240, 160, 96), (255, 210, 122), (79, 143, 53), (107, 70, 48)),
        ((34, 48, 74), (232, 236, 242), (46, 90, 58), (60, 64, 70)),
        ((150, 190, 225), (255, 243, 176), (238, 243, 247), (126, 132, 140)),
    ];
    let c = |(r, g, b): (u8, u8, u8)| Color32::from_rgb(r, g, b);
    let (sky, sun, ground, under) = looks[hash as usize % looks.len()];
    let clip = p.with_clip_rect(r);
    clip.rect_filled(r, 10.0, c(sky));
    let cell = r.width() / 6.0;
    for x in 0..6 {
        let left = r.left() + x as f32 * cell;
        let top = r.bottom() - cell * if (hash >> x) & 1 == 1 { 2.0 } else { 1.6 };
        clip.rect_filled(egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(left + cell, top + cell * 0.45)), 0.0, c(ground));
        clip.rect_filled(egui::Rect::from_min_max(egui::pos2(left, top + cell * 0.45), egui::pos2(left + cell, r.bottom())), 0.0, c(under));
    }
    clip.rect_filled(egui::Rect::from_min_size(r.right_top() + vec2(-cell * 2.0, cell * 0.8), vec2(cell, cell)), 0.0, c(sun));
}

/// The folded libraries under the mods: what they are, and a button to show or hide them. True on a click.
fn libraries_card(ui: &mut egui::Ui, n: usize, open: bool) -> bool {
    let mut flip = false;
    egui::Frame::new().fill(ui.visuals().faint_bg_color).stroke(egui::Stroke::new(1.0, ui.visuals().widgets.inactive.weak_bg_fill)).corner_radius(14.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        level_row(
            ui,
            30.0,
            |ui| _ = crate::ui::icons::show(ui, Icon::Books, 22.0, ui.visuals().weak_text_color()),
            |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(RichText::new(t!("pages-libraries-fold", n = n)).strong());
                ui.add(egui::Label::new(RichText::new(intro(Tab::Libraries).1).small().weak()).wrap());
            },
            |ui| flip = ui.button(if open { t!("pages-libraries-fold.hide") } else { t!("pages-libraries-fold.show") }).clicked(),
        );
    });
    flip
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;

    /// The hint beside a loader's site names the installer's own option: for the game or for a server's folder, in the
    /// words that loader's installer has.
    #[test]
    fn the_installers_option_for_a_server() {
        crate::i18n::set("ru");
        let tip = |loader: &str, server: bool| {
            let url = crate::net::loaders::loader_site(&loader.to_lowercase(), "1.21.1");
            let i = Issue { cause: None, level: Level::Info, text: String::new(), fix: None, link: url, site: Some(Site { loader: loader.into(), server }), off: false };
            site(&i).unwrap().1
        };
        for (loader, server, says, not) in [
            ("NeoForge", false, "«Установить на клиент» («Install client»). Моды", "сервер"),
            ("NeoForge", true, "«Установить сервер» («Install server»), а потом папку", "client"),
            ("Forge", false, "выбери «Install client». Моды", "Установить"),
            ("Forge", true, "выбери «Install server», а потом папку", "client"),
        ] {
            let tip = tip(loader, server);
            assert!(tip.contains(says) && !tip.contains(not) && tip.contains("https://"), "{loader}, {server}: {tip}");
        }
    }

    #[test]
    #[ignore] // switches the global language
    fn rollback_in_every_language() {
        use crate::game::model::{Remote, Report};
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        let root = testkit::game_folder("rollback-ui");
        for (lang, pair) in crate::i18n::LANGS.iter().flat_map(|l| [(l, false), (l, true)]) {
            crate::i18n::set(lang.code);
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            let p = testkit::fabric_game();
            app.profiles = vec![p.clone()];
            app.sel = 0;
            // Made for another game, or clashing with another mod.
            let (needs, breaks): (&[_], &[_]) = if pair { (&[], &[("Other", "*")]) } else { (&[("minecraft", ">=27")], &[]) };
            let mut it = testkit::fabric_mod("mods/lib.jar", "Lib", "2.0", needs, breaks);
            it.path = root.join(&it.path);
            it.local.sha1 = "a".repeat(40);
            let old = Remote { project: "project".into(), version: "2.0".into(), version_id: "new".into(), date: "2026-02-01".into(), sha1: it.local.sha1.clone(), ..Default::default() };
            it.previous = Some(Box::new(Remote { version: "1.0".into(), version_id: "old".into(), date: "2026-01-01".into(), sha1: "b".repeat(40), ..old.clone() }));
            it.current = Some(old);
            let mut r = Report { profile: p, items: vec![it], online: Some(String::new()), ..Default::default() };
            if pair {
                r.items.push(testkit::fabric_mod("mods/other.jar", "Other", "1.0", &[], &[]));
            }
            crate::game::scan::relations(&mut r);
            r.issues = crate::game::checks::check(&r, &Default::default()).0;
            assert!(fix_all(&r, &[]).is_none() && safe_update(&r.items[0]).is_none());
            app.ask.precheck = false;
            app.report = Some(r);
            let mut window = testkit::Window::new(&ctx, 900.0, 560.0);
            let tree = window.settle(&mut app);
            let button = t!("versions-back", version = "1.0");
            let click = |tree: &egui::accesskit::TreeUpdate, label: &str| {
                let (id, node) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(label))
                    .unwrap_or_else(|| panic!("{} {label}", lang.code));
                let bounds = node.bounds().unwrap();
                assert!(bounds.x1 <= 900.0 && bounds.y0 >= 0.0 && bounds.y1 <= 560.0, "{} {label} {bounds:?}", lang.code);
                vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
            };
            assert!(testkit::node(&tree, &t!("pages-other-versions")).is_some());
            let other = if pair { t!("scan-fix-remove-name", name = "Other") } else { t!("scan-fix-off", name = "Lib") };
            let other = testkit::node(&tree, &other).unwrap_or_else(|| panic!("{} {other}", lang.code));
            let has = |tree: &egui::accesskit::TreeUpdate, text: &str| testkit::node(tree, text).is_some();
            let why = t!("replacement-clash", name = "Lib", other = "Other");
            // The headline and the card say what is wrong, and nothing that the buttons under them contradict.
            assert!(has(&tree, &if pair { t!("pages-clash") } else { t!("pages-mismatch") }), "{}", lang.code);
            assert_eq!(has(&tree, &why), pair, "{} {why}", lang.code);
            assert!(!has(&tree, &app.report.as_ref().unwrap().issues[0].text), "{}", lang.code);
            assert_eq!(other.description() == Some(&format!("{why} {}", t!("pages-remove-tip", n = 1))), pair, "{} {:?}", lang.code, other.description());
            if pair {
                // The other mod's page: the same card, about the mod that can go back.
                let page = super::super::mod_page::page_for(app.report.as_ref().unwrap(), 1, Tab::Home);
                app.open_page(page);
                let tree = window.settle(&mut app);
                assert!(has(&tree, &why) && has(&tree, "Lib 2.0") && has(&tree, &t!("replacement-about")), "{}", lang.code);
                let _ = click(&tree, &button);
                app.close_page();
            }
            window.draw_with(&mut app, click(&tree, &button));
            let tree = window.settle(&mut app);
            let ask = app.ask.open.as_ref().unwrap();
            assert!(matches!(&ask.choices[0].fix, Fix::Rollback(_)));
            let text = &ask.choices[0].text;
            assert!(text.contains("Lib") && text.contains("2.0") && text.contains("1.0"));
            assert!(testkit::node(&tree, &t!("versions-risk")).is_some(), "{}", lang.code);
            let _ = click(&tree, &t!("replacement-apply"));
            assert_eq!(testkit::node(&tree, &t!("replacement-pin", version = "1.0")).unwrap().toggled(), Some(egui::accesskit::Toggled::True));
            window.draw_with(&mut app, click(&tree, &t!("common-cancel")));
            assert!(app.ask.open.is_none() && app.queue.tasks.is_empty());
        }
        crate::i18n::set("ru");
        let _ = std::fs::remove_dir_all(root);
    }

    /// «Исправить всё» takes no mod out of a clash before Modrinth has answered: an earlier version may mend it. With no
    /// answer at all, or none found, it does, as before.
    #[test]
    fn fix_all_waits_for_modrinth_in_a_clash() {
        let game = |online: Option<&str>| {
            let items = vec![testkit::fabric_mod("mods/land.jar", "land", "1", &[], &[("hills", "*")]), testkit::fabric_mod("mods/hills.jar", "hills", "1", &[], &[])];
            let mut r = crate::game::model::Report { profile: testkit::fabric_game(), items, online: online.map(String::from), ..Default::default() };
            r.issues = crate::game::checks::check(&r, &Default::default()).0;
            r
        };
        let out = || Some(vec![Fix::Backup("mods/hills.jar".into())]);
        let first = game(None);
        assert_eq!(first.issues.iter().filter_map(|i| Some(i.fix.as_ref()?.1.clone())).collect::<Vec<_>>(), out().unwrap(), "its own button is there");
        assert!(first.issues[0].off, "no «Исправить всё» for it alone");
        assert_eq!(fix_all(&first, &[]), None);
        assert_eq!(fix_all(&game(Some("")), &[]), out());
        assert_eq!(fix_all(&game(Some("no connection")), &[]), out());
        // Known to have no earlier version: the button stays in its place, and still waits for the answer.
        let mut again = game(None);
        again.keep_from(&game(Some("")));
        assert!(!again.issues[0].off);
        assert_eq!(fix_all(&again, &[]), None);
    }

    /// Forge for 1.12 with the mods of its time: nothing is said to be wrong with them, nor that all of it is checked.
    #[test]
    fn old_forge_does_not_promise_what_it_cannot_check() {
        use crate::game::scan;
        let root = testkit::game_folder("home-old-forge");
        let id = "1.12.2-forge1.12.2-14.23.5.2847";
        testkit::version(&root, id, r#"{"inheritsFrom":"1.12.2","libraries":[{"name":"net.minecraftforge:forge:1.12.2-14.23.5.2847"}]}"#);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.play.probed = 0.0;
        let p = app.profile().cloned().unwrap_or_default();
        for mods in [false, true] {
            if mods {
                testkit::zip(&root.join("mods/jei.jar"), &[("mcmod.info", "[]"), ("mezz/jei/Main.class", "x")]);
            }
            let mut r = scan::scan_local(&root, &p);
            scan::relations(&mut r);
            r.issues = crate::game::checks::check(&r, &HashMap::new()).0;
            app.report = Some(r);
            let tree = testkit::Window::new(&ctx, 900.0, 900.0).settle(&mut app);
            for (text, there) in [(t!("pages-state-ok"), true), (t!("pages-state-ok-old"), mods), (t!("pages-state-ok-text"), !mods)] {
                assert_eq!(testkit::node(&tree, &text).is_some(), there, "{mods}: {text}");
            }
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// The game without a loader beside one with Fabric, one folder of mods for both: it is ready, says that the mods
    /// will not work, and marks the world played with them, not the other one.
    #[test]
    fn a_game_without_a_loader_is_ready_and_says_the_mods_stay_out() {
        use crate::game::{checks, scan};
        let root = testkit::game_folder("home-plain");
        testkit::version(&root, "26.3", testkit::MOJANG);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.play.probed = 0.0;
        let p = app.profile().cloned().unwrap_or_default();
        assert!(p.plain(), "{p:?}");
        let mut r = scan::scan_local(&root, &p);
        r.items = vec![testkit::fabric_mod("a.jar", "a", "1.0", &[("fabricloader", ">=0.19.5")], &[])];
        let world = |name: &str, mods: Vec<String>| crate::world::mods::World { name: name.into(), known: true, played: 1, mods, ..Default::default() };
        r.worlds = vec![world("Modded", vec!["a".into()]), world("Clean", vec![])];
        scan::relations(&mut r);
        r.issues = checks::check(&r, &HashMap::new()).0;
        (app.reading, app.fresh) = (true, 5);
        app.report_arrived(root.clone(), 5, Box::new(r), true);
        let tree = testkit::Window::new(&ctx, 900.0, 900.0).settle(&mut app);
        for (text, there) in [
            (t!("pages-state-ok"), true),
            (t!("pages-state-ok-plain"), true),
            (t!("pages-state-ok-text"), false),
            (t!("pages-state-errors"), false),
            (t!("pages-home-world-plain"), true),
            (t!("pages-home-world-ok"), true),
        ] {
            assert_eq!(testkit::node(&tree, &text).is_some(), there, "{text}");
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn home_requires_a_confirmed_game_before_saying_ready() {
        use crate::game::{checks, model::Profile, scan};
        let root = testkit::game_folder("home-profile");
        for count in 0..=2 {
            if count > 0 {
                let id = ["fabric-loader-0.16.9-1.21.1", "quilt-loader-0.26.0-1.21.1"][count - 1];
                let dir = root.join("versions").join(id);
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join(format!("{id}.json")), r#"{"inheritsFrom":"1.21.1"}"#).unwrap();
            }
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            // The periodic launcher probe uses the process-wide root, outside this fixture.
            app.play.probed = 0.0;
            assert_eq!(app.profiles.len(), count);
            let p = app.profile().cloned().unwrap_or_default();
            assert_eq!(p.unconfirmed, count == 2);
            let mut r = scan::scan_local(&root, &p);
            scan::relations(&mut r);
            r.issues = checks::check(&r, &HashMap::new()).0;
            app.reading = true;
            app.fresh = 5;
            if count == 0 {
                let wrong = Profile { id: "old".into(), ..Default::default() };
                let mut other = r.clone();
                other.profile = wrong;
                app.report_arrived(root.clone(), 5, Box::new(other), true);
                app.report_arrived(root.clone(), 4, Box::new(r.clone()), true);
                assert!(app.reading && app.report.is_none());
            }
            let mut win = testkit::Window::new(&ctx, 900.0, 560.0);
            for done in [false, true] {
                app.report_arrived(root.clone(), 5, Box::new(r.clone()), done);
                assert!(app.report.is_some() && app.reading != done);
                let tree = win.settle(&mut app);
                let has = |s: String| testkit::node(&tree, &s).is_some();
                assert_eq!(has(t!("pages-state-ok")), count == 1);
                assert_eq!(has(t!("pages-state-ok-text")), count == 1);
                assert_eq!(has(t!("pages-state-missing")), count == 0);
                if count == 2 {
                    assert!(has(t!("scan-choose-game")));
                    assert!(!has(t!("pages-state-warns-text", how = "some")));
                }
            }
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// Six mods for another loader and two that lack one mod: two cards, two in the circle and in the menu. The button of
    /// several files asks, all ticked; the one of a single cause is «Исправить». A screen reader hears a card whole.
    #[test]
    fn one_cause_is_one_card_with_one_button() {
        crate::i18n::set("ru");
        let root = testkit::game_folder("one-cause");
        let ctx = egui::Context::default();
        let forge = crate::game::model::Profile { mc: "1.20.1".into(), loader: "forge".into(), loader_ver: "47.4.0".into(), ..Default::default() };
        let forge_mod = |id: &str| {
            let mut it = testkit::fabric_mod(&format!("mods/{id}.jar"), id, "1", &[("mekanism", "*")], &[]);
            (it.local.loaders, it.local.maven) = (vec!["forge".into()], true);
            it
        };
        for (fabric, users, cards) in [(6, 2, 2), (6, 0, 1), (0, 2, 1)] {
            let mut items: Vec<Item> = (0..fabric).map(|k| testkit::item(&format!("mods/m{k}.jar"), testkit::fabric(&format!("m{k}"), "1"))).collect();
            items.extend((0..users).map(|k| forge_mod(&format!("tools{k}"))));
            let mut r = crate::game::model::Report { profile: forge.clone(), items, online: Some(String::new()), ..Default::default() };
            crate::game::scan::relations(&mut r);
            r.issues = crate::game::checks::check(&r, &Default::default()).0;
            assert_eq!(r.issues.iter().filter(|i| i.level == Level::Error).count(), fabric + users);
            let mut app = App::before_check(&ctx, root.clone());
            (app.profiles, app.sel, app.report) = (vec![forge.clone()], 0, Some(r));
            app.scans += 1;
            let mut window = testkit::Window::new(&ctx, 1280.0, 959.0);
            let tree = window.settle(&mut app);
            let all: Vec<String> = tree.nodes.iter().filter_map(|(_, n)| n.label().or(n.value()).map(String::from)).collect();
            let has = |s: &str| all.iter().any(|l| l.contains(s));
            let how = if users > 0 { "off" } else { "all" };
            assert!(has(&t!("pages-state-errors-text", n = cards, how = how)), "{fabric} {users}: {all:?}");
            assert_eq!(has("6 модов сделаны для Fabric, а в этой игре Forge"), fabric > 0);
            assert_eq!(has("Не хватает мода «mekanism»"), users > 0);
            if fabric > 0 {
                assert_eq!(testkit::node(&tree, &t!("pages-home-fix-one")).is_some(), cards == 1);
                assert_eq!(testkit::node(&tree, &t!("pages-home-fix-all")).is_some(), cards == 2);
                let button = testkit::node(&tree, "Убрать 6 модов").unwrap();
                assert!(button.description().unwrap().contains("m0, m1, m2, m3, m4, m5"));
                window.press(&mut app, "Убрать 6 модов");
            } else {
                window.press(&mut app, "Выключить 2 мода");
            }
            window.settle(&mut app);
            let asked = app.ask.open.as_ref().expect("a question");
            let ticked = asked.choices.iter().filter(|c| c.on).count();
            assert_eq!(asked.fixes.len() + ticked, if fabric > 0 { fabric } else { users }, "{:?}", asked.fixes);
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// The smallest window shows three worlds in a row, as tall as each other though nothing is known of the mods of
    /// one, and with text at 200 % «Мои моды» scrolls whole: its head took all the height, and no mod could be seen.
    #[test]
    fn a_small_window_has_room_for_worlds_and_mods() {
        use egui::accesskit::{Role, TreeUpdate};
        crate::i18n::set("ru");
        let root = testkit::game_folder("home-small");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let world = |k: u64| crate::world::mods::World { name: format!("World {k}"), known: k != 1, played: 1000 - k, ..Default::default() };
        let items: Vec<Item> = (0..6).map(|k| testkit::item(&format!("mods/m{k}.jar"), testkit::fabric(&format!("m{k}"), "1.0"))).collect();
        app.report = Some(crate::game::model::Report { profile: testkit::fabric_game(), copy_of: vec![None; 6], items, worlds: (0..3).map(world).collect(), online: Some(String::new()), ..Default::default() });
        let tops = |t: &TreeUpdate, start: &str| -> Vec<(f64, f64)> {
            t.nodes.iter().map(|(_, n)| n).filter(|n| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with(start))).filter_map(|n| n.bounds()).map(|b| (b.y0, b.y1)).collect()
        };
        let cards = tops(&testkit::Window::new(&ctx, 900.0, 560.0).settle(&mut app), "World ");
        assert!(cards.len() == 3 && cards.iter().all(|c| (c.0 - cards[0].0).abs() < 0.5 && (c.1 - cards[0].1).abs() < 0.5), "{cards:?}");

        (app.tab, app.lists.tab) = (Tab::Mods, Tab::Mods);
        let mut w = testkit::Window::new(&ctx, 813.0, 418.0);
        w.settle(&mut app);
        let turn = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -300.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() };
        w.draw_with(&mut app, vec![egui::Event::PointerMoved(egui::pos2(500.0, 380.0)), turn]);
        for _ in 0..3 { w.settle(&mut app); }
        let rows = tops(&w.settle(&mut app), "m");
        assert!(rows.iter().filter(|r| r.0 >= 0.0 && r.1 <= 418.0).count() >= 4, "{rows:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// «Проверить снова» is over each list, reads the game as the first page's button does, and leaves the list where it
    /// was: the search, the ticks, how far it is scrolled.
    #[test]
    fn a_list_is_checked_again_from_its_own_page() {
        crate::i18n::set("ru");
        let root = testkit::game_folder("list-again");
        let put = |id: &str| {
            let about = format!(r#"{{"schemaVersion":1,"id":"{id}","name":"{id}","version":"1.0"}}"#);
            testkit::zip(&root.join(format!("mods/{id}.jar")), &[("fabric.mod.json", &about)]);
        };
        (0..30).for_each(|k| put(&format!("mod{k:02}")));
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut w = testkit::Window::new(&ctx, 1100.0, 700.0);
        app.run(Vec::new());
        while app.reading { w.settle(&mut app); }
        let again = t!("main-refresh");
        for tab in lists::TABS {
            (app.tab, app.lists.tab) = (tab, tab);
            assert!(testkit::node(&w.settle(&mut app), &again).is_some_and(|n| !n.is_disabled()), "{}", intro(tab).0);
        }
        (app.tab, app.lists.tab) = (Tab::Mods, Tab::Mods);
        // Tab comes to it from the kinds above and goes on to the row under it.
        let mut stops: Vec<(String, egui::accesskit::Rect)> = Vec::new();
        while stops.len() < 60 && stops.iter().rev().nth(1).is_none_or(|s| s.0 != again) {
            w.draw_with(&mut app, vec![egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
            let t = w.settle(&mut app);
            let n = t.nodes.iter().find(|(id, _)| *id == t.focus).map(|(_, n)| n);
            stops.push((n.and_then(|n| n.label()).unwrap_or_default().into(), n.and_then(|n| n.bounds()).unwrap_or_default()));
        }
        let [.., above, at, under] = &stops[..] else { panic!("{stops:?}") };
        assert!(at.0 == again && above.1.y1 <= at.1.y0 && at.1.y1 <= under.1.y0, "{above:?} {at:?} {under:?}");
        app.lists.filter = "mod".into();
        let ticked: std::collections::HashSet<_> = ["mod11", "mod12"].map(|id| root.join(format!("mods/{id}.jar"))).into();
        app.lists.checked = ticked.clone();
        w.settle(&mut app);
        let at = |t: &egui::accesskit::TreeUpdate| testkit::place(t, "mod12.jar").expect("its row").y0;
        let top = at(&w.settle(&mut app));
        let turn = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -300.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() };
        w.draw_with(&mut app, vec![egui::Event::PointerMoved(egui::pos2(700.0, 600.0)), turn]);
        for _ in 0..3 { w.settle(&mut app); }
        let before = at(&w.settle(&mut app));
        assert!(before < top - 100.0, "it is scrolled: {top} {before}");
        put("mod99");
        let scans = app.scans;
        w.press(&mut app, &again);
        assert!(app.reading);
        while app.reading {
            if let Some(b) = testkit::node(&w.draw(&mut app), &again) && app.reading { assert!(b.is_disabled(), "once is enough"); }
        }
        let t = w.settle(&mut app);
        assert!(app.scans > scans && app.report.as_ref().unwrap().items.iter().any(|it| it.local.id == "mod99"));
        assert!((at(&t) - before).abs() < 1.0, "{before} {}", at(&t));
        assert!(app.lists.filter == "mod" && app.lists.checked == ticked && app.tab == Tab::Mods);
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The button over a list stands whole beside the words, in each language, in the smallest window and with big text
    /// (there the window is fewer points wide).
    #[test]
    #[ignore] // switches the global language
    fn the_button_over_a_list_fits() {
        let root = testkit::game_folder("list-again-fits");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let items: Vec<Item> = (0..6).map(|k| testkit::item(&format!("mods/m{k}.jar"), testkit::fabric(&format!("m{k}"), "1.0"))).collect();
        app.report = Some(crate::game::model::Report { profile: testkit::fabric_game(), copy_of: vec![None; 6], items, online: Some(String::new()), ..Default::default() });
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            for (wide, tall) in [(900.0, 560.0), (782.0, 487.0), (692.0, 431.0), (600.0, 373.0)] {
                let mut w = testkit::Window::new(&ctx, wide, tall);
                for tab in lists::TABS {
                    (app.tab, app.lists.tab) = (tab, tab);
                    let t = w.settle(&mut app);
                    let what = format!("{} {wide} {}", lang.code, intro(tab).0);
                    let b = testkit::place(&t, &t!("main-refresh")).unwrap_or_else(|| panic!("{what}: no button"));
                    let words = testkit::place(&t, intro(tab).1).unwrap_or_else(|| panic!("{what}: no words"));
                    assert!((b.x1 - f64::from(wide - 28.0)).abs() < 3.0, "{what}: {b:?}");
                    assert!(words.x1 <= b.x0 && words.x1 - words.x0 > 120.0 && testkit::level(&t, intro(tab).1, &t!("main-refresh")), "{what}: {words:?} {b:?}");
                }
            }
        }
        crate::i18n::set("ru");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Only the home cards stop growing. The list uses the space up to the scrollbar.
    #[test]
    fn wide_windows_keep_the_page_together() {
        crate::i18n::set("ru");
        let root = testkit::game_folder("home-wide");
        for wide in [900.0_f32, 1280.0, 2077.0, 2600.0] {
            let right = (wide - 28.0).min(MENU_WIDE + 28.0 + HOME_MAX);
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            let issue = Issue { cause: None, level: Level::Error, text: "Мод только для игры".into(), fix: Some((t!("scan-fix-remove"), Fix::Backup("mods/a.jar".into()))), link: None, site: None, off: false };
            let mut it = testkit::item("mods/sodium.jar", testkit::fabric("sodium", "1.0"));
            it.current = Some(Default::default());
            app.report = Some(crate::game::model::Report { profile: testkit::fabric_game(), items: vec![it], copy_of: vec![None], issues: vec![issue], online: Some(String::new()), ..Default::default() });
            let mut window = testkit::Window::new(&ctx, wide, 959.0);
            let end = |t: &egui::accesskit::TreeUpdate, name: &str| testkit::node(t, name).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("«{name}»")).x1 as f32;
            let home = window.settle(&mut app);
            // Inside the card: its margin is 16 points.
            assert!((end(&home, &t!("scan-fix-remove")) - (right - 16.0)).abs() < 3.0, "{wide}: {}", end(&home, &t!("scan-fix-remove")));
            (app.tab, app.lists.tab) = (Tab::Mods, Tab::Mods);
            let build = window.settle(&mut app);
            let right = wide - 28.0;
            if wide >= 2077.0 {
                let y = |label: String| testkit::node(&build, &label).unwrap().bounds().unwrap().y0;
                assert!((y(t!("common-sort")) - y(t!("pages-view"))).abs() < 2.0);
            }
            assert!((end(&build, &t!("pages-build-add")) - right).abs() < 2.0, "{wide}: {}", end(&build, &t!("pages-build-add")));
            let row = t!("pages-row-name", name = "sodium", version = "1.0", known = "yes", on = "yes");
            assert!((end(&build, &row) - right).abs() < 2.0, "{wide}: {}", end(&build, &row));
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A page opens at its top, and is where it was left when one comes back to it: the lists, «Ещё», the catalog (with
    /// its filters beside the results and above them); a mod's page starts at its own top. They shared one place: a
    /// page opened scrolled as far as the one before it, and that one lost its place.
    #[test]
    fn each_page_keeps_its_own_place() {
        use crate::screens::{mod_page, settings};
        use egui::accesskit::{Role, TreeUpdate};
        crate::i18n::set("ru");
        let root = testkit::game_folder("page-places");
        std::fs::create_dir_all(root.join("config")).unwrap();
        for k in 0..2 {
            let keys: Vec<String> = (0..24).map(|n| format!("\"key{k}_{n:02}\": true")).collect();
            std::fs::write(root.join(format!("config/mod{k:02}.json")), format!("{{{}}}", keys.join(", "))).unwrap();
        }
        // Wide: the catalog's filters stand beside its results. At 900 points they are above.
        for (wide, tall) in [(1400.0, 620.0), (900.0, 560.0)] {
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            let items: Vec<Item> = (0..24)
                .map(|k| {
                    let mut it = testkit::item(&format!("mods/mod{k:02}.jar"), testkit::fabric(&format!("mod{k:02}"), "1.0"));
                    it.current = Some(crate::game::model::Remote { project: format!("p{k:02}"), ..Default::default() });
                    it
                })
                .collect();
            app.report = Some(crate::game::model::Report { profile: testkit::fabric_game(), copy_of: vec![None; 24], items, online: Some(String::new()), ..Default::default() });
            app.catalog.started = true;
            app.catalog_msg(crate::screens::catalog::Msg::Tags(Ok(Vec::new()))); // nothing asked of Modrinth
            app.catalog.hits = (0..16).map(|k| crate::net::modrinth::Hit { id: format!("h{k:02}"), title: format!("Hit {k:02}"), ..Default::default() }).collect();
            for k in ["p00", "p01"] {
                let body = format!("# Top of {k}\n\n{}", "A paragraph of a long page.\n\n".repeat(50));
                let info = crate::net::modrinth::PageInfo { id: k.into(), title: k.into(), body, ..Default::default() };
                app.page_msg(mod_page::Msg::Info(k.into(), Ok(Box::new(info))));
            }
            let mut window = testkit::Window::new(&ctx, wide, tall);
            // Where the top of what is shown is: a heading or a row, by its words.
            let content_left = if wide == 900.0 { MENU_COMPACT } else { MENU_WIDE };
            let y = |t: &TreeUpdate, words: &str| {
                let is = |n: &egui::accesskit::Node| n.role() != Role::MenuItem && (n.label() == Some(words) || n.value() == Some(words)) && n.bounds().is_some_and(|b| b.x0 > f64::from(content_left));
                t.nodes.iter().map(|(_, n)| n).filter(|n| is(n)).filter_map(|n| n.bounds()).map(|b| b.y0.round() as i32).min()
            };
            let wheel = |by: f32| {
                let turn = egui::Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -by), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: Default::default() };
                vec![egui::Event::PointerMoved(egui::pos2(700.0, tall - 60.0)), turn]
            };
            let row = t!("pages-row-name", name = "mod00", version = "1.0", known = "yes", on = "yes");
            type Open = Box<dyn Fn(&mut App)>;
            let page = |k: usize| -> Open {
                Box::new(move |a: &mut App| {
                    let p = mod_page::page_for(a.report.as_ref().expect("a report"), k, Tab::Mods);
                    a.open_page(p);
                })
            };
            let tune = |k: usize| -> Open {
                let file = root.join(format!("config/mod{k:02}.json"));
                Box::new(move |a: &mut App| {
                    let target = settings::Target::Mod { name: format!("mod{k:02}"), jar: None, files: vec![file.clone()] };
                    let loaded = settings::load(&a.root, &target);
                    a.open_tune(target.clone());
                    a.tune_loaded(target, loaded);
                })
            };
            let tab = |t: Tab| -> Open { Box::new(move |a: &mut App| a.tab = t) };
            let pages: Vec<(&str, Open, String)> = vec![
                ("the list", tab(Tab::Mods), row),
                ("a mod's page", page(0), "Top of p00".into()),
                ("another mod's page", page(1), "Top of p01".into()),
                ("«Ещё»", tab(Tab::More), t!("more-group-game")),
                ("the settings", Box::new(|a| a.open_settings()), t!("setup-title")),
                ("the accessibility", Box::new(|a| a.open_access()), t!("access-title")),
                ("the catalog", tab(Tab::Catalog), "Hit 00".into()),
                ("a mod's settings", tune(0), "Key0 00".into()),
                ("another mod's settings", tune(1), "Key1 00".into()),
            ];
            let show = |app: &mut App, window: &mut testkit::Window, k: usize| {
                (app.page.shown, app.tune, app.opts.open) = (None, None, None);
                pages[k].1(app);
                let t = window.settle(app);
                y(&t, &pages[k].2).unwrap_or_else(|| panic!("{wide}: {} shows «{}»", pages[k].0, pages[k].2))
            };
            // Where each is at first, each in a window of its own (nothing was scrolled there).
            let tops: Vec<i32> = (0..pages.len()).map(|k| show(&mut app, &mut window, k)).collect();
            let mut left = Vec::new();
            for (k, page) in pages.iter().enumerate() {
                assert_eq!(show(&mut app, &mut window, k), tops[k], "{wide}: {} opens at its top", page.0);
                for _ in 0..2 {
                    window.draw_with(&mut app, wheel(60.0 + 20.0 * k as f32));
                    window.settle(&mut app);
                }
                let t = window.settle(&mut app);
                let now = y(&t, &page.2).unwrap_or(i32::MIN);
                assert!(now < tops[k] - 20, "{wide}: {} does scroll: {} -> {now}", page.0, tops[k]);
                left.push(now);
            }
            for k in (0..pages.len()).rev() {
                assert_eq!(show(&mut app, &mut window, k), left[k], "{wide}: {} is where it was left", pages[k].0);
            }
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}
