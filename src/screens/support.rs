//! Optional support in More. A home note requires two successful changes and a return visit.
//! The 90-day cooldown is shared across installations and app updates.

use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::{App, Tab};
use crate::game::{model::Profile, prefs};
use eframe::egui::{self, Button, RichText};

/// A place to support Modivi with money: its name as it calls itself, and its page.
pub struct Link {
    pub name: &'static str,
    pub url: &'static str,
}

/// Where support with money goes: one line per platform. While this list is
/// empty, nothing about money is shown.
pub const LINKS: &[Link] = &[
    Link { name: "Ko-fi", url: "https://ko-fi.com/reoptima" },
    Link { name: "Patreon", url: "https://www.patreon.com/c/Reoptima" },
];

/// Modivi's page: where its star is, its issues and its translations.
const PAGE: &str = env!("CARGO_PKG_REPOSITORY");

/// The form for a report of an error, what it asks about this computer filled in: Modivi's version, the system, and the
/// game shown with its loader and launcher. The player sees all of it before it is sent. Never a path or a name: what
/// is not surely a version's number is left for the player to write (a version put together by hand is called anything).
/// GitHub fills in text fields so, not lists to choose from: hence a text field for the system (`bug.yml`).
pub(crate) fn bug_url(system: &str, game: Option<&Profile>) -> String {
    let number = |v: &str| v.starts_with(|c: char| c.is_ascii_digit()) && v.len() <= 32
        && v.split(['.', '-', '+', ' ']).all(|p| {
            let word = p.trim_end_matches(|c: char| c.is_ascii_digit());
            ["", "pre", "rc", "alpha", "beta", "snapshot", "release", "build", "mc"].contains(&word.to_lowercase().as_str())
                // A weekly snapshot: 25w14a.
                || (p.len() == 6 && p.as_bytes()[2] == b'w' && p.bytes().enumerate().all(|(i, b)| i == 2 || if i == 5 { b.is_ascii_lowercase() } else { b.is_ascii_digit() }))
        });
    let mut parts = Vec::new();
    if let Some(p) = game {
        if number(&p.mc) {
            parts.push(p.mc.clone());
        }
        if ["fabric", "quilt", "forge", "neoforge"].contains(&p.loader.as_str()) {
            let name = crate::game::model::loader_name(&p.loader);
            parts.push(if number(&p.loader_ver) { format!("{name} {}", p.loader_ver) } else { name.into() });
        }
        parts.push(if p.official() { "Minecraft Launcher" } else { crate::launcher::others::title(&p.launcher) }.into());
    }
    let mut url = format!("{PAGE}/issues/new?template=bug.yml&version={}&system={}", env!("CARGO_PKG_VERSION"), crate::net::enc(system));
    if !parts.is_empty() {
        url += &format!("&game={}", crate::net::enc(&parts.join(", ")));
    }
    url
}

/// Keep only enough local state to answer "second launch, two real changes?".
/// One queue task counts once, even if it updates a whole modpack.
const ACTIONS: u64 = 2;
const AGAIN: u64 = 90 * 24 * 60 * 60;

#[derive(Default)]
pub struct Support {
    seek: bool,
    copied: Option<f64>,
    returning: bool, // computed once per app window, not on changing game or tab
    actions: u64,
    shown: u64,
    note: Option<f64>,
    pending: Option<u64>, // only one worker runs at a time
}

impl Support {
    pub(crate) fn start(root: &std::path::Path) -> Self {
        let v = prefs::setting(root, prefs::SUPPORT);
        let shown = v["shown"].as_u64().unwrap_or_default();
        // Keep the last display time across upgrades, including older settings with a "never" flag.
        let returning = v["opened"] == true || v["since"].as_u64().unwrap_or_default() != 0 || shown != 0;
        let s = Self {
            returning,
            actions: v["actions"].as_u64().unwrap_or_default().min(ACTIONS),
            shown,
            ..Self::default()
        };
        if !returning {
            s.save(root);
        }
        s
    }

    fn save(&self, root: &std::path::Path) {
        prefs::save_setting(root, prefs::SUPPORT, serde_json::json!({
            "opened": true, "actions": self.actions, "shown": self.shown
        }));
    }

    /// Whether Modivi was opened before today's window.
    pub(crate) fn returning(&self) -> bool {
        self.returning
    }

    fn due(&self, now: u64) -> bool {
        self.returning && if self.shown == 0 {
            self.actions >= ACTIONS
        } else {
            now.saturating_sub(self.shown) >= AGAIN
        }
    }

    pub(crate) fn applied(&mut self, id: u64, result: &crate::queue::Applied) {
        let changed = result.batch.is_some() || result.freed > 0;
        let ok = !result.journal_failed && result.failed == 0 && result.dangers.is_empty();
        self.pending = (changed && ok).then_some(id);
    }

    pub(crate) fn checked(&mut self, root: &std::path::Path, id: u64, tasks: &[crate::queue::Task]) {
        if self.pending != Some(id) {
            return;
        }
        self.pending = None;
        if self.shown != 0 || self.actions >= ACTIONS {
            return;
        }
        if tasks.iter().any(|t| t.id == id && t.state == crate::queue::State::Done && t.failed() == 0 && !t.done.is_empty()) {
            self.actions += 1;
            self.save(root);
        }
    }
}

impl App {
    /// Opens «Ещё» at the card (the note's button, Ctrl+K).
    pub(crate) fn open_support(&mut self) {
        self.close_page();
        self.tab = Tab::More;
        self.support.seek = true;
    }

    /// «Сообщить об ошибке»: the form opens in the browser; Modivi itself sends nothing.
    pub(crate) fn tell_bug(&self) {
        let through = if crate::os::through_direct3d() { ", Direct3D" } else { "" };
        crate::os::open(bug_url(&(crate::os::version() + through), self.profile()));
    }

    /// Keep the actions together. Move them below the heading if the
    /// translated labels or the user's text size need more room.
    pub(crate) fn support_card(&mut self, ui: &mut egui::Ui) {
        let now = ui.input(|i| i.time);
        let copied = self.support.copied.is_some_and(|t| now - t < 2.0);
        if copied {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
        }
        let star = t!("support-star");
        let copy = t!("support-copy");
        let done = t!("support-copied");
        let idea = t!("support-idea");
        let bug = t!("support-bug");
        let mut labels = vec![star.as_str(), copy.as_str(), idea.as_str(), bug.as_str()];
        labels.extend(LINKS.iter().map(|l| l.name));
        let card = super::more::footer_row(ui, Icon::Heart, &t!("support-title"), &t!("support-about"), &labels, |ui| {
            let button = Button::new((icons::atom_white(Icon::Star, 15.0), RichText::new(&star).strong().color(egui::Color32::WHITE)));
            let first = ui.add(filled(button, ACCENT)).tip(t!("support-star.tip"));
            if first.clicked() {
                crate::os::open(PAGE);
            }
            let (icon, label) = if copied { (Icon::Check, done.as_str()) } else { (Icon::Copy, copy.as_str()) };
            if ui.button((icons::atom(icon, 15.0), label)).tip(t!("support-copy.tip")).clicked() {
                ui.ctx().copy_text(PAGE.to_owned());
                self.support.copied = Some(now);
                ui.ctx().request_repaint();
            }
            if ui.button((icons::atom(Icon::Message, 15.0), idea.as_str())).tip(t!("support-idea.tip")).clicked() {
                crate::os::open(concat!(env!("CARGO_PKG_REPOSITORY"), "/issues/new?template=idea.yml"));
            }
            if ui.button((icons::atom(Icon::Alert, 15.0), bug.as_str())).tip(t!("support-bug.tip")).clicked() {
                self.tell_bug();
            }
            // Keep the two platforms together if the last button would wrap alone.
            if ui.layout().main_wrap() && ui.available_size_before_wrap().x < super::more::buttons_width(ui, LINKS.iter().map(|link| link.name)) {
                ui.end_row();
            }
            for link in LINKS {
                if ui.button((icons::atom(Icon::Out, 15.0), link.name)).tip(t!("support-link-tip", name = link.name)).clicked() {
                    crate::os::open(link.url);
                }
            }
            first
        });
        if std::mem::take(&mut self.support.seek) {
            card.response.scroll_to_me(Some(egui::Align::Center));
            card.inner.request_focus();
        }
    }

    /// The rare note at the bottom of the first page. `calm`: nothing is red on the page, so it is a good moment.
    pub(crate) fn support_note(&mut self, ui: &mut egui::Ui, calm: bool) {
        let now = crate::time::now();
        if self.support.note.is_none() && !self.support.due(now) {
            return;
        }
        if LINKS.is_empty() || !calm || self.busy() || self.tour.is_some() || self.reading_news()
            || self.ask.open.is_some() || self.access.welcoming() || !ui.is_enabled() || ui.memory(|m| m.top_modal_layer().is_some())
        {
            return;
        }
        let time = ui.input(|i| i.time);
        let since = self.support.note.unwrap_or(time);
        let secs = anim(0.4);
        let k = if secs > 0.0 { ease(((time - since) as f32) / secs) } else { 1.0 };
        let (mut open, mut later) = (false, false);
        ui.add_space(14.0);
        let note = ui.scope(|ui| {
            ui.multiply_opacity(k);
            egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    icons::show(ui, Icon::Heart, 18.0, *RED);
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(t!("support-note")).wrap());
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            open = soft_button(ui, true, Some(Icon::Heart), &t!("support-note-open"), ACCENT).clicked();
                            later = ui.button(t!("support-note-later")).clicked();
                        });
                    });
                });
            });
        });
        // Do not use up the cooldown while this card is still below the fold.
        let visible = ui.clip_rect().intersect(note.response.rect).height();
        if self.support.note.is_none() && (visible >= 32.0 || open || later) {
            self.support.note = Some(time);
            self.support.shown = now;
            self.support.save(&self.root);
        }
        if self.support.note.is_some() && k < 1.0 {
            ui.ctx().request_repaint();
        }
        if open || later {
            self.support.note = None;
        }
        if open {
            self.open_support();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_launch_and_two_successful_batches() {
        use crate::queue::{Applied, Event, Game, Queue};
        use crate::apply::Fix;
        let root = crate::testkit::temp("support-counter");
        let mut s = Support::start(&root);
        let mut q = Queue::default();
        let game = Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: String::new() };
        let run = |s: &mut Support, q: &mut Queue, result: Applied| {
            let fixes = vec![Fix::Backup(root.join("a")), Fix::Backup(root.join("b"))];
            let id = q.push(crate::queue::Title::Updates(2), game.clone(), fixes.clone(), Default::default());
            for f in fixes {
                q.on(Event::Tried(id, Box::new(f), true));
            }
            s.applied(id, &result);
            q.on(Event::Applied(id, result));
            q.on(Event::Checked(id));
            s.checked(&root, id, &q.tasks);
            s.checked(&root, id, &q.tasks);
        };
        let ok = || Applied { batch: Some(root.join("backup")), ..Default::default() };
        run(&mut s, &mut q, Applied::default());
        run(&mut s, &mut q, Applied { failed: 1, ..ok() });
        run(&mut s, &mut q, Applied { journal_failed: true, ..ok() });
        run(&mut s, &mut q, Applied { dangers: vec!["blocked".into()], ..ok() });
        assert_eq!(s.actions, 0);
        run(&mut s, &mut q, ok());
        assert_eq!(s.actions, 1);
        let mut second = Support::start(&root);
        assert!(!second.due(100 * AGAIN), "one task and elapsed time are not enough");
        run(&mut second, &mut q, ok());
        assert!(second.due(100 * AGAIN), "the second task can finish on the second launch");
        run(&mut s, &mut q, ok());
        assert_eq!(s.actions, 2);
        assert!(!s.due(100 * AGAIN), "never on the first launch");
        let mut second = Support::start(&root);
        assert!(second.due(100 * AGAIN));
        second.shown = 100 * AGAIN;
        second.save(&root);
        let next = Support::start(&root);
        assert!(!next.due(101 * AGAIN - 1));
        assert!(next.due(101 * AGAIN));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn old_settings_keep_the_cooldown() {
        let root = crate::testkit::temp("support-legacy");
        prefs::save_setting(&root, prefs::SUPPORT, serde_json::json!({"since":1, "shown":20, "never":true}));
        let s = Support::start(&root);
        assert!(!s.due(AGAIN + 19));
        assert!(s.due(AGAIN + 20));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn note_on_return_and_support_card() {
        use crate::testkit::{self, Window};
        use egui::accesskit::{ActionRequest, TreeId};
        let root = testkit::game_folder("support-return");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let mut w = Window::new(&ctx, 1180.0, 1100.0);
        let profile = testkit::fabric_game();
        app.report = Some(crate::game::model::Report { profile, online: Some(String::new()), ..Default::default() });
        app.support.actions = ACTIONS;
        app.support.save(&root);
        w.settle(&mut app);
        assert_eq!(app.support.shown, 0, "no reminder on the first run");
        app.support = Support::start(&root);
        app.open_news();
        w.settle(&mut app);
        assert_eq!(app.support.shown, 0, "not behind the news");
        app.close_help_news();
        let tree = w.settle(&mut app);
        let name = t!("support-note-later");
        // The mod picker above can also have a "Not now" button.
        let target_node = tree.nodes.iter().rev().find(|(_, n)| n.label() == Some(name.as_str())).expect("visible home reminder").0;
        assert!(app.support.shown > 0);
        w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest {
            action: egui::accesskit::Action::Click, target_tree: TreeId::ROOT, target_node, data: None,
        })]);
        let hidden = w.settle(&mut app);
        assert!(app.support.note.is_none());
        assert!(testkit::node(&hidden, &t!("support-note-open")).is_none());
        let next = Support::start(&root);
        assert_eq!(next.shown, app.support.shown);
        assert!(!next.due(next.shown + AGAIN - 1));
        assert!(next.due(next.shown + AGAIN));
        app.open_support();
        let tree = w.settle(&mut app);
        for name in [t!("support-star"), t!("support-copy"), t!("support-idea"), t!("support-bug"), "Ko-fi".to_owned(), "Patreon".to_owned()] {
            assert!(testkit::node(&tree, &name).is_some(), "missing {name}");
        }
        assert_eq!(LINKS[0].url, "https://ko-fi.com/reoptima");
        assert_eq!(LINKS[1].url, "https://www.patreon.com/c/Reoptima");
        let _ = std::fs::remove_dir_all(root);
    }

    /// The form gets what is surely a version's number and the names of launchers and loaders, and nothing else.
    #[test]
    fn a_bug_report_names_no_one() {
        let game = |mc: &str, loader: &str, ver: &str, launcher: &str| Profile { mc: mc.into(), loader: loader.into(), loader_ver: ver.into(), launcher: launcher.into(), ..Default::default() };
        let filled = |p: &Profile| {
            let url = bug_url("Windows 11 (26300)", Some(p));
            url.split_once("&game=").expect("the game").1.replace("%2C", ",").replace("%20", " ").replace("%2B", "+")
        };
        let mut p = crate::testkit::fabric_game();
        (p.id, p.install, p.jar) = ("Сборка Васи".into(), "vasya".into(), Some("C:/Users/Vasya/a.jar".into()));
        assert_eq!(
            bug_url("Windows 11 (26300)", Some(&p)),
            format!("{PAGE}/issues/new?template=bug.yml&version={}&system=Windows%2011%20%2826300%29&game=26.3%2C%20Fabric%200.20.1%2C%20Minecraft%20Launcher", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(filled(&game("1.21.1", "neoforge", "21.1.95-beta", crate::launcher::others::PRISM)), "1.21.1, NeoForge 21.1.95-beta, Prism Launcher");
        for (mc, said) in [("25w14a", true), ("1.21-pre1", true), ("1.21.11-rc1", true), ("26.3-snapshot-2", true), ("1.14.2 Pre-Release 4", true), ("Мир Васи", false), ("1.20-vasya", false), ("2010vasya", false), ("", false)] {
            assert_eq!(filled(&game(mc, "", "", "")).contains(','), said, "{mc}");
        }
        assert_eq!(filled(&game("1.20.1", "vasyaloader", "1", "")), "1.20.1, Minecraft Launcher");
        assert_eq!(filled(&game("1.20.1", "forge", "47.vasya", "")), "1.20.1, Forge, Minecraft Launcher");
        assert!(!bug_url("macOS 15.4", None).contains("game="));
        // The form has fields by these names, and those GitHub fills in from the address.
        let form = include_str!("../../.github/ISSUE_TEMPLATE/bug.yml").replace('\r', "");
        for id in ["version", "system", "game"] {
            assert!(form.contains(&format!("type: input\n    id: {id}\n")), "{id}");
        }
    }

    /// The card's star and link lead to Modivi's own page on GitHub.
    #[test]
    fn page_is_github() {
        assert!(PAGE.starts_with("https://github.com/"));
    }
}
