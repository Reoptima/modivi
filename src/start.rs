//! How Modivi starts: what it was given in the command line, one window to a game folder, and what the player is told when
//! the window does not open.

use crate::game::prefs;
use crate::place::{DESKTOP, MOVED};
use crate::{os, own_crash};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// What the command line gave.
#[derive(Debug, Default, PartialEq)]
pub struct Given {
    pub root: Option<PathBuf>, // the game's folder; none: the official launcher's
    pub files: Vec<PathBuf>,   // dropped onto Modivi's icon, or opened with Modivi
    pub check: bool,           // `--check`: the checks as text, no window
    pub desktop: bool,         // it was asked for a shortcut on the desktop too
    pub moved: Option<PathBuf>, // this program was copied from that file and opened here (`place::move_to`)
}

impl Given {
    pub fn read(args: impl Iterator<Item = OsString>) -> Given {
        let mut given = Given::default();
        for a in args {
            let path = PathBuf::from(&a);
            match a.to_str() {
                Some("--check") => given.check = true,
                Some(flag) if flag.starts_with(MOVED) => given.moved = Some(flag[MOVED.len()..].into()),
                Some(DESKTOP) => given.desktop = true,
                // "-psn_0_…": what macOS may add to a program opened from the Finder.
                Some(flag) if flag.starts_with("--") || flag.starts_with("-psn_") => {}
                _ if path.is_file() => given.files.push(std::path::absolute(&path).unwrap_or(path)),
                _ => given.root = given.root.or(Some(path)),
            }
        }
        given
    }
}

/// The command line for Modivi opened anew (after an update, from the settings): the same game folder, without the files,
/// which this one has taken in already, and without the move, which is done.
pub fn same_again() -> impl Iterator<Item = OsString> {
    std::env::args_os().skip(1).filter(|a| !Path::new(a).is_file() && a != DESKTOP && !a.to_string_lossy().starts_with(MOVED))
}

// ---------- one window to a game folder ----------

/// The file of Modivi's folder this window holds while it is open: two windows would each write the settings and the
/// history without the other's changes. The system lets go of it with the program, also when that falls.
static HELD: Mutex<Option<os::Held>> = Mutex::new(None);

fn hold_path(root: &Path) -> PathBuf {
    prefs::home(root).join("open.lock")
}

/// Holds the folder for this window. None: another window has it. Where it cannot be told, true: Modivi just opens.
fn take(root: &Path) -> Option<()> {
    use std::io::Write;
    let path = hold_path(root);
    let _ = std::fs::create_dir_all(prefs::home(root));
    if let Ok(got) = os::hold(&path) {
        let mut file = got?;
        // Whose window it is: the next start brings that one forward (`show`).
        let _ = file.0.set_len(0).and_then(|()| file.0.write_all(std::process::id().to_string().as_bytes()));
        *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some(file);
    }
    Some(())
}

/// Whether this is the only window for the folder. If not, the one already open was brought forward, and this one is to
/// close. One that is only opening or closing is waited for; one that neither shows nor goes away does not keep the
/// player out for ever. `files`, given to this one, the player is asked to drag into that window.
pub fn only(root: &Path, files: &[PathBuf]) -> bool {
    let since = Instant::now();
    while take(root).is_none() {
        if show(root) {
            if !files.is_empty() {
                os::message("Modivi", &t!("start-file-open"));
            }
            return false;
        }
        if since.elapsed() > Duration::from_secs(10) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    true
}

/// Lets go of the folder for the Modivi this one is about to start: it opens while this one still runs.
pub fn let_go() {
    HELD.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// That Modivi did not start: the folder is this window's again.
pub fn hold_again(root: &Path) {
    let _ = take(root);
}

/// Brings the window that holds the folder in front of the others; false: there is none to be seen (yet).
#[cfg(windows)]
fn show(root: &Path) -> bool {
    std::fs::read_to_string(hold_path(root)).ok().and_then(|pid| pid.parse().ok()).is_some_and(os::bring_forward)
}

/// Elsewhere a program cannot move another one's window: it asks that one to come forward itself (`listen`).
#[cfg(unix)]
fn show(root: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(door(root)).is_ok()
}

#[cfg(unix)]
fn door(root: &Path) -> PathBuf {
    prefs::home(root).join("open.sock")
}

/// Comes forward whenever a second start asks for it. Nothing but the call itself goes from one to the other.
#[cfg(unix)]
pub fn listen(root: &Path, come: impl Fn() + Send + 'static) {
    if HELD.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
        return; // the door is that of the window that holds the folder
    }
    let _ = std::fs::remove_file(door(root)); // left by one that fell
    if let Ok(calls) = std::os::unix::net::UnixListener::bind(door(root)) {
        std::thread::spawn(move || calls.incoming().flatten().for_each(|_| come()));
    }
}

#[cfg(windows)]
pub fn listen(_root: &Path, _come: impl Fn() + Send + 'static) {}

// ---------- the window did not open ----------

/// `eframe` could not open the window (no OpenGL it can use, no screen). A graphics card chosen in Modivi may be why: the
/// choice goes, and Modivi opens once more without it. Else the system's own message says what to do.
pub fn no_window(root: &Path, error: &eframe::Error, card_asked: bool) {
    if own_crash::drew() || crate::net::update::waited_for() {
        return; // it was open; or the Modivi before an update is waiting, and will say so itself (`update::restart`)
    }
    if card_asked {
        prefs::card_failed(root);
        os::card_asked(); // or the new one would ask for it all the same
        let_go();
        if std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args(same_again()).spawn()).is_ok() {
            return;
        }
    }
    // Without the page of settings glutin tried: its words and its reason are around that.
    let all = error.to_string();
    let words = match (all.split_once(" { "), all.rsplit_once('}')) {
        (Some((what, _)), Some((_, why))) => format!("{what}{why}"),
        _ => all,
    };
    os::message(&t!("start-no-window"), &t!("start-no-window-text", error = words));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_command_line_gives() {
        let dir = crate::testkit::temp("start-given");
        let pack = dir.join("Мир друга.mrpack");
        std::fs::write(&pack, b"x").unwrap();
        let read = |args: &[&std::ffi::OsStr]| Given::read(args.iter().map(OsString::from));
        assert_eq!(read(&[]), Given::default());
        // A file is taken in, whatever it is; the game's folder stays the usual one.
        assert_eq!(read(&[pack.as_ref()]), Given { files: vec![pack.clone()], ..Default::default() });
        assert_eq!(read(&[dir.as_ref(), pack.as_ref()]), Given { root: Some(dir.clone()), files: vec![pack.clone()], ..Default::default() });
        assert_eq!(read(&["--check".as_ref(), dir.as_ref()]), Given { root: Some(dir.clone()), files: vec![], check: true, ..Default::default() });
        assert_eq!(read(&["-psn_0_12345".as_ref(), "--new-flag".as_ref()]), Given::default());
        let moved = format!("{MOVED}{}", pack.display());
        assert_eq!(read(&[moved.as_ref(), DESKTOP.as_ref()]), Given { moved: Some(pack.clone()), desktop: true, ..Default::default() }, "not a file to take in");
        // A folder not there yet is a game folder, as before.
        assert_eq!(read(&[dir.join("later").as_ref()]).root, Some(dir.join("later")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The folder is held by one at a time, can be read and copied meanwhile, and is free again once let go. Another
    /// folder is another window's.
    #[test]
    fn one_window_to_a_folder() {
        let (root, other) = (crate::testkit::temp("start-one"), crate::testkit::temp("start-other"));
        assert!(take(&root).is_some());
        let path = hold_path(&root);
        assert!(matches!(os::hold(&path), Ok(None)), "held by this one");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), std::process::id().to_string(), "read by the next one");
        std::fs::copy(&path, root.join("copy")).unwrap();
        assert!(os::hold(&hold_path(&other)).is_err(), "no Modivi's folder there: it cannot be told");
        #[cfg(unix)]
        {
            let (tell, told) = std::sync::mpsc::channel();
            assert!(!show(&root), "nobody answers yet");
            listen(&root, move || tell.send(()).unwrap());
            assert!(show(&root) && told.recv_timeout(Duration::from_secs(5)).is_ok(), "asked to come forward");
        }
        // What a program another test starts at this very moment has: a copy of the open file.
        #[cfg(unix)]
        let _copy = HELD.lock().unwrap().as_ref().unwrap().0.try_clone().unwrap();
        let_go();
        assert!(matches!(os::hold(&path), Ok(Some(_))), "free again");
        // Where nothing can be held, Modivi just opens.
        let blocked = other.join("modivi");
        std::fs::write(&blocked, b"a file where the folder should be").unwrap();
        assert!(only(&other, &[]));
        for dir in [root, other] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
