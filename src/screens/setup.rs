//! «Настройки» of Modivi, a page behind «Ещё» and the gear at the top of the menu: the language, the theme, which
//! updates to offer, the check before them, the wait before deleting, Modivi's own updates, the game's memory and the
//! tour. The text's size is in «Специальные возможности» only; a line here leads there.

pub(crate) use super::setupflow::Part;
use super::setupflow;
use crate::apply::Fix;
use crate::game::prefs;
use crate::ui::*;
use crate::{App, Tab};
use eframe::egui::{self, RichText, vec2};

/// The page's state: the language settings (read while a list of languages is open) and the game's memory.
#[derive(Default)]
pub(crate) struct Setup {
    pub(crate) chosen: Option<Chosen>,
    pub(crate) memory: Memory,
    part: Part,
    draft: Option<&'static str>,
    pub(crate) card: String, // the graphics card that draws the window
    pub(crate) again: bool, // closing to be opened anew
    cards: Option<(Vec<crate::os::Card>, Card, Card)>, // the computer's; the choice Modivi started with, and the one made now
}

/// The graphics card chosen: as the system decides, the fast one, the light one.
type Card = Option<&'static str>;

fn saved_card(root: &std::path::Path) -> Card {
    ["fast", "light"].into_iter().find(|c| prefs::setting(root, prefs::CARD).as_str() == Some(c))
}

/// The language chosen in the settings (None: as the game and the system say), and the words for "as they say".
pub(crate) type Chosen = (Option<&'static crate::i18n::Lang>, String);

/// `Chosen`, from the settings file and the game's options: read once while a list of languages is open (`Setup::chosen`).
fn saved_language(root: &std::path::Path) -> Chosen {
    let saved = prefs::setting(root, prefs::LANG);
    let saved = saved.as_str().and_then(|c| crate::i18n::LANGS.iter().find(|l| l.code == c && crate::i18n::ready(c)));
    let (auto, source) = crate::i18n::auto(root);
    let name = crate::i18n::LANGS.iter().find(|l| l.code == auto).map_or("", |l| l.name);
    let auto_text = match source {
        crate::i18n::Source::Game => t!("setup-lang-game", name = name),
        crate::i18n::Source::System => t!("setup-lang-system", name = name),
        crate::i18n::Source::Default => t!("setup-lang-default", name = name),
    };
    (saved, auto_text)
}

/// The languages to pick from, each named in itself, with "as the game says" first. Some(None): back to
/// "as they say", Some(Some(code)): this one; None: nothing picked. In the settings and under the globe.
pub(crate) fn language_list(ui: &mut egui::Ui, root: &std::path::Path, chosen: &mut Option<Chosen>) -> Option<Option<&'static str>> {
    let (saved, auto_text) = chosen.get_or_insert_with(|| saved_language(root)).clone();
    let mut out = None;
    if ui.selectable_label(saved.is_none(), &auto_text).clicked() && saved.is_some() {
        out = Some(None);
    }
    for l in crate::i18n::LANGS.iter().filter(|l| crate::i18n::ready(l.code)) {
        if ui.selectable_label(saved.is_some_and(|s| s.code == l.code), l.name).clicked() && saved.is_none_or(|s| s.code != l.code) {
            out = Some(Some(l.code));
        }
    }
    out
}

/// How much memory the launcher lets the game take, picked the same way here and in «Игра тормозит?».
#[derive(Default)]
pub(crate) struct Memory {
    known: Option<(Option<u32>, u32)>, // MB: the game's, if the launcher has its installation; the computer's
    asked: bool,                       // being read, off the window's thread
    round: u64,                        // which reading: an answer from before `forget` is dropped
    pick: u32,                         // the GB picked
}

/// The memory as it was read: which reading, the game's and the computer's (MB).
pub(crate) type MemoryRead = (u64, Option<u32>, u32);

/// The game the memory is for: its version in the launcher, or another launcher's name; whether a new amount for it is in
/// the queue already.
pub(crate) struct MemoryOf {
    version: Option<String>,
    other: &'static str,
    queued: bool,
}

impl Memory {
    /// The launcher's settings may have changed, or another game is shown: read again when it is next looked at.
    pub(crate) fn forget(&mut self) {
        (self.known, self.asked) = (None, false);
        self.round += 1;
    }

    #[cfg(test)]
    pub(crate) fn pick_gb(&mut self, gb: u32) {
        self.pick = gb;
    }

    /// What the game may take now, the amounts that fit the computer, and the button: the change it asks for.
    pub(crate) fn choice(&mut self, ui: &mut egui::Ui, of: &MemoryOf) -> Option<Fix> {
        // Another launcher keeps its games' memory in its own settings.
        if !of.other.is_empty() {
            hint(ui, &t!("setup-memory-other", launcher = of.other));
            return None;
        }
        let Some((now, pc)) = self.known else {
            waiting(ui, &t!("main-loading"));
            return None;
        };
        let (Some(mb), Some(version)) = (now, &of.version) else {
            hint(ui, &t!("setup-memory-none"));
            return None;
        };
        let most = crate::launcher::official::gb_text(mb);
        ui.label(if pc > 0 { t!("setup-memory-now-pc", now = most, pc = (pc + 512) / 1024) } else { t!("setup-memory-now", now = most) });
        let steps = crate::launcher::official::memory_steps(pc);
        if steps.last().is_some_and(|&top| mb > top * 1024) {
            ui.add(egui::Label::new(RichText::new(t!("setup-memory-too-much")).color(ORANGE)).wrap());
        }
        if steps.is_empty() {
            hint(ui, &t!("common-memory-unknown"));
            return None;
        }
        ui.horizontal_wrapped(|ui| {
            for s in steps {
                let label = t!("setup-memory-gb", gb = s);
                let choice = chip(ui, self.pick == s, &label);
                choice_name(&choice, &t!("setup-memory-title"), &label);
                if choice.clicked() {
                    self.pick = s;
                }
            }
        });
        let gb = self.pick;
        if pc > 0 {
            memory_bar(ui, gb, mb, pc);
        }
        let text = if gb * 1024 == mb { t!("setup-memory-is", gb = gb) } else { t!("setup-memory-set", gb = gb) };
        let set = primary(ui, !of.queued && gb * 1024 != mb, &text, ACCENT).tip(t!("setup-memory-set.tip")).clicked();
        set.then(|| Fix::Memory { version: version.clone(), gb }) // asks first, and says to close the launcher
    }
}

/// A switch of how the window looks, with a line under it saying what it does. True when it was flipped.
fn look_switch(ui: &mut egui::Ui, on: &mut bool, name: &str, what: &str) -> bool {
    let flipped = ui.horizontal(|ui| {
        let flip = switch(ui, *on, true, name);
        // A reader reaching the switch by Tab hears what it does too.
        flip.ctx.accesskit_node_builder(flip.id, |n| n.set_description(what));
        // The words switch it too, a bigger place to click; not a stop of Tab of their own (the switch is one).
        let words = ui.add(egui::Label::new(RichText::new(name).strong()).sense(egui::Sense::CLICK)).on_hover_cursor(egui::CursorIcon::PointingHand);
        flip.clicked() || words.clicked()
    });
    hint(ui, what);
    *on ^= flipped.inner;
    flipped.inner
}

/// The computer's memory as a bar. The green part is what the game would get; it glides to the size picked, so
/// one sees how much is left for Windows. A thin mark shows what the game has now. `pick` in GB, the rest in MB.
fn memory_bar(ui: &mut egui::Ui, pick: u32, now: u32, pc: u32) {
    let total = pc as f32 / 1024.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), egui::Sense::hover());
    let shown = ui.ctx().animate_value_with_time(egui::Id::unique("memory-bar"), pick as f32, anim(0.4));
    let p = ui.painter();
    let font = egui::FontId::proportional(12.5);
    p.rect_filled(rect, 8.0, ui.visuals().extreme_bg_color);
    let game = egui::Rect::from_min_size(rect.min, vec2(rect.width() * (shown / total).clamp(0.0, 1.0), rect.height()));
    p.rect_filled(game, 8.0, ACCENT);
    if game.width() > 60.0 {
        p.text(game.left_center() + vec2(10.0, 0.0), egui::Align2::LEFT_CENTER, t!("setup-memory-gb", gb = pick), font.clone(), egui::Color32::WHITE);
    }
    p.text(rect.right_center() - vec2(10.0, 0.0), egui::Align2::RIGHT_CENTER, t!("setup-memory-gb", gb = (pc + 512) / 1024), font, ui.visuals().weak_text_color());
    let x = rect.left() + rect.width() * (now as f32 / pc as f32).clamp(0.0, 1.0);
    p.line_segment([egui::pos2(x, rect.top() - 3.0), egui::pos2(x, rect.bottom() + 3.0)], egui::Stroke::new(2.0, ui.visuals().strong_text_color()));
}

/// What was asked for on the page, done once it is drawn.
#[derive(Default)]
struct Asked {
    lang: Option<Option<&'static str>>,
    channel: Option<&'static str>,
    looked: bool,
    access: bool,
    tour: bool,
    waits: bool, // a wait before deleting switched on or off
    card: Option<Card>,
    reopen: bool,
}

impl App {
    /// Opens «Настройки»; the game's memory is read again from the launcher.
    pub(crate) fn open_settings(&mut self) {
        self.setup.memory.forget();
        self.place.forget();
        self.setup.draft = None;
        self.sub_page(Tab::Settings);
    }

    /// The same with one of its parts on top.
    pub(crate) fn open_settings_at(&mut self, part: Part) {
        self.open_settings();
        self.setup.part = part;
    }

    /// The page: a card for each part, as in «Специальные возможности».
    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        if sub_page_head(ui, Icon::Gear, &t!("setup-title"), &t!("setup-about")) {
            self.setup.draft = None;
            self.sub_back();
            return;
        }
        page_width(ui, 870.0);
        let tabs = ui.scope(|ui| setupflow::tabs(ui, &mut self.setup.part));
        self.spots.insert("setup-tabs", tabs.response.rect);
        let ctx = ui.ctx().clone();
        let mut asked = Asked::default();
        let (mut precheck, mut big) = (self.ask.precheck, self.ahead.big);
        match self.setup.part {
            Part::Mods => {
                self.learning.inline(ui, super::tour::Advice::Channel);
                section_card(ui, Icon::Up, &t!("setup-channel-title"), &t!("setup-channel-hint"), |ui| {
                    let Some(report) = &self.report else {
                        waiting(ui, &t!("main-loading"));
                        return;
                    };
                    let channel = report.channel.as_str();
                    let saved = if channel.is_empty() { "release" } else { channel };
                    let labels = [t!("setup-channel-release"), t!("setup-channel-beta"), t!("setup-channel-alpha")];
                    let tips = [t!("setup-channel-release.tip"), t!("setup-channel-beta.tip"), t!("setup-channel-alpha.tip")];
                    ui.horizontal_wrapped(|ui| {
                        for (i, c) in setupflow::CHANNELS.into_iter().enumerate() {
                            let picked = self.setup.draft.unwrap_or(saved) == c;
                            // At once, as every other choice here; only the early test versions wait for a word on them.
                            if chip(ui, picked, &labels[i]).tip(&tips[i]).clicked() {
                                self.setup.draft = (c == "alpha" && c != saved).then_some(c);
                                if c != saved && c != "alpha" {
                                    asked.channel = Some(c);
                                }
                            }
                        }
                    });
                    if let Some(c) = setupflow::preview(ui, saved, &mut self.setup.draft) {
                        asked.channel = Some(c);
                    }
                });
                section_card(ui, Icon::Check, &t!("setup-precheck-title"), &t!("setup-precheck-hint"), |ui| {
                    tick(ui, &mut precheck, t!("setup-precheck"));
                    ui.add_space(4.0);
                    ui.add_enabled_ui(precheck, |ui| {
                        tick(ui, &mut big, t!("setup-precheck-big"));
                        hint(ui, &t!("setup-precheck-big.hint"));
                    });
                });
                let mut parts = crate::net::auto();
                section_card(ui, Icon::Down, &t!("setup-parts-title"), &t!("setup-parts-hint"), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        tick(ui, &mut parts, t!("setup-parts"));
                        pill(ui, &t!("common-beta"), BLUE.gamma_multiply(0.22), ui.visuals().strong_text_color());
                    });
                    if parts {
                        hint(ui, &if crate::net::parts() { t!("setup-parts-on") } else { t!("setup-parts-off") });
                    }
                });
                if parts != crate::net::auto() {
                    crate::net::set_auto(parts);
                    prefs::save_setting(&self.root, prefs::PARTS, if parts { serde_json::Value::Null } else { false.into() });
                }
            }
            Part::Look => {
                section_card(ui, Icon::Contrast, &t!("setup-look-title"), &t!("setup-look-hint"), |ui| {
                    let before = self.look.theme;
                    ui.horizontal_wrapped(|ui| {
                        for (theme, icon, label) in [(ThemePick::System, Icon::Contrast, t!("setup-theme-system")), (ThemePick::Light, Icon::Sun, t!("setup-theme-light")), (ThemePick::Dark, Icon::Moon, t!("setup-theme-dark"))] {
                            let choice = chip_icon(ui, self.look.theme == theme, Some(icon), RichText::new(&label));
                            choice_name(&choice, &t!("setup-look-title"), &label);
                            if choice.clicked() {
                                self.look.theme = theme;
                            }
                        }
                    });
                    asked.looked = self.look.theme != before;
                    // The playful touches: their own switch, beside the look. Less motion stills them too: then a grey line
                    // says why they are not seen, and the switch still keeps the choice.
                    ui.add_space(8.0);
                    asked.looked |= look_switch(ui, &mut self.look.playful, &t!("setup-playful"), &t!("setup-playful.text"));
                    if calm() {
                        let why = if self.access.wish.calm == crate::access::Follow::On { t!("setup-playful-calm") } else { t!("setup-playful-system") };
                        hint(ui, &why);
                    }
                    ui.add_space(6.0);
                    asked.looked |= look_switch(ui, &mut self.look.festive, &t!("setup-festive"), &t!("setup-festive.text"));
                    ui.add_space(6.0);
                    let motion = t!("access-calm");
                    ui.horizontal_wrapped(|ui| {
                        use crate::access::Follow;
                        ui.set_row_height(34.0); // a chip's: the words stand in its middle
                        ui.label(&motion);
                        for (mode, label) in [(Follow::System, t!("common-as-system")), (Follow::On, t!("access-always")), (Follow::Off, t!("access-never"))] {
                            let active = self.access.wish.calm == mode;
                            let b = chip(ui, active, &label);
                            choice_name(&b, &motion, &label);
                            if b.clicked() && !active {
                                self.access.wish.calm = mode;
                                self.access.put(&ctx);
                                self.access.wish.save(&self.root);
                            }
                        }
                    });
                    // The text's size lives in «Специальные возможности», with the contrast mode and less motion.
                    ui.add_space(6.0);
                    egui::Sides::new().shrink_left().show(
                        ui,
                        |ui| {
                            icons::show(ui, Icon::TextSize, 18.0, ui.visuals().weak_text_color());
                            ui.add(egui::Label::new(t!("setup-access")).wrap());
                        },
                        |ui| asked.access = ui.button(t!("setup-access.open")).clicked(),
                    );
                });
                section_card(ui, Icon::Globe, &t!("setup-lang-title"), &t!("setup-lang-hint"), |ui| {
                    let (saved, auto_text) = self.setup.chosen.get_or_insert_with(|| saved_language(&self.root)).clone();
                    let shown = saved.map_or(auto_text, |l| l.name.to_string());
                    let list = egui::ComboBox::from_id_salt("lang").width(300.0).selected_text(shown).roomy(ui, |ui| asked.lang = language_list(ui, &self.root, &mut self.setup.chosen));
                    name_for_reader(&list.response, || t!("setup-lang-title"));
                });
                self.card_part(ui, &mut asked);
            }
            Part::Safety => {
                // Which kinds of deleting wait before their button opens: a tick each, with what goes and whether it comes back.
                section_card(ui, Icon::Trash, &t!("setup-wait-title"), &t!("setup-wait-hint"), |ui| {
                    for (k, (name, text)) in Waiting::DELETING.into_iter().zip([
                        (t!("setup-wait-copies"), t!("setup-wait-copies.text")),
                        (t!("setup-wait-space"), t!("setup-wait-space.text")),
                        (t!("setup-wait-worlds"), t!("setup-wait-worlds.text")),
                        (t!("setup-wait-trim"), t!("setup-wait-trim.text")),
                    ]) {
                        asked.waits |= self.wait_tick(ui, k, (&name, &text), &t!("setup-wait-title"));
                    }
                });
                // The same before a hint the game does not give (`world/hint.rs`).
                section_card(ui, Icon::Clock, &t!("setup-hint-wait-title"), &t!("setup-hint-wait-hint"), |ui| {
                    asked.waits |= self.wait_tick(ui, Waiting::Hints, (&t!("setup-hint-wait"), &t!("setup-hint-wait.text")), &t!("setup-hint-wait-title"));
                });
            }
            Part::Game => {
                let of = self.memory_of();
                section_card(ui, Icon::Chip, &t!("setup-memory-title"), &t!("setup-memory-hint"), |ui| fixes.extend(self.setup.memory.choice(ui, &of)));
                section_card(ui, Icon::Help, &t!("setup-tour-title"), "", |ui| {
                    asked.tour = ui.button((icons::atom(Icon::Help, 15.0), t!("setup-tour-again"))).tip(t!("setup-tour-again.tip")).clicked();
                });
                self.ai_part(ui);
                self.place_part(ui);
                crate::net::update_view::settings_part(ui, &mut self.update);
            }
        }
        if big != self.ahead.big {
            self.ahead_set(big);
        }
        self.settings_asked(&ctx, asked, precheck);
    }

    /// The game the memory is picked for. What the launcher and the computer say is read once, as the choice is first drawn.
    pub(crate) fn memory_of(&mut self) -> MemoryOf {
        let p = self.profile().cloned().unwrap_or_default();
        let version = p.official().then(|| p.id.clone()).filter(|v| !v.is_empty());
        let m = &mut self.setup.memory;
        if m.known.is_none() && !m.asked {
            m.asked = true;
            let (round, root, p) = (m.round, self.root.clone(), p.clone());
            self.spawn(move || {
                let now = if p.official() { crate::launcher::official::memory(&root, &p) } else { None };
                crate::Msg::Memory((round, now, crate::os::pc_memory()))
            });
        }
        let ours = |f: &Fix| matches!(f, Fix::Memory { version: v, .. } if Some(v) == version.as_ref());
        let queued = self.queue.waiting().any(|t| t.game.root == self.root && t.fixes.iter().any(ours));
        MemoryOf { queued, other: crate::launcher::others::title(&p.launcher), version }
    }

    /// The answer a test gives in place of the launcher's file and the computer.
    #[cfg(test)]
    pub(crate) fn memory_came(&mut self, now: Option<u32>, pc: u32) {
        self.memory_read((self.setup.memory.round, now, pc));
    }

    #[cfg(test)]
    pub(crate) fn open_setup_game(&mut self) {
        self.open_settings_at(Part::Game);
    }

    pub(crate) fn memory_read(&mut self, (round, now, pc): MemoryRead) {
        let m = &mut self.setup.memory;
        if round != m.round {
            return;
        }
        m.known = Some((now, pc));
        m.pick = crate::launcher::official::memory_start(now, pc);
        self.ctx.animate_value_with_time(egui::Id::unique("memory-bar"), 0.0, 0.0); // the bar grows in from empty
    }

    /// A kind of question that waits, ticked while it waits: its words, what it is before under them, its card's title
    /// for a screen reader. Whether it was changed.
    fn wait_tick(&mut self, ui: &mut egui::Ui, k: Waiting, (name, text): (&str, &str), card: &str) -> bool {
        let mut on = self.waits.on(k);
        let t = tick(ui, &mut on, name);
        name_for_reader(&t, || t!("setup-wait-name", card = card, what = name));
        t.ctx.accesskit_node_builder(t.id, |n| n.set_description(text));
        if t.changed() {
            self.waits.set(k, on);
        }
        // Under the words, not the box.
        let box_ = ui.spacing().icon_width + ui.spacing().icon_spacing;
        egui::Frame::new().inner_margin(egui::Margin { left: box_ as i8, ..Default::default() }).show(ui, |ui| hint(ui, text));
        ui.add_space(4.0);
        t.changed()
    }

    /// «Видеокарта»: where there are two, which of them draws the window. Only NVIDIA's driver lets a program choose; for the
    /// others it is Windows' own page.
    fn card_part(&mut self, ui: &mut egui::Ui, asked: &mut Asked) {
        let (cards, at_start, now) = self.setup.cards.get_or_insert_with(|| {
            let saved = saved_card(&self.root);
            (crate::os::cards(), saved, saved)
        });
        let (cards, at_start, now) = (cards.clone(), *at_start, *now);
        let (Some(light), true) = (cards.iter().find(|c| !c.nvidia), cards.len() > 1) else { return };
        section_card(ui, Icon::Card, &t!("setup-card-title"), &t!("setup-card-hint"), |ui| {
            if let Some(fast) = cards.iter().find(|c| c.nvidia) {
                ui.horizontal_wrapped(|ui| {
                    for (c, label) in [(None, t!("setup-card-system")), (Some("light"), t!("setup-card-light", name = light.name.as_str())), (Some("fast"), t!("setup-card-fast", name = fast.name.as_str()))] {
                        if chip(ui, now == c, &label).clicked() && now != c {
                            asked.card = Some(c);
                        }
                    }
                });
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(t!("setup-card-now", name = crate::os::card_name(&self.setup.card))).wrap());
            if now != at_start {
                ui.add_space(4.0);
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| ui.add(egui::Label::new(t!("setup-card-later")).wrap()),
                    |ui| asked.reopen = ui.add_enabled(!self.busy(), egui::Button::new(t!("setup-card-reopen"))).on_disabled_hover_text(t!("setup-card-reopen.busy")).clicked(),
                );
            }
            if cards.iter().all(|c| !c.nvidia) {
                hint(ui, &t!("setup-card-windows"));
                if ui.button(t!("setup-card-windows.open")).clicked() {
                    crate::os::open("ms-settings:display-advancedgraphics");
                }
            }
        });
    }

    /// Modivi closes and is opened anew, once this one has written its settings (`reopened`).
    fn reopen(&mut self, ctx: &egui::Context) {
        self.setup.again = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// This one closes, all it had to write is written: the new one starts, if that was asked for.
    pub(crate) fn reopened(&self) {
        if self.setup.again
            && let Ok(exe) = std::env::current_exe()
        {
            crate::start::let_go();
            let _ = std::process::Command::new(exe).args(crate::start::same_again()).spawn();
        }
    }

    fn save_update_channel(&mut self, channel: &str) {
        prefs::save_channel(&self.root, channel);
        if let Some(report) = &mut self.report {
            report.channel = channel.into();
        }
    }

    /// Does what was asked for on the page.
    fn settings_asked(&mut self, ctx: &egui::Context, asked: Asked, precheck: bool) {
        if precheck != self.ask.precheck {
            self.ask.precheck = precheck;
            prefs::save_setting(&self.root, prefs::PRECHECK, precheck.into());
            self.ahead_again();
        }
        if let Some(c) = asked.channel {
            self.save_update_channel(c);
            self.run(Vec::new());
        }
        if let Some(code) = asked.lang {
            self.set_language(ctx, code);
        }
        if asked.looked {
            self.look.apply(ctx, self.access.system.text_step());
            self.look.save(&self.root);
        }
        if asked.access {
            self.open_access();
        }
        if asked.tour {
            self.start_tour();
        }
        if asked.waits {
            self.waits.save(&self.root);
        }
        if let Some(c) = asked.card {
            prefs::save_setting(&self.root, prefs::CARD, c.map_or(serde_json::Value::Null, Into::into));
            self.setup.cards.iter_mut().for_each(|s| s.2 = c);
        }
        if asked.reopen {
            self.reopen(ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::model::Report, testkit::{self, Window, node}};
    use egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};

    fn click(tree: &TreeUpdate, label: &str) -> Vec<egui::Event> {
        let (target_node, _) = tree.nodes.iter().find(|(_, n)| n.supports_action(Action::Click) && n.label() == Some(label))
            .unwrap_or_else(|| panic!("no button for {label}"));
        vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *target_node, data: None })]
    }

    fn key(key: egui::Key) -> Vec<egui::Event> {
        vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }]
    }

    fn app_at(ctx: &egui::Context, root: &std::path::Path) -> App {
        let mut app = App::before_check(ctx, root.to_owned());
        app.profiles = vec![testkit::fabric_game()];
        app.sel = 0;
        app.report = Some(Report { profile: app.profiles[0].clone(), channel: "release".into(), online: Some(String::new()), ..Default::default() });
        app.open_settings();
        app.memory_came(Some(4096), 16384);
        app.setup.cards = Some((Vec::new(), None, None));
        app
    }

    /// The line under a tick starts under the tick's words.
    #[test]
    fn a_ticks_line_is_under_its_words() {
        crate::i18n::set("ru");
        let root = testkit::game_folder("setupflow-under");
        let ctx = egui::Context::default();
        let mut app = app_at(&ctx, &root);
        app.open_settings_at(Part::Safety);
        let page = Window::new(&ctx, 1280.0, 1400.0).settle(&mut app);
        let line = node(&page, &t!("setup-hint-wait.text")).and_then(|n| n.bounds()).unwrap();
        let name = t!("setup-wait-name", card = t!("setup-hint-wait-title"), what = t!("setup-hint-wait"));
        let tick = node(&page, &name).and_then(|n| n.bounds()).unwrap();
        assert!((line.x0 - tick.x0 - 18.0).abs() < 1.0, "{line:?} under {tick:?}"); // the box, and the gap after it
        let _ = std::fs::remove_dir_all(root);
    }

    /// The choices in a row are level with the words before them.
    #[test]
    fn the_choices_are_level_with_their_words() {
        crate::i18n::set("ru");
        let root = testkit::game_folder("setupflow-level");
        let ctx = egui::Context::default();
        let mut app = app_at(&ctx, &root);
        app.open_settings_at(Part::Look);
        let page = Window::new(&ctx, 1280.0, 2400.0).settle(&mut app);
        let motion = t!("access-calm");
        let chip = page.nodes.iter().filter_map(|(_, n)| n.label()).find(|l| l.contains(&motion) && l.contains(&t!("access-always"))).unwrap().to_string();
        assert!(testkit::level(&page, &motion, &chip));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn preview_cancel_tabs_waits_and_back() {
        let root = testkit::game_folder("setupflow-choices");
        let ctx = egui::Context::default();
        let mut app = app_at(&ctx, &root);
        let mut w = Window::new(&ctx, 900.0, 560.0);
        let page = w.settle(&mut app);
        for label in [t!("pages-tab-mods"), t!("setupflow-look"), t!("setupflow-safety"), t!("setupflow-game")] {
            assert!(page.nodes.iter().any(|(_, n)| n.role() == Role::Tab && n.label() == Some(&label)), "{label}");
        }
        // Beta goes at once, as every other choice here; the early test versions wait for «Применить» under their word.
        w.draw_with(&mut app, click(&page, &t!("setup-channel-beta")));
        let page = w.settle(&mut app);
        assert_eq!((app.setup.draft, prefs::load_channel(&root).as_str()), (None, "beta"));
        assert!(node(&page, &t!("setupflow-pending")).is_none(), "nothing waits");
        w.draw_with(&mut app, click(&page, &t!("setup-channel-alpha")));
        let pending = w.settle(&mut app);
        assert_eq!(app.setup.draft, Some("alpha"));
        assert!(node(&pending, &t!("setupflow-early")).is_some(), "said what they are");
        w.draw_with(&mut app, click(&pending, &t!("common-cancel")));
        assert!(app.setup.draft.is_none());
        let page = w.settle(&mut app);
        w.draw_with(&mut app, click(&page, &t!("setup-channel-alpha")));
        w.draw_with(&mut app, key(egui::Key::Escape));
        assert!(app.setup.draft.is_none());
        assert_eq!(prefs::load_channel(&root), "beta", "alpha not taken unasked");
        let page = w.settle(&mut app);
        w.draw_with(&mut app, click(&page, &t!("setupflow-safety")));
        let safety = w.settle(&mut app);
        assert_eq!(app.setup.part, Part::Safety);
        let trim = t!("setup-wait-name", card = t!("setup-wait-title"), what = t!("setup-wait-trim"));
        w.draw_with(&mut app, click(&safety, &trim));
        assert!(!Waits::load(&root).on(Waiting::Trim));
        assert!(app.waits.on(Waiting::Hints));
        let page = w.settle(&mut app);
        w.draw_with(&mut app, click(&page, &t!("setupflow-look")));
        let look = w.settle(&mut app);
        assert!(node(&look, &t!("setup-playful")).is_some());
        w.draw_with(&mut app, click(&look, &t!("setup-festive")));
        assert!(app.look == crate::ui::Look { festive: false, ..Default::default() } && crate::ui::Look::load(&root) == app.look);
        let look = w.settle(&mut app);
        w.draw_with(&mut app, click(&look, &t!("setup-access.open")));
        assert!(app.tab == Tab::Access);
        app.sub_back();
        assert!(app.tab == Tab::Settings && app.setup.part == Part::Look);
        let look = w.settle(&mut app);
        w.draw_with(&mut app, click(&look, &t!("setupflow-game")));
        let game = w.settle(&mut app);
        assert!(node(&game, &t!("setup-memory-title")).is_some());
        assert!(node(&game, &t!("setup-tour-again")).is_some());
        assert!(node(&game, &t!("update-section")).is_some());
        assert_eq!(prefs::load_channel(&root), "beta");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Press the real Apply button and persist its result, without starting the online scan.
    #[test]
    fn apply_channel_once() {
        let root = testkit::game_folder("setupflow-save");
        let ctx = egui::Context::default();
        let mut app = app_at(&ctx, &root);
        ctx.enable_accesskit();
        let draw = |draft: &mut Option<&'static str>, events| {
            let mut apply = None;
            let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                apply = setupflow::preview(ui, "release", draft);
            });
            out.textures_delta.clear();
            (apply, out.platform_output.accesskit_update.unwrap())
        };
        let mut draft = Some("alpha");
        let (apply, before) = draw(&mut draft, Vec::new());
        assert_eq!(apply, None);
        assert_eq!(prefs::load_channel(&root), "release");
        let (apply, _) = draw(&mut draft, click(&before, &t!("setupflow-apply")));
        assert_eq!(apply, Some("alpha"));
        assert_eq!(draft, None);
        app.save_update_channel(apply.unwrap());
        assert_eq!(prefs::load_channel(&root), "alpha");
        assert_eq!(app.report.as_ref().unwrap().channel, "alpha");
        assert_eq!(draw(&mut draft, Vec::new()).0, None);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore] // switches the global language
    fn settings_and_crashes_in_every_language() {
        let root = testkit::game_folder("setupflow-languages");
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let ctx = egui::Context::default();
            let mut app = app_at(&ctx, &root);
            let mut w = Window::new(&ctx, 900.0, 560.0);
            let check = |tree: &TreeUpdate| {
                for (_, n) in &tree.nodes {
                    if matches!(n.role(), Role::Button | Role::Tab | Role::CheckBox | Role::Switch | Role::Link)
                        && let Some(rect) = n.bounds()
                    {
                        assert!(rect.x1 <= 901.0, "{} {:?} {:?} {:?}", lang.code, n.role(), n.label(), rect);
                    }
                }
            };
            app.setup.draft = Some("alpha");
            for part in [Part::Mods, Part::Look, Part::Safety, Part::Game] {
                app.setup.part = part;
                let tree = w.settle(&mut app);
                check(&tree);
                if part == Part::Mods {
                    assert!(node(&tree, &t!("setupflow-pending")).is_some());
                }
            }
            app.tab = Tab::Crashes;
            let mut r = crate::screens::crashes::tests::report(&root);
            r.crashes[0].crashes[0].suspects[0].name = "Cloud Atlas Extended Edition ".repeat(6);
            app.report = Some(r);
            app.known_came("cloud".into(), Ok(crate::screens::crashes::tests::matches()));
            let tree = w.settle(&mut app);
            check(&tree);
            assert!(node(&tree, &t!("pages-crash-open-report")).is_some());
            assert!(node(&tree, &t!("crashflow-authors")).is_some());
            let mut failures = crate::screens::crashes::tests::fabric_failures(&root);
            failures.crashes.remove(0);
            app.report = Some(failures);
            let tree = w.settle(&mut app);
            check(&tree);
            assert!(node(&tree, &t!("pages-crash-hide")).is_some());
            assert!(node(&tree, &t!("crashflow-authors")).is_none());
            assert!(node(&tree, &t!("tour-crashes.github")).is_none());
        }
        crate::i18n::set("ru");
        std::fs::remove_dir_all(root).unwrap();
    }

    /// Drive egui with a clock. Reduced motion must show the actual final state on the same frame.
    #[test]
    #[ignore] // changes the process-wide motion preferences, run on its own
    fn flow_motion_and_keyboard() {
        let root = testkit::game_folder("setupflow-motion");
        let ctx = egui::Context::default();
        let mut app = app_at(&ctx, &root);
        let mut w = Window::new(&ctx, 900.0, 560.0);
        let page = w.settle(&mut app);
        let target_node = page.nodes.iter().find(|(_, n)| n.role() == Role::Tab && n.label() == Some(&t!("pages-tab-mods"))).unwrap().0;
        w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Focus, target_tree: TreeId::ROOT, target_node, data: None })]);
        w.draw_with(&mut app, key(egui::Key::ArrowRight));
        assert_eq!(app.setup.part, Part::Look);
        let look = w.draw_with(&mut app, key(egui::Key::Tab));
        assert_ne!(look.focus, target_node);
        let group = &crate::screens::crashes::tests::report(&root).crashes[0];
        let draw = |time: f64, part: Part| {
            let mut selected = part;
            let input = egui::RawInput { time: Some(time), screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 560.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                setupflow::tabs(ui, &mut selected);
                crate::screens::crashflow::timeline(ui, group);
            });
            out.textures_delta.clear();
            let rects: Vec<_> = out.shapes.iter().filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) => Some(r),
                _ => None,
            }).collect();
            let dots: Vec<_> = rects.iter().filter(|r| r.rect.size() == vec2(14.0, 14.0)).map(|r| r.fill).collect();
            let tab = rects.iter().find(|r| r.stroke.color == *GREEN && r.rect.width() > 30.0).unwrap().rect;
            (dots, tab, out.viewport_output[&egui::ViewportId::ROOT].repaint_delay)
        };
        let regular = crate::ui::Look { playful: false, ..Default::default() };
        regular.apply(&ctx, 0);
        crate::ui::follow(&ctx, false, false);
        assert_eq!(play(0.2), 0.0);
        let (start, left, _) = draw(10.0, Part::Mods);
        draw(10.01, Part::Look);
        let (mid, between, _) = draw(10.10, Part::Look);
        let (end, right, _) = draw(11.0, Part::Look);
        assert_eq!(end, [*GREEN, *RED, *RED, *RED]);
        assert_ne!(start, mid);
        assert_ne!(mid, end);
        assert!(left.left() < between.left() && between.left() < right.left());
        assert!(!draw(12.0, Part::Look).2.is_zero());
        crate::ui::follow(&ctx, false, true);
        assert_eq!(anim(0.51), 0.0);
        assert_eq!(draw(12.01, Part::Mods).1, left);
        crate::ui::follow(&ctx, false, false);
        crate::ui::Look::default().apply(&ctx, 0);
        std::fs::remove_dir_all(root).unwrap();
    }
}
