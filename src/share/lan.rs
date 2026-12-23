//! Sharing a pack with a friend on the same Wi-Fi: no server anywhere, and no internet needed. Whoever looks for a
//! pack asks the whole home network "who shares a pack?" (a UDP broadcast). Whoever shares answers with what the
//! pack is and where to ask for it. Then, over TCP: the list of the pack's files, and each file the friend lacks by
//! its SHA-1, from any byte on, so a broken transfer goes on where it stopped, even after both programs were closed.
//! Every file is checked against its SHA-1 when it has come. Nothing leaves the home network, and no names or paths
//! are sent: a four-digit code, the game version, how many files, some icons from Modrinth, and the file list.
//!
//! The one who shares must accept connections, so the first time Windows asks whether Modivi may use the network
//! (seen on this computer). The one who looks only waits for answers to its own question, which Windows lets
//! through; whether Windows still asks it the first time has not been tried on two computers yet.

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Where those who share listen for the question.
pub const PORT: u16 = 41830;
const ASK: &[u8] = b"MODIVI-LAN 2 ?";
const SAY: &[u8] = b"MODIVI-LAN 2 ";
/// Bigger than this is refused: no list of a pack and no single mod is that big.
const LIST_LIMIT: u64 = 16 << 20;
const FILE_LIMIT: u64 = 1 << 30;
/// The length told for a file that is not there to give: more than any file may be.
const GONE: u64 = u64::MAX;

/// What a pack on the network is: shown on the card of the one who looks.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Offer {
    pub code: String,
    pub port: u16,  // where to ask (TCP)
    pub id: String, // the pack: the same files give the same id, so a transfer can go on after a restart
    pub mc: String,
    pub counts: [usize; 3], // mods, resource packs, shaders
    pub icons: Vec<String>, // icons of the best-known mods, on Modrinth
    pub size: u64,          // all its files together
}

/// How far taking the files has got.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub files: (usize, usize), // here, of how many
    pub bytes: (u64, u64),
    pub now: String, // the file coming now
}

/// What happens, told to the window.
#[derive(Debug)]
pub enum Event {
    Served(usize, u64),              // given to friends so far: files, bytes
    Found(Vec<(SocketAddr, Offer)>), // the packs nearby now: where to ask for each
    Getting(Progress),
    Waiting, // the friend's computer is not there: looking for it again
    Got(Result<(), Trouble>), // every file asked for is here and checked
}

/// Why taking a pack did not work.
#[derive(Debug, PartialEq)]
pub enum Trouble {
    Unreachable, // the friend's computer does not answer
    Cut,         // the connection broke halfway
    TooBig,
    Wrong(String), // this file came, but not as the list said (its SHA-1 differs)
    Disk(String),  // could not be written here
    Stopped,       // «Пауза» or «Отменить совсем»: what came stays for the next time, and nothing is told
}

pub type Tell = Arc<dyn Fn(Event) + Send + Sync>;

/// A new code for a pack: four digits.
pub fn new_code() -> String {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() ^ d.subsec_nanos() as u64);
    let n = (t ^ (std::process::id() as u64).wrapping_mul(0x9E37_79B9)).wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33;
    format!("{}", 1000 + n % 9000)
}

/// A pack being shared. Dropping it stops the sharing.
pub struct Share {
    wake: Ipv4Addr,
    stop: Arc<AtomicBool>,
    udp: u16,
    tcp: u16,
}

/// The UDP ports of sharings stopped, not taken again yet: they do come free, only not at once (`port_free`).
static LEFT: Mutex<Vec<u16>> = Mutex::new(Vec::new());

/// The UDP port `port`. One a sharing here had a moment ago is waited for, off the window's thread: its thread lets go of
/// it when it wakes, and a program just being started from here has a copy of every open file until it runs. On a busy
/// computer both take seconds. One that somebody else has is given up after a second.
fn port_free(host: Ipv4Addr, port: u16) -> std::io::Result<UdpSocket> {
    let left = || LEFT.lock().unwrap_or_else(|e| e.into_inner());
    let most = Duration::from_secs(if left().contains(&port) { 20 } else { 1 });
    let start = Instant::now();
    loop {
        match UdpSocket::bind((host, port)) {
            Ok(s) => {
                left().retain(|p| *p != port);
                return Ok(s);
            }
            Err(e) if start.elapsed() > most => return Err(e),
            Err(_) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

impl Drop for Share {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        LEFT.lock().unwrap_or_else(|e| e.into_inner()).push(self.udp);
        // Wake the two threads, which wait for the network.
        if let Ok(s) = UdpSocket::bind((self.wake, 0)) {
            let _ = s.send_to(b"", (self.wake, self.udp));
        }
        let _ = TcpStream::connect_timeout(&SocketAddr::from((self.wake, self.tcp)), Duration::from_millis(500));
    }
}

/// Starts sharing: `list` is what the friend gets first; `files` are the pack's files by SHA-1. Only those are
/// ever handed out. `offer.port` is filled in here.
pub fn share(list: Vec<u8>, files: HashMap<String, PathBuf>, offer: Offer, tell: Tell) -> Result<Share, String> {
    share_on(Ipv4Addr::UNSPECIFIED, PORT, nearby, list, files, offer, tell)
}

/// `host`: the whole network (0.0.0.0), or only this computer (127.0.0.1, for tests: Windows asks nothing then).
/// Only those `near` lets through are answered and served: the home network (`nearby`), so a computer that is
/// itself on the internet (no router in between) gives nothing to strangers.
fn share_on(host: Ipv4Addr, udp_port: u16, near: fn(&SocketAddr) -> bool, list: Vec<u8>, files: HashMap<String, PathBuf>, mut offer: Offer, tell: Tell) -> Result<Share, String> {
    let listener = TcpListener::bind((host, 0)).map_err(|e| e.to_string())?;
    offer.port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let udp = port_free(host, udp_port).map_err(|e| e.to_string())?;
    let udp_port = udp.local_addr().map_err(|e| e.to_string())?.port();
    let stop = Arc::new(AtomicBool::new(false));
    let answer = [SAY, &serde_json::to_vec(&offer).map_err(|e| e.to_string())?].concat();
    let quit = stop.clone();
    std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        while !quit.load(Ordering::Relaxed) {
            match udp.recv_from(&mut buf) {
                Ok((n, from)) if &buf[..n] == ASK && near(&from) => {
                    let _ = udp.send_to(&answer, from);
                }
                Ok(_) => {}
                // Windows reports here that an earlier answer did not arrive; a pause keeps a broken socket from
                // spinning.
                Err(_) => std::thread::sleep(Duration::from_millis(50)),
            }
        }
    });
    let (quit, tcp) = (stop.clone(), offer.port);
    let shared = Arc::new(Shared { stop: stop.clone(), code: offer.code, list, files, given: AtomicUsize::new(0), bytes: AtomicU64::new(0), tell });
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            if quit.load(Ordering::Relaxed) {
                break;
            }
            let Ok(s) = conn else { continue };
            if !s.peer_addr().is_ok_and(|a| near(&a)) {
                continue; // dropped: closed at once
            }
            let shared = shared.clone();
            std::thread::spawn(move || {
                let _ = serve(s, &shared);
            });
        }
    });
    Ok(Share { wake: if host.is_unspecified() { Ipv4Addr::LOCALHOST } else { host }, stop, udp: udp_port, tcp })
}

struct Shared {
    stop: Arc<AtomicBool>,
    code: String,
    list: Vec<u8>,
    files: HashMap<String, PathBuf>,
    given: AtomicUsize,
    bytes: AtomicU64,
    tell: Tell,
}

/// Answers one question: "LIST <code>", or "FILE <code> <sha1> <from byte>".
fn serve(mut s: TcpStream, sh: &Shared) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    s.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut line = String::new();
    BufReader::new((&s).take(200)).read_line(&mut line)?;
    if sh.stop.load(Ordering::Relaxed) { return Ok(()) }
    let words: Vec<&str> = line.split_whitespace().collect();
    let bad = || std::io::Error::from(std::io::ErrorKind::InvalidData);
    match words[..] {
        ["MODIVI-LAN", "2", "LIST", code] if code == sh.code => {
            s.write_all(&(sh.list.len() as u64).to_le_bytes())?;
            s.write_all(&sh.list)
        }
        ["MODIVI-LAN", "2", "FILE", code, sha1, from] if code == sh.code => {
            // Not one of the pack's files, or gone from here since (updated, taken out): said so, so that the friend
            // does not wait for this computer as if it were away.
            let Some(mut f) = sh.files.get(sha1).and_then(|path| File::open(path).ok()) else {
                return s.write_all(&GONE.to_le_bytes());
            };
            let total = f.metadata()?.len();
            // An update may have reused this path while sharing. Verify the
            // opened file, not a second handle looked up under the same name.
            let mut hash = Sha1::new();
            if total > FILE_LIMIT || std::io::copy(&mut f, &mut hash)? != total
                || !format!("{:x}", hash.finalize()).eq_ignore_ascii_case(sha1)
            {
                return s.write_all(&GONE.to_le_bytes());
            }
            let from: u64 = from.parse().map_err(|_| bad())?;
            f.seek(SeekFrom::Start(from.min(total)))?;
            s.write_all(&(total - from.min(total)).to_le_bytes())?;
            let (mut buf, mut told) = (vec![0u8; 64 << 10], Instant::now());
            loop {
                if sh.stop.load(Ordering::Relaxed) {
                    return Ok(());
                }
                let n = f.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                s.write_all(&buf[..n])?;
                let bytes = sh.bytes.fetch_add(n as u64, Ordering::Relaxed) + n as u64;
                if told.elapsed() > Duration::from_millis(250) {
                    told = Instant::now();
                    (sh.tell)(Event::Served(sh.given.load(Ordering::Relaxed), bytes));
                }
            }
            s.flush()?;
            let given = sh.given.fetch_add(1, Ordering::Relaxed) + 1;
            (sh.tell)(Event::Served(given, sh.bytes.load(Ordering::Relaxed)));
            Ok(())
        }
        _ => Err(bad()),
    }
}

/// Looking for packs nearby. Dropping it stops looking.
pub struct Look {
    stop: Arc<AtomicBool>,
}

impl Drop for Look {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Starts looking for packs on the home network: asks every two seconds, and tells the list whenever it changes.
pub fn look(tell: Tell) -> Result<Look, String> {
    look_at(Ipv4Addr::UNSPECIFIED, targets(PORT), tell)
}

/// Where to ask: everyone on the network, and the home network's own broadcast address (as if its mask were
/// 255.255.255.0). Windows sends the first through one network only, and with a virtual one (WSL, VirtualBox) it
/// may pick that.
fn targets(port: u16) -> Vec<SocketAddr> {
    let mut out = vec![SocketAddr::from(([255, 255, 255, 255], port))];
    // "Connecting" a UDP socket sends nothing; it only picks the network the computer goes out through.
    let mine = UdpSocket::bind(("0.0.0.0", 0)).and_then(|s| {
        s.connect(("192.0.2.1", 9))?;
        s.local_addr()
    });
    if let Ok(SocketAddr::V4(a)) = mine && a.ip().is_private() {
        let o = a.ip().octets();
        out.push(SocketAddr::from(([o[0], o[1], o[2], 255], port)));
    }
    out
}

/// An answer to the question, made safe to show: only Modrinth's own pictures, short words.
fn heard(bytes: &[u8], from: SocketAddr) -> Option<(SocketAddr, Offer)> {
    let mut o = serde_json::from_slice::<Offer>(bytes.strip_prefix(SAY)?).ok()?;
    o.icons.retain(|u| crate::net::modrinth::on_cdn(u) && u.len() < 300);
    o.icons.truncate(14);
    o.code = o.code.chars().take(8).collect();
    o.mc = o.mc.chars().take(20).collect();
    o.id = o.id.chars().take(64).collect();
    let at = SocketAddr::new(from.ip(), o.port);
    nearby(&at).then_some((at, o))
}

fn asker(host: Ipv4Addr) -> Result<UdpSocket, String> {
    let s = UdpSocket::bind((host, 0)).map_err(|e| e.to_string())?;
    s.set_broadcast(true).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(Duration::from_millis(250))).map_err(|e| e.to_string())?;
    Ok(s)
}

fn look_at(host: Ipv4Addr, targets: Vec<SocketAddr>, tell: Tell) -> Result<Look, String> {
    let s = asker(host)?;
    let stop = Arc::new(AtomicBool::new(false));
    let quit = stop.clone();
    std::thread::spawn(move || {
        let mut seen: HashMap<SocketAddr, (Offer, Instant)> = HashMap::new();
        let mut told: Vec<(SocketAddr, Offer)> = Vec::new();
        let mut asked: Option<Instant> = None;
        let mut buf = vec![0u8; 8 << 10];
        while !quit.load(Ordering::Relaxed) {
            if asked.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
                asked = Some(Instant::now());
                for t in &targets {
                    let _ = s.send_to(ASK, t);
                }
            }
            if let Some((at, o)) = s.recv_from(&mut buf).ok().and_then(|(n, from)| heard(&buf[..n], from)) {
                seen.insert(at, (o, Instant::now()));
            }
            // A pack not heard of for a while has stopped being shared.
            seen.retain(|_, (_, t)| t.elapsed() < Duration::from_secs(7));
            let mut now: Vec<(SocketAddr, Offer)> = seen.iter().map(|(a, (o, _))| (*a, o.clone())).collect();
            now.sort_by(|a, b| (&a.1.code, a.0).cmp(&(&b.1.code, b.0)));
            if now != told {
                told = now.clone();
                tell(Event::Found(now));
            }
        }
    });
    Ok(Look { stop })
}

/// Asks once, for a second and a half, who shares the pack `id`.
fn find(host: Ipv4Addr, targets: &[SocketAddr], id: &str) -> Option<(SocketAddr, Offer)> {
    let s = asker(host).ok()?;
    for t in targets {
        let _ = s.send_to(ASK, t);
    }
    let (start, mut buf) = (Instant::now(), vec![0u8; 8 << 10]);
    while start.elapsed() < Duration::from_millis(1500) {
        if let Some(found) = s.recv_from(&mut buf).ok().and_then(|(n, from)| heard(&buf[..n], from)).filter(|(_, o)| o.id == id) {
            return Some(found);
        }
    }
    None
}

/// Sends one question and reads how many bytes the answer has.
fn ask(from: SocketAddr, line: &str) -> Result<(TcpStream, u64), Trouble> {
    let mut s = TcpStream::connect_timeout(&from, Duration::from_secs(5)).map_err(|_| Trouble::Unreachable)?;
    let _ = s.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
    s.write_all(format!("{line}\n").as_bytes()).map_err(|_| Trouble::Unreachable)?;
    let mut len = [0u8; 8];
    s.read_exact(&mut len).map_err(|_| Trouble::Unreachable)?;
    Ok((s, u64::from_le_bytes(len)))
}

/// The list of the pack `code` shares.
pub fn fetch_list(from: SocketAddr, code: &str) -> Result<Vec<u8>, Trouble> {
    let (mut s, len) = ask(from, &format!("MODIVI-LAN 2 LIST {code}"))?;
    if len > LIST_LIMIT {
        return Err(Trouble::TooBig);
    }
    let mut list = vec![0u8; len as usize];
    s.read_exact(&mut list).map_err(|_| Trouble::Cut)?;
    Ok(list)
}

/// One file the friend asked for: where it goes, and how big it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Need {
    pub sha1: String,
    pub file: String,
    pub size: u64,
}

impl Need {
    /// A SHA-1 and a plain file name: nothing in it can lead out of the folder the files are kept in.
    pub fn fine(&self) -> bool {
        self.size <= FILE_LIMIT && self.sha1.len() == 40 && self.sha1.bytes().all(|b| b.is_ascii_hexdigit()) && crate::game::scan::plain_name(&self.file)
    }

    /// Files taken are kept as `<dir>/<sha1>/<name>`: an .mrpack-like place that `Fix::Extract` can take them from.
    pub fn path(&self, dir: &Path) -> PathBuf {
        dir.join(&self.sha1).join(&self.file)
    }

    fn valid(&self, dir: &Path) -> Result<bool, Trouble> {
        let path = self.path(dir);
        if !path.is_file() { return Ok(false); }
        let disk = |e: std::io::Error| Trouble::Disk(e.to_string());
        if fs::metadata(&path).map_err(disk)?.len() == self.size
            && crate::game::scan::sha1_file(&path).map_err(disk)?.eq_ignore_ascii_case(&self.sha1)
        {
            return Ok(true);
        }
        // Only the transfer's cached copy. A later resume will fetch it again.
        fs::remove_file(path).map_err(disk)?;
        Ok(false)
    }

    fn part(&self, dir: &Path) -> PathBuf {
        dir.join(&self.sha1).join(format!("{}.part", self.file))
    }

    /// Bytes of it here already: all of them, or what came before a break.
    pub fn here(&self, dir: &Path) -> u64 {
        if self.path(dir).is_file() { self.size } else { fs::metadata(self.part(dir)).map_or(0, |m| m.len()) }
    }
}

/// Takes one file into `dir`, going on from what came before a break. `step` hears each new chunk's length. `quit`
/// («Пауза», «Отменить совсем») stops it at the next chunk: what came stays in the `.part`, nothing more is written.
fn fetch_file(from: SocketAddr, code: &str, need: &Need, dir: &Path, step: &mut dyn FnMut(u64), quit: &AtomicBool) -> Result<(), Trouble> {
    if !need.fine() {
        return Err(Trouble::Wrong(need.file.clone()));
    }
    let (to, part) = (need.path(dir), need.part(dir));
    if to.is_file() {
        return if need.valid(dir)? { Ok(()) } else { Err(Trouble::Wrong(need.file.clone())) };
    }
    fs::create_dir_all(part.parent().unwrap_or(dir)).map_err(|e| Trouble::Disk(e.to_string()))?;
    // What came before counts in the SHA-1 too.
    let mut h = Sha1::new();
    let mut had = 0u64;
    if part.try_exists().map_err(|e| Trouble::Disk(e.to_string()))? {
        let mut f = File::open(&part).map_err(|e| Trouble::Disk(e.to_string()))?;
        let mut buf = vec![0u8; 64 << 10];
        loop {
            if quit.load(Ordering::Relaxed) { return Err(Trouble::Stopped); }
            let n = f.read(&mut buf).map_err(|e| Trouble::Disk(e.to_string()))?;
            if n == 0 {
                break;
            }
            h.update(&buf[..n]);
            had += n as u64;
        }
    }
    let (mut s, left) = ask(from, &format!("MODIVI-LAN 2 FILE {code} {} {had}", need.sha1))?;
    // Not as the list said (`GONE` among it): what came before is of no use either.
    if had.checked_add(left).is_none_or(|all| all > FILE_LIMIT || all != need.size) {
        let _ = fs::remove_file(&part);
        return Err(Trouble::Wrong(need.file.clone()));
    }
    let mut out = fs::OpenOptions::new().create(true).append(true).open(&part).map_err(|e| Trouble::Disk(e.to_string()))?;
    let (mut buf, mut got) = (vec![0u8; 64 << 10], 0u64);
    while got < left {
        let want = buf.len().min((left - got) as usize);
        let n = match s.read(&mut buf[..want]) {
            Ok(0) | Err(_) => return Err(Trouble::Cut), // what came stays, for next time
            Ok(n) => n,
        };
        if quit.load(Ordering::Relaxed) {
            return Err(Trouble::Stopped);
        }
        out.write_all(&buf[..n]).map_err(|e| Trouble::Disk(e.to_string()))?;
        h.update(&buf[..n]);
        got += n as u64;
        step(n as u64);
    }
    out.sync_all().map_err(|e| Trouble::Disk(e.to_string()))?;
    drop(out);
    if quit.load(Ordering::Relaxed) { return Err(Trouble::Stopped); }
    if !format!("{:x}", h.finalize()).eq_ignore_ascii_case(&need.sha1) {
        let _ = fs::remove_file(&part); // a wrong file is of no use, even to go on from
        return Err(Trouble::Wrong(need.file.clone()));
    }
    fs::rename(&part, &to).map_err(|e| Trouble::Disk(e.to_string()))
}

/// Taking files. Dropping it stops; what came stays, and the next one goes on from there.
pub struct Job {
    stop: Arc<AtomicBool>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Takes `needs` from whoever shares the pack `id` on the home network, into `dir`. When that computer is gone
/// (closed, or the connection broke), it looks for it again every few seconds and goes on when it is back.
pub fn receive(dir: PathBuf, id: String, needs: Vec<Need>, tell: Tell) -> Job {
    receive_from(Ipv4Addr::UNSPECIFIED, targets(PORT), dir, id, needs, tell)
}

/// One taking at a time writes its files: one begun again («Продолжить» right after «Пауза») waits for the one before to
/// stop, at its next chunk. Two writing into one `.part` at once made a file of both, and the one whose own bytes were
/// whole put it in place.
static RECEIVING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Detach the old transfer before cleanup. A new transfer of the same pack can reuse the original name.
pub(super) fn discard(dir: &Path) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let Some(base) = dir.parent().and_then(Path::parent) else { return };
    let trash = base.join(format!("received-old-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    if fs::rename(dir, &trash).is_ok() {
        std::thread::spawn(move || { let _ = fs::remove_dir_all(trash); });
    }
}

fn receive_from(host: Ipv4Addr, targets: Vec<SocketAddr>, dir: PathBuf, id: String, needs: Vec<Need>, tell: Tell) -> Job {
    let stop = Arc::new(AtomicBool::new(false));
    let quit = stop.clone();
    std::thread::spawn(move || {
        let _one = RECEIVING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut missing = Vec::new();
        for need in &needs {
            if quit.load(Ordering::Relaxed) { return; }
            if !need.fine() { return tell(Event::Got(Err(Trouble::Wrong(need.file.clone())))); }
            match need.valid(&dir) {
                Ok(true) => {}
                Ok(false) => missing.push(need),
                Err(e) => return tell(Event::Got(Err(e))),
            }
        }
        let total = (needs.len(), needs.iter().map(|n| n.size).sum::<u64>());
        let mut p = Progress { files: (needs.iter().filter(|n| n.path(&dir).is_file()).count(), total.0), bytes: (needs.iter().map(|n| n.here(&dir)).sum(), total.1), now: String::new() };
        let mut source: Option<(SocketAddr, Offer)> = None;
        let mut told = Instant::now();
        let wait = |quit: &AtomicBool| {
            for _ in 0..10 {
                if quit.load(Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        };
        for need in missing {
            p.now = need.file.clone();
            tell(Event::Getting(p.clone()));
            loop {
                if quit.load(Ordering::Relaxed) {
                    return;
                }
                let Some((at, o)) = source.clone().or_else(|| find(host, &targets, &id)) else {
                    tell(Event::Waiting);
                    wait(&quit);
                    continue;
                };
                if quit.load(Ordering::Relaxed) { return; }
                source = Some((at, o.clone()));
                let result = {
                    let mut step = |n: u64| {
                        p.bytes.0 += n;
                        // Stopped: the window has another taking now, or none, to tell of.
                        if told.elapsed() > Duration::from_millis(150) && !quit.load(Ordering::Relaxed) {
                            told = Instant::now();
                            tell(Event::Getting(p.clone()));
                        }
                    };
                    fetch_file(at, &o.code, need, &dir, &mut step, &quit)
                };
                match result {
                    Ok(()) => break,
                    Err(Trouble::Stopped) => return,
                    Err(Trouble::Unreachable | Trouble::Cut) => {
                        // Gone for now: count only what is really here, and look for it again.
                        p.bytes.0 = needs.iter().map(|n| n.here(&dir)).sum();
                        source = None;
                        tell(Event::Waiting);
                        wait(&quit);
                    }
                    Err(t) => {
                        tell(Event::Got(Err(t)));
                        return;
                    }
                }
            }
            p.files.0 += 1;
        }
        if quit.load(Ordering::Relaxed) {
            return;
        }
        p.now.clear();
        tell(Event::Getting(p));
        tell(Event::Got(Ok(())));
    });
    Job { stop }
}

/// Is this address on the computer's own network? Only such packs are taken.
pub fn nearby(a: &SocketAddr) -> bool {
    match a.ip() {
        IpAddr::V4(ip) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        IpAddr::V6(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_changed_bytes_and_new_share_after_a_real_tcp_break() {
        let (dir, list, files, needs) = pack("reconnect");
        let n = needs[0].clone();
        let to = dir.join("received/a");
        let bytes = fs::read(&files[&n.sha1]).unwrap();
        let local = Ipv4Addr::LOCALHOST;
        // The pack comes back from another address. macOS has only 127.0.0.1 of this computer's own (127.0.0.2 would have
        // to be added by an administrator): there it is another port of the same one, and all the rest is checked too.
        let other = if cfg!(target_os = "macos") { local } else { Ipv4Addr::new(127, 0, 0, 2) };
        let first = TcpListener::bind((local, 0)).unwrap();
        let at = first.local_addr().unwrap();
        let whole = bytes.clone();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = first.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).unwrap();
            stream.write_all(&(whole.len() as u64).to_le_bytes()).unwrap();
            stream.write_all(&whole[..60000]).unwrap();
        });
        assert_eq!(fetch_file(at, "7001", &n, &to, &mut |_| {}, &AtomicBool::new(false)), Err(Trouble::Cut));
        server.join().unwrap();
        assert_eq!(fs::metadata(n.part(&to)).unwrap().len(), 60000);
        let udp = port();
        let offer = |id: &str| Offer { code: "7001".into(), id: id.into(), ..Default::default() };
        let targets = vec![SocketAddr::from((other, udp))];
        let changed = share_on(other, udp, nearby, list.clone(), files.clone(), offer("changed"), collector().0).unwrap();
        let (tell, events) = collector();
        let job = receive_from(local, targets.clone(), to.clone(), "original".into(), vec![n.clone()], tell);
        assert!(wait_for(&events, |e| matches!(e, Event::Waiting)), "a changed pack cannot silently replace it");
        assert_eq!(fs::metadata(n.part(&to)).unwrap().len(), 60000);
        drop(job);
        drop(changed);
        let (tell, served) = collector();
        let next = share_on(other, udp, nearby, list.clone(), files.clone(), offer("original"), tell).unwrap();
        let (tell, events) = collector();
        let job = receive_from(local, targets, to.clone(), "original".into(), vec![n.clone()], tell);
        assert!(wait_for(&events, |e| matches!(e, Event::Got(Ok(())))));
        assert_eq!(fs::read(n.path(&to)).unwrap(), bytes);
        assert!(wait_for(&served, |e| matches!(e, Event::Served(1, size) if *size == n.size - 60000)));
        drop(job);
        discard(&to);
        assert!(!to.exists());
        let new_source = &files[&n.sha1];
        let replaced = vec![8; bytes.len()];
        fs::write(new_source, &replaced).unwrap();
        let tcp = SocketAddr::from((other, next.tcp));
        assert_eq!(fetch_file(tcp, "7001", &n, &to, &mut |_| {}, &AtomicBool::new(false)), Err(Trouble::Wrong(n.file.clone())));
        assert!(!n.path(&to).exists());
        drop(next);
        let current = Need { sha1: sha1(&replaced), ..n };
        let new = share_on(other, udp, nearby, list, HashMap::from([(current.sha1.clone(), new_source.clone())]), offer("new"), collector().0).unwrap();
        fetch_file(SocketAddr::from((other, new.tcp)), "7001", &current, &to, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        assert_eq!(fs::read(current.path(&to)).unwrap(), replaced);
    }

    #[test]
    fn risk_resumed_cached_file_is_rechecked() {
        let (dir, _, _, needs) = pack("cached");
        let n = &needs[0];
        let to = dir.join("received");
        fs::create_dir_all(n.path(&to).parent().unwrap()).unwrap();
        fs::write(n.path(&to), vec![7; n.size as usize]).unwrap();
        let (tell, got) = collector();
        let _job = receive_from(Ipv4Addr::LOCALHOST, vec![], to.clone(), "old".into(), vec![n.clone()], tell);
        assert!(wait_for(&got, |e| matches!(e, Event::Got(_) | Event::Waiting)));
        assert!(!got.lock().unwrap().iter().any(|e| matches!(e, Event::Got(Ok(())))), "changed bytes accepted on resume");
        assert!(!n.path(&to).exists());
    }

    fn collector() -> (Tell, Arc<Mutex<Vec<Event>>>) {
        let got = Arc::new(Mutex::new(Vec::new()));
        let keep = got.clone();
        (Arc::new(move |e| keep.lock().unwrap().push(e)), got)
    }

    fn sha1(b: &[u8]) -> String {
        format!("{:x}", Sha1::digest(b))
    }

    /// A pack of two files in a new temporary folder: (folder, list, files by SHA-1, the needs).
    fn pack(name: &str) -> (PathBuf, Vec<u8>, HashMap<String, PathBuf>, Vec<Need>) {
        let dir = crate::testkit::temp(&format!("lan-{name}"));
        fs::create_dir_all(dir.join("src")).unwrap();
        let (mut files, mut needs) = (HashMap::new(), Vec::new());
        for (file, len) in [("a.jar", 700_000u32), ("b.zip", 1_500_000)] {
            let bytes: Vec<u8> = (0..len).map(|i| (i * 7 + i / 300 + len) as u8).collect();
            let path = dir.join("src").join(file);
            fs::write(&path, &bytes).unwrap();
            files.insert(sha1(&bytes), path);
            needs.push(Need { sha1: sha1(&bytes), file: file.into(), size: len as u64 });
        }
        (dir, b"{\"the\":\"list\"}".to_vec(), files, needs)
    }

    fn port() -> u16 {
        // A free port, not a fixed one: another run of the tests may be going on at the same time.
        UdpSocket::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
    }

    fn wait_for(events: &Arc<Mutex<Vec<Event>>>, what: impl Fn(&Event) -> bool) -> bool {
        until(Duration::from_secs(15), || events.lock().unwrap().iter().any(&what))
    }

    /// Whether `ready` comes true within `limit`. What another thread does takes its time on a busy computer (tests
    /// side by side, a build at the same time): a fixed pause is sometimes too short.
    fn until(limit: Duration, ready: impl Fn() -> bool) -> bool {
        let start = Instant::now();
        loop {
            if ready() {
                return true;
            }
            if start.elapsed() > limit {
                return false;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// «Остановить», and «Поделиться» at once on a busy computer: the port of the first is slow to come free, and the
    /// second waits for it. A port some other program has is given up soon.
    #[test]
    fn sharing_again_waits_for_the_port() {
        let taken = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        let port = taken.local_addr().unwrap().port();
        let again = || share_on(Ipv4Addr::LOCALHOST, port, nearby, Vec::new(), HashMap::new(), Offer::default(), collector().0);
        assert!(again().is_err(), "somebody else's");
        LEFT.lock().unwrap().push(port);
        let slow = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(2500));
            drop(taken);
        });
        drop(again().unwrap());
        slow.join().unwrap();
        assert!(LEFT.lock().unwrap().contains(&port), "noted as it stops");
        drop(again().unwrap());
    }

    /// Both sides on this computer, listening on 127.0.0.1 only (so Windows asks nothing): the pack is found, its
    /// list and files are taken with the right code, nothing comes with a wrong one, and stopping frees the port.
    #[test]
    fn hands_a_pack_over() {
        let (dir, list, files, needs) = pack("over");
        let port = port();
        let offer = Offer { code: "4821".into(), id: "p1".into(), mc: "26.3".into(), counts: [1, 1, 0], icons: vec!["https://cdn.modrinth.com/a.png".into(), "http://evil/x.png".into()], ..Default::default() };
        let (tell, served) = collector();
        let share = share_on(Ipv4Addr::LOCALHOST, port, nearby, list.clone(), files.clone(), offer, tell).unwrap();

        let (tell, found) = collector();
        let look = look_at(Ipv4Addr::LOCALHOST, vec![SocketAddr::from(([127, 0, 0, 1], port))], tell).unwrap();
        assert!(wait_for(&found, |e| matches!(e, Event::Found(l) if !l.is_empty())), "nothing found");
        drop(look);
        let (at, o) = found.lock().unwrap().iter().find_map(|e| if let Event::Found(l) = e { l.first().cloned() } else { None }).unwrap();
        assert_eq!((o.code.as_str(), o.id.as_str(), o.counts), ("4821", "p1", [1, 1, 0]));
        assert_eq!(o.icons, ["https://cdn.modrinth.com/a.png"], "only Modrinth's pictures");

        assert_eq!(fetch_list(at, "4821"), Ok(list));
        assert_eq!(fetch_list(at, "1111"), Err(Trouble::Unreachable), "a wrong code gets nothing");
        let to = dir.join("got");
        for n in &needs {
            fetch_file(at, "4821", n, &to, &mut |_| {}, &AtomicBool::new(false)).unwrap();
            assert_eq!(fs::read(n.path(&to)).unwrap(), fs::read(&files[&n.sha1]).unwrap());
        }
        let stranger = Need { sha1: "0".repeat(40), file: "c.jar".into(), size: 5 };
        assert!(fetch_file(at, "4821", &stranger, &to, &mut |_| {}, &AtomicBool::new(false)).is_err(), "only the pack's own files");
        assert!(wait_for(&served, |e| matches!(e, Event::Served(2, _))));

        // Its thread lets go of the port once it wakes.
        drop(share);
        assert!(until(Duration::from_secs(10), || UdpSocket::bind(("127.0.0.1", port)).is_ok()), "stopping frees the port");
        assert_eq!(fetch_list(at, "4821"), Err(Trouble::Unreachable));
        let _ = fs::remove_dir_all(&dir);
    }

    /// A file broken off halfway goes on from where it stopped; one that does not match its SHA-1 is thrown away.
    #[test]
    fn goes_on_after_a_break() {
        let (dir, list, files, needs) = pack("break");
        let port = port();
        let share = share_on(Ipv4Addr::LOCALHOST, port, nearby, list, files.clone(), Offer { code: "1234".into(), id: "p2".into(), ..Default::default() }, collector().0).unwrap();
        let tcp = share.tcp;
        let at = SocketAddr::from(([127, 0, 0, 1], tcp));
        let to = dir.join("got");
        let n = &needs[1];
        let whole = fs::read(&files[&n.sha1]).unwrap();
        // The first 600 000 bytes came before a break.
        fs::create_dir_all(n.part(&to).parent().unwrap()).unwrap();
        fs::write(n.part(&to), &whole[..600_000]).unwrap();
        let mut came = 0;
        fetch_file(at, "1234", n, &to, &mut |b| came += b, &AtomicBool::new(false)).unwrap();
        assert_eq!(came, whole.len() as u64 - 600_000, "only the rest came");
        assert_eq!(fs::read(n.path(&to)).unwrap(), whole);
        // A spoilt beginning: the whole file is wrong, and nothing of it is kept.
        let n = &needs[0];
        fs::create_dir_all(n.part(&to).parent().unwrap()).unwrap();
        fs::write(n.part(&to), b"not the beginning").unwrap();
        assert_eq!(fetch_file(at, "1234", n, &to, &mut |_| {}, &AtomicBool::new(false)), Err(Trouble::Wrong("a.jar".into())));
        assert!(!n.part(&to).exists() && !n.path(&to).exists());
        drop(share);
        let _ = fs::remove_dir_all(&dir);
    }

    /// «Пауза» stops a file coming at its next chunk: nothing more is written, it is not put in place, and what came
    /// is gone on from next time (it went on reading to the end, and «Продолжить» meanwhile wrote into the same file).
    #[test]
    fn a_pause_stops_the_file_coming() {
        let (dir, list, files, needs) = pack("pause");
        let share = share_on(Ipv4Addr::LOCALHOST, port(), nearby, list, files.clone(), Offer { code: "3141".into(), id: "p6".into(), ..Default::default() }, collector().0).unwrap();
        let at = SocketAddr::from(([127, 0, 0, 1], share.tcp));
        let (to, n) = (dir.join("got"), &needs[1]);
        let quit = AtomicBool::new(false);
        let mut came = 0;
        // Paused as the first chunk came.
        let out = fetch_file(at, "3141", n, &to, &mut |b| {
            came += b;
            quit.store(true, Ordering::Relaxed);
        }, &quit);
        assert_eq!(out, Err(Trouble::Stopped));
        let kept = fs::metadata(n.part(&to)).unwrap().len();
        assert_eq!(kept, came, "nothing written after the pause");
        assert!(kept < n.size && !n.path(&to).exists(), "not put in place");
        // Gone on from there: the whole file, as it is at the friend's.
        fetch_file(at, "3141", n, &to, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        assert_eq!(fs::read(n.path(&to)).unwrap(), fs::read(&files[&n.sha1]).unwrap());
        drop(share);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A file the sharer no longer has (a mod updated or taken out while sharing) is said to be wrong at once, not
    /// taken for a friend gone away, which would be waited for without end.
    #[test]
    fn a_file_gone_from_the_sharer_is_wrong() {
        let (dir, list, mut files, needs) = pack("gone");
        files.insert(needs[0].sha1.clone(), dir.join("src").join("no-such.jar"));
        let share = share_on(Ipv4Addr::LOCALHOST, port(), nearby, list, files, Offer { code: "2468".into(), id: "p5".into(), ..Default::default() }, collector().0).unwrap();
        let at = SocketAddr::from(([127, 0, 0, 1], share.tcp));
        assert_eq!(fetch_file(at, "2468", &needs[0], &dir.join("got"), &mut |_| {}, &AtomicBool::new(false)), Err(Trouble::Wrong("a.jar".into())));
        drop(share);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A length from the network that overflows with what came before is refused, and what came is let go.
    #[test]
    fn an_endless_length_is_refused() {
        let dir = crate::testkit::temp("lan-endless");
        let need = Need { sha1: "b".repeat(40), file: "x.jar".into(), size: 5 };
        fs::create_dir_all(need.part(&dir).parent().unwrap()).unwrap();
        fs::write(need.part(&dir), [0u8; 10]).unwrap(); // more than the whole file: a spoilt try
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let _ = s.read(&mut [0u8; 200]);
            let _ = s.write_all(&(u64::MAX - 4).to_le_bytes()); // with the 10 bytes here: 5, the list's size
            let _ = s.write_all(&[1u8; 64]);
        });
        assert_eq!(fetch_file(at, "1", &need, &dir, &mut |_| {}, &AtomicBool::new(false)), Err(Trouble::Wrong("x.jar".into())));
        assert!(!need.part(&dir).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Taking starts before anyone shares: it waits, then takes everything once the pack turns up, and a second
    /// run after that has nothing left to do.
    #[test]
    fn waits_for_the_friend_then_goes_on() {
        let (dir, list, files, needs) = pack("wait");
        let port = port();
        let to = dir.join("got");
        let (tell, events) = collector();
        let job = receive_from(Ipv4Addr::LOCALHOST, vec![SocketAddr::from(([127, 0, 0, 1], port))], to.clone(), "p3".into(), needs.clone(), tell);
        assert!(wait_for(&events, |e| matches!(e, Event::Waiting)), "it waits");
        let share = share_on(Ipv4Addr::LOCALHOST, port, nearby, list, files, Offer { code: "5555".into(), id: "p3".into(), ..Default::default() }, collector().0).unwrap();
        assert!(wait_for(&events, |e| matches!(e, Event::Got(Ok(())))), "it goes on");
        drop(job);
        for n in &needs {
            assert!(n.path(&to).is_file());
        }
        let last = events.lock().unwrap().iter().rev().find_map(|e| if let Event::Getting(p) = e { Some(p.clone()) } else { None }).unwrap();
        assert_eq!((last.files, last.bytes.0), ((2, 2), 2_200_000));

        let (tell, again) = collector();
        let _job = receive_from(Ipv4Addr::LOCALHOST, Vec::new(), to.clone(), "p3".into(), needs, tell);
        assert!(wait_for(&again, |e| matches!(e, Event::Got(Ok(())))), "nothing left to take");
        drop(share);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Someone not on the home network gets no answer to the question and no file, even with the right code.
    #[test]
    fn strangers_get_nothing() {
        let (dir, list, files, needs) = pack("stranger");
        let port = port();
        let share = share_on(Ipv4Addr::LOCALHOST, port, |_| false, list, files, Offer { code: "7777".into(), id: "p4".into(), ..Default::default() }, collector().0).unwrap();
        let ask_at = [SocketAddr::from(([127, 0, 0, 1], port))];
        assert!(find(Ipv4Addr::LOCALHOST, &ask_at, "p4").is_none(), "no answer");
        let at = SocketAddr::from(([127, 0, 0, 1], share.tcp));
        assert_eq!(fetch_list(at, "7777"), Err(Trouble::Unreachable));
        assert!(fetch_file(at, "7777", &needs[0], &dir.join("got"), &mut |_| {}, &AtomicBool::new(false)).is_err());
        drop(share);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A name or SHA-1 from the friend's list that could lead out of the folder is refused before anything is
    /// written; only plain names under their SHA-1 are taken.
    #[test]
    fn odd_needs_are_refused() {
        let dir = crate::testkit::temp("lan-odd");
        let nowhere = SocketAddr::from(([127, 0, 0, 1], 9)); // nothing is asked: the name is refused first
        let sha1 = "a".repeat(40);
        for (sha1, file) in [(sha1.as_str(), "x.jar:s"), (sha1.as_str(), "C:x.jar"), (sha1.as_str(), "..\\x.jar"), ("..", "x.jar"), ("0", "x.jar")] {
            let n = Need { sha1: sha1.into(), file: file.into(), size: 5 };
            assert!(!n.fine(), "{sha1} {file}");
            assert_eq!(fetch_file(nowhere, "1", &n, &dir, &mut |_| {}, &AtomicBool::new(false)), Err(Trouble::Wrong(file.into())));
        }
        assert!(fs::read_dir(&dir).unwrap().next().is_none(), "nothing was written");
        assert!(Need { sha1, file: "x.jar".into(), size: 5 }.fine());
    }

    #[test]
    fn codes_have_four_digits() {
        for _ in 0..50 {
            let c = new_code();
            assert!(c.len() == 4 && c.chars().all(|c| c.is_ascii_digit()) && !c.starts_with('0'), "{c}");
        }
    }
}
