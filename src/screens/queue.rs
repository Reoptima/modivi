//! The queue as the window shows it (`queue.rs` is the work itself): the line above the page saying what is being done
//! and how far, «Ход работы» unfolded under it (what is coming, what waits, what is done, with «Вернуть»), a row's
//! state in a list while its fix is in the queue, the question when Modivi is closed before the work is done, and the
//! card for work left from last time.

use crate::queue::{self, Close, Row, Sort, State, Task, Title, Wait};
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use crate::App;
use crate::apply::Fix;
use eframe::egui::{self, Align, Align2, Button, Color32, Layout, RichText, vec2};

/// How wide «Ход работы» is.
const PANEL: f32 = 598.0;

#[path = "queueflow.rs"]
mod queueflow;
pub(crate) use queueflow::progress;

/// How wide the bar of the line is.
const BAR: f32 = 140.0;

/// How long the line says a task went well, in seconds.
const DONE_SHOWN: u64 = 60;

impl App {
    /// The thin line above the page: what Modivi is doing and how far, the button that unfolds «Ход работы».
    pub(crate) fn queue_line(&mut self, ui: &mut egui::Ui) {
        // Always one line tall, busy or not: when it grew while busy, the whole page jumped down and back.
        // As high as its small buttons are at the least.
        let tall = (ui.text_style_height(&egui::TextStyle::Body) + 4.0).max(24.0);
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), tall), egui::Sense::hover());
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(Layout::right_to_left(Align::Center)));
        ui.spacing_mut().interact_size.y = tall; // the spinner, as tall as the line
        let Some(line) = self.line() else {
            self.queue.open = false;
            let reading = if self.sharing.reading {
                Some(t!("queue-line-pack"))
            } else {
                (self.reading && !self.ahead.quiet).then(|| t!("queue-line-reading"))
            };
            if let Some(words) = reading {
                let l = ui.label(RichText::new(words).weak());
                l.ctx.accesskit_node_builder(l.id, |n| n.set_live(egui::accesskit::Live::Polite));
                if self.tour.is_none() { spinner(&mut ui); }
            }
            return;
        };
        if line.fades {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(DONE_SHOWN));
        }
        let mut pause = None;
        let more = in_order(&mut ui, |ui| {
            // «Пауза» while at work, «Продолжить» while paused: one place, its words and sign swapped (as Windows does).
            // A small grey button, as «Подробнее»: pressed by chance, nothing is lost. In a narrow line, its sign alone.
            if line.pause.is_some() && !self.queue.open {
                let paused = line.pause == Some(true);
                let (sign, words) = if paused { (Icon::Play, t!("queue-go-on")) } else { (Icon::Pause, t!("common-pause")) };
                let narrow = rect.width() < 760.0;
                let b = if narrow { Button::new(icons::atom(sign, 12.0)) } else { Button::new((icons::atom(sign, 12.0), words.as_str())) };
                let tip = if paused { t!("queue-go-on.tip") } else { pause_tip(self.queue.running()) };
                let r = ui.add(b.small().min_size(vec2(0.0, tall))).tip(tip.as_str());
                r.ctx.accesskit_node_builder(r.id, |n| {
                    n.set_label(words.as_str());
                    n.set_description(tip.clone());
                });
                if r.clicked() {
                    pause = Some(!paused);
                }
            }
            ui.add(Button::new((if self.queue.open { queueflow::fold() } else { t!("queue-more") }, icons::atom(if self.queue.open { Icon::Up } else { Icon::Down }, 12.0))).small().min_size(vec2(0.0, tall)).selected(self.queue.open))
        });
        more.ctx.accesskit_node_builder(more.id, |n| n.set_expanded(self.queue.open));
        // Keep room for the status, its mark and the bar. Extra details still go in the tip and to the reader.
        let gap = ui.spacing().item_spacing.x;
        let reserve = 110.0 + if line.part.is_some() { 70.0 + gap } else { 0.0 };
        let fits = |ui: &egui::Ui, text: &str| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            ui.painter().layout_no_wrap(text.to_owned(), font, Color32::WHITE).size().x + gap + reserve <= ui.available_width()
        };
        let mut full = line.words.clone();
        let play = self.queue.play_after.then(|| t!("queue-line-play"));
        let waiting = line.waiting.filter(|n| *n > 0).map(|n| t!("queue-line-more", n = n));
        for extra in [play, waiting].into_iter().flatten() {
            if fits(&ui, &extra) {
                ui.label(RichText::new(extra).weak());
            } else {
                full.push_str(&format!("\n{extra}"));
            }
        }
        if let Some(part) = line.part {
            let width = BAR.min((ui.available_width() - 110.0 - gap).max(36.0));
            bar(&mut ui, width, part, if line.paused { *GRAY } else { ACCENT }, &line.words);
        }
        // «Загрузка по частям» is on: said in the line itself, with why on hovering (and for a screen reader).
        if line.parts && fits(&ui, &t!("queue-line-parts")) {
            let tip = t!("queue-line-parts.tip");
            let l = ui.add(egui::Label::new(RichText::new(t!("queue-line-parts")).weak()).sense(egui::Sense::hover())).tip(tip.as_str());
            l.ctx.accesskit_node_builder(l.id, |n| n.set_description(tip));
        } else if line.parts {
            full.push_str(&format!("\n{}", t!("queue-line-parts.tip")));
        }
        let width = (ui.available_width() - tall - gap).max(0.0);
        let words = ui.allocate_ui(vec2(width, tall), |ui| {
            // For the pointer alone: with the keys «Подробнее» does the same.
            ui.add(egui::Label::new(&line.words).truncate().sense(egui::Sense::CLICK)).tip(full.as_str())
        }).inner;
        words.ctx.accesskit_node_builder(words.id, |n| {
            // The progress indicator exposes the changing number. The live
            // label must stay stable between actual changes of state.
            if let Some(status) = line.announcement {
                n.set_label(status.clone());
                n.set_value(status);
            } else {
                n.set_label(full);
            }
            n.set_live(egui::accesskit::Live::Polite);
        });
        match line.icon {
            Some((icon, color)) => {
                icons::show(&mut ui, icon, 15.0, color);
            }
            None => {
                spinner(&mut ui);
            }
        }
        if more.clicked() || words.clicked() {
            self.queue.open = !self.queue.open;
            if self.queue.open {
                ui.ctx().data_mut(|d| d.insert_temp(panel_key().with("focus"), true));
                kick(ui.ctx(), panel_key());
                let now = ui.input(|i| i.time);
                ui.ctx().data_mut(|d| d.insert_temp(panel_key().with("epoch"), now));
            }
        }
        match pause {
            Some(true) => self.queue.pause(),
            Some(false) => {
                self.queue.go_on();
                self.next_task();
            }
            None => {}
        }
        if self.queue.open {
            self.queue_panel(ui.ctx(), rect.right_bottom() + vec2(0.0, 10.0));
            if !self.queue.open { more.request_focus(); }
        }
    }

    /// What the line says now; None when there is nothing to say.
    fn line(&self) -> Option<Line> {
        let q = &self.queue;
        let waiting = q.waiting().filter(|t| t.state == State::Waits).count();
        let other = |t: &Task| (!self.shows(&t.game.root, &t.game.p.id) || t.game.at.is_some()).then(|| t.game.name.clone());
        if q.paused {
            // Stopping (the running task finishes its change in hand), or paused with a task held.
            if q.running().is_some() {
                return Some(Line { words: t!("queue-line-pausing"), ..Line::new(Some(waiting)) });
            }
            if let Some(t) = q.held() {
                let (got, size) = queueflow::totals(t);
                let words = if size > 0 {
                    t!("queue-line-paused-mb", task = t.title.text(), mb = t!("queue-line-mb", got = size_fine(got, size), size = size_fine(size, size)))
                } else {
                    t!("queue-line-paused", task = t.title.text())
                };
                let words = match other(t) {
                    Some(g) => t!("queue-line-in", what = words, game = g),
                    None => words,
                };
                let part = (size > 0).then(|| t.part());
                return Some(Line { words, icon: Some((Icon::Pause, Color32::from_gray(140))), part, paused: true, pause: Some(true), ..Line::new(Some(waiting.saturating_sub(1))) });
            }
        }
        if let Some(t) = q.running() {
            let in_game = |words: String| match other(t) {
                Some(g) => t!("queue-line-in", what = words, game = g),
                None => words,
            };
            let gray = Color32::from_gray(140);
            return Some(match (t.state, t.wait) {
                (State::Checking, _) => Line { words: in_game(t!("queue-line-checking")), ..Line::new(Some(waiting)) },
                (_, Wait::Game) if t.game.at.is_some() => Line { words: in_game(t!("queue-line-server", task = t.title.text())), icon: Some((Icon::Clock, *ORANGE)), pause: Some(false), ..Line::new(Some(waiting)) },
                (_, Wait::Game) => Line { words: in_game(t!("queue-line-game", task = t.title.text())), icon: Some((Icon::Clock, *ORANGE)), pause: Some(false), ..Line::new(Some(waiting)) },
                (_, Wait::Launcher) => Line { words: in_game(t!("queue-line-launcher", task = t.title.text())), icon: Some((Icon::Clock, *ORANGE)), pause: Some(false), ..Line::new(Some(waiting)) },
                (_, Wait::Internet) => Line { words: t!("queue-line-offline"), icon: Some((Icon::Clock, gray)), part: Some(t.part()), paused: true, pause: Some(false), ..Line::new(Some(waiting)) },
                _ => {
                    let coming: Vec<&queue::File> = t.at_hand().filter(|f| f.why.is_none() && !f.whole()).collect();
                    // Worlds go one after another: the one that is copied or put back now, not all there are.
                    let world = coming.iter().find(|f| f.got > 0).or(coming.first()).filter(|f| f.sort != Sort::File);
                    let (got, size) = queueflow::totals(t);
                    let mb = (size > 0).then(|| t!("queue-line-mb", got = size_fine(got, size), size = size_fine(size, size)));
                    let words = match (coming.as_slice(), mb) {
                        ([], _) | (_, None) => t!("queue-line-doing", task = t.title.text()),
                        (_, Some(mb)) if let Some(w) = world => match (w.sort, &t.title) {
                            (Sort::Back, _) => t!("queue-line-putting", world = &w.name, mb = mb),
                            (_, Title::CopyWorld(_)) => t!("queue-line-copying", world = &w.name, mb = mb),
                            _ => t!("queue-line-copying-first", task = t.title.text(), world = &w.name, mb = mb),
                        },
                        ([one], Some(mb)) => t!("queue-line-getting", first = name(&one.name), mb = mb),
                        ([a, b], Some(mb)) => t!("queue-line-getting-two", first = name(&a.name), second = name(&b.name), mb = mb),
                        ([a, rest @ ..], Some(mb)) => t!("queue-line-getting-more", first = name(&a.name), n = rest.len(), mb = mb),
                    };
                    let icon = coming.first().map(|f| (f.sort.icon(), *BLUE));
                    let parts = coming.iter().any(|f| f.sort == Sort::File) && crate::net::parts();
                    let announcement = (!coming.is_empty() && size > 0).then(|| in_game(t!("queue-line-doing", task = t.title.text())));
                    Line { words: in_game(words), announcement, icon, part: (size > 0 || t.files.is_empty()).then(|| t.part()), parts, pause: Some(false), ..Line::new(Some(waiting)) }
                }
            });
        }
        if let Some(n) = Some(q.deciding().count()).filter(|n| *n > 0) {
            return Some(Line { words: t!("queue-line-decide", n = n), icon: Some((Icon::Alert, *ORANGE)), ..Line::new(None) });
        }
        // The last task did not go whole: said until the next one starts. Went whole: said for a minute, with the way
        // to «Готово» (and its «Вернуть»).
        let last = q.ended().next()?;
        if last.journal_failed {
            return Some(Line { words: t!("queue-journal-error"), icon: Some((Icon::Alert, *ORANGE)), ..Line::new(None) });
        }
        if last.failed() == 0 && let Some(f) = last.files.iter().find(|f| f.why.is_some()) {
            return Some(Line { words: queueflow::file_error(f), icon: Some((Icon::Alert, *ORANGE)), ..Line::new(None) });
        }
        if last.failed() > 0 {
            let words = t!("queue-line-failed", n = last.failed(), total = last.fixes.len());
            return Some(Line { words, icon: Some((Icon::Alert, *ORANGE)), ..Line::new(None) });
        }
        let words = if last.state == State::Stopped { t!("queue-line-stopped", task = last.title.text()) } else { t!("queue-line-done", task = last.title.text()) };
        let icon = if last.state == State::Stopped { (Icon::Close, *GRAY) } else { (Icon::Check, *GREEN) };
        (q.open || crate::time::now().saturating_sub(last.ended) < DONE_SHOWN).then(|| Line { words, icon: Some(icon), fades: !q.open, ..Line::new(None) })
    }

    /// «Ход работы», unfolded under the line: what waits for the player, what is being done (each file with its
    /// bar), what is next, what is done. Not a window over the page: the page behind it works.
    fn queue_panel(&mut self, ctx: &egui::Context, at: egui::Pos2) {
        let mut act = None;
        let offset = kicked(ctx, panel_key(), anim(RISE)).map_or(0.0, |k| 12.0 * (1.0 - ease(k)));
        let at = at + vec2(offset, 0.0);
        let area = egui::Area::new(panel_key()).order(egui::Order::Foreground).fixed_pos(at).pivot(Align2::RIGHT_TOP);
        let shown = area.show(ctx, |ui| {
            egui::Frame::popup(&ctx.global_style()).inner_margin(18).corner_radius(14).show(ui, |ui| {
                ui.set_width(PANEL.min((ctx.content_rect().width() - 64.0).max(220.0)));
                ui.horizontal(|ui| {
                    let head = ui.label(RichText::new(t!("queue-title")).strong().size(21.0));
                    as_heading(&head, 2);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close = icon_button(ui, Icon::Close).tip(t!("common-close"));
                        name_for_reader(&close, || t!("common-close"));
                        if !ui.is_sizing_pass() && ctx.data_mut(|d| d.remove_temp::<bool>(panel_key().with("focus"))).unwrap_or(false) {
                            close.request_focus();
                        }
                        if close.clicked() {
                            act = Some(Act::Fold);
                        }
                    });
                });
                let current = self.queue.running().or_else(|| self.queue.held());
                let last = self.queue.ended().next().filter(|_| current.is_none() && self.queue.deciding().next().is_none());
                let max = (ctx.content_rect().bottom() - at.y - 186.0).max(90.0);
                egui::ScrollArea::vertical().max_height(max).min_scrolled_height(max.min(420.0)).auto_shrink([false, true]).roomy(ui, |ui| {
                    if let Some(t) = current.or(last) {
                        ui.add(egui::Label::new(RichText::new(&t.game.name).weak()).wrap());
                    }
                    act = self.panel_body(ui).or(act);
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if link_button(ui, queueflow::fold()).clicked() { act = Some(Act::Fold); }
                    if let Some(t) = current.or(last) {
                        act = controls(ui, t, self.queue.paused).or(act);
                    }
                });
            });
        });
        // A click elsewhere folds it, as Esc does; a click on the line above is the line's own (its button folds it).
        let on_line = ctx.input(|i| i.pointer.interact_pos()).is_some_and(|p| p.y <= at.y);
        if ctx.memory(|m| m.top_modal_layer().is_none())
            && ((!ctx.text_edit_focused() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))) || (shown.response.clicked_elsewhere() && !on_line && act.is_none()))
        {
            act = Some(Act::Fold);
        }
        match act {
            Some(Act::Fold) => self.queue.open = false,
            Some(Act::Pause) => self.queue.pause(),
            Some(Act::GoOn) => {
                self.queue.go_on();
                self.next_task();
            }
            Some(Act::Cancel(id)) => self.queue.cancel(id),
            Some(Act::Again(id)) => {
                self.queue.again(id);
                self.queue_forget();
                self.next_task();
            }
            Some(Act::Remove(id)) => self.queue.remove(id),
            Some(Act::Undo(id)) => {
                if let Some(t) = self.queue.tasks.iter().find(|t| t.id == id) {
                    let mut fixes = t.undo.0.clone();
                    fixes.extend(t.batches().into_iter().map(Fix::Restore));
                    let game = t.game.clone();
                    if self.moved_back(Some(&game), &fixes) {
                        return;
                    }
                    let Some(t) = self.queue.tasks.iter().find(|t| t.id == id) else { return };
                    if t.done.iter().filter(|(_, ok)| *ok).count() > 1 || fixes.len() > 1 {
                        self.ask.open = Some(crate::screens::dialogs::Confirm {
                            title: t!("windows-undo-title"), ok: t!("windows-undo"),
                            notes: vec![t!("windows-undo-toast-note")],
                            lines: vec![(t.title.text(), String::new())], at: game.at.clone(), game: Some(game), fixes, ..Default::default()
                        });
                    } else {
                        self.undo_in(Some(game), fixes);
                    }
                }
            }
            Some(Act::Retry(id) | Act::Parts(id)) => {
                if !self.queue.retry(id) { return; }
                if matches!(act, Some(Act::Parts(_))) {
                    crate::net::set_auto(true);
                    crate::net::switch_on();
                    if let Some(task) = self.queue.get(id) {
                        crate::game::prefs::save_setting(&task.game.root, crate::game::prefs::PARTS, serde_json::Value::Null);
                    }
                }
                self.queue_forget();
                self.next_task();
            }
            Some(Act::Anyway(id)) => {
                if self.queue.anyway(id) {
                    self.queue_forget();
                    self.next_task();
                }
            }
            Some(Act::Space) => {
                self.queue.open = false;
                self.open_space();
            }
            None => {}
        }
    }

    /// The sections of «Ход работы»; what was pressed.
    fn panel_body(&self, ui: &mut egui::Ui) -> Option<Act> {
        let q = &self.queue;
        let mut act = None;
        let (green, weak) = (*GREEN, ui.visuals().weak_text_color());
        let elsewhere = |t: &Task| (!self.shows(&t.game.root, &t.game.p.id) || t.game.at.is_some()).then(|| t.game.name.clone());
        let place = |t: &Task| elsewhere(t).map(|g| t!("queue-in-game", game = g));
        let deciding: Vec<&Task> = q.deciding().collect();
        if !deciding.is_empty() {
            head(ui, &t!("queue-decide"));
            for t in &deciding {
                if row_why(ui, &t.title.text(), &t.why.text(), &[t!("queue-remove")]) == Some(0) {
                    act = Some(Act::Remove(t.id));
                }
            }
        }
        let held = q.held();
        if let Some(t) = q.running().or(held) {
            ui.add_space(6.0);
            let paused = held.is_some_and(|h| h.id == t.id);
            let head = if t.pausing { t!("queue-line-pausing") } else if paused { t!("queue-now-paused", task = t.title.text()) } else { t!("queue-now", task = t.title.text()) };
            ui.add(egui::Label::new(RichText::new(head).strong()).wrap());
            if !q.open { ui.horizontal_wrapped(|ui| act = controls(ui, t, q.paused).or(act)); }
            if let Some(p) = place(t) {
                ui.label(RichText::new(p).weak());
            }
            act = files(self, ui, t, paused || t.wait != Wait::Nothing || q.paused).or(act);
            if t.files.is_empty() {
                ui.label(RichText::new(t!("queue-steps", done = t.previous_ok + t.done.iter().filter(|(_, ok)| *ok).count(), total = t.previous_ok + t.fixes.len())).weak());
            }
            if t.files.iter().any(|f| f.why.is_some() && f.sort == Sort::File) {
                ui.label(RichText::new(t!("queue-old-stay")).weak());
            }
            if t.copying() && t.fixes.iter().any(|f| !matches!(f, Fix::CopyWorld { .. })) {
                let about = if queue::carries(&t.fixes) { t!("queue-copies-beside") } else { t!("queue-copies-first") };
                ui.add(egui::Label::new(RichText::new(about).weak()).wrap());
            }
        }
        let next: Vec<&Task> = q.waiting().filter(|t| t.state == State::Waits && held.is_none_or(|h| h.id != t.id)).collect();
        if !next.is_empty() {
            head(ui, &t!("queue-next"));
            for t in next {
                let line = elsewhere(t).map_or_else(|| t.title.text(), |g| t!("queue-task-in", task = t.title.text(), game = g));
                if row(ui, Icon::Clock, weak, &line, "", None, Some(&t!("queue-remove"))) {
                    act = Some(Act::Remove(t.id));
                }
            }
        }
        let ended: Vec<&Task> = q.ended().collect();
        if !ended.is_empty() {
            if ended.len() > 1 || ended[0].files.is_empty() { head(ui, &t!("queue-done")); }
            let now = crate::time::now();
            for t in ended {
                let line = elsewhere(t).map_or_else(|| t.title.text(), |g| t!("queue-task-in", task = t.title.text(), game = g));
                let can_undo = !t.batches().is_empty() && t.batches().iter().all(|b| !q.has(&t.game.root, &Fix::Restore(b.clone())));
                // Stopped with work left: «Продолжить» does the rest, «Вернуть» undoes what it did.
                let left = if t.state == State::Stopped { t.left().len() } else { 0 };
                if t.journal_failed && t.files.is_empty() {
                    ui.add(egui::Label::new(RichText::new(t!("queue-journal-error")).color(*ORANGE)).wrap());
                }
                act = files(self, ui, t, t.state == State::Stopped).or(act);
                act = kept(ui, t).or(act);
                if left > 0 {
                    let mut buttons = vec![t!("queue-go-on")];
                    if can_undo {
                        buttons.push(t!("queue-undo"));
                    }
                    match row_why(ui, &line, &t!("queue-stopped-left", n = left), &buttons) {
                        Some(0) => act = Some(Act::Again(t.id)),
                        Some(_) => act = Some(Act::Undo(t.id)),
                        None => {}
                    }
                    continue;
                }
                let (mark, color) = if t.failed() > 0 || t.files.iter().any(|f| f.why.is_some()) { (Icon::Alert, *ORANGE) } else if t.state == State::Stopped { (Icon::Close, weak) } else { (Icon::Check, green) };
                let when = if t.state == State::Stopped { t!("queue-stopped") } else { ago(now.saturating_sub(t.ended)) };
                if row(ui, mark, color, &line, &when, None, can_undo.then(|| ts!("queue-undo"))) {
                    act = Some(Act::Undo(t.id));
                }
                if !q.open || q.running().is_some() || held.is_some() || !deciding.is_empty() || q.ended().next().is_some_and(|x| x.id != t.id) {
                    ui.horizontal_wrapped(|ui| act = controls(ui, t, false).or(act));
                }
            }
        }
        ui.add_space(8.0);
        if let Some(t) = held {
            let hint = if t.copying() { pause_tip(held) } else { t!("queue-paused-hint") };
            ui.add(egui::Label::new(RichText::new(hint).weak()).wrap());
        }
        if q.ended().any(|t| t.failed() > 0 && !t.retry_fixes().is_empty()) {
            self.learning.inline(ui, super::tour::Advice::Retry);
        }
        ui.label(RichText::new(t!("queue-hint")).weak());
        act
    }

    /// The question about work not done ended without closing.
    fn close_not_now(&mut self) {
        self.queue.close = Close::No;
        self.world.stays();
    }

    /// Whether closing now would lose something: what `queue_close` asks about.
    fn unfinished(&self) -> bool {
        self.queue.cut_short() || self.tune_unsaved() || self.world.unfinished()
    }

    /// A window not seen (hidden, folded away, wholly under others) is drawn no frames, so no question comes up in it:
    /// asked to close, it closed at once, and what was not saved was gone. The close is called off, the window comes
    /// up, and `queue_close` asks there. Called each frame before the page, and alone while the window is not seen.
    pub(crate) fn close_unseen(&mut self, ctx: &egui::Context) {
        let (seen, requested) = ctx.input(|i| (i.viewport().visible() != Some(false), i.viewport().close_requested()));
        // Only what `queue_close` stops for: a close said yes to goes on.
        if !requested || !(self.tune_unsaved() || self.world.asks() || self.queue.cut_short() && self.queue.close != Close::Now) {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        self.queue.close_unseen = true;
        if !seen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            ctx.request_repaint();
        }
    }

    /// Closing the window before the work is done: asked first; «Закрыть сейчас» stops the running task as «Пауза» does,
    /// and closes once it has stopped. What is not done is kept for next time as the window closes (`App::on_exit`).
    pub(crate) fn queue_close(&mut self, ctx: &egui::Context) {
        crate::os::ask_before_quit(self.unfinished()); // Cmd+Q on macOS does not go through the window
        let requested = ctx.input(|i| i.viewport().close_requested());
        if std::mem::take(&mut self.queue.close_unseen) && !requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close); // asked for while the window was not seen
        }
        if requested && self.tune_block_exit() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if self.queue.close != Close::Asking { self.pause_learning_for_editor(); }
            return;
        }
        let exit = self.world.exit_requested(ctx);
        if exit && !requested && !self.queue.cut_short() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if exit && self.queue.cut_short() && self.queue.close != Close::Now {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.queue.close = Close::Asking;
            self.setup.again = false;
        }
        match self.queue.close {
            Close::Asking if !self.queue.cut_short() => self.close_not_now(),
            Close::Asking => {
                let held = self.queue.held();
                let (done, total) = self.queue.running().or(held).map_or((0, 0), |t| (t.done.len(), t.fixes.len()));
                let more = self.queue.waiting().filter(|t| t.state == State::Waits).count() - usize::from(held.is_some());
                let mut go = None;
                let gone = dialog(ctx, "queue-close", 480.0, Some((Icon::Clock, *ORANGE)), &t!("queue-close"), |ui| {
                    ui.add_space(4.0);
                    ui.label(t!("queue-close-state", done = done, total = total, more = more));
                    ui.add_space(4.0);
                    let (lost, rest): (Vec<_>, Vec<_>) = self.queue.undone().into_iter().partition(|(g, _, fixes)| queue::lost(g, fixes));
                    if !rest.is_empty() {
                        ui.label(t!("queue-close-note"));
                    }
                    if lost.iter().any(|(.., fixes)| queue::carries(fixes)) {
                        ui.label(t!("queue-close-beside"));
                    }
                    if lost.iter().any(|(.., fixes)| !queue::carries(fixes)) {
                        ui.label(t!("queue-close-new"));
                    }
                    ui.add_space(14.0);
                    in_order(ui, |ui| {
                        ui.horizontal(|ui| {
                            if primary(ui, true, &t!("queue-close-wait"), ACCENT).clicked() {
                                go = Some(false);
                            }
                            if ui.button(t!("queue-close-now")).clicked() {
                                go = Some(true);
                            }
                        });
                    });
                });
                match go {
                    Some(true) => {
                        self.queue.close = Close::Now;
                        self.queue.pause();
                    }
                    Some(false) => self.close_not_now(),
                    None if gone => self.close_not_now(),
                    None => {}
                }
            }
            Close::Now if self.queue.running().is_none_or(|t| t.state != State::Runs) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Close::Now => ctx.request_repaint_after(std::time::Duration::from_millis(100)), // the running task stops
            Close::No => {}
        }
    }

    /// The card on the first page for work left from last time (Modivi closed, the computer off): finish it, or not.
    pub(crate) fn queue_left_card(&mut self, ui: &mut egui::Ui) {
        let Some(l) = &self.queue.left else { return };
        let profile = self.profile().map(|p| p.id.clone()).unwrap_or_default();
        let n: usize = l.of(&profile).map(|t| t.fixes.len()).sum();
        if l.root != self.root || n == 0 {
            return;
        }
        let Some(go) = left_card(ui, &t!("queue-left-note", n = n), &t!("queue-left-go")) else { return };
        let Some(l) = self.queue.left.take() else { return };
        // What other versions of the game had left stays for them.
        self.queue.left = l.without(&profile);
        if go && self.deliver_left(&l, &profile) {
            return; // asked about first: forgotten only on «yes» (`confirm_go`), and «Отмена» brings the card back
        }
        std::thread::spawn(move || queue::forget(&l, &profile)); // Modivi's own files: not in the window's thread
    }

    /// The same card for an installation asked for in an earlier Modivi and never made: make it now, or not.
    pub(crate) fn queue_unmade_card(&mut self, ui: &mut egui::Ui) {
        let Some(u) = &self.queue.unmade else { return };
        let Some(go) = left_card(ui, &t!("queue-left-unmade", name = &u.name), &t!("queue-left-make")) else { return };
        let Some(u) = self.queue.unmade.take() else { return };
        u.forget(); // a small file or two, and before the task starts in the same folder
        self.queue.unmade = crate::launcher::fresh::unmade(&crate::game::prefs::main_root());
        if go {
            let name = t!("main-game-instance", name = &u.name, launcher = super::games::whose(&u.p));
            self.enqueue(queue::Game { name, root: u.root, p: u.p, at: None }, u.fixes);
        }
    }

    /// «Доставить остальные»: the shown version's work left from last time, asked about as it was at its press
    /// (updates with what is new, several files at once, a loader). An undo goes on as an undo, a change as a change.
    /// True when a question asks about it first: it remembers where it came from (`Asker::Left`).
    pub(crate) fn deliver_left(&mut self, l: &queue::Left, profile: &str) -> bool {
        let (undo, change): (Vec<Fix>, Vec<Fix>) = l.of(profile).flat_map(|t| t.fixes.iter().cloned()).partition(|f| matches!(f, Fix::Restore(_)));
        for fixes in [undo, change].into_iter().filter(|f| !f.is_empty()) {
            let gone = fixes.clone();
            let queued = self.queue.tasks.len();
            self.request(fixes);
            // One install goes on under its old name: by now its project is known only by Modrinth's id.
            if let [Fix::Install { .. }] = &gone[..]
                && let Some(t) = self.queue.tasks.get_mut(queued)
                && let Some(was) = l.of(profile).find(|was| was.fixes == gone && !was.title.is_empty()) {
                let plain = std::mem::replace(&mut t.title, queue::Title::Other);
                t.title = queue::Title::Caption(crate::i18n::current(), was.title.clone(), Box::new(plain));
            }
            if let Some(c) = &mut self.ask.open {
                // «Отмена» puts the card back as it was, less what went into the queue before this question.
                let mut back = l.clone();
                back.tasks.iter_mut().for_each(|t| t.fixes.retain(|f| t.profile != profile || gone.contains(f)));
                back.tasks.retain(|t| !t.fixes.is_empty());
                c.from = crate::screens::dialogs::Asker::Left(Box::new(back), profile.to_string());
                return true;
            }
        }
        false
    }
}

/// The card «Прошлый раз не всё поставлено»: what was pressed, to do it (`ok`) or not.
fn left_card(ui: &mut egui::Ui, note: &str, ok: &str) -> Option<bool> {
    let mut go = None;
    card(ui, |ui| {
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Clock, 22.0, *ORANGE);
            ui.vertical(|ui| {
                ui.label(RichText::new(t!("queue-left")).strong());
                ui.label(RichText::new(note).weak());
                ui.add_space(4.0);
                in_order(ui, |ui| {
                    ui.horizontal(|ui| {
                        if primary(ui, true, ok, ACCENT).clicked() {
                            go = Some(true);
                        }
                        if ui.button(t!("queue-left-no")).clicked() {
                            go = Some(false);
                        }
                    });
                });
            });
        });
    });
    go
}

/// A list row's state while its fix is in the queue, in place of its buttons: «В очереди», «Скачиваю, 44 %», done, did
/// not go. Its mark is seen left of its words, its bar right of them, whichever way the row is laid out.
pub(crate) fn row_state(ui: &mut egui::Ui, row: Row) {
    let weak = ui.visuals().weak_text_color();
    let from_right = ui.layout().prefer_right_to_left();
    let marked = |ui: &mut egui::Ui, icon: Icon, color: Color32, words: RichText| {
        if from_right {
            ui.label(words);
            icons::show(ui, icon, 15.0, color);
        } else {
            icons::show(ui, icon, 15.0, color);
            ui.label(words);
        }
    };
    match row {
        Row::Waits => marked(ui, Icon::Clock, weak, RichText::new(t!("queue-in-queue")).weak()),
        Row::Went => marked(ui, Icon::Check, *GREEN, RichText::new(t!("queue-went")).weak()),
        Row::Failed => marked(ui, Icon::Alert, *ORANGE, RichText::new(t!("queue-not-got")).color(*ORANGE)),
        Row::Coming(part) => {
            let words = t!("queue-getting-pct", pct = (part * 100.0).round() as u64);
            let label = RichText::new(words.as_str()).weak();
            if from_right {
                // The catalog gives this row just 160 points. A full label next to the bar can cover the author.
                let width = ui.available_width();
                let font = egui::TextStyle::Body.resolve(ui.style());
                let text = ui.painter().layout_no_wrap(words.clone(), font, Color32::WHITE).size().x;
                if text + 70.0 + ui.spacing().item_spacing.x > width {
                    ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Max), |ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.add(egui::Label::new(label).wrap());
                        bar(ui, width, part, ACCENT, &words);
                    });
                } else {
                    bar(ui, 70.0, part, ACCENT, &words);
                    ui.label(label);
                }
            } else {
                ui.label(label);
                bar(ui, 70.0, part, ACCENT, &words);
            }
        }
    }
}

/// What the line says.
struct Line {
    announcement: Option<String>,
    words: String,
    icon: Option<(Icon, Color32)>, // None: a spinner (work without a measure)
    part: Option<f32>,             // the bar, when the work has a measure
    paused: bool,                  // the bar stands (no internet): grey
    parts: bool,                   // files come in pieces («Загрузка по частям» is on)
    pause: Option<bool>,           // «Пауза» beside it (Some(false)), or «Продолжить» (Some(true))
    waiting: Option<usize>,        // tasks after this one
    fades: bool,                   // said for a while only (a task went well): a frame to take it away
}

impl Line {
    fn new(waiting: Option<usize>) -> Line {
        Line { announcement: None, words: String::new(), icon: None, part: None, paused: false, parts: false, pause: None, waiting, fades: false }
    }
}

/// Something pressed in «Ход работы».
#[derive(Clone, Copy)]
enum Act {
    Fold,
    Pause,       // the whole queue
    GoOn,        // after «Пауза»
    Cancel(u64), // «Отменить остальное» of the task the pause holds
    Again(u64),  // «Продолжить» of a stopped task
    Remove(u64),
    Undo(u64),
    Retry(u64),
    Anyway(u64), // «Поставить всё равно»: with the problem told of
    Parts(u64), // «Загрузка по частям» on, then `Retry`
    Space,
}

/// What a task left as it was, and why; with a button where a yes is all it lacks.
fn kept(ui: &mut egui::Ui, t: &Task) -> Option<Act> {
    for k in &t.kept {
        ui.horizontal_top(|ui| {
            icons::show(ui, Icon::Alert, 15.0, *ORANGE);
            ui.add(egui::Label::new(k.text()).wrap());
        });
        ui.add_space(3.0);
    }
    let ready = t.state == State::Done && t.kept.iter().any(|k| k.by_word()) && !t.retry_fixes().is_empty();
    (ready && ui.button(t!("queue-anyway")).tip(t!("queue-anyway.tip")).clicked()).then_some(Act::Anyway(t.id))
}

/// A file's name without the `.jar` the list never shows.
fn name(file: &str) -> &str {
    file.strip_suffix(".jar").or_else(|| file.strip_suffix(".zip")).unwrap_or(file)
}

/// A thin bar, `part` full: for a screen reader a progress bar with its value and `words`.
pub(crate) fn bar(ui: &mut egui::Ui, w: f32, part: f32, color: Color32, words: &str) {
    let part = shown_part(ui.ctx(), ui.next_auto_id(), part.clamp(0.0, 1.0));
    let (r, resp) = ui.allocate_exact_size(vec2(w, 6.0), egui::Sense::hover());
    resp.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(egui::accesskit::Role::ProgressIndicator, true, words);
        info.value = Some((part as f64 * 100.0).floor());
        info
    });
    let track = if ui.visuals().dark_mode { Color32::from_gray(64) } else { Color32::from_gray(214) };
    ui.painter().rect_filled(r, 3.0, track);
    let mut f = r;
    f.set_width(w * part);
    ui.painter().rect_filled(f, 3.0, color);
}

/// How full a bar is drawn: it goes up to `part` over 0.2 s instead of jumping (it explains: `anim`); a smaller part, a
/// new task, shows at once. Frames only while it moves.
fn shown_part(ctx: &egui::Context, id: egui::Id, part: f32) -> f32 {
    shown_part_at(ctx, id, part, anim(0.2), part)
}

fn shown_part_at(ctx: &egui::Context, id: egui::Id, part: f32, secs: f32, initial: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let at = |(from, to, since): (f32, f32, f64)| if secs <= 0.0 || now - since >= secs as f64 { to } else { egui::lerp(from..=to, ease((now - since) as f32 / secs)) };
    let was = ctx.data(|d| d.get_temp::<(f32, f32, f64)>(id)).unwrap_or((initial, initial, now));
    let way = match was {
        _ if secs <= 0.0 => (part, part, now),
        (_, to, _) if to == part => was,
        (_, to, _) if to < part => (at(was), part, now),
        _ => (part, part, now),
    };
    ctx.data_mut(|d| d.insert_temp(id, way));
    let shown = at(way);
    if shown != part {
        ctx.request_repaint();
    }
    shown
}

fn head(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    let h = ui.label(RichText::new(text).strong());
    as_heading(&h, 3);
}

/// One line of «Ход работы»: its mark, words, and on the right how far / when, a bar, a button. True when pressed.
fn row(ui: &mut egui::Ui, mark: Icon, color: Color32, words: &str, status: &str, part: Option<(f32, Color32)>, button: Option<&str>) -> bool {
    let mut pressed = false;
    let r = ui.horizontal(|ui| {
        egui::Sides::new().shrink_left().show(ui, |ui| {
            ui.add_space(4.0);
            icons::show(ui, mark, 15.0, color);
            ui.add(egui::Label::new(words).truncate());
        }, |ui| {
            if let Some(b) = button {
                let r = small_button(ui, b);
                // A screen reader hears which task the button is for: «Не ставить» alone does not say.
                r.ctx.accesskit_node_builder(r.id, |n| n.set_label(t!("queue-button-named", button = b, task = words)));
                pressed = r.clicked();
            }
            if let Some((p, color)) = part {
                bar(ui, 80.0, p, color, status);
            }
            if !status.is_empty() {
                ui.label(RichText::new(status).weak());
            }
        });
    });
    // One stop for a screen reader: the whole line said at once.
    name_for_reader(&r.response, || [words, status].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join(", "));
    pressed
}

/// A line that needs the player: its name and buttons, the reason under it. Which button was pressed.
fn row_why(ui: &mut egui::Ui, words: &str, why: &str, buttons: &[String]) -> Option<usize> {
    let mut pressed = None;
    egui::Sides::new().shrink_left().show(ui, |ui| {
        ui.add_space(4.0);
        icons::show(ui, Icon::Alert, 15.0, *ORANGE);
        ui.add(egui::Label::new(words).truncate());
    }, |ui| {
        in_order(ui, |ui| {
            for (i, b) in buttons.iter().enumerate() {
                let r = small_button(ui, b.as_str());
                r.ctx.accesskit_node_builder(r.id, |n| n.set_label(t!("queue-button-named", button = b, task = words)));
                if r.clicked() {
                    pressed = Some(i);
                }
            }
        });
    });
    ui.horizontal_top(|ui| {
        ui.add_space(27.0);
        ui.add(egui::Label::new(RichText::new(why).weak()).wrap());
    });
    pressed
}

fn space_text() -> String { t!("queue-space") }

fn panel_key() -> egui::Id { egui::Id::unique("queue-panel") }

/// What «Пауза» keeps: of a file that comes, its part; a world's copy begun is begun anew.
fn pause_tip(t: Option<&Task>) -> String {
    if t.is_some_and(|t| t.copying() && queue::carries(&t.fixes)) {
        t!("queue-pause-beside")
    } else if t.is_some_and(Task::copying) { t!("queue-pause-copies") } else { t!("queue-pause-tip") }
}

fn controls(ui: &mut egui::Ui, t: &Task, paused: bool) -> Option<Act> {
    // As wide as the buttons come out, so the last one ends where the card does.
    let gap = ui.spacing().item_spacing.x;
    let width = |text: &str| ui.painter().layout_no_wrap(text.into(), egui::TextStyle::Button.resolve(ui.style()), Color32::WHITE).size().x + 2.0 * ui.spacing().button_padding.x;
    let retry = queueflow::retry_label(t);
    let parts = retry.is_some() && t.files.iter().any(|f| matches!(f.why, Some((_, crate::apply::Help::Parts))));
    let need = if t.state == State::Waits && paused {
        width(&t!("queue-cancel-rest")) + gap + width(&t!("queue-go-on"))
    } else if t.state == State::Runs && !paused {
        width(&t!("common-pause")) + 14.0 + ui.spacing().icon_spacing
    } else if let Some(label) = &retry {
        width(label) + if parts { width(&t!("queue-parts")) + gap } else { 0.0 }
    } else { return None };
    let pad = (ui.available_size_before_wrap().x - need - 1.0).max(0.0);
    if pad > 0.0 { ui.add_space(pad); }
    if let Some(label) = retry {
        let key = panel_key().with(("parts", t.id));
        let mut use_parts = parts && ui.ctx().data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
        if parts && tick(ui, &mut use_parts, t!("queue-parts")).changed() {
            ui.ctx().data_mut(|d| d.insert_temp(key, use_parts));
        }
        let b = primary(ui, true, &label, ACCENT);
        b.ctx.accesskit_node_builder(b.id, |n| n.set_description(t.title.text()));
        if b.clicked() { return Some(if use_parts { Act::Parts(t.id) } else { Act::Retry(t.id) }); }
    } else if paused {
        if ui.button(t!("queue-cancel-rest")).tip(t!("queue-cancel-rest.tip")).clicked() { return Some(Act::Cancel(t.id)); }
        if primary(ui, true, &t!("queue-go-on"), ACCENT).tip(t!("queue-go-on.tip")).clicked() { return Some(Act::GoOn); }
    } else if ui.add(Button::new((icons::atom(Icon::Pause, 14.0), t!("common-pause").as_str()))).tip(pause_tip(Some(t))).clicked() {
        return Some(Act::Pause);
    }
    None
}

fn files(app: &App, ui: &mut egui::Ui, t: &Task, paused: bool) -> Option<Act> {
    if t.files.is_empty() { return None; }
    let epoch = ui.ctx().data(|d| d.get_temp::<f64>(panel_key().with("epoch"))).unwrap_or_default();
    let act = queueflow::transfers(app, ui, t, paused, epoch);
    let waiting = t.at_hand().filter(|f| f.sort == Sort::File && f.why.is_none() && f.got == 0).count();
    if waiting > 0 && t.active() { hint(ui, &t!("queue-files-wait", n = waiting)); }
    // «Загрузка по частям»: why the speed is what it is, while something comes.
    if crate::net::parts() && t.at_hand().any(|f| f.sort == Sort::File && f.why.is_none() && !f.whole()) {
        use crate::net::download::Pace;
        let why = match crate::net::download::pace() {
            Pace::Finding => t!("queue-pace-finding"),
            Pace::Small => t!("queue-pace-small"),
            Pace::Few => t!("queue-pace-few"),
            Pace::Usual => t!("queue-pace-usual"),
        };
        ui.horizontal_top(|ui| {
            ui.add_space(27.0);
            ui.add(egui::Label::new(RichText::new(why).weak()).wrap());
        });
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pack's installation not made yet: closing says it is lost. One an earlier Modivi left in a folder of its own is
    /// offered by a card: made now, or its folder goes.
    #[test]
    fn an_installation_not_made() {
        crate::i18n::set("ru");
        let home = crate::testkit::game_folder("unmade-card");
        std::fs::write(home.join("launcher_profiles.json"), r#"{"profiles":{}}"#).unwrap();
        let root = home.join("games/Пак");
        let make = Fix::NewInstall { key: "k".into(), name: "Пак".into(), version: "fabric-loader-0.20.1-26.3".into(), from: None };
        let wait = || {
            std::fs::create_dir_all(root.join("modivi")).unwrap();
            let saved = serde_json::json!([{ "title": "Пак", "profile": "fabric-loader-0.20.1-26.3", "fixes": [&make] }]);
            std::fs::write(root.join("modivi/queue.json"), saved.to_string()).unwrap();
        };
        wait();
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, home.clone());
        app.queue.pause(); // what goes in waits there: nothing runs
        app.profiles = vec![crate::testkit::fabric_game()];
        app.report = Some(crate::game::model::Report { profile: crate::testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 1280.0, 820.0);
        let said = |app: &mut App, win: &mut crate::testkit::Window, text: &str| win.settle(app).nodes.iter().any(|(_, n)| n.label().or(n.value()) == Some(text));
        assert!(said(&mut app, &mut win, &t!("queue-left-unmade", name = "Пак")));
        win.press(&mut app, &t!("queue-left-no"));
        assert!(!root.exists() && app.queue.tasks.is_empty() && !said(&mut app, &mut win, &t!("queue-left")));

        wait();
        app.queue.unmade = crate::launcher::fresh::unmade(&home);
        win.press(&mut app, &t!("queue-left-make"));
        let t = &app.queue.tasks[0];
        assert_eq!((&t.game.root, t.game.p.mc.as_str(), t.game.p.install.as_str(), t.fixes.as_slice()), (&root, "26.3", "k", &[make][..]));
        assert!(app.queue.unmade.is_none() && !root.exists());
        app.queue.close = queue::Close::Asking;
        assert!(said(&mut app, &mut win, &t!("queue-close-new")) && !said(&mut app, &mut win, &t!("queue-close-note")));
        let _ = std::fs::remove_dir_all(home);
    }

    #[test]
    fn risk_live_bytes_are_queryable_but_only_transitions_are_live() {
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder("risk-live");
        let mut app = App::before_check(&ctx, root.clone());
        let mut win = crate::testkit::Window::new(&ctx, 1280., 820.);
        let game = queue::Game { root, p: crate::testkit::fabric_game(), at: None, name: "Synthetic".into() };
        let id = app.queue.push("Demo".to_string().into(), game, vec![Fix::Backup("demo.jar".into())], (vec![], false));
        let task = app.queue.get(id).unwrap();
        task.state = State::Runs;
        task.files.push(queue::File { file: "demo.jar".into(), name: "Demo".into(), size: 100 << 20, ..Default::default() });
        win.settle(&mut app);
        let mut live = std::collections::HashSet::new();
        let mut all = std::collections::HashSet::new();
        for i in 1..=10 {
            app.queue.get(id).unwrap().files[0].got = i << 20;
            for (_, n) in &win.draw(&mut app).nodes {
                if let Some(s) = n.label().or(n.value()).filter(|s| s.contains("Demo")) {
                    all.insert(s.to_owned());
                    if n.live() == Some(egui::accesskit::Live::Polite) { live.insert(s.to_owned()); }
                }
            }
        }
        println!("10 progress updates, {} live names", live.len());
        assert!(all.len() >= 10 && live.len() <= 1);
        for ok in [true, false] {
            let task = app.queue.get(id).unwrap();
            task.state = State::Done;
            task.done = vec![(task.fixes[0].clone(), ok)];
            task.ended = crate::time::now();
            let words = app.line().unwrap().words;
            assert!(win.settle(&mut app).nodes.iter().any(|(_, n)| n.live().is_some() && n.label() == Some(&words)));
        }
    }

    #[test]
    fn retry_targets_only_failed_operations_and_keeps_the_game() {
        let root = crate::testkit::game_folder("queue-retry");
        let mut q = queue::Queue::new(None);
        let game = queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: "other".into() };
        let get = |file: &str| Fix::Get { kind: crate::game::model::Kind::Mod, new: crate::game::model::Remote { file: file.into(), ..Default::default() } };
        let (ok, bad, other) = (get("ok.jar"), get("not-yet.jar"), get("other.jar"));
        let id = q.push("three".into(), game, vec![ok.clone(), bad.clone(), other.clone()], (vec![], false));
        let t = q.get(id).unwrap();
        t.files = vec![
            queue::File { file: "ok.jar".into(), got: 10, size: 10, ..Default::default() },
            queue::File { file: "not-yet.jar".into(), name: "Frost Glass".into(), got: 7, size: 0, why: Some(("offline".into(), crate::apply::Help::Retry)), ..Default::default() },
        ];
        assert_eq!(queueflow::totals(t), (17, 0));
        t.done = vec![(ok, true), (bad.clone(), false)];
        t.state = State::Runs;
        assert!(queueflow::retry_label(t).is_none());
        t.state = State::Done;
        assert!(queueflow::retry_label(t).unwrap().contains("Frost Glass"));
        t.done.extend([(other.clone(), false), (bad.clone(), false)]);
        assert!(queueflow::retry_label(t).unwrap().contains('2'));
        t.batch = Some(root.join("backup"));
        assert!(q.retry(id));
        assert!(!q.retry(id));
        let t = q.get(id).unwrap();
        assert_eq!(t.game.root, root);
        assert_eq!(t.fixes, [bad, other]);
        assert_eq!(t.files.len(), 1);
        assert_eq!(t.previous_ok, 1);
        assert_eq!(t.batches(), [root.join("backup")]);
        assert_eq!(t.state, State::Waits);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn opening_progress_is_bounded_and_pause_stops_it() {
        let ctx = egui::Context::default();
        let frame = |at: f64, target: f32, seconds: f32| {
            let mut value = 0.0;
            ctx.run_ui(egui::RawInput { time: Some(at), ..Default::default() }, |_| {
                value = shown_part_at(&ctx, egui::Id::unique(("download", 1, "one.jar")), target, seconds, 0.0);
            }).textures_delta.clear();
            value
        };
        assert_eq!(frame(0.0, 0.5, 0.36), 0.0);
        let middle = frame(0.1, 0.5, 0.36);
        assert!(middle > 0.0 && middle < 0.5);
        assert_eq!(frame(0.1, 0.75, 0.36), middle);
        assert_eq!(frame(0.12, 0.75, 0.0), 0.75);
        assert_eq!(frame(0.13, 0.75, 0.36), 0.75);
        assert_eq!(frame(1.0, 0.75, 0.36), 0.75);
    }

    #[test]
    fn pause_cancel_remainder_and_escape_from_details() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        let (mut app, ctx) = update_queue("pause-details");
        app.queue.go_on();
        app.queue.open = true;
        let id = app.queue.tasks[0].id;
        app.queue.tasks[0].state = State::Runs;
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        let press = |w: &mut crate::testkit::Window, app: &mut App, label: &str| {
            let tree = w.settle(app);
            let (id, node) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(label)).unwrap_or_else(|| panic!("{label}"));
            assert!(node.bounds().unwrap().y1 <= 560.0);
            w.draw_with(app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]);
        };
        press(&mut w, &mut app, &t!("common-pause"));
        assert!(app.queue.paused && app.queue.tasks[0].pausing);
        app.queue.on(queue::Event::Checked(id));
        assert!(app.queue.held().is_some());
        press(&mut w, &mut app, &t!("queue-cancel-rest"));
        assert_eq!(app.queue.tasks[0].state, State::Stopped);
        assert_eq!(app.queue.tasks[0].left().len(), 1);
        w.settle(&mut app);
        w.draw_with(&mut app, vec![egui::Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }]);
        assert!(!app.queue.open);
        assert!(ctx.memory(|m| m.focused().is_some()));
        let _ = std::fs::remove_dir_all(&app.root);
    }

    #[test]
    fn retry_click_is_unique_and_offers_no_second_copy() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        let (mut app, ctx) = update_queue("queue-click");
        let t = &mut app.queue.tasks[0];
        let Fix::Update { new, .. } = &mut t.fixes[0] else { panic!() };
        new.file = "frost.jar".into();
        t.state = State::Done;
        t.ended = crate::time::now();
        t.done.push((t.fixes[0].clone(), false));
        t.files.push(queue::File { file: "frost.jar".into(), name: "Frost Glass".into(), size: 100, got: 25, why: Some(("offline".into(), crate::apply::Help::Retry)), ..Default::default() });
        let label = queueflow::retry_label(t).unwrap();
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        let click = |tree: &egui::accesskit::TreeUpdate, text: &str| {
            let buttons: Vec<_> = tree.nodes.iter().filter(|(_, n)| n.role() == Role::Button && n.label() == Some(text)).collect();
            assert_eq!(buttons.len(), 1, "{text}");
            let (id, n) = buttons[0];
            assert!(n.bounds().unwrap().x1 <= 900.0 && n.bounds().unwrap().y1 <= 560.0);
            vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *id, data: None })]
        };
        let tree = w.settle(&mut app);
        w.draw_with(&mut app, click(&tree, &t!("queue-more")));
        let tree = w.settle(&mut app);
        w.draw_with(&mut app, click(&tree, &label));
        assert_eq!(app.queue.tasks.len(), 1);
        assert_eq!(app.queue.tasks[0].state, State::Waits);
        assert!(app.queue.paused);
        let _ = std::fs::remove_dir_all(&app.root);
    }

    #[test]
    fn escape_dismisses_only_the_download_question_over_learning() {
        let (mut app, ctx) = update_queue("tour-downloads");
        app.queue.go_on();
        app.queue.tasks[0].state = State::Runs;
        app.start_tour();
        let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
        let escape = || vec![egui::Event::Key {
            key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE
        }];
        w.settle(&mut app);
        app.queue.close = Close::Asking;
        let tree = w.settle(&mut app);
        assert!(tree.nodes.iter().any(|(_, n)| n.label() == Some(t!("queue-close-wait").as_str())));
        w.draw_with(&mut app, escape());
        assert_eq!(app.queue.close, Close::No);
        assert!(app.tour.is_some() && app.queue.running().is_some());
        w.settle(&mut app);
        w.draw_with(&mut app, escape());
        assert!(app.tour.is_none() && app.queue.running().is_some());
    }

    /// «Закрыть сейчас» stops the running task; its game may be read again before the next frame: what the task did not
    /// do is kept all the same.
    #[test]
    fn close_now_keeps_the_rest_however_soon_the_task_ends() {
        use egui::accesskit::{Action, ActionRequest, Role, TreeId};
        for read_at_once in [false, true] {
            let (mut app, ctx) = update_queue("close-now");
            app.queue.go_on();
            app.queue.tasks[0].state = State::Runs;
            let (id, fixes) = (app.queue.tasks[0].id, app.queue.tasks[0].fixes.clone());
            app.queue.close = Close::Asking;
            let mut w = crate::testkit::Window::new(&ctx, 900.0, 560.0);
            let tree = w.settle(&mut app);
            let (button, _) = tree.nodes.iter().find(|(_, n)| n.role() == Role::Button && n.label() == Some(t!("queue-close-now").as_str())).unwrap();
            w.draw_with(&mut app, vec![egui::Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: *button, data: None })]);
            assert_eq!(app.queue.close, Close::Now);
            app.queue.on(queue::Event::Applied(id, Default::default()));
            if read_at_once { app.queue.on(queue::Event::Checked(id)); }
            w.draw(&mut app);
            eframe::App::on_exit(&mut app, None);
            let left = queue::left(&app.root).map_or_else(Vec::new, |l| l.tasks);
            assert_eq!(left.iter().flat_map(|t| t.fixes.clone()).collect::<Vec<_>>(), fixes, "read at once: {read_at_once}");
            let _ = std::fs::remove_dir_all(&app.root);
        }
    }

    #[test]
    fn the_close_question_expires_with_the_work() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("close-finished"));
        app.queue.close = Close::Asking;
        ctx.run_ui(Default::default(), |_| app.queue_close(&ctx)).textures_delta.clear();
        assert_eq!(app.queue.close, Close::No);
    }

    #[test]
    fn modal_keeps_its_keys() {
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, crate::testkit::game_folder("modal-keys"));
        app.tab = crate::Tab::More;
        app.queue.pause();
        app.queue.open = true;
        let key = |key, modifiers| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
        let ctrl = egui::Modifiers::COMMAND;
        let keys = vec![key(egui::Key::F, ctrl), key(egui::Key::K, ctrl), key(egui::Key::Escape, egui::Modifiers::NONE)];
        for events in [vec![], vec![], keys] {
            let input = egui::RawInput { events, ..Default::default() };
            ctx.run_ui(input, |_| {
                app.finder_frame(&ctx);
                app.ctrl_f(&ctx);
                app.queue_panel(&ctx, egui::pos2(700.0, 30.0));
                egui::Modal::new(egui::Id::unique("test-modal")).show(&ctx, |ui| {
                    ui.label("Question");
                });
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    assert!(ctx.input(|i| i.key_pressed(egui::Key::F) && i.key_pressed(egui::Key::K)));
                }
            }).textures_delta.clear();
        }
        assert!(app.tab == crate::Tab::More && app.queue.open);
    }

    fn update_queue(folder: &str) -> (App, egui::Context) {
        use crate::game::model::{Kind, Remote, Report};
        let ctx = egui::Context::default();
        let root = crate::testkit::game_folder(folder);
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause();
        app.ask.precheck = false;
        app.page.news.insert("pf".into(), Ok(Vec::new())); // restoring an update also opens its changelog
        let p = crate::testkit::fabric_game();
        app.profiles = vec![p.clone()];
        let mut item = crate::testkit::item("mods/old.jar", crate::testkit::fabric("pf", "1"));
        item.local.name = "Presence Footsteps".into();
        let new = Remote { project: "pf".into(), version: "1.15.0+26.3".into(), ..Default::default() };
        let fix = Fix::Update { kind: Kind::Mod, old: item.path.clone(), new };
        app.report = Some(Report { profile: p, items: vec![item], ..Default::default() });
        app.run(vec![fix]);
        (app, ctx)
    }

    #[test]
    fn completed_update_in_both_places() {
        let (mut app, ctx) = update_queue("update-both");
        app.report = None; // the file the update replaced is gone
        let task = &mut app.queue.tasks[0];
        task.state = State::Done;
        task.ended = crate::time::now();
        task.batch = Some(app.root.join("modivi/backup/b"));
        crate::i18n::in_english(|| {
            let title = "Update “Presence Footsteps” to 1.15.0+26.3";
            let line = format!("Done: {title}");
            assert_eq!(app.line().unwrap().words, line);
            let mut out = ctx.run_ui(Default::default(), |ui| {
                ui.set_width(1000.0);
                app.queue_line(ui);
                app.panel_body(ui);
            });
            out.textures_delta.clear();
            let words: Vec<_> = out.shapes.iter().filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text()),
                _ => None,
            }).collect();
            assert!(words.contains(&line.as_str()) && words.contains(&title) && words.contains(&"Undo"), "{words:?}");
        });
    }

    #[test]
    #[ignore] // global language: run separately
    fn queue_titles_in_every_language() {
        crate::i18n::set("ru");
        let (mut app, _) = update_queue("update-languages");
        let t = &app.queue.tasks[0];
        let ru = t.title.text();
        assert_eq!(ru, "Обновить «Presence Footsteps» до 1.15.0+26.3");
        queue::keep(&[(t.game.clone(), ru.clone(), t.fixes.clone())]);
        let saved = queue::left(&app.root).unwrap();
        let profile = t.game.p.id.clone();
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            let expected = t!("main-change-update", name = "Presence Footsteps", to = "1.15.0+26.3");
            let t = &mut app.queue.tasks[0];
            t.state = State::Waits;
            assert_eq!(t.title.text(), expected);
            assert!(app.line().unwrap().words.contains(&expected));
            app.queue.tasks[0].state = State::Runs;
            app.queue.go_on();
            for wait in [Wait::Game, Wait::Nothing] {
                app.queue.tasks[0].wait = wait;
                assert!(app.line().unwrap().words.contains(&expected));
            }
            app.queue.pause();
            for state in [State::Stopped, State::Done] {
                app.queue.tasks[0].state = state;
                app.queue.tasks[0].ended = crate::time::now();
                assert!(app.line().unwrap().words.contains(&expected));
            }
            app.queue.tasks[0].state = State::Decide;
            app.queue.tasks[0].why = queue::Reason::Needed("Presence Footsteps".into(), vec!["Example".into()]);
            let why = app.queue.tasks[0].why.text();
            assert!(why.contains("Presence Footsteps") && why.contains("Example"));
            assert!(app.deliver_left(&saved, &profile));
            let question = app.ask.open.take().unwrap();
            let fixes = question.choices.into_iter().map(|c| c.fix).collect();
            app.run(fixes);
            assert_eq!(app.queue.tasks.pop().unwrap().title.text(), expected);
        }
        crate::i18n::set("ru");
    }

    #[test]
    fn queue_details_show_file_and_game_without_hover() {
        let root = crate::testkit::game_folder("queue-file");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause();
        app.queue.open = true;
        let game = queue::Game { root, p: crate::testkit::fabric_game(), at: None, name: "Test profile".into() };
        app.queue.push("Demo".to_string().into(), game, vec![], (vec![], false));
        app.queue.tasks[0].files.push(queue::File { file: "demo-specific-build.jar".into(), name: "Demo".into(), got: 1, size: 100, why: None, ..Default::default() });
        let mut win = crate::testkit::Window::new(&ctx, 900., 560.);
        let tree = win.settle(&mut app);
        for s in ["Test profile", "demo-specific-build.jar"] {
            assert!(crate::testkit::node(&tree, s).is_some(), "{s}");
        }
    }

    /// The panel's last button ends where its cards do, whatever the words: the room for it was a guess.
    #[test]
    fn the_foot_ends_with_the_cards() {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder("queue-foot");
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause();
        app.queue.open = true;
        let game = queue::Game { root: root.clone(), p: crate::testkit::fabric_game(), at: None, name: "Test profile".into() };
        app.queue.push("Demo".to_string().into(), game, vec![crate::apply::Fix::Backup(root.join("mods/a.jar"))], (vec![], false));
        let tree = crate::testkit::Window::new(&ctx, 900., 560.).settle(&mut app);
        let right = |name: &str| crate::testkit::node(&tree, name).and_then(|n| n.bounds()).unwrap_or_else(|| panic!("«{name}»")).x1;
        let (go, close) = (right(&t!("queue-go-on")), right(&t!("common-close")));
        assert!((close - go).abs() < 9.0, "{go}, {close}");
        // Folded, its buttons in the line at the top are as easy to hit as any.
        app.queue.open = false;
        let tree = crate::testkit::Window::new(&ctx, 900., 560.).settle(&mut app);
        for name in [t!("queue-more"), t!("queue-go-on")] {
            let b = crate::testkit::place(&tree, &name).unwrap_or_else(|| panic!("«{name}»"));
            assert!(b.y1 - b.y0 >= 24.0, "«{name}» {b:?}");
        }
        crate::testkit::read_in_order(&mut crate::testkit::Window::new(&ctx, 900., 560.), &mut app, &t!("queue-more"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn long_downloads_fit() {
        check_downloads("queue-fit");
    }

    // Changing the window language affects other tests. Run on its own.
    #[test]
    #[ignore]
    fn downloads_in_every_language() {
        for lang in crate::i18n::LANGS {
            crate::i18n::set(lang.code);
            check_downloads(&format!("queue-fit-{}", lang.code));
        }
        crate::i18n::set("ru");
    }

    fn check_downloads(folder: &str) {
        let root = crate::testkit::game_folder(folder);
        let ctx = egui::Context::default();
        let mut app = App::before_check(&ctx, root.clone());
        app.queue.pause();
        app.queue.play_after = true;
        let name = "Long Mod Name ".repeat(12);
        let game = queue::Game { root, p: crate::testkit::fabric_game(), at: None, name: name.clone() };
        for _ in 0..2 {
            app.queue.push(name.clone().into(), game.clone(), vec![], (vec![], false));
        }
        app.queue.tasks[0].files.push(queue::File { file: "a.jar".into(), name: name.clone(), got: 512345678, size: 912345678, why: None, ..Default::default() });
        for (width, zoom) in [(320.0, 2.0), (580.0, 1.5), (685.0, 1.15), (1100.0, 1.0)] {
            ctx.set_zoom_factor(zoom);
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 1100.0))), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| {
                ui.scope(|ui| {
                    ui.set_width(width);
                    app.queue_line(ui);
                });
                ui.scope(|ui| {
                    ui.set_width(PANEL);
                    app.panel_body(ui);
                    row_why(ui, &name, "error", &[t!("queue-go-on"), t!("queue-undo")]);
                });
                // A catalog card has a fixed column to the right of the title and the author.
                let state = ui.allocate_ui_with_layout(vec2(160.0, 30.0), Layout::right_to_left(Align::Center), |ui| {
                    row_state(ui, Row::Coming(0.99));
                });
                assert!(state.response.rect.width() <= 161.0, "{}: {:?}", crate::i18n::current(), state.response.rect);
                // Drawn a second time where a row of buttons was not measured yet (`in_order`).
                assert!(ui.ctx().will_discard() || ui.min_rect().right() <= width.max(PANEL) + 1.0, "{} {width}: {:?}", crate::i18n::current(), ui.min_rect());
            });
            out.textures_delta.clear();
            let mut seen = Vec::new();
            for shape in out.shapes {
                if let egui::Shape::Text(t) = shape.shape {
                    let rect = t.galley.rect.translate(t.pos.to_vec2()).shrink(0.6);
                    let s = t.galley.text().to_string();
                    let edge = if rect.center().y < 24.0 { width } else { PANEL };
                    assert!(rect.left() >= -1.0 && rect.right() <= edge + 1.0, "{} {width}: {s} {rect:?}", crate::i18n::current());
                    for (other, area) in &seen {
                        assert!(!rect.intersects(*area), "{} {width}: {s} {rect:?} / {other} {area:?}", crate::i18n::current());
                    }
                    seen.push((s, rect));
                }
            }
            for action in [t!("queue-more"), t!("queue-go-on"), t!("queue-cancel-rest"), t!("queue-remove"), t!("queue-undo")] {
                assert!(seen.iter().any(|(s, _)| s == &action), "{action}: {seen:?}");
            }
        }
    }
}
