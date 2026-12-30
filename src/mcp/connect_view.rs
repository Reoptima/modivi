//! AI apps in the settings: what they may do, the question before one decides by itself, and the window that connects one.

use super::ask;
use super::connect::{self, App as Ai};
use super::plan_view::Msg;
use crate::game::prefs;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Button, Label, RichText};
use std::path::Path;

/// The window that connects an AI app, and the question before one decides by itself.
#[derive(Default)]
pub(crate) struct Connect {
    open: bool,
    asks: Option<Ai>, // it is being asked to show its page
    came: Option<(Ai, Result<bool, String>)>, // what came of that; false: it is not on this computer
    copied: bool,
    alone: bool, // «Разрешить нейросети решать самой?»
    from: String, // where Modivi's file lay when one was connected; empty: none was
}

impl Connect {
    pub(super) fn load(root: &Path) -> Connect {
        Connect { from: prefs::setting(root, prefs::AI_EXE).as_str().unwrap_or_default().to_string(), ..Default::default() }
    }

    /// An AI app was connected to a file that lies elsewhere now: it cannot start this Modivi.
    fn moved(&self) -> bool {
        !self.from.is_empty() && std::env::current_exe().is_ok_and(|exe| exe.to_string_lossy() != self.from)
    }
}

/// Under a tick: what belongs to it, a step to the right.
fn under(ui: &mut egui::Ui, line: bool, add: impl FnOnce(&mut egui::Ui)) {
    let shown = egui::Frame::new().inner_margin(egui::Margin { left: 26, ..Default::default() }).show(ui, add);
    if line {
        let r = shown.response.rect;
        ui.painter().vline(r.left() + 9.0, r.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
    }
}

impl crate::App {
    /// The part of «Настройки».
    pub(crate) fn ai_part(&mut self, ui: &mut egui::Ui) {
        let (mut tools, mut deeds, mut alone) = (self.ai.tools, self.ai.deeds, self.ai.alone);
        let (mut open, mut did) = (false, false);
        section_card(ui, Icon::Spark, &t!("mcp-title"), &t!("mcp-about"), |ui| {
            ui.horizontal_wrapped(|ui| {
                tick(ui, &mut tools, t!("mcp-tools"));
                pill(ui, &t!("common-beta"), BLUE.gamma_multiply(0.22), ui.visuals().strong_text_color());
            });
            under(ui, false, |ui| hint(ui, &t!("mcp-tools.hint")));
            ui.add_space(4.0);
            under(ui, true, |ui| {
                ui.add_enabled_ui(tools, |ui| tick(ui, &mut deeds, t!("mcp-deeds")));
                under(ui, false, |ui| hint(ui, &t!("mcp-deeds.hint")));
                ui.add_space(4.0);
                under(ui, true, |ui| {
                    ui.add_enabled_ui(tools && deeds, |ui| tick(ui, &mut alone, t!("mcp-alone")));
                    under(ui, false, |ui| hint(ui, &t!("mcp-alone.hint")));
                });
            });
            ui.add_space(8.0);
            tinted(ui, BLUE, |ui| {
                ui.add(Label::new(t!("mcp-private")).wrap());
                hint(ui, &t!("mcp-private.hint"));
                ui.add_space(6.0);
                ui.add(Label::new(t!("mcp-past")).wrap());
                hint(ui, &t!("mcp-past.hint"));
            });
            // From a place it does not stay in it cannot be connected; the one that was connected may still be there.
            if tools && self.ai.connect.moved() && self.place.settled() {
                ui.add_space(6.0);
                point(ui, *ORANGE, t!("mcp-moved"));
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                open = primary(ui, tools, &t!("mcp-connect-open"), ACCENT).clicked();
                did = ui.button(t!("mcp-history")).clicked();
            });
        });
        if alone && !self.ai.alone {
            (self.ai.connect.alone, alone) = (true, false); // asked about first
        }
        self.ai_rights(tools, deeds, alone);
        if open {
            (self.ai.connect.open, self.ai.connect.came, self.ai.connect.copied) = (true, None, false);
        }
        if did {
            self.open_history();
        }
    }

    /// The player's ticks as they are now, kept. One turned off takes those under it with it: they do not come back
    /// unseen with it.
    pub(super) fn ai_rights(&mut self, tools: bool, deeds: bool, alone: bool) {
        let (deeds, alone) = (tools && deeds, tools && deeds && alone);
        let was = (self.ai.tools, self.ai.deeds, self.ai.alone);
        if was == (tools, deeds, alone) {
            return;
        }
        let root = self.ai.root.clone();
        for (key, on, was) in [(prefs::AI_TOOLS, tools, was.0), (prefs::AI_DEEDS, deeds, was.1), (prefs::AI_ALONE, alone, was.2)] {
            if on != was {
                prefs::save_setting(&root, key, on.into());
            }
        }
        (self.ai.tools, self.ai.deeds, self.ai.alone) = (tools, deeds, alone);
        if tools {
            self.ai_listen();
        }
        if !deeds && was.1 {
            self.ai.forget();
            std::thread::spawn(move || ask::drop(&root));
        }
    }

    pub(crate) fn ai_windows(&mut self, ctx: &egui::Context) {
        self.alone_window(ctx);
        self.connect_window(ctx);
        self.plan_window(ctx);
    }

    fn alone_window(&mut self, ctx: &egui::Context) {
        if !self.ai.connect.alone {
            return;
        }
        let mut yes = None;
        let closed = dismissible(ctx, "ai-alone", 560.0, &t!("mcp-alone-ask"), |ui| {
            ui.add(Label::new(t!("mcp-alone-does")).wrap());
            ui.add_space(8.0);
            tinted(ui, ORANGE, |ui| _ = ui.add(Label::new(t!("mcp-alone-risk")).wrap()));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if primary(ui, true, &t!("mcp-alone-yes"), ACCENT).clicked() {
                    yes = Some(true);
                }
                let no = ui.button(t!("common-cancel"));
                focus_first(ui, &no);
                if no.clicked() {
                    yes = Some(false);
                }
            });
        });
        let Some(yes) = yes.or(closed.then_some(false)) else { return };
        self.ai.connect.alone = false;
        if yes {
            self.ai_rights(self.ai.tools, self.ai.deeds, true);
        }
    }

    fn connect_window(&mut self, ctx: &egui::Context) {
        if !self.ai.connect.open {
            return;
        }
        self.place_look();
        let (settled, drag) = (self.place.settled(), self.place.to_drag());
        let (mut go, mut copy, mut close, mut lay) = (None, false, false, false);
        let c = &self.ai.connect;
        let closed = dismissible(ctx, "ai-connect", 600.0, &t!("mcp-connect"), |ui| {
            hint(ui, &t!("mcp-connect-needs"));
            ui.add_space(8.0);
            if !settled {
                tinted(ui, ORANGE, |ui| {
                    if drag {
                        ui.add(Label::new(t!("mcp-connect-drag")).wrap());
                        return;
                    }
                    ui.add(Label::new(t!("mcp-connect-place")).wrap());
                    ui.add_space(4.0);
                    lay = ui.button(t!("place-move")).clicked();
                });
                ui.add_space(8.0);
            } else if c.moved() {
                point(ui, *ORANGE, t!("mcp-moved"));
                ui.add_space(8.0);
            }
            for app in [Ai::Claude, Ai::ChatGpt] {
                let (name, about, words) = match app {
                    Ai::Claude => (t!("mcp-claude"), t!("mcp-claude-about"), t!("mcp-claude-connect")),
                    Ai::ChatGpt => (t!("mcp-chatgpt"), t!("mcp-chatgpt-about"), t!("mcp-chatgpt-connect")),
                };
                card(ui, |ui| {
                    ui.label(RichText::new(&name).size(17.0).strong());
                    ui.add(Label::new(about).wrap());
                    if app == Ai::ChatGpt {
                        let again = t!("mcp-chatgpt-again");
                        if settled && c.moved() { point(ui, *ORANGE, again) } else { hint(ui, &again) }
                    }
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        let mut button = filled(Button::new(RichText::new(&words).color(egui::Color32::WHITE).strong()), ACCENT);
                        button = button.min_size(egui::vec2(0.0, 36.0));
                        if ui.add_enabled(settled && c.asks.is_none(), button).clicked() {
                            go = Some(app);
                        }
                        if c.asks == Some(app) {
                            spinner(ui);
                        }
                    });
                    match c.came.as_ref().filter(|(of, _)| *of == app) {
                        Some((_, Ok(true))) => {
                            ui.horizontal_top(|ui| {
                                icons::show(ui, Icon::Check, 16.0, *GREEN);
                                ui.add(Label::new(RichText::new(t!("mcp-connect-shown", app = &name)).color(*GREEN)).wrap());
                            });
                        }
                        Some((_, Ok(false))) => point(ui, *ORANGE, t!("mcp-connect-none", app = &name)),
                        Some((_, Err(e))) => _ = failure(ui, &t!("mcp-connect-failed", app = &name), e, false),
                        None => {}
                    }
                });
                ui.add_space(8.0);
            }
            card(ui, |ui| {
                ui.label(RichText::new(t!("mcp-other")).strong());
                ui.add(Label::new(t!("mcp-other-about")).wrap());
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    copy = ui.add_enabled(settled, Button::new((icons::atom(Icon::Copy, 15.0), t!("mcp-other-copy")))).clicked();
                    if c.copied {
                        ui.label(RichText::new(t!("mcp-other-copied")).color(*GREEN));
                    }
                });
            });
            ui.add_space(8.0);
            tinted(ui, GREEN, |ui| _ = ui.add(Label::new(t!("mcp-connect-then")).wrap()));
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                close = ui.button(t!("common-close")).clicked();
                hint(ui, &t!("mcp-connect-age"));
            });
        });
        if closed || close {
            self.ai.connect.open = false;
        }
        if lay {
            self.ai.connect.open = false;
            self.place_move();
        }
        let Ok(exe) = std::env::current_exe() else { return };
        if copy {
            ctx.copy_text(connect::settings(&exe));
            self.ai.connect.copied = true;
            self.ai_connected_to(&exe);
        }
        if let Some(app) = go {
            (self.ai.connect.asks, self.ai.connect.came) = (Some(app), None);
            let root = self.ai.root.clone();
            self.spawn(move || crate::Msg::Ai(Msg::Connected(app, connect::connect(app, &root, &exe))));
        }
    }

    /// An AI app was told of the file at `exe`: kept, to say when it lies elsewhere.
    fn ai_connected_to(&mut self, exe: &Path) {
        self.ai.connect.from = exe.to_string_lossy().into_owned();
        prefs::save_setting(&self.ai.root, prefs::AI_EXE, self.ai.connect.from.as_str().into());
    }

    pub(super) fn ai_connected(&mut self, app: Ai, came: std::io::Result<bool>) {
        self.ai.connect.asks = None;
        if let (Ok(true), Ok(exe)) = (&came, std::env::current_exe()) {
            self.ai_connected_to(&exe);
        }
        self.ai.connect.came = Some((app, came.map_err(|e| e.to_string())));
    }
}
