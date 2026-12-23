//! Windows' shortcuts (`.lnk`): where one leads, and one made or led elsewhere. As the system does it (`IShellLinkW`);
//! elsewhere there are none.

use std::path::{Path, PathBuf};

/// Where a shortcut leads, also when nothing is there any more. None: it is no shortcut to a file.
pub fn target(lnk: &Path) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        com::with_link(|link| {
            link.load(lnk).ok()?;
            let path = link.path()?;
            (!path.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&path)))
        })
        .ok()?
    }
    #[cfg(not(windows))]
    {
        let _ = lnk;
        None
    }
}

/// Makes a shortcut to a program, in the program's own folder. One that is there already is led to it, and keeps the rest
/// the player may have given it (a game folder after the name, a key).
pub fn make(lnk: &Path, program: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        com::with_link(|link| {
            let _ = link.load(lnk);
            link.lead_to(program)?;
            link.save(lnk)
        })?
    }
    #[cfg(not(windows))]
    {
        let _ = (lnk, program);
        Err(std::io::ErrorKind::Unsupported.into())
    }
}

#[cfg(windows)]
mod com {
    use std::ffi::c_void;
    use std::io::{Error, Result};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const TAIL: [u8; 8] = [0xc0, 0, 0, 0, 0, 0, 0, 0x46];
    const SHELL_LINK: Guid = Guid(0x0002_1401, 0, 0, TAIL);
    const ISHELL_LINK_W: Guid = Guid(0x0002_14f9, 0, 0, TAIL);
    const IPERSIST_FILE: Guid = Guid(0x0000_010b, 0, 0, TAIL);

    // IUnknown's methods, then IShellLinkW's own in the order of shobjidl_core.h.
    #[repr(C)]
    struct LinkTable {
        query: unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        get_path: unsafe extern "system" fn(*mut c_void, *mut u16, i32, *mut c_void, u32) -> i32,
        get_id_list: usize,
        set_id_list: usize,
        get_description: usize,
        set_description: usize,
        get_working_directory: usize,
        set_working_directory: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
        get_arguments: usize,
        set_arguments: usize,
        get_hotkey: usize,
        set_hotkey: usize,
        get_show_cmd: usize,
        set_show_cmd: usize,
        get_icon_location: usize,
        set_icon_location: usize,
        set_relative_path: usize,
        resolve: usize,
        set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> i32,
    }
    // IUnknown's, IPersist's one, then IPersistFile's own in the order of objidl.h.
    #[repr(C)]
    struct FileTable {
        query: usize,
        add_ref: usize,
        release: unsafe extern "system" fn(*mut c_void) -> u32,
        get_class_id: usize,
        is_dirty: usize,
        load: unsafe extern "system" fn(*mut c_void, *const u16, u32) -> i32,
        save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> i32,
    }
    #[link(name = "ole32", kind = "raw-dylib")]
    unsafe extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, kind: u32) -> i32;
        fn CoUninitialize();
        fn CoCreateInstance(class: *const Guid, outer: *mut c_void, context: u32, iid: *const Guid, out: *mut *mut c_void) -> i32;
    }

    fn wide(path: &Path) -> Vec<u16> {
        path.as_os_str().encode_wide().chain([0]).collect()
    }

    fn done(hr: i32) -> Result<()> {
        // 0x8007xxxx carries one of Windows' own errors: said as that one, so its kind is known (no right, no room).
        if hr >= 0 { Ok(()) } else { Err(Error::from_raw_os_error(if hr as u32 >> 16 == 0x8007 { hr & 0xffff } else { hr })) }
    }

    /// One shell link: its two faces, let go together.
    pub struct Link {
        link: *mut c_void,
        file: *mut c_void,
    }

    /// A shell link for as long as `job` runs, on a thread that joins COM for it.
    pub fn with_link<T>(job: impl FnOnce(&Link) -> T) -> Result<T> {
        // SAFETY: COM as its headers have it: the thread joins a single-threaded apartment (or keeps the one it has: then
        // it is not left either); both faces are used only inside `job`, on this thread, and each is released once.
        unsafe {
            let joined = CoInitializeEx(std::ptr::null_mut(), 0x2 | 0x4) >= 0; // apartment-threaded, no OLE1 DDE
            let mut l = Link { link: std::ptr::null_mut(), file: std::ptr::null_mut() };
            let mut made = done(CoCreateInstance(&SHELL_LINK, std::ptr::null_mut(), 1, &ISHELL_LINK_W, &mut l.link));
            if made.is_ok() {
                made = done((l.of_link().query)(l.link, &IPERSIST_FILE, &mut l.file));
            }
            let out = made.map(|()| job(&l));
            if !l.file.is_null() {
                (l.of_file().release)(l.file);
            }
            if !l.link.is_null() {
                (l.of_link().release)(l.link);
            }
            if joined {
                CoUninitialize();
            }
            out
        }
    }

    impl Link {
        fn of_link(&self) -> &LinkTable {
            // SAFETY: a COM object begins with its table of methods; this one was asked for as IShellLinkW and is alive.
            unsafe { &**(self.link as *const *const LinkTable) }
        }

        fn of_file(&self) -> &FileTable {
            // SAFETY: as above, asked for as IPersistFile.
            unsafe { &**(self.file as *const *const FileTable) }
        }

        pub fn load(&self, lnk: &Path) -> Result<()> {
            // SAFETY: the path ends with a zero and lives through the call. 0: STGM_READ.
            done(unsafe { (self.of_file().load)(self.file, wide(lnk).as_ptr(), 0) })
        }

        pub fn save(&self, lnk: &Path) -> Result<()> {
            // SAFETY: as above. 1: the object goes on with this file.
            done(unsafe { (self.of_file().save)(self.file, wide(lnk).as_ptr(), 1) })
        }

        /// The file it leads to, without the zero at the end. The path as it was written, whether or not it is there.
        pub fn path(&self) -> Option<Vec<u16>> {
            let mut path = vec![0u16; 1024];
            // SAFETY: the buffer is as long as said; no place for the file's data is asked for. 4: SLGP_RAWPATH.
            let hr = unsafe { (self.of_link().get_path)(self.link, path.as_mut_ptr(), path.len() as i32, std::ptr::null_mut(), 4) };
            path.truncate(path.iter().position(|&c| c == 0)?);
            (hr >= 0).then_some(path)
        }

        pub fn lead_to(&self, program: &Path) -> Result<()> {
            let folder = wide(program.parent().unwrap_or(program));
            // SAFETY: both paths end with a zero and live through the calls.
            unsafe {
                done((self.of_link().set_path)(self.link, wide(program).as_ptr()))?;
                done((self.of_link().set_working_directory)(self.link, folder.as_ptr()))
            }
        }
    }
}
