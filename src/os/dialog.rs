//! A message by the system's own window with buttons that do something, where Modivi has no window of its own: Windows'
//! task dialog. It reads out and works from the keyboard as any of the system's.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

/// What a button of the message does. Only `Close` closes it.
pub enum Press {
    Open(String),         // a page, in the browser
    Copy(String, String), // the text to copy, and the message's own text once it was
    Close,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().filter(|&c| c != 0).chain([0]).collect()
}

#[repr(C, packed)]
struct Button(i32, *const u16);

/// TASKDIALOGCONFIG, which has no gaps between its fields.
#[repr(C, packed)]
struct Config {
    size: u32,
    parent: isize,
    instance: isize,
    flags: u32,
    common_buttons: u32,
    title: *const u16,
    icon: *const u16,
    head: *const u16,
    text: *const u16,
    button_count: u32,
    buttons: *const Button,
    default_button: i32,
    radio_count: u32,
    radios: *const Button,
    default_radio: i32,
    verification: *const u16,
    expanded: *const u16,
    expanded_label: *const u16,
    collapsed_label: *const u16,
    footer_icon: *const u16,
    footer: *const u16,
    callback: unsafe extern "system" fn(isize, u32, usize, isize, *const Vec<Press>) -> i32,
    data: *const Vec<Press>,
    width: u32,
}

const FIRST: i32 = 100; // the first button's number; those below are the system's own ("Cancel" is 2: Esc, the cross)

/// Shows the message and waits until it is closed; Enter presses the button number `default`. False: this Windows has no
/// such window (`os::message` is for that one).
pub fn ask(title: &str, head: &str, text: &str, buttons: Vec<(String, Press)>, default: usize) -> bool {
    let words = [wide(title), wide(head), wide(text)];
    let (labels, presses): (Vec<Vec<u16>>, Vec<Press>) = buttons.into_iter().map(|(label, press)| (wide(&label), press)).unzip();
    // A thread of its own, as in `os::message`.
    std::thread::Builder::new().spawn(move || show(&words, &labels, &presses, default)).is_ok_and(|t| t.join().unwrap_or(false))
}

/// The task dialog is in version 6 of the common controls, which a program without a manifest does not get: it is asked
/// for with shell32's own, for this thread and this one window.
fn show(words: &[Vec<u16>; 3], labels: &[Vec<u16>], presses: &Vec<Press>, default: usize) -> bool {
    #[repr(C)]
    struct Context {
        size: u32,
        flags: u32,
        source: *const u16,
        processor: u16,
        language: u16,
        folder: *const u16,
        resource: *const u16,
        application: *const u16,
        module: isize,
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetSystemDirectoryW(buf: *mut u16, len: u32) -> u32;
        fn CreateActCtxW(c: *const Context) -> isize;
        fn ActivateActCtx(c: isize, cookie: *mut usize) -> i32;
        fn DeactivateActCtx(flags: u32, cookie: usize) -> i32;
        fn ReleaseActCtx(c: isize);
    }
    type Indirect = unsafe extern "system" fn(*const Config, *mut i32, *mut i32, *mut i32) -> i32;
    const RESOURCE_NAME_VALID: u32 = 8;
    const MANIFEST: *const u16 = 124 as *const u16; // of shell32.dll: it asks for version 6
    const WARNING_ICON: *const u16 = 0xFFFF as *const u16;
    const ALLOW_CANCELLATION: u32 = 8;
    const SIZE_TO_CONTENT: u32 = 0x0100_0000;
    let mut folder = [0u16; 260];
    // SAFETY: the system's folder is written into a buffer of the length told.
    let len = unsafe { GetSystemDirectoryW(folder.as_mut_ptr(), folder.len() as u32) } as usize;
    let shell = wide(&(String::from_utf16_lossy(folder.get(..len).unwrap_or_default()) + "\\shell32.dll"));
    let context = Context { size: size_of::<Context>() as u32, flags: RESOURCE_NAME_VALID, source: shell.as_ptr(), processor: 0, language: 0, folder: null(), resource: MANIFEST, application: null(), module: 0 };
    let rows: Vec<Button> = labels.iter().zip(FIRST..).map(|(l, n)| Button(n, l.as_ptr())).collect();
    let config = Config {
        size: size_of::<Config>() as u32,
        parent: 0,
        instance: 0,
        flags: ALLOW_CANCELLATION | SIZE_TO_CONTENT,
        common_buttons: 0,
        title: words[0].as_ptr(),
        icon: WARNING_ICON,
        head: words[1].as_ptr(),
        text: words[2].as_ptr(),
        button_count: rows.len() as u32,
        buttons: rows.as_ptr(),
        default_button: FIRST + default as i32,
        radio_count: 0,
        radios: null(),
        default_radio: 0,
        verification: null(),
        expanded: null(),
        expanded_label: null(),
        collapsed_label: null(),
        footer_icon: null(),
        footer: null(),
        callback: pressed,
        data: presses,
        width: 0,
    };
    // SAFETY: the structures are as the headers give them and, with every string and button they point to, live
    // through the calls; the context is left in the thread it was entered in, and its function is asked for inside.
    unsafe {
        let context = CreateActCtxW(&context);
        let mut cookie = 0;
        if context == -1 || ActivateActCtx(context, &mut cookie) == 0 {
            return false;
        }
        let shown = crate::os::system_function("comctl32.dll", c"TaskDialogIndirect").is_some_and(|f| {
            std::mem::transmute::<*mut c_void, Indirect>(f.as_ptr())(&config, null_mut(), null_mut(), null_mut()) >= 0
        });
        DeactivateActCtx(0, cookie);
        ReleaseActCtx(context);
        shown
    }
}

/// The dialog tells what is done with it: a button of ours does its work, and only the last one lets it close.
unsafe extern "system" fn pressed(window: isize, what: u32, button: usize, _more: isize, presses: *const Vec<Press>) -> i32 {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn SendMessageW(w: isize, message: u32, a: usize, b: *const u16) -> isize;
    }
    const BUTTON_CLICKED: u32 = 2;
    const SET_ELEMENT_TEXT: u32 = 0x400 + 108;
    const CONTENT: usize = 0; // a footer cannot come later: the dialog has one only if it began with it
    const STAY: i32 = 1; // S_FALSE
    // SAFETY: the list `show` gave with the dialog; it lives until that has closed.
    let presses = unsafe { &*presses };
    if what != BUTTON_CLICKED {
        return 0;
    }
    match button.checked_sub(FIRST as usize).and_then(|n| presses.get(n)) {
        Some(Press::Open(url)) => {
            crate::os::open(url);
            STAY
        }
        Some(Press::Copy(text, then)) => {
            if copy(window, text) {
                // SAFETY: the dialog's own window; it takes a copy of the words before the call returns.
                unsafe { SendMessageW(window, SET_ELEMENT_TEXT, CONTENT, wide(then).as_ptr()) };
            }
            STAY
        }
        Some(Press::Close) | None => 0,
    }
}

/// Puts words on the clipboard in the name of a window of this program.
fn copy(window: isize, text: &str) -> bool {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn OpenClipboard(w: isize) -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(kind: u32, data: *mut c_void) -> *mut c_void;
        fn CloseClipboard() -> i32;
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
        fn GlobalLock(m: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(m: *mut c_void) -> i32;
        fn GlobalFree(m: *mut c_void) -> *mut c_void;
    }
    const MOVEABLE: u32 = 2;
    const UNICODE_TEXT: u32 = 13;
    let text = wide(text);
    // SAFETY: the memory is as long as the words copied into it; the clipboard, once it took it, owns it, else it is
    // let go here. The clipboard is closed by whom it was opened.
    unsafe {
        if OpenClipboard(window) == 0 {
            return false; // another program has it for the moment
        }
        EmptyClipboard();
        let memory = GlobalAlloc(MOVEABLE, text.len() * 2);
        let at = GlobalLock(memory).cast::<u16>();
        let mut put = false;
        if !at.is_null() {
            std::ptr::copy_nonoverlapping(text.as_ptr(), at, text.len());
            GlobalUnlock(memory);
            put = !SetClipboardData(UNICODE_TEXT, memory).is_null();
        }
        if !put && !memory.is_null() {
            GlobalFree(memory);
        }
        CloseClipboard();
        put
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the header packs it: with a gap anywhere, Windows would refuse the whole dialog.
    #[test]
    fn the_dialog_as_windows_reads_it() {
        assert_eq!((size_of::<Config>(), size_of::<Button>()), (160, 12));
    }
}
