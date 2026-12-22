//! The keys screen: the actions that get in each other's way on one key, each with a button for another key, the
//! keys shared without harm, and the window that takes the new key the way the game writes it. What is on the keys
//! and why two of them are fine together is `keys.rs`.

use crate::App;
use crate::apply::Fix;
use crate::game::keys::{Calm, Clash, Found, NONE, Whose, keypad_twin};
use crate::game::options;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Button, RichText, vec2};

/// A key of the window as the game writes it. egui gives the key where it is on the keyboard (`physical_key`), as
/// the game does: the same key whatever the keyboard layout.
fn game_key(k: egui::Key) -> Option<String> {
    use egui::Key as K;
    let name = match k {
        K::ArrowDown => "down",
        K::ArrowLeft => "left",
        K::ArrowRight => "right",
        K::ArrowUp => "up",
        K::Tab => "tab",
        K::Backspace => "backspace",
        K::Enter => "enter",
        K::Space => "space",
        K::Insert => "insert",
        K::Delete => "delete",
        K::Home => "home",
        K::End => "end",
        K::PageUp => "page.up",
        K::PageDown => "page.down",
        K::Comma => "comma",
        K::Backslash => "backslash",
        K::Slash => "slash",
        K::OpenBracket => "left.bracket",
        K::CloseBracket => "right.bracket",
        K::Backtick => "grave.accent",
        K::Minus => "minus",
        K::Period => "period",
        K::Plus => "keypad.add", // only the keypad's + is a key of its own
        K::Equals => "equal",
        K::Semicolon => "semicolon",
        K::Quote => "apostrophe",
        _ => {
            // Letters, digits and F1–F25: the game writes them as egui names them, in small letters.
            let n = k.name();
            let plain = n.len() == 1 && n.chars().all(|c| c.is_ascii_alphanumeric());
            let f = n.strip_prefix('F').and_then(|d| d.parse::<u8>().ok()).is_some_and(|d| (1..=25).contains(&d));
            return (plain || f).then(|| format!("key.keyboard.{}", n.to_lowercase()));
        }
    };
    Some(format!("key.keyboard.{name}"))
}

/// The keys screen's own state: the action whose key is being changed.
#[derive(Default)]
pub struct Keys {
    changing: Option<Changing>,
}

struct Changing {
    action: String,
    picked: Option<(String, String)>, // key, modifier
    held: Option<&'static str>,       // a modifier pressed alone: it is the key once let go
    mods: [bool; 3],                  // Shift, Ctrl, Alt in the last frame
    cancel: bool,
}

/// A key as on a keyboard: its name in a rounded box with a darker lower edge.
fn keycap(ui: &mut egui::Ui, text: &str, big: bool) -> egui::Response {
    let v = ui.visuals().clone();
    let font = if big { egui::FontId::proportional(21.0) } else { egui::TextStyle::Body.resolve(ui.style()) };
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, v.strong_text_color());
    let pad = if big { vec2(18.0, 10.0) } else { vec2(9.0, 4.0) };
    let size = vec2((galley.size().x + pad.x * 2.0).max(if big { 70.0 } else { 34.0 }), galley.size().y + pad.y * 2.0);
    let (rect, resp) = ui.allocate_exact_size(size + vec2(0.0, 3.0), egui::Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Label, true, text));
    if big {
        resp.ctx.accesskit_node_builder(resp.id, |n| n.set_live(egui::accesskit::Live::Polite));
    }
    let face = egui::Rect::from_min_size(rect.min, size);
    let p = ui.painter();
    p.rect_filled(face.translate(vec2(0.0, 3.0)), 7.0, v.widgets.noninteractive.bg_stroke.color);
    p.rect_filled(face, 7.0, v.widgets.inactive.weak_bg_fill);
    p.rect_stroke(face, 7.0, egui::Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color), egui::StrokeKind::Inside);
    p.galley(face.center() - galley.size() / 2.0, galley, v.strong_text_color());
    resp
}

/// Whose an action is, in a few words: "игра" or the mod's name.
fn whose_text(w: &Whose) -> String {
    match w {
        Whose::Game => t!("keys-whose-game"),
        Whose::Mod { name, .. } => name.clone(),
        Whose::Unknown => String::new(),
    }
}

fn calm_text(c: Calm) -> String {
    match c {
        Calm::Game => t!("keys-calm-game"),
        Calm::Sometimes => t!("keys-calm-sometimes"),
        Calm::Held => t!("keys-calm-held"),
        Calm::OneMod => t!("keys-calm-one-mod"),
        Calm::Gone => t!("keys-calm-gone"),
    }
}

/// What the window for a new key asks for.
enum Out {
    Keep,
    Close,
    Write(String), // the value to write: a key (with a modifier after a colon), or NONE
}

impl App {
    pub(crate) fn keys_view(&mut self, ui: &mut egui::Ui, fixes: &mut Vec<Fix>) {
        let back = sub_page_head(ui, Icon::Keyboard, &t!("keys-title"), &t!("keys-about"));
        let can = !self.play.running;
        let forge = self.report.as_ref().is_some_and(|r| matches!(r.profile.loader.as_str(), "forge" | "neoforge"));
        let Some(seen) = self.opts.seen.as_ref() else {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                crate::ui::spinner(ui);
                ui.label(t!("keys-reading"));
            });
            if back {
                self.close_options();
            }
            return;
        };
        let mut change = None;
        if seen.text.is_none() {
            hint(ui, &t!("keys-no-file"));
        } else {
            let f = &seen.keys;
            let real: Vec<&Clash> = f.real().collect();
            let calm: Vec<&Clash> = f.clashes.iter().filter(|c| c.calm.is_some()).collect();
            page_scroll(ui, "keys", |ui| {
                page_width(ui, PAGE_MAX);
                if real.is_empty() {
                    banner(ui, GREEN, &t!("keys-all-good"), &t!("keys-all-good.text"));
                } else {
                    caption(ui, &t!("keys-real", n = real.len()));
                    ui.add_space(2.0);
                    for c in &real {
                        ui.push_id(("clash", &c.key, &c.modifier), |ui| clash_card(ui, f, c, can, &mut change));
                    }
                }
                if !calm.is_empty() {
                    ui.add_space(12.0);
                    egui::CollapsingHeader::new(t!("keys-calm", n = calm.len())).id_salt("keys-calm").show(ui, |ui| {
                        hint(ui, &t!("keys-calm.text"));
                        ui.add_space(4.0);
                        for c in &calm {
                            calm_card(ui, f, c);
                        }
                    });
                }
                ui.add_space(14.0);
                hint(ui, &t!("keys-where"));
            });
        }
        if let Some(action) = change {
            self.opts.keys.changing = Some(Changing { action, picked: None, held: None, mods: [false; 3], cancel: false });
        }
        // The window for a new key.
        let out = match (&mut self.opts.keys.changing, self.opts.seen.as_ref()) {
            (Some(ch), Some(seen)) => change_window(ui.ctx(), ch, &seen.keys, can, forge),
            _ => Out::Keep,
        };
        match out {
            Out::Keep => {}
            Out::Close => self.opts.keys.changing = None,
            Out::Write(value) => {
                if let Some(ch) = self.opts.keys.changing.take() {
                    fixes.push(options::change(&[(&format!("key_{}", ch.action), &value)]));
                }
            }
        }
        if back {
            self.opts.keys.changing = None;
            self.close_options();
        }
    }
}

/// Actions that get in each other's way on one key: the key, and each action with whose it is and a button
/// to give it another key.
fn clash_card(ui: &mut egui::Ui, f: &Found, c: &Clash, can: bool, change: &mut Option<String>) {
    tinted(ui, ORANGE, |ui| {
        ui.horizontal(|ui| {
            keycap(ui, &f.key_name(&c.key, &c.modifier), false);
            ui.add_space(4.0);
            ui.label(RichText::new(t!("keys-clash", n = c.actions.len())).strong());
        });
        ui.add_space(4.0);
        for a in &c.actions {
            ui.push_id(a, |ui| {
                egui::Sides::new().shrink_left().show(
                    ui,
                    |ui| {
                        bullet(ui, ORANGE);
                        ui.add(egui::Label::new(RichText::new(f.name(a)).strong()).truncate());
                        let whose = whose_text(&f.whose(a));
                        if !whose.is_empty() {
                            ui.add(egui::Label::new(RichText::new(whose).weak()).truncate());
                        }
                    },
                    |ui| {
                        let tip = if can { t!("keys-change-button.tip") } else { t!("common-close-game-first") };
                        let b = ui.add_enabled(can, Button::new((icons::atom(Icon::Keyboard, 15.0), t!("keys-change-button")))).tip(&tip).on_disabled_hover_text(tip);
                        if b.clicked() {
                            *change = Some(a.clone());
                        }
                    },
                );
            });
        }
    });
    ui.add_space(4.0);
}

/// Keys shared without harm: the key, the actions, and why that is fine.
fn calm_card(ui: &mut egui::Ui, f: &Found, c: &Clash) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            keycap(ui, &f.key_name(&c.key, &c.modifier), false);
            let names: Vec<String> = c.actions.iter().map(|a| {
                let whose = whose_text(&f.whose(a));
                if whose.is_empty() { t!("common-quote", text = f.name(a)) } else { t!("keys-action-of", action = f.name(a), whose = whose) }
            }).collect();
            ui.add(egui::Label::new(names.join(&t!("common-list-sep"))).wrap());
        });
        if let Some(why) = c.calm {
            ui.add(egui::Label::new(RichText::new(calm_text(why)).small().weak()).wrap());
        }
    });
}

/// Takes the key pressed while the window is open: a key of the keyboard, the middle or a side mouse button, or
/// Shift, Ctrl or Alt alone (once let go). Keys pressed meanwhile do nothing else in the window.
fn capture(ctx: &egui::Context, ch: &mut Changing, forge: bool) -> Option<(String, String)> {
    let mut got = None;
    let on_button = ctx.memory(|m| m.focused().zip(m.top_modal_layer()))
        .is_some_and(|(id, layer)| ctx.read_response(id).is_some_and(|r| r.layer_id == layer));
    ctx.input_mut(|i| {
        let m = i.modifiers;
        let mut other = false;
        let cancel = &mut ch.cancel;
        i.events.retain(|e| match e {
            egui::Event::Key { key: egui::Key::Enter | egui::Key::Space, .. } if on_button && m.is_none() => true,
            egui::Event::Key { key: egui::Key::Tab, .. } if !m.ctrl && !m.alt => true,
            egui::Event::Key { key, physical_key, pressed, repeat, .. } => {
                if *pressed && !*repeat {
                    let k = physical_key.unwrap_or(*key);
                    other = true;
                    if k == egui::Key::Escape {
                        *cancel = true;
                    } else if let Some(name) = game_key(k) {
                        // Forge and NeoForge keep a key with Shift, Ctrl or Alt held as a key of its own.
                        let with = if !forge { "" } else if m.ctrl { "CONTROL" } else if m.shift { "SHIFT" } else if m.alt { "ALT" } else { "" };
                        got = Some((name, with.to_string()));
                    }
                }
                false
            }
            egui::Event::Text(_) => false,
            egui::Event::PointerButton { button, pressed: true, .. } => {
                let mouse = match button {
                    egui::PointerButton::Middle => Some("key.mouse.middle"),
                    egui::PointerButton::Extra1 => Some("key.mouse.4"),
                    egui::PointerButton::Extra2 => Some("key.mouse.5"),
                    _ => None,
                };
                if let Some(k) = mouse {
                    got = Some((k.to_string(), String::new()));
                    other = true;
                }
                true
            }
            _ => true,
        });
        let now = [m.shift, m.ctrl, m.alt];
        if other {
            ch.held = None;
        } else {
            for (k, name) in ["key.keyboard.left.shift", "key.keyboard.left.control", "key.keyboard.left.alt"].into_iter().enumerate() {
                if now[k] && !ch.mods[k] {
                    ch.held = Some(name);
                }
                if !now[k] && ch.mods[k] && ch.held == Some(name) {
                    got = Some((name.to_string(), String::new()));
                    ch.held = None;
                }
            }
        }
        ch.mods = now;
    });
    got
}

/// The window for a new key: press it, see whether it is free (and what has it if not), or pick a free one.
fn change_window(ctx: &egui::Context, ch: &mut Changing, f: &Found, can: bool, forge: bool) -> Out {
    if let Some(k) = capture(ctx, ch, forge) {
        ch.picked = Some(k);
    }
    // Shift, Ctrl and Alt alone come only as the state of the modifiers; egui draws a frame when it changes.
    let now = f.key_of(&ch.action).map(|b| (b.key.clone(), b.modifier.clone()));
    let mut out = Out::Keep;
    let whose = whose_text(&f.whose(&ch.action));
    let title = if whose.is_empty() { t!("keys-change", action = f.name(&ch.action)) } else { t!("keys-change.of", action = f.name(&ch.action), whose = whose) };
    let resp = egui::Modal::new(egui::Id::unique("keys-change")).area(crate::ui::modal_area(ctx, "keys-change", &title)).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.add(egui::Label::new(RichText::new(title).size(18.0).strong()).wrap());
        ui.add(egui::Label::new(t!("keys-change.text")).wrap());
        ui.add_space(10.0);
        ui.vertical_centered(|ui| {
            let shown = match &ch.picked {
                Some((k, m)) => f.key_name(k, m),
                None => now.as_ref().map_or_else(|| "…".to_string(), |(k, m)| f.key_name(k, m)),
            };
            keycap(ui, &shown, true);
        });
        ui.add_space(6.0);
        match &ch.picked {
            None => {
                ui.label(RichText::new(t!("keys-change-waiting")).weak());
            }
            Some(p) if Some(p) == now.as_ref() => {
                ui.label(RichText::new(t!("keys-change-same")).weak());
            }
            Some((k, m)) => {
                let users: Vec<String> = f.users(k, m).into_iter().filter(|a| *a != ch.action).map(|a| t!("common-quote", text = f.name(a))).collect();
                if users.is_empty() {
                    ui.label(RichText::new(t!("keys-change-free")).color(GREEN));
                } else {
                    let names: Vec<&str> = users.iter().map(String::as_str).collect();
                    ui.add(egui::Label::new(RichText::new(t!("keys-change-taken", n = users.len(), names = short_list(&names, 3))).color(ORANGE)).wrap());
                }
            }
        }
        // A key of the number pad comes as its twin of the main keys: the pad's own is offered next to it.
        if let Some(pad) = ch.picked.as_ref().filter(|(_, m)| m.is_empty()).and_then(|(k, _)| keypad_twin(k)) {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t!("keys-change-keypad")).small().weak());
                if chip(ui, false, &f.key_name(pad, "")).clicked() {
                    ch.picked = Some((pad.to_string(), String::new()));
                }
            });
        }
        let free = f.free(8);
        if !free.is_empty() {
            ui.add_space(8.0);
            ui.label(RichText::new(t!("keys-change-free-keys")).small().weak());
            ui.horizontal_wrapped(|ui| {
                for k in free {
                    let picked = ch.picked.as_ref().is_some_and(|(p, m)| p == k && m.is_empty());
                    if chip(ui, picked, &f.key_name(k, "")).clicked() {
                        ch.picked = Some((k.to_string(), String::new()));
                    }
                }
            });
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let ready = ch.picked.as_ref().filter(|p| Some(*p) != now.as_ref());
            if primary(ui, can && ready.is_some(), &t!("keys-change-ok"), ACCENT).clicked()
                && let Some((k, m)) = ready
            {
                out = Out::Write(if m.is_empty() { k.clone() } else { format!("{k}:{m}") });
            }
            let unbound = now.as_ref().is_some_and(|(k, _)| k != NONE);
            if ui.add_enabled(can && unbound, Button::new(t!("keys-change-none"))).tip(t!("keys-change-none.tip")).clicked() {
                out = Out::Write(NONE.to_string());
            }
            if ui.button(t!("common-cancel")).clicked() {
                out = Out::Close;
            }
        });
    });
    if matches!(out, Out::Keep) && (ch.cancel || resp.should_close()) {
        out = Out::Close;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::keys::{Bind, binds};

    #[test]
    fn focused_button_owns_enter_and_space() {
        let ctx = egui::Context::default();
        let mut change = Changing { action: "sample".into(), picked: None, held: None, mods: [false; 3], cancel: false };
        for key in [None, None, Some(egui::Key::Enter), Some(egui::Key::Space)] {
            let events = key.into_iter().map(|key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }).collect();
            ctx.run_ui(egui::RawInput { events, ..Default::default() }, |_| {
                assert!(capture(&ctx, &mut change, true).is_none());
                egui::Modal::new(egui::Id::unique("binding-test")).show(&ctx, |ui| ui.button("button").request_focus());
            }).textures_delta.clear();
        }
    }

    #[test]
    fn keys_as_the_game_writes_them() {
        assert_eq!(game_key(egui::Key::R).as_deref(), Some("key.keyboard.r"));
        assert_eq!(game_key(egui::Key::Num7).as_deref(), Some("key.keyboard.7"));
        assert_eq!(game_key(egui::Key::F12).as_deref(), Some("key.keyboard.f12"));
        assert_eq!(game_key(egui::Key::OpenBracket).as_deref(), Some("key.keyboard.left.bracket"));
        assert_eq!(game_key(egui::Key::PageUp).as_deref(), Some("key.keyboard.page.up"));
        assert_eq!(game_key(egui::Key::Escape), None);
        assert_eq!(game_key(egui::Key::F30), None);
        let b = binds("key_key.a:key.keyboard.j:SHIFT\nkey_key.b:key.mouse.4:NONE\nfov:0.5\n");
        assert_eq!(b, vec![
            Bind { action: "key.a".into(), key: "key.keyboard.j".into(), modifier: "SHIFT".into() },
            Bind { action: "key.b".into(), key: "key.mouse.4".into(), modifier: String::new() },
        ]);
    }
}
