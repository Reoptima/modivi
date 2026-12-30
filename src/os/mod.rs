//! Everything Modivi asks of the operating system itself, and the only place with `unsafe`: each block says why it
//! is sound (`// SAFETY:`). What Windows, Linux and macOS do their own way stands together here, one function each.

use std::path::{Path, PathBuf};

/// This system, as the window's texts choose their words by it (`{ $os -> [windows] … [macos] … *[other] … }`).
pub const NAME: &str = if cfg!(windows) {
    "windows"
} else if cfg!(target_os = "macos") {
    "macos"
} else {
    "linux"
};

/// A path as Windows' own functions take it: ending with a zero, and one near their limit of 260 characters in the form
/// that has none (`std` does the same for its calls). A game folder of another launcher may well be that deep.
#[cfg(windows)]
fn wide(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let raw: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    if raw.len() < 248 || path.as_os_str().as_encoded_bytes().starts_with(br"\\?\") {
        return raw;
    }
    let Ok(full) = std::path::absolute(path) else { return raw };
    let full: Vec<u16> = full.as_os_str().encode_wide().chain([0]).collect();
    let share = full.starts_with(&[92, 92]); // \\computer\folder
    let (start, rest) = if share { (r"\\?\UNC\", &full[2..]) } else { (r"\\?\", &full[..]) };
    start.encode_utf16().chain(rest.iter().copied()).collect()
}

// ---------- folders and pages ----------

/// Opens a folder, a file or a web page the way the system does.
pub fn open(target: impl AsRef<std::ffi::OsStr>) {
    // Explorer reads its own marks in a command line (`=`, `,`): an address with values in it would open a folder.
    #[cfg(windows)]
    if target.as_ref().to_str().is_some_and(|t| t.contains("://")) {
        return browse(target.as_ref());
    }
    let cmd = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(cmd).arg(target).spawn();
}

/// Opens a web page in the player's browser, or another link in the app for its kind.
#[cfg(windows)]
fn browse(url: &std::ffi::OsStr) {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "shell32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn ShellExecuteW(window: isize, verb: *const u16, file: *const u16, args: *const u16, dir: *const u16, show: i32) -> isize;
    }
    const SW_SHOWNORMAL: i32 = 1;
    let (verb, url): (Vec<u16>, Vec<u16>) = ("open".encode_utf16().chain([0]).collect(), url.encode_wide().chain([0]).collect());
    // SAFETY: two strings that end with a zero and live through the call; no window, arguments or folder are given.
    unsafe { ShellExecuteW(0, verb.as_ptr(), url.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
}

/// Opens the folder with the file selected in it.
#[cfg(windows)]
pub fn reveal(path: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
}

#[cfg(target_os = "macos")]
pub fn reveal(path: &Path) {
    let _ = std::process::Command::new("open").arg("-R").arg(path).spawn();
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn reveal(path: &Path) {
    open(path.parent().unwrap_or(path));
}

/// The folder the system downloads into: what Modivi exports goes there, and the window for picking a file opens in
/// it. Windows: where the player keeps it (it can be moved to another disk); Linux: as the desktop names it in its
/// own language (`~/.config/user-dirs.dirs`, "~/Загрузки" in Russian); macOS: "Downloads" in every language (only
/// shown translated).
pub fn downloads() -> PathBuf {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default();
    #[cfg(windows)]
    {
        if let Some(dir) = known_downloads() {
            return dir;
        }
    }
    #[cfg(target_os = "linux")]
    {
        let config = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
        if let Some(dir) = std::fs::read_to_string(config.join("user-dirs.dirs")).ok().and_then(|t| user_dir(&t, "XDG_DOWNLOAD_DIR", &home)) {
            return dir;
        }
    }
    home.join("Downloads")
}

/// The player's own folders, which are never taken away whole (a game folder of its own set to one of them): the home
/// folder, the Desktop, Documents and Downloads, wherever they were moved.
pub fn user_folders() -> Vec<PathBuf> {
    let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_default();
    let mut out = vec![home.join("Desktop"), home.join("Documents"), downloads()];
    #[cfg(windows)]
    {
        const DOCUMENTS: [u32; 4] = [0xFDD39AD0, 0x238F_46AF, 0xADB46C85, 0x480369C7];
        out.extend([DESKTOP, DOCUMENTS].iter().filter_map(known_folder));
    }
    out.push(home);
    out.retain(|d| !d.as_os_str().is_empty());
    out
}

#[cfg(windows)]
const DESKTOP: [u32; 4] = [0xB4BFCC3A, 0xDB2C_424C, 0xB0297FE9, 0x9A87C641];

/// The player's desktop on Windows, wherever it was moved (OneDrive keeps it in its own folder).
#[cfg(windows)]
pub fn desktop() -> Option<PathBuf> {
    known_folder(&DESKTOP)
}
#[cfg(not(windows))]
pub fn desktop() -> Option<PathBuf> {
    None
}

/// The player's own Start menu (FOLDERID_Programs), and the folder for programs of this player alone
/// (FOLDERID_UserProgramFiles), which is not there until the first of them is.
#[cfg(windows)]
pub fn start_menu() -> Option<PathBuf> {
    known_folder(&[0xA77F5D77, 0x2E2B_44C3, 0xA6A2ABA6, 0x01054A51])
}
#[cfg(windows)]
pub fn user_programs() -> Option<PathBuf> {
    known_folder(&[0x5CD7AEE2, 0x2219_4A67, 0xB85D6C9C, 0xE15660CB])
}
#[cfg(not(windows))]
pub fn start_menu() -> Option<PathBuf> {
    None
}
#[cfg(not(windows))]
pub fn user_programs() -> Option<PathBuf> {
    None
}

/// Windows' own Downloads folder (FOLDERID_Downloads), wherever it was moved.
#[cfg(windows)]
fn known_downloads() -> Option<PathBuf> {
    known_folder(&[0x374DE290, 0x123F_4565, 0x9164_39C4, 0x925E_467B])
}

/// A known folder of Windows by its id (a GUID as four words: Data1, Data2-Data3, Data4 split in two), wherever it was
/// moved.
#[cfg(windows)]
fn known_folder(id: &[u32; 4]) -> Option<PathBuf> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;
    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    #[link(name = "shell32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: *mut c_void, path: *mut *mut u16) -> i32;
    }
    #[link(name = "ole32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CoTaskMemFree(p: *mut c_void);
    }
    let [a, bc, d, e] = *id;
    let (d, e) = (d.to_be_bytes(), e.to_be_bytes());
    let guid = Guid(a, (bc >> 16) as u16, bc as u16, [d[0], d[1], d[2], d[3], e[0], e[1], e[2], e[3]]);
    let mut path: *mut u16 = std::ptr::null_mut();
    // SAFETY: a known folder's id and a place for the answer. The answer is a string ending in 0, read up to it; it is
    // freed with CoTaskMemFree, as the call asks, even when the call failed (then it is null, which is allowed).
    unsafe {
        let ok = SHGetKnownFolderPath(&guid, 0, std::ptr::null_mut(), &mut path) >= 0 && !path.is_null();
        let dir = ok.then(|| {
            let len = (0..).take_while(|&i| *path.add(i) != 0).count();
            PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(path, len)))
        });
        CoTaskMemFree(path.cast());
        dir.filter(|d| d.is_absolute())
    }
}

/// A folder of `user-dirs.dirs` as xdg-user-dirs writes it: `KEY="$HOME/Загрузки"`, or a whole path. None when it is
/// not there, or is the home folder itself (which means the desktop has no such folder).
#[cfg(any(test, target_os = "linux"))]
fn user_dir(text: &str, key: &str, home: &Path) -> Option<PathBuf> {
    let value = text.lines().filter_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')).next_back()?;
    let value = value.trim().trim_matches('"');
    let dir = match value.strip_prefix("$HOME") {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None if value.starts_with('/') => PathBuf::from(value),
        None => return None,
    };
    (dir != home).then_some(dir)
}

// ---------- picking files ----------

/// The system's own window for picking files: Explorer's on Windows, the Finder's on macOS, the desktop portal's (or
/// zenity's) on Linux. It is made on the window's thread, over `owner` (so it stands over Modivi and, on Windows, keeps
/// it from clicks until it is closed), and waits for the player off that thread (`pick`). The `rfd` crate does it on
/// each system; this is the only place that knows.
pub struct Picker(rfd::FileDialog);

impl Picker {
    /// Opens in `start` (any other folder can be gone to from there) and shows the files of `kinds`: a name for each,
    /// with its extensions.
    pub fn new(owner: Option<&eframe::Frame>, title: &str, start: &Path, kinds: &[(String, &[&str])]) -> Picker {
        let mut d = rfd::FileDialog::new().set_title(title).set_directory(start);
        if let Some(w) = owner {
            d = d.set_parent(w);
        }
        for (name, ext) in kinds {
            d = d.add_filter(name, ext);
        }
        Picker(d)
    }

    /// Waits for the player: the files picked (`many`: one or more), none when the window was closed.
    pub fn pick(self, many: bool) -> Vec<std::path::PathBuf> {
        if many { self.0.pick_files().unwrap_or_default() } else { self.0.pick_file().into_iter().collect() }
    }

    /// Waits for the player to pick a folder; none when the window was closed.
    pub fn folder(self) -> Option<std::path::PathBuf> {
        self.0.pick_folder()
    }
}

// ---------- without a window ----------

/// Tells something by the system's own message, where Modivi has no window to say it in, and waits until it is closed.
/// From any thread, also one that has just fallen: the message gets a thread of its own, so that Windows does not bring
/// it Modivi's other windows' events meanwhile.
#[cfg(windows)]
pub fn message(title: &str, text: &str) {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn MessageBoxW(window: isize, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    const MB_ICONWARNING: u32 = 0x30;
    const MB_SETFOREGROUND: u32 = 0x1_0000;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().filter(|&c| c != 0).chain([0]).collect() };
    let (text, title) = (wide(text), wide(title));
    // SAFETY: two strings that end with a zero and live through the call; no window owns the message.
    let show = move || unsafe { MessageBoxW(0, text.as_ptr(), title.as_ptr(), MB_ICONWARNING | MB_SETFOREGROUND) };
    if let Ok(shown) = std::thread::Builder::new().spawn(show) {
        let _ = shown.join();
    }
}

/// macOS by its own `osascript`, Linux by what its desktop has (GNOME and most others, KDE, plain X); what was said goes to
/// the terminal too, the only place left where there is none of these.
#[cfg(not(windows))]
pub fn message(title: &str, text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{title}: {text}"); // `eprintln!` would fall with no terminal to write to
    let ways: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
        // The words come as arguments, never as a part of the script.
        &[("osascript", &["-e", "on run argv", "-e", "display dialog (item 2 of argv) with title (item 1 of argv) buttons {\"OK\"} default button 1 with icon caution", "-e", "end run", title, text])]
    } else if std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some() {
        &[("zenity", &["--warning", "--no-markup", "--width=480", "--title", title, "--text", text]), ("kdialog", &["--title", title, "--sorry", text]), ("xmessage", &["-center", text])]
    } else {
        &[]
    };
    for (program, args) in ways {
        let quiet = std::process::Stdio::null;
        if std::process::Command::new(program).args(*args).stdin(quiet()).stdout(quiet()).stderr(quiet()).status().is_ok() {
            return; // there is such a program: it showed the message
        }
    }
}

/// The system's name and version, as a report of an error gives them: "Windows 11 (26300)", "macOS 15.4", "Linux (Ubuntu
/// 24.04.1 LTS)".
#[cfg(windows)]
pub fn version() -> String {
    #[repr(C)]
    struct Version {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        pack: [u16; 128],
    }
    // Not GetVersionEx: that one tells every program without a manifest that it runs on Windows 8.
    #[link(name = "ntdll", kind = "raw-dylib")]
    unsafe extern "system" {
        fn RtlGetVersion(v: *mut Version) -> i32;
    }
    let mut v = Version { size: size_of::<Version>() as u32, major: 0, minor: 0, build: 0, platform: 0, pack: [0; 128] };
    // SAFETY: an OSVERSIONINFOW whose size is set, written into while the call lasts.
    if unsafe { RtlGetVersion(&mut v) } != 0 {
        return "Windows".into();
    }
    // Windows 11 still calls itself 10.0; its builds begin with 22000.
    let name = if v.major == 10 && v.build >= 22000 { 11 } else { v.major };
    format!("Windows {name} ({})", v.build)
}

#[cfg(not(windows))]
pub fn version() -> String {
    if let Some((major, minor)) = mac() {
        return format!("macOS {major}.{minor}");
    }
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    match text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")) {
        Some(name) => format!("Linux ({})", name.trim_matches('"')),
        None => "Linux".into(),
    }
}

/// A file this program holds. Let go of, it is unlocked outright: elsewhere than on Windows a lock lives as long as any copy
/// of the open file, and a program just being started from here has copies of them all for a moment.
pub struct Held(pub std::fs::File);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

/// Takes a file for this program alone until it is dropped or the program is gone, however it goes. None: another
/// program has it. An error: it cannot be told (a disk of the network, a folder that cannot be written to).
#[cfg(windows)]
pub fn hold(path: &Path) -> std::io::Result<Option<Held>> {
    use std::os::windows::fs::OpenOptionsExt;
    // Others may read it, so that the game's folder can be copied meanwhile: a lock (`File::lock`) would stop that.
    const FILE_SHARE_READ: u32 = 1;
    match std::fs::File::options().write(true).create(true).truncate(false).share_mode(FILE_SHARE_READ).open(path) {
        Ok(f) => Ok(Some(Held(f))),
        Err(e) if held(&e) => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(not(windows))]
pub fn hold(path: &Path) -> std::io::Result<Option<Held>> {
    use std::fs::TryLockError;
    let f = std::fs::File::options().write(true).create(true).truncate(false).open(path)?;
    match f.try_lock() {
        Ok(()) => Ok(Some(Held(f))),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// A bell that one program rings for another: an event of the system, by its name. Who waits for it sleeps until then.
#[cfg(windows)]
pub struct Bell(isize);

#[cfg(windows)]
mod bell {
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        pub fn CreateEventW(rights: *const std::ffi::c_void, stays: i32, rung: i32, name: *const u16) -> isize;
        pub fn SetEvent(event: isize) -> i32;
        pub fn WaitForSingleObject(event: isize, ms: u32) -> u32;
        pub fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }
}

#[cfg(windows)]
impl Bell {
    /// For the window of the program with this number (`start::ring`).
    pub fn of(pid: u32) -> Option<Bell> {
        Self::named(&format!("ModiviAsked-{pid}"), false)
    }

    /// For every Modivi that works for an AI app: the uninstaller rings it (`installer/modivi.iss`), as it cannot delete
    /// a program that runs.
    pub fn to_leave() -> Option<Bell> {
        Self::named("ModiviLeave", true)
    }

    /// The one there is, or a new one. `all`: it wakes all who wait, also those who come later.
    fn named(name: &str, all: bool) -> Option<Bell> {
        let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: the name ends with a zero and lives through the call; no rights given means the usual ones.
        let event = unsafe { bell::CreateEventW(std::ptr::null(), all.into(), 0, name.as_ptr()) };
        (event != 0).then_some(Bell(event))
    }

    pub fn ring(&self) {
        // SAFETY: the handle is open until this is dropped.
        unsafe { bell::SetEvent(self.0) };
    }

    /// Returns when it is rung; false: it cannot be waited for.
    pub fn wait(&self) -> bool {
        const FOR_EVER: u32 = u32::MAX;
        // SAFETY: as in `ring`.
        unsafe { bell::WaitForSingleObject(self.0, FOR_EVER) == 0 }
    }
}

#[cfg(windows)]
impl Drop for Bell {
    fn drop(&mut self) {
        // SAFETY: the handle is this one's own, and nobody uses it after this.
        unsafe { bell::CloseHandle(self.0 as *mut std::ffi::c_void) };
    }
}

/// Tells the installer and the uninstaller (`installer/modivi.iss`, `AppMutex`) that Modivi is open: they ask the player to
/// close it. A named mutex, which the system takes away with the program. Without one they still cannot replace the exe of
/// an open program, only say so less clearly.
#[cfg(windows)]
pub fn mark_open() {
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateMutexW(rights: *const std::ffi::c_void, owned: i32, name: *const u16) -> isize;
    }
    let name: Vec<u16> = OPEN_MARK.encode_utf16().chain([0]).collect();
    // SAFETY: the name ends with a zero and lives through the call; no rights given means the usual ones. The handle is
    // left open on purpose, until the program ends.
    unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
}
#[cfg(not(windows))]
pub fn mark_open() {}

#[cfg(windows)]
const OPEN_MARK: &str = "ModiviIsOpen";

/// Lets the program with this number, just started by this one, open its window in front of the others: the player opened
/// this one, so Windows lets it, and nobody it starts.
#[cfg(windows)]
pub fn let_forward(pid: u32) {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn AllowSetForegroundWindow(pid: u32) -> i32;
    }
    // SAFETY: a plain number; a program already gone only answers with nothing.
    unsafe { AllowSetForegroundWindow(pid) };
}

/// Brings the window of the program with this number in front of the others; false: it has none to be seen (yet).
#[cfg(windows)]
pub fn bring_forward(pid: u32) -> bool {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn EnumWindows(each: unsafe extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
        fn GetWindowThreadProcessId(w: isize, pid: *mut u32) -> u32;
        fn GetWindowTextLengthW(w: isize) -> i32;
        fn GetWindow(w: isize, which: u32) -> isize;
        fn GetLastActivePopup(w: isize) -> isize;
        fn IsWindowVisible(w: isize) -> i32;
        fn IsIconic(w: isize) -> i32;
        fn ShowWindow(w: isize, how: i32) -> i32;
        fn SetForegroundWindow(w: isize) -> i32;
    }
    const GW_OWNER: u32 = 4;
    const SW_RESTORE: i32 = 9;
    struct Look {
        pid: u32,
        found: isize,
    }
    unsafe extern "system" fn each(w: isize, data: isize) -> i32 {
        // SAFETY: `data` is the `Look` below, alive and not used elsewhere until EnumWindows returns.
        let look = unsafe { &mut *(data as *mut Look) };
        let mut pid = 0;
        // SAFETY: `w` comes from EnumWindows, and a window gone since then only answers with nothing; `pid` outlives the call.
        let its = unsafe {
            GetWindowThreadProcessId(w, &mut pid);
            pid == look.pid && IsWindowVisible(w) != 0 && GetWindow(w, GW_OWNER) == 0 && GetWindowTextLengthW(w) > 0
        };
        if its {
            look.found = w;
        }
        i32::from(!its)
    }
    let mut look = Look { pid, found: 0 };
    // SAFETY: `each` gets `look`, which outlives the call. The rest are messages to a window, gone or not.
    unsafe {
        EnumWindows(each, (&raw mut look) as isize);
        if look.found == 0 {
            return false;
        }
        if IsIconic(look.found) != 0 {
            ShowWindow(look.found, SW_RESTORE);
        }
        SetForegroundWindow(GetLastActivePopup(look.found)); // a window over it (picking a file) comes with it
    }
    true
}

// ---------- the game and the launcher ----------

/// Is the game open right now? Java keeps the game's jars open, so Windows will not let anyone else open them alone:
/// the game's own `jar`, or the first mod of the folder. Others hold a jar for a moment too (Modivi's own scan reading
/// it, an antivirus looking at a new one). Java and unresolved locks block changes.
#[cfg(windows)]
pub fn game_running(root: &Path, jar: &Path) -> bool {
    game_probe(root, jar, |files| Some(holding(files)?.into_iter().map(program).collect()))
}

/// Called on a worker. Ask Restart Manager only once. A definite Java holder stops changes immediately.
/// If the owner is unknown (even an empty answer can race a close), or a normal read is blocked,
/// require a clean exclusive probe of both files. Never reuse a result from another game or queue task.
#[cfg(windows)]
fn game_probe(root: &Path, jar: &Path, identify: impl FnOnce(&[PathBuf]) -> Option<Vec<Option<PathBuf>>>) -> bool {
    let Some(files) = held_jars(root, jar) else { return true };
    if files.is_empty() {
        return false;
    }
    if let Some(names) = identify(&files) {
        if names.iter().flatten().any(|p| is_java(p)) {
            return true;
        }
        if !names.is_empty() && names.iter().all(Option::is_some) && files.iter().all(|p| {
            use std::io::Read;
            std::fs::File::open(p).and_then(|mut f| f.read(&mut [0])).is_ok()
        }) {
            return false; // a known reader such as our own scan
        }
    }
    for delay in [60, 140, 300] {
        std::thread::sleep(std::time::Duration::from_millis(delay));
        let Some(now) = held_jars(root, jar) else { return true };
        if now.is_empty() {
            // Directory order may have changed. Reopen the original files too.
            use std::os::windows::fs::OpenOptionsExt;
            return files.iter().any(|p| std::fs::OpenOptions::new().read(true).share_mode(0).open(p).is_err());
        }
    }
    true
}

#[cfg(windows)]
fn held_jars(root: &Path, jar: &Path) -> Option<Vec<PathBuf>> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::io::ErrorKind::NotFound;
    let mut files = Vec::new();
    let mods = match std::fs::read_dir(root.join("mods")) {
        Ok(entries) => Some(entries),
        Err(e) if e.kind() == NotFound => None,
        Err(_) => return None,
    };
    let mut first = None;
    for entry in mods.into_iter().flatten() {
        let path = entry.ok()?.path();
        if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("jar")) && !path.is_dir() {
            first = Some(path);
            break;
        }
    }
    for path in [Some(jar), first.as_deref()].into_iter().flatten().filter(|p| !p.as_os_str().is_empty()) {
        match std::fs::OpenOptions::new().read(true).share_mode(0).open(path) {
            Ok(_) => {}
            Err(e) if e.kind() == NotFound => {}
            Err(e) if held(&e) => files.push(path.to_owned()),
            Err(_) => return None,
        }
    }
    Some(files)
}

#[cfg(all(test, windows))]
pub fn holders(root: &Path, jar: &Path) -> Option<Vec<Option<PathBuf>>> {
    let files = held_jars(root, jar)?;
    if files.is_empty() {
        return Some(Vec::new());
    }
    Some(holding(&files)?.into_iter().map(program).collect())
}

/// `java.exe`, `javaw.exe`: what every launcher starts the game with (as on Linux and macOS).
#[cfg(windows)]
fn is_java(program: &Path) -> bool {
    program.file_stem().is_some_and(|n| n.to_string_lossy().to_ascii_lowercase().starts_with("java"))
}

/// Which programs hold these files open: Windows' Restart Manager, the same that Explorer asks for its "file in use".
#[cfg(windows)]
fn holding(files: &[PathBuf]) -> Option<Vec<u32>> {
    use std::os::windows::ffi::OsStrExt;
    #[repr(C)]
    struct Process {
        pid: u32,
        started: [u32; 2],
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Info {
        pid: u32,
        started: [u32; 2],
        app: [u16; 256],
        service: [u16; 64],
        kind: u32,
        status: u32,
        session: u32,
        restartable: i32,
    }
    #[link(name = "rstrtmgr", kind = "raw-dylib")]
    unsafe extern "system" {
        fn RmStartSession(session: *mut u32, flags: u32, key: *mut u16) -> u32;
        fn RmRegisterResources(session: u32, files: u32, names: *const *const u16, apps: u32, procs: *const Process, services: u32, svc: *const *const u16) -> u32;
        fn RmGetList(session: u32, needed: *mut u32, count: *mut u32, info: *mut Info, reasons: *mut u32) -> u32;
        fn RmEndSession(session: u32) -> u32;
    }
    let wide: Vec<Vec<u16>> = files.iter().map(|f| f.as_os_str().encode_wide().chain([0]).collect()).collect();
    let names: Vec<*const u16> = wide.iter().map(|w| w.as_ptr()).collect();
    let (mut session, mut key) = (0u32, [0u16; 33]);
    // SAFETY: a session with a key place of CCH_RM_SESSION_KEY + 1 characters; the names are strings ending in 0
    // that live past the calls; the list is asked again, larger, while Windows says it needs more (ERROR_MORE_DATA),
    // and filled only up to the count it is given. The session is always ended.
    unsafe {
        if RmStartSession(&mut session, 0, key.as_mut_ptr()) != 0 {
            return None;
        }
        let mut list = Vec::new();
        let mut ok = RmRegisterResources(session, names.len() as u32, names.as_ptr(), 0, std::ptr::null(), 0, std::ptr::null()) == 0;
        let mut tries = 0;
        while ok {
            let (mut needed, mut count, mut reasons) = (0u32, list.len() as u32, 0u32);
            match RmGetList(session, &mut needed, &mut count, list.as_mut_ptr(), &mut reasons) {
                0 => {
                    list.truncate(count as usize);
                    break;
                }
                234 if tries < 4 => (list, tries) = (vec![std::mem::zeroed::<Info>(); needed as usize + 2], tries + 1),
                _ => ok = false,
            }
        }
        RmEndSession(session);
        ok.then(|| list.iter().map(|i| i.pid).collect())
    }
}

/// The file a running program was started from; None when Windows does not say.
#[cfg(windows)]
fn program(pid: u32) -> Option<PathBuf> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(process: *mut c_void, flags: u32, name: *mut u16, len: *mut u32) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    let mut name = [0u16; 1024];
    let mut len = name.len() as u32;
    // SAFETY: a handle that may only ask about the program (PROCESS_QUERY_LIMITED_INFORMATION), closed after; its
    // name is written into the buffer up to `len`, which the call sets to the length written.
    unsafe {
        let h = OpenProcess(0x1000, 0, pid);
        if h.is_null() {
            return None;
        }
        let ok = QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len) != 0;
        CloseHandle(h);
        ok.then(|| PathBuf::from(std::ffi::OsString::from_wide(&name[..len as usize])))
    }
}

/// Linux: a Java program working in this game folder or naming it (`is_game`). Files open in a game can be replaced
/// on Linux, but the game would then run half old, half new.
#[cfg(target_os = "linux")]
pub fn game_running(root: &Path, _jar: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let names = folder_names(root);
    // The same folder whatever path the program took to it: a link, `..`, the folder mounted elsewhere in a sandbox.
    let id = |dir: &Path| std::fs::metadata(dir).ok().map(|m| (m.dev(), m.ino()));
    let here = id(root);
    let pid = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit());
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter(pid).any(|e| {
        let Ok(cmd) = std::fs::read(e.path().join("cmdline")) else { return false };
        is_game(&cmd, &names, || here.is_some() && id(&e.path().join("cwd")) == here)
    })
}

/// Is a program, by its command line (its words, a 0 after each), the game in a folder (its `folder_names`)? It
/// is Java, as every launcher starts the game, and either works in the folder (`works_here`, asked only of Java: Prism
/// Launcher names the folder only so, and writes the rest to the game's input), or names a path in it: the official
/// launcher and ATLauncher pass `--gameDir <folder>` and the libraries in it.
#[cfg(any(test, target_os = "linux", target_os = "macos"))]
fn is_game(cmdline: &[u8], names: &[PathBuf], works_here: impl FnOnce() -> bool) -> bool {
    let mut args = cmdline.split(|&b| b == 0).map(String::from_utf8_lossy);
    let java = args.next().is_some_and(|a| a.rsplit('/').next().is_some_and(|n| n.starts_with("java")));
    java && (works_here() || args.any(|a| names_path_in(&a, names)))
}

/// A game folder as a command line may name it: as Modivi has it, and with its links followed.
#[cfg(any(test, target_os = "linux", target_os = "macos"))]
fn folder_names(root: &Path) -> Vec<PathBuf> {
    let mut names = vec![plain(root)];
    if let Ok(real) = std::fs::canonicalize(root)
        && !names.contains(&real)
    {
        names.push(real);
    }
    names
}

/// An argument names a path in one of these folders: itself, its value after `=` (`-Djava.library.path=…`), or one
/// of a list split by `:` (`-cp`). Whole folder names count (`.minecraft2` is another folder), and `..` is walked
/// (Minecraft from Flatpak is given `--workDir …/data/../.minecraft`).
#[cfg(any(test, target_os = "linux", target_os = "macos"))]
fn names_path_in(arg: &str, names: &[PathBuf]) -> bool {
    let path = |s: &str| {
        let s = if s.starts_with('/') { s } else { s.split_once('=')?.1 };
        s.starts_with('/').then(|| plain(Path::new(s)))
    };
    std::iter::once(arg).chain(arg.split(':')).filter_map(path).any(|p| names.iter().any(|n| p.starts_with(n)))
}

/// A path without `.` and `..`, walked as the system would if no folder on the way were a link.
#[cfg(any(test, target_os = "linux", target_os = "macos"))]
fn plain(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            part => out.push(part),
        }
    }
    out
}

/// macOS: a Java program working in this game folder or naming it (`is_game`), as on Linux.
#[cfg(target_os = "macos")]
pub fn game_running(root: &Path, _jar: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let names = folder_names(root);
    let id = |dir: &Path| std::fs::metadata(dir).ok().map(|m| (m.dev(), m.ino()));
    let here = id(root);
    let mut buffer = Vec::new();
    mac::programs().into_iter().any(|pid| {
        mac::command_line(pid, &mut buffer)
            .is_some_and(|cmd| is_game(cmd, &names, || here.is_some() && mac::working_folder(pid).is_some_and(|dir| id(&dir) == here)))
    })
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn game_running(_root: &Path, _jar: &Path) -> bool {
    false
}

/// A program named like the official launcher is running (from the Microsoft Store: Minecraft.exe; the classic one:
/// MinecraftLauncher.exe).
#[cfg(windows)]
#[cfg_attr(test, allow(dead_code))] // the tests say it themselves (`starter::launcher_open`)
pub fn launcher_running() -> Option<bool> {
    program_running(&["minecraft.exe", "minecraftlauncher.exe"])
}

/// Windows: whether a program with one of these file names (lower case) is running. None: cannot tell.
#[cfg(windows)]
pub fn program_running(names: &[&str]) -> Option<bool> {
    #[repr(C)]
    struct Entry {
        size: u32,
        usage: u32,
        pid: u32,
        heap: usize,
        module: u32,
        threads: u32,
        parent: u32,
        priority: i32,
        flags: u32,
        exe: [u16; 260],
    }
    use std::ffi::c_void;
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut c_void;
        fn Process32FirstW(snap: *mut c_void, entry: *mut Entry) -> i32;
        fn Process32NextW(snap: *mut c_void, entry: *mut Entry) -> i32;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    // SAFETY: a list of the running programs (TH32CS_SNAPPROCESS), walked with a PROCESSENTRY32W whose size is set,
    // as the calls want, and closed after.
    unsafe {
        let snap = CreateToolhelp32Snapshot(2, 0);
        if snap.is_null() || snap as isize == -1 {
            return None;
        }
        let mut e: Entry = std::mem::zeroed();
        e.size = size_of::<Entry>() as u32;
        let mut found = false;
        let mut more = Process32FirstW(snap, &mut e) != 0;
        while more && !found {
            let len = e.exe.iter().position(|&c| c == 0).unwrap_or(e.exe.len());
            let name = String::from_utf16_lossy(&e.exe[..len]).to_ascii_lowercase();
            found = names.contains(&name.as_str());
            more = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
        Some(found)
    }
}

/// Linux: the launcher's program, `minecraft-launcher`, is running (not checked with a real launcher).
#[cfg(target_os = "linux")]
#[cfg_attr(test, allow(dead_code))] // the tests say it themselves (`starter::launcher_open`)
pub fn launcher_running() -> Option<bool> {
    let pid = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit());
    let dirs = std::fs::read_dir("/proc").ok()?;
    Some(dirs.flatten().filter(pid).any(|e| std::fs::read(e.path().join("cmdline")).is_ok_and(|c| c.split(|&b| b == 0).next().is_some_and(|a| a.ends_with(b"minecraft-launcher")))))
}

/// macOS: a program from Minecraft.app is running.
#[cfg(target_os = "macos")]
#[cfg_attr(test, allow(dead_code))] // the tests say it themselves (`starter::launcher_open`)
pub fn launcher_running() -> Option<bool> {
    let out = std::process::Command::new("ps").args(["-axww", "-o", "comm="]).output().ok()?;
    Some(String::from_utf8_lossy(&out.stdout).lines().any(|l| l.contains("Minecraft.app/Contents/MacOS/")))
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
#[cfg_attr(test, allow(dead_code))] // the tests say it themselves (`starter::launcher_open`)
pub fn launcher_running() -> Option<bool> {
    None
}

/// Whether an error says another program holds the file open (Windows: a sharing or lock violation). Elsewhere
/// files are not held so.
pub fn held(e: &std::io::Error) -> bool {
    cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33))
}

/// Whether another program holds a lock on this file, as the game does on a world's `session.lock` while it plays
/// it. Windows holds anyone else to such a lock; elsewhere locks only advise, so it cannot be seen there.
pub fn locked(path: &Path) -> bool {
    cfg!(windows) && std::fs::read(path).is_err_and(|e| held(&e))
}

/// How much room is left for this player on the disk where folder `dir` is, in bytes; None when the system does not say.
#[cfg(windows)]
pub fn free_space(dir: &Path) -> Option<u64> {
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetDiskFreeSpaceExW(dir: *const u16, mine: *mut u64, all: *mut u64, free: *mut u64) -> i32;
    }
    let wide = wide(dir);
    let mut mine = 0;
    // SAFETY: the name ends with a zero and lives through the call, as does the place for the answer; the two answers not
    // asked for may be null.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut mine, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(mine)
}

/// Linux and macOS: what `df` says, in the form POSIX gives it: "… <used> <available> <NN%> …", in KB.
#[cfg(not(windows))]
pub fn free_space(dir: &Path) -> Option<u64> {
    let out = std::process::Command::new("df").arg("-Pk").arg(dir).output().ok()?;
    df_free(&String::from_utf8_lossy(&out.stdout))
}

/// The names of a disk and of its folder may have spaces, so the number is found by the percents after it.
#[cfg(any(test, not(windows)))]
fn df_free(said: &str) -> Option<u64> {
    let words: Vec<&str> = said.lines().nth(1)?.split_whitespace().collect();
    let at = words.windows(3).position(|w| w[0].parse::<u64>().is_ok() && w[1].parse::<u64>().is_ok() && w[2].ends_with('%'))?;
    words[at + 1].parse::<u64>().ok()?.checked_mul(1024)
}

/// Keep the file actually displaced by a launcher update, including a
/// replacement made between the caller's last check and the system call.
#[cfg(windows)]
pub(crate) fn replace_kept(path: &Path, staged: &Path, displaced: &Path) -> std::io::Result<()> {
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn ReplaceFileW(old: *const u16, new: *const u16, backup: *const u16, flags: u32, exclude: *mut std::ffi::c_void, reserved: *mut std::ffi::c_void) -> i32;
    }
    let [old, new, backup] = [path, staged, displaced].map(wide);
    // SAFETY: all three terminated strings live through the call, both reserved pointers must be null.
    let ok = unsafe { ReplaceFileW(old.as_ptr(), new.as_ptr(), backup.as_ptr(), 0, std::ptr::null_mut(), std::ptr::null_mut()) };
    if ok == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn replace_kept(path: &Path, staged: &Path, displaced: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    use std::ffi::{CString, c_char};
    unsafe extern "C" {
        #[cfg(target_os = "linux")]
        fn renameat2(a: i32, old: *const c_char, b: i32, new: *const c_char, flags: u32) -> i32;
        #[cfg(target_os = "macos")]
        fn renamex_np(old: *const c_char, new: *const c_char, flags: u32) -> i32;
    }
    // Give the displaced file its final name before the atomic exchange.
    std::fs::rename(staged, displaced)?;
    let a = CString::new(path.as_os_str().as_bytes())?;
    let b = CString::new(displaced.as_os_str().as_bytes())?;
    // SAFETY: both paths are live C strings. AT_FDCWD and RENAME_EXCHANGE on Linux, RENAME_SWAP on macOS.
    let result = unsafe {
        #[cfg(target_os = "linux")]
        { renameat2(-100, a.as_ptr(), -100, b.as_ptr(), 2) }
        #[cfg(target_os = "macos")]
        { renamex_np(a.as_ptr(), b.as_ptr(), 2) }
    };
    if result == 0 { Ok(()) } else {
        let e = std::io::Error::last_os_error();
        let _ = std::fs::rename(displaced, staged);
        Err(e)
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub(crate) fn replace_kept(_: &Path, _: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Gives file `to` the rights of file `from`: who may read and write it. An error where that cannot be done.
#[cfg(windows)]
pub(crate) fn same_rights(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::ffi::c_void;
    #[link(name = "advapi32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetFileSecurityW(file: *const u16, what: u32, rights: *mut c_void, size: u32, needed: *mut u32) -> i32;
        fn SetFileSecurityW(file: *const u16, what: u32, rights: *const c_void) -> i32;
    }
    const DACL: u32 = 4; // DACL_SECURITY_INFORMATION: the list of who may do what
    let read = |p: &Path| {
        let (p, mut size) = (wide(p), 0);
        // SAFETY: the path ends with a zero; asked for the size alone, with no buffer.
        unsafe { GetFileSecurityW(p.as_ptr(), DACL, std::ptr::null_mut(), 0, &mut size) };
        let mut rights = vec![0u64; (size as usize).div_ceil(8)]; // aligned as the structure in it asks
        // SAFETY: the buffer is at least `size` bytes, as the first call said.
        let ok = unsafe { GetFileSecurityW(p.as_ptr(), DACL, rights.as_mut_ptr().cast(), size, &mut size) } != 0;
        (ok && !rights.is_empty()).then_some(rights)
    };
    // A disk without rights (FAT32, exFAT) has none to keep; most files have those of their folder, as the new one does.
    let Some(rights) = read(from).filter(|r| read(to).as_ref() != Some(r)) else { return Ok(()) };
    // SAFETY: the path ends with a zero, and `rights` is what the system itself gave for the other file.
    if unsafe { SetFileSecurityW(wide(to).as_ptr(), DACL, rights.as_ptr().cast()) } == 0 { Err(std::io::Error::last_os_error()) } else { Ok(()) }
}

#[cfg(unix)]
pub(crate) fn same_rights(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let (a, b) = (std::fs::metadata(from)?, std::fs::metadata(to)?);
    if (a.uid(), a.gid()) != (b.uid(), b.gid()) {
        return Err(std::io::ErrorKind::PermissionDenied.into()); // another owner's: it cannot be given away
    }
    std::fs::set_permissions(to, a.permissions())
}

#[cfg(not(any(windows, unix)))]
pub(crate) fn same_rights(_: &Path, _: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Which file a name leads to: two names of one file (a hard link, `changes::share`) give the same `id`, the disk
/// and the file's number on it. `links`: how many names the file has, wherever they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileId {
    pub id: (u64, u64),
    pub links: u64,
}

/// Windows: asked of the file itself. Rust's own way (`MetadataExt::file_index`) is still unstable in 1.98.
#[cfg(windows)]
pub fn file_id(path: &Path) -> Option<FileId> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    /// BY_HANDLE_FILE_INFORMATION: attributes, three FILETIMEs, the disk, the size, the names, the file's number.
    #[repr(C)]
    #[derive(Default)]
    struct Info {
        attributes: u32,
        times: [u32; 6],
        volume: u32,
        size: [u32; 2],
        links: u32,
        index_high: u32,
        index_low: u32,
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetFileInformationByHandle(file: *mut std::ffi::c_void, info: *mut Info) -> i32;
    }
    // Only its attributes are read, and anyone may hold it meanwhile (FILE_READ_ATTRIBUTES, all sharing).
    let file = std::fs::OpenOptions::new().access_mode(0x80).share_mode(7).open(path).ok()?;
    let mut info = Info::default();
    // SAFETY: the handle is open for the whole call (`file` lives past it), and `info` is the structure it fills.
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } != 0;
    ok.then(|| FileId { id: (u64::from(info.volume), (u64::from(info.index_high) << 32) | u64::from(info.index_low)), links: u64::from(info.links) })
}

#[cfg(unix)]
pub fn file_id(path: &Path) -> Option<FileId> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::symlink_metadata(path).ok()?;
    Some(FileId { id: (m.dev(), m.ino()), links: m.nlink() })
}

#[cfg(not(any(windows, unix)))]
pub fn file_id(_path: &Path) -> Option<FileId> {
    None
}

/// Opens Windows' own list of programs allowed on the network; Modivi changes nothing there itself. Other systems
/// have no such list (the window offers it only on Windows).
pub fn firewall_settings() {
    #[cfg(windows)]
    let _ = std::process::Command::new("control.exe").args(["/name", "Microsoft.WindowsFirewall", "/page", "pageConfigureApps"]).spawn();
}

// ---------- the antivirus ----------

/// What the system's antivirus said of a file.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(windows), allow(dead_code))] // only Windows' antivirus is asked: elsewhere the answer is always Off
pub enum Scan {
    Clean,
    Danger, // it found a threat (and has deleted or quarantined the file)
    Off,    // no antivirus is on, or the system has none to ask (`antivirus`)
    Failed, // there is one, but asking it did not work
}

/// A function of one of Windows' libraries that not every Windows has, looked for only when it is needed: a program
/// with such a library among its imports does not start at all where there is none. The library stays loaded.
#[cfg(windows)]
fn system_function(dll: &str, name: &std::ffi::CStr) -> Option<std::ptr::NonNull<std::ffi::c_void>> {
    use std::ffi::{c_char, c_void};
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    const SEARCH_SYSTEM32: u32 = 0x800; // never a DLL of the same name from another folder
    let dll: Vec<u16> = dll.encode_utf16().chain([0]).collect();
    // SAFETY: both names end with a zero and live through the calls; the second is asked only of a library that loaded.
    unsafe {
        let lib = LoadLibraryExW(dll.as_ptr(), std::ptr::null_mut(), SEARCH_SYSTEM32);
        if lib.is_null() { None } else { std::ptr::NonNull::new(GetProcAddress(lib, name.as_ptr())) }
    }
}

/// The version a program's Properties show, in words ("0.1.1-beta.1"). None: it says none, or there is none to ask.
pub fn exe_version(exe: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        // The words in English, as `build.rs` writes them.
        let words = String::from_utf16(&exe_value(exe, "\\StringFileInfo\\040904B0\\ProductVersion", false)?).ok()?;
        Some(words.trim_end_matches('\0').trim().into())
    }
    #[cfg(not(windows))]
    {
        let _ = exe;
        None
    }
}

/// A value of the version resource of a program, by its name there, as 16-bit numbers; `bytes`: its length is said in
/// bytes, not in letters.
#[cfg(windows)]
fn exe_value(exe: &Path, name: &str, bytes: bool) -> Option<Vec<u16>> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    type Size = unsafe extern "system" fn(*const u16, *mut u32) -> u32;
    type Read = unsafe extern "system" fn(*const u16, u32, u32, *mut c_void) -> i32;
    type Ask = unsafe extern "system" fn(*const c_void, *const u16, *mut *const c_void, *mut u32) -> i32;
    let function = |name| system_function("version.dll", name);
    let (size, read, ask) = (function(c"GetFileVersionInfoSizeW")?, function(c"GetFileVersionInfoW")?, function(c"VerQueryValueW")?);
    // SAFETY: these are the three functions of version.dll as its documentation declares them.
    let (size, read, ask) = unsafe {
        (
            std::mem::transmute::<std::ptr::NonNull<c_void>, Size>(size),
            std::mem::transmute::<std::ptr::NonNull<c_void>, Read>(read),
            std::mem::transmute::<std::ptr::NonNull<c_void>, Ask>(ask),
        )
    };
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let (mut at, mut len) = (std::ptr::null(), 0);
    // SAFETY: both strings end with a zero; the buffer is as long as the first call said; on success the value is `len`
    // long and lies in the buffer, which lives until it is copied.
    unsafe {
        let mut info = vec![0u8; size(path.as_ptr(), std::ptr::null_mut()) as usize];
        if info.is_empty() || read(path.as_ptr(), 0, info.len() as u32, info.as_mut_ptr().cast()) == 0 || ask(info.as_ptr().cast(), name.as_ptr(), &mut at, &mut len) == 0 {
            return None;
        }
        Some(std::slice::from_raw_parts(at.cast::<u16>(), if bytes { len / 2 } else { len } as usize).to_vec())
    }
}

/// Whether an antivirus is on and up to date, as Windows Security Center tells (any antivirus registered there, not
/// only Microsoft's). None: no such question on this system (Windows Server has no Security Center, nor its library).
pub fn antivirus() -> Option<bool> {
    #[cfg(windows)]
    {
        type Health = unsafe extern "system" fn(u32, *mut i32) -> i32;
        static ASK: std::sync::OnceLock<Option<Health>> = std::sync::OnceLock::new();
        let ask = (*ASK.get_or_init(|| {
            let found = system_function("wscapi.dll", c"WscGetSecurityProviderHealth")?;
            // SAFETY: that function, of the type its header (wscapi.h) gives it; its library is never let go.
            Some(unsafe { std::mem::transmute::<*mut std::ffi::c_void, Health>(found.as_ptr()) })
        }))?;
        let mut health = -1;
        // SAFETY: called as its header has it; `health` lives through the call. 4: WSC_SECURITY_PROVIDER_ANTIVIRUS;
        // 0: WSC_SECURITY_PROVIDER_HEALTH_GOOD.
        let hr = unsafe { ask(4, &mut health) };
        Some(hr >= 0 && health == 0)
    }
    #[cfg(not(windows))]
    None
}

/// Asks the system's antivirus about a file that came from someone else, before it goes in, the way browsers and mail
/// programs do with a download or an attachment: Windows' Attachment Manager (`IAttachmentExecute::Save`) calls the
/// antivirus registered with Windows and marks the file as from the internet. When the antivirus finds a threat it
/// deletes or quarantines the file, and Save fails (`E_FAIL`, as Chromium reads it): a file gone after Save is a threat.
/// A few seconds a megabyte of code with Microsoft's. Not on other systems (`Off`).
pub fn scan(path: &Path) -> Scan {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        use std::os::windows::ffi::OsStrExt;
        #[repr(C)]
        struct Guid(u32, u16, u16, [u8; 8]);
        // IUnknown's methods, then IAttachmentExecute's own in the order of shobjidl_core.h, up to Save.
        #[repr(C)]
        struct Table {
            query: usize,
            add_ref: usize,
            release: unsafe extern "system" fn(*mut c_void) -> u32,
            set_client_title: usize,
            set_client_guid: unsafe extern "system" fn(*mut c_void, *const Guid) -> i32,
            set_local_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
            set_file_name: usize,
            set_source: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
            set_referrer: usize,
            check_policy: usize,
            prompt: usize,
            save: unsafe extern "system" fn(*mut c_void) -> i32,
        }
        #[link(name = "ole32", kind = "raw-dylib")]
        unsafe extern "system" {
            fn CoInitializeEx(reserved: *mut c_void, kind: u32) -> i32;
            fn CoUninitialize();
            fn CoCreateInstance(class: *const Guid, outer: *mut c_void, context: u32, iid: *const Guid, out: *mut *mut c_void) -> i32;
        }
        const ATTACHMENT_SERVICES: Guid = Guid(0x4125_dd96, 0xe03a, 0x4103, [0x8f, 0x70, 0xe0, 0x59, 0x7d, 0x80, 0x3b, 0x9c]);
        const IATTACHMENT_EXECUTE: Guid = Guid(0x73db_1241, 0x1e85, 0x4581, [0x8e, 0x4f, 0xa8, 0x1e, 0x1d, 0x0f, 0x8c, 0x57]);
        // Modivi's own: Windows keeps a client's choices in its prompts under it (Modivi shows none).
        const MODIVI: Guid = Guid(0x5d0b_3f1e, 0x7a4c, 0x4f2e, [0x9b, 0x61, 0x2c, 0x8e, 0x4a, 0x11, 0x6d, 0x30]);
        // An empty file has nothing in it, and Save may delete it (Chromium leaves those alone too).
        if std::fs::metadata(path).is_ok_and(|m| m.len() == 0) {
            return Scan::Clean;
        }
        let on = antivirus() == Some(true);
        let local: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
        // "about:internet": the Internet zone, as Chromium names a download of no known address.
        let source: Vec<u16> = "about:internet".encode_utf16().chain(Some(0)).collect();
        let mut saved = None;
        // SAFETY: COM as shobjidl_core.h has it: the thread joins a single-threaded apartment (or keeps the one it has:
        // then it is not left either); the object is made, its table read as IAttachmentExecute's, released once; the
        // strings and the GUID live through the calls that read them.
        unsafe {
            let joined = CoInitializeEx(std::ptr::null_mut(), 0x2 | 0x4) >= 0; // apartment-threaded, no OLE1 DDE
            let mut object = std::ptr::null_mut();
            if CoCreateInstance(&ATTACHMENT_SERVICES, std::ptr::null_mut(), 1, &IATTACHMENT_EXECUTE, &mut object) >= 0 && !object.is_null() {
                let table = *(object as *const *const Table);
                if ((*table).set_client_guid)(object, &MODIVI) >= 0 && ((*table).set_local_path)(object, local.as_ptr()) >= 0 {
                    ((*table).set_source)(object, source.as_ptr());
                    saved = Some(((*table).save)(object));
                }
                ((*table).release)(object);
            }
            if joined {
                CoUninitialize();
            }
        }
        match saved {
            _ if !path.exists() => Scan::Danger,
            Some(hr) if hr >= 0 && on => Scan::Clean,
            Some(hr) if hr >= 0 => Scan::Off,
            _ if on => Scan::Failed,
            _ => Scan::Off,
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Scan::Off
    }
}

// ---------- the computer ----------

/// How much memory the computer has, in MB; 0 if the system does not say.
#[cfg(windows)]
pub fn pc_memory() -> u32 {
    #[repr(C)]
    struct Status {
        length: u32,
        load: u32,
        total: u64,
        rest: [u64; 6],
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(s: *mut Status) -> i32;
    }
    let mut s = Status { length: size_of::<Status>() as u32, load: 0, total: 0, rest: [0; 6] };
    // SAFETY: `s` is a MEMORYSTATUSEX with its length set, as the call wants.
    if unsafe { GlobalMemoryStatusEx(&mut s) } != 0 { (s.total >> 20) as u32 } else { 0 }
}

#[cfg(target_os = "linux")]
pub fn pc_memory() -> u32 {
    let info = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let kb = info.lines().find_map(|l| l.strip_prefix("MemTotal:")).and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok());
    kb.map_or(0, |kb| (kb / 1024) as u32)
}

#[cfg(target_os = "macos")]
pub fn pc_memory() -> u32 {
    let out = std::process::Command::new("sysctl").args(["-n", "hw.memsize"]).output();
    out.ok().and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok()).map_or(0, |bytes| (bytes >> 20) as u32)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn pc_memory() -> u32 {
    0
}

/// macOS's version on a Mac ((0, 0) when the system does not say), else None: some mods are offered only there, some
/// only from a version on. Read once.
pub fn mac() -> Option<(u32, u32)> {
    #[cfg(target_os = "macos")]
    {
        static VERSION: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();
        let read = || {
            let out = std::process::Command::new("sysctl").args(["-n", "kern.osproductversion"]).output();
            out.ok().map_or((0, 0), |o| mac_version(&String::from_utf8_lossy(&o.stdout)))
        };
        Some(*VERSION.get_or_init(read))
    }
    #[cfg(not(target_os = "macos"))]
    None
}

/// "15.4.1" → (15, 4); (0, 0) for what is not a version.
#[cfg(any(target_os = "macos", test))]
fn mac_version(text: &str) -> (u32, u32) {
    let mut parts = text.trim().split('.').map(|p| p.parse::<u32>().ok());
    match (parts.next().flatten(), parts.next().unwrap_or(Some(0))) {
        (Some(major), Some(minor)) => (major, minor),
        _ => (0, 0),
    }
}

#[cfg(test)]
#[test]
fn cards_name() {
    for (card, name) in [
        ("ANGLE (Intel, Intel(R) Graphics (0x00007D67) Direct3D11 vs_5_0 ps_5_0, D3D11-32.0.101.8860)", "Intel(R) Graphics"),
        ("ANGLE (Microsoft, Microsoft Basic Render Driver (0x0000008C) Direct3D11 vs_5_0 ps_5_0, D3D11)", "Microsoft Basic Render Driver"),
        ("NVIDIA GeForce RTX 5070", "NVIDIA GeForce RTX 5070"),
        ("", ""),
    ] {
        assert_eq!(card_name(card), name);
    }
}

#[cfg(test)]
#[test]
fn macs_version() {
    for (text, version) in [("15.4.1\n", (15, 4)), ("26.0", (26, 0)), ("27", (27, 0)), ("", (0, 0)), ("x.1", (0, 0)), ("15.x", (0, 0))] {
        assert_eq!(mac_version(text), version, "{text:?}");
    }
}

pub mod apps;
mod areas;
#[cfg(windows)]
mod dialog;
#[cfg(windows)]
pub mod direct3d;
mod fancy;
mod ghost;
#[cfg(windows)]
pub mod graphics;
#[cfg(target_os = "macos")]
mod mac;
mod scene;
pub mod shortcut;

#[cfg(target_os = "macos")]
pub use mac::{ask_before_quit, catch_quit, name_program};

/// Only macOS quits past the window and its close button, and names the program in a menu bar (`mac.rs`).
#[cfg(not(target_os = "macos"))]
pub fn name_program() {}
#[cfg(not(target_os = "macos"))]
pub fn catch_quit() {}
#[cfg(not(target_os = "macos"))]
pub fn ask_before_quit(_work: bool) {}

#[cfg(windows)]
pub use dialog::{Press, ask};
#[cfg(windows)]
pub use direct3d::on as through_direct3d;
pub use fancy::Beauty;
pub use ghost::Ghost;
pub use scene::{Day, FarPart, Lods, PICTURES, Scene3d, Sky, View3d, depth_reversed, find_clip_control};

/// A graphics card of the computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub name: String,
    pub nvidia: bool, // its driver lets a program choose (`ask_card`)
}

/// A place to plug a screen in, of a graphics card or of a program that makes one.
#[cfg(windows)]
struct Output {
    name: String,
    id: String,
    primary: bool, // the screen there is the main one
}

#[cfg(windows)]
fn outputs() -> Vec<Output> {
    // DISPLAY_DEVICEW: an adapter's output, one for each place a screen can be plugged in.
    #[repr(C)]
    struct Device {
        size: u32,
        output: [u16; 32],
        name: [u16; 128],
        flags: u32,
        id: [u16; 128],
        key: [u16; 128],
    }
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn EnumDisplayDevicesW(of: *const u16, n: u32, d: *mut Device, flags: u32) -> i32;
    }
    const PRIMARY: u32 = 4;
    let mut found = Vec::new();
    for n in 0..64 {
        let mut d = Device { size: size_of::<Device>() as u32, output: [0; 32], name: [0; 128], flags: 0, id: [0; 128], key: [0; 128] };
        // SAFETY: the n-th output of all (no adapter named), written into a DISPLAY_DEVICEW whose size is set.
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), n, &mut d, 0) } == 0 {
            break;
        }
        let text = |t: &[u16]| String::from_utf16_lossy(&t[..t.iter().position(|c| *c == 0).unwrap_or(t.len())]);
        found.push(Output { name: text(&d.name), id: text(&d.id), primary: d.flags & PRIMARY != 0 });
    }
    found
}

/// The computer's graphics cards, each once, as the system names them.
#[cfg(windows)]
pub fn cards() -> Vec<Card> {
    let mut found: Vec<Card> = Vec::new();
    for Output { name, id, .. } in outputs() {
        // A real card has the maker's number; remote screens and the like have none.
        if id.starts_with("PCI\\VEN_") && !found.iter().any(|c| c.name == name) {
            found.push(Card { name, nvidia: id.contains("VEN_10DE") });
        }
    }
    found
}

#[cfg(not(windows))]
pub fn cards() -> Vec<Card> {
    Vec::new() // the desktop's own menu chooses («Launch using Discrete Graphics Card»)
}

/// What NVIDIA's driver reads when a program's OpenGL starts, to choose the card: as its own «Run with graphics processor»
/// asks.
#[cfg(windows)]
const CARD_ASKED: &str = "SHIM_MCCOMPAT";

/// Asks for the fast card (or the other) to draw the window: before anything else of the program runs.
#[cfg(windows)]
pub fn ask_card(fast: bool) {
    // SAFETY: on Windows the environment may be changed at any time (the system guards it).
    unsafe { std::env::set_var(CARD_ASKED, if fast { "0x800000001" } else { "0x800000000" }) };
}

/// Whether Direct3D draws the window because OpenGL did not (`direct3d.rs`): only Windows has it.
#[cfg(not(windows))]
pub fn through_direct3d() -> bool {
    false
}

/// Takes that back once the window's OpenGL is there: the programs Modivi starts (the launcher and its game) choose their own.
#[cfg(windows)]
pub fn card_asked() {
    // SAFETY: on Windows the environment may be changed at any time (the system guards it).
    unsafe { std::env::remove_var(CARD_ASKED) };
}

#[cfg(not(windows))]
pub fn ask_card(_fast: bool) {}

#[cfg(not(windows))]
pub fn card_asked() {}

/// The card that draws the window, by its OpenGL. Through Direct3D: "ANGLE (Intel, Intel(R) Graphics (0x00007D67) Direct3D11
/// vs_5_0 ps_5_0, D3D11-32.0.101.8860)", which says more of the driver than its name.
pub fn card(gl: &eframe::glow::Context) -> String {
    use eframe::glow::{self, HasContext as _};
    // SAFETY: the window's context is current (it was just made); a string of the driver's own.
    let name = unsafe { gl.get_parameter_string(glow::RENDERER) };
    name.split('/').next().unwrap_or_default().trim().to_string() // "NVIDIA GeForce RTX …/PCIe/SSE2"
}

/// Only the card's name in that, for the player.
pub fn card_name(card: &str) -> &str {
    let named = |c| str::split_once(str::strip_prefix(c, "ANGLE (")?, ", ")?.1.split(" (0x").next();
    named(card).unwrap_or(card)
}

/// How far the computer's clock was ahead of UTC at the moment `unix` (seconds since 1970), in seconds: with
/// the summer time of that day, as the system's time zone has it. 0 when the system does not say.
#[cfg(windows)]
pub fn local_offset(unix: u64) -> i64 {
    // SYSTEMTIME: year, month, day of the week, day, hour, minute, second, millisecond.
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn SystemTimeToTzSpecificLocalTime(zone: *const u8, utc: *const [u16; 8], local: *mut [u16; 8]) -> i32;
    }
    let [y, mo, d, h, mi, s] = crate::time::civil(unix as i64);
    let utc = [y, mo, 0, d, h, mi, s, 0].map(|v| v as u16);
    let mut local = [0u16; 8];
    // SAFETY: both are SYSTEMTIMEs (eight u16) that live through the call; no zone given means the system's own.
    if unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) } == 0 {
        return 0;
    }
    let [y, mo, _, d, h, mi, s, _] = local;
    crate::time::secs_of(&format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")).map_or(0, |t| t - unix as i64)
}

/// Linux and macOS: the system's C library, asked while drawing, so without starting a program.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn local_offset(unix: u64) -> i64 {
    use std::ffi::{c_char, c_int, c_long};
    // `struct tm`, the same in glibc, musl and macOS on 64 bits: second, minute and so on to the summer time's flag.
    #[repr(C)]
    struct Tm {
        parts: [c_int; 9],
        ahead: c_long, // `tm_gmtoff`
        zone: *const c_char,
    }
    unsafe extern "C" {
        fn tzset();
        fn localtime_r(at: *const i64, out: *mut Tm) -> *mut Tm;
    }
    let at = unix as i64;
    let mut tm = Tm { parts: [0; 9], ahead: 0, zone: std::ptr::null() };
    // SAFETY: `at` (a 64-bit `time_t`) and `tm` live through the call, which writes no more than a `struct tm`; the zone's
    // name is not read. `localtime_r` need not look at the system's time zone by itself: `tzset` does, and Modivi changes
    // no variables of its own environment while it runs.
    let told = unsafe {
        tzset();
        !localtime_r(&at, &mut tm).is_null()
    };
    if told { tm.ahead as i64 } else { 0 }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn local_offset(_unix: u64) -> i64 {
    0
}

// ---------- what the system asks of every window (its accessibility settings) ----------
// Read at start and whenever the window is come back to (`access::System::read`); nothing here is written.

/// One value of Windows' system settings (`SystemParametersInfoW`), of the type the action writes (`param` as the
/// action wants it: mostly 0, a structure's size for some); None if refused.
#[cfg(windows)]
fn system_value<T: Copy>(action: u32, param: u32, mut value: T) -> Option<T> {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, out: *mut std::ffi::c_void, ini: u32) -> i32;
    }
    // SAFETY: each caller passes the type its action writes (a BOOL, a ULONG); `value` lives through the call.
    let ok = unsafe { SystemParametersInfoW(action, param, (&raw mut value).cast(), 0) };
    (ok != 0).then_some(value)
}

/// What a program prints for these arguments, trimmed; None if it is not there or fails.
#[cfg(not(windows))]
fn output(cmd: &str, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(cmd).args(args).output().ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Linux: a key of the desktop portal's appearance settings (`org.freedesktop.appearance`), shared by GNOME, KDE and
/// others: 1 means asked for. Read with `gdbus`, which comes with GLib. None: no portal, or too old for the key.
#[cfg(target_os = "linux")]
fn portal(key: &str) -> Option<u32> {
    let args = ["call", "--session", "--dest", "org.freedesktop.portal.Desktop", "--object-path", "/org/freedesktop/portal/desktop"];
    let text = output("gdbus", &[&args[..], &["--method", "org.freedesktop.portal.Settings.ReadOne", "org.freedesktop.appearance", key]].concat())?;
    // "(<uint32 1>,)", or "(<<uint32 1>>,)" from some versions.
    text.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).nth(1)?.parse().ok()
}

/// Whether the system asks for no animations: Windows' "Animation effects" off, macOS' "Reduce motion" on, or on
/// Linux the portal's "reduced motion" (GNOME's animations off where there is no portal).
pub fn calm() -> bool {
    #[cfg(windows)]
    {
        const SPI_GETCLIENTAREAANIMATION: u32 = 0x1042;
        system_value(SPI_GETCLIENTAREAANIMATION, 0, 1i32) == Some(0)
    }
    #[cfg(target_os = "macos")]
    {
        output("defaults", &["read", "com.apple.universalaccess", "reduceMotion"]).is_some_and(|v| v == "1")
    }
    #[cfg(target_os = "linux")]
    {
        portal("reduced-motion").map_or_else(|| output("gsettings", &["get", "org.gnome.desktop.interface", "enable-animations"]).is_some_and(|v| v == "false"), |v| v == 1)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    false
}

/// Whether the system shows everything in high contrast: a Windows contrast theme, macOS' "Increase contrast", or on
/// Linux the portal's "higher contrast" (GNOME's "High contrast" where there is no portal).
pub fn high_contrast() -> bool {
    #[cfg(windows)]
    {
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct HighContrast {
            size: u32,
            flags: u32,
            scheme: *mut u16,
        }
        const SPI_GETHIGHCONTRAST: u32 = 0x0042;
        const HCF_HIGHCONTRASTON: u32 = 1;
        let size = size_of::<HighContrast>() as u32;
        system_value(SPI_GETHIGHCONTRAST, size, HighContrast { size, flags: 0, scheme: std::ptr::null_mut() }).is_some_and(|h| h.flags & HCF_HIGHCONTRASTON != 0)
    }
    #[cfg(target_os = "macos")]
    {
        output("defaults", &["read", "com.apple.universalaccess", "increaseContrast"]).is_some_and(|v| v == "1")
    }
    #[cfg(target_os = "linux")]
    {
        portal("contrast").map_or_else(|| output("gsettings", &["get", "org.gnome.desktop.a11y.interface", "high-contrast"]).is_some_and(|v| v == "true"), |v| v == 1)
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    false
}

/// How much bigger the system draws its text, on top of the screen's scale: Windows' "Text size" (1.0–2.25), GNOME's
/// "Large text" or text scaling. 1.0 where the system has no such setting (macOS) or does not say.
pub fn text_scale() -> f32 {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[repr(C)]
        struct Guid(u32, u16, u16, [u8; 8]);
        // The first methods of every WinRT object (IUnknown, then IInspectable), and IUISettings2's first own one.
        #[repr(C)]
        struct Table {
            query: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
            add_ref: usize,
            release: unsafe extern "system" fn(*mut c_void) -> u32,
            inspectable: [usize; 3],
            text_scale: unsafe extern "system" fn(*mut c_void, *mut f64) -> i32,
        }
        #[link(name = "combase", kind = "raw-dylib")]
        unsafe extern "system" {
            fn RoInitialize(kind: u32) -> i32;
            fn RoUninitialize();
            fn WindowsCreateString(text: *const u16, len: u32, out: *mut *mut c_void) -> i32;
            fn WindowsDeleteString(text: *mut c_void) -> i32;
            fn RoActivateInstance(class: *mut c_void, out: *mut *mut c_void) -> i32;
        }
        const IUISETTINGS2: Guid = Guid(0xbad8_2401, 0x2721, 0x44f9, [0xbb, 0x91, 0x2b, 0xb2, 0x28, 0xbe, 0x44, 0x2f]);
        let class: Vec<u16> = "Windows.UI.ViewManagement.UISettings".encode_utf16().collect();
        let mut scale = 1.0f64;
        // SAFETY: WinRT's C interface, as its headers have it: the thread joins WinRT (or already has: the window's
        // thread joined it for drag and drop, and then this is refused and not undone); the class's name lives
        // through the call that reads it and is freed after; each object got is released once; the table is laid
        // out as IUISettings2's, whose first own method is TextScaleFactor (Windows 10 and later: else the query fails).
        unsafe {
            let joined = RoInitialize(1) >= 0; // 1: the multithreaded kind, for a thread that has none yet
            let mut name = std::ptr::null_mut();
            if WindowsCreateString(class.as_ptr(), class.len() as u32, &mut name) >= 0 {
                let mut object = std::ptr::null_mut();
                if RoActivateInstance(name, &mut object) >= 0 && !object.is_null() {
                    let table = *(object as *const *const Table);
                    let mut settings = std::ptr::null_mut();
                    if ((*table).query)(object, &IUISETTINGS2, &mut settings) >= 0 && !settings.is_null() {
                        let own = *(settings as *const *const Table);
                        let mut got = 1.0;
                        if ((*own).text_scale)(settings, &mut got) >= 0 {
                            scale = got;
                        }
                        ((*own).release)(settings);
                    }
                    ((*table).release)(object);
                }
                WindowsDeleteString(name);
            }
            if joined {
                RoUninitialize();
            }
        }
        (scale as f32).clamp(1.0, 3.0)
    }
    #[cfg(target_os = "linux")]
    {
        output("gsettings", &["get", "org.gnome.desktop.interface", "text-scaling-factor"]).and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).map_or(1.0, |v| v.clamp(1.0, 3.0))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    1.0
}

/// How long the system keeps its notifications on screen, in seconds (Windows' "Dismiss notifications after"; 5
/// unless changed). None where there is no such setting.
pub fn notice_secs() -> Option<u32> {
    #[cfg(windows)]
    {
        const SPI_GETMESSAGEDURATION: u32 = 0x2016;
        system_value(SPI_GETMESSAGEDURATION, 0, 0u32).filter(|&s| s > 0)
    }
    #[cfg(not(windows))]
    None
}

/// Whether the system helps with the keys or the mouse: Windows' sticky keys, filter keys or mouse keys; macOS' sticky
/// or slow keys; GNOME's sticky, slow or bounce keys, mouse keys or its screen keyboard. Only for the buttons that move
/// the world's map and 3D view (`access::Access::needs`): Modivi has nothing of its own to switch on for it.
pub fn key_help() -> bool {
    #[cfg(windows)]
    {
        // STICKYKEYS, FILTERKEYS and MOUSEKEYS all begin with their size and flags, "on" the lowest; the rest is room.
        const ACTIONS: [(u32, u32); 3] = [(0x003A, 8), (0x0032, 24), (0x0036, 28)]; // SPI_GET…: sticky, filter, mouse keys
        ACTIONS.iter().any(|&(action, size)| {
            let mut buf = [0u32; 7];
            buf[0] = size;
            system_value(action, size, buf).is_some_and(|b| b[1] & 1 != 0)
        })
    }
    #[cfg(target_os = "macos")]
    {
        // The whole domain at once: one program run, before the window's first frame.
        output("defaults", &["read", "com.apple.universalaccess"]).is_some_and(|domain| mac_key_help(&domain))
    }
    #[cfg(target_os = "linux")]
    {
        // GNOME keeps them under /org/gnome/desktop/a11y/ (keyboard/ and applications/), which dconf gives at once.
        // `gsettings list-recursively org.gnome.desktop.a11y` would not: they are not that schema's children. Without
        // dconf's tool, gsettings, a schema at a time.
        match output("dconf", &["dump", "/org/gnome/desktop/a11y/"]) {
            Some(dump) => gnome_key_help(&dump),
            None => {
                // "org.gnome.desktop.a11y.keyboard stickykeys-enable true", a line each.
                let keys = output("gsettings", &["list-recursively", "org.gnome.desktop.a11y.keyboard"]).unwrap_or_default();
                let on = |name: &str| keys.lines().any(|l| l.split_whitespace().skip(1).eq([name, "true"]));
                ["stickykeys-enable", "slowkeys-enable", "bouncekeys-enable", "mousekeys-enable"].iter().any(|k| on(k))
                    || output("gsettings", &["get", "org.gnome.desktop.a11y.applications", "screen-keyboard-enabled"]).is_some_and(|v| v == "true")
            }
        }
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    false
}

/// macOS: sticky or slow keys on, in `defaults read com.apple.universalaccess` (the domain as a property list, a key a
/// line: "    stickyKey = 1;").
#[cfg(any(test, target_os = "macos"))]
fn mac_key_help(domain: &str) -> bool {
    domain.lines().any(|l| matches!(l.trim(), "stickyKey = 1;" | "slowKey = 1;"))
}

/// GNOME: sticky, slow or bounce keys, mouse keys or the screen keyboard on, in `dconf dump /org/gnome/desktop/a11y/`
/// (a "[keyboard]" line, then "stickykeys-enable=true" and so on). It holds only what was changed: all are off unless
/// set, so a key not there is off.
#[cfg(any(test, target_os = "linux"))]
fn gnome_key_help(dump: &str) -> bool {
    const ON: [(&str, &str); 5] = [
        ("keyboard", "stickykeys-enable"),
        ("keyboard", "slowkeys-enable"),
        ("keyboard", "bouncekeys-enable"),
        ("keyboard", "mousekeys-enable"),
        ("applications", "screen-keyboard-enabled"),
    ];
    let mut section = "";
    dump.lines().map(str::trim).any(|l| {
        if let Some(name) = l.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name;
            return false;
        }
        l.split_once('=').is_some_and(|(key, value)| value.trim() == "true" && ON.contains(&(section, key.trim())))
    })
}

/// Whether a screen reader is running: Windows' own flag, which NVDA, JAWS and Narrator raise; VoiceOver's program
/// on macOS; on Linux what the accessibility bus (AT-SPI) says, which Orca sets.
pub fn screen_reader() -> bool {
    #[cfg(windows)]
    {
        const SPI_GETSCREENREADER: u32 = 0x0046;
        system_value(SPI_GETSCREENREADER, 0, 0i32).is_some_and(|on| on != 0)
    }
    #[cfg(target_os = "macos")]
    {
        output("ps", &["-axww", "-o", "comm="]).is_some_and(|list| list.lines().any(|l| l.contains("VoiceOver.app/Contents/MacOS/VoiceOver")))
    }
    #[cfg(target_os = "linux")]
    {
        let args = ["call", "--session", "--dest", "org.a11y.Bus", "--object-path", "/org/a11y/bus", "--method", "org.freedesktop.DBus.Properties.Get", "org.a11y.Status", "ScreenReaderEnabled"];
        output("gdbus", &args).is_some_and(|v| v.contains("true"))
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    false
}

/// The language Windows shows its own windows in: a language id (LANGID).
#[cfg(windows)]
pub fn ui_language() -> u16 {
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: no arguments; returns a language id.
    unsafe { GetUserDefaultUILanguage() }
}

/// Modivi's name for macOS, as `macos/Info.plist` has it.
#[cfg(any(test, target_os = "macos"))]
pub const BUNDLE: &str = "io.github.reoptima.modivi";

/// Linux and macOS: the locale in the environment, the first one set (as programs read it). A program opened
/// from the macOS Finder often has none: then the language chosen in macOS, for Modivi alone or for everything.
#[cfg(not(windows))]
pub fn locale() -> Option<String> {
    let env = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty()));
    #[cfg(target_os = "macos")]
    let env = env.or_else(|| [BUNDLE, "-g"].iter().find_map(|d| mac_language(&output("defaults", &["read", d, "AppleLanguages"])?))).or_else(|| output("defaults", &["read", "-g", "AppleLocale"]));
    env
}

/// The first language in `defaults read … AppleLanguages`: a list, a language a line ("(", "    \"ru-RU\",", …, ")").
#[cfg(any(test, target_os = "macos"))]
pub fn mac_language(list: &str) -> Option<String> {
    list.lines().map(|l| l.trim_matches(|c: char| !c.is_ascii_alphanumeric())).find(|l| !l.is_empty()).map(String::from)
}

/// A file mapped into memory, read-only, for as long as the app runs (the system's fonts: they are then not counted
/// as the program's memory).
#[cfg(windows)]
pub fn map_file(path: &Path) -> Option<&'static [u8]> {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateFileMappingW(file: *mut c_void, attrs: *const c_void, protect: u32, high: u32, low: u32, name: *const u16) -> *mut c_void;
        fn MapViewOfFile(map: *mut c_void, access: u32, high: u32, low: u32, bytes: usize) -> *const c_void;
        fn CloseHandle(h: *mut c_void) -> i32;
    }
    const PAGE_READONLY: u32 = 2;
    const FILE_MAP_READ: u32 = 4;
    let file = std::fs::File::open(path).ok()?;
    let len = usize::try_from(file.metadata().ok()?.len()).ok().filter(|&n| n > 0)?;
    // SAFETY: a read-only mapping of a file we opened; the view keeps the file and the mapping alive after
    // both handles are closed, and it is never unmapped, so the slice stays valid. Windows' fonts are not
    // rewritten while in use.
    unsafe {
        let m = CreateFileMappingW(file.as_raw_handle(), std::ptr::null(), PAGE_READONLY, 0, 0, std::ptr::null());
        if m.is_null() {
            return None;
        }
        let view = MapViewOfFile(m, FILE_MAP_READ, 0, 0, 0);
        CloseHandle(m);
        (!view.is_null()).then(|| std::slice::from_raw_parts(view as *const u8, len))
    }
}

/// A file mapped into memory, read-only, for as long as the app runs (the system's fonts: a colour emoji font on a Mac
/// is 190 MB).
#[cfg(not(windows))]
pub fn map_file(path: &Path) -> Option<&'static [u8]> {
    use std::ffi::{c_int, c_void};
    use std::os::fd::AsRawFd;
    unsafe extern "C" {
        fn mmap(at: *mut c_void, len: usize, protect: c_int, flags: c_int, file: c_int, offset: i64) -> *mut c_void;
    }
    const PROT_READ: c_int = 1;
    const MAP_PRIVATE: c_int = 2;
    let file = std::fs::File::open(path).ok()?;
    let len = usize::try_from(file.metadata().ok()?.len()).ok().filter(|&n| n > 0)?;
    // SAFETY: a read-only mapping of a file we opened, of its whole length; the mapping outlives the file's handle and
    // is never undone, so the slice stays valid. The system's fonts are replaced as new files, not rewritten.
    unsafe {
        let view = mmap(std::ptr::null_mut(), len, PROT_READ, MAP_PRIVATE, file.as_raw_fd(), 0);
        (view as isize != -1).then(|| std::slice::from_raw_parts(view as *const u8, len))
    }
}

/// This thread gives way to the others. `background`: to everything, disk reads included (Windows' background
/// mode, while the game is open or for a long count); else it leaves that mode and runs just under the window.
pub fn give_way(background: bool) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[link(name = "kernel32", kind = "raw-dylib")]
        unsafe extern "system" {
            fn GetCurrentThread() -> *mut c_void;
            fn SetThreadPriority(thread: *mut c_void, priority: i32) -> i32;
        }
        const BACKGROUND_BEGIN: i32 = 0x0001_0000;
        const BACKGROUND_END: i32 = 0x0002_0000;
        const BELOW_NORMAL: i32 = -1;
        // SAFETY: the pseudo handle of this very thread; the calls only change its priority.
        unsafe {
            if background {
                SetThreadPriority(GetCurrentThread(), BACKGROUND_BEGIN);
            } else {
                SetThreadPriority(GetCurrentThread(), BACKGROUND_END); // refused when not in it: nothing to undo
                SetThreadPriority(GetCurrentThread(), BELOW_NORMAL);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = background;
}

// ---------- what the system reads for us ----------

/// The SRV records of `name` from Windows' own resolver: (priority, weight, target, port). None: no answer.
#[cfg(windows)]
pub fn srv(name: &str) -> Option<Vec<(u16, u16, String, u16)>> {
    use std::ffi::c_void;
    #[repr(C)]
    struct SrvData {
        target: *const u16,
        priority: u16,
        weight: u16,
        port: u16,
        pad: u16,
    }
    // DNS_RECORDW, with the SRV part of its union.
    #[repr(C)]
    struct Record {
        next: *mut Record,
        name: *const u16,
        kind: u16,
        len: u16,
        flags: u32,
        ttl: u32,
        reserved: u32,
        srv: SrvData,
    }
    #[link(name = "dnsapi", kind = "raw-dylib")]
    unsafe extern "system" {
        fn DnsQuery_W(name: *const u16, kind: u16, options: u32, extra: *mut c_void, results: *mut *mut Record, reserved: *mut c_void) -> i32;
        fn DnsRecordListFree(list: *mut Record, how: i32);
    }
    const SRV: u16 = 33;
    let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
    let mut list: *mut Record = std::ptr::null_mut();
    // SAFETY: a zero-terminated name and a place for the answer, as the call wants; the answer is freed below.
    let status = unsafe { DnsQuery_W(wide.as_ptr(), SRV, 0, std::ptr::null_mut(), &mut list, std::ptr::null_mut()) };
    if status != 0 || list.is_null() {
        return None;
    }
    let mut found = Vec::new();
    let mut at = list;
    while !at.is_null() {
        // SAFETY: a record of the list Windows gave, valid until it is freed.
        let r = unsafe { &*at };
        if r.kind == SRV && !r.srv.target.is_null() {
            // SAFETY: Windows ends the name with a zero.
            let len = (0..).take_while(|&k| unsafe { *r.srv.target.add(k) } != 0).count();
            // SAFETY: those `len` letters were just read.
            let target = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(r.srv.target, len) });
            found.push((r.srv.priority, r.srv.weight, target, r.srv.port));
        }
        at = r.next;
    }
    // SAFETY: the list DnsQuery_W gave, freed once (1: the whole list).
    unsafe { DnsRecordListFree(list, 1) };
    Some(found)
}

/// Reads a SQLite file with the SQLite that comes with Windows (winsqlite3.dll), loaded only for that. The file
/// is opened read-only: what the launcher has just written (its WAL file) is seen, and nothing of it is changed.
/// `write` is the one way to change one: a few statements in one transaction, all or nothing.
#[cfg(windows)]
pub mod sqlite {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::path::Path;

    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }
    const SEARCH_SYSTEM32: u32 = 0x800; // never a DLL of the same name from another folder
    const READ_ONLY: c_int = 1;
    const ROW: c_int = 100;
    const DONE: c_int = 101;

    type Open = unsafe extern "system" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
    type Prepare = unsafe extern "system" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
    type Wait = unsafe extern "system" fn(*mut c_void, c_int) -> c_int;
    type Step = unsafe extern "system" fn(*mut c_void) -> c_int;
    type Count = unsafe extern "system" fn(*mut c_void) -> c_int;
    type Text = unsafe extern "system" fn(*mut c_void, c_int) -> *const c_char;

    /// Every row the query gives, each column as text ("" for none); None if the file or the query fails.
    pub fn rows(path: &Path, sql: &str) -> Option<Vec<Vec<String>>> {
        let (name, sql) = (CString::new(path.to_str()?).ok()?, CString::new(sql).ok()?);
        let dll: Vec<u16> = "winsqlite3.dll\0".encode_utf16().collect();
        // SAFETY: the functions are SQLite's, called as its C interface says; every pointer passed lives through
        // the call, and the library is freed only after the statement and the connection are closed.
        unsafe {
            let lib = LoadLibraryExW(dll.as_ptr(), std::ptr::null_mut(), SEARCH_SYSTEM32);
            if lib.is_null() {
                return None;
            }
            let get = |f: &CStr| GetProcAddress(lib, f.as_ptr());
            let found = [
                get(c"sqlite3_open_v2"),
                get(c"sqlite3_busy_timeout"),
                get(c"sqlite3_prepare_v2"),
                get(c"sqlite3_step"),
                get(c"sqlite3_column_count"),
                get(c"sqlite3_column_text"),
                get(c"sqlite3_finalize"),
                get(c"sqlite3_close"),
            ];
            if found.iter().any(|f| f.is_null()) {
                FreeLibrary(lib);
                return None;
            }
            let open: Open = std::mem::transmute(found[0]);
            let wait: Wait = std::mem::transmute(found[1]);
            let prepare: Prepare = std::mem::transmute(found[2]);
            let step: Step = std::mem::transmute(found[3]);
            let count: Count = std::mem::transmute(found[4]);
            let text: Text = std::mem::transmute(found[5]);
            let finalize: Step = std::mem::transmute(found[6]);
            let close: Step = std::mem::transmute(found[7]);
            let mut out = None;
            let mut db = std::ptr::null_mut();
            if open(name.as_ptr(), &mut db, READ_ONLY, std::ptr::null()) == 0 {
                wait(db, 1000); // the launcher may be writing just now
                let mut stmt = std::ptr::null_mut();
                if prepare(db, sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) == 0 {
                    let n = count(stmt);
                    let mut rows = Vec::new();
                    let mut last = step(stmt);
                    while last == ROW {
                        rows.push((0..n).map(|c| text(stmt, c)).map(|t| if t.is_null() { String::new() } else { CStr::from_ptr(t).to_string_lossy().into_owned() }).collect());
                        last = step(stmt);
                    }
                    out = (last == DONE).then_some(rows);
                    finalize(stmt);
                }
            }
            close(db); // also after a failed open: SQLite may have made a handle all the same
            FreeLibrary(lib);
            out
        }
    }
}

/// Writing a SQLite file: Modrinth App's list of instances, while it is closed.
#[cfg(windows)]
pub mod sqlite_write {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::path::Path;

    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }
    const SEARCH_SYSTEM32: u32 = 0x800;
    const READ_WRITE: c_int = 2; // an existing file only: never made anew
    const DONE: c_int = 101;
    const TRANSIENT: isize = -1; // SQLite copies the bound text at once

    /// A value bound into a statement.
    pub enum Val {
        Text(String),
        Int(i64),
        Null,
    }

    type Open = unsafe extern "system" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
    type Exec = unsafe extern "system" fn(*mut c_void, *const c_char, *const c_void, *const c_void, *mut *mut c_char) -> c_int;
    type Prepare = unsafe extern "system" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
    type Wait = unsafe extern "system" fn(*mut c_void, c_int) -> c_int;
    type Step = unsafe extern "system" fn(*mut c_void) -> c_int;
    type BindText = unsafe extern "system" fn(*mut c_void, c_int, *const c_char, c_int, isize) -> c_int;
    type BindInt = unsafe extern "system" fn(*mut c_void, c_int, i64) -> c_int;
    type BindNull = unsafe extern "system" fn(*mut c_void, c_int) -> c_int;
    type Message = unsafe extern "system" fn(*mut c_void) -> *const c_char;

    /// Runs `statements` (each with its values) in one transaction on the existing database `path`, its foreign keys
    /// on (a row taken away takes its own rows with it): all of them, or, on the first failure, none.
    pub fn write(path: &Path, statements: &[(&str, Vec<Val>)]) -> Result<(), String> {
        let name = CString::new(path.to_str().ok_or("path")?).map_err(|e| e.to_string())?;
        let dll: Vec<u16> = "winsqlite3.dll\0".encode_utf16().collect();
        // SAFETY: the functions are SQLite's, called as its C interface says; every pointer passed lives through the
        // call (bound text is copied by SQLite: TRANSIENT), and the library is freed only after the statements and
        // the connection are closed.
        unsafe {
            let lib = LoadLibraryExW(dll.as_ptr(), std::ptr::null_mut(), SEARCH_SYSTEM32);
            if lib.is_null() {
                return Err("winsqlite3.dll".into());
            }
            let get = |f: &CStr| GetProcAddress(lib, f.as_ptr());
            let found = [
                get(c"sqlite3_open_v2"),
                get(c"sqlite3_exec"),
                get(c"sqlite3_prepare_v2"),
                get(c"sqlite3_busy_timeout"),
                get(c"sqlite3_step"),
                get(c"sqlite3_finalize"),
                get(c"sqlite3_bind_text"),
                get(c"sqlite3_bind_int64"),
                get(c"sqlite3_bind_null"),
                get(c"sqlite3_errmsg"),
                get(c"sqlite3_close"),
            ];
            if found.iter().any(|f| f.is_null()) {
                FreeLibrary(lib);
                return Err("winsqlite3.dll".into());
            }
            let open: Open = std::mem::transmute(found[0]);
            let exec: Exec = std::mem::transmute(found[1]);
            let prepare: Prepare = std::mem::transmute(found[2]);
            let wait: Wait = std::mem::transmute(found[3]);
            let step: Step = std::mem::transmute(found[4]);
            let finalize: Step = std::mem::transmute(found[5]);
            let bind_text: BindText = std::mem::transmute(found[6]);
            let bind_int: BindInt = std::mem::transmute(found[7]);
            let bind_null: BindNull = std::mem::transmute(found[8]);
            let message: Message = std::mem::transmute(found[9]);
            let close: Step = std::mem::transmute(found[10]);
            let mut db = std::ptr::null_mut();
            let said = |db: *mut c_void| {
                let m = message(db);
                if m.is_null() { String::from("sqlite") } else { CStr::from_ptr(m).to_string_lossy().into_owned() }
            };
            let run = |db: *mut c_void, sql: &CStr| exec(db, sql.as_ptr(), std::ptr::null(), std::ptr::null(), std::ptr::null_mut()) == 0;
            let result = (|| {
                if open(name.as_ptr(), &mut db, READ_WRITE, std::ptr::null()) != 0 {
                    return Err(said(db));
                }
                wait(db, 3000);
                if !run(db, c"PRAGMA foreign_keys = ON") || !run(db, c"BEGIN IMMEDIATE") {
                    return Err(said(db));
                }
                for (sql, vals) in statements {
                    let sql = CString::new(*sql).map_err(|e| e.to_string())?;
                    let mut stmt = std::ptr::null_mut();
                    if prepare(db, sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) != 0 {
                        return Err(said(db));
                    }
                    let mut texts = Vec::new();
                    for (k, v) in vals.iter().enumerate() {
                        let at = k as c_int + 1;
                        match v {
                            Val::Text(t) => {
                                texts.push(CString::new(t.as_str()).map_err(|e| e.to_string())?);
                                let t = texts.last().map_or(std::ptr::null(), |t| t.as_ptr());
                                bind_text(stmt, at, t, -1, TRANSIENT);
                            }
                            Val::Int(i) => {
                                bind_int(stmt, at, *i);
                            }
                            Val::Null => {
                                bind_null(stmt, at);
                            }
                        }
                    }
                    let done = step(stmt) == DONE;
                    finalize(stmt);
                    if !done {
                        return Err(said(db));
                    }
                }
                if run(db, c"COMMIT") { Ok(()) } else { Err(said(db)) }
            })();
            if result.is_err() && !db.is_null() {
                run(db, c"ROLLBACK");
            }
            close(db);
            FreeLibrary(lib);
            result
        }
    }
}

#[cfg(test)]
mod any_system {
    use super::*;

    /// The clock's offset is that of a time zone there is, and on Linux and macOS what `date` says, in winter and in summer.
    #[test]
    fn offset_of_the_clock() {
        for at in [1_768_478_400, 1_784_116_800] {
            // The middle of January and of July 2026.
            let ahead = local_offset(at);
            assert!(ahead % 900 == 0 && ahead.abs() <= 14 * 3600, "{ahead}");
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            {
                let when = if cfg!(target_os = "macos") { ["-r".to_string(), at.to_string()] } else { ["-d".to_string(), format!("@{at}")] };
                let said = output("date", &[&when[0], &when[1], "+%z"]).unwrap();
                let sign = if ahead < 0 { '-' } else { '+' };
                assert_eq!(said, format!("{sign}{:02}{:02}", ahead.abs() / 3600, ahead.abs() / 60 % 60));
            }
        }
    }

    /// Help with the keys, read from one answer of the system's tool: a key on, off, or under another section.
    #[test]
    fn key_help_from_one_answer() {
        let mac = "{\n    closeViewScrollWheelToggle = 0;\n    slowKey = 0;\n    stickyKey = 1;\n}";
        assert!(mac_key_help(mac));
        assert!(!mac_key_help(&mac.replace("stickyKey = 1", "stickyKey = 0")));
        assert!(!mac_key_help(""), "nothing set");
        let gnome = "[applications]\nscreen-reader-enabled=true\n\n[keyboard]\nenable=true\nslowkeys-enable=false\n";
        assert!(!gnome_key_help(gnome), "the screen reader and the keyboard's own switch are not help with the keys");
        assert!(gnome_key_help(&gnome.replace("slowkeys-enable=false", "slowkeys-enable=true")));
        assert!(gnome_key_help("[applications]\nscreen-keyboard-enabled=true\n"));
        assert!(!gnome_key_help("[mouse]\nmousekeys-enable=true\n"), "only the keyboard's");
        assert!(!gnome_key_help(""), "nothing changed");
    }

    /// The Downloads folder as a Linux desktop names it in its language, a whole path, or none: the line of the
    /// file that names it, not a comment or a longer key; "$HOME" alone means no such folder.
    #[test]
    fn the_desktops_downloads_folder() {
        let home = Path::new("/home/a");
        let text = "# XDG_DOWNLOAD_DIR=\"$HOME/old\"\nXDG_DESKTOP_DIR=\"$HOME/Рабочий стол\"\nXDG_DOWNLOAD_DIRS=\"$HOME/x\"\nXDG_DOWNLOAD_DIR=\"$HOME/Загрузки\"\n";
        assert_eq!(user_dir(text, "XDG_DOWNLOAD_DIR", home), Some(home.join("Загрузки")));
        assert_eq!(user_dir("XDG_DOWNLOAD_DIR=\"/data/dl\"", "XDG_DOWNLOAD_DIR", home), Some(PathBuf::from("/data/dl")));
        for none in ["XDG_DOWNLOAD_DIR=\"$HOME/\"", "XDG_DOWNLOAD_DIR=\"$HOME\"", "XDG_MUSIC_DIR=\"$HOME/m\"", "XDG_DOWNLOAD_DIR=\"dl\""] {
            assert_eq!(user_dir(none, "XDG_DOWNLOAD_DIR", home), None, "{none}");
        }
        assert!(downloads().is_absolute(), "{}", downloads().display());
    }

    /// Linux: which program is the game in a folder, by its command line and its working folder. Java working there
    /// (Prism Launcher names the folder no other way) or naming it (`--gameDir`, the libraries), even through `..` or
    /// with `/` at the end. Not another folder, even one whose name starts the same, or the folder above the game
    /// (ATLauncher is Java itself); and no program but Java, wherever it works and whatever it names.
    #[test]
    fn who_is_the_game() {
        let line = |args: &[&str]| -> Vec<u8> { args.iter().flat_map(|a| a.bytes().chain([0])).collect() };
        let prism = folder_names(Path::new("/home/a/.local/share/PrismLauncher/instances/Pack/minecraft"));
        let prism_game = line(&[
            "/usr/lib/jvm/java-21-openjdk/bin/java",
            "-Xmx4096m",
            "-Djava.library.path=/home/a/.local/share/PrismLauncher/instances/Pack/natives",
            "-cp",
            "/home/a/.local/share/PrismLauncher/libraries/a.jar:/home/a/.local/share/PrismLauncher/libraries/b.jar",
            "org.prismlauncher.EntryPoint",
        ]);
        assert!(is_game(&prism_game, &prism, || true));
        assert!(!is_game(&prism_game, &prism, || false), "Prism names the game folder only as the working folder");

        let official = folder_names(Path::new("/home/a/.minecraft"));
        let official_game = line(&[
            "/home/a/.minecraft/runtime/java-runtime-delta/linux/java-runtime-delta/bin/java",
            "-Djava.library.path=/home/a/.minecraft/bin/4f1e",
            "-cp",
            "/home/a/.minecraft/libraries/a.jar:/home/a/.minecraft/versions/26.3/26.3.jar",
            "net.minecraft.client.main.Main",
            "--gameDir",
            "/home/a/.minecraft",
        ]);
        assert!(is_game(&official_game, &official, || false));
        assert!(!is_game(&official_game, &prism, || false), "another game's folder");
        assert!(!is_game(&prism_game, &official, || false), "another game's folder");
        for (args, open) in [
            (&["java", "--gameDir", "/home/a/.minecraft/"][..], true),
            (&["java", "-Djava.library.path=/home/a/.minecraft/bin/4f1e"], true),
            (&["java", "-cp", "/home/a/x.jar:/home/a/.minecraft/libraries/a.jar"], true),
            (&["java", "--gameDir", "/home/a/.var/app/com.mojang.Minecraft/data/../../../../.minecraft"], true),
            (&["java", "--gameDir", "/home/a/./.minecraft"], true),
            (&["java", "--gameDir", "/home/a/.minecraft2"], false),
            (&["java", "--gameDir", "/home/a/.minecraft/../.minecraft-old"], false),
            (&["java", "--gameDir", "/home/a"], false),
            (&["java", "-jar", "mods/a.jar"], false),
        ] {
            assert_eq!(is_game(&line(args), &official, || false), open, "{args:?}");
        }
        let flatpak = folder_names(Path::new("/home/a/.var/app/com.mojang.Minecraft/.minecraft"));
        let flatpak_game = line(&["/app/jre/bin/java", "-cp", "/home/a/.var/app/com.mojang.Minecraft/data/../.minecraft/libraries/a.jar"]);
        assert!(is_game(&flatpak_game, &flatpak, || false));

        let atl = folder_names(Path::new("/home/a/.local/share/atlauncher/instances/Pack"));
        let atlauncher = line(&["/usr/bin/java", "-jar", "/opt/atlauncher/ATLauncher.jar", "--working-dir=/home/a/.local/share/atlauncher/"]);
        assert!(!is_game(&atlauncher, &atl, || false), "the launcher above its games");

        for other in [&["/usr/bin/bash"][..], &["/usr/bin/nautilus", "/home/a/.minecraft"], &["/home/a/Modivi/modivi", "--gameDir", "/home/a/.minecraft"], &[]] {
            assert!(!is_game(&line(other), &official, || unreachable!("asked where {other:?} works")), "{other:?}");
        }
    }
}

/// Linux and macOS: the game seen among the programs really running.
#[cfg(all(test, any(target_os = "linux", target_os = "macos")))]
mod running {
    use super::*;
    use std::io::Read;
    use std::process::{Child, Command, Stdio};

    /// A Java program working in the game folder is the game, as Prism Launcher starts it, whether it or Modivi went
    /// there through a link; so is one naming the folder through `..`. Java elsewhere, or another program in the folder,
    /// is not. No JDK is needed: a program is listed by the name it was started with, so the shell started as `java`
    /// stands in for it.
    #[test]
    fn a_java_in_the_game_folder_is_the_game() {
        let dir = crate::testkit::temp("os-cwd");
        let root = dir.join("instances/Pack/minecraft");
        std::fs::create_dir_all(&root).unwrap();
        let link = dir.join("game");
        std::os::unix::fs::symlink(&root, &link).unwrap();
        let java = dir.join("bin/java");
        std::fs::create_dir_all(java.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink("/bin/sh", &java).unwrap();
        // The shell says that it runs, then waits for its input to close; what follows "-c …" it does not read. Its word
        // is waited for: macOS's /bin/sh starts bash in its own place, and for that moment has no command line to ask.
        // It starts nothing in a child, which would be listed as java too, and for a moment outlive it.
        let start = |program: &Path, at: &Path, args: &[&str]| -> Child {
            let mut shell = Command::new(program);
            shell.args(["-c", "echo; read end"]).args(args).current_dir(at).stdin(Stdio::piped()).stdout(Stdio::piped());
            let mut shell = shell.spawn().unwrap();
            shell.stdout.as_mut().unwrap().read_exact(&mut [0]).unwrap();
            shell
        };
        // Asked while the program runs, then it is stopped (before any assert, so none is left running).
        let look = |what: &str, mut program: Child, names: &[&Path]| -> Vec<(String, bool)> {
            let seen = names.iter().map(|n| (format!("{what}, asked as {}", n.display()), game_running(n, Path::new("")))).collect();
            let _ = program.kill();
            let _ = program.wait();
            seen
        };
        let before = game_running(&root, Path::new(""));
        let through = format!("{}/instances/Pack/../Pack/minecraft", dir.display());
        let open = [
            look("java in the game, gone to through a link", start(&java, &link, &[]), &[&root, &link]),
            look("java naming the game through ..", start(&java, &dir, &["--gameDir", &through]), &[&root]),
        ]
        .concat();
        let above = dir.join("instances");
        let mut not = look("java above the game", start(&java, &above, &[]), &[&root, &above]);
        let listed = not.pop().unwrap().1;
        not.extend(look("a shell in the game", start(Path::new("/bin/sh"), &root, &[]), &[&root]));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!before, "nothing runs yet");
        for (what, seen) in open {
            assert!(seen, "{what}: the game is not seen");
        }
        assert!(listed, "java above the game is listed, only not as this game");
        for (what, seen) in not {
            assert!(!seen, "{what}: taken for the game");
        }
    }
}

#[cfg(all(test, windows))] // its tests are of what comes with Windows: SQLite, the window for picking files, the antivirus
mod tests {
    use super::*;
    /// The room left on a disk: this system tells it, and what `df` says is read past any names with spaces.
    #[test]
    fn room_on_the_disk() {
        assert!(free_space(&std::env::temp_dir()).is_some_and(|n| n > 0));
        assert_eq!(free_space(Path::new("no/such/folder/anywhere")), None);
        let said = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/my disk 2 1000 400 600 40% /Volumes/My 5 6 7%\n";
        assert_eq!(df_free(said), Some(600 << 10));
        assert_eq!(df_free("df: x: No such file or directory\n"), None);
    }


    /// A game folder deep on the disk, past the 260 characters Windows' older functions stop at: a file there is replaced
    /// whole, keeps the one displaced, and the room is told. (Restart Manager takes no such path in any form: `game_probe`
    /// then goes by whether the jars are held at all.)
    #[test]
    fn a_path_past_the_limit() {
        let root = crate::testkit::temp("os-deep");
        let dir = root.join("a".repeat(100)).join("b".repeat(100)).join("c".repeat(100));
        std::fs::create_dir_all(&dir).unwrap();
        let (file, new, old) = (dir.join("options.txt"), dir.join("new"), dir.join("old"));
        std::fs::write(&file, "one").unwrap();
        std::fs::write(&new, "two").unwrap();
        same_rights(&file, &new).unwrap();
        replace_kept(&file, &new, &old).unwrap();
        assert_eq!((std::fs::read_to_string(&file).unwrap(), std::fs::read_to_string(&old).unwrap()), ("two".into(), "one".into()));
        assert!(free_space(&dir).is_some_and(|n| n > 0));
    }

    /// The libraries a program (a PE file) needs to start, by name, as its import tables have them: those loaded with it
    /// and those it asks for later. A name is 32 bits into the file as it lies in memory: `at` finds it in the file.
    fn imports(exe: &[u8]) -> Vec<String> {
        let n = |at: usize| u32::from_le_bytes(exe[at..at + 4].try_into().unwrap()) as usize;
        let pe = n(0x3c);
        let (sections, optional) = (n(pe + 4) >> 16, n(pe + 20) & 0xffff);
        assert_eq!((&exe[pe..pe + 4], n(pe + 24) & 0xffff), (&b"PE\0\0"[..], 0x20b), "a 64-bit program");
        let at = |rva: usize| {
            let part = (0..sections).map(|k| pe + 24 + optional + 40 * k).find(|&s| (n(s + 12)..n(s + 12) + n(s + 16)).contains(&rva)).unwrap();
            rva - n(part + 12) + n(part + 20)
        };
        let mut out = Vec::new();
        // The two tables (number 1, a row of 20 bytes, and number 13, of 32), and where in a row the name is.
        for (table, row, name) in [(1, 20, 12), (13, 32, 4)] {
            let start = n(pe + 24 + 112 + 8 * table);
            let mut k = if start == 0 { continue } else { at(start) };
            while n(k + name) != 0 {
                let from = at(n(k + name));
                out.push(exe[from..].iter().take_while(|&&b| b != 0).map(|&b| (b as char).to_ascii_lowercase()).collect());
                k += row;
            }
        }
        out
    }

    /// Modivi is one file that opens on any Windows 10 or later with nothing else installed: it needs only the
    /// libraries each of them has, Windows Server too. Not those of the Visual C++ Redistributable (`vcruntime140.dll`),
    /// nor `wscapi.dll`: where one is missing, the program does not start. One needed only for something is looked for
    /// then (`system_function`). `MODIVI_EXE` names the program to look at (`.github/workflows/build.yml`: the one to be
    /// released); else it is this one, with the tests.
    #[test]
    fn only_libraries_every_windows_has() {
        const HAS: [&str; 25] = [
            "advapi32.dll", "api-ms-win-core-synch-l1-2-0.dll", "api-ms-win-core-winrt-l1-1-0.dll", "api-ms-win-core-winrt-string-l1-1-0.dll",
            "bcryptprimitives.dll", "combase.dll", "crypt32.dll", "dnsapi.dll", "dwmapi.dll", "gdi32.dll", "imm32.dll", "kernel32.dll",
            "ntdll.dll", "ole32.dll", "oleaut32.dll", "opengl32.dll", "rstrtmgr.dll", "secur32.dll", "shell32.dll", "shlwapi.dll", "uiautomationcore.dll",
            "user32.dll", "userenv.dll", "uxtheme.dll", "ws2_32.dll",
        ];
        let named = std::env::var_os("MODIVI_EXE").map(PathBuf::from);
        let released = named.is_some();
        let needs = imports(&std::fs::read(named.unwrap_or_else(|| std::env::current_exe().unwrap())).unwrap());
        assert!(needs.iter().any(|d| d == "kernel32.dll") && needs.len() > 10, "read whole: {needs:?}");
        // Built without `+crt-static`, as plain `cargo test` is, the tests take the C library of this computer.
        let c = |d: &str| !released && !cfg!(target_feature = "crt-static") && (d == "vcruntime140.dll" || d.starts_with("api-ms-win-crt-"));
        let strange: Vec<&String> = needs.iter().filter(|d| !HAS.contains(&d.as_str()) && !c(d)).collect();
        assert!(strange.is_empty(), "not on every Windows: {strange:?}");
    }

    /// The installer looks for the very mark an open Modivi has, and puts the exe where the update will find it.
    #[test]
    fn the_installer_knows_modivi() {
        let script = include_str!("../../installer/modivi.iss");
        let has = |line: &str| script.lines().any(|l| l == line);
        assert!(has(&format!("AppMutex={OPEN_MARK}")));
        assert!(has("AppId=Reoptima.Modivi") && has(r"DefaultDirName={userpf}\Modivi"), "for ever: installed ones are found by these");
        assert!(crate::i18n::LANGS.len() == script.lines().filter(|l| l.contains("MessagesFile:")).count(), "every language of the window");
    }

    /// The exe says what it is in its Properties, asked the way Explorer asks. Of a test version (0.1.1-beta.1) the
    /// numbers are 0.1.1.0 with the mark of one, and the words are whole. `MODIVI_EXE`: as above.
    #[test]
    fn the_exe_says_what_it_is() {
        let exe = std::env::var_os("MODIVI_EXE").map_or_else(|| std::env::current_exe().unwrap(), PathBuf::from);
        let value = |name: &str, bytes: bool| exe_value(&exe, name, bytes).unwrap_or_else(|| panic!("no {name} in {}", exe.display()));
        assert_eq!(value("\\VarFileInfo\\Translation", true), [0x0409, 0x04B0]);
        let said = |name: &str| String::from_utf16(&value(&format!("\\StringFileInfo\\040904B0\\{name}"), false)).unwrap().trim_end_matches('\0').to_string();
        let version = env!("CARGO_PKG_VERSION");
        assert_eq!([said("ProductName"), said("CompanyName"), said("OriginalFilename")], ["Modivi", "Reoptima", "Modivi.exe"]);
        assert_eq!([said("FileVersion"), said("ProductVersion")], [version, version]);
        assert_eq!(exe_version(&exe).as_deref(), Some(version));
        assert_eq!(exe_version(Path::new("no such.exe")), None);
        assert!(said("FileDescription").contains("Minecraft") && said("LegalCopyright").contains("GPL-3.0-or-later"));
        let fixed = value("\\", true);
        let number = |part: &str| part.parse::<u16>().unwrap();
        let core = [env!("CARGO_PKG_VERSION_MAJOR"), env!("CARGO_PKG_VERSION_MINOR"), env!("CARGO_PKG_VERSION_PATCH")].map(number);
        // Each number's low half comes first: 0.1.2.0 lies as 1, 0, 0, 2.
        for at in [4, 8] {
            assert_eq!(fixed[at..at + 4], [core[1], core[0], 0, core[2]]);
        }
        assert_eq!(fixed[14] & 2 != 0, !env!("CARGO_PKG_VERSION_PRE").is_empty(), "the mark of a test version");
    }

    /// A library or a function this Windows has not is no answer, not a program that does not start.
    #[test]
    fn a_missing_library_is_no_answer() {
        assert!(system_function("kernel32.dll", c"GetTickCount64").is_some());
        assert!(system_function("kernel32.dll", c"NoSuchFunctionOfWindows").is_none());
        assert!(system_function("modivi-no-such-library.dll", c"GetTickCount64").is_none());
        assert_eq!(antivirus().is_some(), system_function("wscapi.dll", c"WscGetSecurityProviderHealth").is_some());
    }

    /// A real Java program holding a mod open, as the game's class loader does, is the game. Needs a Java that runs a
    /// source file (a JDK, Java 11 or newer): `MODIVI_JAVA=<path to java.exe> cargo test -- --ignored held_by_java`.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs a Java, named by MODIVI_JAVA"]
    fn held_by_java_is_the_game() {
        let Some(java) = std::env::var_os("MODIVI_JAVA") else { return eprintln!("MODIVI_JAVA is not set") };
        let root = crate::testkit::temp("os-java");
        std::fs::create_dir_all(root.join("mods")).unwrap();
        let jar = root.join("mods/a.jar");
        crate::testkit::zip(&jar, &[("fabric.mod.json", "{}")]);
        let hold = "public class Hold { public static void main(String[] a) throws Exception {
            try (var j = new java.util.jar.JarFile(a[0])) { j.getEntry(\"fabric.mod.json\"); Thread.sleep(60000); } } }";
        std::fs::write(root.join("Hold.java"), hold).unwrap();
        assert!(!game_running(&root, Path::new("")));
        let mut game = std::process::Command::new(java).arg(root.join("Hold.java")).arg(&jar).spawn().unwrap();
        let held = (0..200).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(100));
            holders(&root, Path::new("")).is_some_and(|h| !h.is_empty())
        });
        let open = game_running(&root, Path::new(""));
        let _ = game.kill();
        let _ = game.wait();
        assert!(held && open, "held {held}, open {open}");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn temporary_and_uncertain_jar_holders() {
        use std::fs::{self, OpenOptions};
        use std::os::windows::fs::OpenOptionsExt;
        let root = crate::testkit::temp("game-jar-probe");
        let jar = root.join("server.jar");
        let other = root.join("other.jar");
        fs::write(&jar, "test").unwrap();
        fs::write(&other, "test").unwrap();
        let lock = || OpenOptions::new().read(true).share_mode(0).open(&jar).unwrap();
        let held = lock();
        assert!(!game_probe(&root, &other, |_| panic!("another profile")));
        assert!(game_probe(&root, &jar, |_| {
            drop(held);
            Some(vec![Some("javaw.exe".into())])
        }));
        for answer in [None, Some(vec![None]), Some(vec![])] {
            let held = lock();
            assert!(!game_probe(&root, &jar, |files| {
                assert_eq!(files, std::slice::from_ref(&jar));
                drop(held);
                answer
            }));
        }
        let held = lock();
        assert!(game_running(&root, &jar), "persistent exclusive lock");
        assert!(game_probe(&root, &jar, |_| None));
        drop(held);
        let range = std::fs::File::open(&jar).unwrap();
        range.try_lock().unwrap();
        assert!(game_running(&root, &jar), "persistent byte range lock");
        drop(range);
        assert!(!game_running(&root, &jar));
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(windows)]
    #[test]
    fn java_is_the_game() {
        assert!(is_java(Path::new(r"C:\Program Files\Zulu\bin\javaw.exe")));
        assert!(is_java(Path::new(r"C:\runtime\java-runtime-epsilon\bin\JAVA.EXE")));
        assert!(!is_java(Path::new(r"C:\ProgramData\Microsoft\Windows Defender\Platform\4.18\MsMpEng.exe")));
        assert!(!is_java(Path::new(r"D:\Modivi.exe")));
    }

    /// A plain file is no threat to whatever antivirus there is (or none), and stays where it is.
    #[test]
    fn a_plain_file_is_no_threat() {
        let dir = crate::testkit::temp("os-scan");
        let file = dir.join(".a.jar.part");
        std::fs::write(&file, b"a plain file").unwrap();
        assert_ne!(scan(&file), Scan::Danger);
        assert!(file.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A transaction on a database file: all of it goes in, or, when one statement fails, none of it; a missing file
    /// is not made; a row taken away takes its own rows with it (foreign keys on).
    #[cfg(windows)]
    #[test]
    fn sqlite_writes_all_or_nothing() {
        use sqlite_write::{Val, write};
        let dir = crate::testkit::temp("os-sqlite-write");
        let db = dir.join("a.db");
        assert!(write(&db, &[("CREATE TABLE t (a TEXT)", vec![])]).is_err(), "no file, nothing made");
        assert!(!db.exists());
        std::fs::write(&db, b"").unwrap();
        write(&db, &[("CREATE TABLE p (id TEXT PRIMARY KEY)", vec![]), ("CREATE TABLE c (p TEXT REFERENCES p(id) ON DELETE CASCADE, n INTEGER, x TEXT)", vec![])]).unwrap();
        write(&db, &[("INSERT INTO p VALUES (?)", vec![Val::Text("один".into())]), ("INSERT INTO c VALUES (?, ?, ?)", vec![Val::Text("один".into()), Val::Int(7), Val::Null])]).unwrap();
        assert!(write(&db, &[("INSERT INTO p VALUES (?)", vec![Val::Text("два".into())]), ("INSERT INTO nowhere VALUES (1)", vec![])]).is_err());
        assert_eq!(sqlite::rows(&db, "SELECT id FROM p").unwrap(), vec![vec!["один".to_string()]], "the failed one left nothing");
        assert_eq!(sqlite::rows(&db, "SELECT p, n, x FROM c").unwrap(), vec![vec!["один".to_string(), "7".into(), String::new()]]);
        write(&db, &[("DELETE FROM p WHERE id = ?", vec![Val::Text("один".into())])]).unwrap();
        assert!(sqlite::rows(&db, "SELECT * FROM c").unwrap().is_empty(), "its rows went with it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn sqlite_reads() {
        // A database in memory: Windows' SQLite answers, with text, numbers and nothing.
        let rows = sqlite::rows(Path::new(":memory:"), "SELECT 1, NULL, 'текст' UNION ALL SELECT 2, 'b', ''").unwrap();
        assert_eq!(rows, vec![vec!["1".to_string(), String::new(), "текст".into()], vec!["2".into(), "b".into(), String::new()]]);
        // A missing file (opened read-only, it is not made) and a broken query give nothing.
        let dir = crate::testkit::temp("launchers-sqlite");
        assert!(sqlite::rows(&dir.join("none.db"), "SELECT 1").is_none());
        assert!(!dir.join("none.db").exists());
        assert!(sqlite::rows(Path::new(":memory:"), "SELECT FROM").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The window for picking files opens and closes as «Отмена» closes it, never seen: it opens on a desktop of its
    /// own, which is never shown, and is found there among the windows of this process by its title.
    #[test]
    fn picker_opens_and_closes() {
        use std::ffi::c_void;
        #[link(name = "user32", kind = "raw-dylib")]
        unsafe extern "system" {
            fn CreateDesktopW(name: *const u16, device: *const u16, mode: *const c_void, flags: u32, access: u32, attrs: *const c_void) -> isize;
            fn SetThreadDesktop(desk: isize) -> i32;
            fn CloseDesktop(desk: isize) -> i32;
            fn EnumDesktopWindows(desk: isize, each: unsafe extern "system" fn(isize, isize) -> i32, data: isize) -> i32;
            fn GetWindowThreadProcessId(w: isize, pid: *mut u32) -> u32;
            fn GetWindowTextW(w: isize, text: *mut u16, max: i32) -> i32;
            fn PostMessageW(w: isize, msg: u32, wp: usize, lp: isize) -> i32;
        }
        /// Each window of this process on the desktop, with its title.
        unsafe extern "system" fn each(w: isize, data: isize) -> i32 {
            let (mut pid, mut text) = (0, [0u16; 64]);
            // SAFETY: `w` comes from EnumDesktopWindows; `pid` and `text` outlive the calls, `text` holds 64.
            let n = unsafe {
                GetWindowThreadProcessId(w, &mut pid);
                GetWindowTextW(w, text.as_mut_ptr(), 64)
            };
            if pid == std::process::id() {
                // SAFETY: `data` is the test's `Vec`, alive and not used elsewhere until EnumDesktopWindows returns.
                unsafe { &mut *(data as *mut Vec<(isize, String)>) }.push((w, String::from_utf16_lossy(&text[..n.max(0) as usize])));
            }
            1
        }
        const GENERIC_ALL: u32 = 0x1000_0000;
        const WM_CLOSE: u32 = 0x0010;
        let name: Vec<u16> = format!("modivi-test-{}", std::process::id()).encode_utf16().chain([0]).collect();
        // SAFETY: a null-terminated name; no device, mode or security of its own.
        let desk = unsafe { CreateDesktopW(name.as_ptr(), std::ptr::null(), std::ptr::null(), 0, GENERIC_ALL, std::ptr::null()) };
        assert_ne!(desk, 0, "no desktop of its own");
        let picking = std::thread::spawn(move || {
            // SAFETY: a new thread has no windows yet, so it may go to another desktop; `desk` lives until it is joined.
            assert_ne!(unsafe { SetThreadDesktop(desk) }, 0);
            Picker::new(None, "Modivi test", &std::env::temp_dir(), &[("pack".into(), &["mrpack"][..])]).pick(false)
        });
        let mut windows: Vec<(isize, String)> = Vec::new();
        for _ in 0..100 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            windows.clear();
            // SAFETY: `each` gets `windows`, which outlives the call.
            unsafe { EnumDesktopWindows(desk, each, (&raw mut windows) as isize) };
            if windows.iter().any(|(_, t)| t == "Modivi test") || picking.is_finished() {
                break;
            }
        }
        let shown = windows.iter().any(|(_, t)| t == "Modivi test");
        // Not found in time: whatever of this process is there is closed, so that the test does not wait for ever.
        for (w, _) in windows.iter().filter(|(_, t)| !shown || t == "Modivi test") {
            // SAFETY: a window of this process, just found; a message posted to a window gone is dropped.
            unsafe { PostMessageW(*w, WM_CLOSE, 0, 0) };
        }
        let picked = picking.join().expect("the picking thread");
        // SAFETY: no thread is on the desktop any more.
        unsafe { CloseDesktop(desk) };
        assert!(shown, "the window did not open: {windows:?}");
        assert!(picked.is_empty(), "closed, it picked nothing");
    }
}
