//! The computer's graphics cards with their drivers, and what Windows itself says to a window asking for OpenGL. Asked
//! only after Modivi's window did not open: `eframe`'s own error keeps the reason of its last try, not the first.

use std::ffi::{CStr, c_char, c_void};
use std::ptr::{null, null_mut};

/// A graphics card, whether its driver works or not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Adapter {
    pub name: String,
    pub id: Option<(u16, u16)>, // the maker's number and the card's own ("PCI\VEN_8086&DEV_7D67"): not the serial number after them
    pub driver: String,         // its version
    pub date: Option<i64>,      // the driver's, in seconds since 1970
    pub basic: bool,            // Windows draws with its own spare driver: the card has none of its own
    pub problem: u32,           // the Device Manager's code; 0: none
}

/// What OpenGL is there.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenGl {
    /// The call that failed, and the system's code of the error (0: it gave none).
    Fails(&'static str, i32),
    /// Its version and the card, as its driver names them: "1.1.0" of "GDI Generic" is Windows' own, too old for Modivi.
    Is(String, String),
}

/// The cards there are, the one that shows the screen first.
pub fn adapters() -> Vec<Adapter> {
    let mut found = devices().unwrap_or_default();
    let primary = super::outputs().into_iter().find(|o| o.primary).and_then(|o| numbers(&o.id));
    found.sort_by_key(|(a, _)| (a.id.is_none(), a.id != primary));
    // A program's own "screen" (of a remote desktop, of a tablet as a second screen) is no card where there is one.
    let real = found.iter().any(|(a, _)| a.id.is_some());
    found.into_iter().filter(|(a, _)| !real || a.id.is_some()).map(|(a, _)| a).collect()
}

/// Whether the player sees this computer's screen from another one (Remote Desktop).
pub fn remote() -> bool {
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    const SM_REMOTESESSION: i32 = 0x1000;
    // SAFETY: a plain question about the session.
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
}

/// The two numbers in a device's name: "PCI\VEN_8086&DEV_7D67&…".
fn numbers(id: &str) -> Option<(u16, u16)> {
    let after = |mark: &str| u16::from_str_radix(id.split_once(mark)?.1.get(..4)?, 16).ok();
    Some((after("VEN_")?, after("DEV_")?))
}

/// Every device of the class "Display adapters" that is there now, with its name in the system.
fn devices() -> Option<Vec<(Adapter, String)>> {
    #[repr(C)]
    struct Key(u32, u16, u16, [u8; 8], u32); // DEVPROPKEY: a GUID and a number in it
    type Size = unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32;
    type List = unsafe extern "system" fn(*const u16, *mut u16, u32, u32) -> u32;
    type Find = unsafe extern "system" fn(*mut u32, *const u16, u32) -> u32;
    type Ask = unsafe extern "system" fn(u32, *const Key, *mut u32, *mut c_void, *mut u32, u32) -> u32;
    const DISPLAY: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}\0";
    const CLASS_AND_PRESENT: u32 = 0x200 | 0x100;
    let dll = |name| super::system_function("cfgmgr32.dll", name).map(|f| f.as_ptr());
    let (size, list, find, ask) = (dll(c"CM_Get_Device_ID_List_SizeW")?, dll(c"CM_Get_Device_ID_ListW")?, dll(c"CM_Locate_DevNodeW")?, dll(c"CM_Get_DevNode_PropertyW")?);
    // SAFETY: these are the four functions of cfgmgr32.dll as its header (cfgmgr32.h) declares them.
    let (size, list, find, ask) = unsafe {
        (std::mem::transmute::<*mut c_void, Size>(size), std::mem::transmute::<*mut c_void, List>(list), std::mem::transmute::<*mut c_void, Find>(find), std::mem::transmute::<*mut c_void, Ask>(ask))
    };
    let class: Vec<u16> = DISPLAY.encode_utf16().collect();
    let mut len = 0;
    // SAFETY: the class' name ends with a zero; the list is written into a buffer as long as the first call said.
    let ids = unsafe {
        if size(&mut len, class.as_ptr(), CLASS_AND_PRESENT) != 0 {
            return None;
        }
        let mut ids = vec![0u16; len as usize];
        if list(class.as_ptr(), ids.as_mut_ptr(), len, CLASS_AND_PRESENT) != 0 {
            return None;
        }
        ids
    };
    // A property's own bytes, whatever its kind; None: the device has none.
    let value = |device: u32, key: &Key| -> Option<Vec<u8>> {
        let (mut kind, mut buf, mut len) = (0, vec![0u8; 1024], 1024);
        // SAFETY: a device just found; the value is written into a buffer whose length is told.
        (unsafe { ask(device, key, &mut kind, buf.as_mut_ptr().cast(), &mut len, 0) } == 0).then(|| {
            buf.truncate(len as usize);
            buf
        })
    };
    let words = |b: Vec<u8>| String::from_utf16_lossy(&b.as_chunks().0.iter().map(|c| u16::from_le_bytes(*c)).take_while(|&c| c != 0).collect::<Vec<_>>());
    let device_key = |n| Key(0xa45c254e, 0xdf1c, 0x4efd, [0x80, 0x20, 0x67, 0xd1, 0x46, 0xa8, 0x50, 0xe0], n);
    let driver_key = |n| Key(0xa8b865dd, 0x2e3d, 0x4094, [0xad, 0x97, 0xe5, 0x93, 0xa7, 0x0c, 0x75, 0xd6], n);
    let problem_key = Key(0x4340a6c5, 0x93fa, 0x4706, [0x97, 0x2c, 0x7b, 0x64, 0x80, 0x08, 0xa5, 0xa7], 3);
    let mut found = Vec::new();
    for id in ids.split(|&c| c == 0).filter(|id| !id.is_empty()) {
        let name: Vec<u16> = id.iter().copied().chain([0]).collect();
        let mut device = 0;
        // SAFETY: the name ends with a zero, as the list had it.
        if unsafe { find(&mut device, name.as_ptr(), 0) } != 0 {
            continue;
        }
        let text = |key: &Key| value(device, key).map(&words).unwrap_or_default();
        let id = String::from_utf16_lossy(id);
        let filetime = value(device, &driver_key(2)).and_then(|b| Some(u64::from_le_bytes(b.try_into().ok()?)));
        found.push((
            Adapter {
                name: text(&device_key(2)),
                id: numbers(&id),
                driver: text(&driver_key(3)),
                date: filetime.map(|t| (t / 10_000_000) as i64 - 11_644_473_600), // from 1601, in tenths of a microsecond
                basic: text(&device_key(6)).eq_ignore_ascii_case("BasicDisplay"),
                problem: value(device, &problem_key).and_then(|b| Some(u32::from_le_bytes(b.try_into().ok()?))).unwrap_or(0),
            },
            id,
        ));
    }
    Some(found)
}

/// Asks Windows for OpenGL the way `glutin` does for the window, in a window never shown, and tells what came of it.
pub fn opengl() -> OpenGl {
    #[repr(C)]
    #[derive(Default)]
    struct Format {
        size: u16,
        version: u16,
        flags: u32,
        kind: u8,
        color_bits: u8,
        rgb: [u8; 6],
        alpha: [u8; 2],
        accum: [u8; 5],
        depth: u8,
        stencil: u8,
        aux: u8,
        layer: u8,
        reserved: u8,
        masks: [u32; 3],
    }
    #[link(name = "user32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, of: isize, data: *const c_void) -> isize;
        fn DestroyWindow(w: isize) -> i32;
        fn GetDC(w: isize) -> isize;
        fn ReleaseDC(w: isize, dc: isize) -> i32;
    }
    #[link(name = "gdi32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn ChoosePixelFormat(dc: isize, f: *const Format) -> i32;
        fn SetPixelFormat(dc: isize, n: i32, f: *const Format) -> i32;
    }
    #[link(name = "opengl32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn wglCreateContext(dc: isize) -> *mut c_void;
        fn wglMakeCurrent(dc: isize, context: *mut c_void) -> i32;
        fn wglDeleteContext(context: *mut c_void) -> i32;
        fn glGetString(name: u32) -> *const c_char;
    }
    #[link(name = "kernel32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn SetLastError(code: u32);
    }
    const WS_POPUP: u32 = 0x8000_0000;
    const DOUBLE_BUFFER_WINDOW_OPENGL: u32 = 0x1 | 0x4 | 0x20;
    let failed = |call| OpenGl::Fails(call, std::io::Error::last_os_error().raw_os_error().unwrap_or(0));
    let format = Format { size: size_of::<Format>() as u16, version: 1, flags: DOUBLE_BUFFER_WINDOW_OPENGL, color_bits: 32, ..Default::default() };
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: a window of a class every Windows has, never shown, and what is made for it; all of it is let go in the
    // order it was made, in this thread. The strings are the driver's own and are copied while its OpenGL is current.
    unsafe {
        SetLastError(0);
        let window = CreateWindowExW(0, class.as_ptr(), null(), WS_POPUP, 0, 0, 16, 16, 0, 0, 0, null());
        if window == 0 {
            return failed("CreateWindowEx");
        }
        let dc = GetDC(window);
        SetLastError(0);
        let n = ChoosePixelFormat(dc, &format);
        let answer = if n == 0 {
            failed("ChoosePixelFormat")
        } else if SetPixelFormat(dc, n, &format) == 0 {
            failed("SetPixelFormat")
        } else {
            let context = wglCreateContext(dc);
            if context.is_null() {
                failed("wglCreateContext")
            } else {
                let answer = if wglMakeCurrent(dc, context) == 0 {
                    failed("wglMakeCurrent")
                } else {
                    let said = |name| {
                        let text = glGetString(name);
                        if text.is_null() { String::new() } else { CStr::from_ptr(text).to_string_lossy().into_owned() }
                    };
                    OpenGl::Is(said(0x1F02), said(0x1F01)) // GL_VERSION, GL_RENDERER
                };
                wglMakeCurrent(0, null_mut());
                wglDeleteContext(context);
                answer
            }
        };
        ReleaseDC(window, dc);
        DestroyWindow(window);
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cards_numbers() {
        assert_eq!(numbers(r"PCI\VEN_8086&DEV_7D67&SUBSYS_800E17AA&REV_06\3&11583659&1&10"), Some((0x8086, 0x7d67)));
        assert_eq!(numbers(r"ROOT\DISPLAY\0000"), None);
        assert_eq!(numbers("PCI\\VEN_80"), None);
    }

    /// This computer's own answers, whatever they are: every card has a name, a real one its driver too.
    #[test]
    fn this_computers_cards() {
        assert!(devices().is_some(), "Windows answers");
        for a in adapters() {
            assert!(!a.name.is_empty(), "{a:?}");
            if a.problem == 0 {
                assert!(a.driver.contains('.') && a.date.is_some_and(|d| d > 946_684_800), "{a:?}");
            }
        }
    }
}
