//! The server list and the facts reported by the selected address.
use super::*;
use egui::{Align, Layout, vec2};

pub(super) fn unknown() -> String {
    t!("serverflow-unknown")
}
pub(super) fn mismatch() -> String {
    t!("serverflow-mismatch")
}
pub(super) fn full() -> String {
    t!("serverflow-full")
}
pub(super) fn unavailable() -> String {
    t!("serverflow-unchecked")
}

pub(super) fn version_known(st: &Status, mine: Option<i64>, mc: &str) -> bool {
    (mine.is_some() && st.protocol >= 0) || (!st.version.is_empty() && !mc.is_empty())
}

fn signal(ui: &mut egui::Ui, ms: Option<u32>, elapsed: Option<f32>) {
    let (rect, _) = ui.allocate_exact_size(vec2(25., 25.), egui::Sense::hover());
    let bars = match ms {
        None => 0,
        Some(0..=75) => 4,
        Some(76..=150) => 3,
        Some(151..=300) => 2,
        _ => 1,
    };
    for n in 0..4 {
        let pos = rect.left_bottom() + vec2(n as f32 * 6., 0.);
        let k = elapsed.map_or(1., |t| ease(((t - n as f32 * 0.040) / 0.165).clamp(0., 1.)));
        let h = (6. + 5. * n as f32) * (0.2 + 0.8 * k);
        let color = if n < bars { *GREEN } else { ui.visuals().weak_text_color().gamma_multiply(0.45) };
        ui.painter().rect_filled(egui::Rect::from_min_size(pos - vec2(0., h), vec2(4., h)), 1., color);
    }
}

fn players(s: &Status) -> String {
    match (s.online, s.max) {
        (0, 0) => unknown(),
        (n, 0) => n.to_string(),
        (n, m) => format!("{n} / {m}"),
    }
}

fn row(ui: &mut egui::Ui, s: &Servers, k: usize, p: &Profile, selected: bool, elapsed: Option<f32>) -> egui::Response {
    let server = &s.list[k];
    let title = if server.name.is_empty() { &server.address } else { &server.name };
    let st = s.answers[k].as_ref().and_then(|a| a.as_ref().ok());
    let detail = st.map(|st| format!("{} · {}", players(st), latency(st))).unwrap_or_else(unknown);
    let (status, color) = badge(s, k, p);
    let key = ui.make_persistent_id(("server-row", &server.address, k));
    let resp = ui
        .scope_builder(egui::UiBuilder::new().scope_id(key).sense(egui::Sense::click()), |ui| {
            let v = ui.visuals();
            let fill = if selected {
                chosen_fill(v)
            } else if ui.response().hovered() {
                v.widgets.hovered.weak_bg_fill
            } else {
                v.faint_bg_color
            };
            let stroke = egui::Stroke::new(1., if selected { *GREEN } else { v.widgets.noninteractive.bg_stroke.color });
            egui::Frame::new().fill(fill).stroke(stroke).inner_margin(11).corner_radius(10.).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(46.);
                let compact = ui.available_width() < 320. || status.chars().count() > 20;
                let text = |ui: &mut egui::Ui| {
                    ui.horizontal(|ui| {
                        signal(ui, st.map(|v| v.ms), elapsed);
                        ui.vertical(|ui| {
                            ui.add(egui::Label::new(RichText::new(title).strong()).wrap().selectable(false));
                            ui.add(egui::Label::new(RichText::new(&detail).small().weak()).truncate().selectable(false));
                        });
                    });
                };
                if compact {
                    text(ui);
                    ui.add(egui::Label::new(RichText::new(&status).small().color(color)).wrap().selectable(false));
                } else {
                    egui::Sides::new().shrink_left().show(ui, text, |ui| pill(ui, &status, color.gamma_multiply(0.16), color));
                }
            });
        })
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .tip(server.address.as_str());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, format!("{title} · {status} · {detail}")));
    resp
}

fn facts(ui: &mut egui::Ui, s: &Servers, k: usize, p: &Profile) {
    let answer = s.answers[k].as_ref();
    let st = answer.and_then(|a| a.as_ref().ok());
    let neutral = ui.visuals().text_color();
    ui.spacing_mut().item_spacing.y = 4.;
    let mut fact = |label: String, value: String, color: Color32| {
        ui.separator();
        ui.columns(2, |cols| {
            cols[0].weak(label);
            cols[1].with_layout(Layout::top_down(Align::Max), |ui| {
                ui.add(egui::Label::new(RichText::new(value).color(color)).wrap());
            });
        });
    };
    let version = st
        .map(|s| s.version.clone())
        .filter(|v| !v.is_empty())
        .or_else(|| st.filter(|a| same_game(a, s.mine, &p.mc)).map(|_| p.mc.clone()))
        .unwrap_or_else(unknown);
    let color = st.filter(|a| version_known(a, s.mine, &p.mc)).map_or(neutral, |a| if same_game(a, s.mine, &p.mc) { *GREEN } else { *RED });
    fact(t!("serverflow-version"), version, color);
    fact(t!("serverflow-players"), st.map(players).unwrap_or_else(unknown), if st.is_some_and(Status::full) { *ORANGE } else { neutral });
    let slots = st.filter(|s| s.max > 0).map(|s| s.max.saturating_sub(s.online).to_string()).unwrap_or_else(unknown);
    fact(t!("serverflow-slots"), slots, if st.is_some_and(Status::full) { *ORANGE } else { neutral });
    let mods = match st {
        Some(st) if st.cut => t!("serverflow-partial"),
        Some(st) => st.mods.as_ref().map(|m| real_mods(m).to_string()).unwrap_or_else(|| t!("serverflow-unsaid")),
        None => unknown(),
    };
    fact(t!("serverflow-mods"), mods, neutral);
    ui.add_space(8.);
}

pub(super) fn panel(ui: &mut egui::Ui, s: &Servers, p: &Profile, round: u64, field_focused: bool) -> (usize, Acts) {
    let mut selected = s.selected.min(s.list.len() - 1);
    let mut scroll = s.scroll;
    if !field_focused {
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
            selected = (selected + 1).min(s.list.len() - 1);
            scroll = true;
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)) {
            selected = selected.saturating_sub(1);
            scroll = true;
        }
    }
    let height = (ui.ctx().content_rect().height() - 245.).clamp(140., 505.);
    let wide = ui.available_width() >= 650.;
    let list_h = if wide { height } else { height * 0.40 };
    let id = ui.make_persistent_id("server-details");
    let stamp = (round, selected, s.requests[selected], s.answers[selected].is_some());
    let signal_id = id.with("ping");
    if changed(ui.ctx(), id, &stamp).is_some() {
        kick(ui.ctx(), id);
        if !keyboard_used(ui.ctx()) {
            kick(ui.ctx(), signal_id);
        }
    }
    let elapsed = kicked(ui.ctx(), signal_id, play(0.285)).map(|k| k * 0.285);
    let mut clicked = None;
    let mut list = |ui: &mut egui::Ui| {
        egui::ScrollArea::vertical().id_salt("servers-list").max_height(list_h).auto_shrink([false, true]).roomy(ui, |ui| {
            for k in 0..s.list.len() {
                let b = row(ui, s, k, p, selected == k, elapsed.filter(|_| selected == k));
                if b.clicked() {
                    clicked = Some(k);
                }
                if scroll && selected == k {
                    b.scroll_to_me(Some(Align::Center));
                    ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                    b.request_focus();
                }
            }
        });
    };
    let details = |ui: &mut egui::Ui, k: usize| {
        let mut acts = Acts::default();
        let h = if wide { height } else { height - list_h };
        let t = ease(kicked(ui.ctx(), id, anim(0.210)).unwrap_or(1.));
        let start = ui.painter().add(egui::Shape::Noop);
        ui.multiply_opacity(0.3 + 0.7 * t);
        egui::ScrollArea::vertical().id_salt(("server-detail", round, k, s.requests[k])).max_height(h).auto_shrink([false, true]).roomy(
            ui,
            |ui| {
                card(ui, |ui| {
                    let server = &s.list[k];
                    ui.add(
                        egui::Label::new(RichText::new(if server.name.is_empty() { &server.address } else { &server.name }).strong().size(19.))
                            .wrap(),
                    );
                    ui.horizontal_wrapped(|ui| {
                        if !server.name.is_empty() {
                            hint(ui, &server.address);
                        }
                        if let Some(result) = &s.answers[k] {
                            if result.is_ok() {
                                ui.label(RichText::new(t!("serverflow-online")).small().color(GREEN));
                            } else {
                                ui.label(RichText::new(t!("serverflow-no-answer")).small().color(ORANGE));
                            }
                        }
                    });
                    if s.answers[k].is_some() {
                        facts(ui, s, k, p);
                    }
                    acts = server_card(ui, s, k, p);
                });
            },
        );
        if t < 1. {
            ui.ctx().graphics_mut(|g| {
                let layer = g.entry(ui.layer_id());
                layer.transform_range(start, layer.next_idx(), egui::emath::TSTransform::from_translation(vec2(10. * (1. - t), 0.)));
            });
        }
        acts
    };
    let mut acts = Acts::default();
    if wide {
        ui.horizontal_top(|ui| {
            let w = ui.available_width() * 0.46;
            ui.allocate_ui_with_layout(vec2(w, list_h), Layout::top_down(Align::Min), |ui| {
                ui.set_width(w);
                ui.set_min_height(list_h);
                list(ui);
            });
            ui.vertical(|ui| acts = details(ui, selected));
        });
    } else {
        list(ui);
        ui.scope(|ui| acts = details(ui, selected));
    }
    if clicked.is_some_and(|k| k != selected) {
        ui.ctx().request_repaint();
    }
    (clicked.unwrap_or(selected), acts)
}

pub(super) fn all() -> String {
    t!("serverflow-all")
}
pub(super) fn advice() -> String {
    t!("serverflow-advice")
}
pub(super) fn retry() -> String {
    t!("serverflow-retry")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::model::Report, testkit};

    fn sample(label: &str) -> (App, testkit::Window) {
        let root = testkit::game_folder(label);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        let p = testkit::fabric_game();
        app.profiles = vec![p.clone()];
        app.sel = 0;
        app.play.probed = 1e9;
        app.report = Some(Report { profile: p.clone(), ..Default::default() });
        let list = (0..4)
            .map(|i| Server { name: format!("River {i} {}", "long name ".repeat(4)), address: format!("bay{i}.example.invalid") })
            .collect();
        let answers = vec![
            Some(Ok(Status { protocol: 100, version: "26.3".into(), online: 2, max: 8, ms: 42, ..Default::default() })),
            Some(Ok(Status { protocol: 99, version: "26.2".into(), ..Default::default() })),
            Some(Ok(Status { protocol: 100, version: "26.3".into(), online: 8, max: 8, ..Default::default() })),
            Some(Err(Trouble::Silent)),
        ];
        app.friends.servers = Some(Servers {
            selected: 0,
            scroll: false,
            game: (root, p),
            requests: vec![5; 4],
            list,
            answers,
            stopped: Arc::new(AtomicBool::new(false)),
            mine: Some(100),
            checks: None,
            getting: None,
            pending: None,
            refused: Vec::new(),
            lacks: None,
        });
        (app, testkit::Window::new(&ctx, 900., 560.))
    }

    #[test]
    fn stale_answers_and_retries_are_scoped_to_a_slot() {
        let (mut app, mut win) = sample("serverflow-stale");
        win.settle(&mut app);
        let s = app.friends.servers.as_mut().unwrap();
        s.answers[0] = None;
        s.requests[0] = 17;
        app.ask_typed("BAY0.EXAMPLE.INVALID".into()); // already waiting, no new request
        app.friends_event(Event::Answer(5, 0, Err(Trouble::Closed)));
        app.friends_event(Event::Answer(17, 1, Err(Trouble::Closed)));
        let s = app.friends.servers.as_ref().unwrap();
        assert_eq!(s.list.len(), 4);
        assert!(s.answers[0].is_none() && matches!(s.answers[1], Some(Ok(_))));
        app.friends_event(Event::Answer(17, 0, Err(Trouble::NoName)));
        app.friends_event(Event::Answer(17, 0, Err(Trouble::Silent)));
        assert_eq!(app.friends.servers.as_ref().unwrap().answers[0], Some(Err(Trouble::NoName)));
        let _ = std::fs::remove_dir_all(&app.root);
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }
    }

    #[test]
    fn unknown_and_full_are_distinct_from_a_version_mismatch() {
        let (mut app, mut win) = sample("serverflow-facts");
        let s = app.friends.servers.as_mut().unwrap();
        assert_eq!(badge(s, 1, &s.game.1).0, mismatch());
        assert_eq!(badge(s, 2, &s.game.1).0, full());
        assert!(!version_known(&Status { protocol: -1, ..Default::default() }, Some(100), "26.3"));
        s.answers[0] = Some(Ok(Status { protocol: 100, mods: Some(vec![]), cut: true, ..Default::default() }));
        assert_eq!(badge(s, 0, &s.game.1).1, *ORANGE);
        let stopped = s.stopped.clone();
        win.settle(&mut app);
        win.draw_with(&mut app, vec![key(egui::Key::ArrowDown)]);
        assert_eq!(app.friends.servers.as_ref().unwrap().selected, 1);
        win.draw_with(&mut app, vec![key(egui::Key::Escape)]);
        assert!(stopped.load(Ordering::Relaxed));
        let _ = std::fs::remove_dir_all(&app.root);
    }

    #[test]
    #[ignore] // global language and motion settings
    fn serverflow_in_every_language() {
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let (mut app, mut win) = sample("serverflow-langs");
            let tree = win.settle(&mut app);
            for label in [retry(), t!("serverflow-unsaid"), t!("serverflow-slots")] {
                let node = testkit::node(&tree, &label).unwrap_or_else(|| panic!("{} {label}", lang.code));
                let b = node.bounds().unwrap();
                assert!(b.x0 >= 0. && b.x1 <= 900. && b.y1 <= 560., "{} {label} {b:?}", lang.code);
            }
            let rows = tree.nodes.iter().filter(|(_, n)| n.role() == egui::accesskit::Role::RadioButton).count();
            assert_eq!(rows, 4);
            let _ = std::fs::remove_dir_all(&app.root);
        }
        crate::i18n::set("ru");
    }
}
