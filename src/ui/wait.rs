//! A question whose main button opens only after a few seconds, so what it does is read first; and the kinds of such
//! questions whose wait the player may switch off («Больше не ждать» under the button, «Настройки»): deleting for good,
//! and the hints the game does not give. The question itself is always asked.

use super::*;
use crate::game::prefs;
use serde_json::Value;
use std::path::Path;

/// What a question that waits is before: each kind's wait is switched off on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waiting {
    Copies, // deleting the copy of a change in «Что менял Modivi», for good
    Space,  // deleting what «Место на диске» frees, for good
    Worlds, // deleting copies of worlds, for good
    Trim,   // a world's chunks trimmed away (into a copy: the trim can be undone)
    Hints,  // a hint the game does not give (`world/hint.rs`): finding a block all over a world
}

impl Waiting {
    pub const ALL: [Waiting; 5] = [Waiting::Copies, Waiting::Space, Waiting::Worlds, Waiting::Trim, Waiting::Hints];
    /// The kinds of deleting: their card in «Настройки».
    pub const DELETING: [Waiting; 4] = [Waiting::Copies, Waiting::Space, Waiting::Worlds, Waiting::Trim];

    /// Its key in the settings (`prefs::NO_WAIT`).
    fn key(self) -> &'static str {
        match self {
            Waiting::Copies => "copies",
            Waiting::Space => "space",
            Waiting::Worlds => "worlds",
            Waiting::Trim => "trim",
            Waiting::Hints => "hints",
        }
    }
}

/// Which kinds wait: every one, unless switched off. The settings keep only the kinds that do not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Waits([bool; 5]); // by `Waiting`: true when it waits no more

impl Waits {
    pub fn load(root: &Path) -> Waits {
        let j = prefs::setting(root, prefs::NO_WAIT);
        let mut w = Waits::default();
        for k in Waiting::ALL {
            w.0[k as usize] = j[k.key()].as_bool() == Some(true);
        }
        w
    }

    pub fn save(&self, root: &Path) {
        let off: serde_json::Map<String, Value> = Waiting::ALL.iter().filter(|k| !self.on(**k)).map(|k| (k.key().to_string(), Value::Bool(true))).collect();
        prefs::save_setting(root, prefs::NO_WAIT, if off.is_empty() { Value::Null } else { Value::Object(off) });
    }

    /// Whether the question before this kind waits.
    pub fn on(&self, k: Waiting) -> bool {
        !self.0[k as usize]
    }

    pub fn set(&mut self, k: Waiting, on: bool) {
        self.0[k as usize] = !on;
    }
}

/// A button that may be pressed only after a wait (`left` of `wait` seconds), so a big change is read first: a thin
/// line along its foot fills up meanwhile. Also off when not `enabled`; off, it says `tip` on hover.
pub fn wait_button(ui: &mut egui::Ui, button: Button, enabled: bool, left: f64, wait: f64, tip: &str) -> egui::Response {
    let waiting = left > 0.0;
    // Pressed before its time: it shakes its head (±3 points, twice: playful), and says to wait while the pointer is on
    // it, the seconds left with why it waits.
    let key = ui.next_auto_id().with("too-early");
    let shake = kicked(ui.ctx(), key, play(NUDGE)).map_or(0.0, |k| 3.0 * (k * 2.0 * std::f32::consts::TAU).sin());
    let moved = egui::emath::TSTransform::from_translation(vec2(shake, 0.0));
    let resp = ui.with_visual_transform(moved, |ui| ui.add_enabled(enabled && !waiting, button)).inner;
    let early = enabled && waiting && resp.contains_pointer();
    if early && ui.input(|i| i.pointer.primary_clicked()) {
        kick(ui.ctx(), key);
        ui.ctx().data_mut(|d| d.insert_temp(key.with("said"), ()));
    }
    let said = early && ui.ctx().data(|d| d.get_temp::<()>(key.with("said"))).is_some();
    let resp = if said {
        resp.show_tooltip_ui(|ui| {
            ui.strong(t!("ui-wait-early", n = left.ceil() as u64));
            ui.label(tip);
        });
        resp
    } else {
        ui.ctx().data_mut(|d| d.remove::<()>(key.with("said"))); // the pointer left, or the wait is over
        resp.on_disabled_hover_text(tip)
    };
    if waiting {
        // Off and silent otherwise: a reader would not know it comes on by itself.
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(t!("ui-wait-button", n = left.ceil() as u64)));
        let r = resp.rect.translate(vec2(shake, 0.0)).shrink2(vec2(10.0, 4.0)); // its line shakes with it
        let done = (1.0 - left / wait) as f32;
        let foot = Rect::from_min_size(egui::pos2(r.left(), r.bottom() - 3.0), vec2(r.width(), 3.0));
        ui.painter().rect_filled(foot, 2.0, Color32::WHITE.gamma_multiply(0.18));
        ui.painter().rect_filled(foot.with_max_x(foot.left() + foot.width() * done), 2.0, Color32::WHITE.gamma_multiply(0.85));
    }
    resp
}

/// A question whose main button opens only after a wait, so what it changes is read first («Место на диске», the
/// look before saving settings, the world's trim).
pub struct WaitAsk<'a> {
    pub id: &'a str,
    pub icon: (Icon, Color32),
    pub title: &'a str,
    pub go: (Icon, &'a str, Color32), // the main button: its icon, words and colour (`ACCENT`, `RED` for good)
    pub can: bool,                     // whether it may be pressed once the wait is over
    pub left: f64,                     // seconds left of the wait, out of `wait`
    pub wait: f64,
    pub why: &'a str,                  // why it waits: its tip meanwhile
    pub back: (&'a str, Option<&'a str>), // the other button's words, and its tip
    /// A kind of question that waits, with the waits as they are: «Больше не ждать» under the buttons switches its wait off (and on
    /// again), from this question on. The caller keeps what it is then. None: it always waits.
    pub skip: Option<(Waiting, Waits)>,
}

/// The window of a `WaitAsk`: its icon and title, what `body` draws, then the main button (counting the seconds down)
/// and the other one. Some(true): the main one pressed; Some(false): the other one, Esc or a click outside; None: it
/// still asks.
pub fn wait_ask(ctx: &egui::Context, a: &mut WaitAsk, body: impl FnOnce(&mut egui::Ui)) -> Option<bool> {
    let mut answer = None;
    // A kind whose wait is off opens at once; the question is the same.
    let left = if a.skip.is_some_and(|(k, w)| !w.on(k)) { 0.0 } else { a.left };
    // A held key belongs to the button that opened the question. Neither the
    // answer nor the persistent skip checkbox should accept its auto-repeat.
    ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key {
        key: egui::Key::Enter | egui::Key::Space, pressed: true, repeat: true, ..
    })));
    let modal = egui::Modal::new(egui::Id::unique(a.id)).area(modal_area(ctx, a.id, a.title)).frame(egui::Frame::NONE);
    let resp = modal.show(ctx, |ui| {
        risen(ui, egui::Frame::popup(ui.style()).inner_margin(WINDOW_MARGIN), |ui| {
            ui.set_width(520.0);
            // Keep both answers and the optional checkbox outside the scrolling
            // content even when the title or the explanation wraps.
            crate::ui::giving_way(ui, f32::INFINITY, |ui, room| {
                egui::ScrollArea::vertical().id_salt("question-body").max_height(room).auto_shrink([false, true]).roomy(ui, |ui| {
                    ui.horizontal(|ui| {
                        icons::show(ui, a.icon.0, 22.0, a.icon.1);
                        ui.add(egui::Label::new(RichText::new(a.title).size(19.0).strong()).wrap());
                    });
                    body(ui);
                });
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let (icon, ok, color) = a.go;
                let text = if left > 0.0 { t!("ui-wait-ok", ok = ok, n = left.ceil() as i64) } else { ok.to_string() };
                let b = filled(Button::new((icons::atom_white(icon, 15.0), RichText::new(text).strong().color(Color32::WHITE))), color).min_size(vec2(180.0, 36.0)).corner_radius(10.0);
                if wait_button(ui, b, a.can, left, a.wait, a.why).clicked() {
                    answer = Some(true);
                }
                let back = ui.add(Button::new(a.back.0).min_size(vec2(0.0, 36.0)));
                let back = match a.back.1 {
                    Some(tip) => back.tip(tip),
                    None => back,
                };
                if a.skip.is_some() && ui.memory(|m| m.top_modal_layer()) == Some(ui.layer_id())
                    && ctx.data(|d| d.get_temp::<Vec<Opened>>(opened_key())).is_some_and(|windows|
                        windows.iter().any(|w| w.layer == ui.layer_id() && !w.inside))
                {
                    back.request_focus();
                }
                if back.clicked() {
                    answer = Some(false);
                }
            });
            if let Some((kind, waits)) = &mut a.skip {
                ui.add_space(4.0);
                let mut off = !waits.on(*kind);
                if tick(ui, &mut off, t!("ui-wait-skip")).tip(t!("ui-wait-skip.tip")).changed() {
                    waits.set(*kind, !off);
                }
            }
        })
    });
    super::fit::drawn(ctx, resp.response.layer_id, resp.response.rect.height());
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_millis(50)); // the seconds and the line on the button
    }
    if answer.is_none() && resp.should_close() {
        answer = Some(false);
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::accesskit::{Action, ActionRequest, Role, Toggled, TreeId, TreeUpdate};

    /// A question with a long list in the lowest window: its title, its buttons and «Больше не ждать» are on screen.
    #[test]
    fn a_long_question_fits_a_low_window() {
        let ctx = egui::Context::default();
        setup(&ctx);
        ctx.enable_accesskit();
        let mut last = None;
        for _ in 0..8 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(813.0, 418.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                let mut ask = WaitAsk {
                    id: "low", icon: (Icon::Trash, Color32::RED), title: "Confirm?",
                    go: (Icon::Trash, "Go", Color32::RED), can: true, left: 0., wait: 3.,
                    why: "", back: ("Cancel", None), skip: Some((Waiting::Hints, Waits::default())),
                };
                wait_ask(ui.ctx(), &mut ask, |ui| (0..40).for_each(|k| _ = ui.label(format!("line {k}"))));
            });
            out.textures_delta.clear();
            last = out.platform_output.accesskit_update.take();
        }
        crate::testkit::on_screen(&last.unwrap(), 418.0, &["Confirm?".into(), "Go".into(), "Cancel".into()]);
    }

    #[test]
    fn destructive_answers_require_a_fresh_key_even_without_the_delay() {
        use egui::{Event, Key};
        for kind in Waiting::DELETING {
            for key in [Key::Enter, Key::Space] {
                let ctx = egui::Context::default();
                setup(&ctx);
                ctx.enable_accesskit();
                let mut waits = Waits::default();
                waits.set(kind, false);
                let mut ask = WaitAsk {
                    id: "fresh", icon: (Icon::Trash, Color32::RED), title: "Confirm?",
                    go: (Icon::Trash, "Go", Color32::RED), can: true, left: 3., wait: 3.,
                    why: "", back: ("Cancel", None), skip: Some((kind, waits)),
                };
                let mut draw = |events| {
                    let mut answer = None;
                    let mut out = ctx.run_ui(egui::RawInput { events, ..Default::default() }, |ui| {
                        answer = wait_ask(ui.ctx(), &mut ask, |_| {});
                        focus_back(ui.ctx());
                    });
                    out.textures_delta.clear();
                    let tree = out.platform_output.accesskit_update.unwrap();
                    let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).and_then(|(_, n)| n.label()).unwrap_or("").to_string();
                    (answer, focused)
                };
                let press = |key, pressed, repeat| Event::Key { key, physical_key: None, pressed, repeat, modifiers: Default::default() };
                draw(vec![press(key, true, false)]);
                for _ in 0..4 { draw(vec![]); }
                assert_eq!(draw(vec![press(key, true, true)]), (None, "Cancel".into()));
                draw(vec![Event::Key { key: Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::SHIFT }]);
                for _ in 0..3 { draw(vec![]); }
                assert_eq!(draw(vec![press(key, true, true)]), (None, "Go".into()));
                draw(vec![press(key, false, false)]);
                assert_eq!(draw(vec![press(key, true, false)]).0, Some(true));
            }
        }
    }

    #[test]
    #[ignore] // changes the process-wide language
    fn confirmation_in_every_language() {
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let ctx = egui::Context::default();
            let mut app = crate::App::before_check(&ctx, crate::testkit::game_folder("low-confirm"));
            app.look.text = Some(4);
            app.look.apply(&ctx, 0);
            let mut win = crate::testkit::Window::new(&ctx, 813., 418.);
            win.settle(&mut app);
            app.space_ask(t!("history-delete-many", n = 16, size = "12 MB"), t!("history-delete-many.shared"),
                (0..16).map(|i| (format!("Mod {i}"), "Backup".into(), 101)).collect(), vec![], t!("history-delete-go"), Some(Waiting::Copies));
            let tree = win.settle(&mut app);
            assert!(tree.nodes.iter().any(|(id, n)| *id == tree.focus && n.label() == Some(&t!("common-cancel"))));
            win.draw_with(&mut app, vec![egui::Event::Key { key: egui::Key::Tab, pressed: true, repeat: false, modifiers: Default::default(), physical_key: None }]);
            let tree = win.settle(&mut app);
            let n = &tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap().1;
            assert_eq!(n.label(), Some(t!("ui-wait-skip").as_str()));
            let r = n.bounds().unwrap();
            assert!(r.y1 <= 416.0 && r.y0 >= 2.0 && r.x1 <= 811.0, "{} {r:?}", lang.code);
        }
        crate::i18n::set("ru");
    }

    /// Every kind waits until it is switched off, and only the kinds switched off are kept in the settings.
    #[test]
    fn waits_are_kept_by_kind() {
        let root = crate::testkit::temp("waits-kept");
        let mut w = Waits::load(&root);
        assert!(Waiting::ALL.iter().all(|k| w.on(*k)), "all wait at first");
        w.set(Waiting::Copies, false);
        w.save(&root);
        assert_eq!(prefs::setting(&root, prefs::NO_WAIT), serde_json::json!({ "copies": true }));
        let back = Waits::load(&root);
        assert_eq!(back, w);
        assert!(!back.on(Waiting::Copies) && back.on(Waiting::Space) && back.on(Waiting::Trim), "the others still wait");
        w.set(Waiting::Copies, true);
        w.save(&root);
        assert!(prefs::setting(&root, prefs::NO_WAIT).is_null(), "all waiting is how it starts: nothing kept");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The main button waits while its kind waits; «Больше не ждать» under it (a check box a reader hears by its words)
    /// switches the wait off for the kind, and the button opens at once. A question with no kind has no such tick.
    #[test]
    fn the_wait_switched_off_under_the_button() {
        crate::i18n::set("ru");
        let ctx = egui::Context::default();
        setup(&ctx);
        ctx.enable_accesskit();
        let frame = |a: &mut WaitAsk, events: Vec<egui::Event>| -> TreeUpdate {
            let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 700.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, ..Default::default() }, |ui| _ = wait_ask(&ui.ctx().clone(), a, |_| {}));
            out.textures_delta.clear();
            out.platform_output.accesskit_update.take().expect("AccessKit is on")
        };
        let go = |t: &TreeUpdate| t.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Удалить"))).map(|(_, n)| !n.is_disabled());
        let skip = |t: &TreeUpdate| t.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(t!("ui-wait-skip").as_str())).map(|(id, n)| (*id, n.toggled()));
        let mut a = WaitAsk {
            id: "test-ask",
            icon: (Icon::Trash, Color32::RED),
            title: "Удалить копию навсегда?",
            go: (Icon::Trash, "Удалить навсегда", Color32::RED),
            can: true,
            left: 3.0,
            wait: 3.0,
            why: "",
            back: ("Отмена", None),
            skip: Some((Waiting::Copies, Waits::default())),
        };
        let mut t = frame(&mut a, Vec::new());
        for _ in 0..3 {
            t = frame(&mut a, Vec::new());
        }
        assert_eq!(go(&t), Some(false), "it waits");
        a.left = 0.8;
        let one = frame(&mut a, vec![]);
        assert!(one.nodes.iter().any(|(_, n)| n.label() == Some("Удалить навсегда (1)") && n.description() == Some(&t!("ui-wait-button", n = 1))));
        a.left = 3.;
        let (id, ticked) = skip(&t).expect("«Больше не ждать» under the button");
        assert_eq!(ticked, Some(Toggled::False));
        frame(&mut a, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: id, data: None })]);
        assert_eq!(a.skip, Some((Waiting::Copies, Waits([true, false, false, false, false]))), "its kind waits no more; the caller keeps that");
        let t = frame(&mut a, Vec::new());
        assert_eq!(go(&t), Some(true), "the button opens at once, with the same question");
        assert_eq!(skip(&t).map(|s| s.1), Some(Some(Toggled::True)));
        a.skip = None;
        let t = frame(&mut a, Vec::new());
        assert_eq!(go(&t), Some(false), "no kind: it always waits");
        assert!(skip(&t).is_none(), "and has no tick");
    }
}
