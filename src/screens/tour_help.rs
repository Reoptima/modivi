//! Questions and answers, glossary and training share a dialog but keep separate navigation state.
//! The exercise is a value-only state machine: no game, paths, jobs, networking or command callbacks.
#[path = "answers.rs"]
mod answers;

use super::*;
use crate::screens::search::Place;

#[derive(Default)]
pub(super) struct Desk {
    query: String,
    tab: usize,
    selected: Option<usize>,
    return_to: Option<usize>,
    book: Option<Box<answers::Book>>,
    top: bool,
}

fn terms() -> Vec<String> {
    let mut words = term::glossary();
    words.push(t!("tour-maphelp"));
    for (name, meaning) in [
        (t!("pages-tab-libraries"), t!("pages-tab-libraries-about")),
        (t!("pages-tab-packs"), t!("pages-tab-packs-about")),
        (t!("pages-tab-shaders"), t!("pages-tab-shaders-about")),
        (t!("pages-tab-datapacks"), t!("pages-tab-datapacks-about")),
    ] {
        words.push(if meaning.starts_with(&name) { meaning } else { format!("{name} — {meaning}") });
    }
    words
}

fn resume_title(mark: Mark) -> String {
    match mark {
        Mark::Walk(p, n) => (steps(p)[n].title)(),
        Mark::Practice(_) => t!("tour-practice"),
    }
}

impl App {
    pub(crate) fn learning_reminder(&mut self, ui: &mut egui::Ui) {
        let Some(mark) = self.learning.mark.filter(|_| !self.learning.hidden && self.tour.is_none()) else { return };
        ui.add_space(8.0);
        row_card(ui, Icon::Help, &format!("{} · {}", t!("setup-tour-title"), resume_title(mark)), |ui| {
            if ui.button(t!("queue-go-on")).clicked() {
                self.start_tour();
                self.learn_act(Action::Resume(mark));
            }
            let close = icon_button(ui, Icon::Close).tip(t!("tour-hide"));
            name_for_reader(&close, || t!("tour-hide"));
            if close.clicked() {
                self.learning.hidden = true;
                self.learning.keep(&self.root);
            }
        });
    }

    pub(super) fn learning_dialog(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let Some(mut tour) = self.tour.take() else { return };
        let mode = tour.mode;
        let summary = match mode {
            Mode::Practice => t!("tour-practice.text"),
            Mode::Access => t!("access-about"),
            _ => t!("tour-news.tip"),
        };
        let title = match mode {
            Mode::Help => t!("tour-news"),
            Mode::Access => t!("access-title"),
            _ => t!("tour-practice"),
        };
        let area = egui::Area::new(Id::unique("learning-desk"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .role(egui::accesskit::Role::Dialog)
            .accessible_name(&title);
        ctx.memory_mut(|m| m.set_modal_layer(area.layer()));
        let mut action = Action::None;
        let escape = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let mut focus = std::mem::take(&mut tour.focus);
        if mode == Mode::Help && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            tour.desk.selected = None;
            tour.desk.tab = 0;
            tour.desk.top = true;
            focus = true;
        }
        let start = ctx.input(|i| i.time);
        if tour.since < 0.0 {
            tour.since = start;
        }
        let progress = if calm() { 1.0 } else { ease((start - tour.since) as f32 / 0.20) };
        if progress < 1.0 {
            ctx.request_repaint();
        }
        let screen = ctx.content_rect();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.painter().rect_filled(ui.max_rect(), 0.0, ui.visuals().panel_fill);
        });
        area.show(&ctx, |ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| node.set_description(&summary));
            ui.set_opacity(progress);
            egui::Frame::window(ui.style()).inner_margin(18).corner_radius(14).show(ui, |ui| {
                ui.set_width(if mode == Mode::Help {
                    (screen.width() - 64.0).clamp(220.0, 760.0)
                } else {
                    (screen.width() - 80.0).min(820.0)
                });
                let start_y = ui.cursor().top();
                ui.horizontal_wrapped(|ui| {
                    icons::show(
                        ui,
                        match mode {
                            Mode::Practice => Icon::Cube,
                            Mode::Access => Icon::Access,
                            _ => Icon::Help,
                        },
                        23.0,
                        GREEN,
                    );
                    let back = ui.button((
                        icons::atom(Icon::Left, 15.0),
                        if mode == Mode::Practice && tour.exercise.stage < 3 && !tour.exercise.confirm {
                            t!("tour-later")
                        } else if mode == Mode::Help && tour.desk.selected.is_some() {
                            answers::back()
                        } else {
                            t!("tour-back")
                        },
                    ));
                    if focus && (mode == Mode::Access || tour.desk.selected.is_some()) {
                        back.request_focus();
                    }
                    if back.clicked() || escape {
                        match mode {
                            Mode::Help if tour.desk.selected.is_some() => {
                                tour.desk.return_to = tour.desk.selected.take();
                                ctx.request_repaint();
                            }
                            Mode::Help if escape && tour.desk.tab != 2 && !tour.desk.query.is_empty() => {
                                tour.desk.query.clear();
                                tour.focus = true;
                            }
                            Mode::Access => action = Action::Return,
                            Mode::Practice if tour.exercise.confirm => {
                                tour.exercise.confirm = false;
                                tour.focus = true;
                            }
                            Mode::Practice => action = Action::Later,
                            _ => action = Action::Close,
                        }
                    }
                    ui.heading(&title);
                    if mode == Mode::Help && ui.link(t!("update-news-title")).clicked() {
                        action = Action::News;
                    }
                });
                ui.separator();
                let enter = mode == Mode::Help && tour.desk.selected.is_none() && tour.desk.filters(ui, focus, self.learning.mark, &mut action);
                let h = if mode == Mode::Help {
                    (screen.height() - (ui.cursor().top() - start_y) - 72.0).clamp(60.0, 590.0)
                } else {
                    (screen.height() - 150.0).max(120.0)
                };
                let id = (mode as usize, tour.desk.selected, tour.desk.tab, tour.exercise.stage, tour.exercise.confirm);
                // Keep the search field still as the number of results changes.
                let listing = mode == Mode::Help && tour.desk.selected.is_none() && tour.desk.tab != 2;
                let mut scroll = egui::ScrollArea::vertical().id_salt(id).max_height(h).min_scrolled_height(h).auto_shrink([false, !listing]);
                if mode == Mode::Help && std::mem::take(&mut tour.desk.top) {
                    scroll = scroll.vertical_scroll_offset(0.0);
                }
                scroll.show(
                    ui,
                    |ui| match mode {
                        Mode::Access => self.access_controls(ui),
                        Mode::Help => {
                            tour.desk.show(ui, self, &mut action, &mut tour.focus, enter);
                        }
                        Mode::Practice => tour.exercise.show(ui, &mut action, &mut tour.focus, focus),
                        _ => {}
                    },
                );
            });
        });
        self.tour = Some(tour);
        self.learn_act(action);
    }
}

impl Desk {
    fn filters(&mut self, ui: &mut egui::Ui, focus: bool, mark: Option<Mark>, action: &mut Action) -> bool {
        let mut enter = false;
        if self.tab != 2 {
            let find = crate::ui::find_box::show(ui, &mut self.query, Id::unique("help-search"), &t!("tour-find"), ui.available_width());
            if focus && self.return_to.is_none() {
                find.request_focus();
            }
            enter = find.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if find.changed() {
                self.top = true;
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (i, name) in [t!("tour-all"), t!("tour-terms"), t!("setup-tour-title")].into_iter().enumerate() {
                let tab = chip(ui, i == self.tab, &name);
                if focus && self.tab == 2 && i == 2 {
                    tab.request_focus();
                }
                if tab.clicked() {
                    self.tab = i;
                    self.top = true;
                    ui.ctx().request_repaint();
                }
            }
            if self.tab != 2 && let Some(saved) = mark
                && ui.link(t!("queue-go-on")).tip(resume_title(saved)).clicked()
            {
                *action = Action::Resume(saved);
            }
        });
        enter
    }

    fn training(&mut self, ui: &mut egui::Ui, app: &mut App, action: &mut Action) {
        if let Some(mark) = app.learning.mark {
            row_card(ui, Icon::Clock, &resume_title(mark), |ui| {
                if ui.button(t!("queue-go-on")).clicked() {
                    *action = Action::Resume(mark);
                }
            });
        }
        for (icon, label, mark) in [
            (Icon::Home, answers::walk(), Mark::Walk(Part::Main, 1)),
            (Icon::Dots, t!("tour-tips"), Mark::Walk(Part::Tips, 0)),
            (Icon::Cube, t!("tour-practice"), Mark::Practice(0)),
        ] {
            if row(ui, icon, &label).clicked() {
                *action = Action::Resume(mark);
            }
        }
        ui.separator();
        if ui.link(t!("tour-reset")).clicked() {
            app.learning = Learning::default();
            app.learning.keep(&app.root);
            *self = Self::default();
            ui.ctx().request_repaint();
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut App, action: &mut Action, refocus: &mut bool, enter: bool) {
        if self.tab == 2 {
            self.training(ui, app, action);
            return;
        }
        if self.book.as_ref().is_none_or(|b| b.lang != crate::i18n::current()) {
            self.book = Some(Box::new(answers::Book::new()));
        }
        let book = self.book.as_ref().unwrap();
        if let Some(index) = self.selected {
            article(ui, app, &book.topics[index], action);
            return;
        }
        let q = book.query(&self.query);
        let searching = !self.query.trim().is_empty();
        let mut found = false;
        if self.tab == 0 {
            let hits = if searching { book.ranked(&q) } else { (0..book.topics.len()).collect() };
            for (k, index) in hits.into_iter().enumerate() {
                let topic = &book.topics[index];
                if searching && k == 0 {
                    group(ui, &answers::results());
                } else if !searching && k % 6 == 0 {
                    group(ui, &book.groups[k / 6]);
                }
                let r = ui.push_id(index, |ui| row(ui, topic.icon, &topic.name)).inner;
                if searching {
                    ui.indent(("preview", index), |ui| {
                        ui.label(RichText::new(&topic.answer).weak());
                    });
                    ui.add_space(6.0);
                }
                if self.return_to == Some(index) {
                    r.request_focus();
                    r.scroll_to_me(None);
                }
                if r.clicked() || (enter && searching && k == 0) {
                    self.selected = Some(index);
                    *refocus = true;
                    self.top = true;
                    ui.ctx().request_repaint();
                }
                found = true;
            }
        }
        self.return_to = None;
        if self.tab == 1 || searching {
            let tasks = found;
            let words = terms().into_iter().filter(|s| !searching || (!q.is_empty() && q.fits(&crate::matching::fold(s))));
            for s in words {
                if self.tab == 0 && tasks {
                    ui.separator();
                    if ui.link(answers::glossary()).clicked() {
                        self.tab = 1;
                        self.top = true;
                        ui.ctx().request_repaint();
                    }
                    break;
                }
                if self.tab == 0 && !found {
                    group(ui, &answers::glossary());
                }
                found = true;
                term::text(ui, &s, |s| s);
                ui.separator();
            }
        }
        if !found {
            if enter {
                ui.memory_mut(|m| m.request_focus(Id::unique("help-search")));
            }
            ui.add_space(10.0);
            ui.label(answers::empty());
            if ui.button(t!("pages-empty-clear")).clicked() {
                self.query.clear();
                self.tab = 0;
                *refocus = true;
                ui.ctx().request_repaint();
            }
        }
    }
}

fn group(ui: &mut egui::Ui, name: &str) {
    ui.add_space(6.0);
    ui.label(RichText::new(name).strong().color(*GREEN));
    ui.separator();
}

fn row(ui: &mut egui::Ui, icon: Icon, name: &str) -> egui::Response {
    let button = Button::new((icons::atom(icon, 17.0), name))
        .right_text(icons::atom(Icon::Next, 13.0))
        .min_size(vec2(ui.available_width(), 32.0))
        .frame_when_inactive(false)
        .wrap();
    ui.add(button)
}

fn can_jump(app: &App) -> bool {
    app.tune.is_none()
        && app.opts.open.is_none()
        && app.page.shown.is_none()
        && app.ask.open.is_none()
        && !app.history.shown()
        && !app.world.is_open()
        && app.tab != Tab::Settings
}

fn article(ui: &mut egui::Ui, app: &mut App, t: &answers::Topic, action: &mut Action) {
    use answers::Destination::*;
    ui.add_space(5.0);
    let head = ui.heading(RichText::new(&t.name).strong());
    ui.add_space(4.0);
    head.ctx.accesskit_node_builder(head.id, |n| n.set_live(egui::accesskit::Live::Polite));
    ui.label(&t.answer);
    ui.add_space(8.0);
    for (i, step) in t.steps.lines().enumerate() {
        ui.horizontal_top(|ui| {
            ui.strong(RichText::new(format!("{}.", i + 1)).color(*GREEN));
            ui.add(egui::Label::new(step).wrap());
        });
        ui.add_space(5.0);
    }
    egui::Frame::new().fill(ui.visuals().faint_bg_color).inner_margin(12).corner_radius(8.0).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.strong(answers::tip());
        ui.label(&t.note);
    });
    ui.add_space(10.0);
    if !can_jump(app) {
        ui.label(answers::blocked());
    } else if t.destination == Queue && app.queue.tasks.is_empty() {
        ui.label(answers::no_queue());
    } else if (t.destination != Page(Place::Upgrade) || app.game.is_none()) && primary(ui, &t.open, false) {
        match t.destination {
            Page(p) => *action = Action::Open(p),
            Queue => {
                app.queue.open = true;
                *action = Action::Close;
            }
            Search => {
                app.tune_search("");
                *action = Action::Close;
            }
        }
    }
    if t.destination == Page(Place::History) && ui.link(t!("tour-practice")).clicked() {
        *action = Action::Resume(Mark::Practice(0));
    }
}

#[derive(Default)]
pub(super) struct Exercise {
    stage: usize,
    choice: Option<usize>,
    confirm: bool,
}

impl Exercise {
    pub(super) fn at(stage: usize) -> Self {
        Self { stage, ..Self::default() }
    }
    pub(super) fn bookmark(&self) -> Option<Mark> {
        (self.stage < 3).then_some(Mark::Practice(self.stage))
    }

    fn advance(&mut self) {
        if self.stage < 2 || (self.stage == 2 && self.choice == Some(0) && self.confirm) {
            *self = Self::at(self.stage + 1);
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, action: &mut Action, refocus: &mut bool, focus: bool) {
        ui.label(t!("tour-practice.text"));
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            dots(ui, self.stage.min(2), 3);
            ui.strong(t!("tour-step", n = (self.stage + 1).min(3), total = 3));
        });
        let stage = self.stage;
        let progress = ui.ctx().animate_value_with_time(Id::unique("practice-step"), ((stage + 1) as f32 / 3.0).min(1.0), anim(0.26));
        let bar = ui.add(egui::ProgressBar::new(progress).desired_height(5.0).fill(ACCENT));
        name_for_reader(&bar, || t!("tour-step", n = (stage + 1).min(3), total = 3));
        ui.add_space(8.0);
        if self.confirm {
            section_card(ui, Icon::Clock, &t!("tour-confirm"), "Cloud Atlas   1.7.2 → 1.7.1", |ui| {
                if primary(ui, &t!("history-undo"), focus) {
                    self.advance();
                }
                if ui.button(t!("common-cancel")).clicked() {
                    self.confirm = false;
                    *refocus = true;
                }
            });
        } else {
            match stage {
                0 => {
                    section_card(ui, Icon::Cube, &t!("main-nav-build"), &t!("tour-example"), |ui| {
                        for (name, v) in [("Amber Leaves", "2.4.1"), ("Cloud Atlas", "1.7.1"), ("Meadow Notes", "4.2.1")] {
                            ui.horizontal_wrapped(|ui| {
                                icons::show(ui, Icon::Cube, 22.0, if v == "1.7.1" { *BLUE } else { *GREEN });
                                ui.label(format!("{name}   {v}"));
                                if v == "1.7.1" && primary(ui, &t!("pages-update", tag = ""), focus) {
                                    self.advance();
                                }
                            });
                        }
                    });
                }
                1 => {
                    section_card(ui, Icon::Up, "Cloud Atlas   1.7.1 → 1.7.2", &t!("tour-history.text"), |ui| {
                        if primary(ui, &t!("tour-update"), focus) {
                            self.advance();
                        }
                        if ui.button(t!("tour-back")).clicked() {
                            *self = Self::default();
                        }
                    });
                }
                2 => {
                    ui.heading(t!("history-title"));
                    ui.label(t!("tour-pick"));
                    for (k, label) in ["Cloud Atlas   1.7.2 → 1.7.1", "Cloud Atlas   1.7.1 → 1.7.0"].iter().enumerate() {
                        let row = ui.add(
                            Button::new((icons::atom(Icon::Clock, 18.0), *label))
                                .min_size(vec2(ui.available_width(), 43.0))
                                .selected(self.choice == Some(k)),
                        );
                        if focus && k == 0 {
                            row.request_focus();
                        }
                        if row.clicked() {
                            self.choice = Some(k);
                            ui.ctx().request_repaint();
                        }
                    }
                    if self.choice == Some(1) {
                        let line = ui.colored_label(*ORANGE, t!("tour-wrong"));
                        line.ctx.accesskit_node_builder(line.id, |node| node.set_live(egui::accesskit::Live::Polite));
                    }
                    let enabled = self.choice == Some(0);
                    if ui
                        .add_enabled(enabled, green_button(Icon::Clock, 15.0, t!("history-undo")))
                        .on_disabled_hover_text(t!("tour-pick"))
                        .clicked()
                    {
                        self.confirm = true;
                        *refocus = true;
                    }
                }
                _ => {
                    section_card(ui, Icon::Check, &t!("tour-success"), "Cloud Atlas   1.7.1", |ui| {
                        if primary(ui, &t!("tour-finish"), focus) {
                            *action = Action::Close;
                        }
                        if ui.button(t!("tour-again")).clicked() {
                            *self = Self::default();
                        }
                    });
                }
            }
        }
        if self.stage != stage || *refocus {
            *refocus = true;
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{Window, game_folder};
    use egui::accesskit::{ActionRequest, TreeId};

    fn press(w: &mut Window, app: &mut App, name: &str) {
        let tree = w.settle(app);
        let target_node = tree.nodes.iter().find(|(_, n)| n.label() == Some(name)).unwrap_or_else(|| panic!("no {name}")).0;
        w.draw_with(
            app,
            vec![egui::Event::AccessKitActionRequest(ActionRequest {
                action: egui::accesskit::Action::Click,
                target_tree: TreeId::ROOT,
                target_node,
                data: None,
            })],
        );
    }

    fn key(key: egui::Key, modifiers: egui::Modifiers) -> Vec<egui::Event> {
        vec![egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }]
    }

    #[test]
    fn closing_help_restores_the_button_before_the_next_tab() {
        use egui::Key;
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, game_folder("help-return"));
        let mut w = Window::new(&ctx, 1280., 820.);
        w.settle(&mut app);
        let mut press = |k| {
            let mut events = key(k, egui::Modifiers::NONE);
            events.push(egui::Event::Key { key: k, physical_key: None, pressed: false, repeat: false, modifiers: Default::default() });
            w.draw_with(&mut app, events);
            w.settle(&mut app).focus
        };
        let first = press(Key::Tab);
        press(Key::Tab);
        let button = press(Key::Tab);
        assert_ne!(press(Key::Enter), button);
        assert_eq!(press(Key::Escape), button);
        assert_ne!(press(Key::Tab), first);
    }

    #[test]
    fn player_questions_find_the_right_task_first() {
        let book = answers::Book::new();
        for (i, text) in [
            "почему игра не запускается", "откатить обновление", "зачем нужен ещё один мод",
            "зависла загрузка", "игра лагает", "GitHub", "сменить профиль", "первые моды",
            "скачать мод", "выключить мод", "обновить майнкрафт", "как найти настройку",
            "карта мира", "удалить чанки", "нет места на диске", "текстуры", "тени Iris",
            "набор данных", "передать сборку", "не пускает на сервер", "конфликт клавиш",
            "отключить бета", "крупный шрифт", "Ctrl+K",
        ].into_iter().enumerate() {
            let result = book.ranked(&book.query(text));
            assert_eq!(result.first(), Some(&i), "{text} {result:?}");
        }
        assert!(book.ranked(&book.query("qzxwzxy")).is_empty());
    }

    #[test]
    fn empty_search_glossary_and_unavailable_actions() {
        let ctx = egui::Context::default();
        let root = game_folder("help-empty");
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Default::default());
        app.open_help();
        let mut w = Window::new(&ctx, 900.0, 560.0);
        let book = answers::Book::new();
        let first = book.topics[2].name.as_str();
        let before = std::fs::read(prefs::settings_path(&root)).unwrap();
        app.tour.as_mut().unwrap().desk.query = "qzxwzxy".into();
        let empty = w.settle(&mut app);
        assert!(crate::testkit::node(&empty, &answers::empty()).is_some());
        press(&mut w, &mut app, &t!("pages-empty-clear"));
        assert!(app.tour.as_ref().unwrap().desk.query.is_empty());
        app.tour.as_mut().unwrap().desk.query = "библиотек".into();
        let results = w.settle(&mut app);
        assert!(crate::testkit::node(&results, first).is_some());
        press(&mut w, &mut app, &answers::glossary());
        let glossary = w.settle(&mut app);
        assert!(crate::testkit::node(&glossary, first).is_none());
        assert_eq!(app.tour.as_ref().unwrap().desk.query, "библиотек");
        press(&mut w, &mut app, &t!("tour-all"));
        w.draw_with(&mut app, key(egui::Key::Escape, egui::Modifiers::NONE));
        press(&mut w, &mut app, &book.topics[3].name);
        let queue = w.settle(&mut app);
        assert!(crate::testkit::node(&queue, &answers::no_queue()).is_some());
        assert!(crate::testkit::node(&queue, &book.topics[3].open).is_none());
        assert_eq!(before, std::fs::read(prefs::settings_path(&root)).unwrap());
        assert!(app.queue.tasks.is_empty());
    }

    #[test]
    fn help_keyboard_and_back_keep_the_results_and_jump_only_when_safe() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, game_folder("answer-back"));
        app.report = Some(Default::default());
        let mut w = Window::new(&ctx, 900.0, 560.0);
        let book = answers::Book::new();
        app.open_help();
        w.settle(&mut app);
        w.draw_with(&mut app, vec![egui::Event::Text("краш".into())]);
        w.settle(&mut app);
        w.draw_with(&mut app, key(egui::Key::Enter, egui::Modifiers::NONE));
        assert_eq!(app.tour.as_ref().unwrap().desk.selected, Some(0));
        w.settle(&mut app);
        w.draw_with(&mut app, key(egui::Key::Escape, egui::Modifiers::NONE));
        let desk = &app.tour.as_ref().unwrap().desk;
        assert!(desk.selected.is_none());
        assert_eq!(desk.query, "краш");
        press(&mut w, &mut app, &book.topics[0].name);
        w.settle(&mut app);
        w.draw_with(&mut app, key(egui::Key::K, egui::Modifiers::COMMAND));
        w.settle(&mut app);
        assert!(ctx.memory(|m| m.has_focus(Id::unique("help-search"))));
        press(&mut w, &mut app, &book.topics[0].name);
        app.tab = Tab::Settings;
        let tree = w.settle(&mut app);
        assert!(crate::testkit::node(&tree, &book.topics[0].open).is_none());
        assert!(crate::testkit::node(&tree, &answers::blocked()).is_some());
        press(&mut w, &mut app, &answers::back());
        assert_eq!(app.tour.as_ref().unwrap().desk.query, "краш");
        app.tab = Tab::Home;
        press(&mut w, &mut app, &book.topics[0].name);
        press(&mut w, &mut app, &book.topics[0].open);
        assert!(app.tour.is_none() && app.tab == Tab::Crashes);
        assert!(app.queue.tasks.is_empty());
    }

    #[test]
    #[ignore] // Changes the process language and theme.
    fn help_in_every_language() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, game_folder("answer-languages"));
        app.report = Some(Default::default());
        app.open_help();
        for lang in crate::i18n::LANGS {
            app.set_language(&ctx, Some(lang.code));
            let book = answers::Book::new();
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n").join(lang.code).join("answers.ftl");
            let local = std::fs::read_to_string(file).unwrap();
            assert_eq!(book.topics.len(), 24);
            for (i, t) in book.topics.iter().enumerate() {
                let title = format!(" = {}", t.name);
                assert!(local.lines().any(|l| l.starts_with("answers-") && l.ends_with(&title)), "{} {}", lang.code, t.name);
                let valid = |s: &str| !s.contains(['{', '}']) && !s.starts_with("answers-") && s.chars().count() >= 5;
                assert!(valid(&t.name) && valid(&t.open) && valid(&t.answer) && valid(&t.note), "{} {i}", lang.code);
                assert!(t.steps.lines().count() >= 2 && t.steps.lines().all(valid), "{} {i} {}", lang.code, t.steps);
                assert_ne!(t.answer, t.note);
                assert!(t.answer.chars().count() + t.steps.chars().count() + t.note.chars().count() >= 48);
                assert_eq!(book.ranked(&book.query(&t.name)).first(), Some(&i), "{} {}", lang.code, t.name);
            }
            for (width, height, theme, text) in [(900., 560., ThemePick::Dark, 0), (1707., 996., ThemePick::Light, 2), (520., 360., ThemePick::Light, 4)] {
                app.look.theme = theme;
                app.look.text = Some(text);
                app.look.apply(&ctx, 0);
                let mut w = Window::new(&ctx, width, height);
                let desk = &mut app.tour.as_mut().unwrap().desk;
                *desk = Desk::default();
                let list = w.settle(&mut app);
                assert!(crate::testkit::node(&list, &book.topics[0].name).is_some());
                let dialog = || ctx.memory(|m| m.area_rect(Id::unique("learning-desk"))).unwrap();
                assert!(ctx.content_rect().expand(1.0).contains_rect(dialog()), "{} {width} {:?}", lang.code, dialog());
                for i in 0..24 {
                    let desk = &mut app.tour.as_mut().unwrap().desk;
                    desk.selected = Some(i);
                    desk.top = true;
                    w.draw(&mut app);
                    w.draw(&mut app);
                    let tree = w.draw(&mut app);
                    let rect = dialog();
                    assert!(ctx.content_rect().expand(1.0).contains_rect(rect), "{} {i} {width} {rect:?}", lang.code);
                    let t = &book.topics[i];
                    assert!(crate::testkit::node(&tree, &t.name).is_some(), "{} {}", lang.code, t.name);
                    assert!(crate::testkit::node(&tree, &t.answer).is_some(), "{} {}", lang.code, t.answer);
                }
            }
        }
        crate::i18n::set("ru");
    }

    #[test]
    fn help_keeps_the_query_when_returning_from_news() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, game_folder("learning-news"));
        let mut w = Window::new(&ctx, 900.0, 560.0);
        app.report = Some(Default::default());
        app.go_place(Place::Help);
        let desk = &mut app.tour.as_mut().unwrap().desk;
        desk.query = "Cloud".into();
        desk.tab = 1;
        press(&mut w, &mut app, &t!("update-news-title"));
        assert_eq!(app.tour.as_ref().unwrap().mode, Mode::News);
        let esc = || vec![egui::Event::Key {key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE}];
        if app.reading_news() {
            w.settle(&mut app);
            w.draw_with(&mut app, esc());
        }
        w.settle(&mut app);
        let tour = app.tour.as_ref().unwrap();
        assert_eq!(tour.mode, Mode::Help);
        assert_eq!((tour.desk.tab, tour.desk.query.as_str()), (1, "Cloud"));
        w.draw_with(&mut app, esc());
        assert!(app.tour.as_ref().unwrap().desk.query.is_empty());
        assert!(app.queue.tasks.is_empty());
    }

    #[test]
    fn practice_rejects_the_wrong_entry_and_returns_only_the_sample() {
        let ctx = egui::Context::default();
        let root = game_folder("example-history");
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Default::default());
        let folder = root.join("mods");
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("Cloud Atlas-1.7.1.jar");
        std::fs::write(&file, b"player data").unwrap();
        let before = std::fs::read(prefs::settings_path(&root)).unwrap();
        let mut w = Window::new(&ctx, 900.0, 560.0);
        app.open_help();
        press(&mut w, &mut app, &t!("setup-tour-title"));
        press(&mut w, &mut app, &t!("tour-practice"));
        press(&mut w, &mut app, &t!("pages-update", tag = ""));
        press(&mut w, &mut app, &t!("tour-update"));
        press(&mut w, &mut app, "Cloud Atlas   1.7.1 → 1.7.0");
        let t = app.tour.as_mut().unwrap();
        assert_eq!(t.exercise.choice, Some(1));
        t.exercise.advance();
        assert_eq!(t.exercise.stage, 2);
        press(&mut w, &mut app, "Cloud Atlas   1.7.2 → 1.7.1");
        press(&mut w, &mut app, &t!("history-undo"));
        press(&mut w, &mut app, &t!("common-cancel"));
        assert!(!app.tour.as_ref().unwrap().exercise.confirm);
        press(&mut w, &mut app, &t!("history-undo"));
        press(&mut w, &mut app, &t!("history-undo"));
        assert_eq!(app.tour.as_ref().unwrap().exercise.stage, 3);
        press(&mut w, &mut app, &t!("tour-again"));
        assert_eq!(app.tour.as_ref().unwrap().exercise.stage, 0);
        assert_eq!(before, std::fs::read(prefs::settings_path(&root)).unwrap());
        assert_eq!(std::fs::read(file).unwrap(), b"player data");
        assert_eq!(std::fs::read_dir(folder).unwrap().count(), 1);
        assert!(app.queue.tasks.is_empty() && app.ask.open.is_none() && !app.history.shown());
        assert!(app.rx.try_recv().is_err() && app.report.as_ref().unwrap().items.is_empty());
        app.learn_act(Action::Later);
        assert_eq!(Learning::load(&root).mark, Some(Mark::Practice(0)));
    }

    #[test]
    fn hidden_resume_point_can_be_recovered_or_reset_from_help() {
        let root = game_folder("learning-reminder");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(Default::default());
        app.play.probed = 5000.0;
        app.start_part(Part::Tips);
        app.learn_act(Action::Move(3));
        app.learn_act(Action::Later);
        let mut w = Window::new(&ctx, 1280.0, 820.0);
        press(&mut w, &mut app, &t!("tour-hide"));
        let saved = Learning::load(&root);
        assert!(saved.paused() && saved.hidden);
        app.open_help();
        press(&mut w, &mut app, &t!("setup-tour-title"));
        press(&mut w, &mut app, &t!("queue-go-on"));
        assert_eq!(app.tour.as_ref().unwrap().bookmark(), Some(Mark::Walk(Part::Tips, 3)));
        app.learn_act(Action::Later);
        app.learning.muted = 1;
        press(&mut w, &mut app, &t!("tour-reset"));
        let saved = Learning::load(&root);
        assert!(!saved.paused() && !saved.hidden && saved.muted == 0);
    }
}
