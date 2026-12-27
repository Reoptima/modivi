//! Room at the edges of what scrolls: under the pointer a button grows by a point (`visuals`), and egui cuts what
//! scrolls right at its edge, so a button standing there lost its frame on that side.

use eframe::egui::{self, InnerResponse, Ui, scroll_area::ScrollAreaOutput};

/// Shows what scrolls with room at its edges for a button under the pointer. Nothing is moved by it, only seen a point
/// further. Used everywhere in place of egui's own `show` and `show_ui` (`clippy.toml` sees to it).
pub trait Roomy {
    type Out<R>;
    fn roomy<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> Self::Out<R>;
}

impl Roomy for egui::ScrollArea {
    type Out<R> = ScrollAreaOutput<R>;

    #[allow(clippy::disallowed_methods)] // the one place for it
    fn roomy<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> ScrollAreaOutput<R> {
        let around = ui.clip_rect();
        self.show(ui, |ui| {
            room(ui, around);
            add(ui)
        })
    }
}

/// The list of a drop-down scrolls too, in a window of its own.
impl Roomy for egui::ComboBox<'_> {
    type Out<R> = InnerResponse<Option<R>>;

    #[allow(clippy::disallowed_methods)] // the one place for it
    fn roomy<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<Option<R>> {
        self.show_ui(ui, |ui| {
            room(ui, egui::Rect::EVERYTHING);
            add(ui)
        })
    }
}

/// `around`: where the area itself is seen, which stays the limit. By itself, for a panel within a panel: egui cuts at
/// its edge too.
pub fn room(ui: &mut Ui, around: egui::Rect) {
    // Half a pixel more: egui puts what scrolls on whole pixels, but cuts it where the area begins.
    let by = ui.visuals().widgets.hovered.expansion + 0.5 / ui.pixels_per_point();
    ui.set_clip_rect(ui.clip_rect().expand(by).intersect(around));
}

#[cfg(test)]
mod tests {
    use crate::game::model::{self, Item, Kind, Level, Report};
    use crate::testkit::Window;
    use crate::{App, Fix, Tab};
    use eframe::egui::accesskit::{Action, NodeId, Role, TreeUpdate};
    use eframe::egui::{Context, Event, Popup, Pos2, Rect, Shape, pos2};

    type Open = fn(&mut App);

    fn screens() -> Vec<(&'static str, Open)> {
        vec![
            ("home", |a| a.tab = Tab::Home),
            ("mods", |a| (a.tab, a.lists.tab) = (Tab::Mods, Tab::Mods)),
            ("packs", |a| (a.tab, a.lists.tab) = (Tab::Packs, Tab::Packs)),
            ("datapacks", |a| (a.tab, a.lists.tab) = (Tab::Datapacks, Tab::Datapacks)),
            ("catalog", |a| (a.catalog.started, a.tab) = (true, Tab::Catalog)),
            ("crashes", |a| a.tab = Tab::Crashes),
            ("more", |a| a.tab = Tab::More),
            ("space", |a| a.open_space()),
            ("access", |a| a.open_access()),
            ("settings", |a| a.open_settings()),
            ("share", |a| a.sub_page(Tab::Share)),
            ("own", |a| a.sub_page(Tab::OwnServer)),
            ("upgrade", |a| {
                a.upgrade.versions = Some(Ok(vec![("26.4".into(), true)]));
                a.sub_page(Tab::Upgrade)
            }),
            ("keys", |a| a.open_options(crate::options::Screen::Keys)),
            ("tune", |a| a.open_tune(crate::settings::Target::All)),
            ("history", |a| a.open_history()),
            ("quiz", |a| a.open_quiz(true)),
            ("tour", |a| a.start_tour()),
            ("servers", |a| a.open_servers()),
            ("help", |a| a.open_help()),
            ("news", |a| a.open_news()),
            ("games", |a| a.open_games()),
            ("queue", |a| {
                a.queue.pause();
                let g = crate::queue::Game { root: a.root.clone(), p: crate::testkit::fabric_game(), at: None, name: "26.3".into() };
                (0..12).for_each(|n| _ = a.queue.push("Обновить".into(), g.clone(), vec![Fix::Backup(a.root.join(format!("mods/filler-{n}.jar")))], Default::default()));
                a.queue.open = true
            }),
            ("world", world),
            // Its layers, and the trimming's settings, are opened by their buttons.
            ("world-layers", world),
            ("world-trimming", world),
            ("updates", |a| {
                let now = crate::time::civil(crate::time::now() as i64 - 7200);
                let date = format!("{}-{:02}-{:02}T{:02}:{:02}:{:02}Z", now[0], now[1], now[2], now[3], now[4], now[5]);
                let mut ups = Vec::new();
                for (k, it) in a.report.as_mut().unwrap().items.iter_mut().filter(|it| it.kind == Kind::Mod).take(9).enumerate() {
                    let new = model::Remote { project: format!("p{k}"), version: "2.0".into(), date: if k < 3 { date.clone() } else { "2026-11-01T10:00:00Z".into() }, ..Default::default() };
                    it.project = Some(model::Project { title: it.file.clone(), description: "Мод с длинным описанием, которое не помещается в одну строку и переносится на следующую, а потом ещё на одну.".into(), ..Default::default() });
                    a.page.news.insert(new.project.clone(), Ok(Vec::new()));
                    ups.push(Fix::Update { kind: Kind::Mod, old: it.path.clone(), new });
                }
                a.ask.precheck = false;
                a.request(ups)
            }),
            ("ask", |a| a.request((0..12).map(|n| Fix::Backup(a.root.join(format!("mods/filler-{n}.jar")))).collect())),
        ]
    }

    fn report() -> Report {
        let mut items: Vec<Item> = (0..40).map(|n| crate::testkit::item(&format!("mods/filler-{n}.jar"), crate::testkit::fabric(&format!("filler{n}"), "1.0"))).collect();
        items[3].update = Some(model::Remote { project: "p".into(), version: "2.0".into(), channel: "release".into(), ..Default::default() });
        items[4].library = true;
        items.push(Item { kind: Kind::Pack, path: "resourcepacks/Faithful.zip".into(), file: "Faithful.zip".into(), enabled: true, ..Default::default() });
        let issue = |level| model::Issue { cause: None, level, text: "Лишняя копия «Sodium»".into(), fix: Some(("Убрать".into(), Fix::Backup("mods/filler-1.jar".into()))), link: Some("https://example.com".into()), site: None, off: false };
        let now = crate::time::now();
        let world = |name: &str, ago: u64| crate::world::mods::World { name: name.into(), known: true, played: now - ago, ..Default::default() };
        let n = items.len();
        Report { profile: crate::testkit::fabric_game(), items, issues: vec![issue(Level::Error), issue(Level::Warn), issue(Level::Info)], worlds: vec![world("Мир", 60), world("New World", 86400 * 3)], online: Some(String::new()), copy_of: vec![None; n], ..Default::default() }
    }

    /// What the buttons of a tree are and where: only what one can press, as big as a button.
    fn buttons(t: &TreeUpdate) -> Vec<(NodeId, String, Rect)> {
        let of = |(id, n): &(NodeId, eframe::egui::accesskit::Node)| {
            let b = n.bounds().filter(|_| n.supports_action(Action::Click) && !matches!(n.role(), Role::TextInput | Role::MultilineTextInput))?;
            let at = |x: f64, y: f64| pos2(x as f32, y as f32);
            Some((*id, format!("{:?} «{}»", n.role(), n.label().unwrap_or("")), Rect::from_min_max(at(b.x0, b.y0), at(b.x1, b.y1))))
        };
        t.nodes.iter().filter_map(of).filter(|(.., r)| r.is_positive()).collect()
    }

    /// The shapes of a frame one by one, each with its clip.
    fn flat(shapes: &[eframe::egui::epaint::ClippedShape]) -> Vec<(Rect, Shape)> {
        fn walk(clip: Rect, s: &Shape, out: &mut Vec<(Rect, Shape)>) {
            match s {
                Shape::Vec(v) => v.iter().for_each(|s| walk(clip, s, out)),
                Shape::Noop => {}
                s => out.push((clip, s.clone())),
            }
        }
        let mut out = Vec::new();
        shapes.iter().for_each(|c| walk(c.clip_rect, &c.shape, &mut out));
        out
    }

    fn place(s: &Shape) -> Rect {
        match s {
            Shape::Text(t) => t.galley.rect.translate(t.pos.to_vec2()),
            s => s.visual_bounding_rect(),
        }
    }

    /// The words that go under a scroll bar of theirs (the whole of its width, as it is under the pointer) or are cut
    /// short of it.
    fn under_bars(t: &TreeUpdate, win: &Window) -> Vec<String> {
        let shapes = flat(&win.shapes);
        let bars = t.nodes.iter().filter(|(_, n)| n.role() == Role::ScrollBar).filter_map(|(_, n)| n.bounds());
        bars.flat_map(|b| {
            let bar = Rect::from_min_max(pos2(b.x0 as f32, b.y0 as f32), pos2(b.x1 as f32, b.y1 as f32));
            let up = bar.height() > bar.width();
            // What scrolls by it is cut where the bar begins and ends.
            let its = move |clip: &Rect| if up { (clip.y_range().min - bar.top()).abs() < 3.0 && (clip.y_range().max - bar.bottom()).abs() < 3.0 } else { (clip.left() - bar.left()).abs() < 3.0 && (clip.right() - bar.right()).abs() < 3.0 };
            let words = shapes.iter().filter_map(move |(clip, s)| match s {
                Shape::Text(x) if its(clip) => {
                    let all = place(s);
                    let seen = all.intersect(*clip);
                    let cut = seen.is_positive() && if up { all.right() > clip.right() + 0.5 } else { all.bottom() > clip.bottom() + 0.5 };
                    Some((x.galley.text().to_string(), if cut { all } else { seen }, cut))
                }
                _ => None,
            });
            words.filter(move |(_, r, cut)| *cut || r.is_positive() && r.intersects(bar.shrink(0.1))).map(move |(w, r, _)| format!("UNDER THE BAR «{w}» at {r:?}: {bar:?}")).collect::<Vec<_>>()
        })
        .collect()
    }

    /// Points the pointer at each button in turn; says what is cut and what moves. `edges`: only at those with no room to
    /// grow, which is quick; the rest cannot be cut. `scrolled`: the page's top is out of sight, and what the edge of the
    /// view goes through there is not held against it.
    fn look(win: &mut Window, app: &mut App, edges: bool, scrolled: bool) -> Vec<String> {
        let mut found = Vec::new();
        let away = || vec![Event::PointerMoved(Pos2::new(-50.0, -50.0))];
        win.draw_with(app, away());
        let still = win.settle(app);
        let rest = flat(&win.shapes);
        let tight = |r: Rect| rest.iter().any(|(clip, s)| near(place(s), r, 2.5) && !clip.expand(0.02).contains_rect(r.expand(1.0)));
        let whole = |r: Rect, all: &[(Rect, Shape)]| all.iter().any(|(clip, s)| clip.expand(0.01).contains_rect(r) && near(place(s), r, 2.5));
        let all = buttons(&still);
        for (id, name, r) in all.clone() {
            // Of a long list its first lines will do.
            if !whole(r, &rest) || name.contains("filler-1") || name.contains("filler-2") || (edges && !tight(r)) {
                continue;
            }
            win.draw_with(app, vec![Event::PointerMoved(r.center())]);
            win.later(0.35);
            win.draw(app);
            let t = win.draw(app);
            let now = flat(&win.shapes);
            for (clip, s) in &now {
                let p = place(s);
                let clip = if scrolled { clip.with_min_y(f32::NEG_INFINITY) } else { *clip };
                if near(p, r, 4.5) && p.contains_rect(r.shrink(0.5)) && !clip.expand(0.02).contains_rect(p) {
                    found.push(format!("CUT {name} at {r:?}: {p:?} by {clip:?}"));
                    break;
                }
            }
            let inside = |all: &[(Rect, Shape)]| -> Vec<Rect> { all.iter().filter(|(c, s)| r.contains_rect(place(s)) && c.contains_rect(place(s)) && matches!(s, Shape::Text(_) | Shape::Path(_) | Shape::LineSegment { .. })).map(|(_, s)| place(s)).collect() };
            let (a, b) = (inside(&rest), inside(&now));
            win.draw_with(app, away());
            win.later(0.35);
            win.draw(app);
            // Held against the frame after too: a page that has read something meanwhile moves by itself.
            let (over, after) = (buttons(&t), buttons(&win.draw(app)));
            if a.len() == b.len()
                && inside(&flat(&win.shapes)) == a
                && let Some((a, b)) = a.iter().zip(&b).find(|(a, b)| (a.center() - b.center()).length() > 0.01)
            {
                found.push(format!("MOVED in {name} at {r:?}: {a:?} to {b:?}"));
            }
            for (other, called, was) in &all {
                let at = |list: &[(NodeId, String, Rect)]| list.iter().find(|(o, c, _)| o == other && c == called).map(|b| b.2);
                if let (Some(is), Some(back)) = (at(&over), at(&after))
                    && near(back, *was, 0.01)
                    && !near(is, *was, 0.01)
                {
                    found.push(format!("{} {name}: {called} {was:?} to {is:?}", if *other == id { "ITSELF" } else { "PUSHED by" }));
                    break;
                }
            }
        }
        found
    }

    fn press(target_node: NodeId) -> Event {
        Event::AccessKitActionRequest(eframe::egui::accesskit::ActionRequest { action: Action::Click, target_tree: eframe::egui::accesskit::TreeId::ROOT, target_node, data: None })
    }

    /// The page at its top and at its end, and the lists of its drop-downs.
    fn all(win: &mut Window, app: &mut App, edges: bool) -> Vec<String> {
        let mut found = under_bars(&win.settle(app), win);
        found.extend(look(win, app, edges, false));
        let mid = pos2(630.0, 400.0);
        let wheel = |y: f32| Event::MouseWheel { unit: eframe::egui::MouseWheelUnit::Point, delta: eframe::egui::vec2(0.0, y), phase: eframe::egui::TouchPhase::Move, source: eframe::egui::MouseWheelSource::Wheel, modifiers: Default::default() };
        win.draw_with(app, vec![Event::PointerMoved(mid)]);
        win.draw_with(app, vec![wheel(-9000.0)]);
        win.later(2.0);
        let t = win.settle(app);
        found.extend(under_bars(&t, win).into_iter().chain(look(win, app, edges, true)).map(|f| format!("end: {f}")));
        win.draw_with(app, vec![Event::PointerMoved(mid)]);
        win.draw_with(app, vec![wheel(9000.0)]);
        win.later(2.0);
        let t = win.settle(app);
        for (id, n) in t.nodes.iter().filter(|(_, n)| n.role() == Role::ComboBox) {
            let before: Vec<NodeId> = buttons(&win.settle(app)).iter().map(|b| b.0).collect();
            win.draw_with(app, vec![press(*id)]);
            let now = win.settle(app);
            let new = buttons(&now).iter().filter(|b| !before.contains(&b.0)).count();
            assert!(new > 0, "{:?} opens its list", n.label());
            found.extend(under_bars(&now, win).into_iter().chain(look(win, app, edges, false)).map(|f| format!("list: {f}")));
            Popup::close_all(win.ctx());
        }
        found
    }

    fn near(a: Rect, b: Rect, by: f32) -> bool {
        (a.min - b.min).abs().max_elem() <= by && (a.max - b.max).abs().max_elem() <= by
    }

    fn world(a: &mut App) {
        let w = a.root.join("saves/Мир");
        crate::game::prefs::save_setting(&a.root, crate::game::prefs::WORLD_FAIR, serde_json::json!({ w.to_string_lossy(): false }));
        a.open_world(&w)
    }

    /// A screen as a player has it, drawn at `scale` (the system's) and with text of step `text`: the bigger ones in the
    /// lowest window there is, where more of it scrolls.
    fn at(name: &str, open: Open, scale: f32, text: usize, edges: bool) -> Vec<String> {
        let (mut win, mut app) = opened(&format!("edges-{name}-{scale}-{text}-{edges}"), name, open, scale, text);
        assert!(buttons(&win.settle(&mut app)).len() > 5, "{name} is drawn");
        all(&mut win, &mut app, edges).into_iter().map(|f| format!("{scale} {text} {name}: {f}")).collect()
    }

    /// That screen, opened in a game folder of its own (`folder`).
    fn opened(folder: &str, name: &str, open: Open, scale: f32, text: usize) -> (Window, App) {
        crate::i18n::set("ru");
        let root = crate::testkit::game_folder(folder);
        let ctx = Context::default();
        let region = crate::world::region::tests::region(&[(0, 2, crate::world::region::tests::zlib(b"x"), 1)]);
        std::fs::create_dir_all(root.join("saves/Мир/region")).unwrap();
        std::fs::write(root.join("saves/Мир/region/r.0.0.mca"), &region).unwrap();
        let mut app = App::before_check(&ctx, root.clone());
        app.report = Some(report());
        app.play.launcher = Some(("launcher.exe".into(), Vec::new()));
        app.look.text = Some(text);
        let mut win = if text == 0 { Window::new(&ctx, 1000.0, 640.0) } else { Window::new(&ctx, 900.0, 560.0) };
        win.scale = scale;
        win.settle(&mut app);
        open(&mut app);
        if let Some(part) = name.strip_prefix("world") {
            win.until(&mut app, 10.0, |t| t.nodes.iter().any(|(_, n)| n.role() == Role::Slider));
            let button = match part {
                "-layers" => Some("Слои"),
                "-trimming" => Some("Обрезка"),
                _ => None,
            };
            if let Some(name) = button {
                let t = win.settle(&mut app);
                let all: Vec<_> = t.nodes.iter().filter_map(|(id, n)| Some((*id, n.label()?.to_string()))).collect();
                let id = all.iter().find(|(_, l)| l.starts_with(name)).unwrap_or_else(|| panic!("«{name}» among {all:?}")).0;
                win.draw_with(&mut app, vec![press(id)]);
            }
        }
        win.settle(&mut app);
        (win, app)
    }

    /// A window nobody touches asks for no frames but the few a minute it looks around for (`App::upkeep`), whatever is
    /// open: each one costs the processor, and a laptop its battery. The cursor in a text field blinks twice a second.
    #[test]
    fn nothing_is_drawn_when_idle() {
        let busy = |(name, open): (&str, Open)| {
            let (mut win, mut app) = opened(&format!("idle-{name}"), name, open, 1.0, 0);
            let start = std::time::Instant::now();
            let mut calm = 0;
            // What is read off the window's thread is to come first, and what moves to stand still.
            while calm < 20 && start.elapsed().as_secs() < 60 {
                win.draw(&mut app);
                calm = if win.next.as_secs_f64() >= 0.4 { calm + 1 } else { 0 };
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            (calm < 20).then(|| format!("{name}: the next frame in {:?}", win.next))
        };
        let found: Vec<String> = std::thread::scope(|sc| {
            let all: Vec<_> = screens().into_iter().map(|s| sc.spawn(move || busy(s))).collect();
            all.into_iter().filter_map(|l| l.join().unwrap()).collect()
        });
        assert!(found.is_empty(), "{}", found.join("\n"));
    }

    /// The map itself is no button: what is drawn on it changes under the pointer.
    fn map(found: &str) -> bool {
        found.contains("Image «Карта мира»")
    }

    /// The icons of «Ещё» are lifted under the pointer on purpose.
    fn lifted(found: &str) -> bool {
        found.contains(" more: ") && found.contains("MOVED in")
    }

    /// Under the pointer a button at the edge of what scrolls keeps its whole frame: «Назад» at the top of a page had
    /// lost the upper side of it. And no words go under a scroll bar, or are cut before it. On every screen, at its top and at its end, and in the lists of the drop-downs.
    #[test]
    fn no_button_is_cut_at_the_edge() {
        let found: Vec<String> = std::thread::scope(|sc| {
            let looks: Vec<_> = screens().into_iter().map(|(name, open)| sc.spawn(move || [(1.0, 0), (1.25, 0), (1.0, 3)].map(|(scale, text)| at(name, open, scale, text, true)).concat())).collect();
            looks.into_iter().flat_map(|l| l.join().unwrap()).collect()
        });
        let found: Vec<String> = found.into_iter().filter(|f| !map(f) && !lifted(f)).collect();
        assert!(found.is_empty(), "{}", found.join("\n"));
    }

    /// Every button of every screen under the pointer, at the system's usual scales and with bigger text: none is cut,
    /// and nothing moves but the icons of «Ещё», which are lifted on purpose. Minutes long: `EDGES=home,settings` for some.
    #[test]
    #[ignore = "minutes long"]
    fn nothing_moves_under_the_pointer() {
        let only = std::env::var("EDGES").unwrap_or_default();
        let some = screens().into_iter().filter(|(n, _)| only.is_empty() || only.split(',').any(|o| o == *n));
        let looks = [(1.0, 0), (1.25, 0), (1.5, 0), (1.75, 0), (1.0, 2), (1.25, 3)];
        let found: Vec<String> = std::thread::scope(|sc| {
            let all: Vec<_> = some.map(|(name, open)| sc.spawn(move || looks.map(|(scale, text)| at(name, open, scale, text, false)).concat())).collect();
            all.into_iter().flat_map(|l| l.join().unwrap()).collect()
        });
        let found: Vec<String> = found.into_iter().filter(|f| !map(f) && !lifted(f)).collect();
        assert!(found.is_empty(), "{}", found.join("\n"));
    }
}
