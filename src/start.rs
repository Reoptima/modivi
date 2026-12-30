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
    pub mcp: bool,             // `--mcp`: answers to an AI app through stdin and stdout, no window (`mcp`)
    pub desktop: bool,         // it was asked for a shortcut on the desktop too
    pub moved: Option<PathBuf>, // this program was copied from that file and opened here (`place::move_to`)
    pub again: bool,           // the window did not open with the graphics card chosen: opened once more, without it
    pub direct3d: bool,        // nor did it with OpenGL: opened once more, through Direct3D (`through_direct3d`)
}

/// Marks of a Modivi opened by another one whose window did not open. They are for that one start alone: whatever opens
/// Modivi after it begins with OpenGL.
const AGAIN: &str = "--again";
const DIRECT3D: &str = "--direct3d";

impl Given {
    pub fn read(args: impl Iterator<Item = OsString>) -> Given {
        let mut given = Given::default();
        for a in args {
            let path = PathBuf::from(&a);
            match a.to_str() {
                Some("--check") => given.check = true,
                Some("--mcp") => given.mcp = true,
                Some(flag) if flag.starts_with(MOVED) => given.moved = Some(flag[MOVED.len()..].into()),
                Some(DESKTOP) => given.desktop = true,
                Some(AGAIN) => given.again = true,
                Some(DIRECT3D) => given.direct3d = true,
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
    std::env::args_os().skip(1).filter(|a| !Path::new(a).is_file() && a != DESKTOP && a != AGAIN && a != DIRECT3D && !a.to_string_lossy().starts_with(MOVED))
}

// ---------- one window to a game folder ----------

/// The file of Modivi's folder this window holds while it is open: two windows would each write the settings and the
/// history without the other's changes. The system lets go of it with the program, also when that falls. It says whose
/// the folder is: the number of the window's program, or `LENT`.
static HELD: Mutex<Option<os::Held>> = Mutex::new(None);
/// Not a window's: an AI app's Modivi changes the game (`turn`).
const LENT: &str = "ai";

fn hold_path(root: &Path) -> PathBuf {
    prefs::home(root).join("open.lock")
}

/// Holds the folder until what this gives is dropped, and writes there whose it is. None: another one has it. Nothing in
/// it: it cannot be told.
fn hold(root: &Path, whose: &str) -> Option<Option<os::Held>> {
    use std::io::Write;
    let _ = std::fs::create_dir_all(prefs::home(root));
    let Ok(got) = os::hold(&hold_path(root)) else { return Some(None) };
    let mut file = got?;
    let _ = file.0.set_len(0).and_then(|()| file.0.write_all(whose.as_bytes()));
    Some(Some(file))
}

/// Holds the folder for this window. None: another one has it. Where it cannot be told, true: Modivi just opens.
fn take(root: &Path) -> Option<()> {
    // Whose window it is: the next start brings that one forward (`show`).
    if let Some(file) = hold(root, &std::process::id().to_string())? {
        *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some(file);
    }
    Some(())
}

/// Whose turn it is to change the player's files.
pub enum Turn {
    Mine(Option<os::Held>), // until it is dropped
    Window, // Modivi is open: its window makes all changes
    Busy,   // another AI app's Modivi is at it, and did not finish in time
}

/// The folder for one change that an AI app's Modivi makes, with no window (`mcp::deeds`): it holds it as a window does.
/// Another one that does the same is waited for, as long as `most`.
pub fn turn(root: &Path, most: Duration) -> Turn {
    let since = Instant::now();
    loop {
        if let Some(held) = hold(root, LENT) {
            return Turn::Mine(held);
        }
        if window(root).is_some() {
            return Turn::Window;
        }
        if since.elapsed() > most {
            return Turn::Busy;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// The number of the program whose window holds the folder, or held it last. None: an AI app's Modivi did.
fn window(root: &Path) -> Option<u32> {
    std::fs::read_to_string(hold_path(root)).ok()?.parse().ok()
}

/// Whether this is the only window for the folder. If not, the one already open was brought forward, and this one is to
/// close. One that is only opening or closing is waited for, and so is a change an AI app makes; one that neither shows
/// nor goes away does not keep the player out for ever. `files`, given to this one, the player is asked to drag into
/// that window.
pub fn only(root: &Path, files: &[PathBuf]) -> bool {
    let since = Instant::now();
    let mut told = false;
    while take(root).is_none() {
        if show(root) {
            if !files.is_empty() {
                os::message("Modivi", &t!("start-file-open"));
            }
            return false;
        }
        let lent = std::fs::read_to_string(hold_path(root)).is_ok_and(|whose| whose == LENT);
        if since.elapsed() > Duration::from_secs(if lent { 300 } else { 10 }) {
            break;
        }
        // Most changes are over before anyone would read this.
        if lent && since.elapsed() > Duration::from_secs(3) && !std::mem::replace(&mut told, true) {
            std::thread::spawn(|| os::message("Modivi", &t!("start-ai-waits")));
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
    window(root).is_some_and(os::bring_forward)
}

/// Tells the window that holds the folder that an AI app asks it for something (`mcp::ask`). Until then nothing of it
/// wakes for that.
#[cfg(windows)]
pub fn ring(root: &Path) {
    if let Some(bell) = window(root).and_then(os::Bell::of) {
        bell.ring();
    }
}

#[cfg(unix)]
pub fn ring(root: &Path) {
    use std::io::Write;
    if let Some(mut door) = knock(root) {
        let _ = door.write_all(ASKS);
    }
}

/// What is said at the door by `ring`; a second start says nothing.
#[cfg(unix)]
const ASKS: &[u8] = b"?";

/// Elsewhere a program cannot move another one's window: it asks that one to come forward itself (`listen`).
#[cfg(unix)]
fn show(root: &Path) -> bool {
    knock(root).is_some()
}

/// At the door, if a window holds the folder. That somebody answers is not enough: a window that has let go of it (`let_go`)
/// does so until it closes, while an AI app's Modivi may hold the folder.
#[cfg(unix)]
fn knock(root: &Path) -> Option<std::os::unix::net::UnixStream> {
    window(root)?;
    std::os::unix::net::UnixStream::connect(door(root)).ok()
}

#[cfg(unix)]
fn door(root: &Path) -> PathBuf {
    prefs::home(root).join("open.sock")
}

/// `come` whenever a second start asks this window to come forward, `asked` whenever an AI app left a request (`ring`).
/// Nothing but the call itself goes from one to the other.
#[cfg(unix)]
pub fn listen(root: &Path, come: impl Fn() + Send + 'static, asked: impl Fn() + Send + 'static) {
    use std::io::Read;
    let holds = || HELD.lock().unwrap_or_else(|e| e.into_inner()).is_some();
    if !holds() {
        return; // the door is that of the window that holds the folder
    }
    let _ = std::fs::remove_file(door(root)); // left by one that fell
    if let Ok(calls) = std::os::unix::net::UnixListener::bind(door(root)) {
        std::thread::spawn(move || calls.incoming().flatten().for_each(|mut call| {
            let _ = call.set_read_timeout(Some(Duration::from_secs(1)));
            match call.read(&mut [0]) {
                // The next window has the folder and is not at the door yet: it looks for what was left once it opens.
                Ok(1..) if !holds() => {}
                Ok(1..) => asked(),
                _ => come(),
            }
        }));
    }
}

/// Windows brings a window forward itself (`show`). An AI app's request is listened for only where the player lets AI
/// apps in: once that is turned on, this is to be called again.
#[cfg(windows)]
pub fn listen(root: &Path, _come: impl Fn() + Send + 'static, asked: impl Fn() + Send + 'static) {
    if prefs::setting(root, prefs::AI_TOOLS) == true
        && let Some(bell) = os::Bell::of(std::process::id()) {
        std::thread::spawn(move || while bell.wait() { asked() });
    }
}

// ---------- the window did not open ----------

/// `eframe` could not open the window (no OpenGL it can use, no screen). A graphics card chosen in Modivi may be why: the
/// choice goes, and Modivi opens once more without it. Then, on Windows, once more through Direct3D. If that is not to be
/// either, the system's own message says what to do (`no_window`).
pub fn no_window(root: &Path, error: &eframe::Error, card_asked: bool) {
    // Without the page of settings glutin tried: its words and its reason are around that.
    let all = error.to_string();
    let words = match (all.split_once(" { "), all.rsplit_once('}')) {
        (Some((what, _)), Some((_, why))) => format!("{what}{why}"),
        _ => all,
    };
    if own_crash::drew() {
        return; // it was open
    }
    #[cfg(windows)]
    if os::through_direct3d() {
        return os::direct3d::answer(&format!("the window did not open, {}", words.replace('\n', " ")));
    }
    if card_asked {
        prefs::card_failed(root);
        os::card_asked(); // or the new one would ask for it all the same
    }
    // The one before an update waits for this very process, which has to stay (`through_direct3d` does).
    if card_asked && !crate::net::update::waited_for() {
        let_go();
        if once_more(AGAIN).and_then(|mut new| new.spawn()).is_ok() {
            return;
        }
    }
    #[cfg(windows)]
    let direct3d = match through_direct3d() {
        Ok(()) => return,
        Err(why) => why,
    };
    if crate::net::update::waited_for() {
        return; // the Modivi before an update is waiting, and will say so itself (`update::restart`)
    }
    #[cfg(windows)]
    {
        hold_again(root); // while the message is there, one more start only brings it forward
        crate::no_window::tell(&words, &direct3d);
    }
    #[cfg(not(windows))]
    crate::no_window::tell(&words);
}

/// Modivi once more, with all that this one was given: without a window nothing of it was taken in.
fn once_more(mark: &str) -> std::io::Result<std::process::Command> {
    let mut new = std::process::Command::new(std::env::current_exe()?);
    new.args(std::env::args_os().skip(1)).arg(mark);
    Ok(new)
}

/// Opens Modivi once more, through Direct3D (`os::direct3d`), and waits till its window is drawn. Err: why it did not open.
/// The new one says that through its output, so one that falls without a word is noticed too.
#[cfg(windows)]
fn through_direct3d() -> Result<(), String> {
    use std::io::BufRead;
    let_go();
    let not_started = |e: std::io::Error| format!("Modivi did not start again, {}", os::direct3d::number(&e));
    let mut new = once_more(DIRECT3D).and_then(|mut new| new.stdout(std::process::Stdio::piped()).spawn()).map_err(not_started)?;
    os::let_forward(new.id());
    let mut said = String::new();
    if let Some(out) = new.stdout.take() {
        let _ = std::io::BufReader::new(out).read_line(&mut said);
    }
    match said.trim_end() {
        os::direct3d::FINE => {
            // An update's old program waits for the window too, but knows only this one: it would take this one's end for a
            // failure, until the new one has let that program go.
            while crate::net::update::waited_for() && matches!(new.try_wait(), Ok(None)) {
                std::thread::sleep(Duration::from_millis(100));
            }
            Ok(())
        }
        "" => match new.wait() {
            Ok(code) if !code.success() => Err(format!("it closed by itself, {code}")),
            _ => Ok(()), // another window for this folder was there already
        },
        why => {
            let _ = new.wait();
            Err(why.into())
        }
    }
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
        assert_eq!(read(&["--mcp".as_ref(), dir.as_ref()]), Given { root: Some(dir.clone()), mcp: true, ..Default::default() });
        assert_eq!(read(&["-psn_0_12345".as_ref(), "--new-flag".as_ref()]), Given::default());
        let moved = format!("{MOVED}{}", pack.display());
        assert_eq!(read(&[AGAIN.as_ref(), dir.as_ref()]), Given { root: Some(dir.clone()), again: true, ..Default::default() });
        assert_eq!(read(&[pack.as_ref(), DIRECT3D.as_ref()]), Given { files: vec![pack.clone()], direct3d: true, ..Default::default() });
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
        let told = {
            let (tell, told) = std::sync::mpsc::channel();
            assert!(!show(&root), "nobody answers yet");
            let asks = tell.clone();
            listen(&root, move || tell.send("come").unwrap(), move || asks.send("asks").unwrap());
            assert!(show(&root) && told.recv_timeout(Duration::from_secs(5)) == Ok("come"), "asked to come forward");
            ring(&root);
            assert_eq!(told.recv_timeout(Duration::from_secs(5)), Ok("asks"));
            told
        };
        #[cfg(windows)]
        {
            let (tell, told) = std::sync::mpsc::channel();
            listen(&root, || {}, || panic!("AI apps are off: nobody listens"));
            ring(&root);
            prefs::save_setting(&root, prefs::AI_TOOLS, true.into());
            listen(&root, || {}, move || tell.send(()).unwrap());
            assert!(told.recv_timeout(Duration::from_millis(300)).is_err(), "it sleeps until it is asked");
            // The windows of other tests listen in this same process, and each ring wakes one of them all.
            let heard = (0..100).any(|_| {
                ring(&root);
                told.recv_timeout(Duration::from_millis(100)).is_ok()
            });
            assert!(heard);
        }
        // An AI app's Modivi does not change the game beside a window.
        assert!(matches!(turn(&root, Duration::ZERO), Turn::Window));
        // What a program another test starts at this very moment has: a copy of the open file.
        #[cfg(unix)]
        let _copy = HELD.lock().unwrap().as_ref().unwrap().0.try_clone().unwrap();
        let_go();
        assert!(matches!(os::hold(&path), Ok(Some(_))), "free again");
        // With no window it holds the folder itself: another such one waits, and so does a window that is opened.
        let Turn::Mine(mine) = turn(&root, Duration::ZERO) else { panic!("free") };
        assert!(mine.is_some() && matches!(turn(&root, Duration::from_millis(300)), Turn::Busy));
        assert!(take(&root).is_none() && !show(&root));
        // The window that has let go is still at the door: it is asked for nothing.
        #[cfg(unix)]
        let nothing = || {
            ring(&root);
            told.recv_timeout(Duration::from_millis(300)).is_err()
        };
        #[cfg(unix)]
        assert!(nothing(), "an AI app's Modivi has the folder");
        let done = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            drop(mine);
        });
        assert!(only(&root, &[]) && done.is_finished(), "opened after the change");
        let_go();
        #[cfg(unix)]
        {
            let _next = hold(&root, "1").unwrap();
            assert!(nothing(), "the next window has it");
        }
        // Where nothing can be held, Modivi just opens.
        let blocked = other.join("modivi");
        std::fs::write(&blocked, b"a file where the folder should be").unwrap();
        assert!(only(&other, &[]));
        for dir in [root, other] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
