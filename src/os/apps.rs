//! Other apps on this computer that Modivi hands something to, and whether they are here at all.

use std::path::Path;
use std::process::Command;

/// Has the app for links of this kind (`codex://…`) show the link. False: this computer has no such app.
pub fn link(link: &str) -> bool {
    #[cfg(windows)]
    {
        let here = link.split_once(':').is_some_and(|(kind, _)| taken(kind));
        if here {
            super::open(link);
        }
        here
    }
    // Both say themselves whether there was an app for it.
    #[cfg(unix)]
    {
        Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(link).status().is_ok_and(|s| s.success())
    }
}

/// Whether an app is there for links of this kind.
#[cfg(windows)]
fn taken(kind: &str) -> bool {
    #[link(name = "shlwapi", kind = "raw-dylib")]
    unsafe extern "system" {
        fn AssocQueryStringW(flags: u32, what: u32, kind: *const u16, verb: *const u16, out: *mut u16, len: *mut u32) -> i32;
    }
    const IS_PROTOCOL: u32 = 0x1000;
    const APP_NAME: u32 = 4;
    let kind: Vec<u16> = kind.encode_utf16().chain([0]).collect();
    let mut len = 0;
    // SAFETY: `kind` ends with a zero and lives through the call; with no room given for the name, only its length is
    // written, to `len`. An error is below zero.
    unsafe { AssocQueryStringW(IS_PROTOCOL, APP_NAME, kind.as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut len) >= 0 }
}

/// Has Claude's app show the extension in `file` (`.mcpb`). False: the app is not on this computer.
pub fn claude(file: &Path) -> bool {
    // The app from the Microsoft Store does not say that such files are its own, so opening one leads nowhere: the app
    // is started with it, by the name Windows keeps for it, or where the app's own installer puts it.
    #[cfg(windows)]
    {
        let Some(local) = std::env::var_os("LOCALAPPDATA") else { return false };
        [r"Microsoft\WindowsApps\claude-desktop.exe", r"AnthropicClaude\claude.exe"].iter().any(|exe| Command::new(Path::new(&local).join(exe)).arg(file).spawn().is_ok())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").args(["-a", "Claude"]).arg(file).status().is_ok_and(|s| s.success())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("claude-desktop").arg(file).spawn().is_ok()
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn a_kind_of_link_without_an_app_is_known() {
        assert!(super::taken("https"));
        assert!(!super::taken("modivi-no-such-app"));
        assert!(!super::link("modivi-no-such-app://x"), "nothing is opened");
    }
}
