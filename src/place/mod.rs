//! Where Modivi's own file lies, and Modivi in the Start menu (Windows only: elsewhere none of this is shown).
//!
//! The installer (`installer/modivi.iss`) and the button here lead to the same: the file `Modivi.exe` in `Programs\Modivi`
//! of the player's own folder, or in the folder the player chose in the installer, and one shortcut `Modivi.lnk` in the
//! player's Start menu. So one after the other makes no second Modivi: the shortcut tells where the first one is. The list
//! of installed programs is the installer's alone: Modivi neither reads nor writes the registry.
//!
//! A file in «Загрузки» or a temporary folder would sooner or later be cleared away, so it may move to that lasting
//! place. Nothing is lost on the way: the file is copied and the copy opened, and only once that one has drawn its first
//! frame does it delete the old file and make the shortcut (`settle`). If it does not open, the copy goes again.

pub mod view;

use crate::net::update::{restart_with, side, swap};
use crate::os::{self, shortcut};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Given to the Modivi opened from the new place: the file it was copied from, and that a shortcut on the desktop is
/// wanted too.
pub const MOVED: &str = "--moved-from=";
pub const DESKTOP: &str = "--desktop-shortcut";

/// The folders all this is about; in the tests, made-up ones.
#[derive(Clone, Debug)]
pub struct Spots {
    pub home: PathBuf,      // the lasting place: a folder of Modivi's own where programs of this player alone go
    pub menu: PathBuf,      // the player's Start menu
    pub desktop: PathBuf,
    pub taskbar: PathBuf,   // the shortcuts pinned to the taskbar
    pub downloads: PathBuf,
    pub temp: PathBuf,
}

impl Spots {
    /// None where there is no Start menu. The tests never get the real one.
    pub fn of_system() -> Option<Spots> {
        if !cfg!(windows) || cfg!(test) {
            return None;
        }
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        let roaming = PathBuf::from(std::env::var_os("APPDATA")?);
        Some(Spots {
            home: os::user_programs().unwrap_or_else(|| local.join("Programs")).join("Modivi"),
            menu: os::start_menu()?,
            desktop: os::desktop()?,
            taskbar: roaming.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"),
            downloads: os::downloads(),
            temp: std::env::temp_dir(),
        })
    }
}

fn program(home: &Path) -> PathBuf {
    home.join("Modivi.exe")
}

/// Where the program's file lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    Stays,     // a folder nobody clears
    Downloads, // cleared by the player now and then
    Temp,      // opened right from an archive: the system clears it
}

/// macOS: opened right from Modivi's disk image, or from the folder macOS makes up for an app that was downloaded and not
/// moved with Finder since (App Translocation). The next time it is not there. An app kept on another disk stays.
fn passing(exe: &str) -> bool {
    let mut parts = exe.split('/').skip(1);
    if parts.clone().any(|p| p == "AppTranslocation") {
        return true;
    }
    // Opened twice, the image is "Modivi 1".
    let image = |disk: &str| disk.strip_prefix("Modivi").is_some_and(|n| n.trim_start().chars().all(|c| c.is_ascii_digit()));
    parts.next() == Some("Volumes") && parts.next().is_some_and(image) && parts.next() == Some("Modivi.app")
}

/// What the Start menu has.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    None,
    Here(PathBuf),           // this shortcut opens this file
    Other(PathBuf, PathBuf), // this shortcut opens another file, or one that is gone
}

/// What is known of the program's file.
#[derive(Clone, Debug)]
pub struct Known {
    pub file: PathBuf,
    pub home: PathBuf, // the lasting place, or the folder of the Modivi installed elsewhere
    pub at: At,
    pub entry: Entry,
    pub desktop: bool,         // a shortcut on the desktop opens this file
    pub pinned: bool,          // an icon on the taskbar opens this file
    pub there: Option<String>, // another Modivi lies in the lasting place already: its version ("none" if it does not say)
}

/// Whether both paths are one file: also through a short name or a link, and if it is gone, by the words alone.
fn same_place(a: &Path, b: &Path) -> bool {
    let whole = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.into()).to_string_lossy().to_lowercase();
    whole(a) == whole(b)
}

fn inside(file: &Path, dir: &Path) -> bool {
    let whole = |p: &Path| PathBuf::from(fs::canonicalize(p).unwrap_or_else(|_| p.into()).to_string_lossy().to_lowercase());
    whole(file).starts_with(whole(dir))
}

/// The shortcuts of a folder that have Modivi's name in theirs, also one the player made ("Modivi.exe — shortcut"); of the
/// folders in it too (`deep`). Others are not opened: a menu has hundreds.
fn named(dir: &Path, deep: bool) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
        if path.is_dir() {
            if deep {
                out.extend(named(&path, false));
            }
        } else if name.contains("modivi") && name.ends_with(".lnk") {
            out.push(path);
        }
    }
    out
}

fn leads(lnk: &Path, file: &Path) -> bool {
    shortcut::target(lnk).is_some_and(|to| same_place(&to, file))
}

fn entry(file: &Path, menu: &Path) -> Entry {
    let mut other = Entry::None;
    for lnk in named(menu, true) {
        match shortcut::target(&lnk) {
            Some(to) if same_place(&to, file) => return Entry::Here(lnk),
            // Its own name first: that is the one to mend.
            Some(to) if other == Entry::None || lnk.ends_with("Modivi.lnk") => other = Entry::Other(lnk, to),
            _ => {}
        }
    }
    other
}

/// The folder of a Modivi that is installed elsewhere already: where a shortcut in the menu or on the desktop leads, the
/// installer's own one first. Only to a `Modivi.exe`, as that file would be replaced; and not where it may be cleared away.
fn installed(spots: &Spots) -> Option<PathBuf> {
    let mut all = named(&spots.menu, true);
    all.sort_by_key(|l| !l.ends_with("Modivi.lnk"));
    all.extend(named(&spots.desktop, false));
    let lasting = |to: &PathBuf| to.file_name().is_some_and(|n| n.eq_ignore_ascii_case("Modivi.exe")) && to.is_file() && !inside(to, &spots.temp) && !inside(to, &spots.downloads);
    all.iter().filter_map(|l| shortcut::target(l)).find(lasting)?.parent().map(Into::into)
}

pub fn look(file: &Path, spots: &Spots) -> Known {
    let home = installed(spots).unwrap_or_else(|| spots.home.clone());
    let exe = program(&home);
    let here = same_place(file, &exe);
    Known {
        file: file.into(),
        home,
        at: match () {
            () if here => At::Stays,
            () if inside(file, &spots.temp) => At::Temp,
            () if inside(file, &spots.downloads) => At::Downloads,
            () => At::Stays,
        },
        entry: entry(file, &spots.menu),
        desktop: named(&spots.desktop, false).iter().any(|l| leads(l, file)),
        pinned: named(&spots.taskbar, false).iter().any(|l| leads(l, file)),
        there: (!here && exe.exists() && !same_bytes(file, &exe)).then(|| os::exe_version(&exe).unwrap_or_else(|| "none".into())),
    }
}

/// Puts a file into the Start menu, in the place of a shortcut to another one; and (`desktop`) on the desktop.
pub fn add(file: &Path, spots: &Spots, desktop: bool) -> std::io::Result<()> {
    match entry(file, &spots.menu) {
        Entry::Here(_) => {}
        Entry::Other(lnk, _) => shortcut::make(&lnk, file)?,
        Entry::None => shortcut::make(&spots.menu.join("Modivi.lnk"), file)?,
    }
    if desktop { shortcut::make(&spots.desktop.join("Modivi.lnk"), file) } else { Ok(()) }
}

/// Takes it out: the shortcut to this file alone.
pub fn remove(k: &Known) -> std::io::Result<()> {
    match &k.entry {
        Entry::Here(lnk) => fs::remove_file(lnk),
        _ => Ok(()),
    }
}

fn same_bytes(a: &Path, b: &Path) -> bool {
    let len = |p: &Path| fs::metadata(p).map(|m| m.len());
    matches!((len(a), len(b)), (Ok(a), Ok(b)) if a == b) && matches!((fs::read(a), fs::read(b)), (Ok(a), Ok(b)) if a == b)
}

/// Copies the program to its lasting place (`home`: `Known::home`) and opens it there (`run`: how). Ok: it has drawn its
/// first frame, and this one may close. Err: everything is as it was, with why.
///
/// It goes as an update does: what is there already keeps its name with ".old" until the new one has started, which takes
/// that file away (`update::tidy`). Where nothing was, an empty file stands for it.
pub fn move_to(file: &Path, home: &Path, run: impl FnOnce(&Path) -> std::process::Command) -> Result<(), String> {
    let exe = program(home);
    let (new, old) = (side(&exe, "new"), side(&exe, "old"));
    let folder_was = home.exists();
    let said = |e: std::io::Error| e.to_string();
    let first = !exe.exists();
    let moved = (|| {
        fs::create_dir_all(home).map_err(said)?;
        fs::copy(file, &new).map_err(said)?;
        if !same_bytes(file, &new) {
            return Err(t!("place-error-copy"));
        }
        if first {
            fs::write(&old, b"").map_err(said)?;
            fs::rename(&new, &exe).map_err(said)?;
        } else {
            swap(&exe, &new)?;
        }
        let waits = held(&old); // tells the new one that this one waits (`update::waited_for`)
        let started = restart_with(&exe, run(&exe));
        drop(waits);
        // Its own words only when what was there could not take its name back: they say where it is.
        started.map_err(|e| if !first && old.exists() { e } else { t!("place-error-start") })
    })();
    if moved.is_err() {
        let _ = fs::remove_file(&new);
        if first {
            // The empty file may have taken the name back (`update::roll_back`).
            for f in [&old, &exe] {
                let _ = fs::remove_file(f);
            }
        }
        if !folder_was {
            let _ = fs::remove_dir(home); // only while empty
        }
    }
    moved
}

/// Holds a file so that others may read, rename and delete it but not write, as a program that runs is held.
fn held(file: &Path) -> Option<fs::File> {
    let mut how = fs::File::options();
    how.read(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut how, 0x1 | 0x4); // FILE_SHARE_READ, FILE_SHARE_DELETE
    how.open(file).ok()
}

/// The new one has drawn its first frame: every shortcut to the old file leads to it, there is one in the menu (and on
/// the desktop, if wanted; `made`: how that went), and the file it was copied from goes, once the program there has closed. Only a file that is the same to the byte goes: the command line could
/// name any.
pub fn settle(from: &Path, me: &Path, spots: &Spots, desktop: bool, made: impl FnOnce(std::io::Result<()>)) {
    let mut old = named(&spots.menu, true).into_iter().chain(named(&spots.desktop, false)).filter(|l| leads(l, from));
    made(old.try_for_each(|l| shortcut::make(&l, me)).and_then(|()| add(me, spots, desktop)));
    if same_place(from, me) || !same_bytes(from, me) {
        return;
    }
    for _ in 0..240 {
        if fs::remove_file(from).is_ok() || !from.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(test)]
pub mod tests;
