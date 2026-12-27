//! Synthetic files, queue responses and window frames. No network or game process.
use super::*;
use crate::{queue, testkit as tk};
use std::fs;

fn example(name: &str) -> (PathBuf, Tune) {
    let root = tk::game_folder(name);
    let dir = root.join("config");
    fs::create_dir_all(&dir).unwrap();
    let a = dir.join("sky.toml");
    let b = dir.join("hud.toml");
    fs::write(&a, "[sky.clouds]\n# Range: 1 ~ 12\nlayers = 6\nrain = true\n").unwrap();
    fs::write(&b, "label = \"a\"\n").unwrap();
    let target = Target::Mod { name: "Cloud".into(), jar: None, files: vec![a, b] };
    let mut tune = Tune::new(target, None);
    tune.state = load(&root, &tune.target);
    (root, tune)
}

fn files(t: &mut Tune) -> (&mut Vec<File>, &Words) {
    let Some(Loaded::Mod(files, words)) = &mut t.state else { panic!("mod") };
    (files, words)
}

fn edit(t: &mut Tune, i: usize, a: &str, b: &str) {
    let (fs, words) = files(t);
    fs[i].text = fs[i].text.replace(a, b);
    fs[i].reparse(words);
}

/// Saving says what it changes, for «Что менял Modivi»: the mod, each setting by the name shown here with its value
/// before and after; a file changed only as text names the mod alone.
#[test]
fn saving_says_which_settings_and_their_values() {
    crate::i18n::set("ru");
    let (root, mut t) = example("editor-said");
    edit(&mut t, 0, "layers = 6", "layers = 9");
    edit(&mut t, 0, "rain = true", "rain = false");
    edit(&mut t, 1, "label = \"a\"\n", "label = \"a\"\n# mine\n");
    let shown: Vec<String> = t.list().iter().filter(|c| c.file == 0).map(|c| c.name.clone()).collect();
    let saved = t.save();
    let said = |k: usize| match &saved[k] { Fix::Write { said, .. } => said.iter().map(|s| (s.name.clone(), s.setting.clone(), s.from.clone(), s.to.clone())).collect::<Vec<_>>(), _ => panic!() };
    let row = |k: usize, from: &str, to: &str| ("Cloud".to_string(), shown[k].clone(), from.to_string(), to.to_string());
    assert_eq!(said(0), [row(0, "6", "9"), row(1, &t!("settings-on"), &t!("settings-off"))]);
    assert!(shown.iter().all(|n| !n.is_empty() && !n.contains('.')), "named as shown: {shown:?}");
    assert_eq!(said(1), [("Cloud".to_string(), String::new(), String::new(), String::new())]);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn conflict_replays_only_scalar_edits_and_rechecks_before_writing() {
    let (root, mut t) = example("editor-conflict");
    edit(&mut t, 0, "6", "9");
    let path = root.join("config/sky.toml");
    let outside = "[sky.clouds]\n# Range: 1 ~ 12\nlayers = 8\n# external\nrain = false\n";
    fs::write(&path, outside).unwrap();
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(!t.valid() && t.save().is_empty());
    let (fs, words) = files(&mut t);
    let f = &mut fs[0];
    let mut latest = f.external.take().unwrap();
    assert_eq!(f.before[&vec!["sky".into(), "clouds".into(), "layers".into()]], Val::Num("6".into()));
    let patch = f.merge(&latest).unwrap();
    assert_eq!(patch, outside.replace('8', "9"));
    f.text.push_str("# local\n");
    f.reparse(words);
    assert!(f.merge(&latest).is_none(), "no automatic raw text merge");
    latest.text = patch;
    latest.reparse(words);
    *f = *latest;
    let fix = t.save().pop().unwrap();
    fs::write(&path, "again = true\n").unwrap();
    assert!(crate::apply::apply(&fix, &root, &tk::fabric_game(), "edit", &Default::default()).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "again = true\n");
    assert!(t.dirty());
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(!t.valid());
    t.undo();
    assert_eq!(files(&mut t).0[0].text, "again = true\n");
}

#[test]
fn mixed_text_changes_invalid_numbers_unknown_and_missing_files() {
    let (root, mut t) = example("editor-invalid");
    edit(&mut t, 0, "6", "18");
    assert!(!t.valid() && t.save().is_empty());
    edit(&mut t, 0, "18", "8");
    edit(&mut t, 0, "[sky.clouds]", "# note\n[sky.clouds]");
    assert_eq!(t.list().len(), 2);
    t.put_back(&t.list()[0]);
    assert!(t.dirty() && t.list()[0].key.is_empty());
    fs::remove_file(root.join("config/sky.toml")).unwrap();
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(t.dirty() && !t.valid() && files(&mut t).0[0].text.starts_with("# note"));
    t.undo();
    assert!(files(&mut t).0[0].gone);
    let odd = root.join("config/odd.snbt");
    fs::write(&odd, "# Default: 1\n{\n\ta: \n}\n").unwrap();
    let mut f = read_file(&root, &odd, &Words::default());
    assert!(f.loose);
    f.text.push('x');
    assert!(f.merge(&read_file(&root, &odd, &Words::default())).is_none());
    fs::write(&odd, [0xff, 0xfe]).unwrap();
    assert!(read_file(&root, &odd, &Words::default()).locked);
    let dir = read_file(&root, &root.join("config"), &Words::default());
    assert!(dir.error.is_some() && !dir.gone && dir.good.is_none() && !dir.valid());
}

#[cfg(windows)]
#[test]
fn file_held_by_another_process_never_becomes_empty_or_repairable() {
    use std::os::windows::fs::OpenOptionsExt;
    let (root, mut t) = example("editor-held");
    edit(&mut t, 0, "6", "9");
    let path = root.join("config/sky.toml");
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(&path).unwrap();
    let f = read_file(&root, &path, &Words::default());
    assert!(f.error.is_some() && !f.valid() && !f.gone && f.good.is_none());
    assert!(crate::apply::apply(&t.save()[0], &root, &tk::fabric_game(), "held", &Default::default()).is_err());
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(t.dirty() && !t.valid());
    drop(held);
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(t.valid() && t.dirty() && files(&mut t).0[0].text.contains("layers = 9"));
    assert!(fs::read_to_string(path).unwrap().contains("layers = 6"));
}

#[test]
fn shader_profiles_external_edits_and_create_only() {
    let root = tk::game_folder("editor-shader");
    let pack = root.join("shaderpacks/demo.zip");
    tk::zip(&pack, &[("shaders/x.fsh", "#define N 2 // [1 2 3]\n#define SUN\n#ifdef SUN\n#endif"),
        ("shaders/shaders.properties", "screen=<profile> [a]\nscreen.a=[b]\nscreen.b=[a] SUN N\nprofile.low=N=1 !SUN")]);
    let path = shaders::settings_file(&pack);
    let mut t = Tune::new(Target::Shader { name: "demo".into(), pack }, None);
    t.state = load(&root, &t.target);
    let Some(Loaded::Shader(s)) = &mut t.state else { unreachable!() };
    assert_eq!(shader::route(&s.pack, "N").unwrap(), ["a", "b"]);
    assert!(shader::route(&s.pack, "no").is_none());
    s.values.extend(s.pack.profile("low"));
    assert_eq!(s.pack.profile_of(&s.values), Some("low"));
    assert!(matches!(t.save()[0], Fix::Write { mode: crate::apply::WriteMode::Create, .. }));
    fs::write(&path, "# last\nN=3\nFUTURE=abc\n").unwrap();
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(t.dirty() && !t.valid() && t.save().is_empty());
    let Some(Loaded::Shader(s)) = &mut t.state else { unreachable!() };
    let mut fresh = s.external.take().unwrap();
    fresh.values = s.merge(&fresh).unwrap();
    *s = fresh;
    let Fix::Write { text, before: Some(_), .. } = &t.save()[0] else { panic!() };
    assert!(text.contains("FUTURE=abc") && text.contains("N=1") && text.contains("# last"));
    let old = "! custom\r\nUNRECOGNISED = alpha\\\r\n   beta\r\nX=1\r\nX=2\r\n";
    let Some(Loaded::Shader(s)) = &t.state else { unreachable!() };
    assert!(shaders::settings_text(&s.pack, &s.values, old).starts_with(old));
    fs::write(&path, [0xff]).unwrap();
    t.state = keep_edits(t.state.take(), load(&root, &t.target));
    assert!(!t.valid());
}

fn app_for(root: PathBuf, t: Tune) -> (App, tk::Window) {
    let ctx = egui::Context::default();
    let mut app = App::before_check(&ctx, root);
    app.play.probed = 1e6;
    app.profiles = vec![tk::fabric_game()];
    app.report = Some(Report { profile: tk::fabric_game(), online: Some(String::new()), ..Default::default() });
    app.tune = Some(t);
    (app, tk::Window::new(&ctx, 900.0, 560.0))
}

/// The questions of the settings in the lowest window: the title and the buttons are on screen, and the buttons are not
/// pressed against the words over them. The bar under the settings and a setting's row are level with their buttons.
#[test]
fn the_questions_fit_a_low_window() {
    crate::i18n::set("ru");
    let (root, mut t) = example("editor-low");
    let path = root.join("config/sky.toml");
    let many: String = (0..30).map(|k| format!("k{k} = {k}\n")).collect();
    fs::write(&path, &many).unwrap();
    t.state = load(&root, &t.target);
    files(&mut t).0[0].text = many.replace(" = ", " = 1");
    let (fs_, words) = files(&mut t);
    fs_[0].reparse(words);
    let mut new = read_file(&root, &path, &Words::default());
    new.saved.push('\n');
    fs_[0].external = Some(Box::new(new));
    let (mut app, _) = app_for(root.clone(), t);
    let mut w = tk::Window::new(&app.ctx, 813.0, 418.0);
    let t = w.settle(&mut app);
    assert!(tk::level(&t, &t!("settings-changed", n = 30), &t!("settings-save")));
    tk::read_in_order(&mut w, &mut app, &t!("settings-save"));
    app.tune.as_mut().unwrap().nav.conflict = Some(0);
    tk::on_screen(&w.settle(&mut app), 418.0, &[t!("settings-compare"), t!("common-cancel"), t!("settings-take-disk"), t!("settings-keep-mine")]);
    let tune = app.tune.as_mut().unwrap();
    (tune.nav.conflict, tune.nav.discard) = (None, true);
    let t = w.settle(&mut app);
    let (words, no) = (tk::place(&t, &t!("settings-undo-ask.text")).unwrap(), tk::place(&t, &t!("settings-undo-ask.stay")).unwrap());
    assert!(no.y0 - words.y1 >= 8.0, "{words:?} {no:?}");
    let tune = app.tune.as_mut().unwrap();
    (tune.nav.discard, tune.leaving) = (false, true);
    tk::on_screen(&w.settle(&mut app), 418.0, &[t!("settings-leave"), t!("settings-leave-drop"), t!("settings-leave-stay")]);
    let _ = fs::remove_dir_all(root);
}

/// The questions that may lose something open with the focus on the button that does not: Enter pressed at once leaves
/// the edits, and the file, as they were. The button that does it is the first of the row all the same.
#[test]
fn enter_at_once_loses_nothing() {
    crate::i18n::set("ru");
    let (root, mut t) = example("editor-enter");
    edit(&mut t, 0, "6", "9");
    let (mut app, mut w) = app_for(root.clone(), t);
    let enter = || [true, false].map(|pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default() }).to_vec();
    for (k, first) in [t!("settings-undo"), t!("settings-keep-mine"), t!("settings-reset")].into_iter().enumerate() {
        let tune = app.tune.as_mut().unwrap();
        let path = files(tune).0[0].path.clone();
        match k {
            0 => tune.nav.discard = true,
            1 => {
                let mut new = read_file(&root, &path, &Words::default());
                new.saved.push('\n');
                files(tune).0[0].external = Some(Box::new(new));
                tune.nav.conflict = Some(0);
            }
            _ => tune.nav.repair = Some((0, false)),
        }
        let draft = files(app.tune.as_mut().unwrap()).0[0].text.clone();
        let t = w.settle(&mut app);
        let back = if k == 0 { t!("settings-undo-ask.stay") } else { t!("common-cancel") };
        // The last of the name: the page behind the question may have a button with the same words.
        let at = |name: &str| t.nodes.iter().filter(|(_, n)| n.label() == Some(name)).filter_map(|(_, n)| n.bounds()).max_by(|a, b| a.y0.total_cmp(&b.y0)).unwrap();
        assert!(t.nodes.iter().any(|(id, n)| *id == t.focus && n.label() == Some(&back)), "{first}: the focus");
        if k > 0 { assert!(at(&first).x1 <= at(&back).x0, "{first} comes first"); }
        w.draw_with(&mut app, enter());
        w.settle(&mut app);
        let tune = app.tune.as_mut().unwrap();
        assert!(!tune.nav.discard && tune.nav.conflict.is_none() && tune.nav.repair.is_none(), "{first}: closed");
        assert_eq!(files(tune).0[0].text, draft, "{first}: the edits stay");
        assert!(app.queue.tasks.is_empty() && app.ask.open.is_none(), "{first}: nothing begun");
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn selective_queue_keeps_unsubmitted_and_failed_drafts() {
    let (root, mut t) = example("editor-queue");
    edit(&mut t, 0, "6", "9");
    edit(&mut t, 1, "\"a\"", "\"b\"");
    let writes = t.save();
    t.nav.offered = Some(writes.clone());
    let target = t.target.clone();
    let (mut app, mut w) = app_for(root.clone(), t);
    app.request(writes.clone());
    let question = app.ask.open.as_mut().expect("file selection");
    assert_eq!(question.choices.len(), 2);
    question.choices[1].on = false;
    app.queue.paused = true;
    app.confirm_go();
    let queued = &app.queue.tasks[0];
    assert_eq!(queued.fixes, writes[..1]);
    let id = queued.id;
    let tree = w.settle(&mut app);
    assert!(tk::node(&tree, &t!("queue-in-queue")).is_some());
    crate::apply::apply(&writes[0], &root, &tk::fabric_game(), "one", &Default::default()).unwrap();
    app.queue.on(queue::Event::Tried(id, Box::new(writes[0].clone()), true));
    app.queue.on(queue::Event::Applied(id, Default::default()));
    app.tune_applied(id);
    app.queue.on(queue::Event::Checked(id));
    app.tune_loaded(target.clone(), load(&root, &target));
    let t = app.tune.as_ref().unwrap();
    assert!(!t.nav.returning && t.dirty() && t.save() == writes[1..]);
    let round = t.nav.round;
    app.tune_answer(round.wrapping_sub(1), target.clone(), None);
    assert!(app.tune.as_ref().unwrap().dirty());
    fs::write(root.join("config/hud.toml"), "label = \"new\"").unwrap();
    assert!(crate::apply::apply(&writes[1], &root, &tk::fabric_game(), "two", &Default::default()).is_err());
    app.tune_loaded(target.clone(), load(&root, &target));
    assert!(!app.tune.as_ref().unwrap().valid());
    assert!(app.tune_block_exit());
    assert!(app.tune_pick_game((None, 0)));
}

fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

#[test]
fn keyboard_focus_search_and_a_deep_hit_survive_a_reload() {
    let (root, mut t) = example("editor-deep");
    let path = root.join("config/sky.toml");
    let text = (0..200).map(|n| format!("value{n} = {n}\n")).collect::<String>();
    fs::write(&path, format!("[one.two]\n{text}")).unwrap();
    t.state = load(&root, &t.target);
    let target = t.target.clone();
    let (mut app, mut w) = app_for(root, t);
    w.settle(&mut app);
    app.open_tune_at(target, "value190".into(), Some((path, "one.two.value190".into())));
    // The file is read off the window's thread: waited for, not counted in frames.
    let hit = |t: &egui::accesskit::TreeUpdate| t.nodes.iter().any(|(_, n)| n.value() == Some("Value190") || n.label() == Some("Value190"));
    let tree = w.until(&mut app, 20.0, hit);
    assert!(hit(&tree));
    assert_eq!(app.tune.as_ref().unwrap().nav.group, ["one", "two"]);
    w.draw_with(&mut app, vec![key(egui::Key::F, egui::Modifiers::COMMAND)]);
    assert!(app.ctx.memory(|m| m.has_focus(egui::Id::unique("tune-search"))));
    w.draw_with(&mut app, vec![egui::Event::Text("value18".into())]);
    assert_eq!(app.tune.as_ref().unwrap().filter, "value18");
    w.draw_with(&mut app, vec![key(egui::Key::Escape, egui::Modifiers::NONE)]);
    assert!(app.tune.as_ref().unwrap().filter.is_empty());
    w.draw_with(&mut app, vec![key(egui::Key::Tab, egui::Modifiers::NONE)]);
    assert!(app.ctx.memory(|m| m.focused().is_some()));
}

#[test]
#[ignore] // global appearance and language, run serially
fn editor_motion_in_every_language() {
    for lang in crate::i18n::LANGS {
        crate::i18n::set(lang.code);
        for light in [false, true] {
            let (root, mut t) = example("editor-lang");
            edit(&mut t, 0, "6", "9");
            edit(&mut t, 1, "\"a\"", "\"b\"");
            t.checking = Some(-5.0);
            let (mut app, mut w) = app_for(root, t);
            app.look.theme = if light { ThemePick::Light } else { ThemePick::Dark };
            app.look.apply(&app.ctx, 0);
            follow(&app.ctx, false, light);
            assert_eq!(anim(0.22) == 0.0, light);
            let tree = w.settle(&mut app);
            for label in [t!("settings-check-back"), t!("settings-save")] {
                let node = tree.nodes.iter().rev().find(|(_, n)| n.label() == Some(&label) && n.role() == egui::accesskit::Role::Button).expect("review button");
                let r = node.1.bounds().unwrap();
                assert!(r.x0 >= -1.0 && r.x1 <= 901.0 && r.y0 >= -1.0 && r.y1 <= 561.0, "{} {label} {r:?}", lang.code);
            }
            follow(&app.ctx, false, false);
        }
    }
    crate::i18n::set("ru");
}

fn close_editor_window(app: &mut App) {
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(900.0, 560.0))),
        time: Some(app.ctx.input(|i| i.time) + 0.01),
        ..Default::default()
    };
    input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().events.push(egui::ViewportEvent::Close);
    let mut frame = eframe::Frame::_new_kittest();
    let mut out = app.ctx.clone().run_ui(input, |ui| eframe::App::ui(app, ui, &mut frame));
    out.textures_delta.clear();
    let commands = &out.viewport_output[&egui::ViewportId::ROOT].commands;
    assert!(commands.iter().any(|c| matches!(c, egui::ViewportCommand::CancelClose)));
    assert!(!commands.iter().any(|c| matches!(c, egui::ViewportCommand::Close)));
}

#[test]
fn system_close_from_learning_bookmarks_the_step_and_reveals_the_draft_question() {
    use egui::accesskit::{Action, ActionRequest, TreeId};
    let (root, mut t) = example("editor-lesson-close");
    edit(&mut t, 0, "6", "9");
    let (mut app, mut w) = app_for(root.clone(), t);
    let escape = || vec![key(egui::Key::Escape, egui::Modifiers::NONE)];
    let dirty = |app: &App| app.tune.as_ref().is_some_and(|t| t.dirty() && !t.leaving && !t.nav.quit);
    w.settle(&mut app);
    app.open_help();
    w.settle(&mut app);
    w.draw_with(&mut app, escape());
    assert!(app.tour.is_none() && dirty(&app));
    w.settle(&mut app);
    w.draw_with(&mut app, vec![key(egui::Key::K, egui::Modifiers::COMMAND)]);
    // Its list is made off the window's thread: waited for, not counted in frames.
    let tree = w.until(&mut app, 20.0, |t| t.nodes.iter().any(|(_, n)| n.role() == egui::accesskit::Role::ListBoxOption));
    assert!(tree.nodes.iter().any(|(_, n)| n.role() == egui::accesskit::Role::ListBoxOption));
    w.draw_with(&mut app, escape());
    assert!(dirty(&app));
    app.start_tour();
    w.settle(&mut app);
    w.draw_with(&mut app, vec![key(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
    w.settle(&mut app);
    close_editor_window(&mut app);
    assert!(app.tour.is_none() && app.learning.paused());
    assert!(crate::screens::tour::Learning::load(&root).paused());
    let tree = w.settle(&mut app);
    assert!(tk::node(&tree, &t!("settings-leave-stay")).is_some());
    w.draw_with(&mut app, escape());
    assert!(dirty(&app));
    app.open_help();
    let help = w.settle(&mut app);
    let resume = help.nodes.iter().find(|(_, n)| n.label() == Some(&t!("queue-go-on"))).expect("resume from Help").0;
    w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest {
        action: Action::Click, target_tree: TreeId::ROOT, target_node: resume, data: None,
    })]);
    w.settle(&mut app);
    close_editor_window(&mut app);
    let tree = w.settle(&mut app);
    let stay = tree.nodes.iter().find(|(_, n)| n.label() == Some(&t!("settings-leave-stay"))).expect("stay visible").0;
    w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest {
        action: Action::Click, target_tree: TreeId::ROOT, target_node: stay, data: None,
    })]);
    w.settle(&mut app);
    assert!(dirty(&app) && app.learning.paused());
    assert!(fs::read_to_string(root.join("config/sky.toml")).unwrap().contains("layers = 6"));
    assert!(app.queue.tasks.is_empty());
    app.open_help();
    w.settle(&mut app);
    close_editor_window(&mut app);
    assert!(app.tour.is_none() && app.tune.as_ref().unwrap().leaving);
    w.settle(&mut app);
    w.draw_with(&mut app, escape());
    assert!(dirty(&app));

    // System close must not discard an independent confirmation or obscure it with another modal.
    let writes = app.tune.as_ref().unwrap().save();
    app.ask.open = Some(crate::screens::dialogs::Confirm { title: "existing".into(), fixes: writes, ..Default::default() });
    app.open_help();
    w.settle(&mut app);
    close_editor_window(&mut app);
    assert!(dirty(&app) && app.tour.is_none());
    assert_eq!(app.ask.open.as_ref().unwrap().title, "existing");
}
