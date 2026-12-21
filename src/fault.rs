//! What went wrong with a file on this computer, in the window's words: no room on the disk, the file held by another
//! program, no access to it, the file not there, a pack's file broken. Anything else is left as it came; the system's
//! own text stays for «Подробности» either way.

use std::io::{self, ErrorKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Full,   // no room left on the disk
    Held,   // another program has the file open
    Denied, // the system does not let Modivi at it
    Gone,   // the file or folder is not there
    Broken, // a pack's zip or its list cannot be read
}

/// Written before what a broken file's reader said, so `of_text` knows it from the text alone.
const BROKEN: &str = "broken file: ";

/// From the error itself, where it is still at hand.
pub fn of_io(e: &io::Error) -> Option<Fault> {
    // Windows says another program holds the file with codes std has no kind for: ERROR_SHARING_VIOLATION and
    // ERROR_LOCK_VIOLATION.
    if cfg!(windows) && matches!(e.raw_os_error(), Some(32 | 33)) {
        return Some(Fault::Held);
    }
    // Winsock's codes (10000 and up) are a socket's, not a file's: WSAEACCES (10013) has the kind PermissionDenied, but a
    // port that may not be used is no "нет доступа к файлу".
    if cfg!(windows) && e.raw_os_error().is_some_and(|c| c >= 10000) {
        return None;
    }
    match e.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Some(Fault::Full),
        ErrorKind::ResourceBusy | ErrorKind::ExecutableFileBusy => Some(Fault::Held),
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Some(Fault::Denied),
        ErrorKind::NotFound => Some(Fault::Gone),
        _ => None,
    }
}

/// From an error's text, where only that came: std ends a system error with its code ("… (os error 112)"), the same in
/// every language of the system; the code means what it means on this system.
pub fn of_text(error: &str) -> Option<Fault> {
    if error.starts_with(BROKEN) {
        return Some(Fault::Broken);
    }
    let (_, after) = error.rsplit_once("(os error ")?;
    let code = after.split(')').next()?.parse().ok()?;
    of_io(&io::Error::from_raw_os_error(code))
}

/// Its words, a small letter first: they go after "Не получилось …: ".
pub fn say(f: Fault) -> String {
    match f {
        Fault::Full => t!("fault-full"),
        Fault::Held => t!("fault-held"),
        Fault::Denied => t!("fault-denied"),
        Fault::Gone => t!("fault-gone"),
        Fault::Broken => t!("fault-broken"),
    }
}

/// An error's text in words when it is one of these, else as it came.
pub fn told(error: &str) -> String {
    of_text(error).map_or_else(|| error.to_string(), say)
}

/// A file that its reader could not make sense of, with what the reader said.
pub fn broken(e: impl std::fmt::Display) -> String {
    format!("{BROKEN}{e}")
}

/// A failure reading a file's insides (a zip's entry): what ends too soon or makes no sense is a broken file; the
/// disk's failure is as the system said it.
pub fn reading(e: io::Error) -> String {
    if matches!(e.kind(), ErrorKind::UnexpectedEof | ErrorKind::InvalidData) { broken(e) } else { e.to_string() }
}

/// A zip's failure: the disk's, or a broken file.
pub fn zip(e: zip::result::ZipError) -> String {
    match e {
        zip::result::ZipError::Io(e) => reading(e),
        e => broken(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_codes() {
        let code = |n| of_text(&io::Error::from_raw_os_error(n).to_string());
        if cfg!(windows) {
            for (n, f) in [(112, Fault::Full), (39, Fault::Full), (32, Fault::Held), (33, Fault::Held), (5, Fault::Denied), (2, Fault::Gone), (3, Fault::Gone)] {
                assert_eq!(code(n), Some(f), "os error {n}");
            }
            assert_eq!(code(10054), None); // a connection reset: no file's
            assert_eq!(code(10013), None); // a port forbidden (Wi-Fi sharing): a socket's, though its kind is PermissionDenied
            assert_eq!(code(17), None); // another disk: Modivi copies then
        } else {
            for (n, f) in [(28, Fault::Full), (13, Fault::Denied), (2, Fault::Gone), (26, Fault::Held)] {
                assert_eq!(code(n), Some(f), "os error {n}");
            }
        }
        // Inside Modivi's own words, as `changes-busy` and the like carry it; the system's text in another language.
        assert_eq!(of_text("Sodium.jar: Недостаточно места на диске. (os error 112) — может, игра запущена?"), of_text("(os error 112)"));
        assert_eq!(of_text("There is not enough space on the disk."), None);
        assert_eq!(of_text("(os error x)"), None);
    }

    #[test]
    fn kinds_without_a_code() {
        assert_eq!(of_io(&io::Error::from(ErrorKind::StorageFull)), Some(Fault::Full));
        assert_eq!(of_io(&io::Error::from(ErrorKind::PermissionDenied)), Some(Fault::Denied));
        assert_eq!(of_io(&io::Error::other("something")), None);
    }

    #[test]
    fn broken_files() {
        let truncated = zip::result::ZipError::Io(io::Error::from(ErrorKind::UnexpectedEof));
        assert_eq!(of_text(&zip(truncated)), Some(Fault::Broken));
        assert_eq!(of_text(&zip(zip::result::ZipError::InvalidArchive("no end".into()))), Some(Fault::Broken));
        let held = zip(zip::result::ZipError::Io(io::Error::from_raw_os_error(if cfg!(windows) { 32 } else { 26 })));
        assert_eq!(of_text(&held), Some(Fault::Held));
        // What the reader said stays in the text, for «Подробности».
        assert!(zip(zip::result::ZipError::InvalidArchive("no end".into())).ends_with("no end"));
    }

    #[test]
    fn unknown_stays_as_it_came() {
        assert_eq!(told("something odd"), "something odd");
        let full = format!("(os error {})", if cfg!(windows) { 112 } else { 28 });
        assert_eq!(told(&full), say(Fault::Full));
    }
}
