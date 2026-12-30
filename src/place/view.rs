//! Modivi in the Start menu, as the window shows it: a part of «Настройки», one calm offer on the first page, and the
//! question before the program's file moves.

use super::*;
use crate::{App, Msg};
use crate::game::prefs;
use crate::game::version::cmp_ver;
use crate::net::update::CURRENT;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui::{self, Button, RichText};

#[derive(Default)]
pub struct Place {
    spots: Option<Spots>, // none: this system has no such menu, and nothing of this is shown
    known: Option<Known>,
    looked: bool,    // it was asked for already
    may_offer: bool, // never offered so far, and Modivi was opened before today's window
    open: bool,
    stay: bool, // «Переложить» unticked
    moving: bool,
    failed: Option<String>,
    desktop: bool, // a shortcut on the desktop too
    passing: bool, // macOS: its file is not there the next time (`passing`)
    from: Option<(PathBuf, bool)>, // this program was copied from that file and opened here; whether with `desktop`
}

/// What came back from the background.
pub enum Event {
    Looked(Box<Known>),
    Added(Result<(), String>), // the shortcut made, or led here
    Removed(Result<(), String>),
    Moved(Result<(), String>), // the copy in the new place has started, or everything is as it was
}

/// What was asked for in the settings.
#[derive(Clone, Copy, PartialEq)]
enum Wish {
    Add,
    Move,
    Remove,
}

impl Place {
    pub(crate) fn start(root: &Path, returning: bool) -> Place {
        let passing = cfg!(target_os = "macos") && std::env::current_exe().is_ok_and(|exe| passing(&exe.to_string_lossy()));
        Place { passing, ..Place::with(Spots::of_system(), returning && prefs::setting(root, prefs::START_MENU).is_null()) }
    }

    fn with(spots: Option<Spots>, may_offer: bool) -> Place {
        Place { may_offer: may_offer && spots.is_some(), spots, ..Default::default() }
    }

    pub(crate) fn moved_from(&mut self, from: Option<(PathBuf, bool)>) {
        self.from = from;
    }

    /// This window opened because the one before moved here: that is no update.
    pub(crate) fn came(&self) -> bool {
        self.from.is_some()
    }

    /// Reads it again when it is next shown: the player may have changed the menu.
    pub(crate) fn forget(&mut self) {
        self.looked = false;
    }

    /// Its file lies where it stays, as far as is known.
    pub(crate) fn settled(&self) -> bool {
        !self.passing && self.known.as_ref().is_none_or(|k| k.at == At::Stays)
    }

    /// Only the player can move it to a lasting place, with Finder.
    pub(crate) fn to_drag(&self) -> bool {
        self.passing
    }

    /// As if macOS had opened it from its disk image.
    #[cfg(test)]
    pub(crate) fn in_image() -> Place {
        Place { passing: true, ..Default::default() }
    }

    /// As if its file lay in «Загрузки».
    #[cfg(test)]
    pub(crate) fn in_downloads() -> Place {
        let known = Known { file: "Modivi.exe".into(), home: PathBuf::new(), at: At::Downloads, entry: Entry::None, desktop: false, pinned: false, there: None };
        Place { known: Some(known), looked: true, ..Default::default() }
    }

    /// The question's tick: a newer Modivi in that place is not replaced unless the player says so.
    fn ask(&mut self) {
        let newer = |there: &str| cmp_ver(there, CURRENT) == std::cmp::Ordering::Greater;
        self.stay = self.known.as_ref().and_then(|k| k.there.as_deref()).is_some_and(newer);
        (self.open, self.desktop, self.failed) = (true, false, None);
    }
}

impl App {
    /// Reads where the file lies and what the menu has, once until `forget`.
    pub(crate) fn place_look(&mut self) {
        let Some(spots) = self.place.spots.clone().filter(|_| !self.place.looked) else { return };
        let Ok(exe) = std::env::current_exe() else { return };
        self.place.looked = true;
        self.spawn(move || Msg::Place(Event::Looked(Box::new(look(&exe, &spots)))));
    }

    /// The first frame was drawn: the file this one was copied from can go, and the menu leads here.
    pub(crate) fn place_settle(&mut self) {
        let (Some((from, desktop)), Some(spots), Ok(me)) = (self.place.from.clone(), self.place.spots.clone(), std::env::current_exe()) else { return };
        let send = self.sender();
        std::thread::spawn(move || {
            settle(&from, &me, &spots, desktop, |made| send(match made {
                Ok(()) => Msg::Log(t!("place-done-both")),
                Err(e) => Msg::Failed(t!("place-failed-menu"), e.to_string()),
            }));
        });
    }

    pub(crate) fn place_event(&mut self, e: Event) {
        match e {
            Event::Looked(k) => self.place.known = Some(*k),
            Event::Added(done) | Event::Removed(done) if done.is_err() => {
                self.failed(t!("place-failed-menu"), done.unwrap_err());
                self.place.forget();
            }
            Event::Added(_) => {
                self.log.push(t!("place-done"));
                self.place.forget();
            }
            Event::Removed(_) => self.place.forget(),
            Event::Moved(Ok(())) => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Event::Moved(Err(e)) => {
                (self.place.moving, self.place.open, self.place.failed) = (false, true, Some(e));
                self.place.forget();
            }
        }
    }

    /// Asks whether the file is to move to a lasting place.
    pub(crate) fn place_move(&mut self) {
        self.place_wish(Wish::Move);
    }

    fn place_wish(&mut self, wish: Wish) {
        let (Some(k), Some(spots)) = (self.place.known.clone(), self.place.spots.clone()) else { return };
        self.place_answered();
        match wish {
            Wish::Add if k.at == At::Stays => self.spawn(move || Msg::Place(Event::Added(add(&k.file, &spots, false).map_err(|e| e.to_string())))),
            Wish::Add | Wish::Move => self.place.ask(),
            Wish::Remove => self.spawn(move || Msg::Place(Event::Removed(remove(&k).map_err(|e| e.to_string())))),
        }
    }

    /// The offer on the first page never comes again.
    fn place_answered(&mut self) {
        self.place.may_offer = false;
        prefs::save_setting(&self.root, prefs::START_MENU, false.into());
    }

    fn place_go(&mut self, moves: bool) {
        let (Some(k), Some(spots)) = (self.place.known.clone(), self.place.spots.clone()) else { return };
        let desktop = self.place.desktop;
        if !moves {
            self.place.open = false;
            return self.spawn(move || Msg::Place(Event::Added(add(&k.file, &spots, desktop).map_err(|e| e.to_string()))));
        }
        (self.place.moving, self.place.failed) = (true, None);
        let root = prefs::main_root();
        self.spawn(move || {
            crate::start::let_go(); // the new one opens while this one runs
            let moved = move_to(&k.file, &k.home, |exe| {
                let mut from = std::ffi::OsString::from(MOVED);
                from.push(&k.file);
                let mut new = std::process::Command::new(exe);
                new.args(crate::start::same_again()).arg(from).args(desktop.then_some(DESKTOP));
                new
            });
            if moved.is_err() {
                crate::start::hold_again(&root);
            }
            Msg::Place(Event::Moved(moved))
        });
    }

    /// The part of «Настройки».
    pub(crate) fn place_part(&mut self, ui: &mut egui::Ui) {
        self.place_look();
        let Some(k) = self.place.known.clone() else { return };
        let mut wish = None;
        section_card(ui, Icon::Apps, &t!("place-title"), "", |ui| {
            let (words, sure) = match &k.entry {
                Entry::Here(_) => (t!("place-here"), true),
                Entry::Other(_, to) => (t!("place-other", file = to.display().to_string()), false),
                Entry::None => (t!("place-none"), false),
            };
            ui.horizontal(|ui| {
                if sure {
                    icons::show(ui, Icon::Check, 16.0, *GREEN);
                }
                ui.add(egui::Label::new(words).wrap());
            });
            hint(ui, &t!("place-file", file = k.file.display().to_string()));
            if sure && k.at != At::Stays {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    icons::show(ui, Icon::Info, 16.0, *ORANGE);
                    ui.add(egui::Label::new(if k.at == At::Temp { t!("place-risk-temp") } else { t!("place-risk") }).wrap());
                });
            }
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let mut button = |ui: &mut egui::Ui, icon: Icon, words: String, tip: &str, does: Wish| {
                    let r = ui.button((icons::atom(icon, 15.0), words));
                    if (if tip.is_empty() { r } else { r.tip(tip) }).clicked() {
                        wish = Some(does);
                    }
                };
                match k.entry {
                    Entry::None => button(ui, Icon::Plus, t!("place-add"), &t!("place-add.tip"), Wish::Add),
                    Entry::Other(..) => button(ui, Icon::Refresh, t!("place-mend"), "", Wish::Add),
                    Entry::Here(_) => {
                        if k.at != At::Stays {
                            button(ui, Icon::Folder, t!("place-move"), "", Wish::Move);
                        }
                        if ui.button(t!("place-remove")).tip(t!("place-remove.tip")).clicked() {
                            wish = Some(Wish::Remove);
                        }
                    }
                }
            });
        });
        if let Some(w) = wish {
            self.place_wish(w);
        }
    }

    /// Once, at a calm moment on the first page: that Modivi can be in the menu. True: it is shown.
    pub(crate) fn place_note(&mut self, ui: &mut egui::Ui, calm: bool) -> bool {
        if !self.place.may_offer || !calm || self.busy() || self.tour.is_some() || self.reading_news() || self.access.welcoming() {
            return false;
        }
        self.place_look();
        if self.place.known.as_ref().is_none_or(|k| k.entry != Entry::None) {
            return false;
        }
        ui.add_space(14.0);
        let (mut yes, mut never) = (false, false);
        egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            // The words, and at their right the two answers; in a narrow window the answers go under them.
            let answers = |ui: &mut egui::Ui| {
                yes = soft_button(ui, true, None, &t!("place-add"), ACCENT).clicked();
                never = ui.button(t!("place-offer-no")).tip(t!("place-offer-no.tip", page = t!("setup-title"), part = t!("setupflow-game"))).clicked();
            };
            let words = |ui: &mut egui::Ui| {
                icons::show(ui, Icon::Apps, 18.0, ui.visuals().weak_text_color());
                ui.add(egui::Label::new(t!("place-offer")).wrap());
            };
            if ui.available_width() > 640.0 {
                egui::Sides::new().shrink_left().show(ui, words, |ui| in_order(ui, answers));
            } else {
                ui.horizontal_top(words);
                ui.horizontal_wrapped(answers);
            }
        });
        if yes {
            self.place_wish(Wish::Add);
        } else if never {
            self.place_answered();
        }
        true
    }

    /// The question before the entry is made, for a file that lies where it may be cleared away.
    pub(crate) fn place_window(&mut self, ctx: &egui::Context) {
        let Some(k) = self.place.known.clone().filter(|_| self.place.open) else { return };
        let (mut go, mut close) = (false, false);
        let here = matches!(k.entry, Entry::Here(_));
        let only = here || k.at == At::Temp; // nothing to choose: it moves, or all stays as it is
        let mut moves = only || !self.place.stay;
        let (moving, waits) = (self.place.moving, self.busy() || self.update.under_way());
        let title = if here { t!("place-move-title") } else { t!("place-add-title") };
        let closed = dialog(ctx, "place", 540.0, Some((Icon::Apps, ACCENT)), &title, |ui| {
            ui.add(egui::Label::new(if k.at == At::Temp { t!("place-why-temp") } else { t!("place-why") }).wrap());
            ui.add_space(10.0);
            egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                if only {
                    ui.add(egui::Label::new(RichText::new(t!("place-moves")).strong()).wrap());
                } else {
                    ui.add_enabled_ui(!moving, |ui| tick(ui, &mut moves, RichText::new(t!("place-tick")).strong()));
                }
                egui::Frame::new().inner_margin(egui::Margin { left: if only { 0 } else { 26 }, ..Default::default() }).show(ui, |ui| {
                    hint(ui, &t!("place-tick-text", folder = k.home.display().to_string()));
                    if let Some(there) = &k.there {
                        ui.add_space(4.0);
                        ui.add(egui::Label::new(RichText::new(t!("place-there", there = there.as_str(), version = CURRENT)).color(ORANGE)).wrap());
                    }
                });
            });
            if !k.desktop {
                ui.add_space(6.0);
                ui.add_enabled_ui(!moving, |ui| tick(ui, &mut self.place.desktop, t!("place-desktop")));
            }
            ui.add_space(8.0);
            if moves {
                hint(ui, &t!("place-again"));
                if k.pinned {
                    hint(ui, &t!("place-pinned"));
                }
            } else {
                hint(ui, &t!("place-stays"));
            }
            if let Some(e) = &self.place.failed {
                ui.add_space(8.0);
                failure(ui, &t!("place-failed"), e, false);
            }
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if moving {
                    waiting(ui, &t!("place-moving"));
                    return;
                }
                let words = match (here, moves) {
                    (true, _) => t!("place-go-move"),
                    (_, true) => t!("place-go-both"),
                    _ => t!("place-go"),
                };
                // The window closes on the way: not in the middle of changes, nor of an update of this very file.
                let free = !(moves && waits);
                let r = primary(ui, free, &words, ACCENT);
                go = if free { r } else { r.on_disabled_hover_text(t!("place-busy")) }.clicked();
                close = ui.add(Button::new(t!("common-cancel"))).clicked();
            });
        });
        self.place.stay = !moves;
        if go {
            self.place_go(moves);
        } else if (close || closed) && !moving {
            self.place.open = false;
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::testkit::{self, Window, node};

    /// The window over a game with nothing wrong, and a Modivi that lies at `at` in made-up folders.
    fn app(name: &str, at: &str) -> (PathBuf, App, Window) {
        let root = testkit::game_folder(name);
        let s = Spots { home: root.join("Programs/Modivi"), menu: root.join("menu"), desktop: root.join("desktop"), taskbar: root.join("taskbar"), downloads: root.join("Downloads"), temp: root.join("temp") };
        let file = root.join(at);
        for dir in [&s.menu, &s.desktop, &s.downloads, &s.temp, &file.parent().unwrap().into()] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(&file, "Modivi").unwrap();
        let ctx = egui::Context::default();
        let win = Window::new(&ctx, 1280.0, 820.0);
        let mut app = App::before_check(&ctx, root.clone());
        let p = testkit::fabric_game();
        (app.profiles, app.sel) = (vec![p.clone()], 0);
        app.report = Some(crate::game::model::Report { profile: p, online: Some(String::new()), ..Default::default() });
        app.quiz_after_tour(); // the other offer waits for the next time
        app.place = Place { known: Some(look(&file, &s)), looked: true, ..Place::with(Some(s), true) };
        (root, app, win)
    }

    fn may_offer(root: &Path) -> bool {
        prefs::setting(root, prefs::START_MENU).is_null()
    }

    #[test]
    fn offered_once() {
        crate::i18n::set("ru");
        let (root, mut app, mut win) = app("place-offer", "Games/Modivi.exe");
        assert!(node(&win.settle(&mut app), &t!("place-offer")).is_some());
        assert!(may_offer(&root), "not answered yet");
        win.press(&mut app, &t!("place-offer-no"));
        assert!(node(&win.settle(&mut app), &t!("place-offer")).is_none() && !may_offer(&root));
        let menu = app.place.spots.clone().unwrap().menu;
        assert!(!menu.join("Modivi.lnk").exists());

        // The button in the settings stays; the file lies in a lasting place, so there is nothing to ask.
        app.open_setup_game();
        app.place.looked = true;
        win.press(&mut app, &t!("place-add"));
        assert!(!app.place.open);
        win.until(&mut app, 10.0, |t| node(t, &t!("place-done")).is_some());
        assert_eq!(shortcut::target(&menu.join("Modivi.lnk")), Some(root.join("Games/Modivi.exe")));
        let _ = std::fs::remove_dir_all(root);
    }

    /// In «Загрузки» it asks first; without the tick the file stays where it is.
    #[test]
    fn asked_before_it_moves() {
        crate::i18n::set("ru");
        let (root, mut app, mut win) = app("place-ask", "Downloads/Modivi.exe");
        win.settle(&mut app);
        win.press(&mut app, &t!("place-add"));
        let asked = win.settle(&mut app);
        assert!(!app.place.desktop && node(&asked, &t!("place-desktop")).is_some(), "only when asked for");
        assert!(app.place.open && !app.place.stay && node(&asked, &t!("place-again")).is_some());
        assert!(node(&asked, &t!("place-go-both")).is_some());
        win.press(&mut app, &t!("common-cancel"));
        assert!(!app.place.open && !may_offer(&root));
        assert!(!root.join("menu/Modivi.lnk").exists() && !root.join("Programs").exists());

        app.place.ask();
        app.place.stay = true;
        app.place.desktop = true;
        win.press(&mut app, &t!("place-go"));
        win.until(&mut app, 10.0, |t| node(t, &t!("place-done")).is_some());
        assert_eq!(shortcut::target(&root.join("menu/Modivi.lnk")), Some(root.join("Downloads/Modivi.exe")));
        assert_eq!(shortcut::target(&root.join("desktop/Modivi.lnk")), Some(root.join("Downloads/Modivi.exe")));
        assert!(!root.join("Programs").exists());

        // It did not open in the new place (`move_to` has its own test: a move lets go of the folder's lock, which all
        // tests share): said so, and one can try again.
        app.place.known = Some(look(&root.join("Downloads/Modivi.exe"), &app.place.spots.clone().unwrap()));
        app.place.moving = true;
        app.place_event(Event::Moved(Err("why".into())));
        app.place.looked = true;
        let t = win.settle(&mut app);
        assert!(!app.place.moving && node(&t, &t!("place-failed")).is_some() && node(&t, &t!("place-go-move")).is_some());
        let _ = std::fs::remove_dir_all(root);
    }

    /// A newer Modivi in the lasting place: it is named, and the tick is off.
    #[test]
    fn a_newer_one_is_not_replaced_unasked() {
        crate::i18n::set("ru");
        let (root, mut app, mut win) = app("place-newer", "Downloads/Modivi.exe");
        for (there, stay) in [("99.0.0", true), ("0.0.1", false), ("none", false), (CURRENT, false)] {
            app.place.known.as_mut().unwrap().there = Some(there.into());
            app.place.ask();
            assert_eq!(app.place.stay, stay, "{there}");
            let t = win.settle(&mut app);
            assert!(node(&t, &t!("place-there", there = there, version = CURRENT)).is_some());
        }
        let _ = std::fs::remove_dir_all(root);
    }
}
