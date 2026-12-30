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
    fs::copy(&other, program(&s.home)).unwrap();
    assert_eq!(look(&other, &s).there, None);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn what_macos_opens_from_a_passing_place() {
    let app = "Modivi.app/Contents/MacOS/modivi";
    for at in ["/Volumes/Modivi", "/Volumes/Modivi 1", "/private/var/folders/x1/abc/T/AppTranslocation/5F0C-11/d"] {
        assert!(passing(&format!("{at}/{app}")), "{at}");
    }
    for at in ["/Applications", "/Users/anna/Applications", "/Users/anna/Downloads", "/Volumes/Data", "/Volumes/Data/Applications", "/Volumes/Modivi backup", "/Volumes/Modivi/Games"] {
        assert!(!passing(&format!("{at}/{app}")), "{at}");
    }
    assert!(!passing("/opt/modivi/modivi") && !passing(r"C:\Games\Modivi.exe"));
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

    move_to(&file, &s.home, |exe| opened(exe, &file)).expect("the new one started");
    assert!(file.exists(), "it runs still");
    before.kill().unwrap();
    before.wait().unwrap();
    assert!(gone(&file), "the old one goes once it has closed");
    let k = look(&program(&s.home), &s);
    assert_eq!((k.at, k.entry), (At::Stays, Entry::Here(s.menu.join("Modivi.lnk"))));
    assert!(leads(&hand, &program(&s.home)) && leads(&s.desktop.join("Modivi.lnk"), &program(&s.home)));
    let left = |d: &Path| fs::read_dir(d).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect::<Vec<_>>();
    assert_eq!(left(&s.home), ["Modivi.exe"]);

    // Over another Modivi that lies there: it is replaced once the new one has started.
    fs::copy(program(&s.home), &file).unwrap();
    // That one closes: a running program's file cannot be written.
    let since = std::time::Instant::now();
    while let Err(e) = fs::write(program(&s.home), "another Modivi") {
        assert!(since.elapsed() < Duration::from_secs(60), "{e}");
        std::thread::sleep(Duration::from_millis(50));
    }
    move_to(&file, &s.home, |exe| opened(exe, &file)).expect("the new one started");
    assert!(gone(&file) && fs::metadata(program(&s.home)).unwrap().len() > 1000);
    assert!(gone(&side(&program(&s.home), "old")) && gone(&side(&program(&s.home), "del")));

    // The last one is still closing, and a running program's file does not go.
    for _ in 0..100 {
        if fs::remove_dir_all(&dir).is_ok() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The player chose another folder in the installer: a file from «Загрузки» moves there, and no second Modivi appears.
#[cfg(windows)]
#[test]
fn moving_to_the_one_installed() {
    let (dir, s) = spots("place-move-installed");
    let file = s.downloads.join("Modivi (1).exe");
    let chosen = dir.join("Мои программы/Modivi");
    let there = program(&chosen);
    fs::create_dir_all(&chosen).unwrap();
    fs::copy(std::env::current_exe().unwrap(), &file).unwrap();
    fs::write(&there, "the one installed").unwrap();
    fs::write(chosen.join("notes.txt"), "the player's").unwrap();
    let own = s.menu.join("Modivi.lnk");
    shortcut::make(&own, &there).unwrap();
    let k = look(&file, &s);
    assert_eq!((k.at, &k.home, k.there.as_deref()), (At::Downloads, &chosen, Some("none")));
    let k = look(&there, &s);
    assert_eq!((k.at, k.entry, k.home, k.there), (At::Stays, Entry::Here(own.clone()), chosen.clone(), None));

    move_to(&file, &chosen, |exe| opened(exe, &file)).expect("the new one started");
    let since = std::time::Instant::now();
    while (file.exists() || side(&there, "old").exists() || side(&there, "del").exists()) && since.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(!file.exists() && !s.home.exists());
    assert!(fs::metadata(&there).unwrap().len() > 1000 && chosen.join("notes.txt").exists());
    assert_eq!(fs::read_dir(&chosen).unwrap().count(), 2);
    assert_eq!((named(&s.menu, true).len(), look(&there, &s).entry), (1, Entry::Here(own.clone())));

    // A shortcut to another program, to one that is gone or to one in «Загрузки» tells nothing.
    for to in ["Мои программы/Modivi/notes.txt", "Нет такой/Modivi.exe", "Загрузки/Modivi.exe"] {
        fs::write(s.downloads.join("Modivi.exe"), "a").unwrap();
        let _ = fs::remove_file(s.desktop.join("Modivi.lnk")); // made by the move
        shortcut::make(&own, &dir.join(to)).unwrap();
        assert_eq!(look(&file, &s).home, s.home, "{to}");
    }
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
    assert_eq!(move_to(&file, &s.home, none), Err(t!("place-error-start")));
    assert!(file.exists() && !s.home.exists());

    fs::create_dir_all(&s.home).unwrap();
    fs::write(program(&s.home), "another Modivi").unwrap();
    assert_eq!(move_to(&file, &s.home, none), Err(t!("place-error-start")));
    assert_eq!(fs::read_to_string(program(&s.home)).unwrap(), "another Modivi");
    assert_eq!(fs::read_dir(&s.home).unwrap().count(), 1);

    // One that closes before its first frame.
    fs::copy(std::env::current_exe().unwrap(), &file).unwrap();
    let quits = |exe: &Path| {
        let mut c = Command::new(exe);
        c.arg("--list").stdout(Stdio::null());
        c
    };
    assert_eq!(move_to(&file, &s.home, quits), Err(t!("place-error-start")));
    assert_eq!(fs::read_to_string(program(&s.home)).unwrap(), "another Modivi");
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
