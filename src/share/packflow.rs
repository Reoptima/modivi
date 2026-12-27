//! The user's selection is independent of the transport. Only the preview is filtered.
use super::*;

#[derive(Default)]
pub(super) struct Flow {
    pub all: HashSet<PathBuf>,
    pub keep: HashSet<PathBuf>,
    hashes: HashMap<PathBuf, String>,
    pub custom: bool,
    pub scan: Option<u64>,
    pub preview: Option<Preview>,
}

impl Flow {
    pub fn sync(&mut self, r: &model::Report, scan: u64, draft: Option<&mut HashSet<PathBuf>>) {
        if self.scan == Some(scan) {
            return;
        }
        self.scan = Some(scan);
        self.preview = None;
        let hashes: HashMap<_, _> = r.items.iter().filter(|it| pack::can_share(it)).map(|it| (it.path.clone(), it.local.sha1.clone())).collect();
        self.all = hashes.keys().cloned().collect();
        if let Some(draft) = draft {
            draft.retain(|path| hashes.contains_key(path) && hashes.get(path) == self.hashes.get(path));
        }
        if self.custom {
            self.keep.retain(|path| hashes.contains_key(path) && hashes.get(path) == self.hashes.get(path));
        } else {
            self.keep.clone_from(&self.all);
        }
        self.hashes = hashes;
    }

    pub fn commit(&mut self, pick: HashSet<PathBuf>) {
        self.keep = pick;
        self.custom = true;
        self.preview = None;
    }
}

pub(super) struct Preview {
    pub sent: HashSet<PathBuf>,
    pub counts: [usize; 3],
    pub libraries: usize,
    pub omitted: Vec<String>,
    pub extra: usize,
    pub excluded: Vec<String>,
    pub unknown: Vec<String>,
    pub local: Vec<String>,
    pub blocked: Option<String>,
}

impl Preview {
    pub fn new(r: &model::Report, keep: &HashSet<PathBuf>, method: PickFor) -> Self {
        let extra = pack::needed(r, keep);
        let mut blocked = pack::check_selection(r, keep).err();
        let (mut sent, mut libraries, mut unknown) = (HashSet::new(), 0, Vec::new());
        let mut local = if r.online.as_deref() == Some("") { pack::strangers(r, keep) } else { Vec::new() };
        for it in r.items.iter().filter(|it| keep.contains(&it.path) || extra.contains_key(&it.path)) {
            if !pack::can_share(it) || (method == PickFor::Wifi && !pack::lan_ready(it)) {
                blocked = Some(t!("packflow-unread", file = &it.file));
                continue;
            }
            if method == PickFor::Picture && pack::picture_key(it).is_none() {
                continue;
            }
            if it.kind == Kind::Mod && it.current.is_none() && (r.online.as_deref() != Some("") || !pack::stranger(r, it)) {
                unknown.push(it.name().to_owned());
            }
            if it.kind == Kind::Mod && model::is_library(it) {
                libraries += 1;
            }
            sent.insert(it.path.clone());
        }
        let (counts, omitted) = if method == PickFor::Picture {
            local.clear();
            let (bytes, left, counts) = pack::picture_bytes(r, keep);
            if !picture::fits(&bytes) {
                blocked = Some(too_big());
            }
            (counts, left)
        } else {
            (pack::counts(r, keep), Vec::new())
        };
        let excluded = r.items.iter().filter(|it| !sent.contains(&it.path) && pack::can_share(it)).map(|it| it.name().to_owned()).collect();
        let included_extra = extra.keys().filter(|p| sent.contains(*p)).count();
        Self { sent, counts, libraries, omitted, excluded, extra: included_extra, unknown, local, blocked }
    }
}

pub fn confirm_title() -> String {
    t!("packflow-confirm")
}
pub fn review() -> String {
    t!("packflow-review")
}

/// Move only the painted shapes. The controls and the neighbours keep their layout.
fn enter(ui: &mut egui::Ui, t: f32, distance: f32, add: impl FnOnce(&mut egui::Ui)) {
    let start = ui.painter().add(egui::Shape::Noop);
    add(ui);
    if t < 1. {
        ui.ctx().graphics_mut(|g| {
            let layer = g.entry(ui.layer_id());
            layer.transform_range(start, layer.next_idx(), egui::emath::TSTransform::from_translation(vec2(0., -distance * (1. - t))));
        });
    }
}

pub fn apply_label() -> String {
    t!("packflow-apply")
}
pub fn empty() -> String {
    t!("packflow-empty")
}
pub fn other() -> String {
    t!("packflow-other")
}
pub fn not_in_picture() -> String {
    t!("packflow-not-picture")
}

pub fn methods(ui: &mut egui::Ui, method: &mut PickFor, tips: [String; 3]) -> bool {
    let options = [
        (PickFor::Picture, Icon::Picture, t!("packflow-picture"), t!("packflow-chat")),
        (PickFor::File, Icon::Folder, t!("packflow-file"), t!("packflow-launchers")),
        (PickFor::Wifi, Icon::Wifi, "Wi-Fi".into(), t!("packflow-near")),
    ];
    let mut chosen = *method;
    let mut focus = None;
    let mut ids = Vec::new();
    let columns = if ui.available_width() >= 570.0 { 3 } else { 1 };
    for (row, items) in options.chunks(columns).enumerate() {
        // As tall as the tallest of the row was the pass before.
        let key = egui::Id::unique(("send-methods", row, columns));
        let tall = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
        let mut most = 0.0f32;
        ui.columns(columns, |cols| {
            for (col, (way, mark, label, about)) in cols.iter_mut().zip(items) {
                let index = ids.len();
                let selected = *method == *way;
                let resp = col
                    .scope_builder(egui::UiBuilder::new().id_salt(("send-method", row, index)).sense(egui::Sense::click()), |ui| {
                        let v = ui.visuals();
                        let fill = if selected {
                            chosen_fill(v)
                        } else if ui.response().hovered() {
                            v.widgets.hovered.weak_bg_fill
                        } else {
                            v.faint_bg_color
                        };
                        let ink = if selected { *GREEN } else { v.weak_text_color() };
                        egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(1., if selected { *GREEN } else { v.widgets.noninteractive.bg_stroke.color }))
                            .corner_radius(10.)
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_min_height(tall);
                                let own = ui.horizontal(|ui| {
                                    icons::show(ui, *mark, 21., ink);
                                    ui.vertical(|ui| {
                                        ui.add(egui::Label::new(RichText::new(label).strong()).wrap().selectable(false));
                                        ui.add(egui::Label::new(RichText::new(about).weak().small()).wrap().selectable(false));
                                    });
                                });
                                most = most.max(own.response.rect.height());
                            });
                    })
                    .response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .tip(&tips[index]);
                ids.push(resp.id);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, selected, label));
                resp.ctx.accesskit_node_builder(resp.id, |n| n.set_description(about.clone()));
                if resp.clicked() {
                    chosen = *way;
                }
                if resp.has_focus() {
                    let key = |key| col.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
                    if key(egui::Key::ArrowRight) {
                        focus = Some((index + 1) % 3);
                    } else if key(egui::Key::ArrowLeft) {
                        focus = Some((index + 2) % 3);
                    }
                }
            }
        });
        if (most - tall).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(key, most));
            ui.ctx().request_discard("the ways to send: their height");
        }
    }
    if let Some(i) = focus {
        chosen = options[i].0;
        ui.memory_mut(|m| {
            m.move_focus(egui::FocusDirection::None);
            m.request_focus(ids[i]);
        });
    }
    let switched = chosen != *method;
    *method = chosen;
    switched
}

pub fn heading(way: PickFor) -> String {
    match way {
        PickFor::Picture => t!("packflow-to-picture"),
        PickFor::File => t!("packflow-to-file"),
        PickFor::Wifi => t!("packflow-to-wifi"),
    }
}

pub fn explanation(way: PickFor) -> String {
    match way {
        PickFor::Picture => t!("packflow-paste"),
        PickFor::File => t!("packflow-downloads"),
        PickFor::Wifi => t!("packflow-code"),
    }
}

fn names(items: &[String]) -> String {
    short_list(&items.iter().map(String::as_str).collect::<Vec<_>>(), 5)
}

pub fn summary(ui: &mut egui::Ui, r: &model::Report, flow: &Flow, preview: &Preview, method: PickFor) {
    let n = preview.sent.len();
    let key = ui.make_persistent_id("pack-summary");
    let total = flow.all.len();
    let count = t!("packflow-count", n = n, total = total);
    if changed(ui.ctx(), key, &(n, total, method)).is_some() {
        kick(ui.ctx(), key);
    }
    let t = ease(kicked(ui.ctx(), key, anim(0.210)).unwrap_or(1.));
    egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(10.).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::Sides::new().shrink_left().show(
            ui,
            |ui| {
                ui.vertical(|ui| {
                    ui.scope(|ui| {
                        ui.multiply_opacity(0.35 + 0.65 * t);
                        enter(ui, t, 6., |ui| {
                            ui.add(egui::Label::new(RichText::new(count).strong()).wrap());
                        });
                    });
                    let mut counts = preview.counts;
                    counts[0] = counts[0].saturating_sub(preview.libraries);
                    let mut words = count_words(counts);
                    if preview.libraries > 0 {
                        words.push(t!("packflow-libs", n = preview.libraries));
                    }
                    if preview.extra > 0 {
                        words.push(t!("packflow-needed", n = preview.extra));
                    }
                    if !words.is_empty() {
                        hint(ui, &words.join(" · "));
                    }
                });
            },
            |ui| {
                let max = ((ui.available_width() * 0.35 / 38.) as usize).clamp(1, 6);
                let first = r.items.iter().find(|it| flow.all.contains(&it.path) && pack::picture_key(it).is_none());
                let files = r.items.iter().filter(|it| flow.all.contains(&it.path) && first.is_none_or(|f| f.path != it.path));
                for it in first.into_iter().chain(files).take(max) {
                    let id = key.with(&it.path);
                    let sent = preview.sent.contains(&it.path);
                    if changed(ui.ctx(), id, &sent).is_some() {
                        kick(ui.ctx(), id);
                    }
                    let k = ease(kicked(ui.ctx(), id, anim(0.245)).unwrap_or(1.));
                    let alpha = if sent { 0.3 + 0.7 * k } else { 1. - 0.7 * k };
                    let resp = ui
                        .scope(|ui| {
                            ui.multiply_opacity(alpha);
                            enter(ui, k, 9., |ui| {
                                icon(ui, icon_of(it), it.name(), 32.);
                            });
                        })
                        .response;
                    if !sent {
                        ui.painter().line_segment(
                            [resp.rect.left_bottom(), resp.rect.right_top()],
                            egui::Stroke::new(1.5, ui.visuals().weak_text_color()),
                        );
                    }
                    resp.tip(it.name());
                }
            },
        );
    });
    ui.add_space(8.);
    if let Some(error) = &preview.blocked {
        tinted(ui, ORANGE, |ui| point(ui, ORANGE, error.clone()));
    } else if !preview.omitted.is_empty() {
        tinted(ui, ORANGE, |ui| point(ui, ORANGE, t!("packflow-omit", names = names(&preview.omitted))));
    } else if !preview.local.is_empty() {
        tinted(ui, ORANGE, |ui| point(ui, ORANGE, t!("packflow-local", names = names(&preview.local))));
    } else if total > n && n > 0 {
        tinted(ui, GREEN, |ui| point(ui, GREEN, t!("packflow-excluded", n = total - n, names = names(&preview.excluded))));
    }
    if !preview.unknown.is_empty() {
        tinted(ui, ORANGE, |ui| point(ui, ORANGE, t!("packflow-unknown", names = names(&preview.unknown))));
    }
    if n == 0 && preview.blocked.is_none() {
        hint(ui, &t!("packflow-empty"));
    }
}

pub fn pick_row(ui: &mut egui::Ui, it: &Item, on: &mut bool, note: &str, needed: Option<&str>) -> bool {
    let chosen = *on;
    let mut toggled = false;
    let frame = egui::Frame::new()
        .corner_radius(10.)
        .inner_margin(egui::Margin::symmetric(12, 7))
        .fill(if chosen { chosen_fill(ui.visuals()) } else { ui.visuals().faint_bg_color })
        .stroke(egui::Stroke::new(1., if chosen { *GREEN } else { ui.visuals().widgets.noninteractive.bg_stroke.color }));
    ui.push_id(&it.path, |ui| {
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let t = ui.add_enabled_ui(needed.is_none(), |ui| tick(ui, on, "")).inner;
                t.ctx.accesskit_node_builder(t.id, |n| {
                    n.set_label(it.name());
                    n.set_description(format!("{} {} {}", version_of(it), note, needed.unwrap_or("")));
                });
                toggled = t.changed();
                icon(ui, icon_of(it), it.name(), 32.);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(format!("{} · {}", it.name(), version_of(it))).strong()).wrap());
                    if let Some(text) = needed {
                        hint(ui, text);
                    }
                    if !note.is_empty() {
                        ui.label(RichText::new(note).small().color(if note == "Modrinth" { ui.visuals().weak_text_color() } else { *ORANGE }));
                    }
                });
            });
        });
    });
    toggled
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;

    fn fixture(label: &str) -> (PathBuf, model::Report) {
        let root = testkit::game_folder(label);
        let mut items = Vec::new();
        for (i, name) in ["main", "local", "library", "extra"].into_iter().enumerate() {
            let mut it = testkit::fabric_mod(
                "x.jar",
                name,
                "1",
                match i {
                    0 => &[("library", "*")],
                    2 => &[("extra", "*")],
                    _ => &[],
                },
                &[],
            );
            it.file = format!("{name}.jar");
            it.path = root.join("mods").join(&it.file);
            testkit::zip(&it.path, &[("fabric.mod.json", "{}")]);
            it.local.library = i >= 2;
            it.local.sha1 = format!("{i:040x}");
            if i != 1 {
                it.current = Some(model::Remote { version_id: format!("abcd123{i}"), ..Default::default() });
            }
            items.push(it);
        }
        let mut r = model::Report { items, profile: testkit::fabric_game(), online: Some(String::new()), ..Default::default() };
        scan::relations(&mut r);
        (root, r)
    }

    #[test]
    #[ignore] // global language
    fn packflow_in_every_language() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId, TreeUpdate};
        let (root, mut r) = fixture("packflow-ui");
        r.items[1].local.name = "Long name · ".repeat(8);
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            if lang.code == "en" { ctx.set_theme(egui::ThemePreference::Light); }
            app.play.probed = 1e9;
            app.profiles = vec![r.profile.clone()];
            app.report = Some(r.clone());
            app.tab = Tab::Share;
            let mut win = testkit::Window::new(&ctx, 900., 560.);
            let click = |tree: &TreeUpdate, role: Role, name: &str| {
                let (id, node) = tree
                    .nodes
                    .iter()
                    .find(|(_, n)| n.role() == role && n.label().is_some_and(|l| l.ends_with(name)))
                    .unwrap_or_else(|| panic!("{} {name}", lang.code));
                let b = node.bounds().unwrap();
                assert!(b.x0 >= 0. && b.x1 <= 900. && b.y1 <= 560., "{} {name} {b:?}", lang.code);
                vec![egui::Event::AccessKitActionRequest(ActionRequest {
                    action: Action::Click,
                    target_tree: TreeId::ROOT,
                    target_node: *id,
                    data: None,
                })]
            };
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::RadioButton, &t!("packflow-file")));
            let t = win.settle(&mut app);
            assert!(app.sharing.pick_for == PickFor::File);
            win.draw_with(&mut app, click(&t, Role::Button, &t!("sharing-pick")));
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::CheckBox, r.items[1].name()));
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::Button, &apply_label()));
            assert!(!app.sharing.flow.keep.contains(&r.items[1].path));
            assert!(!app.sharing.exporting && !app.sharing.starting && app.sharing.picture.is_none());
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::Button, &t!("sharing-pick")));
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::CheckBox, r.items[1].name()));
            let key = |key| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE };
            win.draw_with(&mut app, vec![key(egui::Key::Escape)]);
            assert!(app.sharing.export_pick.is_none() && !app.sharing.flow.keep.contains(&r.items[1].path));
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::RadioButton, "Wi-Fi"));
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::Button, &t!("sharing-wifi-start")));
            let t = win.settle(&mut app);
            assert!(app.sharing.review_wifi && !app.sharing.starting);
            assert!(testkit::node(&t, &confirm_title()).is_some());
            win.draw_with(&mut app, vec![key(egui::Key::Escape)]);
            assert!(!app.sharing.review_wifi && app.sharing.give.is_none() && !app.sharing.starting);
            let t = win.settle(&mut app);
            win.draw_with(&mut app, click(&t, Role::Button, &t!("sharing-give")));
            win.draw_with(&mut app, vec![key(egui::Key::ArrowRight)]);
            assert!(app.sharing.share_take);
            win.draw_with(&mut app, vec![key(egui::Key::ArrowLeft)]);
            assert!(!app.sharing.share_take);
            assert!(!app.sharing.flow.keep.contains(&r.items[1].path));
        }
        crate::i18n::set("ru");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn transport_changes_do_not_change_the_selection() {
        let (root, mut r) = fixture("packflow-methods");
        let mut flow = Flow::default();
        flow.sync(&r, 1, None);
        let all = flow.keep.clone();
        let pic = Preview::new(&r, &all, PickFor::Picture);
        assert_eq!(pic.omitted, ["local"]);
        assert_eq!(pic.counts, pack::picture_bytes(&r, &all).2);
        assert_eq!(pic.sent.len(), 3);
        let file = Preview::new(&r, &all, PickFor::File);
        assert_eq!(file.local, ["local"]);
        assert_eq!(file.sent.len(), 4);
        flow.commit([r.items[0].path.clone()].into());
        let keep = flow.keep.clone();
        for method in [PickFor::Wifi, PickFor::Picture, PickFor::File] {
            let view = Preview::new(&r, &flow.keep, method);
            assert_eq!((view.sent.len(), view.extra, view.libraries), (3, 2, 2));
            assert!(view.local.is_empty() && view.omitted.is_empty() && view.blocked.is_none());
            assert_eq!(flow.keep, keep);
        }
        let (lan, _) = pack::lan_list(&r, &keep);
        assert_eq!(lan.files.len(), 3);
        let archive = pack::export(&r, &root, &keep).unwrap();
        let mut zip = crate::game::jar::open_jar(&archive).unwrap();
        for name in ["main", "library", "extra"] {
            assert!(zip.by_name(&format!("overrides/mods/{name}.jar")).is_ok());
        }
        assert!(zip.by_name("overrides/mods/local.jar").is_err());
        drop(zip);
        std::fs::remove_file(&r.items[2].path).unwrap();
        assert!(pack::check_selection(&r, &keep).is_err());
        r.items[0].local.sha1 = "e".repeat(40);
        flow.sync(&r, 2, None);
        assert!(flow.keep.is_empty(), "a different file at the same path is not consent");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn unverifiable_and_ineligible_files_are_distinct() {
        let (root, mut r) = fixture("packflow-limits");
        r.online = None;
        let local = [r.items[1].path.clone()].into();
        let view = Preview::new(&r, &local, PickFor::File);
        assert!(view.local.is_empty());
        assert_eq!(view.unknown, ["local"]);
        r.items[1].local.sha1.clear();
        assert!(Preview::new(&r, &local, PickFor::Wifi).blocked.is_some());
        r.items[1].local.busy = true;
        assert!(Preview::new(&r, &local, PickFor::Picture).blocked.is_some());
        assert!(!picture::fits(&[1; 6000]));
        assert!(picture::fits(&[1; 10]));
        let _ = std::fs::remove_dir_all(root);
    }
}
