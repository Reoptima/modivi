//! One line on the first page: Modivi closed last time because of an error of its own. Its report can be read and sent, and
//! the line is there until Modivi closes; the next start says nothing more about that error.

use super::{UNTOLD, report_path};
use crate::App;
use crate::game::prefs;
use crate::ui::icons::{self, Icon};
use crate::ui::*;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::SeqCst;

/// A report the player was not told of when this Modivi opened.
#[derive(Default)]
pub struct OwnCrash {
    report: Option<(PathBuf, u64)>, // the file and when it was written
    told: bool,                     // the line was on the screen: that is kept
}

impl OwnCrash {
    pub fn start(root: &Path) -> Self {
        let path = report_path(root);
        let report = crate::time::modified(&path).filter(|&at| prefs::setting(root, prefs::OWN_CRASH_TOLD).as_u64() != Some(at)).map(|at| (path, at));
        UNTOLD.store(report.is_some(), SeqCst);
        OwnCrash { report, told: false }
    }
}

impl App {
    pub(crate) fn own_crash_line(&mut self, ui: &mut egui::Ui) {
        let Some((path, at)) = &self.own_crash.report else { return };
        let (see, tell) = (t!("own_crash-see"), t!("support-bug"));
        let (mut open, mut write) = (false, false);
        let buttons = |ui: &mut egui::Ui| {
            open = ui.button((icons::atom(Icon::Out, 15.0), see.as_str())).tip(t!("own_crash-see.tip")).clicked();
            write = ui.button((icons::atom(Icon::Alert, 15.0), tell.as_str())).tip(t!("own_crash-tell")).clicked();
        };
        ui.add_space(14.0);
        let line = egui::Frame::new().fill(ui.visuals().faint_bg_color).corner_radius(12.0).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let words = |ui: &mut egui::Ui| {
                icons::show(ui, Icon::Info, 18.0, ui.visuals().weak_text_color());
                ui.add(egui::Label::new(t!("own_crash-line")).wrap());
            };
            // In a narrow window the buttons go under the words.
            let need = crate::screens::more::buttons_width(ui, [see.as_str(), tell.as_str()].into_iter());
            if ui.available_width() - need >= 300.0 {
                egui::Sides::new().shrink_left().show(ui, words, |ui| in_order(ui, buttons));
            } else {
                ui.horizontal(words);
                ui.horizontal_wrapped(buttons);
            }
        });
        // Told once it was really seen: not under the tour, nor under a window opened over the page.
        let covered = self.tour.is_some() || self.reading_news() || self.ask.open.is_some() || self.access.welcoming() || !ui.is_enabled() || ui.memory(|m| m.top_modal_layer().is_some());
        if !self.own_crash.told && !covered && ui.clip_rect().intersect(line.response.rect).height() >= 24.0 {
            self.own_crash.told = true;
            UNTOLD.store(false, SeqCst);
            prefs::save_setting(&self.root, prefs::OWN_CRASH_TOLD, (*at).into());
        }
        if open {
            crate::os::open(path);
        }
        if write {
            self.tell_bug();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit;

    /// The line is there for the whole run in which it was first seen, and not at the next start; a new report brings it back.
    #[test]
    fn told_once() {
        let root = testkit::game_folder("own-crash-line");
        let file = report_path(&root);
        let shown = |app: &mut App| {
            let tree = testkit::Window::new(&app.ctx.clone(), 1180.0, 1100.0).settle(app);
            testkit::node(&tree, &t!("own_crash-see")).is_some() && testkit::node(&tree, &t!("support-bug")).is_some()
        };
        let open = || {
            let mut app = App::before_check(&egui::Context::default(), root.clone());
            app.report = Some(crate::game::model::Report { profile: testkit::fabric_game(), online: Some(String::new()), ..Default::default() });
            app
        };
        assert!(!shown(&mut open()), "nothing happened");
        std::fs::write(&file, "report").unwrap();
        let mut app = open();
        app.tour = Some(crate::screens::tour::Tour::new());
        shown(&mut app);
        assert!(!app.own_crash.told, "not told while the tour is over the page");
        let mut app = open();
        assert!(shown(&mut app) && shown(&mut app), "there until Modivi closes");
        assert!(!shown(&mut open()), "told once");
        std::fs::File::options().write(true).open(&file).unwrap().set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000)).unwrap();
        assert!(shown(&mut open()), "another one");
        let _ = std::fs::remove_dir_all(&root);
    }
}
