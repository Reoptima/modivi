//! Direct3D for a computer whose OpenGL does not work: ANGLE (`vendor/angle/`), which is OpenGL ES to the program and
//! Direct3D to the graphics card. OpenGL comes first at every start. Only once it has refused the window does Modivi start
//! itself again (`start::through_direct3d`), and that one gets all of this ready before its window (`ready`): on every other
//! computer nothing here is unpacked, loaded or even read.
//!
//! The two libraries are packed in the program. A library of the same name that somebody else put into `modivi/direct3d/`
//! or beside the program is never run: the files are held against any change, checked by their SHA-256 and loaded by their
//! full path, and what they load themselves comes only from Windows' own folder.

use crate::game::prefs;
use crate::sha256;
use std::ffi::{CStr, c_char, c_void};
use std::fs::File;
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

/// The libraries, packed by gzip. `libEGL.dll` looks for the other one, which is there by then.
const PACKED: [(&str, &[u8]); 2] = [
    ("libGLESv2.dll", include_bytes!("../../vendor/angle/libGLESv2.dll.gz")),
    ("libEGL.dll", include_bytes!("../../vendor/angle/libEGL.dll.gz")),
];
/// The SHA-256 of each, unpacked.
const SUMS: &str = include_str!("../../vendor/angle/SHA256SUMS.txt");
/// Which library `glutin` takes for Windows' OpenGL. No file can have such a name, so it goes on to ANGLE at once; it would
/// stay with an OpenGL that is there but too old for `egui`.
const OPENGL_ASKED: (&str, &str) = ("GLUTIN_WGL_OPENGL_DLL", "*");
/// What this Modivi says to the one that started it when nothing is left to tell the player: the window is drawn, or an
/// error of its own was told (`own_crash`). Any other word is why Direct3D did not start.
pub const FINE: &str = "fine";

/// This Modivi draws through Direct3D.
static ON: AtomicBool = AtomicBool::new(false);

pub fn on() -> bool {
    ON.load(SeqCst)
}

/// Where the libraries are unpacked.
pub fn folder(root: &Path) -> PathBuf {
    prefs::shared(root).join("direct3d")
}

/// The window opened, and not through Direct3D: OpenGL works here now (its driver was put in), and what was unpacked goes.
pub fn tidy(root: &Path) {
    if !on() {
        let _ = std::fs::remove_dir_all(folder(root));
    }
}

// ---------- before the window ----------

/// Makes the window open through Direct3D. Err: why it cannot, in English, for a report.
pub fn ready(folder: &Path) -> Result<(), String> {
    ON.store(true, SeqCst);
    system_libraries_only();
    let folder = std::path::absolute(folder).map_err(|e| format!("no folder to unpack to, {}", number(&e)))?;
    let mut held = Vec::new(); // until the libraries work
    let mut library = null_mut();
    for (name, packed) in PACKED {
        held.push(unpacked(&folder, name, packed).map_err(|e| format!("{name} not unpacked, {}", number(&e)))?);
        library = load(&folder.join(name)).map_err(|e| format!("{name} not loaded, {}", number(&e)))?;
    }
    gives_es3(library)?;
    // SAFETY: on Windows the environment may be changed at any time (the system guards it).
    unsafe { std::env::set_var(OPENGL_ASKED.0, OPENGL_ASKED.1) };
    Ok(())
}

/// The window's graphics are there: the programs Modivi starts are not to have what was asked of `glutin`.
pub fn opened() {
    if on() {
        // SAFETY: on Windows the environment may be changed at any time (the system guards it).
        unsafe { std::env::remove_var(OPENGL_ASKED.0) };
    }
}

/// An error as a report has it: the system's words are in the player's language, its number is not.
pub fn number(e: &std::io::Error) -> String {
    e.raw_os_error().map_or_else(|| e.to_string(), |n| format!("Windows error {n}"))
}

/// Library `name` in `folder`, byte for byte as it was packed: unpacked where it is not there or is not that one. While
/// the file given back is open nobody can write to it, rename it or put another in its place.
fn unpacked(folder: &Path, name: &str, packed: &[u8]) -> std::io::Result<File> {
    const FILE_SHARE_READ: u32 = 1;
    let path = folder.join(name);
    let right = || {
        let mut file = File::options().read(true).share_mode(FILE_SHARE_READ).open(&path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        if sha256::sum_for(SUMS, name) == Some(sha256::of(&bytes)) { Ok(file) } else { Err(std::io::Error::other("another file in its place")) }
    };
    right().or_else(|_| {
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(packed).read_to_end(&mut bytes)?;
        std::fs::create_dir_all(folder)?;
        prefs::write_whole(&path, &bytes)?;
        right()
    })
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn SetDefaultDllDirectories(flags: u32) -> i32;
    fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
}
const SEARCH_SYSTEM32: u32 = 0x800;

/// From here on a library asked for by its name alone comes from Windows' own folder. ANGLE asks so for `d3d11.dll` and
/// others, and Windows would look beside the program first: in «Загрузки» any site could have left a file of that name.
fn system_libraries_only() {
    // SAFETY: it only sets where Windows looks from now on; the libraries already loaded stay.
    unsafe { SetDefaultDllDirectories(SEARCH_SYSTEM32) };
}

/// Loads a library by its full path; the ones it needs come from Windows' own folder.
fn load(path: &Path) -> std::io::Result<*mut c_void> {
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: the name ends with a zero and lives through the call. Loading runs the library's own start: it is the very
    // file that was packed, held since it was checked.
    let library = unsafe { LoadLibraryExW(name.as_ptr(), null_mut(), SEARCH_SYSTEM32) };
    if library.is_null() { Err(std::io::Error::last_os_error()) } else { Ok(library) }
}

/// Whether the graphics card's Direct3D is enough for OpenGL ES 3.0. A card of Direct3D 10.0 gives only 2.0, on which
/// `egui` falls at its first call. Asked the way `glutin` will: ANGLE keeps what it has started here, and the window finds
/// it ready.
fn gives_es3(egl: *mut c_void) -> Result<(), String> {
    type Display = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
    type Start = unsafe extern "system" fn(*mut c_void, *mut i32, *mut i32) -> u32;
    type Choose = unsafe extern "system" fn(*mut c_void, *const i32, *mut *mut c_void, i32, *mut i32) -> u32;
    type Create = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void, *const i32) -> *mut c_void;
    type Destroy = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
    type Failure = unsafe extern "system" fn() -> i32;
    const NONE: i32 = 0x3038;
    const CONTEXT_CLIENT_VERSION: i32 = 0x3098;
    let find = |name: &CStr| {
        // SAFETY: the library is loaded for good; the name ends with a zero.
        let f = unsafe { GetProcAddress(egl, name.as_ptr()) };
        if f.is_null() { Err(format!("no {} in it", name.to_string_lossy())) } else { Ok(f) }
    };
    let all = [c"eglGetDisplay", c"eglInitialize", c"eglChooseConfig", c"eglCreateContext", c"eglDestroyContext", c"eglGetError"];
    let [display, start, choose, create, destroy, failure] = all.map(find);
    // SAFETY: these are the six functions of EGL as its header (egl.h) declares them. The numbers and the lists they are
    // given live through each call, and each list ends with NONE.
    unsafe {
        let failure = std::mem::transmute::<*mut c_void, Failure>(failure?);
        let refused = |what: &str| Err(format!("{what}, EGL error {:#06x}", failure()));
        let screen = std::mem::transmute::<*mut c_void, Display>(display?)(null_mut());
        if screen.is_null() || std::mem::transmute::<*mut c_void, Start>(start?)(screen, null_mut(), null_mut()) == 0 {
            return refused("Direct3D did not start");
        }
        let (mut config, mut n) = (null_mut(), 0);
        if std::mem::transmute::<*mut c_void, Choose>(choose?)(screen, [NONE].as_ptr(), &mut config, 1, &mut n) == 0 || n == 0 {
            return refused("no picture format");
        }
        let context = std::mem::transmute::<*mut c_void, Create>(create?)(screen, config, null_mut(), [CONTEXT_CLIENT_VERSION, 3, NONE].as_ptr());
        if context.is_null() {
            return refused("Direct3D here is too old for OpenGL ES 3.0");
        }
        std::mem::transmute::<*mut c_void, Destroy>(destroy?)(screen, context);
    }
    Ok(())
}

// ---------- a word to the Modivi that started this one ----------

/// Says it, once: that one waits for it to close, or to tell the player what `ready` gave. Its end of the pipe goes with
/// it, so the programs this Modivi starts must not get the other end as a place to write to.
pub fn answer(word: &str) {
    static SAID: AtomicBool = AtomicBool::new(false);
    let out = std::io::stdout().as_raw_handle();
    if !on() || out.is_null() || SAID.swap(true, SeqCst) {
        return;
    }
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    // SAFETY: nothing else of the program writes there, and from here on it is no one's but this file's, which closes it.
    let mut pipe = unsafe {
        SetStdHandle(STD_OUTPUT_HANDLE, null_mut());
        File::from_raw_handle(out)
    };
    let _ = writeln!(pipe, "{word}");
}

// ---------- while OpenGL is tried ----------

/// Refused by Windows' OpenGL, `glutin` looks for these two in the program's folder and runs what it finds, whoever left it
/// there. While they are held so, nobody can open them. Hardly anyone has them there: two questions to the disk.
pub fn bar_strangers() -> Vec<File> {
    let exe = std::env::current_exe().unwrap_or_default();
    ["libEGL.dll", "atioglxx.dll"].iter().filter_map(|name| File::options().read(true).share_mode(0).open(exe.with_file_name(name)).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is packed is what the sums name, and it is put back wherever the file is not that one: in a folder with any
    /// letters in its name.
    #[test]
    fn only_the_packed_ones() {
        let root = crate::testkit::temp("direct3d");
        let folder = root.join("Игры Васи 世界").join("direct3d");
        for (name, packed) in PACKED {
            let path = folder.join(name);
            drop(unpacked(&folder, name, packed).unwrap());
            let whole = std::fs::read(&path).unwrap();
            assert_eq!(Some(sha256::of(&whole)), sha256::sum_for(SUMS, name), "{name}");
            let written = std::fs::metadata(&path).unwrap().modified().unwrap();
            drop(unpacked(&folder, name, packed).unwrap());
            assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), written, "not unpacked twice");
            // One byte of it changed, cut off, emptied: the packed one comes back.
            let mut other = whole.clone();
            other[whole.len() / 2] ^= 1;
            for wrong in [&other[..], &whole[..1000], b""] {
                std::fs::write(&path, wrong).unwrap();
                let held = unpacked(&folder, name, packed).unwrap();
                assert!(std::fs::read(&path).unwrap() == whole, "{name}");
                assert!(std::fs::write(&path, wrong).is_err() && std::fs::rename(&path, folder.join("away")).is_err() && std::fs::remove_file(&path).is_err(), "held until it is loaded");
                drop(held);
            }
        }
        // No place for them: an error with a number, and no fall.
        let taken = root.join("taken");
        std::fs::write(&taken, b"a file where the folder should be").unwrap();
        let why = unpacked(&taken, PACKED[0].0, PACKED[0].1).unwrap_err();
        assert!(number(&why).starts_with("Windows error "), "{why:?}");
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The libraries load from such a folder, and this computer's Direct3D, whatever it is, gives an answer.
    #[test]
    fn they_load() {
        // One folder for all runs: the libraries stay loaded till the tests end, so nobody can remove it.
        let folder = std::env::temp_dir().join("modivi-direct3d-Вася");
        let mut library = null_mut();
        for (name, packed) in PACKED {
            let _held = unpacked(&folder, name, packed).unwrap();
            library = load(&folder.join(name)).unwrap();
        }
        println!("{:?}", gives_es3(library));
    }
}
