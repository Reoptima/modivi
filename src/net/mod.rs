//! The internet: the one connection setup for everything Modivi asks (Modrinth, GitHub, pictures), why an
//! answer did not come, and what the mods' authors know about a crash (GitHub). Modrinth itself is `modrinth.rs`, the
//! mod loaders' own servers `loaders.rs`, Modivi's own new version `update.rs`.

pub mod download;
pub mod loaders;
pub mod modrinth;
pub(crate) mod peeks;
pub mod update;
pub mod update_view;

use serde_json::Value;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// How the program introduces itself: Modrinth asks every app for its name, version and where it lives.
const USER_AGENT: &str = if env!("CARGO_PKG_REPOSITORY").is_empty() {
    concat!("modivi/", env!("CARGO_PKG_VERSION"))
} else {
    concat!("modivi/", env!("CARGO_PKG_VERSION"), " (+", env!("CARGO_PKG_REPOSITORY"), ")")
};

/// How long one read from the network may wait. A connection that went quiet (Wi-Fi gone, the laptop asleep)
/// then ends with an error instead of keeping Modivi busy for ever. It is each read, not the whole answer, so a
/// big file still comes.
const READ_WAIT: Duration = Duration::from_secs(30);

/// The one connection setup for everything Modivi asks the internet: Modrinth, GitHub, pictures.
pub(crate) static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| agent(READ_WAIT, true));

/// «Загрузка по частям» (`download::pieces`): files come in small pieces, each on a connection of its own, and Modrinth
/// is asked in small answers. It turns itself on where answers stall at their very start (`switch_on`), and off again
/// when pieces have come as big as an ordinary download's for a while (`download::settle`). `AUTO` is the setting
/// (`prefs::PARTS`, on unless the player turns it off; off here until `main` reads it, so tests never switch it on);
/// `PARTS`, whether it is on now.
static AUTO: AtomicBool = AtomicBool::new(false);
pub(crate) static PARTS: AtomicBool = AtomicBool::new(false);

/// How long one read may wait in that mode: a stalled piece is soon asked again, smaller.
const PART_WAIT: Duration = Duration::from_secs(4);

/// The setup for that mode: a new connection for every request, none kept for the next one.
static FRESH: LazyLock<ureq::Agent> = LazyLock::new(|| agent(PART_WAIT, false));

pub fn parts() -> bool {
    PARTS.load(Ordering::Relaxed)
}

pub fn auto() -> bool {
    AUTO.load(Ordering::Relaxed)
}

/// The setting; off, the mode is off too.
pub fn set_auto(on: bool) {
    AUTO.store(on, Ordering::Relaxed);
    if !on {
        PARTS.store(false, Ordering::Relaxed);
    }
}

/// An answer stalled at its start: the mode on, if the setting lets it. True when it was off until now.
pub(crate) fn switch_on() -> bool {
    auto() && !PARTS.swap(true, Ordering::Relaxed)
}

/// Whether reading an answer ran out of time (it began, then nothing came), not that it broke off.
pub(crate) fn timed_out(e: &std::io::Error) -> bool {
    matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock)
        || e.get_ref().and_then(|e| e.downcast_ref::<ureq::Error>()).is_some_and(|e| matches!(e, ureq::Error::Timeout(_)))
}

/// A request to an API: in «Загрузка по частям» it goes on a connection of its own (`web`), but waits for each read as
/// long as ever, since an API may think before it answers.
pub(crate) fn for_api<B>(request: ureq::RequestBuilder<B>) -> ureq::RequestBuilder<B> {
    if parts() { request.config().timeout_per_read(Some(READ_WAIT)).build() } else { request }
}

/// The most an API's answer may be.
const JSON_MOST: usize = 10 << 20;

/// An API's JSON answer to `ask` (one request). An answer whose body stalls is asked once more; by then in «Загрузка по
/// частям», if answers have stalled at their start often enough (`download::early_stall`).
pub(crate) fn json(ask: &dyn Fn() -> Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Value, String> {
    use std::io::Read;
    let mut again = true;
    loop {
        let mut resp = ask().map_err(|e| told(&e))?;
        let mut body = resp.body_mut().as_reader();
        let (mut bytes, mut buf) = (Vec::new(), vec![0u8; 16 << 10]);
        let read = loop {
            match body.read(&mut buf) {
                Ok(0) => break Ok(()),
                Ok(k) if bytes.len() + k <= JSON_MOST => bytes.extend_from_slice(&buf[..k]),
                Ok(_) => break Err(std::io::Error::other(t!("net-failed"))),
                Err(e) => break Err(e),
            }
        };
        match read {
            Ok(()) => {
                download::settle();
                return serde_json::from_slice(&bytes).map_err(|e| format!("{NOT_JSON}{e}"));
            }
            Err(e) if again && timed_out(&e) => {
                again = false;
                if (bytes.len() as u64) < download::EARLY {
                    download::early_stall();
                }
            }
            Err(e) => return Err(came_apart(e)),
        }
    }
}

/// How an answer that broke off while it came is told: in ureq's words ("io: …", "timeout: …"), as a request that
/// failed is, so `say` tells it from a failure of this computer's disk.
pub(crate) fn came_apart(e: std::io::Error) -> String {
    match e.get_ref().and_then(|i| i.downcast_ref::<ureq::Error>()) {
        Some(u) => u.to_string(),
        None => ureq::Error::Io(e).to_string(),
    }
}

/// ureq's word before an answer that was no JSON (its `Error::Json`); `json` writes a parse failure so too.
const NOT_JSON: &str = "json: ";

/// The setup for Modrinth and its files: `FRESH` in «Загрузка по частям», else the usual one.
pub(crate) fn web() -> &'static ureq::Agent {
    if parts() { &FRESH } else { &AGENT }
}

fn agent(read: Duration, keep: bool) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    // The system's own TLS (SChannel on Windows): no extra crypto code, and no C compiler to build it.
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    let config = ureq::Agent::config_builder()
        .tls_config(tls)
        .user_agent(USER_AGENT)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(read));
    let config = if keep { config } else { config.max_idle_connections(0).max_idle_connections_per_host(0) };
    #[cfg(test)]
    return ureq::Agent::with_parts(config.build(), ureq::unversioned::transport::DefaultConnector::default(), crate::testkit::NoNet::default());
    #[cfg(not(test))]
    config.build().into()
}

/// Why Modrinth gave no answer, as the window tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silence {
    Net,    // no connection, or it broke off: the internet, or a network that cuts Modrinth off without a word
    Down,   // Modrinth answered with a failure of its own (5xx)
    Closed, // refused: this network or country is not let in (403, 451)
    Busy,   // too many questions from this address in a minute (429)
    Old,    // this version of Modrinth's API is switched off for good (410): a newer Modivi asks the new one
    Clock,  // the site's certificate is not good on the date this computer shows: its clock is wrong
    Swapped, // the certificate is not one this computer trusts: something on the way answers in the site's place
}

/// A failed request as text: ureq's words. Why a site is not trusted macOS says only in the player's language, so its
/// code goes after that, as std writes one after the words of any system (`distrust` reads it).
pub(crate) fn told(e: &ureq::Error) -> String {
    if cfg!(target_os = "macos") && let ureq::Error::NativeTls(tls) = e {
        let all = format!("{tls:?}"); // "Error { code: -67818, message: … }"
        if let Some(code) = all.split_once("code: ").map(|(_, c)| c.split(|c: char| c != '-' && !c.is_ascii_digit()).next().unwrap_or_default()) {
            return format!("{e} (os error {code})");
        }
    }
    e.to_string()
}

/// Whether a site was not trusted, and why, from the failure's text. By the systems' codes, the same in every language:
/// Windows (`winerror.h`) and macOS (`SecBase.h`, `SecureTransport.h`) name one; OpenSSL on Linux has only words, never
/// translated.
fn distrust(error: &str) -> Option<Silence> {
    let error = error.strip_prefix("native-tls: ")?;
    let code: Option<i32> = error.rsplit_once("(os error ").and_then(|(_, c)| c.split(')').next()?.parse().ok());
    if let Some(code) = code {
        return match (code as u32, code) {
            // CERT_E_EXPIRED (not yet good, too), CERT_E_VALIDITYPERIODNESTING, SEC_E_CERT_EXPIRED.
            (0x800B_0101 | 0x800B_0102 | 0x8009_0328, _) => Some(Silence::Clock),
            // CERT_E_UNTRUSTEDROOT, _CHAINING, _CN_NO_MATCH, _UNTRUSTEDCA, TRUST_E_CERT_SIGNATURE, SEC_E_UNTRUSTED_ROOT, _WRONG_PRINCIPAL.
            (0x800B_0109 | 0x800B_010A | 0x800B_010F | 0x800B_0112 | 0x8009_6004 | 0x8009_0325 | 0x8009_0322, _) => Some(Silence::Swapped),
            // errSecCertificateExpired, errSecCertificateNotValidYet, errSSLCertExpired, errSSLCertNotYetValid.
            (_, -67818 | -67819 | -9814 | -9815) => Some(Silence::Clock),
            // errSecNotTrusted, errSecHostNameMismatch, errSSLXCertChainInvalid, errSSLUnknownRootCert, errSSLNoRootCert.
            (_, -67843 | -67602 | -9807 | -9812 | -9813) => Some(Silence::Swapped),
            _ => None,
        };
    }
    let says = |words: &[&str]| words.iter().any(|w| error.contains(w));
    if says(&["certificate has expired", "certificate is not yet valid"]) {
        Some(Silence::Clock)
    } else if says(&["self-signed certificate", "self signed certificate", "unable to get local issuer certificate", "unable to get issuer certificate", "unable to verify the first certificate", "hostname mismatch"]) {
        Some(Silence::Swapped)
    } else {
        None
    }
}

/// The kind of a failure from its text: ureq writes a refusal as "http status: 403".
pub fn silence(error: &str) -> Silence {
    match error.strip_prefix("http status: ").and_then(|c| c.trim().parse::<u16>().ok()) {
        Some(410) => Silence::Old,
        Some(403 | 451) => Silence::Closed,
        Some(429) => Silence::Busy,
        Some(500..=599) => Silence::Down,
        _ => distrust(error).unwrap_or(Silence::Net),
    }
}

/// The site said it has no such thing (404): a project taken down, or never there.
pub fn gone(error: &str) -> bool {
    error.strip_prefix("http status: ").and_then(|c| c.trim().parse::<u16>().ok()) == Some(404)
}

/// Why a request to `site` (Modrinth, GitHub, Fabric) failed, in the window's words, a small letter first: it goes after
/// "Не получилось: ". What is no network failure is a failure of a file or the disk on this computer, which is no
/// "нет связи": said by `fault` (no room, a file held by another program, a pack's broken list), else Modivi's own
/// words or the system's, as they came.
pub fn say(error: &str, site: &str) -> String {
    match error.strip_prefix("http status: ").and_then(|c| c.trim().parse::<u16>().ok()) {
        Some(410) => t!("net-say-old", site = site),
        Some(403 | 451) => t!("net-say-closed", site = site),
        Some(429) => t!("net-say-busy", site = site),
        Some(404) => t!("net-say-gone", site = site),
        Some(500..=599) => t!("net-say-down", site = site),
        Some(_) => t!("net-say-odd", site = site),
        None if error.starts_with(NOT_JSON) => t!("net-say-odd", site = site),
        None if from_the_net(error) => match distrust(error) {
            Some(Silence::Clock) => {
                // The computer's own date is named: the player sees at once whether it is right.
                let now = crate::time::now();
                let [year, month, day, ..] = crate::time::civil(now as i64 + crate::os::local_offset(now));
                t!("net-say-clock", site = site, year = year.to_string(), month = format!("{month:02}"), day = format!("{day:02}"))
            }
            Some(_) => t!("net-say-swapped", site = site),
            None => t!("net-say-net", site = site),
        },
        None => crate::fault::told(error),
    }
}

/// Whether a failure is ureq's, of a request that got no answer: its `Display` starts with one of these words. A file's
/// or the disk's failure is a bare system message ("… (os error 112)").
fn from_the_net(error: &str) -> bool {
    const UREQ: [&str; 11] = ["io: ", "timeout: ", "host not found", "connection failed", "native-tls: ", "protocol: ", "http: ", "redirect failed", "too many redirects", "connect proxy failed", "body data reading stalled"];
    let low = error.to_lowercase();
    UREQ.iter().any(|w| low.starts_with(w))
}

pub(crate) fn get_url(url: &str) -> Result<Value, String> {
    #[cfg(test)]
    if let Some(made) = crate::testkit::answer(url, &Value::Null) {
        return made;
    }
    json(&|| for_api(web().get(url)).call())
}

/// Raw bytes of a file on the internet (pictures), at most `limit` bytes.
pub fn fetch_bytes(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    if parts() {
        let got = download::bytes_in_parts(url, limit);
        if got.is_ok() {
            download::settle();
        }
        return got;
    }
    AGENT.get(url).call().map_err(|e| e.to_string())?.body_mut().with_config().limit(limit).read_to_vec().map_err(|e| e.to_string())
}

/// Text as a URL query parameter.
pub(crate) fn enc(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// A JSON value as a URL query parameter.
pub(crate) fn q(v: Value) -> String {
    enc(&v.to_string())
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

// ---------- what the mods' authors know about a crash ----------

/// A report on a mod's GitHub issue page that looks like a crash.
#[derive(Clone, Debug)]
pub struct Known {
    pub mod_name: String,
    pub repo: String,
    pub number: u64,
    pub title: String,
    pub open: bool,
    pub fixed: bool, // closed as done, not "won't fix"
    pub url: String,
    pub updated: String,
    pub found: u8, // by how many of the searches: more is a closer match
}

/// Looks a crash up on the suspects' GitHub issue pages: the error's words and the mod's method from the
/// stack trace. GitHub needs no key for this, but allows only a few searches a minute: enough for the crash page.
/// Only those words and the page's name are sent, nothing about the player.
pub fn known_issues(l: &crate::game::crash::Lookup) -> Result<Vec<Known>, String> {
    let mut all: Vec<Known> = Vec::new();
    for (name, repo, searches) in &l.repos {
        for q in searches {
            let url = format!("https://api.github.com/search/issues?per_page=5&q={}", enc(&format!("{q} repo:{repo} is:issue")));
            let v: Value = match AGENT.get(&url).header("Accept", "application/vnd.github+json").call() {
                Ok(mut resp) => resp.body_mut().read_json().map_err(|e| e.to_string())?,
                Err(ureq::Error::StatusCode(403 | 429)) => return Err(t!("net-github-wait")),
                Err(e) => return Err(told(&e)),
            };
            for it in v["items"].as_array().into_iter().flatten() {
                let number = it["number"].as_u64().unwrap_or(0);
                match all.iter_mut().find(|k| k.number == number && &k.repo == repo) {
                    Some(k) => k.found += 1,
                    None => all.push(Known {
                        mod_name: name.clone(),
                        repo: repo.clone(),
                        number,
                        title: s(&it["title"]),
                        open: it["state"] == "open",
                        fixed: it["state_reason"] == "completed",
                        url: s(&it["html_url"]),
                        updated: s(&it["updated_at"]),
                        found: 1,
                    }),
                }
            }
        }
    }
    // Found by both searches first; then the open ones (a problem not fixed yet), then the freshest.
    all.sort_by(|a, b| b.found.cmp(&a.found).then(b.open.cmp(&a.open)).then(b.updated.cmp(&a.updated)));
    all.retain(|k| k.url.starts_with("https://github.com/"));
    // Only the closest: a report found by every search beats ones that merely share a few words.
    let best = all.first().map_or(0, |k| k.found);
    all.retain(|k| k.found == best);
    all.truncate(if best >= 2 { 3 } else { 2 });
    Ok(all)
}

/// `f` for every item of `list`, `n` at a time: each of `n` threads takes the next item when it is done with
/// one, so a slow item holds up no other. The answers come in the list's order.
pub fn each<T: Sync, R: Send>(list: &[T], n: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut got = Vec::new();
        loop {
            let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let Some(x) = list.get(i) else { return got };
            got.push((i, f(x)));
        }
    };
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..n.min(list.len())).map(|_| s.spawn(work)).collect();
        workers.into_iter().flat_map(|w| w.join().unwrap_or_default()).collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// The kind of a failure is read from ureq's own words for a refusal: this breaks if ureq writes them otherwise.
    #[test]
    fn failures_in_words() {
        crate::i18n::set("ru");
        let refused = "io: No connection could be made because the target machine actively refused it. (os error 10061)";
        assert_eq!(say(refused, "Modrinth"), t!("net-say-net", site = "Modrinth"));
        assert_eq!(say("http status: 503", "GitHub"), t!("net-say-down", site = "GitHub"));
        assert_eq!(say("http status: 403", "Modrinth"), t!("net-say-closed", site = "Modrinth"));
        assert_eq!(say("json: expected value at line 1 column 1", "Modrinth"), t!("net-say-odd", site = "Modrinth"));
        assert_eq!(say(&ureq::Error::Timeout(ureq::Timeout::Global).to_string(), "GitHub"), t!("net-say-net", site = "GitHub"));
        assert_eq!(say(&ureq::Error::HostNotFound.to_string(), "GitHub"), t!("net-say-net", site = "GitHub"));
        // An answer cut off while it came is told in ureq's words too.
        let cut = came_apart(std::io::Error::new(std::io::ErrorKind::ConnectionReset, "An existing connection was forcibly closed by the remote host. (os error 10054)"));
        assert_eq!(say(&cut, "Modrinth"), t!("net-say-net", site = "Modrinth"));
        // Modivi's own words stay as they are, and so does what is not known.
        for own in ["на Modrinth нет версии под Fabric 26.3", "expected value at line 1 column 1", "invalid Zip archive: Could not find EOCD"] {
            assert_eq!(say(own, "Modrinth"), own);
        }
        // A failure of this computer is no "нет связи": the disk full, a file held, a pack's broken list, in words.
        let os = |windows, unix| std::io::Error::from_raw_os_error(if cfg!(windows) { windows } else { unix }).to_string();
        assert_eq!(say(&os(112, 28), "GitHub"), t!("fault-full"));
        assert_eq!(say(&os(32, 26), "Modrinth"), t!("fault-held"));
        assert_eq!(say(&crate::fault::broken("invalid Zip archive: Could not find EOCD"), "Modrinth"), t!("fault-broken"));
    }

    /// Why a site was not trusted is told by the system's code, whatever its words are; anything else of the secure
    /// connection stays "no connection".
    #[test]
    fn a_wrong_clock_and_a_swapped_site() {
        crate::i18n::set("ru");
        let windows = |code: u32| format!("native-tls: Срок действия сертификата истек или еще не наступил. (os error {})", code as i32);
        let openssl = |why: &str| format!("native-tls: error:0A000086:SSL routines:tls_post_process_server_certificate:certificate verify failed:../ssl/statem/statem_clnt.c:1889: ({why})");
        let [year, ..] = crate::time::civil(crate::time::now() as i64);
        for error in [windows(0x800B_0101), windows(0x8009_0328), "native-tls: Zertifikat ist abgelaufen (os error -67818)".into(), openssl("certificate is not yet valid")] {
            assert_eq!(silence(&error), Silence::Clock, "{error}");
            assert!(say(&error, "Modrinth").contains(&year.to_string()), "{error}: names the computer's date");
        }
        for error in [windows(0x800B_0109), windows(0x800B_010F), "native-tls: … (os error -67843)".into(), openssl("self-signed certificate in certificate chain"), openssl("hostname mismatch")] {
            assert_eq!(silence(&error), Silence::Swapped, "{error}");
            assert_eq!(say(&error, "Modrinth"), t!("net-say-swapped", site = "Modrinth"));
        }
        // SEC_E_ILLEGAL_MESSAGE: a broken handshake. And a code of a socket or a file is no certificate's.
        for error in [windows(0x8009_0326), "io: … (os error 10054)".into(), "native-tls: unexpected EOF".into()] {
            assert_eq!((silence(&error), say(&error, "Modrinth")), (Silence::Net, t!("net-say-net", site = "Modrinth")), "{error}");
        }
    }

    /// The same with real certificates, on this system: badssl.com keeps sites with spoilt ones for such tests. The
    /// certificates go on being checked: each of these fails.
    #[test]
    #[ignore = "asks badssl.com"]
    fn real_bad_certificates() {
        let ask = |host: &str| {
            let error = AGENT.get(format!("https://{host}.badssl.com/")).header("User-Agent", "certificate test").call().map(|_| ()).expect_err("must not be let through");
            told(&error)
        };
        std::thread::scope(|s| {
            for (host, kind) in [("expired", Silence::Clock), ("untrusted-root", Silence::Swapped), ("self-signed", Silence::Swapped), ("wrong.host", Silence::Swapped)] {
                s.spawn(move || {
                    // That site is slow at times, or breaks off: no certificate's fault.
                    let error = (0..4).map(|_| ask(host)).find(|e| !e.starts_with("timeout: ") && !e.starts_with("io: ")).expect("it did not answer");
                    println!("{host}: {error}");
                    assert_eq!(silence(&error), kind, "{host}: {error}");
                });
            }
        });
    }

    #[test]
    fn kinds_of_silence() {
        let of = |code| silence(&ureq::Error::StatusCode(code).to_string());
        assert_eq!([of(410), of(403), of(451), of(429), of(502), of(530)], [Silence::Old, Silence::Closed, Silence::Closed, Silence::Busy, Silence::Down, Silence::Down]);
        assert_eq!(silence(&ureq::Error::ConnectionFailed.to_string()), Silence::Net);
        assert_eq!(silence("dns failed"), Silence::Net);
    }

    /// Running out of time while reading is told apart from a connection that broke off.
    #[test]
    fn a_stall_is_not_a_break() {
        assert!(timed_out(&std::io::Error::other(ureq::Error::Timeout(ureq::Timeout::RecvBody))));
        assert!(timed_out(&std::io::Error::other(ureq::Error::Timeout(ureq::Timeout::PerRead))));
        assert!(timed_out(&std::io::Error::from(std::io::ErrorKind::TimedOut)));
        assert!(!timed_out(&std::io::Error::from(std::io::ErrorKind::UnexpectedEof)));
        assert!(!timed_out(&std::io::Error::other(ureq::Error::ConnectionFailed)));
    }

    /// A server that starts its answer and then goes quiet (the connection stays open) ends the read with an
    /// error after the wait, instead of holding Modivi busy for ever. The agent everyone uses waits `READ_WAIT`.
    #[test]
    fn a_quiet_server_ends() {
        assert_eq!(AGENT.config().timeout_per_read(), Some(READ_WAIT));
        let server = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let url = format!("http://{}/x", server.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut s, _) = server.accept().unwrap();
            let _ = s.read(&mut [0u8; 1024]);
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nabc");
            std::thread::sleep(Duration::from_secs(20)); // and nothing more
        });
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let got = agent(Duration::from_millis(300), true).get(&url).call().map_err(|e| e.to_string()).and_then(|mut r| r.body_mut().read_to_vec().map_err(|e| e.to_string()));
            let _ = tx.send(got);
        });
        let got = rx.recv_timeout(Duration::from_secs(10)).expect("still waiting");
        assert!(got.is_err(), "{got:?}");
    }

    /// The Iris crash of 1 November: its glint-texture report on Iris's issue page is found.
    #[test]
    #[ignore]
    fn finds_a_known_crash() {
        let l = crate::game::crash::Lookup {
            key: String::new(),
            page: String::new(),
            repos: vec![("Iris".into(), "IrisShaders/Iris".into(), vec!["getGlintSamplerFor".into(), "Close the existing render pass before performing additional".into()])],
        };
        let found = known_issues(&l).unwrap();
        assert_eq!(found.iter().map(|k| (k.number, k.found)).collect::<Vec<_>>(), [(3390, 2)], "{found:#?}");
    }
}
