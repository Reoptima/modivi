//! One file from the internet into a «.part» given by the caller: tried again when the connection breaks, carried on
//! from where it broke (`Range`, which Modrinth's CDN answers with 206), checked by its SHA-1. Why a file did not come
//! is a kind (`Cut`); the words for it are the caller's. In «Загрузка по частям» (`super::parts`) the file comes in
//! small pieces, several at once, each on a connection of its own (`pieces`).

use super::AGENT;
use sha1::{Digest, Sha1};
use std::fs;
use std::io::{ErrorKind, Read, Seek, Write};
use std::path::Path;
use std::sync::{LazyLock, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Why a file did not come.
#[derive(Clone, Debug, PartialEq)]
pub enum Cut {
    Offline,       // no connection at all: the address not found, the server not reached
    Broke,         // it broke off partway, every time it was tried
    Down,          // the server failed (5xx)
    Closed,        // refused from this network or country (403, 451)
    Gone,          // the file is not there (404, 410)
    Spoilt,        // it came whole twice, and both times its SHA-1 did not match
    Full,          // the disk is full
    Denied,        // no right to write there
    Locked,        // another program holds the file
    Stopped,       // the player pressed «Остановить»
    Other(String), // the system's own words
}

impl Cut {
    /// Whether what came so far is worth keeping: tried later (or after «Остановить»), the file carries on from there.
    pub fn resumable(&self) -> bool {
        matches!(self, Cut::Offline | Cut::Broke | Cut::Down | Cut::Stopped)
    }
}

/// What a download tells as it goes, and asks.
pub trait Progress: Sync {
    /// So many bytes of the file are here.
    fn got(&self, _bytes: u64) {}
    /// The player pressed «Остановить».
    fn stopped(&self) -> bool {
        false
    }
    /// No connection: waits until there is one again. False when stopped meanwhile, or when nobody waits (tests).
    fn wait_online(&self) -> bool {
        false
    }
}

impl Progress for () {}

/// Tries of one file before it counts as failed, and the pauses between them.
const PAUSES: [u64; 2] = [2, 6];

/// A try that brought at least this much went forward: the count of tries starts again (a big file that breaks now and
/// then still comes).
const FORWARD: u64 = 256 * 1024;

/// A busy server (429) is given this long before the next try.
const BUSY_PAUSE: u64 = 30;

/// «Загрузка по частям»: how big a piece is at first. With what the server sends to start a connection (about 4 KB), a
/// connection then carries some 13 KB in all.
pub(crate) const PART: u64 = 8 * 1024;

/// The smallest and the biggest piece. Pieces grow while they come whole (on a network without the trouble they end up
/// as big as an ordinary download's), and shrink to what a connection carried when one stalls. A piece goes into the
/// file as it comes, so its size costs no memory.
const SMALLEST: u64 = 1024;
const BIGGEST: u64 = 4 << 20;

/// Pieces in a row that came whole before the next ones may be twice as big.
const GROW_AFTER: usize = 4;

/// How often (seconds) pieces may try past what a connection carried before it stalled: the network may have changed
/// (Wi-Fi instead of mobile).
const PROBE_EVERY: u64 = 120;

/// Connections at once: three at first, up to six while every one opens, two at the least. More connections at once to
/// one server look like something else to some networks, and they hold all of them up for minutes: after one that did
/// not open while others were open, no more than now for `CALM` seconds.
const AT_ONCE: usize = 3;
const LEAST: usize = 2;
const MOST: usize = 6;
const CALM: u64 = 600;

/// Tries of a piece that brought nothing, before this try of the file counts as broken.
const PIECE_TRIES: usize = 3;

/// While «Загрузка по частям» may switch itself on, a file starts with its first `EARLY` bytes asked on their own, given
/// `HEAD_WAIT` to come once the answer began (the answer itself may take as long as ever to begin). Where such a start
/// stalls `EARLY_STALLS` times, the mode switches itself on. The rest comes the usual way: a pause in it is a bad
/// moment, waited out as ever.
pub(crate) const EARLY: u64 = 64 << 10;
const HEAD_WAIT: Duration = Duration::from_secs(8);
const EARLY_STALLS: usize = 2;

/// How «Загрузка по частям» fits the network, learnt as pieces come and kept for the run (`TUNE`).
struct Tune {
    size: AtomicU64,      // bytes a piece asks for now
    ceiling: AtomicU64,   // what one connection carried before it stalled; 0 while not known
    tried: AtomicU64,     // when that was learnt or last tried past (seconds from `start`)
    good: AtomicUsize,    // pieces in a row that came whole
    at_once: AtomicUsize, // connections at once now
    calm: AtomicU64,      // until when `at_once` does not grow (seconds from `start`)
    stall: AtomicU64,     // when a piece last stalled (seconds from `start`, plus one); 0: never
    early: AtomicUsize,   // answers that stalled at their start, the usual way
    probe: u64,           // `PROBE_EVERY`, or the tests' own
    wait: Duration,       // `HEAD_WAIT`, or the tests' own
    start: Instant,
}

static TUNE: LazyLock<Tune> = LazyLock::new(|| Tune::new(PROBE_EVERY, HEAD_WAIT));

impl Tune {
    fn new(probe: u64, wait: Duration) -> Tune {
        Tune {
            size: AtomicU64::new(PART),
            ceiling: AtomicU64::new(0),
            tried: AtomicU64::new(0),
            good: AtomicUsize::new(0),
            at_once: AtomicUsize::new(AT_ONCE),
            calm: AtomicU64::new(0),
            stall: AtomicU64::new(0),
            early: AtomicUsize::new(0),
            probe,
            wait,
            start: Instant::now(),
        }
    }

    fn now(&self) -> u64 {
        self.start.elapsed().as_secs()
    }

    fn ask(&self) -> u64 {
        self.size.load(Ordering::Relaxed)
    }

    fn at_once(&self) -> usize {
        self.at_once.load(Ordering::Relaxed)
    }

    /// A piece came whole: now and then the next ones are bigger, and more of them at once.
    fn came(&self) {
        let good = self.good.fetch_add(1, Ordering::Relaxed) + 1;
        if !good.is_multiple_of(GROW_AFTER) {
            return;
        }
        let now = self.now();
        let mut ceiling = self.ceiling.load(Ordering::Relaxed);
        if ceiling > 0 && now >= self.tried.load(Ordering::Relaxed) + self.probe {
            // Time to try past it again.
            self.tried.store(now, Ordering::Relaxed);
            self.ceiling.store(0, Ordering::Relaxed);
            ceiling = 0;
        }
        let roof = if ceiling == 0 { BIGGEST } else { below(ceiling) };
        let size = self.size.load(Ordering::Relaxed);
        self.size.store((size * 2).min(roof).max(SMALLEST), Ordering::Relaxed);
        if good.is_multiple_of(GROW_AFTER * 8) && now >= self.calm.load(Ordering::Relaxed) {
            let n = self.at_once.load(Ordering::Relaxed);
            self.at_once.store((n + 1).min(MOST), Ordering::Relaxed);
        }
    }

    /// A piece stalled (or broke off) after `got` bytes: on this network one connection carries about that much.
    fn stalled(&self, got: u64) {
        self.good.store(0, Ordering::Relaxed);
        self.tried.store(self.now(), Ordering::Relaxed);
        self.stall.store(self.now() + 1, Ordering::Relaxed);
        if got >= SMALLEST {
            self.ceiling.store(got, Ordering::Relaxed);
            self.size.store(below(got), Ordering::Relaxed);
        } else {
            let size = self.size.load(Ordering::Relaxed);
            self.size.store((size / 2).max(SMALLEST), Ordering::Relaxed);
        }
    }

    /// A connection did not open while others were open: one fewer at once, and no more for a while.
    fn refused(&self) {
        self.good.store(0, Ordering::Relaxed);
        self.calm.store(self.now() + CALM, Ordering::Relaxed);
        let n = self.at_once.load(Ordering::Relaxed);
        self.at_once.store(n.saturating_sub(1).max(LEAST), Ordering::Relaxed);
    }

    /// An answer stalled at its start, the usual way: true once that has happened often enough to switch the mode on.
    fn early(&self) -> bool {
        self.early.fetch_add(1, Ordering::Relaxed) + 1 >= EARLY_STALLS
    }
}

/// Why «Загрузка по частям» goes at the speed it does now, as the window tells it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    Finding, // the pieces are still finding their size on this network
    Small,   // long downloads stall here: the pieces stay small
    Few,     // fewer at once: a connection did not open lately
    Usual,   // nothing stalls: the pieces are big, the speed as usual
}

impl Tune {
    fn pace(&self) -> Pace {
        let now = self.now();
        let stall = self.stall.load(Ordering::Relaxed);
        if now < self.calm.load(Ordering::Relaxed) {
            Pace::Few
        } else if stall > 0 && now + 1 - stall < 2 * self.probe {
            Pace::Small
        } else if self.ask() >= USUAL {
            Pace::Usual
        } else {
            Pace::Finding
        }
    }

    /// Whether the network has been all right for a while: pieces as big as an ordinary download's, no stall for some
    /// minutes. Then the mode may switch itself off.
    fn settled(&self) -> bool {
        let stall = self.stall.load(Ordering::Relaxed);
        self.pace() == Pace::Usual && (stall == 0 || self.now() + 1 - stall >= 5 * self.probe)
    }
}

/// Pieces this big come about as fast as an ordinary download.
const USUAL: u64 = 256 << 10;

pub fn pace() -> Pace {
    TUNE.pace()
}

/// A little under what a connection carried: a piece that should come whole.
fn below(got: u64) -> u64 {
    (got * 85 / 100).max(SMALLEST)
}

/// How big a piece is now, for reading a file's pieces elsewhere (`modrinth::Pieces`).
pub(crate) fn part_size() -> u64 {
    TUNE.ask()
}

/// A piece read elsewhere broke off: smaller pieces from now on.
pub(crate) fn smaller() {
    TUNE.stalled(0);
}

/// An answer elsewhere (an API's) stalled at its start: the mode on, once that has happened often enough.
pub(crate) fn early_stall() {
    if TUNE.early() {
        super::switch_on();
    }
}

/// Something came well in the mode: off again, if it switched itself on and the network has been all right for a while.
pub(crate) fn settle() {
    if super::auto() && super::parts() && TUNE.settled() {
        super::PARTS.store(false, Ordering::Relaxed);
    }
}

/// Downloads `url` into `part` (carrying on from what is there) until it is whole and its SHA-1 is `sha1`. On an
/// error, how many bytes are in `part` comes with it; `part` is left for the caller to keep or remove.
pub fn file(url: &str, part: &Path, sha1: &str, progress: &dyn Progress) -> Result<(), (Cut, u64)> {
    file_in(url, part, sha1, progress, &TUNE, &super::PARTS, super::auto())
}

/// `file`, in pieces while `on`; with `auto`, the mode switches itself on and off. The tests give their own `Tune` and
/// switch, not the ones every other download shares.
fn file_in(url: &str, part: &Path, sha1: &str, progress: &dyn Progress, tune: &Tune, on: &AtomicBool, auto: bool) -> Result<(), (Cut, u64)> {
    let (mut tries, mut spoilt, mut started) = (0, 0, false);
    loop {
        let before = have(part);
        let in_parts = on.load(Ordering::Relaxed);
        let head = (auto && !in_parts && !started).then_some(tune);
        let tried = if in_parts { pieces(url, part, sha1, tune, progress) } else { attempt(url, part, sha1, progress, head) };
        let wait = match tried {
            Ok(()) => {
                // The network has been all right for a while: the usual way again.
                if auto && in_parts && tune.settled() {
                    on.store(false, Ordering::Relaxed);
                }
                return Ok(());
            }
            // The start came: the rest the usual way.
            Err(Try::Started) => {
                started = true;
                continue;
            }
            // The start stalled: asked again; in pieces, once that has happened often enough.
            Err(Try::Early) => {
                if tune.early() {
                    on.store(true, Ordering::Relaxed);
                }
                continue;
            }
            Err(Try::Spoilt) => {
                let _ = fs::remove_file(part);
                spoilt += 1;
                if spoilt >= 2 {
                    return Err((Cut::Spoilt, 0));
                }
                continue;
            }
            Err(Try::Final(cut)) => return Err((cut, have(part))),
            Err(Try::Again(cut, wait)) => {
                if have(part) >= before + FORWARD {
                    tries = 0;
                }
                if tries >= PAUSES.len() {
                    // No connection: wait for it and go on, as long as someone waits.
                    if cut == Cut::Offline && progress.wait_online() {
                        tries = 0;
                        continue;
                    }
                    return Err((cut, have(part)));
                }
                wait.unwrap_or(PAUSES[tries])
            }
        };
        tries += 1;
        // In tenths, so «Остановить» does not wait the pause out.
        for _ in 0..wait * 10 {
            if progress.stopped() {
                return Err((Cut::Stopped, have(part)));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// How one try ended.
enum Try {
    Again(Cut, Option<u64>), // worth another try, after the pause given (else the usual one)
    Spoilt,                  // whole, but not the file asked for: from the start once more
    Final(Cut),
    Started, // the file's start came (`EARLY`): the rest the usual way
    Early,   // the file's start stalled once the answer began
}

/// Bytes already in `part`.
fn have(part: &Path) -> u64 {
    fs::metadata(part).map_or(0, |m| m.len())
}

/// One try the usual way: one request for the rest of the file. `head`: only the file's start (`EARLY`), given the
/// tune's wait to come once the answer began.
fn attempt(url: &str, part: &Path, sha1: &str, progress: &dyn Progress, head: Option<&Tune>) -> Result<(), Try> {
    let mut h = Sha1::new();
    let mut from = have(part);
    // What is there already goes through the hash first: the end checks the whole file.
    if from > 0 {
        let mut f = fs::File::open(part).map_err(|e| Try::Final(disk(&e)))?;
        std::io::copy(&mut f, &mut h).map_err(|e| Try::Final(disk(&e)))?;
    }
    let mut ask = AGENT.get(url);
    if let Some(t) = head {
        ask = ask.config().timeout_recv_body(Some(t.wait)).build().header("Range", &format!("bytes={from}-{}", from + EARLY - 1));
    } else if from > 0 {
        ask = ask.header("Range", &format!("bytes={from}-"));
    }
    let resp = match ask.call() {
        Ok(r) => r,
        // The range is past the end: what is there is the whole file, or something else of that length.
        Err(ureq::Error::StatusCode(416)) if from > 0 => {
            return if format!("{:x}", h.finalize()) == sha1 { Ok(()) } else { Err(Try::Spoilt) };
        }
        Err(e) => return Err(asked(&e)),
    };
    // 206 carries on from `from`; anything else (the server ignored the range) is the whole file anew.
    let carries = resp.status().as_u16() == 206
        && resp.headers().get("content-range").and_then(|v| v.to_str().ok()).is_some_and(|v| v.starts_with(&format!("bytes {from}-")));
    if !carries && from > 0 {
        (from, h) = (0, Sha1::new());
    }
    let mut out = fs::OpenOptions::new().create(true).write(true).truncate(from == 0).open(part).map_err(|e| Try::Final(disk(&e)))?;
    out.seek(std::io::SeekFrom::Start(from)).map_err(|e| Try::Final(disk(&e)))?;
    let mut body = resp.into_body().into_reader();
    // How much of this answer to read: only the start, when that is what was asked.
    let most = if head.is_some() { EARLY } else { u64::MAX };
    let (mut got, mut buf) = (from, vec![0u8; 1 << 16]);
    let began = got;
    progress.got(got);
    while got - began < most {
        if progress.stopped() {
            return Err(Try::Final(Cut::Stopped));
        }
        let room = (most - (got - began)).min(buf.len() as u64) as usize;
        let n = match body.read(&mut buf[..room]) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if head.is_some() && super::timed_out(&e) => return Err(Try::Early),
            Err(_) => return Err(Try::Again(Cut::Broke, None)),
        };
        out.write_all(&buf[..n]).map_err(|e| Try::Final(disk(&e)))?;
        h.update(&buf[..n]);
        got += n as u64;
        progress.got(got);
    }
    if got - began == most {
        return Err(Try::Started);
    }
    if format!("{:x}", h.finalize()) == sha1 { Ok(()) } else { Err(Try::Spoilt) }
}

// ---------- «Загрузка по частям» ----------

/// What a request for one piece got.
enum Piece {
    /// `came` bytes from where it was asked; `whole`: all of it came, else it stalled or broke off. `len`: the file's.
    Got { came: u64, len: u64, whole: bool },
    Ignored, // the server sent no piece (it would send the whole file): not for pieces
    PastEnd, // the piece starts after the file's end (416)
}

/// Where the bytes of a piece go as they come: each run with its place in the file.
type Put<'a> = dyn FnMut(u64, &[u8]) -> Result<(), Try> + 'a;

/// `n` bytes from `at` (fewer at the file's end, never more), on a connection of their own; each run of them goes to
/// `put` as it comes, so a piece stalled partway leaves what it brought. `quit`: stop reading.
fn piece(url: &str, at: u64, n: u64, put: &mut Put<'_>, quit: &dyn Fn() -> bool) -> Result<Piece, Try> {
    let resp = match super::FRESH.get(url).header("Range", &format!("bytes={at}-{}", at + n - 1)).call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(416)) => return Ok(Piece::PastEnd),
        Err(e) => return Err(asked(&e)),
    };
    let span = resp.headers().get("content-range").and_then(|v| v.to_str().ok()).and_then(span);
    let Some((from, to, len)) = span.filter(|&(from, to, _)| resp.status().as_u16() == 206 && from == at && to >= from) else {
        return Ok(Piece::Ignored);
    };
    // A server that sends more than was asked: only what was asked is taken.
    let want = (to - from + 1).min(n);
    let mut body = resp.into_body().into_reader();
    let (mut came, mut buf) = (0, vec![0u8; 16 << 10]);
    while came < want && !quit() {
        let room = (want - came).min(buf.len() as u64) as usize;
        match body.read(&mut buf[..room]) {
            Ok(0) | Err(_) => break,
            Ok(k) => {
                put(at + came, &buf[..k])?;
                came += k as u64;
            }
        }
    }
    Ok(Piece::Got { came, len, whole: came == want })
}

/// The first piece from `at`, which also tells the file's length; asked again a few times while it brings nothing.
fn first(url: &str, at: u64, tune: &Tune, put: &mut Put<'_>, quit: &dyn Fn() -> bool) -> Result<Piece, Try> {
    for _ in 0..PIECE_TRIES {
        match piece(url, at, tune.ask(), put, quit)? {
            Piece::Got { came, len, whole } => {
                if whole { tune.came() } else { tune.stalled(came) }
                if whole || came > 0 {
                    return Ok(Piece::Got { came, len, whole });
                }
            }
            other => return Ok(other),
        }
        if quit() {
            return Err(Try::Final(Cut::Stopped));
        }
    }
    Err(Try::Again(Cut::Broke, None))
}

/// "bytes 0-8191/2453884" as (0, 8191, 2453884).
fn span(v: &str) -> Option<(u64, u64, u64)> {
    let (range, len) = v.strip_prefix("bytes ")?.split_once('/')?;
    let (from, to) = range.split_once('-')?;
    Some((from.trim().parse().ok()?, to.trim().parse().ok()?, len.trim().parse().ok()?))
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// What the pieces of one file share while they come.
struct Run<'a> {
    url: &'a str,
    len: u64,
    tune: &'a Tune,
    progress: &'a dyn Progress,
    out: Mutex<fs::File>,
    got: AtomicU64,               // bytes in the file so far, for the progress
    done: Mutex<Vec<(u64, u64)>>, // where the bytes that came are
    running: AtomicUsize,         // connections open now
    failed: Mutex<Option<Try>>,
}

impl Run<'_> {
    /// Whether to stop: a piece failed for good, or «Остановить».
    fn quit(&self) -> bool {
        lock(&self.failed).is_some() || self.progress.stopped()
    }

    fn fail(&self, e: Try) {
        lock(&self.failed).get_or_insert(e);
    }

    /// Bytes into the file at `at`, as they come.
    fn put(&self, at: u64, bytes: &[u8]) -> Result<(), Try> {
        write_at(&self.out, at, bytes)?;
        let n = bytes.len() as u64;
        self.progress.got(self.got.fetch_add(n, Ordering::Relaxed) + n);
        Ok(())
    }

    /// `want` bytes from `at`, in pieces as the tune says: smaller while they stall. A piece that brings nothing is
    /// asked a few times, after a short pause.
    fn cell(&self, at: u64, want: u64) -> Result<(), Try> {
        let (mut pos, mut tries) = (at, 0);
        while pos < at + want {
            if self.quit() {
                return Err(if self.progress.stopped() { Try::Final(Cut::Stopped) } else { Try::Again(Cut::Broke, None) });
            }
            let ask = self.tune.ask().min(at + want - pos);
            let failed = match piece(self.url, pos, ask, &mut |p: u64, b: &[u8]| self.put(p, b), &|| self.quit()) {
                Ok(Piece::Got { came, len, whole }) if len == self.len => {
                    if came > 0 {
                        lock(&self.done).push((pos, pos + came));
                    }
                    // Cut short by `quit` says nothing about the network.
                    if !self.quit() {
                        if whole { self.tune.came() } else { self.tune.stalled(came) }
                    }
                    pos += came;
                    if came > 0 {
                        tries = 0;
                        continue;
                    }
                    Cut::Broke
                }
                // The file changed while it came, or the server stopped giving pieces.
                Ok(_) => return Err(Try::Again(Cut::Broke, None)),
                Err(Try::Again(cut, None)) => {
                    // Not opening while others are open: maybe too many at once for this network.
                    if cut == Cut::Offline && self.running.load(Ordering::SeqCst) > 1 {
                        self.tune.refused();
                    }
                    cut
                }
                Err(e) => return Err(e),
            };
            tries += 1;
            if tries >= PIECE_TRIES {
                return Err(Try::Again(failed, None));
            }
            for _ in 0..10 {
                if self.quit() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        Ok(())
    }
}

/// One try in «Загрузка по частям»: the rest of the file in pieces as `tune` says, as many at once as it says, each
/// written where it belongs as it comes; then the whole file is checked. What came in one unbroken run from the start
/// stays in `part` for the next try; what came after a gap goes.
fn pieces(url: &str, part: &Path, sha1: &str, tune: &Tune, progress: &dyn Progress) -> Result<(), Try> {
    let from = have(part);
    let out = fs::OpenOptions::new().create(true).write(true).truncate(false).open(part).map_err(|e| Try::Final(disk(&e)))?;
    let out = Mutex::new(out);
    let mut put_first = |at: u64, b: &[u8]| {
        write_at(&out, at, b)?;
        progress.got(at + b.len() as u64);
        Ok(())
    };
    let (came, len) = match first(url, from, tune, &mut put_first, &|| progress.stopped())? {
        Piece::Got { came, len, .. } => (came, len),
        Piece::Ignored => {
            drop(out);
            return attempt(url, part, sha1, progress, None); // a server without pieces: the usual way
        }
        Piece::PastEnd => {
            drop(out);
            return checked(part, sha1);
        }
    };
    let start = from + came;
    let run = Run {
        url,
        len,
        tune,
        progress,
        out,
        got: AtomicU64::new(start),
        done: Mutex::new(Vec::new()),
        running: AtomicUsize::new(0),
        failed: Mutex::new(None),
    };
    let next = AtomicU64::new(start);
    let work = || {
        loop {
            if run.quit() {
                if progress.stopped() {
                    run.fail(Try::Final(Cut::Stopped));
                }
                return;
            }
            // No more connections at once than the network takes now.
            if run.running.fetch_add(1, Ordering::SeqCst) >= tune.at_once() {
                run.running.fetch_sub(1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(30));
                continue;
            }
            let ask = tune.ask();
            let at = next.fetch_add(ask, Ordering::SeqCst);
            let came = (at < len).then(|| run.cell(at, ask.min(len - at)));
            run.running.fetch_sub(1, Ordering::SeqCst);
            match came {
                None => return,
                Some(Ok(())) => {}
                Some(Err(e)) => return run.fail(e),
            }
        }
    };
    if start < len {
        std::thread::scope(|s| {
            for _ in 0..MOST {
                s.spawn(work);
            }
        });
    }
    let Run { out, done, failed, .. } = run;
    let out = out.into_inner().unwrap_or_else(|p| p.into_inner());
    if let Some(e) = failed.into_inner().unwrap_or_else(|p| p.into_inner()) {
        let mut done = done.into_inner().unwrap_or_else(|p| p.into_inner());
        let _ = out.set_len(unbroken(start, &mut done));
        return Err(e);
    }
    drop(out);
    checked(part, sha1)
}

/// Where the unbroken run of what came from `start` ends.
fn unbroken(start: u64, done: &mut [(u64, u64)]) -> u64 {
    done.sort_unstable();
    let mut end = start;
    for &(from, to) in done.iter() {
        if from > end {
            break;
        }
        end = end.max(to);
    }
    end
}

/// `bytes` into `out` at `at`.
fn write_at(out: &Mutex<fs::File>, at: u64, bytes: &[u8]) -> Result<(), Try> {
    let mut f = lock(out);
    f.seek(std::io::SeekFrom::Start(at)).and_then(|_| f.write_all(bytes)).map_err(|e| Try::Final(disk(&e)))
}

/// Whether the whole of `part` is the file asked for.
fn checked(part: &Path, sha1: &str) -> Result<(), Try> {
    let mut h = Sha1::new();
    let mut f = fs::File::open(part).map_err(|e| Try::Final(disk(&e)))?;
    std::io::copy(&mut f, &mut h).map_err(|e| Try::Final(disk(&e)))?;
    if format!("{:x}", h.finalize()) == sha1 { Ok(()) } else { Err(Try::Spoilt) }
}

/// A small file into memory in «Загрузка по частям» (pictures): its pieces one after another, at most `limit` bytes.
pub(crate) fn bytes_in_parts(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    bytes_in(url, limit, &TUNE)
}

fn bytes_in(url: &str, limit: u64, tune: &Tune) -> Result<Vec<u8>, String> {
    let (mut out, mut tries) = (Vec::new(), 0);
    loop {
        let at = out.len() as u64;
        let mut put = |_: u64, b: &[u8]| {
            out.extend_from_slice(b);
            if out.len() as u64 > limit { Err(Try::Final(Cut::Full)) } else { Ok(()) }
        };
        match piece(url, at, tune.ask(), &mut put, &|| false) {
            Ok(Piece::Got { came, len, whole }) if len <= limit => {
                if whole { tune.came() } else { tune.stalled(came) }
                if at + came >= len {
                    return Ok(out);
                }
                tries = if came > 0 { 0 } else { tries + 1 };
                if tries >= PIECE_TRIES {
                    return Err(t!("net-failed"));
                }
            }
            Ok(Piece::PastEnd) => return Ok(out),
            // A server without pieces: the picture in one answer.
            Ok(Piece::Ignored) if at == 0 => {
                let mut resp = super::FRESH.get(url).call().map_err(|e| e.to_string())?;
                return resp.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string());
            }
            _ => return Err(t!("net-failed")),
        }
    }
}

/// Why a request got no answer to read.
fn asked(e: &ureq::Error) -> Try {
    use ureq::Error as E;
    match e {
        E::StatusCode(404 | 410) => Try::Final(Cut::Gone),
        E::StatusCode(403 | 451) => Try::Final(Cut::Closed),
        E::StatusCode(429) => Try::Again(Cut::Down, Some(BUSY_PAUSE)),
        E::StatusCode(500..=599) => Try::Again(Cut::Down, None),
        E::HostNotFound | E::ConnectionFailed | E::Timeout(_) => Try::Again(Cut::Offline, None),
        E::Io(io) if offline(io.kind()) => Try::Again(Cut::Offline, None),
        E::Io(_) => Try::Again(Cut::Broke, None),
        other => Try::Final(Cut::Other(other.to_string())),
    }
}

/// An error of the connection itself, before any answer: no network, no route, nobody there.
fn offline(kind: ErrorKind) -> bool {
    use ErrorKind as K;
    matches!(kind, K::ConnectionRefused | K::ConnectionReset | K::ConnectionAborted | K::NotConnected | K::TimedOut | K::HostUnreachable | K::NetworkUnreachable | K::NetworkDown)
}

/// Why the «.part» could not be written.
fn disk(e: &std::io::Error) -> Cut {
    match e.kind() {
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Cut::Full,
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Cut::Denied,
        _ if crate::os::held(e) => Cut::Locked,
        _ => Cut::Other(e.to_string()),
    }
}

/// Whether the internet answers: one short request to `url`'s server, its answer not read. For waiting until the
/// connection is back (`Progress::wait_online`).
pub fn online(url: &str) -> bool {
    match AGENT.head(url).call() {
        Ok(_) | Err(ureq::Error::StatusCode(_)) => true,
        Err(e) => !matches!(asked(&e), Try::Again(Cut::Offline, _)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risk_broken_download_never_replaces_the_old_version_with_bad_bytes() {
        let root = crate::testkit::game_folder("risk-download");
        let old = root.join("mods/old.jar");
        fs::create_dir_all(old.parent().unwrap()).unwrap();
        fs::write(&old, b"original").unwrap();
        let p = root.join("download.part");
        let (bad, seen) = serve(|_, _| whole(b"something else"));
        assert_eq!(file_in(&bad, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false).map_err(|e| e.0), Err(Cut::Spoilt));
        assert_eq!(seen.load(Ordering::SeqCst), 2);
        assert!(!p.exists());
        assert_eq!(fs::read(&old).unwrap(), b"original");
        let (url, count) = serve(|n, start| match n {
            0 => [format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", FILE.len()).into_bytes(), FILE[..10].to_vec()].concat(),
            _ => part(start.expect("retry must request the remaining bytes")),
        });
        file_in(&url, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false).unwrap();
        assert_eq!(count.load(Ordering::SeqCst), 2);
        assert_eq!(fs::read(&p).unwrap(), FILE);
        assert_eq!(fs::read(&old).unwrap(), b"original");
        let steps = crate::apply::swap(&root, crate::game::model::Kind::Mod, &old, &p, "new.jar", None, "job").unwrap();
        crate::game::changes::write_journal(&root, "job", &steps);
        assert_eq!(fs::read(root.join("mods/new.jar")).unwrap(), FILE);
        crate::game::changes::restore(&root, &crate::game::changes::backup_dir(&root).join("job"), "undo").unwrap();
        assert_eq!(fs::read(old).unwrap(), b"original");
    }

    use std::net::TcpListener;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const FILE: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";

    fn sha(b: &[u8]) -> String {
        format!("{:x}", Sha1::digest(b))
    }

    /// A tiny server: the n-th request (from 0) is answered by `answer(n, range start)`, as raw HTTP.
    fn serve(answer: impl Fn(usize, Option<u64>) -> Vec<u8> + Send + 'static) -> (String, Arc<AtomicUsize>) {
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/f.jar", server.local_addr().unwrap());
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        std::thread::spawn(move || {
            for s in server.incoming() {
                let Ok(mut s) = s else { break };
                let mut req = [0u8; 2048];
                let n = s.read(&mut req).unwrap_or(0);
                let req = String::from_utf8_lossy(&req[..n]).to_lowercase();
                let start = req.split("range: bytes=").nth(1).and_then(|r| r.split('-').next()).and_then(|v| v.trim().parse().ok());
                let _ = s.write_all(&answer(seen.fetch_add(1, Ordering::SeqCst), start));
            }
        });
        (url, count)
    }

    fn whole(body: &[u8]) -> Vec<u8> {
        [format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len()).into_bytes(), body.to_vec()].concat()
    }

    fn part(from: u64) -> Vec<u8> {
        let body = &FILE[from as usize..];
        let head = format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{}/{}\r\n\r\n", body.len(), FILE.len() - 1, FILE.len());
        [head.into_bytes(), body.to_vec()].concat()
    }

    /// A first answer that breaks off after 10 bytes (it promised all), then the rest by `Range`: the file comes whole,
    /// and the second request asked from byte 10.
    #[test]
    fn carries_on_where_it_broke() {
        let (url, count) = serve(|n, start| match n {
            0 => [format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", FILE.len()).into_bytes(), FILE[..10].to_vec()].concat(),
            _ => part(start.unwrap_or(0)),
        });
        let root = crate::testkit::temp("dl-resume");
        let p = root.join("x.part");
        assert_eq!(file_in(&url, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), FILE);
        assert_eq!(count.load(Ordering::SeqCst), 2);
        let _ = fs::remove_dir_all(&root);
    }

    /// A server that ignores the range sends the whole file again: it is written from the start, not after the piece.
    #[test]
    fn a_server_without_ranges_starts_over() {
        let (url, _) = serve(|_, _| whole(FILE));
        let root = crate::testkit::temp("dl-norange");
        let p = root.join("x.part");
        fs::write(&p, &FILE[..7]).unwrap();
        assert_eq!(file_in(&url, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), FILE);
        let _ = fs::remove_dir_all(&root);
    }

    /// A piece that is already the whole file (416 to its range) is checked, not downloaded again.
    #[test]
    fn a_whole_piece_is_not_fetched_again() {
        let (url, _) = serve(|_, _| b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\n\r\n".to_vec());
        let root = crate::testkit::temp("dl-whole");
        let p = root.join("x.part");
        fs::write(&p, FILE).unwrap();
        assert_eq!(file_in(&url, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false), Ok(()));
        let _ = fs::remove_dir_all(&root);
    }

    /// The kinds that are final are not tried again: a missing file is one request; a wrong file twice from the start.
    #[test]
    fn final_kinds() {
        let (url, count) = serve(|_, _| b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n".to_vec());
        let root = crate::testkit::temp("dl-final");
        let p = root.join("x.part");
        assert_eq!(file_in(&url, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false).map_err(|e| e.0), Err(Cut::Gone));
        assert_eq!(count.load(Ordering::SeqCst), 1);
        let (url, count) = serve(|_, _| whole(b"something else"));
        assert_eq!(file_in(&url, &p, &sha(FILE), &(), &tune(), &AtomicBool::new(false), false).map_err(|e| e.0), Err(Cut::Spoilt));
        assert_eq!(count.load(Ordering::SeqCst), 2);
        assert!(!p.exists(), "a spoilt file is not kept");
        let _ = fs::remove_dir_all(&root);
    }

    /// Nobody listening: no connection, told as such after the tries; «Остановить» ends the pauses at once.
    #[test]
    fn no_connection_and_stop() {
        let port = TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port(); // closed again here
        let url = format!("http://127.0.0.1:{port}/f.jar");
        struct Stop;
        impl Progress for Stop {
            fn stopped(&self) -> bool {
                true
            }
        }
        let root = crate::testkit::temp("dl-offline");
        let started = std::time::Instant::now();
        assert_eq!(file_in(&url, &root.join("x.part"), &sha(FILE), &Stop, &tune(), &AtomicBool::new(false), false).map_err(|e| e.0), Err(Cut::Stopped));
        assert!(started.elapsed() < Duration::from_secs(6), "Windows tries a closed port for ~2 s");
        assert!(!online(&url));
        let _ = fs::remove_dir_all(&root);
    }

    /// A file `n` bytes long, every byte its own.
    fn file_of(n: u32) -> Vec<u8> {
        (0..n).map(|i| (i * 7 % 251) as u8).collect()
    }

    /// A tune for the tests: the usual, but a start may stall for only 300 ms.
    fn tune() -> Tune {
        Tune::new(PROBE_EVERY, Duration::from_millis(300))
    }

    /// How a server of pieces behaves.
    struct Ways {
        gone: Option<u64>, // a piece with this byte in it is not there (404)
        carry: u64,        // an answer carries at most this much, then its connection ends...
        stall: u64,        // ...or, when more than this was asked, it stalls there instead
        late: Duration,    // how long before an answer begins
        more: bool,        // sends the rest of the file, whatever was asked
    }

    impl Default for Ways {
        fn default() -> Ways {
            Ways { gone: None, carry: u64::MAX, stall: u64::MAX, late: Duration::ZERO, more: false }
        }
    }

    /// What a server of pieces saw: how many connections, the most one answer carried, where the first one began.
    #[derive(Default)]
    struct Seen {
        connections: usize,
        most: u64,
        first: Option<u64>,
    }

    /// A server that answers `Range` as `ways` says, as networks that stall long downloads do. One request per
    /// connection, each connection on a thread of its own (a stalled one holds up no other).
    fn serve_parts(body: Vec<u8>, ways: Ways) -> (String, Arc<Mutex<Seen>>) {
        let server = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/f.jar", server.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Seen::default()));
        let (saw, body, ways) = (seen.clone(), Arc::new(body), Arc::new(ways));
        std::thread::spawn(move || {
            for s in server.incoming() {
                let Ok(mut s) = s else { break };
                let (saw, body, ways) = (saw.clone(), body.clone(), ways.clone());
                std::thread::spawn(move || {
                    let mut req = [0u8; 2048];
                    let n = s.read(&mut req).unwrap_or(0);
                    let req = String::from_utf8_lossy(&req[..n]).to_lowercase();
                    let range = req.split("range: bytes=").nth(1).and_then(|r| r.split_whitespace().next()).and_then(|r| r.split_once('-'));
                    let (from, to) = range.and_then(|(a, b)| Some((a.parse::<u64>().ok()?, b.parse::<u64>().ok()?))).unwrap_or((0, u64::MAX));
                    let last = body.len() as u64 - 1;
                    let to = if ways.more { last } else { to.min(last) };
                    std::thread::sleep(ways.late);
                    if ways.gone.is_some_and(|g| (from..=to).contains(&g)) {
                        let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                        return;
                    }
                    let piece = &body[from as usize..=to as usize];
                    let sent = (piece.len() as u64).min(ways.carry);
                    {
                        let mut w = saw.lock().unwrap();
                        w.connections += 1;
                        w.most = w.most.max(sent);
                        w.first.get_or_insert(from);
                    }
                    let head = format!("HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nContent-Range: bytes {from}-{to}/{}\r\n\r\n", piece.len(), body.len());
                    let _ = s.write_all(head.as_bytes());
                    let _ = s.write_all(&piece[..sent as usize]);
                    if sent < piece.len() as u64 && piece.len() as u64 > ways.stall {
                        std::thread::sleep(Duration::from_secs(3)); // and nothing more
                    }
                });
            }
        });
        (url, seen)
    }

    /// Where one connection carries 20 000 bytes, the pieces find that out and keep a little under it; the file comes.
    #[test]
    fn in_parts_learns_what_a_connection_carries() {
        let body = file_of(200_000);
        let (url, seen) = serve_parts(body.clone(), Ways { carry: 20_000, ..Ways::default() });
        let root = crate::testkit::temp("dl-parts-learn");
        let p = root.join("x.part");
        let tune = tune();
        assert_eq!(file_in(&url, &p, &sha(&body), &(), &tune, &AtomicBool::new(true), false), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), body);
        assert_eq!(tune.ceiling.load(Ordering::Relaxed), 20_000);
        assert_eq!(tune.ask(), below(20_000));
        assert!(seen.lock().unwrap().most <= 20_000);
        let _ = fs::remove_dir_all(&root);
    }

    /// Where nothing stalls, the pieces grow: a 2 MB file in a few dozen connections, not in 8 KB ones.
    #[test]
    fn in_parts_grows_where_nothing_stalls() {
        let body = file_of(2_000_000);
        let (url, seen) = serve_parts(body.clone(), Ways::default());
        let root = crate::testkit::temp("dl-parts-grow");
        let p = root.join("x.part");
        let tune = tune();
        assert_eq!(file_in(&url, &p, &sha(&body), &(), &tune, &AtomicBool::new(true), false), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), body);
        let w = seen.lock().unwrap();
        assert!(w.connections < 60, "{}", w.connections);
        assert!(tune.ask() > PART);
        drop(w);
        let _ = fs::remove_dir_all(&root);
    }

    /// A piece that is not there ends the try; what came before it in one run stays, and the next try carries on from
    /// there.
    #[test]
    fn in_parts_keeps_the_unbroken_start() {
        let body = file_of(200_000);
        let (url, _) = serve_parts(body.clone(), Ways { gone: Some(100_000), ..Ways::default() });
        let root = crate::testkit::temp("dl-parts-gap");
        let p = root.join("x.part");
        let tune = tune();
        let kept = match file_in(&url, &p, &sha(&body), &(), &tune, &AtomicBool::new(true), false) {
            Err((Cut::Gone, kept)) => kept,
            other => panic!("{other:?}"),
        };
        assert!(kept > 0 && kept <= 100_000, "{kept}");
        assert_eq!(fs::read(&p).unwrap(), body[..kept as usize]);
        let (url, seen) = serve_parts(body.clone(), Ways::default());
        assert_eq!(file_in(&url, &p, &sha(&body), &(), &tune, &AtomicBool::new(true), false), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), body);
        assert_eq!(seen.lock().unwrap().first, Some(kept));
        let _ = fs::remove_dir_all(&root);
    }

    /// A server that sends more than a piece asked for: only the piece is taken, and the progress never passes the file.
    #[test]
    fn in_parts_a_bigger_answer_is_cut_to_the_piece() {
        struct Most(AtomicU64);
        impl Progress for Most {
            fn got(&self, bytes: u64) {
                self.0.fetch_max(bytes, Ordering::Relaxed);
            }
        }
        let body = file_of(200_000);
        let (url, _) = serve_parts(body.clone(), Ways { more: true, ..Ways::default() });
        let root = crate::testkit::temp("dl-parts-more");
        let p = root.join("x.part");
        let most = Most(AtomicU64::new(0));
        assert_eq!(file_in(&url, &p, &sha(&body), &most, &tune(), &AtomicBool::new(true), false), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), body);
        assert!(most.0.load(Ordering::Relaxed) <= body.len() as u64);
        let _ = fs::remove_dir_all(&root);
    }

    /// The usual way, where a file's start stalls once the answer began: after the second such stall the mode switches
    /// itself on, and the file comes in pieces.
    #[test]
    fn the_mode_switches_itself_on() {
        let body = file_of(200_000);
        let (url, seen) = serve_parts(body.clone(), Ways { carry: 5_000, stall: 60_000, ..Ways::default() });
        let root = crate::testkit::temp("dl-parts-auto");
        let p = root.join("x.part");
        let (tune, on) = (tune(), AtomicBool::new(false));
        assert_eq!(file_in(&url, &p, &sha(&body), &(), &tune, &on, true), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), body);
        assert!(on.load(Ordering::Relaxed));
        assert_eq!(tune.early.load(Ordering::Relaxed), EARLY_STALLS);
        assert_eq!(tune.pace(), Pace::Small);
        assert!(seen.lock().unwrap().connections > 2);
        let _ = fs::remove_dir_all(&root);
    }

    /// An answer that is slow to begin is no stall: its start waits as long as ever, and the mode stays off.
    #[test]
    fn a_slow_answer_is_not_a_stall() {
        let body = file_of(200_000);
        let (url, _) = serve_parts(body.clone(), Ways { late: Duration::from_millis(700), ..Ways::default() });
        let root = crate::testkit::temp("dl-parts-slow");
        let p = root.join("x.part");
        let (tune, on) = (tune(), AtomicBool::new(false));
        assert_eq!(file_in(&url, &p, &sha(&body), &(), &tune, &on, true), Ok(()));
        assert_eq!(fs::read(&p).unwrap(), body);
        assert!(!on.load(Ordering::Relaxed));
        assert_eq!(tune.early.load(Ordering::Relaxed), 0);
        let _ = fs::remove_dir_all(&root);
    }

    /// And off again where nothing stalls for a while (here at once): pieces grew big, the usual way is as good.
    #[test]
    fn the_mode_switches_itself_off() {
        let body = file_of(2_000_000);
        let (url, _) = serve_parts(body.clone(), Ways::default());
        let root = crate::testkit::temp("dl-parts-off");
        let p = root.join("x.part");
        let (tune, on) = (Tune::new(0, Duration::from_millis(300)), AtomicBool::new(true));
        assert_eq!(file_in(&url, &p, &sha(&body), &(), &tune, &on, true), Ok(()));
        assert!(!on.load(Ordering::Relaxed));
        let _ = fs::remove_dir_all(&root);
    }

    /// The tuning itself: a stall sets the size a little under what came; after a while pieces try past it again; a
    /// connection that did not open means fewer at once, and no more for a while; one stalled start is not enough.
    #[test]
    fn tune_follows_the_network() {
        let t = Tune::new(0, HEAD_WAIT); // tries past the ceiling at once
        t.stalled(10_000);
        assert_eq!(t.ask(), 8_500);
        for _ in 0..GROW_AFTER {
            t.came();
        }
        assert_eq!((t.ask(), t.ceiling.load(Ordering::Relaxed)), (17_000, 0), "tried past it");
        t.stalled(100);
        assert_eq!(t.ask(), 8_500, "brought next to nothing: halved");
        let t = Tune::new(PROBE_EVERY, HEAD_WAIT);
        t.stalled(10_000);
        for _ in 0..GROW_AFTER * 8 {
            t.came();
        }
        assert_eq!(t.ask(), 8_500, "stays under the ceiling until it is time to try");
        assert_eq!(t.at_once(), AT_ONCE + 1);
        t.refused();
        assert_eq!(t.at_once(), AT_ONCE);
        t.refused();
        t.refused();
        assert_eq!(t.at_once(), LEAST);
        for _ in 0..GROW_AFTER * 8 {
            t.came();
        }
        assert_eq!(t.at_once(), LEAST, "calm for a while");
        assert_eq!(t.pace(), Pace::Few);
        let t = Tune::new(PROBE_EVERY, HEAD_WAIT);
        assert_eq!(t.pace(), Pace::Finding);
        assert!(!t.early(), "one stalled start is a bad moment");
        assert!(t.early());
        t.stalled(20_000);
        assert_eq!(t.pace(), Pace::Small);
        let t = Tune::new(PROBE_EVERY, HEAD_WAIT);
        for _ in 0..GROW_AFTER * 6 {
            t.came();
        }
        assert_eq!(t.pace(), Pace::Usual);
    }

    /// A picture comes in pieces too; one bigger than allowed does not.
    #[test]
    fn a_picture_in_parts() {
        let body = file_of(50_000);
        let (url, _) = serve_parts(body.clone(), Ways { carry: 20_000, ..Ways::default() });
        assert_eq!(bytes_in(&url, 1 << 20, &tune()), Ok(body));
        assert!(bytes_in(&url, 1000, &tune()).is_err());
        assert_eq!(span("bytes 0-8191/2453884"), Some((0, 8191, 2_453_884)));
        assert_eq!(unbroken(10, &mut [(30, 40), (10, 20), (20, 30), (50, 60)]), 40);
    }
}
