//! All in made-up folders of the temporary one: neither the real Start menu nor the real `Programs` is read or changed.

use super::*;
use std::process::{Command, Stdio};

/// The folders of a made-up player; "temp" is not the one they all lie in.
fn spots(name: &str) -> (PathBuf, Spots) {
    let dir = crate::testkit::temp(name);
    let at = |s: &str| {
        let d = dir.join(s);
        fs::create_dir_all(&d).unwrap();
        d
    };
    let s = Spots { home: dir.join("Programs/Modivi"), menu: at("menu"), desktop: at("desktop"), taskbar: at("taskbar"), downloads: at("Загрузки"), temp: at("temp") };
    (dir, s)
}

#[test]
fn where_the_file_lies() {
    let (dir, s) = spots("place-where");
    for (at, want) in [("Загрузки/Modivi.exe", At::Downloads), ("Загрузки/mods/Modivi.exe", At::Downloads), ("temp/zip/Modivi.exe", At::Temp), ("Games/Modivi.exe", At::Stays), ("Programs/Modivi/Modivi.exe", At::Stays)] {
        let file = dir.join(at);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, at).unwrap();
        let k = look(&file, &s);
        assert_eq!((k.at, k.entry, k.pinned, k.there), (want, Entry::None, false, None), "{at}");
    }
    // The last of them lies in the lasting place now: from any other it is another Modivi, unless it is the same.
    let other = dir.join("Загрузки/Modivi.exe");
    assert_eq!(look(&other, &s).there.as_deref(), Some("none"));
    fs::copy(&other, s.exe()).unwrap();
    assert_eq!(look(&other, &s).there, None);
    let _ = fs::remove_dir_all(dir);
}

#[cfg(windows)]
#[test]
fn the_menu() {
    let (dir, s) = spots("place-menu");
    let file = dir.join("Загрузки/Modivi (1).exe");
    fs::write(&file, "a").unwrap();
    let own = s.menu.join("Modivi.lnk");
    add(&file, &s, false).unwrap();
    let k = look(&file, &s);
    assert_eq!(k.entry, Entry::Here(own.clone()));
    assert_eq!(shortcut::target(&own), Some(file.clone()));
    add(&file, &s, false).unwrap(); // once more changes nothing
    assert_eq!(named(&s.menu, true).len(), 1);

    // Another program, and another program's shortcut, are left alone.
    let lnk = s.menu.join("Minecraft.lnk");
    shortcut::make(&lnk, &dir.join("Games/launcher.exe")).unwrap();
    // The file is gone, another one is open: the shortcut is mended in its place, not joined by a second one.
    fs::remove_file(&file).unwrap();
    let new = dir.join("Games/Modivi.exe");
    fs::create_dir_all(dir.join("Games")).unwrap();
    fs::write(&new, "b").unwrap();
    let k = look(&new, &s);
    assert_eq!(k.entry, Entry::Other(own.clone(), file));
    remove(&k).unwrap();
    assert!(own.exists(), "only a shortcut to this very file is taken out");
    add(&new, &s, false).unwrap();
    let k = look(&new, &s);
    assert_eq!((&k.entry, named(&s.menu, true).len()), (&Entry::Here(own.clone()), 1));
    remove(&k).unwrap();
    assert_eq!(look(&new, &s).entry, Entry::None);
    assert!(new.exists() && lnk.exists());

    // One the player made, under a name of their own and in a folder, counts.
    let hand = s.menu.join("Игры/Modivi.exe — ярлык.lnk");
    fs::create_dir_all(hand.parent().unwrap()).unwrap();
    shortcut::make(&hand, &new).unwrap();
    assert_eq!(look(&new, &s).entry, Entry::Here(hand));
    // So does the icon on the taskbar.
    shortcut::make(&s.taskbar.join("Modivi.lnk"), &new).unwrap();
    assert!(look(&new, &s).pinned);
    // A file that is no shortcut, though it is called one.
    fs::write(s.menu.join("Modivi.lnk"), "not a shortcut").unwrap();
    assert_eq!(shortcut::target(&s.menu.join("Modivi.lnk")), None);
    let _ = fs::remove_dir_all(dir);
}

/// This test program, as the Modivi that opens in the new place: `net::update::tests::helper` does there what a new one
/// does after its first frame.
#[cfg(windows)]
fn opened(exe: &Path, from: &Path) -> Command {
    let mut c = Command::new(exe);
    c.args(["net::update::tests::helper", "--exact", "--ignored"]).stdout(Stdio::null()).stderr(Stdio::null());
    c.env("MODIVI_TEST_TIDY", exe).env("MODIVI_TEST_SETTLE", from);
    c
}

/// That other program's part: the folders are the ones `spots` made, told by the file it came from.
pub fn settle_there(from: &Path) {
    let dir = from.parent().unwrap().parent().unwrap();
    let at = |s: &str| dir.join(s);
    let s = Spots { home: at("Programs/Modivi"), menu: at("menu"), desktop: at("desktop"), taskbar: at("taskbar"), downloads: at("Загрузки"), temp: at("temp") };
    settle(from, &std::env::current_exe().unwrap(), &s, true, |made| made.unwrap());
}

/// The whole way with real programs: copied, opened there, the first one closes, its file goes and the menu leads to the
/// new one. The old file goes only after the new program has started.
#[cfg(windows)]
#[test]
fn moving() {
    let (dir, s) = spots("place-move");
    let file = s.downloads.join("Modivi.exe");
    fs::copy(std::env::current_exe().unwrap(), &file).unwrap();
    add(&file, &s, false).unwrap();
    let hand = s.desktop.join("Modivi.exe — ярлык.lnk"); // the player's own, which would lead nowhere after the move
    shortcut::make(&hand, &file).unwrap();
    // The Modivi open now, from «Загрузки».
    let mut before = Command::new(&file).args(["net::update::tests::helper", "--exact", "--ignored"]).env("MODIVI_TEST_SLEEP", "120000").stdout(Stdio::null()).spawn().unwrap();
    let gone = |f: &Path| {
        let since = std::time::Instant::now();
        while f.exists() && since.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(50));
        }
        !f.exists()
    };

    move_to(&file, &s, |exe| opened(exe, &file)).expect("the new one started");
    assert!(file.exists(), "it runs still");
    before.kill().unwrap();
    before.wait().unwrap();
    assert!(gone(&file), "the old one goes once it has closed");
    let k = look(&s.exe(), &s);
    assert_eq!((k.at, k.entry), (At::Stays, Entry::Here(s.menu.join("Modivi.lnk"))));
    assert!(leads(&hand, &s.exe()) && leads(&s.desktop.join("Modivi.lnk"), &s.exe()));
    let left = |d: &Path| fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect::<Vec<_>>();
    assert_eq!(left(&s.home), ["Modivi.exe"]);

    // Over another Modivi that lies there: it is replaced once the new one has started.
    fs::copy(s.exe(), &file).unwrap();
    std::thread::sleep(Duration::from_millis(300)); // that one closes
    fs::write(s.exe(), "another Modivi").unwrap();
    move_to(&file, &s, |exe| opened(exe, &file)).expect("the new one started");
    assert!(gone(&file) && fs::metadata(s.exe()).unwrap().len() > 1000);
    assert!(gone(&side(&s.exe(), "old")) && gone(&side(&s.exe(), "del")));

    // The last one is still closing, and a running program's file does not go.
    for _ in 0..100 {
        if fs::remove_dir_all(&dir).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// It does not open there: all is as it was, with another Modivi there before and without one.
#[test]
fn moving_that_fails() {
    let (dir, s) = spots("place-move-fails");
    let file = s.downloads.join("Modivi.exe");
    fs::write(&file, "no program").unwrap();
    let none = |exe: &Path| Command::new(exe);
    assert_eq!(move_to(&file, &s, none), Err(t!("place-error-start")));
    assert!(file.exists() && !s.home.exists());

    fs::create_dir_all(&s.home).unwrap();
    fs::write(s.exe(), "another Modivi").unwrap();
    assert_eq!(move_to(&file, &s, none), Err(t!("place-error-start")));
    assert_eq!(fs::read_to_string(s.exe()).unwrap(), "another Modivi");
    assert_eq!(fs::read_dir(&s.home).unwrap().count(), 1);

    // One that closes before its first frame.
    fs::copy(std::env::current_exe().unwrap(), &file).unwrap();
    let quits = |exe: &Path| {
        let mut c = Command::new(exe);
        c.arg("--list").stdout(Stdio::null());
        c
    };
    assert_eq!(move_to(&file, &s, quits), Err(t!("place-error-start")));
    assert_eq!(fs::read_to_string(s.exe()).unwrap(), "another Modivi");
    let _ = fs::remove_dir_all(dir);
}

/// The command line could name any file: only one the same as this program goes.
#[test]
fn only_its_own_file_goes() {
    let (dir, s) = spots("place-own");
    let (me, notes) = (dir.join("Modivi.exe"), dir.join("notes.txt"));
    fs::write(&me, "program").unwrap();
    fs::write(&notes, "my notes").unwrap();
    settle(&notes, &me, &s, false, |_| {});
    settle(&me, &me, &s, false, |_| {});
    assert!(notes.exists() && me.exists());
    let _ = fs::remove_dir_all(dir);
}
