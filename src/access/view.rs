//! «Специальные возможности» in the window: the section, a page from «Ещё», and the welcome that says once what the
//! system has on and that Modivi follows it. What is followed is worked out in `access`; colours and motion in `ui`.

use super::{Follow, Found, System, Wish};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::{App, Msg, Tab};
use eframe::egui::{self, Button, Rect, RichText, Sense, vec2};
use std::path::Path;

/// What is picked, what the system has on, and the welcome while it is open. One field of `App`.
pub struct Access {
    pub wish: Wish,
    pub system: System,
    welcome: Option<Welcome>,
    focused: bool, // the window had the keys in the frame before: coming back to it reads the system again
}

/// The welcome: what it lists, each with its tick (on: used in Modivi), and what was picked before it opened (an
/// item ticked again goes back to that).
struct Welcome {
    found: Vec<(Found, bool)>,
    reader: bool,
    before: (Wish, Option<usize>), // and the text size
    first: bool,                   // its first frame: «Продолжить» takes the keys
}

impl Access {
    /// Read at start, before the first frame: what the system has on and what is picked; the welcome, if due.
    /// `text`: the text size picked (`ui::Look`).
    pub fn load(root: &Path, text: Option<usize>) -> Access {
        let mut a = Access { wish: Wish::load(root), system: System::read(), welcome: None, focused: true };
        a.welcome_if_due(text);
        a
    }

    /// Opens the welcome if it was never shown and the system has something on; `text`: the text size picked.
    fn welcome_if_due(&mut self, text: Option<usize>) {
        if self.welcome.is_none() && self.wish.welcome_due(&self.system) {
            let found = self.system.found().into_iter().map(|f| (f, true)).collect();
            self.welcome = Some(Welcome { found, reader: self.system.reader, before: (self.wish, text), first: true });
        }
    }

    /// Whether the welcome is open: the tour and «Что нового» wait for it.
    pub fn welcoming(&self) -> bool {
        self.welcome.is_some()
    }

    /// How long a message at the bottom stays, in seconds; None: until it is closed. `undo`: it has a button to undo.
    pub fn message_life(&self, undo: bool) -> Option<f64> {
        self.wish.message_life(&self.system, undo)
    }

    /// Whether the player may need help to get about, as far as Modivi can tell: the system has something on that the
    /// welcome lists, a screen reader or help with the keys or the mouse; or something is picked in the section, the text
    /// (`text`, as `ui::Look` keeps it) bigger than usual too. Then the buttons that move the world's map and 3D view
    /// are shown until the player hides them (`world::map::moves_shown`, which adds a program that reads the window).
    pub fn needs(&self, text: Option<usize>) -> bool {
        self.system.any() || self.system.keys || self.wish.picked() || text.is_some_and(|t| t > 0)
    }

    /// Puts the contrast mode and "less motion" into the window.
    pub fn put(&self, ctx: &egui::Context) {
        follow(ctx, self.wish.contrast.with(self.system.contrast), self.wish.calm.with(self.system.calm));
    }
}

/// The words, icon and line about an item of the welcome.
fn described(found: Found) -> (Icon, String, String) {
    match found {
        Found::Contrast => (Icon::Contrast, t!("access-contrast"), t!("access-contrast.text")),
        Found::Text(n) => (Icon::TextSize, t!("access-welcome-text", n = n), t!("access-text.text")),
        Found::Calm => (Icon::Motion, t!("access-calm"), t!("access-calm.text")),
        Found::Notices(n) => (Icon::Message, t!("access-welcome-notices", n = n), t!("access-welcome-notices.text")),
    }
}

/// Which screen readers Modivi works with, on this system.
fn readers() -> String {
    if cfg!(windows) {
        t!("access-reader-windows")
    } else if cfg!(target_os = "macos") {
        t!("access-reader-mac")
    } else {
        t!("access-reader-linux")
    }
}

/// «Как в системе», then on and off in this part's own words. Each chip is named with its part for a screen reader:
/// three parts have a «Как в системе».
fn follow_chips(ui: &mut egui::Ui, group: &str, pick: &mut Follow, on: String, off: String) {
    ui.horizontal_wrapped(|ui| {
        for (value, label) in [(Follow::System, t!("common-as-system")), (Follow::On, on), (Follow::Off, off)] {
            let chip = chip(ui, *pick == value, &label);
            name_for_reader(&chip, || t!("common-pick", group = group, choice = label.as_str()));
            if chip.clicked() {
                *pick = value;
            }
        }
    });
}

/// A grey line under the choices saying what the system has on now.
fn now(ui: &mut egui::Ui, text: String) {
    ui.horizontal(|ui| {
        icons::show(ui, Icon::Check, 15.0, GREEN);
        ui.label(RichText::new(text).weak());
    });
}

/// An item of the welcome: icon, name and a line about it, and on the right what `add` puts (a tick, or nothing).
fn item(ui: &mut egui::Ui, icon: Icon, name: &str, about: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            ui.painter().rect_filled(r, 9.0, ACCENT.gamma_multiply(0.2));
            icons::paint(ui.painter(), r.shrink(8.0), icon, GREEN);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.add(egui::Label::new(RichText::new(name).strong()).wrap());
                ui.add(egui::Label::new(RichText::new(about).weak()).wrap());
                add(ui);
            });
        });
    });
    ui.add_space(6.0);
}

impl App {
    /// Each frame: the system read again when the window is come back to (in the background: on Linux and macOS
    /// that asks other programs). Nothing is asked while the window stays as it is.
    pub(crate) fn access_frame(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.focused);
        if focused && !self.access.focused {
            self.spawn(|| Msg::Access(System::read()));
        }
        self.access.focused = focused;
    }

    /// The system read again: what changed in it is followed, and the welcome opens if it is due now.
    pub(crate) fn access_came(&mut self, system: System) {
        if system == self.access.system {
            return;
        }
        self.access.system = system;
        self.access.put(&self.ctx);
        self.look.apply(&self.ctx, system.text_step());
        self.access.welcome_if_due(self.look.text);
    }

    /// Opens the section.
    pub(crate) fn open_access(&mut self) {
        self.sub_page(Tab::Access);
    }

    /// Puts what is picked (and the text size) into the window; true when something changed.
    fn access_show(&mut self, wish: Wish, text: Option<usize>) -> bool {
        let changed = (wish, text) != (self.access.wish, self.look.text);
        if wish != self.access.wish {
            self.access.wish = wish;
            self.access.put(&self.ctx);
        }
        if text != self.look.text {
            self.look.text = text;
            self.look.apply(&self.ctx, self.access.system.text_step());
        }
        changed
    }

    /// The same, and kept in the settings.
    fn access_keep(&mut self, wish: Wish, text: Option<usize>) {
        if self.access_show(wish, text) {
            self.access.wish.save(&self.root);
            self.look.save(&self.root);
        }
    }

    /// The section: contrast, text size, motion, messages, and a line about screen readers.
    pub(crate) fn access_page(&mut self, ui: &mut egui::Ui) {
        if sub_page_head(ui, Icon::Access, &t!("access-title"), &t!("access-about")) {
            self.sub_back();
        }
        self.access_controls(ui);
    }

    pub(crate) fn access_controls(&mut self, ui: &mut egui::Ui) {
        page_width(ui, 760.0);
        let system = self.access.system;
        let (mut wish, mut text) = (self.access.wish, self.look.text);
        let name = t!("access-contrast");
        section_card(ui, Icon::Contrast, &name, &t!("access-contrast.text"), |ui| {
            follow_chips(ui, &name, &mut wish.contrast, t!("access-on"), t!("access-off"));
            if system.contrast {
                now(ui, t!("access-contrast-system"));
            }
        });
        let name = t!("access-text");
        section_card(ui, Icon::TextSize, &name, &t!("access-text.text"), |ui| {
            text_steps(ui, &mut text, &name);
            if system.text_step() > 0 {
                now(ui, t!("access-text-system", n = (system.text * 100.0).round() as u32));
            }
            hint(ui, &t!("access-text.keys", key = crate::ui::command()));
        });
        let name = t!("access-calm");
        section_card(ui, Icon::Motion, &name, &t!("access-calm.text"), |ui| {
            follow_chips(ui, &name, &mut wish.calm, t!("access-always"), t!("access-never"));
            if system.calm {
                now(ui, t!("access-calm-system"));
            }
            hint(ui, &t!("access-calm-playful"));
        });
        section_card(ui, Icon::Message, &t!("access-messages"), &t!("access-messages.text"), |ui| {
            let stay = t!("access-stay");
            ui.horizontal(|ui| {
                let flip = switch(ui, wish.stay, true, &stay).tip(t!("access-stay.tip")).clicked();
                // The words switch it too, a bigger place to click; not a stop of Tab of their own (the switch is one).
                let words = ui.add(egui::Label::new(stay.as_str()).sense(Sense::CLICK)).on_hover_cursor(egui::CursorIcon::PointingHand);
                if flip || words.clicked() {
                    wish.stay = !wish.stay;
                }
            });
            // Windows keeps its own notifications longer: Modivi's messages too, unless untold.
            if let Some(secs) = system.longer() {
                ui.add_enabled_ui(!wish.stay, |ui| tick(ui, &mut wish.notices, t!("access-notices", n = secs)));
            }
        });
        section_card(ui, Icon::Access, &t!("access-reader"), &readers(), |ui| {
            if system.reader {
                now(ui, t!("access-reader-on"));
            }
        });
        self.access_keep(wish, text);
    }

    /// The welcome, over everything: what the system has on, each ticked to be used in Modivi; a screen reader only
    /// told about. «Продолжить» (or Enter, Esc) keeps what is ticked; the link opens the section. Shown once.
    pub(crate) fn welcome_window(&mut self, ctx: &egui::Context) {
        let Some(w) = &mut self.access.welcome else { return };
        let title = t!("access-title");
        let (mut done, mut more, mut ticked) = (false, false, false);
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(24).corner_radius(18.0);
        let modal = egui::Modal::new(egui::Id::unique("access-welcome")).area(modal_area(ctx, "access-welcome", &title)).frame(frame).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.vertical_centered(|ui| {
                // Its room goes to the items in a low window.
                if ctx.content_rect().height() >= 500.0 {
                    let (r, _) = ui.allocate_exact_size(vec2(68.0, 68.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 34.0, ACCENT.gamma_multiply(0.18));
                    icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(40.0, 40.0)), Icon::Access, GREEN);
                    ui.add_space(6.0);
                }
                ui.label(RichText::new(title.as_str()).size(22.0).strong());
            });
            ui.add_space(10.0);
            if !w.found.is_empty() {
                ui.label(t!("access-welcome-lead"));
                ui.add_space(4.0);
            }
            // The items scroll when the window is low (big text, many of them): the title and «Продолжить» stay in view.
            let list = giving_way(ui, f32::INFINITY, |ui, room| egui::ScrollArea::vertical().max_height(room).roomy(ui, |ui| {
                for (found, on) in &mut w.found {
                    let (icon, name, about) = described(*found);
                    item(ui, icon, &name, &about, |ui| {
                        let used = tick(ui, on, t!("access-welcome-use"));
                        name_for_reader(&used, || t!("access-welcome-use-for", what = name.as_str()));
                        ticked |= used.changed();
                    });
                }
                if w.reader {
                    item(ui, Icon::Access, &t!("access-welcome-reader"), &readers(), |_| {});
                }
            }));
            fade_below(ui, &list);
            ui.add_space(4.0);
            more = ui.link(t!("access-welcome-later")).clicked();
            ui.add_space(12.0);
            let words = RichText::new(t!("access-welcome-go")).strong().color(egui::Color32::WHITE);
            let go = Button::new((egui::Atom::grow(), words, egui::Atom::grow())).min_size(vec2(ui.available_width(), 40.0));
            let go = ui.add(filled(go, ACCENT));
            if std::mem::take(&mut w.first) {
                go.request_focus();
            }
            done = go.clicked();
        });
        crate::ui::fit::drawn(ctx, modal.response.layer_id, modal.response.rect.height());
        done |= modal.should_close();
        if !(ticked || done || more) {
            return;
        }
        // Each item unticked is not used: off, or at the usual size; ticked again, as it was before. Shown at once,
        // kept when the window closes.
        let Some(w) = &self.access.welcome else { return };
        let (mut wish, mut text) = w.before;
        for (found, on) in &w.found {
            match (found, on) {
                (_, true) => {}
                (Found::Contrast, false) => wish.contrast = Follow::Off,
                (Found::Calm, false) => wish.calm = Follow::Off,
                (Found::Text(_), false) => text = Some(0),
                (Found::Notices(_), false) => wish.notices = false,
            }
        }
        if done || more {
            wish.welcomed = true;
            self.access_keep(wish, text);
            self.access.welcome = None;
        } else {
            self.access_show(wish, text);
        }
        if more {
            self.open_access();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first window of whoever has big text and more switched on in the system, in as low a window as that makes:
    /// its title and its button are on screen.
    #[test]
    fn the_welcome_fits_a_low_window() {
        use crate::testkit::{self, Window, place};
        crate::i18n::set("ru");
        let root = testkit::game_folder("access-low");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(crate::game::model::Report { profile: testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        app.access.system = System { contrast: true, text: 1.25, calm: true, notice: Some(30), ..Default::default() };
        (app.access.wish.welcomed, app.access.welcome) = (false, None);
        app.access.welcome_if_due(None);
        for (wide, tall) in [(900.0, 560.0), (813.0, 418.0)] {
            let t = Window::new(&ctx, wide, tall).settle(&mut app);
            for name in [t!("access-title"), t!("access-welcome-go")] {
                let b = place(&t, &name).unwrap_or_else(|| panic!("«{name}»"));
                assert!(b.y0 >= 0.0 && b.y1 <= f64::from(tall), "{tall}: «{name}» at {b:?}");
            }
        }
        let _ = std::fs::remove_dir_all(root);
    }

    /// The buttons that move a world's map are for whoever the system or the section says may need help to get about:
    /// not for a plain start, nor for what is only switched off.
    #[test]
    fn who_needs_help_to_get_about() {
        let with = |wish: Wish, system: System| Access { wish, system, welcome: None, focused: true };
        let plain = with(Wish::default(), System::default());
        assert!(!plain.needs(None) && !plain.needs(Some(0)), "nothing on, the text as usual");
        assert!(plain.needs(Some(2)), "a bigger text picked");
        for system in [System { reader: true, ..Default::default() }, System { keys: true, ..Default::default() }, System { contrast: true, ..Default::default() }, System { text: 1.5, ..Default::default() }] {
            assert!(with(Wish::default(), system).needs(None), "{system:?}");
        }
        assert!(with(Wish { contrast: Follow::On, ..Default::default() }, System::default()).needs(None));
        assert!(with(Wish { stay: true, ..Default::default() }, System::default()).needs(None));
        assert!(!with(Wish { contrast: Follow::Off, calm: Follow::Off, notices: false, welcomed: true, ..Default::default() }, System::default()).needs(None), "only switched off");
    }
}
