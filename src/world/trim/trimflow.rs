//! A cell represents one region, or a consecutive group on a large map.
//! All transitions follow worker messages or the actual restore tasks.
use super::*;
use crate::queue::{Queue, State};
use egui::{pos2};

#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(super) enum Phase {
    #[default]
    Reading,
    Writing,
    Finished,
    Stopped,
    Error,
    Confirm,
    Restoring,
    Restored,
    Failed,
}

#[derive(Default)]
pub(super) struct Flow {
    pub phase: Phase,
    pub dim: String,
    pub processed: usize,
    pub total: usize,
    pub backups: Vec<PathBuf>,
    pub shown: bool,
    pub files: Vec<String>,
    pub tasks: Vec<u64>,
    prior: Phase,
}

impl Flow {
    pub fn start(dim: String) -> Self {
        Self { dim, shown: true, ..Default::default() }
    }

    pub fn finish(&mut self, done: &cut::Done, backups: Vec<PathBuf>) {
        self.phase = if done.open || done.stopped || !done.skipped.is_empty() {
            Phase::Error
        } else if done.cancelled { Phase::Stopped } else { Phase::Finished };
        self.files = done.skipped.iter().map(|(file, _)| file.clone()).collect();
        self.backups = backups;
        self.shown = true;
    }

    fn poll(&mut self, queue: &Queue) -> bool {
        if self.phase != Phase::Restoring { return false; }
        for id in &self.tasks {
            let Some(task) = queue.tasks.iter().find(|t| t.id == *id) else {
                self.phase = Phase::Failed;
                return true;
            };
            if task.active() { return false; }
            if task.state != State::Done || task.failed() > 0 || task.done.len() != task.fixes.len() {
                self.phase = Phase::Failed;
                return true;
            }
        }
        self.phase = if self.tasks.is_empty() { Phase::Failed } else { Phase::Restored };
        true
    }
}

fn title(phase: Phase, stopping: bool) -> String {
    match phase {
        Phase::Reading | Phase::Writing if stopping => t!("trimflow-stopping"),
        Phase::Reading | Phase::Writing => t!("trimflow-title"),
        Phase::Finished => t!("trimflow-done"),
        Phase::Stopped => t!("trimflow-stopped"),
        Phase::Error => t!("trimflow-error"),
        Phase::Confirm => t!("trimflow-restore"),
        Phase::Restoring => t!("trimflow-restoring"),
        Phase::Restored => t!("trimflow-restored"),
        Phase::Failed => t!("trimflow-failed"),
    }
}

pub(super) fn exit_labels() -> (String, String, String) {
    (t!("trimflow-exit"), t!("trimflow-continue"), t!("trimflow-quit"))
}

fn chart(ui: &mut egui::Ui, flow: &Flow, stopping: bool) {
    let (done, all) = (flow.processed, flow.total);
    if all == 0 { return; }
    let active = flow.phase == Phase::Writing && done < all;
    let error = matches!(flow.phase, Phase::Error | Phase::Failed);
    let working = if stopping { *ORANGE } else { *BLUE };
    let plain = ui.visuals().widgets.inactive.bg_fill;
    let key = ui.scope_id().with(("regions", &flow.dim));
    let count = all.min((ui.available_width() / 14.0).max(1.0) as usize);
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), egui::Sense::hover());
    let width = (area.width() + 4.0) / count as f32;
    for i in 0..count {
        let id = key.with(i);
        let (a, b) = (i * all / count, (i + 1) * all / count);
        let complete = b <= done;
        let current = active && (a..b).contains(&done);
        let x = area.left() + i as f32 * width;
        let rect = Rect::from_min_size(pos2(x, area.top()), vec2(width - 4.0, area.height()));
        let color = if complete { if error { *ORANGE } else { *GREEN } } else if current { working } else { plain };
        let tint = glide(ui.ctx(), id.with("tint"), color, if current { 0.59 } else { 0.23 });
        ui.painter().rect_filled(rect, 4.0, if complete || current { mix(plain, tint, 0.68) } else { tint });
        if current || complete {
            ui.painter().rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), rect.top()+4.0)), 2.0, tint);
        }
        if changed(ui.ctx(), id, &complete).is_some() && complete {
            kick(ui.ctx(), id);
        }
        if complete && !error && width >= 20.0 {
            let k = kicked(ui.ctx(), id, play(0.23)).map_or(1.0, ease);
            icons::check(ui.painter(), Rect::from_center_size(rect.center(), vec2(16.0, 16.0)), k, Color32::WHITE);
        } else if !current && !complete && a < done {
            let fraction = (done - a) as f32 / (b - a) as f32;
            ui.painter().rect_filled(Rect::from_min_size(rect.min, vec2(rect.width()*fraction, rect.height())), 2.0, *GREEN);
        }
    }
    ui.horizontal_wrapped(|ui| {
        dot(ui, if error { *ORANGE } else { *GREEN });
        ui.label(t!("trimflow-count", n = done));
        if active {
            dot(ui, working);
            ui.label(t!("trimflow-region", n = done + 1));
        }
        dot(ui, ui.visuals().weak_text_color());
        ui.label(t!("trimflow-left", n = all.saturating_sub(done + usize::from(active))));
    });
}

fn note(ui: &mut egui::Ui, icon: Icon, color: Color32, text: &str) {
    let id = ui.next_auto_id();
    if changed(ui.ctx(), id, &text.to_owned()).is_some() { kick(ui.ctx(), id); }
    let k = kicked(ui.ctx(), id, anim(0.18)).map_or(1.0, ease);
    let tint = glide(ui.ctx(), id.with("note"), color, 0.18);
    tinted(ui, tint, |ui| {
        ui.horizontal(|ui| {
            icons::show(ui, icon, 21.0, tint);
            ui.set_opacity(0.7 + 0.3 * k);
            ui.add(egui::Label::new(text).wrap());
        });
    });
}

impl App {
    pub(in crate::world) fn trim_panel(&mut self, w: &mut Win, ctx: &egui::Context) -> bool {
        let running = w.trim.trimming.is_some();
        let stopping = running && w.trim.stop.load(Ordering::Relaxed);
        if w.trim.flow.poll(&self.queue) {
            Self::refresh_land(w);
            let phase = w.trim.flow.phase;
            w.trim.result = Some((title(phase, false), phase == Phase::Restored));
        }
        let f = &mut w.trim.flow;
        if !running && !f.shown { return false; }
        let phase = f.phase;
        let waiting = phase == Phase::Restoring;
        let restoring = phase == Phase::Confirm;
        let mut back = false;
        let mut restore = false;
        let mut stop = false;
        let header = if waiting && self.queue.paused { t!("trimflow-paused") } else { title(phase, stopping) };
        let width = (ctx.content_rect().width() - 76.0).clamp(270.0, 654.0);
        let close = dismissible(ctx, if restoring { "trim-restore" } else { "trim-progress" }, width, &header, |ui| {
            crate::ui::giving_way(ui, f32::INFINITY, |ui, room| {
                egui::ScrollArea::vertical().id_salt("trim-state").max_height(room).auto_shrink([false, true]).roomy(ui, |ui| {
                    let place = if f.dim.is_empty() { w.name.clone() } else { format!("{} · {}", w.name, dim_name(&f.dim)) };
                    ui.add(egui::Label::new(RichText::new(place).weak()).wrap());
                    ui.add_space(10.0);
                    if f.total > 0 && !restoring && !waiting {
                        egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(12).inner_margin(15).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new(t!("trimflow-regions", n = f.processed, all = f.total)).size(22.0).strong()).tip(super::progress_label(f.processed, f.total));
                                if running && f.processed < f.total {
                                    let color = if stopping { *ORANGE } else { *BLUE };
                                    pill(ui, &t!("trimflow-region", n = f.processed + 1), color.gamma_multiply(0.16), color);
                                }
                            });
                            ui.add_space(7.0);
                            chart(ui, f, stopping);
                        });
                        ui.add_space(6.0);
                    }
                    match phase {
                        Phase::Writing | Phase::Reading if stopping => note(ui, Icon::Clock, *ORANGE, &t!("trimflow-wait")),
                        Phase::Reading => note(ui, Icon::Clock, *BLUE, &t!("trimflow-reading")),
                        Phase::Writing => note(ui, Icon::Clock, *BLUE, &t!("trimflow-safe")),
                        Phase::Confirm => note(ui, Icon::Undo, *ORANGE, &super::undo_note()),
                        Phase::Restoring => note(ui, Icon::Clock, *BLUE, &header),
                        Phase::Restored => note(ui, Icon::Check, *GREEN, &header),
                        Phase::Failed => note(ui, Icon::Alert, *ORANGE, &header),
                        _ => {
                            let error = phase == Phase::Error;
                            if let Some((message, _)) = &w.trim.result {
                                note(ui, if error { Icon::Alert } else { Icon::Check }, if error { *ORANGE } else { *GREEN }, message);
                            }
                            if !f.files.is_empty() {
                                egui::CollapsingHeader::new(t!("trimflow-skipped", n = f.files.len())).id_salt("trim-skipped").show(ui, |ui| {
                                    for file in &f.files { ui.add(egui::Label::new(file).wrap()); }
                                });
                            }
                        }
                    }
                    if restoring && self.play.running { ui.label(t!("common-close-game-first")); }
                    if running || !f.backups.is_empty() && !matches!(phase, Phase::Failed | Phase::Restored | Phase::Restoring) {
                        ui.add_space(5.0);
                        let text = if self.world.after_stop { t!("trimflow-leaving") } else if running { t!("trimflow-closed") } else { t!("trimflow-backups", n = f.backups.len()) };
                        egui::Frame::new().corner_radius(10).inner_margin(14).fill(mix(ui.visuals().window_fill(), ui.visuals().text_color(), 0.045)).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                icons::show(ui, Icon::Folder, 20.0, GREEN);
                                ui.add(egui::Label::new(text).wrap());
                            });
                        });
                        if restoring {
                            for path in f.backups.iter().rev() {
                                ui.label(changes::name(path));
                            }
                        }
                    }
                });
            });
            ui.add_space(10.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if running {
                    if stopping {
                        ui.label(if f.total > 0 { super::finishing() } else { t!("trimflow-stopping") });
                    } else {
                        let text = if phase == Phase::Writing && f.processed < f.total {
                            t!("trimflow-stop", n = f.processed + 1)
                        } else { t!("common-stop") };
                        stop = ui.button((icons::atom(Icon::Pause, 16.0), text)).clicked();
                    }
                } else {
                    // Gone well, there is nothing to do but close it; gone wrong, the world back is the thing to do.
                    let well = matches!(phase, Phase::Finished | Phase::Stopped);
                    let copies = !f.backups.is_empty() && !matches!(phase, Phase::Restoring | Phase::Restored | Phase::Failed);
                    if well {
                        back = primary(ui, true, &t!("common-close"), ACCENT).clicked();
                        restore = copies && ui.button(t!("trimflow-restore")).clicked();
                    } else {
                        if copies {
                            let go = if restoring { t!("windows-undo") } else { t!("trimflow-restore") };
                            restore = primary(ui, !restoring || !self.play.running && !self.queue.busy(), &go, ACCENT).clicked();
                        }
                        back = ui.button(if restoring { t!("common-cancel") } else { t!("common-close") }).clicked();
                    }
                }
            });
        });
        if stop {
            w.trim.stop();
        } else if close || back {
            if running {
                if !stopping { self.world.ask_exit = true; }
            } else if restoring {
                f.phase = f.prior;
            } else {
                if matches!(phase, Phase::Stopped | Phase::Error | Phase::Finished)
                    && let Some((message, ok)) = &w.trim.result
                {
                    let undo = f.backups.iter().rev().cloned().map(Fix::Restore).collect();
                    self.toast.push(crate::screens::dialogs::Toast::new(!ok, message.lines().map(str::to_owned).collect(), undo, ts!("windows-undo")));
                }
                f.shown = false;
            }
        } else if restore && !restoring {
            f.prior = phase;
            f.phase = Phase::Confirm;
        } else if restore {
            f.tasks = self.restore_batches(&w.name, &f.backups);
            f.phase = Phase::Restoring;
        }
        if stop || close || back || restore { ctx.request_repaint(); }
        true
    }

    fn restore_batches(&mut self, world: &str, backups: &[PathBuf]) -> Vec<u64> {
        let mut tasks = Vec::new();
        let mut after = None;
        for path in backups.iter().rev() {
            let fix = Fix::Restore(path.clone());
            let game = self.game_at(None, std::slice::from_ref(&fix));
            let id = self.enqueue_as(game, vec![fix], Some(format!("{} · {world}", t!("windows-undo")).into()), after);
            tasks.push(id);
            after = Some(id);
        }
        tasks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // changes the global language; run with every_language in one thread
    fn trim_panel_in_every_language() {
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let root = crate::testkit::game_folder("trim-languages");
            let world = root.join("saves/Long world name with many islands and a harbour on the northern coast");
            std::fs::create_dir_all(world.join("region")).unwrap();
            let ctx = egui::Context::default();
            let mut app = App::before_check(&ctx, root.clone());
            let mut win = crate::testkit::Window::new(&ctx, 900.0, 560.0);
            app.open_world(&world);
            let w = app.world.win.as_mut().unwrap();
            w.trim.reading("minecraft:overworld".into());
            w.trim.progress_step(1200, 2000);
            let tree = win.settle(&mut app);
            let words = t!("trimflow-stop", n = 1201);
            let button = crate::testkit::node(&tree, &words).expect("stop button");
            let r = button.bounds().unwrap();
            assert!(r.x0 >= 0.0 && r.x1 <= 901.0 && r.y1 <= 561.0, "{}: {r:?}", lang.code);
            drop(app);
            let _ = std::fs::remove_dir_all(root);
        }
        crate::i18n::set("ru");
    }

    #[test]
    fn backups_restore_newest_first_and_wait_for_the_previous_one() {
        let root = crate::testkit::game_folder("trim-restore-order");
        let mut app = App::before_check(&egui::Context::default(), root.clone());
        app.queue.paused = true;
        let paths = ["old", "new"].map(|s| changes::backup_dir(&root).join(s));
        let ids = app.restore_batches("W", &paths);
        assert_eq!(ids.len(), 2);
        assert_eq!(app.queue.tasks[0].fixes, [Fix::Restore(paths[1].clone())]);
        assert_eq!(app.queue.tasks[1].fixes, [Fix::Restore(paths[0].clone())]);
        assert_eq!(app.queue.tasks[1].after, Some(ids[0]));
        assert_eq!(app.queue.tasks[0].state, State::Waits);
        app.queue.tasks.clear();
        let _ = std::fs::remove_dir_all(root);
    }

    /// How a trim went, in the lowest window, with thirty files passed by: its title and its buttons are on screen.
    #[test]
    fn the_result_fits_a_low_window() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("trim-result-low");
        let world = root.join("saves/W");
        std::fs::create_dir_all(world.join("region")).unwrap();
        std::fs::write(world.join("level.dat"), "").unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.open_world(&world);
        for phase in [Phase::Error, Phase::Confirm] {
            let w = app.world.win.as_mut().unwrap();
            w.trim.reading("minecraft:overworld".into());
            w.trim.progress_step(12, 40);
            app.world.worker = None;
            let w = app.world.win.as_mut().unwrap();
            w.trim.result = Some(("30".into(), false));
            let f = &mut w.trim.flow;
            f.phase = phase;
            f.backups = (0..30).map(|k| PathBuf::from(format!("b{k}"))).collect();
            f.files = (0..30).map(|k| format!("r.{k}.0.mca")).collect();
            w.trim.trimming = None;
            let t = crate::testkit::Window::new(&ctx, 813.0, 418.0).settle(&mut app);
            let names = if phase == Phase::Confirm { [title(phase, false), t!("common-cancel"), t!("windows-undo")] } else { [title(phase, false), t!("common-close"), t!("trimflow-restore")] };
            crate::testkit::on_screen(&t, 418.0, &names);
        }
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    /// After a trim «Закрыть» is the first button, and after one that went wrong the way back is. «Вернуть» in its question
    /// is first too, but Enter pressed at once returns nothing.
    #[test]
    fn the_end_of_a_trim_and_its_question() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("trim-end");
        let world = root.join("saves/W");
        std::fs::create_dir_all(world.join("region")).unwrap();
        std::fs::write(world.join("level.dat"), "").unwrap();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.open_world(&world);
        app.world.worker = None;
        let (close, back, undo, cancel) = (t!("common-close"), t!("trimflow-restore"), t!("windows-undo"), t!("common-cancel"));
        for (phase, first, second) in [(Phase::Finished, &close, &back), (Phase::Stopped, &close, &back), (Phase::Error, &back, &close), (Phase::Confirm, &undo, &cancel)] {
            let w = app.world.win.as_mut().unwrap();
            w.trim.result = Some(("30".into(), true));
            w.trim.trimming = None;
            let f = &mut w.trim.flow;
            (f.shown, f.phase, f.prior, f.backups) = (true, phase, Phase::Finished, vec![PathBuf::from("b")]);
            let mut win = crate::testkit::Window::new(&ctx, 900.0, 560.0);
            let t = win.settle(&mut app);
            // The lowest of the name: the cross at the top is «Закрыть» too.
            let at = |name: &str| t.nodes.iter().filter(|(_, n)| n.role() == egui::accesskit::Role::Button && n.label() == Some(name)).filter_map(|(_, n)| n.bounds()).max_by(|a, b| a.y0.total_cmp(&b.y0)).unwrap();
            assert!(at(first).x1 <= at(second).x0 && at(first).x0 < 200.0, "{first} {:?}, {second} {:?}", at(first), at(second));
            if phase == Phase::Confirm {
                let enter = [true, false].map(|pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default() });
                win.draw_with(&mut app, enter.to_vec());
                win.settle(&mut app);
                assert!(app.queue.tasks.is_empty() && app.world.win.as_ref().unwrap().trim.flow.phase == Phase::Finished, "the question closed, nothing returned");
            }
        }
        drop(app);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn only_complete_tasks_mean_restored() {
        let root = crate::testkit::game_folder("trim-flow-queue");
        let mut queue = Queue::new(None);
        let mut flow = Flow { phase: Phase::Restoring, ..Default::default() };
        for i in 0..2 {
            let game = crate::queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: "test".into() };
            let fix = Fix::Restore(changes::backup_dir(&root).join(i.to_string()));
            let id = queue.push(crate::queue::Title::Undo, game, vec![fix], (Vec::new(), true));
            flow.tasks.push(id);
        }
        assert!(!flow.poll(&queue));
        queue.tasks[0].state = State::Done;
        let first = queue.tasks[0].fixes[0].clone();
        queue.tasks[0].done.push((first, true));
        assert!(!flow.poll(&queue));
        let task = &mut queue.tasks[1];
        task.state = State::Done;
        task.done.push((task.fixes[0].clone(), false));
        assert!(flow.poll(&queue));
        assert_eq!(flow.phase, Phase::Failed);
        flow.phase = Phase::Restoring;
        queue.tasks[1].done[0].1 = true;
        assert!(flow.poll(&queue));
        assert_eq!(flow.phase, Phase::Restored);
        flow.phase = Phase::Restoring;
        queue.tasks.pop();
        assert!(flow.poll(&queue));
        assert_eq!(flow.phase, Phase::Failed);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn stopping_is_not_finished_and_skips_are_not_success() {
        let mut trim = Trim::default();
        trim.reading("minecraft:overworld".into());
        assert_eq!(trim.flow.phase, Phase::Reading);
        trim.progress_step(7, 18);
        trim.stop();
        trim.stop();
        assert_eq!(trim.flow.phase, Phase::Writing);
        assert!(trim.stop.load(Ordering::Relaxed));
        trim.progress_step(8, 18);
        trim.flow.finish(&cut::Done { cancelled: true, ..Default::default() }, Vec::new());
        assert_eq!((trim.flow.phase, trim.flow.processed, trim.flow.total), (Phase::Stopped, 8, 18));
        trim.flow.finish(&cut::Done { skipped: vec![("r.1.0.mca".into(), cut::Skip::Changed)], ..Default::default() }, Vec::new());
        assert_eq!(trim.flow.phase, Phase::Error);
        assert_eq!(trim.flow.files, ["r.1.0.mca"]);
        trim.flow.finish(&cut::Done::default(), Vec::new());
        assert_eq!(trim.flow.phase, Phase::Finished);
    }
}
