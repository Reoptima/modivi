//! The order of work of the picture's window, without a window and without a card.

use super::*;
use crate::testkit;

fn way(side: usize, score: f32, low: &[f32]) -> Angle {
    let cam = crate::world::solid::Cam { yaw: side as f32, pitch: 0.3, dist: 20.0, at: [0.0; 3] };
    Angle { cam, side, score, things: 0.5, day: angle::MORNING, low: low.to_vec(), under: false }
}

/// An even small picture: as good from every side.
fn even() -> Vec<u8> {
    [90, 120, 80, 255].repeat((SMALL[0] * SMALL[1]) as usize)
}

/// A place rated: its sides are `ways`.
fn rated(kind: Kind, ways: &[Angle], open: bool) -> Back {
    let mut b = Back::new(What::Place(kind), Some((0, [0.0; 3])));
    b.ways(ways.to_vec(), open);
    (0..b.rated.len()).for_each(|n| b.rate(n, &even()));
    b
}

fn window(all: Vec<Feat>) -> Recap {
    let whose = Whose { uuid: "u".into(), name: "Alex".into(), file: None, seen: 1_798_000_000, you: true, alone: true };
    let mut r = Recap::new(PathBuf::new(), "World".into(), Some(whose), all, vec![numbers::What::Time]);
    (r.numbers, r.size) = (Some(Vec::new()), [320, 180]);
    r
}

/// The hardest first, the latest of them; at most as many as find room. The list begins with them.
#[test]
fn the_achievements_chosen_at_first() {
    let of = |n: i64, great| Feat::sample(&format!("a{n}"), "", n, "minecraft:stone", great);
    let (list, marked) = listed(vec![of(1, true), of(2, false), of(3, false), of(4, true), of(5, false), of(6, false), of(7, false)]);
    let on: Vec<&str> = list.iter().zip(&marked).filter(|f| *f.1).map(|f| f.0.title.as_str()).collect();
    assert_eq!(on, ["a1", "a4", "a5", "a6", "a7"]);
    assert_eq!((on.len(), &marked[..MOST]), (MOST, &[true; MOST][..]));
    assert_eq!(list[MOST..].iter().map(|f| f.title.as_str()).collect::<Vec<_>>(), ["a2", "a3"]);
    let (list, marked) = listed(vec![of(1, false)]);
    assert_eq!((list.len(), marked), (1, vec![true]));
    assert_eq!(listed(Vec::new()).1, Vec::<bool>::new());
}

#[test]
fn the_days_in_words() {
    crate::i18n::set("ru");
    let day = |y: i64, m: i64, d: i64| crate::time::secs_of(&format!("{y}-{m:02}-{d:02}T01:00:00Z")).unwrap();
    assert_eq!(days(Some(day(2026, 11, 11)), day(2026, 12, 26)), "11 ноября — 26 декабря 2026 г.");
    assert_eq!(days(Some(day(2025, 11, 11)), day(2026, 12, 26)), "11 ноября 2025 г. — 26 декабря 2026 г.");
    assert_eq!(days(Some(day(2026, 12, 26)), day(2026, 12, 26) + 60), "26 декабря 2026 г.", "one day");
    assert_eq!(days(None, day(2026, 12, 26)), "26 декабря 2026 г.");
    assert_eq!(days(Some(day(2027, 1, 1)), day(2026, 12, 26)), "26 декабря 2026 г.", "a clock set back");
}

/// Where the year stands first, the first day has it: one year, over a New Year, one day. The language is one for the whole
/// program, so this runs in a program of its own: the tests beside it expect Russian.
#[test]
fn the_days_where_the_year_stands_first() {
    const ALONE: &str = "MODIVI_TEST_DAYS";
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().unwrap();
        let ran = std::process::Command::new(me).args(["world::recap::tests::the_days_where_the_year_stands_first", "--exact"]).env(ALONE, "1").output().unwrap();
        let said = String::from_utf8_lossy(&ran.stdout);
        assert!(ran.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    let day = |y: i64, m: i64, d: i64| crate::time::secs_of(&format!("{y}-{m:02}-{d:02}T01:00:00Z")).unwrap();
    let (near, over, last) = (day(2026, 11, 11), day(2025, 12, 30), day(2026, 12, 26));
    for (lang, one, two, alone) in [
        ("en", "November 11 – December 26, 2026", "December 30, 2025 – December 26, 2026", "December 26, 2026"),
        ("ja", "2026年11月11日〜12月26日", "2025年12月30日〜2026年12月26日", "2026年12月26日"),
        ("ko", "2026년 11월 11일 ~ 12월 26일", "2025년 12월 30일 ~ 2026년 12월 26일", "2026년 12월 26일"),
        ("zh-CN", "2026年11月11日至12月26日", "2025年12月30日至2026年12月26日", "2026年12月26日"),
    ] {
        crate::i18n::set(lang);
        assert_eq!([days(Some(near), last), days(Some(over), last), days(None, last)], [one, two, alone], "{lang}");
    }
}

/// By day, unless a side with a low sun is far better; a low sun only from the sides it suits; at night from where it is best
/// by day; the next side is of the same hour.
#[test]
fn hours_go_with_sides() {
    let mut b = rated(Kind::Home, &[way(0, 0.8, &[]), way(3, 0.7, &[angle::DUSK]), way(5, 0.6, &[])], true);
    assert_eq!(b.look, Some((0, Some(Hour::Day))));
    assert_eq!(b.hours(), [Hour::Day, Hour::Dusk, Hour::Night], "the sun is never seen to rise");
    b.at_hour(Hour::Dusk);
    assert_eq!(b.look, Some((1, Some(Hour::Dusk))), "not from the first side: the sun does not suit it");
    b.other_side();
    assert_eq!(b.look, Some((1, Some(Hour::Dusk))), "the only one");
    b.at_hour(Hour::Night);
    assert_eq!(b.look, Some((1, Some(Hour::Night))), "the side stays");
    for next in [2, 0, 1] {
        b.other_side();
        assert_eq!(b.look, Some((next, Some(Hour::Night))));
    }
    // In a cave there is no hour.
    let mut b = rated(Kind::Home, &[way(0, 0.5, &[]), way(1, 0.9, &[])], false);
    assert_eq!((b.look, b.hours()), (Some((1, None)), Vec::new()));
    b.other_side();
    assert_eq!(b.look, Some((0, None)));
}

/// The first shown is the best of all the places, not the home; one with no view is no choice.
#[test]
fn the_best_place_is_shown() {
    let mut r = window(Vec::new());
    let (mut home, mut loved) = (rated(Kind::Home, &[way(0, 0.5, &[])], true), rated(Kind::Loved, &[way(0, 0.9, &[])], true));
    home.came(Arc::default());
    loved.came(Arc::default());
    r.backs = vec![home, loved, Back::new(What::Place(Kind::Last), Some((0, [0.0; 3]))), Back::new(What::Map, None), Back::new(What::Shot, None)];
    r.back_mut(What::Place(Kind::Last)).unwrap().ways(Vec::new(), true);
    r.pass = [Kind::Home, Kind::Loved, Kind::Last].map(What::Place).into();
    for what in [What::Place(Kind::Home), What::Place(Kind::Loved)] {
        let b = r.back_mut(what).unwrap();
        b.has = b.look;
    }
    r.known = true;
    r.drive(1);
    assert_eq!((r.chosen, r.looking), (Some(What::Place(Kind::Loved)), false));
    assert!(r.back(What::Place(Kind::Last)).is_none() && r.back(What::Map).is_some());
}

/// What the player chose while the views were looked for stays.
#[test]
fn the_players_choice_stays() {
    let mut r = window(Vec::new());
    let mut home = rated(Kind::Home, &[way(0, 0.9, &[])], true);
    home.came(Arc::default());
    r.backs = vec![home, Back::new(What::Map, None), Back::new(What::Shot, None)];
    r.back_mut(What::Map).unwrap().came(Arc::default());
    (r.known, r.chosen) = (true, Some(What::Map));
    r.drive(1);
    assert_eq!(r.chosen, Some(What::Map));
}

/// Where the card cannot draw a world the map is waited for and shown; no choice needs the card.
#[test]
fn without_the_card() {
    let mut r = window(Vec::new());
    r.backs = [What::Place(Kind::Home), What::Map, What::Own, What::Shot].map(|w| Back::new(w, None)).into();
    r.pass = [What::Place(Kind::Home)].into();
    r.known = true;
    r.desk.lock().unwrap().failed = true;
    assert!(r.drive(1).is_empty());
    assert_eq!(r.backs.iter().map(|b| b.what).collect::<Vec<_>>(), [What::Map, What::Shot]);
    assert!(r.looking && r.chosen.is_none(), "the map is being drawn");
    r.back_mut(What::Map).unwrap().came(Arc::default());
    r.drive(1);
    assert_eq!((r.chosen, r.looking), (Some(What::Map), false));
}

/// The picture is made when something on it is another, and only then; one at a time.
#[test]
fn the_picture_is_made_when_it_changed() {
    let mut r = window(vec![Feat::sample("One", "", 1, "minecraft:stone", true), Feat::sample("Two", "Mod", 2, "minecraft:stone", false)]);
    let take = |r: &mut Recap| match r.print() {
        Some(Job::Print { press, want, .. }) => {
            (r.press, r.print) = (Some(press), Some(want));
            true
        }
        _ => false,
    };
    assert!(take(&mut r) && !take(&mut r));
    r.marked[0] = false;
    let titles = |r: &Recap| r.sheet().feats.iter().map(|f| f.title.clone()).collect::<Vec<_>>();
    assert_eq!(titles(&r), ["Two"]);
    assert!(take(&mut r) && !take(&mut r));
    r.marked[1] = false;
    assert!(r.sheet().feats.is_empty() && r.sheet().numbers.is_empty(), "nothing chosen: no such rows");
    r.backs = vec![Back::new(What::Map, None)];
    r.back_mut(What::Map).unwrap().came(Arc::default());
    r.chosen = Some(What::Map);
    assert!(take(&mut r) && !take(&mut r));
    r.out = Some(true);
    let job = r.print().filter(|j| matches!(j, Job::Out { copy: true, .. })).unwrap();
    assert!(r.press.is_none() && r.print().is_none(), "the press is at work");
    let Told::Copy(_, img) = job.make("World", &crate::world::draw::Colors::new(None, Vec::new(), &PathBuf::new())) else { panic!("not a copy") };
    assert_eq!(img.size, card::PIXELS.map(|v| v as usize));
}

#[test]
fn said_in_sentences() {
    let all = ["World", "", "11 ноября — 26 декабря 2026 г.", "Afraid of Heights?", "Choose a view…", "142 hours"];
    assert_eq!(window::sentences(&all), "World. 11 ноября — 26 декабря 2026 г. Afraid of Heights? Choose a view… 142 hours");
}

/// Saved under a name nothing there has, as a picture of its size; what was there stays.
#[test]
fn saved_beside_the_ones_before() {
    crate::i18n::set("ru");
    let dir = testkit::temp("recap-save");
    let px = [10, 20, 30].repeat((card::PIXELS[0] * card::PIXELS[1]) as usize);
    let first = jobs::save(&dir, "Мир: 1/2", &px).unwrap();
    let second = jobs::save(&dir, "Мир: 1/2", &px).unwrap();
    assert!(first != second && first.is_file() && first.parent() == Some(&*dir) && second.parent() == Some(&*dir), "{first:?} {second:?}");
    assert_eq!(image::image_dimensions(&second).unwrap(), (card::PIXELS[0], card::PIXELS[1]));
    assert!(jobs::save(&dir.join("gone"), "x", &px).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}

/// The player's own screenshot fills the picture whatever its shape; what is no picture, or too big a one, is told of.
#[test]
fn own_screenshot() {
    let dir = testkit::temp("recap-shot");
    let save = |name: &str, w: u32, h: u32| {
        let path = dir.join(name);
        image::save_buffer(&path, &[90u8, 60, 30].repeat((w * h) as usize), w, h, image::ColorType::Rgb8).unwrap();
        path
    };
    for (w, h) in [(300, 400), (2560, 1080), (1920, 1080)] {
        assert!(screenshot(&save(&format!("{w}.png"), w, h)).is_ok(), "{w} × {h}");
    }
    let no = dir.join("no.png");
    std::fs::write(&no, b"not a picture").unwrap();
    assert!(screenshot(&no).is_err() && screenshot(&dir.join("none.png")).is_err());
    // Only its size is read of one too big: the head of a PNG that says 20 000 × 20 000.
    let mut big = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    big.extend([20_000u32.to_be_bytes(), 20_000u32.to_be_bytes()].concat());
    big.extend([8, 2, 0, 0, 0]);
    big.extend(crc(&big[12..]).to_be_bytes());
    big.extend(b"\0\0\0\0IDAT");
    std::fs::write(&no, big).unwrap();
    assert_eq!(screenshot(&no).err(), Some(t!("recap-shot-big")));
    std::fs::remove_dir_all(dir).unwrap();
}

fn crc(of: &[u8]) -> u32 {
    !of.iter().fold(!0u32, |c, b| (0..8).fold(c ^ *b as u32, |c, _| if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }))
}
