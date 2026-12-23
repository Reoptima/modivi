//! Updating Modivi itself from its GitHub releases (the repository named in `Cargo.toml`), checked by SHA-256.
//!
//! At most once a day, in the background and only while the setting is on, GitHub's latest release is compared
//! with this version. A newer one shows a quiet note in the side menu; its window tells what is new and has
//! «Обновить». The file for this system is checked against the release's `SHA256SUMS.txt` (made by
//! `.github/workflows/build.yml`) and against the SHA-256 GitHub itself keeps of the file, then put in place so
//! that nothing is lost: the running program is renamed to `<name>.old`, the new one takes its name, and the old
//! one is deleted only by the new one once it has started (`tidy`). If the new one does not start, the old one is
//! put back (`restart`). On macOS all this is done with the whole app ("Modivi.app"), not with the program in it: the
//! app's signature seals its every file, and with a new program among the old ones it would not hold.
//!
//! A release marked as a draft or as a pre-release is not offered: GitHub's "latest release" is never one. With betas
//! chosen in the settings (`prefs::UPDATE_BETAS`), the newest of all its releases is: a beta, or an ordinary one newer
//! than every beta. A beta with that switched off can go back to the latest finished release, though it is older
//! (`Found::stable`): only when the player asks, and by the same way. The note in the side menu, the windows and the
//! settings' part are `update_view.rs`.

use crate::game::version::{cmp_ver, pre_release};
use crate::net;
use serde_json::Value;
use std::cmp::Ordering;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

/// This program's version.
pub(crate) const CURRENT: &str = env!("CARGO_PKG_VERSION");
pub(super) const DAY: u64 = 24 * 3600;
/// The release's file for this system, as `.github/workflows/build.yml` names it; None where it makes none.
const ASSET: Option<&str> = if cfg!(all(windows, target_arch = "x86_64")) {
    Some("Modivi.exe")
} else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
    Some("modivi-linux-x86_64.tar.gz")
} else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
    Some("Modivi-macos.zip")
} else {
    None
};
/// Every file's SHA-256 in a release, as `sha256sum` writes them.
const SUMS: &str = "SHA256SUMS.txt";
/// No build of Modivi is anywhere near this big; a bigger answer is not one.
const MOST: u64 = 300 << 20;

/// The repository's "owner/name", if it is on GitHub.
pub(super) fn repo() -> Option<&'static str> {
    let r = env!("CARGO_PKG_REPOSITORY").strip_prefix("https://github.com/")?.trim_end_matches('/');
    let r = r.strip_suffix(".git").unwrap_or(r);
    (r.split('/').count() == 2 && r.split('/').all(|p| !p.is_empty())).then_some(r)
}

// ---------- asking GitHub ----------

/// What GitHub's answer means for this program.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub(super) newer: Option<Release>,
    pub(super) stable: Option<Release>, // for a beta, betas not wanted: the latest finished version, older than it
}

/// A release of Modivi on GitHub.
#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String, // "0.2.0"
    pub(super) beta: bool, // not a finished version: "0.2.0-beta.1", or marked so on GitHub
    pub(super) notes: String, // what is new, in Markdown
    pub(super) page: String,  // the release on GitHub
    pub(super) file: Option<Asset>, // the file for this system, when the release has it and the sums to check it by
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Asset {
    name: String,
    url: String,
    pub(super) size: u64,
    sums: String,             // where the release's SHA256SUMS.txt is
    digest: Option<[u8; 32]>, // the SHA-256 GitHub keeps of the file (it does for files put up since mid-2025)
}

/// Asks GitHub for the latest release, or with `betas` for all the recent ones. Nothing found: there is nothing newer (or
/// no release at all yet).
pub fn check(betas: bool) -> Result<Found, String> {
    let Some(repo) = repo() else { return Ok(Found::default()) };
    let url = format!("https://api.github.com/repos/{repo}/releases{}", if betas { "" } else { "/latest" });
    let answer = net::AGENT.get(&url).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28").call();
    let j: Value = match answer {
        Ok(mut r) => r.body_mut().with_config().limit(4 << 20).read_json().map_err(|e| e.to_string())?,
        // No release yet (and a private repository, to anyone outside it): nothing to update to.
        Err(ureq::Error::StatusCode(404)) => return Ok(Found::default()),
        // Without signing in GitHub answers 60 questions an hour from one address, shared by every program on it.
        Err(ureq::Error::StatusCode(403 | 429)) => return Err(t!("update-error-busy")),
        Err(e) => return Err(net::told(&e)),
    };
    if betas { newest(&j, repo, ASSET, CURRENT) } else { latest(&j, repo, ASSET, CURRENT) }
}

/// What GitHub's answer about the latest release means here: offered when it is newer; when it is older, a beta can go
/// back to it. Not a draft or a pre-release either way.
fn latest(j: &Value, repo: &str, asset: Option<&str>, current: &str) -> Result<Found, String> {
    let r = release(j, repo, asset)?;
    if j["draft"] == true || j["prerelease"] == true {
        return Ok(Found::default());
    }
    Ok(match cmp_ver(&r.version, current) {
        Ordering::Greater => Found { newer: Some(r), stable: None },
        Ordering::Less if pre_release(current) && !r.beta => Found { newer: None, stable: Some(r) },
        _ => Found::default(),
    })
}

/// What GitHub's list of releases means here, betas among them: the greatest version of all counts, so a finished
/// 0.2.0 comes after 0.2.0-beta.2.
fn newest(j: &Value, repo: &str, asset: Option<&str>, current: &str) -> Result<Found, String> {
    let all = j.as_array().ok_or_else(|| t!("update-error-answer"))?;
    let tag = |r: &Value| r["tag_name"].as_str().unwrap_or_default().to_string();
    let top = all.iter().filter(|r| r["draft"] != true).max_by(|a, b| cmp_ver(&tag(a), &tag(b)));
    let top = top.map(|r| release(r, repo, asset)).transpose()?;
    Ok(Found { newer: top.filter(|r| cmp_ver(&r.version, current) == Ordering::Greater), stable: None })
}

/// A release GitHub told of: with the file `asset` and the sums to check it by, if the release has both.
fn release(j: &Value, repo: &str, asset: Option<&str>) -> Result<Release, String> {
    let tag = j["tag_name"].as_str().filter(|t| !t.is_empty()).ok_or_else(|| t!("update-error-answer"))?;
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    // Files only from this repository's releases: GitHub sends them on from there to its file servers itself.
    let from = format!("https://github.com/{repo}/releases/download/");
    let assets = j["assets"].as_array().map_or(&[][..], Vec::as_slice);
    let find = |name: &str| assets.iter().find(|a| a["name"] == name).and_then(|a| Some((a, a["browser_download_url"].as_str().filter(|u| u.starts_with(&from))?)));
    let file = match (asset.and_then(find), find(SUMS)) {
        (Some((a, url)), Some((_, sums))) => Some(Asset {
            name: asset.unwrap_or_default().into(),
            url: url.into(),
            size: a["size"].as_u64().unwrap_or(0),
            sums: sums.into(),
            digest: a["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).and_then(hex32),
        }),
        _ => None,
    };
    let page = j["html_url"].as_str().filter(|u| u.starts_with(&format!("https://github.com/{repo}/"))).map_or_else(|| format!("https://github.com/{repo}/releases"), String::from);
    let beta = j["prerelease"] == true || pre_release(&version);
    Ok(Release { version, beta, notes: j["body"].as_str().unwrap_or_default().trim().into(), page, file })
}

/// 64 hex digits -> 32 bytes.
fn hex32(s: &str) -> Option<[u8; 32]> {
    let s = s.trim().as_bytes();
    if s.len() != 64 {
        return None;
    }
    let mut out = [0; 32];
    for (o, pair) in out.iter_mut().zip(s.chunks(2)) {
        *o = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(out)
}

/// The SHA-256 of `name` in a sums file: "<64 hex digits>  <name>" a line ("*<name>" when made in binary mode).
fn sum_for(text: &str, name: &str) -> Option<[u8; 32]> {
    text.lines().find_map(|l| {
        let (hash, file) = l.trim().split_once(char::is_whitespace)?;
        let file = file.trim_start();
        (file.strip_prefix('*').unwrap_or(file) == name).then(|| hex32(hash))?
    })
}

// ---------- getting the new version ----------

/// The macOS app a program is in: "…/Modivi.app" for "…/Modivi.app/Contents/MacOS/modivi".
fn app(exe: &Path) -> Option<&Path> {
    let inner = exe.parent().filter(|d| d.ends_with("Contents/MacOS"))?;
    inner.parent()?.parent().filter(|d| d.extension().is_some_and(|e| e.eq_ignore_ascii_case("app")))
}

/// What an update puts anew: the program, or the whole macOS app it is in.
fn whole(exe: &Path) -> &Path {
    app(exe).unwrap_or(exe)
}

/// Deletes a file, or a folder with all in it (a macOS app is one).
pub(super) fn clear(path: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) }
}

/// A file next to the program: "Modivi.exe" -> "Modivi.exe.old"; next to the whole app on macOS: "Modivi.app.old".
pub(crate) fn side(exe: &Path, ext: &str) -> PathBuf {
    let exe = whole(exe);
    let name = exe.file_name().map_or_else(|| "modivi".into(), |n| n.to_string_lossy().into_owned());
    exe.with_file_name(format!("{name}.{ext}"))
}

/// Gets the new version next to the running program (`<name>.new`) and checks it: its SHA-256 must be the one in
/// the release's sums file, and the one GitHub keeps, if it keeps one. Err("") when stopped with «Отменить».
pub(super) fn fetch(a: &Asset, exe: &Path, done: &AtomicU64, stop: &AtomicBool) -> Result<PathBuf, String> {
    let sums = net::AGENT.get(&a.sums).call().and_then(|mut r| r.body_mut().with_config().limit(1 << 20).read_to_string()).map_err(|e| net::told(&e))?;
    let want = sum_for(&sums, &a.name).ok_or_else(|| t!("update-error-sums"))?;
    if a.digest.is_some_and(|d| d != want) {
        return Err(t!("update-error-damaged")); // the release's two lists of sums disagree
    }
    let new = side(exe, "new");
    // On Windows the file is the program itself; elsewhere it is packed, and taken out after the check.
    let packed = !a.name.ends_with(".exe");
    let got = if packed { side(exe, "download") } else { new.clone() };
    let out = fs::File::create(&got).map_err(in_folder)?;
    let result = download(&a.url, out, done, stop)
        .and_then(|hash| if hash == want { Ok(()) } else { Err(t!("update-error-damaged")) })
        .and_then(|()| match app(exe) {
            _ if !packed => Ok(()),
            Some(_) => unpack_app(&got, &new),
            None => unpack(&got, &a.name, &new),
        });
    if packed {
        let _ = fs::remove_file(&got);
    }
    if let Err(e) = result {
        let _ = clear(&new);
        return Err(e);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&new, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    Ok(new)
}

/// Downloads `url` into `out`, counting into `done`; ends when `stop` is set (Err("")). The file's SHA-256.
fn download(url: &str, mut out: fs::File, done: &AtomicU64, stop: &AtomicBool) -> Result<[u8; 32], String> {
    let mut answer = net::AGENT.get(url).call().map_err(|e| net::told(&e))?;
    let mut body = answer.body_mut().with_config().limit(MOST).reader();
    let (mut hash, mut buf) = (Sha256::new(), vec![0; 64 * 1024]);
    loop {
        if stop.load(Relaxed) {
            return Err(String::new());
        }
        let n = body.read(&mut buf).map_err(net::came_apart)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done.fetch_add(n as u64, Relaxed);
    }
    out.sync_all().map_err(|e| e.to_string())?; // on the disk before it takes the program's place
    Ok(hash.finish())
}

/// Takes the whole macOS app out of its .zip into the folder `to`: "Modivi.app/Contents/…" becomes "<to>/Contents/…".
/// Every file as it was sealed, and nothing else: a file more or less, and the signature does not hold.
fn unpack_app(packed: &Path, to: &Path) -> Result<(), String> {
    let damaged = |_| t!("update-error-damaged");
    let mut zip = zip::ZipArchive::new(std::io::BufReader::new(fs::File::open(packed).map_err(in_folder)?)).map_err(damaged)?;
    let _ = clear(to); // left from a download cut off
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(damaged)?;
        let Some(name) = f.enclosed_name() else { return Err(t!("update-error-damaged")) };
        let Ok(inner) = name.strip_prefix("Modivi.app") else { continue };
        let at = to.join(inner);
        if f.is_dir() {
            fs::create_dir_all(&at).map_err(in_folder)?;
            continue;
        }
        at.parent().map_or(Ok(()), fs::create_dir_all).map_err(in_folder)?;
        let mut out = fs::File::create(&at).map_err(in_folder)?;
        std::io::copy(&mut (&mut f).take(MOST), &mut out).map_err(in_folder)?;
        #[cfg(unix)]
        if f.unix_mode().is_some_and(|m| m & 0o111 != 0) {
            use std::os::unix::fs::PermissionsExt;
            out.set_permissions(fs::Permissions::from_mode(0o755)).map_err(in_folder)?;
        }
    }
    let all = ["Contents/MacOS/modivi", "Contents/Info.plist", "Contents/_CodeSignature/CodeResources"].iter().all(|f| to.join(f).is_file());
    if all { Ok(()) } else { Err(t!("update-error-damaged")) }
}

/// Takes the program out of a release's package: "modivi" from the Linux .tar.gz, the program inside the macOS
/// app from its .zip (for one run without the app around it).
fn unpack(packed: &Path, name: &str, to: &Path) -> Result<(), String> {
    let file = fs::File::open(packed).map_err(|e| e.to_string())?;
    let program = if name.ends_with(".tar.gz") {
        tar_entry(flate2::read::GzDecoder::new(file), "modivi")
    } else {
        zip::ZipArchive::new(std::io::BufReader::new(file)).ok().and_then(|mut z| {
            let mut f = z.by_name("Modivi.app/Contents/MacOS/modivi").ok()?;
            let mut v = Vec::new();
            f.read_to_end(&mut v).ok().map(|_| v)
        })
    };
    let program = program.filter(|p| !p.is_empty()).ok_or_else(|| t!("update-error-damaged"))?;
    fs::write(to, program).map_err(|e| e.to_string())
}

/// The file `name` in a tar archive (512-byte headers, each file's size in octal, its data padded to 512).
fn tar_entry(mut r: impl Read, name: &str) -> Option<Vec<u8>> {
    let mut head = [0u8; 512];
    loop {
        r.read_exact(&mut head).ok()?;
        if head.iter().all(|&b| b == 0) {
            return None; // the end
        }
        let field = |from: usize, to: usize| {
            let f = &head[from..to];
            String::from_utf8_lossy(&f[..f.iter().position(|&c| c == 0).unwrap_or(f.len())]).into_owned()
        };
        let size = u64::from_str_radix(field(124, 136).trim(), 8).ok()?;
        let mut path = field(0, 100);
        let prefix = field(345, 500);
        if &head[257..262] == b"ustar" && !prefix.is_empty() {
            path = format!("{prefix}/{path}");
        }
        let mut data = Vec::new();
        (&mut r).take(size).read_to_end(&mut data).ok()?;
        if data.len() as u64 != size {
            return None;
        }
        std::io::copy(&mut (&mut r).take((512 - size % 512) % 512), &mut std::io::sink()).ok()?;
        if matches!(head[156], b'0' | 0) && path.trim_start_matches("./") == name {
            return Some(data);
        }
    }
}

/// Puts the new version in the running program's place. The running one only changes its name (Windows lets a
/// running program be renamed, not deleted), so there is something to go back to until the new one has started.
pub(crate) fn swap(exe: &Path, new: &Path) -> Result<(), String> {
    let old = side(exe, "old");
    let exe = whole(exe);
    let failed = |e| {
        let _ = clear(new);
        in_folder(e)
    };
    if old.exists() {
        clear(&old).map_err(failed)?; // left from an update before
    }
    fs::rename(exe, &old).map_err(failed)?;
    if let Err(e) = fs::rename(new, exe) {
        let _ = fs::rename(&old, exe);
        return Err(failed(e));
    }
    Ok(())
}

/// Why a file in the program's folder could not be made or renamed. No right to change that folder (or a cause not
/// known) says to update by hand from the page; no room, a file held by another program and the like are told by
/// `net::say`, with the system's own text under «Подробности».
fn in_folder(e: std::io::Error) -> String {
    match crate::fault::of_io(&e) {
        None | Some(crate::fault::Fault::Denied) => t!("update-error-folder"),
        Some(_) => e.to_string(),
    }
}

/// Starts the new version (with the same game folder) and waits until it has started for real: then it lets go of
/// the old program (`tidy`), and this one may close. If it closes before that, the old program is put back.
pub(super) fn restart(exe: &Path) -> Result<(), String> {
    let mut new = std::process::Command::new(exe);
    new.args(crate::start::same_again());
    restart_with(exe, new)
}

/// Whether the Modivi before this update still runs and waits for this one's first frame (`restart_with`). If this one
/// fails it must go at once, with no message of its own: the one before takes its place back and says so.
pub fn waited_for() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let old = side(&exe, "old");
    // Windows lets nobody write into a program that runs; elsewhere the file being there has to do.
    if cfg!(windows) { fs::File::options().write(true).open(old).is_err_and(|e| crate::os::held(&e)) } else { old.exists() }
}

/// Starts a program just written. Linux will not start a file still open for writing ("Text file busy"), and a
/// process another thread starts while the file is being written holds a copy of that handle until its own exec:
/// usually a moment, so more tries, a short wait apart. On a computer under load (the tests on GitHub) half a second
/// was once not enough: up to five.
fn spawn(c: &mut std::process::Command) -> std::io::Result<std::process::Child> {
    let since = std::time::Instant::now();
    loop {
        match c.spawn() {
            Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && since.elapsed() < Duration::from_secs(5) => {
                std::thread::sleep(Duration::from_millis(50));
            }
            started => return started,
        }
    }
}

pub(crate) fn restart_with(exe: &Path, mut new: std::process::Command) -> Result<(), String> {
    let old = side(exe, "old");
    let mut child = match spawn(&mut new) {
        Ok(c) => c,
        Err(_) => return Err(roll_back(exe)),
    };
    let since = Instant::now();
    loop {
        if !old.exists() {
            return Ok(());
        }
        if !matches!(child.try_wait(), Ok(None)) {
            return Err(roll_back(exe));
        }
        if since.elapsed() > Duration::from_secs(60) {
            return Ok(()); // it runs, only slowly; it will tidy up when it gets there
        }
        std::thread::sleep(Duration::from_millis(150));
    }
}

/// The new version did not start: the old one takes its name back. Returns what to say.
fn roll_back(exe: &Path) -> String {
    let old = side(exe, "old");
    let exe = whole(exe);
    // Windows lets go of a program's file a moment after it closes.
    for _ in 0..40 {
        if clear(exe).is_ok() || !exe.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if fs::rename(&old, exe).is_ok() { t!("update-error-start") } else { t!("update-error-start-file", file = old.display().to_string()) }
}

/// Run by the new version once it has started: the old program is not needed any more. It may still be running
/// for a moment; Windows will not delete it then, but lets it be renamed, which also tells it to close.
pub(super) fn tidy(exe: &Path) {
    // A download cut off when the program was closed: at a start no download is under way.
    for half in ["new", "download"] {
        let _ = clear(&side(exe, half));
    }
    let (old, gone) = (side(exe, "old"), side(exe, "del"));
    if old.exists() && clear(&old).is_err() {
        let _ = fs::rename(&old, &gone);
    }
    for _ in 0..240 {
        if !gone.exists() || clear(&gone).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

// ---------- SHA-256 ----------

/// SHA-256 (FIPS 180-4). About fifty lines, so kept here rather than a library for it; checked below against the
/// standard's examples.
struct Sha256 {
    h: [u32; 8],
    block: [u8; 64],
    filled: usize,
    total: u64,
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74,
    0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d,
    0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e,
    0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
    0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

impl Sha256 {
    fn new() -> Self {
        let h = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
        Sha256 { h, block: [0; 64], filled: 0, total: 0 }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total += data.len() as u64;
        while !data.is_empty() {
            let take = (64 - self.filled).min(data.len());
            self.block[self.filled..self.filled + take].copy_from_slice(&data[..take]);
            (self.filled, data) = (self.filled + take, &data[take..]);
            if self.filled == 64 {
                compress(&mut self.h, &self.block);
                self.filled = 0;
            }
        }
    }

    fn finish(mut self) -> [u8; 32] {
        let bits = self.total.wrapping_mul(8);
        self.update(&[0x80]);
        while self.filled != 56 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());
        let mut out = [0; 32];
        for (o, h) in out.chunks_mut(4).zip(self.h) {
            o.copy_from_slice(&h.to_be_bytes());
        }
        out
    }
}

fn compress(h: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, word) in block.chunks(4).enumerate() {
        w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let t1 = hh.wrapping_add(s1).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
        (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(t2));
    }
    for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
        *x = x.wrapping_add(y);
    }
}

// ---------- what is new: an article ----------

/// The article about this version, built into the program from the newest `news/<version>/` folder that is not
/// newer than it (`build.rs`): its version (empty: there is none), its
/// texts by language ("ru", "en"), its pictures by file name.
pub(super) mod built {
    include!(concat!(env!("OUT_DIR"), "/news.rs"));
}

/// Where egui's loaders find the built-in article's pictures: "news:" + the file name.
pub(super) const NEWS: &str = "news:";

/// The built-in article in the window's language; English for the languages it is not written in.
pub(super) fn news_text(lang: &str) -> &'static str {
    let find = |l: &str| built::TEXTS.iter().find(|(code, _)| code.eq_ignore_ascii_case(l)).map(|(_, t)| *t);
    find(lang).or_else(|| find("en")).or_else(|| built::TEXTS.first().map(|(_, t)| *t)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(b: [u8; 32]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    fn sha(data: &[u8]) -> String {
        let mut s = Sha256::new();
        s.update(data);
        hex(s.finish())
    }

    /// The examples of FIPS 180-4 (and sizes around the padding's edge), the same as Python's hashlib gives.
    #[test]
    fn sha256_examples() {
        assert_eq!(sha(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
        assert_eq!(sha(&[b'a'; 55]), "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318");
        assert_eq!(sha(&[b'a'; 56]), "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a");
        assert_eq!(sha(&[b'a'; 64]), "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb");
        // A million "a", given in uneven pieces, as a download comes.
        let mut s = Sha256::new();
        let mut left = 1_000_000;
        for n in [1, 63, 64, 65, 4096, 7].iter().cycle() {
            let n = (*n).min(left);
            s.update(&vec![b'a'; n]);
            left -= n;
            if left == 0 {
                break;
            }
        }
        assert_eq!(hex(s.finish()), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    /// GitHub's answer for the latest release, cut down from a real one (cli/cli, Nov 2026) to what is read here,
    /// with Modivi's file names from `.github/workflows/build.yml`.
    const LATEST: &str = r#"{
        "url": "https://api.github.com/repos/Reoptima/modivi/releases/1",
        "html_url": "https://github.com/Reoptima/modivi/releases/tag/v0.2.0",
        "tag_name": "v0.2.0", "name": "Modivi 0.2.0", "draft": false, "immutable": true, "prerelease": false,
        "published_at": "2026-11-12T19:03:51Z",
        "assets": [
            {"name": "Modivi-Setup.exe", "size": 11000000,
             "browser_download_url": "https://github.com/Reoptima/modivi/releases/download/v0.2.0/Modivi-Setup.exe"},
            {"name": "Modivi.exe", "state": "uploaded", "size": 12582912,
             "digest": "sha256:b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
             "browser_download_url": "https://github.com/Reoptima/modivi/releases/download/v0.2.0/Modivi.exe"},
            {"name": "modivi-linux-x86_64.tar.gz", "size": 9000000, "digest": null,
             "browser_download_url": "https://github.com/Reoptima/modivi/releases/download/v0.2.0/modivi-linux-x86_64.tar.gz"},
            {"name": "Modivi-macos.zip", "size": 20000000,
             "browser_download_url": "https://elsewhere.example/Modivi-macos.zip"},
            {"name": "SHA256SUMS.txt", "size": 300,
             "browser_download_url": "https://github.com/Reoptima/modivi/releases/download/v0.2.0/SHA256SUMS.txt"}
        ],
        "body": "* Light theme\r\n* Faster lists"
    }"#;

    #[test]
    fn reads_the_latest_release() {
        let j: Value = serde_json::from_str(LATEST).unwrap();
        let r = latest(&j, "Reoptima/modivi", Some("Modivi.exe"), "0.1.0").unwrap().newer.expect("0.2.0 is newer");
        assert_eq!((r.version.as_str(), r.notes.as_str(), r.page.as_str()), ("0.2.0", "* Light theme\r\n* Faster lists", "https://github.com/Reoptima/modivi/releases/tag/v0.2.0"));
        let a = r.file.expect("a file for Windows");
        assert_eq!((a.size, a.url.as_str()), (12582912, "https://github.com/Reoptima/modivi/releases/download/v0.2.0/Modivi.exe"));
        assert_eq!(a.sums, "https://github.com/Reoptima/modivi/releases/download/v0.2.0/SHA256SUMS.txt");
        assert_eq!(a.digest.map(hex).as_deref(), Some("b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a"));
        // Linux has no digest (an older file): the sums file is enough. macOS's file is not where releases are.
        let linux = release(&j, "Reoptima/modivi", Some("modivi-linux-x86_64.tar.gz")).unwrap().file.unwrap();
        assert!(linux.digest.is_none());
        assert!(release(&j, "Reoptima/modivi", Some("Modivi-macos.zip")).unwrap().file.is_none());
        assert!(release(&j, "Reoptima/modivi", None).unwrap().file.is_none(), "a system without builds: the page only");
        // Not newer, or not a release for everyone: nothing.
        for current in ["0.2.0", "0.10.0", "1.0.0"] {
            assert_eq!(latest(&j, "Reoptima/modivi", Some("Modivi.exe"), current).unwrap(), Found::default(), "{current}");
        }
        let mut pre = j.clone();
        pre["prerelease"] = true.into();
        assert_eq!(latest(&pre, "Reoptima/modivi", Some("Modivi.exe"), "0.1.0").unwrap(), Found::default());
        let mut draft = j.clone();
        draft["draft"] = true.into();
        assert_eq!(latest(&draft, "Reoptima/modivi", Some("Modivi.exe"), "0.1.0").unwrap(), Found::default());
        // Files from another repository are not taken, whatever the answer says.
        assert!(release(&j, "someone/else", Some("Modivi.exe")).unwrap().file.is_none());
        assert!(latest(&serde_json::json!({"message": "Not Found"}), "Reoptima/modivi", Some("Modivi.exe"), "0.1.0").is_err());
    }

    /// Betas switched off on a beta: the finished version is there to go back to while it is the older one, and is offered
    /// as any update once it is newer. A finished version has nothing to go back to, nor is a beta anything to go back
    /// to. (No release at all: GitHub answers 404, which finds nothing.)
    #[test]
    fn a_beta_can_go_back() {
        let look = |latest: &Value, current: &str| {
            let f = super::latest(latest, "Reoptima/modivi", Some("Modivi.exe"), current).unwrap();
            (f.newer.map(|r| r.version), f.stable.map(|r| r.version))
        };
        let v = |s: &str| Some(s.to_string());
        assert_eq!(look(&listed("0.1.0"), "0.1.1-beta.1"), (None, v("0.1.0")), "the beta is newer");
        assert_eq!(look(&listed("0.1.0"), "0.2.0-rc1"), (None, v("0.1.0")));
        assert_eq!(look(&listed("0.1.1"), "0.1.1-beta.1"), (v("0.1.1"), None), "its finished version is out");
        assert_eq!(look(&listed("0.1.2"), "0.1.1-beta.1"), (v("0.1.2"), None));
        assert_eq!(look(&listed("0.1.0"), "0.1.1"), (None, None), "not a beta");
        assert_eq!(look(&listed("0.1.0-beta.1"), "0.1.1-beta.1"), (None, None), "that is a beta too");
        // The same file and sums as for an update; with betas on, nothing to go back to is looked for.
        let back = super::latest(&listed("0.1.0"), "Reoptima/modivi", Some("Modivi.exe"), "0.1.1-beta.1").unwrap().stable.unwrap();
        assert_eq!(back.file.unwrap().url, "https://github.com/Reoptima/modivi/releases/download/v0.1.0/Modivi.exe");
        let all = Value::Array(vec![listed("0.1.0"), listed("0.1.1-beta.1")]);
        assert_eq!(newest(&all, "Reoptima/modivi", Some("Modivi.exe"), "0.1.1-beta.1").unwrap(), Found::default());
        for odd in [("draft", "0.1.0"), ("prerelease", "0.1.0")] {
            let mut j = listed(odd.1);
            j[odd.0] = true.into();
            assert_eq!(look(&j, "0.1.1-beta.1"), (None, None), "{}", odd.0);
        }
    }

    /// One release in GitHub's list, with the files for Windows and Linux; a version with a "-" is a pre-release, as
    /// `.github/workflows/build.yml` marks it.
    fn listed(version: &str) -> Value {
        let file = |name: &str| serde_json::json!({"name": name, "size": 5, "browser_download_url": format!("https://github.com/Reoptima/modivi/releases/download/v{version}/{name}")});
        serde_json::json!({
            "tag_name": format!("v{version}"), "draft": false, "prerelease": version.contains('-'), "body": "",
            "html_url": format!("https://github.com/Reoptima/modivi/releases/tag/v{version}"),
            "assets": [file("Modivi.exe"), file("modivi-linux-x86_64.tar.gz"), file("SHA256SUMS.txt")]
        })
    }

    /// With betas chosen, the greatest version of GitHub's list is offered, in whatever order they come: a beta before
    /// its finished version, that version after its betas, beta.10 after beta.2. Never a draft, never an older one.
    #[test]
    fn picks_from_the_betas() {
        let look = |list: &[&str], current: &str| {
            let j = Value::Array(list.iter().map(|v| listed(v)).collect());
            newest(&j, "Reoptima/modivi", Some("Modivi.exe"), current).unwrap().newer.map(|r| (r.version, r.beta))
        };
        let beta = |v: &str| Some((v.to_string(), true));
        let done = |v: &str| Some((v.to_string(), false));
        assert_eq!(look(&["0.2.0-beta.1", "0.1.1", "0.1.0"], "0.1.0"), beta("0.2.0-beta.1"));
        assert_eq!(look(&["0.2.0-beta.2", "0.2.0-beta.10", "0.1.0"], "0.2.0-beta.2"), beta("0.2.0-beta.10"));
        assert_eq!(look(&["0.2.0", "0.2.0-beta.2", "0.1.0"], "0.2.0-beta.2"), done("0.2.0"), "a finished version comes after its betas");
        assert_eq!(look(&["0.1.2", "0.2.0-beta.1"], "0.1.0"), beta("0.2.0-beta.1"), "a fix put out later is still less");
        for (list, current) in [(&["0.2.0-beta.2", "0.1.0"][..], "0.2.0-beta.2"), (&["0.2.0-beta.2"], "0.2.0"), (&["0.1.0"], "0.1.1-beta.1"), (&[], "0.1.0")] {
            assert_eq!(look(list, current), None, "{list:?} for {current}");
        }
        // A draft is passed over, and one with no version to its name; not a list is no answer.
        let mut draft = listed("0.3.0");
        draft["draft"] = true.into();
        let j = Value::Array(vec![draft, serde_json::json!({}), listed("0.2.0-beta.1")]);
        assert_eq!(newest(&j, "Reoptima/modivi", Some("Modivi.exe"), "0.1.0").unwrap().newer.unwrap().version, "0.2.0-beta.1");
        assert!(newest(&listed("0.2.0"), "Reoptima/modivi", Some("Modivi.exe"), "0.1.0").is_err());
        // Marked by hand as a pre-release: a beta too, whatever its number.
        let mut marked = listed("0.2.0");
        marked["prerelease"] = true.into();
        assert!(newest(&Value::Array(vec![marked]), "Reoptima/modivi", None, "0.1.0").unwrap().newer.unwrap().beta);
    }

    /// What is built between two releases ("0.1.1-alpha") is newer than the one before, older than the next one's betas:
    /// it is never offered the old one, and gets both.
    #[test]
    fn a_build_between_releases() {
        use crate::game::version::cmp_ver;
        let order = ["0.1.0", "0.1.1-alpha", "0.1.1-beta.1", "0.1.1-beta.2", "0.1.1", "0.1.2-alpha"];
        assert!(order.windows(2).all(|w| cmp_ver(w[0], w[1]).is_lt()));
        let betas = |list: &[&str]| newest(&Value::Array(list.iter().map(|v| listed(v)).collect()), "Reoptima/modivi", None, "0.1.1-alpha").unwrap().newer.map(|r| r.version);
        assert_eq!(betas(&["0.1.0"]), None);
        assert_eq!(betas(&["0.1.1-beta.1", "0.1.0"]).as_deref(), Some("0.1.1-beta.1"));
        let latest = |v: &str| latest(&listed(v), "Reoptima/modivi", None, "0.1.1-alpha").unwrap().newer.map(|r| r.version);
        assert_eq!((latest("0.1.0"), latest("0.1.1").as_deref()), (None, Some("0.1.1")));
    }

    /// A beta's file is held to the same: this repository's release only, with the sums to check it by. Without a file
    /// for this system there is the page alone.
    #[test]
    fn a_beta_is_checked_as_any() {
        let look = |j: &Value, repo: &str, asset: &str| newest(&Value::Array(vec![j.clone()]), repo, Some(asset), "0.1.0").unwrap().newer.unwrap();
        let j = listed("0.2.0-beta.1");
        let a = look(&j, "Reoptima/modivi", "Modivi.exe").file.expect("a file for Windows");
        assert_eq!((a.url.as_str(), a.sums.as_str()), ("https://github.com/Reoptima/modivi/releases/download/v0.2.0-beta.1/Modivi.exe", "https://github.com/Reoptima/modivi/releases/download/v0.2.0-beta.1/SHA256SUMS.txt"));
        let mac = look(&j, "Reoptima/modivi", "Modivi-macos.zip");
        assert_eq!((mac.file, mac.page.as_str()), (None, "https://github.com/Reoptima/modivi/releases/tag/v0.2.0-beta.1"));
        assert!(look(&j, "someone/else", "Modivi.exe").file.is_none(), "another repository's file");
        let mut bare = j.clone();
        bare["assets"].as_array_mut().unwrap().pop();
        assert!(look(&bare, "Reoptima/modivi", "Modivi.exe").file.is_none(), "no sums to check it by");
    }

    #[test]
    fn sums_file() {
        let text = "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318  Modivi-Setup.exe\n\
                    b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a  Modivi.exe\n\
                    9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318 *Modivi-macos.zip\r\n\
                    nothing  modivi-linux-x86_64.tar.gz\n";
        assert_eq!(sum_for(text, "Modivi.exe").map(hex).as_deref(), Some("b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a"));
        assert_eq!(sum_for(text, "Modivi-macos.zip").map(hex).as_deref(), Some("9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318"));
        assert!(sum_for(text, "modivi-linux-x86_64.tar.gz").is_none(), "not a hash");
        assert!(sum_for(text, "Modivi").is_none());
        assert!(hex32("zz".repeat(32).as_str()).is_none());
    }

    #[test]
    fn this_repository() {
        assert_eq!(repo(), Some("Reoptima/modivi"));
        assert_eq!(side(Path::new("C:/Games/Modivi.exe"), "old"), Path::new("C:/Games/Modivi.exe.old"));
    }

    /// The article built into the program (`news/<version>/`) can be read: in Russian
    /// and English, with a title and a cover; every picture it shows is in its folder and every picture there is
    /// shown; pictures are small WebP files a window wide at most. A wrong article fails here, not in the window.
    #[test]
    fn the_built_in_article() {
        if built::VERSION.is_empty() {
            return; // no article in this build
        }
        assert_ne!(crate::game::version::cmp_ver(built::VERSION, CURRENT), Ordering::Greater);
        // A text in every language of the window: an article in another language than the window's reads as broken.
        for lang in crate::i18n::LANGS.iter().map(|l| l.code) {
            assert!(built::TEXTS.iter().any(|(l, _)| l.eq_ignore_ascii_case(lang)), "news/{}/{lang}.md is missing", built::VERSION);
        }
        let mut used = std::collections::HashSet::new();
        for (lang, text) in built::TEXTS {
            let a = crate::ui::markdown::article(text, |_| true, Some(NEWS));
            assert!(!a.title.is_empty() && a.has_cover(), "{lang}.md: a picture, then the title (# …) at the top");
            for url in &a.pictures {
                let name = url.strip_prefix(NEWS).unwrap_or(url);
                assert!(built::PICTURES.iter().any(|(n, _)| *n == name), "{lang}.md shows {name}, which is not in news/{}/", built::VERSION);
                used.insert(name.to_string());
            }
            for (url, caption) in a.figures().into_iter().skip(1) {
                assert!(caption.is_some(), "{lang}.md: {url} has no caption: ![The caption](file.webp)");
            }
        }
        let mut total = 0;
        for (name, bytes) in built::PICTURES {
            assert!(used.contains(*name), "news/{}/{name} is in no text", built::VERSION);
            assert!(bytes.len() <= 120 << 10, "{name}: {} KB; keep each picture under 120 KB", bytes.len() >> 10);
            let img = image::load_from_memory(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(img.width() <= 1600 && img.height() <= 1600, "{name}: {}x{}; at most 1600 px a side", img.width(), img.height());
            total += bytes.len();
        }
        assert!(total <= 1 << 20, "the article's pictures weigh {} KB together: keep them under 1 MB", total >> 10);
        // The window's language, or English.
        let text = |lang: &str| built::TEXTS.iter().find(|(l, _)| *l == lang).map(|(_, t)| *t);
        assert_eq!(Some(news_text("ru")), text("ru"));
        assert_eq!(Some(news_text("de")), text("de"));
        assert_eq!(Some(news_text("xx")), text("en"));
    }

    /// The running program gets out of the way and comes back if needed; the new one tidies up after itself.
    #[test]
    fn swapping_programs() {
        let dir = crate::testkit::temp("update-swap");
        let exe = dir.join("Modivi.exe");
        fs::write(&exe, b"old").unwrap();
        fs::write(side(&exe, "old"), b"older").unwrap(); // left from an update before
        fs::write(side(&exe, "new"), b"new").unwrap();
        swap(&exe, &side(&exe, "new")).unwrap();
        assert_eq!((fs::read(&exe).unwrap(), fs::read(side(&exe, "old")).unwrap()), (b"new".to_vec(), b"old".to_vec()));
        assert!(!side(&exe, "new").exists());
        // The new one did not start: the old one is back, the new one gone.
        assert_eq!(roll_back(&exe), t!("update-error-start"));
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        assert!(!side(&exe, "old").exists());
        // After a good start the new one deletes the old one.
        fs::write(side(&exe, "old"), b"old").unwrap();
        fs::write(side(&exe, "new"), b"half a download").unwrap(); // the program was closed while downloading
        tidy(&exe);
        assert!(!side(&exe, "old").exists() && !side(&exe, "del").exists() && exe.exists());
        assert!(!side(&exe, "new").exists(), "a cut-off download is cleaned up too");
        // A missing new file changes nothing.
        assert!(swap(&exe, &dir.join("none")).is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The whole way with real programs (this test program itself, started again without a window): the running
    /// old version is renamed and replaced; the new one is started, renames the old one away while it still runs
    /// (which tells this side it has started), and deletes it once it has closed. A new version that closes at
    /// once, or cannot start at all, is rolled back.
    #[test]
    fn restarting() {
        use std::process::{Command, Stdio};
        let me = std::env::current_exe().unwrap();
        let dir = crate::testkit::temp("update-restart");
        let exe = dir.join("Modivi.exe");
        let helper = |exe: &Path| {
            let mut c = Command::new(exe);
            c.args(["net::update::tests::helper", "--exact", "--ignored"]).stdout(Stdio::null()).stderr(Stdio::null());
            c
        };
        fs::copy(&me, &exe).unwrap();
        let mut old = spawn(helper(&exe).env("MODIVI_TEST_SLEEP", "2000")).unwrap();
        std::thread::sleep(Duration::from_millis(300)); // it runs
        fs::copy(&me, side(&exe, "new")).unwrap();
        swap(&exe, &side(&exe, "new")).expect("a running program can be renamed");
        let mut new = helper(&exe);
        new.env("MODIVI_TEST_TIDY", &exe);
        restart_with(&exe, new).expect("the new one started");
        assert!(!side(&exe, "old").exists());
        old.wait().unwrap();
        let since = Instant::now();
        while side(&exe, "del").exists() && since.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!side(&exe, "del").exists(), "the old one is deleted once it has closed");
        assert!(exe.exists());

        // A new version that closes before it has started: the old one is back.
        fs::rename(&exe, side(&exe, "new")).unwrap();
        fs::write(&exe, b"old program").unwrap();
        swap(&exe, &side(&exe, "new")).unwrap();
        let mut quits = Command::new(&exe);
        quits.arg("--list").stdout(Stdio::null());
        assert_eq!(restart_with(&exe, quits), Err(t!("update-error-start")));
        assert_eq!(fs::read(&exe).unwrap(), b"old program");
        // One that is no program at all.
        fs::write(side(&exe, "new"), b"not a program").unwrap();
        swap(&exe, &side(&exe, "new")).unwrap();
        assert_eq!(restart_with(&exe, Command::new(&exe)), Err(t!("update-error-start")));
        assert_eq!(fs::read(&exe).unwrap(), b"old program");
        assert!(!side(&exe, "old").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Not a check by itself: the other program in `restarting`. Without its settings it does nothing.
    #[test]
    #[ignore]
    fn helper() {
        if let Some(exe) = std::env::var_os("MODIVI_TEST_TIDY") {
            tidy(Path::new(&exe));
        }
        if let Some(from) = std::env::var_os("MODIVI_TEST_SETTLE") {
            crate::place::tests::settle_there(Path::new(&from));
        }
        if let Some(ms) = std::env::var("MODIVI_TEST_SLEEP").ok().and_then(|s| s.parse().ok()) {
            std::thread::sleep(Duration::from_millis(ms));
        }
    }

    /// The program is taken out of the Linux and macOS packages as `.github/workflows/build.yml` makes them.
    #[test]
    fn unpacking() {
        let dir = crate::testkit::temp("update-unpack");
        // tar: a header, the data padded to 512, two empty blocks at the end.
        let mut tar = Vec::new();
        for (name, data) in [("README", &b"read me"[..]), ("modivi", &b"\x7fELF program"[..])] {
            let mut head = [0u8; 512];
            head[..name.len()].copy_from_slice(name.as_bytes());
            head[124..135].copy_from_slice(format!("{:011o}", data.len()).as_bytes());
            head[156] = b'0';
            head[257..262].copy_from_slice(b"ustar");
            tar.extend(head);
            tar.extend(data);
            tar.resize(tar.len().div_ceil(512) * 512, 0);
        }
        tar.resize(tar.len() + 1024, 0);
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gz.write_all(&tar).unwrap();
        fs::write(dir.join("linux.tar.gz"), gz.finish().unwrap()).unwrap();
        unpack(&dir.join("linux.tar.gz"), "modivi-linux-x86_64.tar.gz", &dir.join("modivi.new")).unwrap();
        assert_eq!(fs::read(dir.join("modivi.new")).unwrap(), b"\x7fELF program");
        assert!(tar_entry(&tar[..], "missing").is_none());

        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        for (name, data) in [("Modivi.app/Contents/Info.plist", &b"<plist/>"[..]), ("Modivi.app/Contents/MacOS/modivi", &b"mach-o"[..])] {
            zip.start_file(name, opts).unwrap();
            zip.write_all(data).unwrap();
        }
        fs::write(dir.join("mac.zip"), zip.finish().unwrap().into_inner()).unwrap();
        unpack(&dir.join("mac.zip"), "Modivi-macos.zip", &dir.join("mac.new")).unwrap();
        assert_eq!(fs::read(dir.join("mac.new")).unwrap(), b"mach-o");
        assert!(unpack(&dir.join("linux.tar.gz"), "Modivi-macos.zip", &dir.join("x")).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    /// On macOS the whole app is put anew, as it was signed: every file of the new one and none of the old, nothing
    /// left inside it; and it all goes back if the new one does not start.
    #[test]
    fn a_mac_app_is_put_whole() {
        let dir = crate::testkit::temp("update-mac-app");
        let exe = dir.join("Modivi.app/Contents/MacOS/modivi");
        assert_eq!((app(&exe), whole(&exe)), (Some(&*dir.join("Modivi.app")), &*dir.join("Modivi.app")));
        assert_eq!(side(&exe, "old"), dir.join("Modivi.app.old"));
        for alone in ["Modivi.exe", "bin/modivi", "Contents/MacOS/modivi", "Modivi.app/modivi"] {
            assert_eq!(app(&dir.join(alone)), None, "{alone}");
        }
        let files = |root: &Path| {
            let mut out = Vec::new();
            let mut dirs = vec![root.to_path_buf()];
            while let Some(d) = dirs.pop() {
                for e in fs::read_dir(d).unwrap().flatten() {
                    if e.path().is_dir() { dirs.push(e.path()) } else { out.push(e.path().strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")) }
                }
            }
            out.sort();
            out
        };
        let old = ["Contents/Info.plist", "Contents/MacOS/modivi", "Contents/Resources/Old.icns", "Contents/_CodeSignature/CodeResources"];
        for f in old {
            let at = dir.join("Modivi.app").join(f);
            fs::create_dir_all(at.parent().unwrap()).unwrap();
            fs::write(at, "old").unwrap();
        }
        let new = ["Contents/Info.plist", "Contents/MacOS/modivi", "Contents/Resources/AppIcon.icns", "Contents/Resources/ru.lproj/InfoPlist.strings", "Contents/_CodeSignature/CodeResources"];
        let pack = |files: &[&str]| {
            let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            let opts = zip::write::SimpleFileOptions::default();
            zip.add_directory("Modivi.app/", opts).unwrap();
            for f in files {
                zip.start_file(format!("Modivi.app/{f}"), opts.unix_permissions(if f.ends_with("modivi") { 0o755 } else { 0o644 })).unwrap();
                zip.write_all(b"new").unwrap();
            }
            zip.start_file("__MACOSX/Modivi.app/._Contents", opts).unwrap(); // what the Finder's own zips add
            let at = dir.join("Modivi-macos.zip");
            fs::write(&at, zip.finish().unwrap().into_inner()).unwrap();
            at
        };
        let next = side(&exe, "new");
        fs::create_dir_all(next.join("Contents")).unwrap();
        fs::write(next.join("Contents/half"), "").unwrap(); // a download cut off before
        unpack_app(&pack(&new), &next).unwrap();
        assert_eq!(files(&next), new);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let can = |f: &str| fs::metadata(next.join(f)).unwrap().permissions().mode() & 0o111 != 0;
            assert!(can("Contents/MacOS/modivi") && !can("Contents/Info.plist"));
        }
        swap(&exe, &next).unwrap();
        assert_eq!((files(&dir.join("Modivi.app")), files(&dir.join("Modivi.app.old"))), (new.map(String::from).to_vec(), old.map(String::from).to_vec()));
        assert_eq!(fs::read(&exe).unwrap(), b"new");
        // It does not start: the old app is back, whole.
        assert_eq!(roll_back(&exe), t!("update-error-start"));
        assert_eq!((files(&dir.join("Modivi.app")), fs::read(&exe).unwrap()), (old.map(String::from).to_vec(), b"old".to_vec()));
        // It starts: the old app is let go, and what a cut-off download left.
        unpack_app(&pack(&new), &next).unwrap();
        swap(&exe, &next).unwrap();
        fs::create_dir_all(next.join("Contents")).unwrap();
        tidy(&exe);
        assert_eq!(files(&dir.join("Modivi.app")), new);
        assert!(["old", "new", "del", "download"].iter().all(|e| !side(&exe, e).exists()));
        // Without its seal, it is not the app that was signed.
        assert_eq!(unpack_app(&pack(&new[..4]), &next), Err(t!("update-error-damaged")));
        let _ = fs::remove_dir_all(&dir);
    }

    /// With the internet: a real public release's file comes through GitHub's redirect to its file servers
    /// (release-assets.githubusercontent.com), and its SHA-256 here is the one GitHub keeps for it ("digest" in the
    /// API's answer of Nov 2026). Modivi's own repository is private for now, so a public one's file.
    #[test]
    #[ignore]
    fn a_real_release_file() {
        let url = "https://github.com/cli/cli/releases/download/v2.104.0/gh_2.104.0_checksums.txt";
        let dir = crate::testkit::temp("update-online");
        let (done, stop) = (AtomicU64::new(0), AtomicBool::new(false));
        let got = download(url, fs::File::create(dir.join("sums")).unwrap(), &done, &stop).unwrap();
        assert_eq!(hex(got), "180df77fb931591d5d65e33f02a76c9ade314d1c335569af73cc6c8fcb365d2c");
        assert_eq!(done.load(Relaxed), 1971);
        let _ = fs::remove_dir_all(&dir);
        // And Modivi's own: no release is seen yet (private: GitHub answers 404), which is not a failure. GitHub
        // answers 60 questions an hour without signing in; past that it asks to wait.
        for betas in [false, true] {
            match check(betas) {
                Ok(found) => assert!(found.newer.is_none(), "{found:?}"),
                Err(e) => assert_eq!(e, t!("update-error-busy")),
            }
        }
    }
}

