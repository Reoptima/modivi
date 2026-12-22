//! macOS: the program's name in the menu bar, and quitting (Cmd+Q, «Quit» in the menu and in the Dock, the end of the
//! session). The window library knows only the window's own close button: at a quit it closes everything at once, and
//! the questions about work not done were never asked. The calls go to the system's Objective-C runtime directly.
//! And the programs running: their command lines and the folders they work in, to see the game (`os::game_running`).

use std::ffi::{CStr, c_char, c_int, c_void};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

type Id = *mut c_void;

#[link(name = "objc", kind = "dylib")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> Id;
    fn object_getClass(object: Id) -> Id;
    fn sel_registerName(name: *const c_char) -> Id;
    fn class_addMethod(class: Id, name: Id, method: *const c_void, types: *const c_char) -> bool;
    fn objc_msgSend();
}

// In every program's libSystem.
unsafe extern "C" {
    fn sysctl(name: *mut c_int, count: u32, out: *mut c_void, len: *mut usize, new: *mut c_void, new_len: usize) -> c_int;
    fn proc_listallpids(out: *mut c_void, bytes: c_int) -> c_int;
    fn proc_pidinfo(pid: c_int, what: c_int, arg: u64, out: *mut c_void, bytes: c_int) -> c_int;
}

// NSApplicationTerminateReply.
const CANCEL: usize = 0;
const NOW: usize = 1;

/// There is work the player must be asked about before Modivi closes (`ask_before_quit`).
static ASK: AtomicBool = AtomicBool::new(false);

/// Sends `name` to `to`: a message with no values that answers with an object or nothing. Nothing goes to nil.
///
/// # Safety
/// `to` is nil or a live object that knows such a message; the main thread.
unsafe fn send(to: Id, name: &CStr) -> Id {
    // SAFETY: as the function's own; objc_msgSend is called as the method it finds: an object and a name in, a pointer out.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Id) -> Id>(objc_msgSend);
        call(to, sel_registerName(name.as_ptr()))
    }
}

/// The same with one object given.
///
/// # Safety
/// As `send`'s; `value` is nil or a live object of the kind the message wants.
unsafe fn send_with(to: Id, name: &CStr, value: Id) -> Id {
    // SAFETY: as the function's own.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Id, Id) -> Id>(objc_msgSend);
        call(to, sel_registerName(name.as_ptr()), value)
    }
}

/// The program comes to the front of the others.
///
/// # Safety
/// `app` is the program object; the main thread.
unsafe fn come_forward(app: Id) {
    // SAFETY: as the function's own; the message takes one BOOL and answers with nothing.
    unsafe {
        let call = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Id, bool)>(objc_msgSend);
        call(app, sel_registerName(c"activateIgnoringOtherApps:".as_ptr()), true);
    }
}

/// The menu bar says «Quit Modivi», not the file's name («Quit modivi»). Before the window, which makes the menu.
pub fn name_program() {
    // SAFETY: called from main() on the main thread. The classes are Foundation's, always there; the text is a C string
    // it copies, and NSProcessInfo keeps the name it is given.
    unsafe {
        let text = std::mem::transmute::<unsafe extern "C" fn(), unsafe extern "C" fn(Id, Id, *const c_char) -> Id>(objc_msgSend);
        let name = text(objc_getClass(c"NSString".as_ptr()), sel_registerName(c"stringWithUTF8String:".as_ptr()), c"Modivi".as_ptr());
        let process = send(objc_getClass(c"NSProcessInfo".as_ptr()), c"processInfo");
        send_with(process, c"setProcessName:", name);
    }
}

/// From now on a quit is asked about while there is work not done. Once the window is there: the window library's
/// delegate of the program is given the method AppKit asks before it quits, which it does not have.
pub fn catch_quit() {
    // SAFETY: called on the main thread once the program object and its delegate are made; the method added has the
    // signature AppKit calls it with, `NSApplicationTerminateReply (id, SEL, NSApplication *)`, and lives as long as
    // the program. A delegate that has such a method keeps its own.
    unsafe {
        let delegate = send(program(), c"delegate");
        if !delegate.is_null() {
            let method = should_quit as extern "C" fn(Id, Id, Id) -> usize as *const c_void;
            class_addMethod(object_getClass(delegate), sel_registerName(c"applicationShouldTerminate:".as_ptr()), method, c"Q@:@".as_ptr());
        }
    }
}

/// Whether there is work to ask about: told each frame.
pub fn ask_before_quit(work: bool) {
    ASK.store(work, Relaxed);
}

/// The program object, `NSApp`.
///
/// # Safety
/// The main thread.
unsafe fn program() -> Id {
    // SAFETY: AppKit's own class, linked in with the window library; the object lives as long as the program.
    unsafe { send(objc_getClass(c"NSApplication".as_ptr()), c"sharedApplication") }
}

/// AppKit asks before a quit. With work not done the quit is called off and the window is closed by its own button
/// instead: Modivi asks its question there, and «Закрыть» in it closes the program.
extern "C" fn should_quit(_delegate: Id, _name: Id, app: Id) -> usize {
    if !ASK.load(Relaxed) {
        return NOW;
    }
    // SAFETY: AppKit calls this on the main thread with the program object. The windows are its own list, alive for the
    // call; they know these messages, and those with a sender may be given nil.
    unsafe {
        let window = send(send(app, c"windows"), c"firstObject");
        if window.is_null() {
            return NOW;
        }
        // From the Dock the window may be under others or folded away, or the whole program hidden (Cmd+H).
        send_with(app, c"unhide:", std::ptr::null_mut());
        come_forward(app);
        send_with(window, c"deminiaturize:", std::ptr::null_mut());
        send_with(window, c"makeKeyAndOrderFront:", std::ptr::null_mut());
        send(window, c"orderFrontRegardless"); // the system may not let the program come forward by itself
        send_with(window, c"performClose:", std::ptr::null_mut());
    }
    CANCEL
}

/// The numbers of all the programs running.
pub fn programs() -> Vec<i32> {
    // SAFETY: with no list given only their count is told; then the list gets no more bytes than it has.
    unsafe {
        let count = proc_listallpids(std::ptr::null_mut(), 0);
        // Room for those started in between.
        let mut pids = vec![0 as c_int; usize::try_from(count).unwrap_or(0) + 64];
        let count = proc_listallpids(pids.as_mut_ptr().cast(), (pids.len() * size_of::<c_int>()) as c_int);
        pids.truncate(usize::try_from(count).unwrap_or(0));
        pids
    }
}

/// A program's command line, a 0 after each word; None for another user's program or one just closed. `buffer`: kept
/// from one call to the next.
pub fn command_line(pid: i32, buffer: &mut Vec<u8>) -> Option<&[u8]> {
    buffer.resize(1 << 20, 0); // ARG_MAX: no command line is longer
    let mut len = buffer.len();
    let mut name: [c_int; 3] = [1, 49, pid]; // CTL_KERN, KERN_PROCARGS2
    // SAFETY: the name has the three numbers it is said to have, and the answer gets no more bytes than the buffer has.
    let error = unsafe { sysctl(name.as_mut_ptr(), 3, buffer.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0) };
    if error == 0 { words(buffer.get(..len)?) } else { None }
}

/// The command line in what `KERN_PROCARGS2` tells: how many words there are, the program's path, zeros, the words, and
/// the program's environment, which is left alone.
fn words(told: &[u8]) -> Option<&[u8]> {
    let (count, rest) = told.split_first_chunk::<4>()?;
    let count = usize::try_from(i32::from_ne_bytes(*count)).ok()?;
    let rest = &rest[rest.iter().position(|&b| b == 0)?..];
    let rest = &rest[rest.iter().position(|&b| b != 0)?..];
    let end = rest.iter().enumerate().filter(|&(_, &b)| b == 0).map(|(at, _)| at + 1).take(count).last()?;
    Some(&rest[..end])
}

/// The folder a program works in; None as in `command_line`.
pub fn working_folder(pid: i32) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    // `proc_vnodepathinfo`: two folders, the one it works in first, each 152 bytes about the folder and its path.
    #[repr(C, align(8))]
    struct Folders([u8; 2352]);
    let mut info = Folders([0; 2352]);
    // SAFETY: the answer gets no more bytes than it has room for, laid out as the system's own struct is.
    let len = unsafe { proc_pidinfo(pid, 9, 0, (&raw mut info).cast(), size_of::<Folders>() as c_int) }; // PROC_PIDVNODEPATHINFO
    let path = CStr::from_bytes_until_nul(&info.0[152..152 + 1024]).ok()?;
    (len == size_of::<Folders>() as c_int && !path.is_empty()).then(|| PathBuf::from(std::ffi::OsStr::from_bytes(path.to_bytes())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_of_a_command_line() {
        let told = |count: i32, rest: &str| [&count.to_ne_bytes()[..], rest.as_bytes()].concat();
        assert_eq!(words(&told(3, "/bin/java\0\0\0\0java\0-cp\0/a b\0HOME=/x\0")), Some(&b"java\0-cp\0/a b\0"[..]));
        assert_eq!(words(&told(0, "/bin/java\0\0java\0")), None);
        assert_eq!(words(&told(1, "/bin/java")), None);
        assert_eq!(words(b"ab"), None);
    }

    /// This very program is listed, with its own words and folder.
    #[test]
    fn a_program_running() {
        let me = std::process::id() as i32;
        assert!(programs().contains(&me));
        let mut buffer = Vec::new();
        let line = command_line(me, &mut buffer).unwrap();
        let args: Vec<_> = line.strip_suffix(b"\0").unwrap().split(|&b| b == 0).map(|w| String::from_utf8_lossy(w).into_owned()).collect();
        assert_eq!(args, std::env::args().collect::<Vec<_>>());
        assert_eq!(working_folder(me), std::env::current_dir().unwrap().canonicalize().ok());
        assert_eq!((working_folder(-1), command_line(-1, &mut buffer)), (None, None));
    }
}
