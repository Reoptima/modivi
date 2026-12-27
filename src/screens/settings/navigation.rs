//! Editor navigation is relative to one target. Paths and keys, rather than row numbers, survive a reload.
use super::*;

type Destination = (Target, String, Option<(PathBuf, String)>);

#[derive(Default)]
pub(super) struct Nav {
    pub file: usize,
    pub group: Vec<String>,
    pub from_filter: String,
    pub last_search: String,
    pub global: Option<String>,
    pub enter: bool,
    pub round: u64,
    pub reload: bool,
    pub preflight: bool,
    pub retry: bool,
    pub conflict: Option<usize>,
    pub discard: bool,
    pub next: Option<Destination>,
    pub game: Option<(Option<usize>, usize)>,
    pub quit: bool,
    pub offered: Option<Vec<Fix>>,
    pub returning: bool,
    pub hide_tip: bool,
    pub repair: Option<(usize, bool)>,
    pub text_line: Option<usize>,
}

impl Node {
    pub(super) fn part(&self, key: &[String]) -> Option<&Self> {
        if self.key == key { return Some(self); }
        self.kids.iter().find(|n| key.starts_with(&n.key))?.part(key)
    }

    pub(super) fn first(&self) -> &Self {
        if self.rows.is_empty() && let Some(n) = self.kids.first() { n.first() } else { self }
    }
}

impl Tune {
    pub(super) fn locate(&mut self) {
        let Some((path, key)) = self.pick.as_ref() else { return };
        match &self.state {
            Some(Loaded::Mod(files, _)) => {
                let Some(i) = files.iter().position(|f| f.path == *path) else { return };
                let f = &files[i];
                self.nav.file = i;
                if key.is_empty() { self.nav.group = f.tree.first().key.clone(); self.filter.clear(); self.raw = None; }
                if let Some(e) = f.entries.iter().flatten().find(|e| e.path.join(".") == *key) {
                    self.nav.group = e.path[..e.path.len().saturating_sub(1)].to_vec();
                    self.filter.clear();
                    self.raw = None;
                }
            }
            Some(Loaded::Shader(s)) => {
                if let Some(screen) = shader::route(&s.pack, key) {
                    self.screen = screen;
                    self.filter.clear();
                }
            }
            _ => {}
        }
    }

    pub(super) fn jump(&mut self, ctx: &egui::Context, pick: (PathBuf, String)) {
        self.nav.last_search = std::mem::take(&mut self.filter);
        self.nav.text_line = None;
        self.pick = Some(pick);
        ctx.data_mut(|d| d.remove::<bool>(picked_shown()));
        self.locate();
    }

    pub(super) fn editor(&mut self, ui: &mut egui::Ui, place: egui::Id, q: &Query, enabled: bool) {
        let Some(Loaded::Mod(files, words)) = &mut self.state else { return };
        if files.is_empty() { hint(ui, &t!("settings-none")); return; }
        let nav = &mut self.nav;
        nav.file = nav.file.min(files.len() - 1);
        let mut choice = None;
        let mut jump = None;
        let width = ui.available_width();
        let side = (width * 0.23).clamp(145.0, 264.0);
        let show_tree = |ui: &mut egui::Ui, choice: &mut Option<(usize, Vec<String>)>| {
            for (i, f) in files.iter().enumerate() {
                ui.push_id(&f.path, |ui| {
                    let file = all::file_name(&f.path);
                    let name = if f.dirty() { format!("●\u{a0}{file}") } else { file };
                    let icon = if f.stale || !f.readable() || f.entries.is_err() || f.invalid.is_some() || f.bad_value.is_some() { Icon::Alert } else { Icon::Folder };
                    let title = Button::selectable(nav.file == i, (icons::atom(icon, 15.0), RichText::new(name).strong())).wrap().min_size(vec2(ui.available_width(), 32.0));
                    let b = ui.add(title).tip(f.rel.as_str());
                    name_for_reader(&b, || f.rel.clone());
                    if b.clicked() { *choice = Some((i, f.tree.first().key.clone())); }
                    if nav.file == i && f.entries.is_ok() && f.readable() {
                        branches(ui, &f.tree, f, &nav.group, i, choice);
                    }
                    ui.add_space(5.0);
                });
            }
        };
        let rect = ui.available_rect_before_wrap();
        let mut right = rect;
        let split = width > 500.0 && rect.height() > 110.0;
        if split {
            let left = rect.with_max_x(rect.left() + side);
            let mut tree = ui.new_child(egui::UiBuilder::new().id_salt(("file-tree", place)).max_rect(left));
            egui::ScrollArea::vertical().auto_shrink(false).roomy(&mut tree, |ui| show_tree(ui, &mut choice));
            ui.painter().vline(left.right() + 7.0, rect.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
            right.min.x += side + 18.0;
        }
        let mut pane = ui.new_child(egui::UiBuilder::new().id_salt("editor").max_rect(right));
        if !split {
            egui::ComboBox::from_id_salt("groups").selected_text(&files[nav.file].rel).width(width).roomy(&mut pane, |ui| show_tree(ui, &mut choice));
        }
        if let Some((i, key)) = choice {
            (nav.file, nav.group, self.raw, self.pick) = (i, key, None, None);
            self.filter.clear();
            nav.last_search.clear();
            nav.text_line = None;
            ui.ctx().request_repaint();
        }
        let i = nav.file;
        if files[i].dirty() && files[i].entries.is_err() { self.raw = Some(i); }
        if !q.is_empty() {
            page_scroll(&mut pane, (place, q.words()), |ui| {
                let mut count = 0;
                let more = ui.scope_id().with("more");
                let limit = ui.data(|d| d.get_temp::<usize>(more)).unwrap_or(150);
                for f in files.iter() {
                    if q.fits(&fold(&f.rel)) {
                        if ui.button((icons::atom(Icon::Folder, 16.0), &f.rel)).clicked() || nav.enter && count == 0 {
                            jump = Some((f.path.clone(), String::new()));
                        }
                        count += 1;
                    }
                    for r in f.rows.iter().filter(|r| q.fits(&r.find) && !r.key.split('.').any(|s| s.starts_with('_'))) {
                        count += 1;
                        if count > limit { continue; }
                        let label = format!("{}\n{}  ·  {}", r.name, f.rel, r.key);
                        if ui.add(Button::new((icons::atom(Icon::Sliders, 16.0), label)).wrap().min_size(vec2(ui.available_width(), 43.0))).clicked() || nav.enter && count == 1 {
                            jump = Some((f.path.clone(), r.key.clone()));
                        }
                    }
                }
                if count == 0 { hint(ui, &t!("settings-nothing-found")); }
                if count > limit && ui.button(t!("settings-more", n = count - limit)).clicked() {
                    ui.data_mut(|d| d.insert_temp(more, limit + 150));
                }
            });
        } else {
            let f = &mut files[i];
            if f.tree.part(&nav.group).is_none_or(|n| n.rows.is_empty() && !n.kids.is_empty()) {
                nav.group = f.tree.first().key.clone();
            }
            let id = place.with((&f.path, &nav.group, self.raw));
            page_scroll(&mut pane, id, |ui| {
                let start = since(ui.ctx(), place.with("slide"), id);
                let secs = anim(0.22);
                if secs > 0.0 {
                    let t = ease((ui.input(|v| v.time) - start) as f32 / secs);
                    if t < 1.0 { ui.multiply_opacity(t); ui.add_space(8.0 * (1.0 - t)); ui.ctx().request_repaint(); }
                }
                let lit = self.pick.as_ref().filter(|(p, _)| *p == f.path).map(|(_, k)| k.as_str());
                file::file_view(ui, f, words, nav, &mut self.raw, enabled, lit);
            });
        }
        ui.advance_cursor_after_rect(rect);
        if let Some(pick) = jump { self.jump(ui.ctx(), pick); }
    }
}

fn branches(ui: &mut egui::Ui, n: &Node, f: &File, group: &[String], i: usize, choice: &mut Option<(usize, Vec<String>)>) {
    if !n.rows.is_empty() && (!n.key.is_empty() || !n.kids.is_empty()) {
        let title = if n.key.is_empty() { t!("settings-shader-main") } else { n.title.clone() };
        let b = Button::selectable(n.key == group, format!("{title}  ·  {}", n.rows.len())).wrap().min_size(vec2(ui.available_width(), 30.0));
        let response = ui.add(b).tip(n.key.join("."));
        if response.clicked() { *choice = Some((i, n.key.clone())); }
    } else if !n.key.is_empty() {
        ui.add(egui::Label::new(RichText::new(&n.title).small().weak()).wrap());
    }
    if !n.kids.is_empty() {
        let mut children = |ui: &mut egui::Ui| {
            for kid in &n.kids { branches(ui, kid, f, group, i, choice); }
        };
        if n.key.len() < 2 { ui.indent((&f.path, &n.key), children); } else { children(ui); }
    }
}
