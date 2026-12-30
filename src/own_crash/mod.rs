//! An error inside Modivi itself. The program ends there, so what happened goes to `modivi/crash.txt` first, and the next
//! start says so in one line (`view.rs`). Nothing is sent anywhere: the player sends the report, if they wish.
//!
//! `fell` runs in a program already broken, on whichever thread fell. It takes none of Modivi's locks (that thread may
//! hold one) and works out nothing it can have ready: the texts, the system's version and the folders to hide are made at
//! the start.

pub mod view;

use crate::game::prefs;
use crate::os;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;

/// What `fell` needs, made at the start.
struct Ready {
    file: PathBuf,
    system: String,
    hide: Vec<(Vec<char>, &'static str)>, // folders, and what stands for them in the report
}

static READY: OnceLock<Ready> = OnceLock::new();
/// The system's message about it: before there is a window, and what comes after it when the report is written.
static WORDS: OnceLock<[String; 2]> = OnceLock::new();
/// The graphics card that draws the window, once that is known.
static CARD: OnceLock<String> = OnceLock::new();
/// The window was drawn once.
static DREW: AtomicBool = AtomicBool::new(false);
/// An error of an earlier start is not told of yet: falling again before that would leave the player with a window that
/// only comes and goes.
static UNTOLD: AtomicBool = AtomicBool::new(false);

fn report_path(root: &Path) -> PathBuf {
    prefs::shared(root).join("crash.txt")
}

/// The player's own folders, for `without_folders`, and what a report needs.
pub fn ready(root: &Path) {
    let mut hide = Vec::new();
    for (folder, name) in [(Some(root.to_path_buf()), "<game folder>"), (std::env::home_dir(), "~")] {
        // Not a folder as short as a disk: every path would lose its beginning.
        if let Some(f) = folder.filter(|f| f.is_absolute() && f.components().count() > 2) {
            hide.push((f.to_string_lossy().trim_end_matches(['/', '\\']).chars().collect(), name));
        }
    }
    let _ = READY.set(Ready { file: report_path(root), system: os::version(), hide });
}

/// From here on an error inside Modivi, on any thread, leaves a report.
pub fn watch(root: &Path) {
    ready(root);
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        usual(info); // to the terminal, where there is one
        fell(info);
    }));
}

/// The language is known: the words of the system's message are made ready.
pub fn words() {
    let file = READY.get().map(|r| r.file.display().to_string()).unwrap_or_default();
    let _ = WORDS.set([t!("own_crash-message", url = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues")), t!("own_crash-message-file", file = file)]);
}

pub fn card(name: &str) {
    let _ = CARD.set(name.to_string());
}

/// The first frame was drawn: from now on the next start can tell what happened.
pub fn drawn() {
    DREW.store(true, SeqCst);
    #[cfg(windows)]
    os::direct3d::answer(os::direct3d::FINE);
}

pub fn drew() -> bool {
    DREW.load(SeqCst)
}

/// The hook's part. Once it returns, the program ends (`panic = "abort"`).
fn fell(info: &PanicHookInfo) {
    static FIRST: AtomicBool = AtomicBool::new(true);
    static TOLD: AtomicBool = AtomicBool::new(false);
    if !FIRST.swap(false, SeqCst) {
        // Two threads fell: the end of this one would take the program from under the first, still telling.
        while !TOLD.load(SeqCst) {
            std::thread::sleep(Duration::from_millis(20));
        }
        return;
    }
    if let Some(ready) = READY.get() {
        let thread = std::thread::current();
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        let what = info.payload_as_str().unwrap_or("(no words)");
        let text = report(ready, &place, thread.name().unwrap_or("unnamed"), what, CARD.get().map(String::as_str), crate::time::now());
        if let Some(folder) = ready.file.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        let written = prefs::write_whole(&ready.file, text.as_bytes()).is_ok();
        if (!drew() || UNTOLD.load(SeqCst)) && !crate::net::update::waited_for() {
            let mut message = String::new();
            if let Some([words, file]) = WORDS.get() {
                message = if written { format!("{words}\n\n{file}\n\n") } else { format!("{words}\n\n") };
            }
            os::message("Modivi", &(message + &hidden(what, &ready.hide)));
        }
        #[cfg(windows)]
        os::direct3d::answer(os::direct3d::FINE); // told, or on its way to be: nothing is left to the one that waits
    }
    TOLD.store(true, SeqCst);
}

/// The report's text: for whoever mends Modivi, so in English, as a crash report of the game is.
fn report(ready: &Ready, place: &str, thread: &str, what: &str, card: Option<&str>, now: u64) -> String {
    let [y, mo, d, h, mi, s] = crate::time::civil(now as i64);
    let lines = [
        format!("Modivi {} closed because of an error inside it.", env!("CARGO_PKG_VERSION")),
        String::new(),
        format!("Time: {y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02} UTC"),
        format!("System: {}, {}", ready.system, std::env::consts::ARCH),
        format!("Graphics card: {}", card.filter(|c| !c.is_empty()).unwrap_or("not known yet")),
        format!("Window: {}{}", if drew() { "open" } else { "not open yet" }, if os::through_direct3d() { ", through Direct3D (OpenGL did not start)" } else { "" }),
        format!("Place: {place} (thread: {thread})"),
        format!("Error: {what}"),
        String::new(),
    ];
    // Every line ends as Notepad of any Windows shows it.
    hidden(&lines.join("\n"), &ready.hide).lines().map(|l| format!("{}\r\n", l.trim_end_matches('\r'))).collect()
}

/// A text for a report without the player's own folders, as in the report of a fall.
pub fn without_folders(text: &str) -> String {
    hidden(text, READY.get().map_or(&[], |r| &r.hide))
}

/// The text without the player's own folders: a path tells the name of their account. Found however they are written: in
/// any case, with either slash, with doubled ones (as Rust prints a path in an error).
fn hidden(text: &str, hide: &[(Vec<char>, &'static str)]) -> String {
    let text: Vec<char> = text.chars().collect();
    let slash = |c: char| c == '/' || c == '\\';
    let same = |a: char, b: char| a == b || (slash(a) && slash(b)) || a.to_lowercase().eq(b.to_lowercase());
    // How far `folder` reaches from `at` on, if it stands there whole.
    let reach = |folder: &[char], at: usize| -> Option<usize> {
        let mut k = at;
        for &c in folder {
            same(*text.get(k)?, c).then_some(())?;
            k += 1;
            if slash(c) && text.get(k).is_some_and(|&c| slash(c)) && k > at + 1 {
                k += 1;
            }
        }
        text.get(k).is_none_or(|c| !c.is_alphanumeric()).then_some(k)
    };
    // Someone else's account, or this one's by its short name (`VASILI~1`): the folder after `Users` or `home`.
    let account = |at: usize| -> Option<usize> {
        let start = ["/users/", "/home/"].iter().find_map(|u| {
            let mut k = at;
            for c in u.chars() {
                same(*text.get(k)?, c).then_some(())?;
                k += 1;
                if slash(c) && text.get(k).is_some_and(|&c| slash(c)) {
                    k += 1;
                }
            }
            Some(k)
        })?;
        let name = text[start..].iter().take_while(|&&c| !slash(c) && !"\"'`:*?<>|\n".contains(c)).count();
        (name > 0).then_some(start + name)
    };
    let mut out = String::new();
    let mut at = 0;
    while at < text.len() {
        if let Some((end, name)) = hide.iter().find_map(|(folder, name)| Some((reach(folder, at)?, *name))) {
            out.push_str(name);
            at = end;
        } else if let Some(end) = account(at) {
            // The disk before it goes too.
            let mut before = out.chars().rev();
            if before.next() == Some(':') && before.next().is_some_and(|c| c.is_ascii_alphabetic()) && before.next().is_none_or(|c| !c.is_alphanumeric()) {
                out.truncate(out.len() - 2);
            }
            out.push('~');
            at = end;
        } else {
            out.push(text[at]);
            at += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(file: PathBuf, folders: &[(&str, &'static str)]) -> Ready {
        Ready { file, system: "Windows 11 (26300)".into(), hide: folders.iter().map(|(f, n)| (f.chars().collect(), *n)).collect() }
    }

    #[test]
    fn a_report_names_the_place_and_no_one() {
        let r = ready("crash.txt".into(), &[(r"D:\Игры Васи\.minecraft", "<game folder>"), (r"C:\Users\Вася", "~")]);
        let text = report(&r, r"src\world\map.rs:120:5", "main", r#"no such file: "C:\\Users\\Вася\\Downloads\\a.jar""#, Some("Intel(R) Arc(TM)"), 1_798_000_000);
        for line in ["Time: 2026-12-23 04:26:40 UTC\r\n", "System: Windows 11 (26300), ", "Graphics card: Intel(R) Arc(TM)\r\n", "Place: src\\world\\map.rs:120:5 (thread: main)\r\n", "Error: no such file: \"~\\\\Downloads\\\\a.jar\"\r\n"] {
            assert!(text.contains(line), "{line:?} in\n{text}");
        }
        assert!(text.starts_with(concat!("Modivi ", env!("CARGO_PKG_VERSION"))) && !text.contains("Вася"));
    }

    #[test]
    fn folders_are_hidden_however_written() {
        let hide = ready(PathBuf::new(), &[(r"D:\Игры Васи\.minecraft", "<game folder>"), (r"C:\Users\Вася", "~"), ("/home/vasya", "~")]).hide;
        for (text, clean) in [
            (r"at C:\Users\Вася\AppData", r"at ~\AppData"),
            (r"at c:/users/вася/AppData", "at ~/AppData"),
            (r#"Os("C:\\Users\\Вася")"#, r#"Os("~")"#),
            (r"D:\Игры Васи\.minecraft\mods\a.jar", r"<game folder>\mods\a.jar"),
            (r"d:\\игры васи\\.minecraft\\mods", r"<game folder>\\mods"),
            // Another account, and this one's short name.
            (r"C:\Users\ВасяПетров\a.txt", r"~\a.txt"),
            (r"\\?\C:\Users\VASILI~1\AppData\Local\Temp", r"\\?\~\AppData\Local\Temp"),
            ("open /Users/vasya/Library: denied", "open ~/Library: denied"),
            ("/home/vasya/.minecraft", "~/.minecraft"),
            // Nothing personal in it: as it was.
            (r"src\world\map.rs:120:5: index 7", r"src\world\map.rs:120:5: index 7"),
            ("called `Option::unwrap()` on a `None` value", "called `Option::unwrap()` on a `None` value"),
        ] {
            assert_eq!(hidden(text, &hide), clean);
        }
    }

    /// The report as a program that really falls leaves it, whichever thread it is and whatever that one holds: this test
    /// runs itself again as such a program.
    #[test]
    fn a_fall_leaves_its_report() {
        const HOW: &str = "MODIVI_TEST_FALL";
        let me = "own_crash::tests::a_fall_leaves_its_report";
        if let Some(dir) = std::env::var_os(HOW) {
            let root = PathBuf::from(dir);
            watch(&root);
            words();
            drawn(); // no message of the system: the test must not show anything
            let secret = root.join("mods").join("secret.jar");
            let _ = std::thread::Builder::new().name("reader".into()).spawn(move || {
                let _held = crate::i18n::hold_for_test(); // as if it fell in the middle of a change of the language
                panic!("cannot read {}", secret.display());
            }).map(std::thread::JoinHandle::join);
            return;
        }
        let root = crate::testkit::temp("own-crash");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.args([me, "--exact", "--nocapture"]).env(HOW, &root).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        let mut child = child.spawn().unwrap();
        let since = std::time::Instant::now();
        while child.try_wait().unwrap().is_none() {
            assert!(since.elapsed() < Duration::from_secs(60), "it hangs: {:?}", child.kill());
            std::thread::sleep(Duration::from_millis(20));
        }
        let text = std::fs::read_to_string(report_path(&root)).unwrap();
        let end = format!("<game folder>{0}mods{0}secret.jar", std::path::MAIN_SEPARATOR);
        assert!(text.contains("(thread: reader)") && text.contains(&format!("Error: cannot read {end}")), "{text}");
        assert!(text.contains("mod.rs:") && text.contains(&os::version()), "{text}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
