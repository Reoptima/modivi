//! The window's side of an AI app's request, whole: `--mcp` leaves it, the window asks, does it, and `--mcp` learns of it.

use super::tests::{OPTIONS, content, game, json_of, rights, tool, world};
use super::tools::Desk;
use super::*;
use crate::access::System;
use crate::game::changes;
use crate::testkit::{Window, node, read_in_order};
use eframe::egui::accesskit::TreeUpdate;
use std::path::PathBuf;

/// A game with an AI app at it and the window open.
struct Case {
    root: PathBuf,
    app: crate::App,
    win: Window,
    desk: Desk,
    _held: crate::os::Held,
}

fn has(t: &TreeUpdate, text: &str) -> bool {
    t.nodes.iter().any(|(_, n)| [n.label(), n.value()].iter().flatten().any(|x| x.contains(text)))
}

impl Case {
    fn new(name: &str, alone: bool, make: impl Fn(&Path)) -> Case {
        crate::i18n::set("ru");
        let root = game(name, true);
        std::fs::write(root.join("options.txt"), OPTIONS).unwrap();
        std::fs::remove_file(root.join("mods/needy.jar")).unwrap();
        rights(&root, true, alone);
        for (key, value) in [(prefs::TOUR, json!(1)), (prefs::NEWS_SEEN, json!("99.0")), (prefs::ACCESS, json!({"welcomed": true}))] {
            prefs::save_setting(&root, key, value);
        }
        make(&root);
        let held = crate::os::hold(&root.join("modivi/open.lock")).unwrap().unwrap();
        std::io::Write::write_all(&mut &held.0, b"4000000000").unwrap();
        let ctx = eframe::egui::Context::default();
        let app = crate::App::before_check(&ctx, root.clone());
        let mut desk = Desk::new(&root);
        desk.from = "Claude".into();
        Case { win: Window::new(&ctx, 900.0, 560.0), app, desk, root, _held: held }
    }

    /// The AI app makes a plan and wants it done; the plan's id and what it is told.
    fn wants(&mut self, args: Value) -> (Value, Value) {
        let id = json_of(tool(&mut self.desk, "make_plan", args))["plan"].clone();
        let told = json_of(tool(&mut self.desk, "apply_plan", json!({"plan": id})));
        self.app.ai_look();
        (id, told)
    }

    fn after(&mut self, id: &Value) -> (String, bool) {
        tool(&mut self.desk, "apply_plan", json!({"plan": id}))
    }

    /// Frames until the window says that.
    fn sees(&mut self, text: &str) -> TreeUpdate {
        let t = self.win.until(&mut self.app, 60.0, |t| has(t, text));
        assert!(has(&t, text), "no «{text}»: {:?}", t.nodes.iter().filter_map(|(_, n)| n.label().or(n.value())).collect::<Vec<_>>());
        t
    }

    /// Frames until nothing of a request is left; the tree then.
    fn through(&mut self) -> TreeUpdate {
        let file = self.root.join("modivi/ai-ask.json");
        let t = self.win.until(&mut self.app, 60.0, |_| !file.exists());
        assert!(!file.exists());
        drop(t);
        self.win.settle(&mut self.app)
    }

    fn press(&mut self, name: &str) {
        self.win.press(&mut self.app, name);
    }

    /// Half a minute on, the window needs no frame but the few a minute it looks around for.
    fn still(&mut self) -> bool {
        self.win.later(30.0);
        self.win.rests(&mut self.app, 1.0)
    }

    fn scale(&self) -> String {
        std::fs::read_to_string(self.root.join("options.txt")).unwrap().lines().find_map(|l| l.strip_prefix("guiScale:")).unwrap().trim().to_string()
    }
}

fn scale(to: u32) -> Value {
    json!({"why": "Мелко: <b>сделаю крупнее</b>", "settings": [{"file": "options.txt", "key": "guiScale", "value": to}]})
}

#[test]
fn the_player_agrees_or_not_and_the_ai_app_learns_it() {
    let mut c = Case::new("ai-window", false, |root| world(root, crate::time::now() - 5000, 200));
    let before = content(&c.root);
    let plan = json!({"why": "Мелко: сделаю крупнее", "switch_off": ["hello"], "settings": [{"file": "options.txt", "key": "guiScale", "value": 3}]});
    let (id, told) = c.wants(plan.clone());
    assert_eq!(told["state"], "waits for the player");
    let t = c.sees("Нейросеть предлагает 2 изменения");
    for words in ["Claude · ", "Её слова, Modivi их не проверял:", "«Мелко: сделаю крупнее»", "Выключить Hello", "есть его блоки или вещи, без него они пропадут. Сначала Modivi скопирует этот мир.", "Настройка игры", " 2 → 3"] {
        assert!(has(&t, words), "{words}");
    }
    // The button that changes nothing has the focus; the main one stands first.
    let no = t.nodes.iter().find(|(_, n)| n.label() == Some("Отказаться")).unwrap();
    assert_eq!(t.focus, no.0);
    assert!(node(&t, "Применить").unwrap().bounds().unwrap().x1 < no.1.bounds().unwrap().x0);
    assert_eq!(content(&c.root), before);
    read_in_order(&mut c.win, &mut c.app, "Применить");
    // Not agreed to.
    c.press("Отказаться");
    let t = c.through();
    assert!(!has(&t, "Нейросеть предлагает") && c.after(&id).0.contains("did not agree"));
    assert_eq!(content(&c.root), before);
    // Agreed to: done as one change, marked as the AI app's, with the copy of the world first.
    let (id, _) = c.wants(plan);
    c.sees("Нейросеть предлагает 2 изменения");
    c.press("Применить");
    c.through();
    assert_eq!(c.scale(), "3");
    assert!(c.root.join("mods/hello-1.2.0.jar.disabled").exists());
    let done = json_of(c.after(&id));
    assert!(done["state"] == "done" && done["done"].as_array().unwrap().len() == 2, "{done}");
    let batch = &changes::batches(&c.root)[0];
    assert!(batch.ai && !batch.new && batch.removal[0].0 == "Lake" && std::fs::read_dir(c.root.join("backups")).unwrap().count() == 1);
    // And back again, which the player is asked about too.
    let told = json_of(tool(&mut c.desk, "undo", json!({})));
    assert_eq!(told["state"], "waits for the player");
    c.app.ai_look();
    c.sees("Нейросеть просит вернуть как было");
    let t = c.sees("Включить Hello");
    assert!(has(&t, " 3 → 2"));
    // The game is read by now, so nothing under the question waits either.
    c.win.until(&mut c.app, 60.0, |t| !has(t, "Подожди немного"));
    assert!(c.still(), "{:?} with the question", c.win.next);
    c.press("Применить");
    c.through();
    assert_eq!(json_of(tool(&mut c.desk, "undo", json!({})))["state"], "taken back");
    let there = |all: Vec<(PathBuf, Vec<u8>)>| all.into_iter().filter(|(p, _)| !p.starts_with(c.root.join("backups"))).collect::<Vec<_>>();
    assert_eq!(there(content(&c.root)), before, "the same to the byte");
}

/// The first start of whoever has something of «Специальные возможности» on in the system: an AI app's plan waits under the
/// welcome, and is asked about as soon as that is closed.
#[test]
fn the_question_comes_after_the_welcome() {
    let mut c = Case::new("ai-window-welcome", false, |_| {});
    (c.app.access.wish.welcomed, c.app.access.system.reader) = (false, false);
    c.app.access_came(System { reader: true, ..c.app.access.system });
    c.app.check();
    let (id, _) = c.wants(scale(3));
    assert!(c.still() && c.app.access.welcoming(), "all is read, and the welcome still there");
    let t = c.win.settle(&mut c.app);
    assert!(node(&t, "Продолжить").is_some() && !has(&t, "Нейросеть предлагает"));
    c.press("Продолжить");
    assert!(c.win.next.is_zero(), "the next frame comes with no touch");
    let t = c.sees(" 2 → 3");
    assert!(!c.app.access.welcoming());
    assert_eq!(t.focus, t.nodes.iter().find(|(_, n)| n.label() == Some("Отказаться")).unwrap().0);
    c.press("Применить");
    c.through();
    assert!(c.scale() == "3" && json_of(c.after(&id))["state"] == "done");
}

#[test]
fn what_changes_while_the_question_is_open() {
    let mut c = Case::new("ai-window-changes", false, |_| {});
    // The files changed: worked out anew, shown again.
    let (id, _) = c.wants(scale(3));
    c.sees("Настройка игры");
    std::fs::write(c.root.join("options.txt"), OPTIONS.replace("guiScale:2", "guiScale:1")).unwrap();
    c.press("Применить");
    let t = c.sees("Файлы игры успели измениться");
    assert!(has(&t, " 1 → 3") && c.scale() == "1");
    c.press("Применить");
    c.through();
    assert!(c.scale() == "3" && json_of(c.after(&id))["state"] == "done");
    // Another plan takes the place of the one that is shown.
    let (old, _) = c.wants(scale(4));
    c.sees(" 3 → 4");
    let (new, _) = c.wants(scale(2));
    let t = c.sees(" 3 → 2");
    assert!(!has(&t, " 3 → 4") && c.after(&old).1);
    c.press("Применить");
    c.through();
    assert!(c.scale() == "2" && json_of(c.after(&new))["state"] == "done");
    // It cannot be done any more: said, and the request goes.
    let (_, _) = c.wants(scale(3));
    c.sees(" 2 → 3");
    std::fs::write(c.root.join("options.txt"), OPTIONS.replace("guiScale:2\r\n", "")).unwrap();
    c.press("Применить");
    c.sees("План нейросети не получился, ничего не поменялось");
    c.through();
}

/// The settings and the window that connects one: the ticks follow each other, «без кнопки» is asked about, nothing is
/// connected from a folder that will be cleaned; and a page that only stands asks for no frames.
#[test]
fn the_ticks_and_the_window_that_connects_one() {
    use eframe::egui::accesskit::{Action, ActionRequest, Role, Toggled, TreeId};
    let mut c = Case::new("ai-ticks", false, |_| {});
    for key in [prefs::AI_TOOLS, prefs::AI_DEEDS] {
        prefs::save_setting(&c.root, key, json!(false));
    }
    c.app.ai_rights(false, false, false);
    c.app.open_settings_at(crate::screens::setup::Part::Game);
    let ticks = ["Разрешить нейросети спрашивать Modivi", "Может менять игру", "Делать сразу, без кнопки «Применить»"];
    let state = |t: &TreeUpdate| ticks.map(|name| {
        let n = &t.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(name)).unwrap_or_else(|| panic!("{name}")).1;
        (n.toggled() == Some(Toggled::True), !n.is_disabled())
    });
    let tick = |c: &mut Case, k: usize| {
        let t = c.win.settle(&mut c.app);
        let target_node = t.nodes.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(ticks[k])).unwrap().0;
        let click = ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node, data: None };
        c.win.draw_with(&mut c.app, vec![eframe::egui::Event::AccessKitActionRequest(click)]);
        c.win.settle(&mut c.app)
    };
    let kept = |c: &Case| [prefs::AI_TOOLS, prefs::AI_DEEDS, prefs::AI_ALONE].map(|k| prefs::setting(&c.root, k) == json!(true));
    let t = c.win.settle(&mut c.app);
    assert_eq!(state(&t), [(false, true), (false, false), (false, false)], "all off at first");
    assert!(node(&t, "Подключить…").unwrap().is_disabled());
    assert!(has(&t, "Галочки действуют на то, что нейросеть делает через Modivi") && has(&t, "Вернуть такие изменения Modivi не сможет"));
    assert!(c.still(), "{:?} with all off", c.win.next);
    assert_eq!(state(&tick(&mut c, 0)), [(true, true), (false, true), (false, false)]);
    assert_eq!(state(&tick(&mut c, 1)), [(true, true), (true, true), (false, true)]);
    assert!(c.still(), "{:?} with two on", c.win.next);
    // Asked about first; Enter pressed at once leaves all as it is.
    let t = tick(&mut c, 2);
    assert!(!state(&t)[2].0 && kept(&c) == [true, true, false]);
    let no = t.nodes.iter().find(|(id, _)| *id == t.focus).unwrap();
    assert_eq!(no.1.label(), Some("Отмена"));
    read_in_order(&mut c.win, &mut c.app, "Разрешить");
    c.press("Разрешить");
    assert_eq!((state(&c.win.settle(&mut c.app)), kept(&c)), ([(true, true); 3], [true; 3]));
    // The first one off takes the others with it, and on again it does not bring them back.
    tick(&mut c, 0);
    let t = tick(&mut c, 0);
    assert_eq!((state(&t), kept(&c)), ([(true, true), (false, true), (false, false)], [true, false, false]));
    c.press("Подключить…");
    let t = c.sees("Скопировать настройку");
    assert!(has(&t, "сначала удали его, а потом подключи"));
    assert!(!node(&t, "Подключить к Claude").unwrap().is_disabled() && !node(&t, "Подключить к ChatGPT").unwrap().is_disabled());
    read_in_order(&mut c.win, &mut c.app, "Подключить к ChatGPT");
    assert!(c.still(), "{:?} with the window that connects", c.win.next);
    // Kept only once an app has taken it: one that is not there, or did not open, was told nothing.
    let mine = json!(std::env::current_exe().unwrap().to_string_lossy());
    for (came, want) in [(Ok(false), Value::Null), (Err(std::io::Error::other("no")), Value::Null), (Ok(true), mine.clone())] {
        c.app.ai_connected(super::connect::App::Claude, came);
        assert_eq!(prefs::setting(&c.root, prefs::AI_EXE), want);
    }
    prefs::save_setting(&c.root, prefs::AI_EXE, Value::Null);
    c.press("Скопировать настройку");
    let t = c.win.settle(&mut c.app);
    assert!(has(&t, "Скопировано") && prefs::setting(&c.root, prefs::AI_EXE) == mine);
    c.press("Закрыть");
    assert!(!has(&c.win.settle(&mut c.app), "нейросеть его не найдёт"));
    // Connected from a place it has left since.
    prefs::save_setting(&c.root, prefs::AI_EXE, json!("C:/there/Modivi.exe"));
    c.app.ai = plan_view::Ai::load(&c.root);
    assert!(has(&c.win.settle(&mut c.app), "Modivi теперь лежит в другом месте"));
    // In a folder that will be cleaned: moved first.
    c.app.place = crate::place::view::Place::in_downloads();
    c.press("Подключить…");
    let t = c.sees("Скопировать настройку");
    assert!(["Подключить к Claude", "Подключить к ChatGPT", "Скопировать настройку"].iter().all(|n| node(&t, n).unwrap().is_disabled()));
    assert!(has(&t, "Сначала переложи") && node(&t, &t!("place-move")).is_some());
    // macOS, right from the disk image: only the player can move it. The settings do not ask to connect it from there.
    c.app.place = crate::place::view::Place::in_image();
    let t = c.win.settle(&mut c.app);
    assert!(node(&t, "Подключить к Claude").unwrap().is_disabled() && node(&t, "Скопировать настройку").unwrap().is_disabled());
    assert!(has(&t, "Перетащи Modivi в папку «Программы»") && node(&t, &t!("place-move")).is_none());
    assert!(!has(&t, "Modivi теперь лежит в другом месте"));
}

/// The game is open: agreed to, it goes in once the game is closed.
#[cfg(windows)]
#[test]
fn agreed_to_while_the_game_is_open() {
    use std::os::windows::fs::OpenOptionsExt;
    let mut c = Case::new("ai-window-open", false, |_| {});
    let (id, _) = c.wants(scale(3));
    c.sees(" 2 → 3");
    // Held as the game holds it.
    let jar = c.app.profile().unwrap().game_jar(&c.root);
    std::fs::write(&jar, "jar").unwrap();
    let held = std::fs::File::options().read(true).share_mode(0).open(&jar).unwrap();
    c.press("Применить");
    c.sees("Закрой игру — тогда закончу: План нейросети: 1 изменение");
    let told = json_of(c.after(&id));
    assert!(c.scale() == "2" && told["state"].as_str().unwrap().starts_with("waits for"), "{told}");
    drop(held);
    c.through();
    assert!(c.scale() == "3" && json_of(c.after(&id))["state"] == "done");
}

#[test]
fn a_tick_taken_off_and_an_ai_app_that_decides_by_itself() {
    let mut c = Case::new("ai-window-alone", false, |_| {});
    let (id, _) = c.wants(scale(3));
    c.sees(" 2 → 3");
    c.app.ai_rights(true, false, false);
    let t = c.through();
    assert!(!has(&t, "Нейросеть предлагает") && c.scale() == "2");
    rights(&c.root, true, true);
    assert!(c.after(&id).1);
    // By itself: done with no question, and the first page tells of it.
    c.app.ai_rights(true, true, true);
    let args = scale(3);
    let id = json_of(tool(&mut c.desk, "make_plan", args))["plan"].clone();
    assert_eq!(json_of(c.after(&id))["state"], "waits for Modivi's window");
    c.app.ai_look();
    c.through();
    assert!(c.scale() == "3" && json_of(c.after(&id))["state"] == "done");
    assert!(changes::batches(&c.root)[0].new);
    let t = c.sees("Нейросеть сделала 1 изменение");
    assert!(has(&t, "её слова: «Мелко: "), "its words");
    assert!(c.still(), "{:?} with the card", c.win.next);
    c.press("Вернуть как было");
    c.sees("Вернуть как было?");
    c.press("Отмена");
    c.press("Понятно");
    c.win.until(&mut c.app, 60.0, |_| changes::new_by_ai(&c.root).is_empty());
    let t = c.win.settle(&mut c.app);
    assert!(!has(&t, "Нейросеть сделала"));
}
