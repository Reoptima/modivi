//! Writing over a file of the player's (the game's options, a mod's settings, a launcher's list). It is written whole:
//! beside the old one, then put in its place, so a write cut short (the power gone, a full disk) leaves the old one. And
//! it stays the file it was: a link to a file somewhere else (settings shared by several games) still leads there, its
//! rights are the same, and one that may only be read is not written.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Result, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Where the name `path` leads, through symbolic links: also through one to a file that is not there now.
pub(crate) fn target(path: &Path) -> PathBuf {
    let mut at = path.to_path_buf();
    for _ in 0..16 {
        let Ok(to) = fs::read_link(&at) else { return at };
        at = at.parent().unwrap_or(Path::new("")).join(to);
    }
    path.to_path_buf() // they lead in a circle: opening it tells so
}

/// Whether the file has another name somewhere (a hard link). A new file put in its place would leave that one with the
/// old text, so such a file is written in place.
pub(crate) fn shared(file: &Path) -> bool {
    crate::os::file_id(file).is_some_and(|f| f.links > 1)
}

/// A new text for a file, on the disk already but not in its place yet (`put`). Dropped, it is gone.
pub(crate) struct Staged {
    pub to: PathBuf,          // the file itself, where its name leads
    pub tmp: Option<PathBuf>, // the new text beside it; None: the file is written in place
    bytes: Vec<u8>,
}

/// `bytes` made ready to be the file at `path`. An error where the file there cannot be written now.
pub(crate) fn stage(path: &Path, bytes: &[u8]) -> Result<Staged> {
    let to = target(path);
    // Asked of the file itself: a new one could take the place of one that may only be read.
    let there = match OpenOptions::new().write(true).open(&to) {
        Ok(_) => true,
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        Err(e) => return Err(e),
    };
    let mut staged = Staged { tmp: None, bytes: bytes.to_vec(), to };
    if there && shared(&staged.to) {
        return Ok(staged);
    }
    let tmp = staged.to.with_file_name(format!(".{}.modivi-{}.part", super::changes::name(&staged.to), std::process::id()));
    let mut out = match File::create_new(&tmp) {
        // The file may be written, but its folder takes no new ones.
        Err(e) if there && e.kind() == ErrorKind::PermissionDenied => return Ok(staged),
        out => out?,
    };
    staged.tmp = Some(tmp.clone());
    out.write_all(bytes).and_then(|()| out.sync_all())?;
    drop(out);
    if there && crate::os::same_rights(&staged.to, &tmp).is_err() {
        let _ = fs::remove_file(tmp);
        staged.tmp = None;
    }
    Ok(staged)
}

impl Staged {
    pub fn put(&self) -> Result<()> {
        match &self.tmp {
            Some(tmp) => fs::rename(tmp, &self.to),
            None => within(&self.to, &self.bytes),
        }
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if let Some(tmp) = &self.tmp {
            let _ = fs::remove_file(tmp); // not there once it is put
        }
    }
}

/// The new text in place of the old one in the same file, from the first letter that differs: never empty on the way, and
/// after a write that fails the old one again. Only the power going at that very moment can leave a part of each.
fn within(file: &Path, new: &[u8]) -> Result<()> {
    let mut f = OpenOptions::new().read(true).write(true).open(file)?;
    let mut old = Vec::new();
    f.read_to_end(&mut old)?;
    let same = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let mut put = |text: &[u8]| {
        f.seek(SeekFrom::Start(same as u64))?;
        f.write_all(&text[same..])?;
        f.set_len(text.len() as u64)?;
        f.sync_all()
    };
    put(new).inspect_err(|_| {
        let _ = put(&old);
    })
}

/// `stage` and `put` at once. A file another program holds for a moment (an antivirus, a backup) is tried again.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tries = 0;
    loop {
        match stage(path, bytes).and_then(|s| s.put()) {
            Err(e) if tries < 4 && (crate::os::held(&e) || cfg!(windows) && e.kind() == ErrorKind::PermissionDenied) => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            other => return other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::changes;

    /// A symbolic link to a file; false where this Windows does not let a program make one.
    fn link(to: &Path, at: &Path) -> bool {
        #[cfg(unix)]
        std::os::unix::fs::symlink(to, at).unwrap();
        #[cfg(windows)]
        if let Err(e) = std::os::windows::fs::symlink_file(to, at) {
            eprintln!("no symbolic links here: {e}");
            return false;
        }
        true
    }

    fn is_link(path: &Path) -> bool {
        fs::symlink_metadata(path).unwrap().is_symlink()
    }

    fn text(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    /// One file of settings for two games, by a second name of it and by a symbolic link: each way Modivi writes settings
    /// keeps them one, and so does the undo.
    #[test]
    fn shared_settings_stay_shared() {
        let root = crate::testkit::game_folder("intact-shared");
        let far = root.join("other game");
        fs::create_dir_all(&far).unwrap();
        fs::create_dir_all(root.join("config")).unwrap();
        for hard in [true, false] {
            let _ = fs::remove_file(root.join("options.txt"));
            let _ = fs::remove_file(root.join("config/iris.properties"));
            let (options, iris) = (far.join("options.txt"), far.join("iris.properties"));
            fs::write(&options, "fov:0.5\nresourcePacks:[\"vanilla\"]\nkey_key.jump:key.keyboard.space\n").unwrap();
            fs::write(&iris, "shaderPack=a.zip\nenableShaders=true\n").unwrap();
            let pairs = [(&options, root.join("options.txt")), (&iris, root.join("config/iris.properties"))];
            if hard {
                pairs.iter().for_each(|(to, at)| fs::hard_link(to, at).unwrap());
            } else if !pairs.iter().all(|(to, at)| link(to, at)) {
                continue;
            }
            let one = |at: &Path, to: &Path| text(at) == text(to) && if hard { shared(at) } else { is_link(at) };
            let here = &pairs[0].1;

            changes::toggle(&root, crate::game::model::Kind::Pack, &root.join("resourcepacks/b.zip"), true).unwrap();
            assert!(one(here, &options) && text(&options).contains(r#"["vanilla","file/b.zip"]"#) && text(&options).contains("key.jump"), "{}", text(&options));
            changes::rename_refs(&root, crate::game::model::Kind::Shader, "a.zip", "a 2.zip");
            assert!(one(&pairs[1].1, &iris) && text(&iris).starts_with("shaderPack=a 2.zip"), "{}", text(&iris));

            let was = text(&options);
            let stamp = if hard { "hard" } else { "soft" };
            changes::write_journal(&root, stamp, &[changes::write(&root, here, "fov:1\n", stamp).unwrap()]);
            assert!(one(here, &options) && text(&options) == "fov:1\n");
            let back = format!("{stamp}-back");
            changes::restore(&root, &changes::backup_dir(&root).join(stamp), &back).unwrap();
            assert!(one(here, &options) && text(&options) == was, "{hard}: {}", text(&options));
            // And the undo undone.
            changes::restore(&root, &changes::backup_dir(&root).join(&back), &format!("{stamp}-again")).unwrap();
            assert!(one(here, &options) && text(&options) == "fov:1\n");

            // From the settings' editor: a value, and the file reset and brought back.
            use sha1::Digest;
            let sum = || Some(sha1::Sha1::digest(text(&iris).as_bytes()).into());
            let edit = |text: Option<&str>, stamp: &str| {
                let step = changes::edit(&root, &pairs[1].1, text, stamp, sum(), || true).unwrap();
                changes::write_journal(&root, stamp, &[step]);
            };
            edit(Some("x=1\n"), &format!("{stamp}-edit"));
            assert!(one(&pairs[1].1, &iris) && text(&iris) == "x=1\n");
            if !hard {
                edit(None, "reset");
                assert!(!iris.exists() && is_link(&pairs[1].1), "the settings go, not the link to them");
                changes::restore(&root, &changes::backup_dir(&root).join("reset"), "reset-back").unwrap();
                assert!(one(&pairs[1].1, &iris) && text(&iris) == "x=1\n");
            }
            assert!(crate::testkit::names(&far).iter().chain(&crate::testkit::names(&root)).all(|n| !n.ends_with(".part")));
        }
        let _ = fs::remove_dir_all(root);
    }

    /// A file the player made read-only, so the game does not change it, is not changed by Modivi either.
    #[test]
    fn a_read_only_file_stays() {
        let root = crate::testkit::game_folder("intact-readonly");
        let path = root.join("options.txt");
        let old = "fov:0.5\nresourcePacks:[\"vanilla\"]\n";
        fs::write(&path, old).unwrap();
        let only_read = |on: bool| {
            let mut may = fs::metadata(&path).unwrap().permissions();
            #[cfg(unix)]
            std::os::unix::fs::PermissionsExt::set_mode(&mut may, if on { 0o400 } else { 0o600 });
            #[cfg(windows)]
            may.set_readonly(on);
            fs::set_permissions(&path, may).unwrap();
        };
        only_read(true);
        assert!(write(&path, b"new").is_err());
        assert!(changes::toggle(&root, crate::game::model::Kind::Pack, &root.join("resourcepacks/b.zip"), true).is_err());
        assert!(changes::write(&root, &path, "new", "a").is_err());
        assert_eq!((text(&path), crate::testkit::names(&root).iter().any(|n| n.ends_with(".part"))), (old.to_string(), false));
        only_read(false);
        write(&path, b"new").unwrap();
        assert_eq!(text(&path), "new");
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&fs::metadata(&path).unwrap().permissions()) & 0o777, 0o600, "its rights stay");
        let _ = fs::remove_dir_all(root);
    }

    /// Who may read and write a file, set by hand for it alone, is the same after Modivi writes it.
    #[test]
    #[cfg(windows)]
    fn rights_stay() {
        let root = crate::testkit::temp("intact-rights");
        let path = root.join("options.txt");
        fs::write(&path, "old").unwrap();
        let icacls = |more: &[&str]| {
            let said = std::process::Command::new("icacls").arg(&path).args(more).output().unwrap();
            assert!(said.status.success(), "{said:?}");
            String::from_utf8_lossy(&said.stdout).into_owned()
        };
        let usual = icacls(&[]);
        icacls(&["/grant", "*S-1-1-0:(R)"]); // everyone
        let given = icacls(&[]);
        write(&path, b"new").unwrap();
        assert_eq!((text(&path), icacls(&[])), ("new".to_string(), given.clone()));
        assert_ne!(usual, given);
        let _ = fs::remove_dir_all(root);
    }

    /// Until the new text is in its place the old one is whole there, and a new text that does not get there leaves nothing
    /// behind. In place, a shorter and a longer text both come out right.
    #[test]
    fn a_write_cut_short_leaves_the_old_file() {
        let root = crate::testkit::temp("intact-cut");
        let (path, twin) = (root.join("options.txt"), root.join("twin.txt"));
        fs::write(&path, "all the keys").unwrap();
        let staged = stage(&path, b"new keys").unwrap();
        assert_eq!((text(&path).as_str(), crate::testkit::names(&root).len()), ("all the keys", 2));
        drop(staged);
        assert_eq!(crate::testkit::names(&root), ["options.txt"]);
        fs::hard_link(&path, &twin).unwrap();
        for new in ["all", "all the keys and more", "", "other"] {
            write(&path, new.as_bytes()).unwrap();
            assert_eq!((text(&path).as_str(), text(&twin).as_str()), (new, new));
        }
        write(&root.join("new.txt"), b"new").unwrap();
        assert_eq!(text(&root.join("new.txt")), "new");
        let _ = fs::remove_dir_all(root);
    }
}
