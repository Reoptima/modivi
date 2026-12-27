//! Will a server let you in, a friend's or any other? The game keeps the servers added under «Сетевая игра» in
//! `servers.dat`; one more can be typed in by its address.
//! Modivi asks each of them what the game's own server list asks (the "server list ping"): which game version it
//! runs, how many play, and, for Forge, which mods it has. That is held against this game. Only the servers in
//! that list and the address typed in are asked, and only while the window that shows them is open.
//!
//! The question goes as the game sends it: a handshake and a status request over TCP, each a packet framed by its
//! length as a VarInt; the answer is JSON. An address written without a port (or with the game's own, 25565) may lead
//! elsewhere through a DNS SRV record (`_minecraft._tcp.<name>`), and the game follows it. Rust's standard library cannot ask DNS for such
//! records, so Modivi asks it itself: on Windows through the system's own resolver (`DnsQuery_W`), elsewhere with
//! one small UDP question to the name server in `/etc/resolv.conf`. Without that, a server behind such a record
//! (Aternos and many hosts give out names like that) would look switched off, though the game gets in.

use crate::apply::Fix;
use crate::game::model::{Choice, Item, Kind, Profile, Report};
use crate::world::nbt::{self, Tag};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long one server may take to answer each step: the game itself gives up after a few seconds too.
const WAIT: Duration = Duration::from_secs(5);
/// How long the whole question may take, once connected: a server that sends its answer a byte now and then
/// must not keep a thread (and the spinner on its card) for ever.
const ALL: Duration = Duration::from_secs(12);
/// The port of every server whose address does not name one.
const PORT: u16 = 25565;
/// A status answer bigger than this is not one (a Forge list of a thousand mods is about 60 KB).
const ANSWER_LIMIT: usize = 2 << 20;
/// What Forge writes instead of a version for mods that only the server needs.
const SERVER_ONLY: &str = "OHNOES";
/// Mod ids of the game and the loaders themselves: not mods one could lack.
const NOT_MODS: &[&str] = &["minecraft", "forge", "neoforge", "fml", "mcp"];

/// A server from the game's list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Server {
    pub name: String,
    pub address: String, // as written in the game: "play.example.org", "192.168.1.5:25566"
}

/// The servers the game shows under «Сетевая игра». Those it keeps hidden (added for a quick play) are left out.
pub fn servers(root: &Path) -> Vec<Server> {
    std::fs::read(root.join("servers.dat")).map(|b| read_servers(&b)).unwrap_or_default()
}

/// `{ servers: [{ name: "Друг", ip: "play.example.org", icon: "…", hidden: 0b }, …] }`, as NBT without gzip. A file
/// cut short gives none.
fn read_servers(b: &[u8]) -> Vec<Server> {
    let Some(root) = nbt::read_some(b, |n| matches!(n, b"servers" | b"name" | b"ip" | b"hidden")) else { return Vec::new() };
    let text = |s: &Tag, key| s.get(key).and_then(Tag::text).map_or_else(String::new, |t| t.trim().to_string());
    let shown = root.get("servers").map_or(&[][..], Tag::items).iter().filter(|s| !matches!(s.get("hidden"), Some(Tag::Byte(h)) if *h != 0));
    // A name may have colour codes (a pack's list: "§aOur server"): the game paints them, here they are left out.
    shown.map(|s| Server { name: clean(&text(s, "name"), 200), address: text(s, "ip") }).filter(|s| !s.address.is_empty()).collect()
}

/// "name", "name:port", "[::1]:port": the host, and the port if one is written. None for an address the game itself
/// refuses (its `ServerAddress`, by Guava's `HostAndPort`): a port that is not a number up to 65535, no host, or
/// something after the brackets but a port. "name:" alone is the game's own port.
fn split_address(a: &str) -> Option<(String, Option<u16>)> {
    let a = a.trim();
    let port = |p: &str| -> Option<Option<u16>> {
        if p.is_empty() {
            return Some(None);
        }
        p.bytes().all(|b| b.is_ascii_digit()).then(|| p.parse().ok().map(Some))?
    };
    let (host, port) = if let Some((host, rest)) = a.strip_prefix('[').and_then(|r| r.split_once(']')) {
        (host, if rest.is_empty() { None } else { port(rest.strip_prefix(':')?)? })
    } else {
        match a.rsplit_once(':') {
            // More than one ':' without brackets: an IPv6 address alone.
            Some((host, p)) if !host.contains(':') => (host, port(p)?),
            _ => (a, None),
        }
    };
    (!host.is_empty()).then(|| (host.to_string(), port))
}

/// The network version of this game (`protocol_version` in the game's own `version.json`): a server with the same
/// number runs the same game version. None when the game's jar cannot be read.
pub fn protocol(root: &Path, p: &Profile) -> Option<i64> {
    let jar = p.game_jar(root);
    let mut zip = crate::game::jar::open_jar(&jar)?;
    crate::game::jar::json(&crate::game::jar::entry(&mut zip, "version.json")?)?["protocol_version"].as_i64()
}

/// What a server answered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub version: String, // the game version it names: "1.21.4", "Paper 1.21.4"
    pub protocol: i64,   // its network version; -1 if it does not say
    pub online: u64,
    pub max: u64,
    pub players: Vec<String>, // some of those playing, if it shows them
    pub motd: String,         // its line under the name in the game's list, without colour codes
    pub loader: Loader,
    pub mods: Option<Vec<(String, String)>>, // Forge's list: (mod id, version); None: the server does not say
    pub cut: bool,                           // the list was too long for the answer and is cut short
    pub ms: u32,                             // how long an answer takes
}

impl Status {
    /// Whether the name of its version holds game version `mc` ("Paper 26.3" does; a proxy's "Velocity 3.4.0", or
    /// "BungeeCord 1.8.x-1.21.x", does not).
    pub fn names(&self, mc: &str) -> bool {
        self.version.split([' ', '-', '/']).any(|w| w == mc)
    }

    /// Every place taken: it may well not let one more in.
    pub fn full(&self) -> bool {
        self.max > 0 && self.online >= self.max
    }
}

/// What a server says about its mods.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Loader {
    #[default]
    Plain, // says nothing: a plain server, Paper, Fabric, Quilt
    Forge,
    NeoForge,
}

/// Why a server did not answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trouble {
    NoName, // no such address
    Closed, // nobody takes the call there: switched off, or another port
    Silent, // something is there, but it does not answer as a Minecraft server does
}

/// Asks a server from the list what the game's server list asks. `protocol`: this game's network version; a
/// server for many versions answers for this one then, as it would to the game.
pub fn ask(address: &str, protocol: i64) -> Result<Status, Trouble> {
    // An address the game cannot join, it does not ask at all: nor is it asked here on another port.
    let (host, port) = split_address(address).ok_or(Trouble::NoName)?;
    let (to, to_port) = srv_name(&host, port).and_then(|name| srv(&name)).unwrap_or((host.clone(), port.unwrap_or(PORT)));
    let places: Vec<SocketAddr> = (to.as_str(), to_port).to_socket_addrs().map_err(|_| Trouble::NoName)?.collect();
    let start = Instant::now();
    let mut s = places.iter().find_map(|a| TcpStream::connect_timeout(a, WAIT).ok()).ok_or(if places.is_empty() { Trouble::NoName } else { Trouble::Closed })?;
    // The handshake names the address as written, as the game does: one computer may serve several names.
    talk(&mut s, &host, port.unwrap_or(PORT), protocol, start, Instant::now() + ALL)
}

/// The SRV record to ask for a server, as the game does: for the game's own port, written or not (its
/// `ServerRedirectHandler` looks whenever the port is 25565), and only for a name (an address has no records).
fn srv_name(host: &str, port: Option<u16>) -> Option<String> {
    let name = port.unwrap_or(PORT) == PORT && host.contains('.') && host.parse::<std::net::IpAddr>().is_err();
    name.then(|| format!("_minecraft._tcp.{host}"))
}

/// The question and its answer over `s`, all done by `until`.
fn talk(s: &mut TcpStream, host: &str, port: u16, protocol: i64, start: Instant, until: Instant) -> Result<Status, Trouble> {
    let _ = s.set_read_timeout(Some(WAIT));
    let _ = s.set_write_timeout(Some(WAIT));
    let _ = s.set_nodelay(true);
    let mut hello = Vec::new();
    varint(0x00, &mut hello); // handshake
    varint(protocol as i32, &mut hello);
    varint(host.len() as i32, &mut hello);
    hello.extend_from_slice(host.as_bytes());
    hello.extend_from_slice(&port.to_be_bytes());
    varint(1, &mut hello); // what for: the status
    let mut out = Vec::new();
    frame(&hello, &mut out);
    frame(&[0x00], &mut out); // the status request
    s.write_all(&out).map_err(|_| Trouble::Silent)?;
    let answer = read_packet(s, until)?;
    let at_answer = start.elapsed();
    let (id, used) = read_varint(&answer).ok_or(Trouble::Silent)?;
    let (len, more) = read_varint(&answer[used..]).ok_or(Trouble::Silent)?;
    let json = answer.get(used + more..used + more + len.max(0) as usize).filter(|_| id == 0).ok_or(Trouble::Silent)?;
    let j: Value = serde_json::from_slice(json).map_err(|_| Trouble::Silent)?;
    let mut st = status(&j);
    // How quick it is: a ping and its echo, as the game measures it. Some servers hang up first: then the answer's time.
    let ping = Instant::now();
    let mut p = Vec::new();
    frame(&[&[0x01u8][..], &[7u8; 8]].concat(), &mut p);
    let echo = s.write_all(&p).ok().and_then(|_| read_packet(s, until).ok()).is_some_and(|b| b.first() == Some(&0x01));
    st.ms = if echo { ping.elapsed() } else { at_answer }.as_millis().min(99_999) as u32;
    Ok(st)
}

/// A VarInt, the same as a picture's (`picture::write_varint`). The game's numbers are 32 bits: negative ones
/// take five bytes.
fn varint(v: i32, out: &mut Vec<u8>) {
    crate::share::picture::write_varint(v as u32 as usize, out);
}

/// A VarInt at the start of `b`, and how many bytes it took.
fn read_varint(b: &[u8]) -> Option<(i32, usize)> {
    crate::share::picture::read_varint(b).map(|(v, n)| (v as u32 as i32, n))
}

/// A packet: its length first.
fn frame(body: &[u8], out: &mut Vec<u8>) {
    varint(body.len() as i32, out);
    out.extend_from_slice(body);
}

/// Fills `buf`, but only until `until`: each read waits no longer than the time left.
fn read_by(s: &mut TcpStream, buf: &mut [u8], until: Instant) -> Result<(), Trouble> {
    let mut at = 0;
    while at < buf.len() {
        let left = until.checked_duration_since(Instant::now()).filter(|d| !d.is_zero()).ok_or(Trouble::Silent)?;
        s.set_read_timeout(Some(left.min(WAIT))).map_err(|_| Trouble::Silent)?;
        match s.read(&mut buf[at..]) {
            Ok(0) => return Err(Trouble::Silent),
            Ok(n) => at += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(Trouble::Silent),
        }
    }
    Ok(())
}

fn read_packet(s: &mut TcpStream, until: Instant) -> Result<Vec<u8>, Trouble> {
    let mut head = Vec::new();
    let len = loop {
        let mut byte = [0u8];
        read_by(s, &mut byte, until)?;
        head.push(byte[0]);
        if let Some((len, _)) = read_varint(&head) {
            break len;
        }
        if head.len() >= 5 {
            return Err(Trouble::Silent);
        }
    };
    let len = usize::try_from(len).ok().filter(|&l| l > 0 && l <= ANSWER_LIMIT).ok_or(Trouble::Silent)?;
    let mut body = vec![0u8; len];
    read_by(s, &mut body, until)?;
    Ok(body)
}

/// The status JSON, made safe to show: short words, no colour codes.
fn status(j: &Value) -> Status {
    let num = |v: &Value| v.as_u64().unwrap_or(0);
    let players = j["players"]["sample"].as_array().into_iter().flatten().filter_map(|p| p["name"].as_str()).map(|n| clean(n, 32)).filter(|n| !n.is_empty()).take(8).collect();
    let mut st = Status {
        version: clean(j["version"]["name"].as_str().unwrap_or(""), 60),
        protocol: j["version"]["protocol"].as_i64().unwrap_or(-1),
        online: num(&j["players"]["online"]),
        max: num(&j["players"]["max"]),
        players,
        motd: clean(&words(&j["description"]), 200),
        ..Default::default()
    };
    let f = &j["forgeData"];
    if f.is_object() {
        // Forge 1.13 and newer: the list as it is, or (1.18.2 and newer) packed into the string "d".
        let mut mods: Vec<(String, String)> = f["mods"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| Some((m["modId"].as_str()?.to_string(), m["modmarker"].as_str().unwrap_or("").to_string())))
            .collect();
        st.cut = f["truncated"].as_bool().unwrap_or(false);
        if let Some((cut, packed)) = f["d"].as_str().and_then(unpack).and_then(|b| packed_mods(&b)) {
            st.cut |= cut;
            mods.extend(packed);
        }
        st.loader = if mods.iter().any(|(id, _)| id == "neoforge") { Loader::NeoForge } else { Loader::Forge };
        st.mods = Some(mods);
    } else if j["modinfo"]["type"] == "FML" {
        // Forge for 1.7 to 1.12.
        let list = j["modinfo"]["modList"].as_array().into_iter().flatten();
        st.mods = Some(list.filter_map(|m| Some((m["modid"].as_str()?.to_string(), m["version"].as_str().unwrap_or("").to_string()))).collect());
        st.loader = Loader::Forge;
    } else if j["isModded"] == true {
        // NeoForge 1.20.2 and newer only says that it has mods; which ones it tells the game later, when it joins.
        st.loader = Loader::NeoForge;
    }
    st
}

/// The words of a chat text: a string, or `{ text, extra: […] }`.
fn words(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(words).collect(),
        Value::Object(o) => {
            let mut s = o.get("text").and_then(|t| t.as_str()).unwrap_or("").to_string();
            if let Some(extra) = o.get("extra") {
                s += &words(extra);
            }
            s
        }
        _ => String::new(),
    }
}

/// Without the game's colour codes (§a) and control letters, on one line, at most `max` letters. Small capitals
/// ("ᴍɪɴɪɢᴀᴍᴇꜱ", much liked in servers' lines) are written as capitals: the window's font has few of them.
fn clean(s: &str, max: usize) -> String {
    let mut out = String::new();
    let mut skip = false;
    for c in s.chars() {
        if skip {
            skip = false;
        } else if c == '§' {
            skip = true;
        } else if c == '\n' || c == '\t' {
            out.push(' ');
        } else if let Some(k) = SMALL_CAPS.iter().position(|&x| x == c) {
            out.push((b'A' + k as u8) as char);
        } else if !c.is_control() {
            out.push(c);
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    out.chars().take(max).collect()
}

/// The small capitals of A to Z, as servers write them (Q and X have none of their own: as they are).
const SMALL_CAPS: [char; 26] = ['ᴀ', 'ʙ', 'ᴄ', 'ᴅ', 'ᴇ', 'ꜰ', 'ɢ', 'ʜ', 'ɪ', 'ᴊ', 'ᴋ', 'ʟ', 'ᴍ', 'ɴ', 'ᴏ', 'ᴘ', 'Q', 'ʀ', 'ꜱ', 'ᴛ', 'ᴜ', 'ᴠ', 'ᴡ', 'X', 'ʏ', 'ᴢ'];

/// Forge's "d": bytes packed fifteen bits to a letter, its length in the first two letters.
fn unpack(s: &str) -> Option<Vec<u8>> {
    let mut letters = s.chars().map(|c| c as u32 & 0x7FFF);
    let size = letters.next()? as usize | (letters.next()? as usize) << 15;
    if size > ANSWER_LIMIT {
        return None;
    }
    let mut out = Vec::with_capacity(size);
    let (mut buf, mut bits) = (0u32, 0u32);
    for c in letters {
        while bits >= 8 {
            out.push(buf as u8);
            buf >>= 8;
            bits -= 8;
        }
        buf |= c << bits;
        bits += 15;
        if out.len() > size + 2 {
            return None;
        }
    }
    while out.len() < size && bits > 0 {
        out.push(buf as u8);
        buf >>= 8;
        bits = bits.saturating_sub(8);
    }
    (out.len() >= size).then(|| {
        out.truncate(size);
        out
    })
}

/// The mods in Forge's packed list: whether it was cut short, and (mod id, version). Their network channels are
/// stepped over.
fn packed_mods(b: &[u8]) -> Option<(bool, Vec<(String, String)>)> {
    let mut r = Bytes { b, at: 0 };
    let cut = r.take(1)?[0] != 0;
    let n = u16::from_be_bytes(r.take(2)?.try_into().ok()?);
    let mut mods = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let flag = r.var()? as u32;
        let id = r.text()?;
        let version = if flag & 1 != 0 { SERVER_ONLY.to_string() } else { r.text()? };
        for _ in 0..flag >> 1 {
            r.text()?; // the channel
            r.var()?; // its version
            r.take(1)?; // needed by the game
        }
        mods.push((id, version));
    }
    Some((cut, mods))
}

/// Reading Forge's packed list.
struct Bytes<'a> {
    b: &'a [u8],
    at: usize,
}

impl Bytes<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }

    fn var(&mut self) -> Option<i32> {
        let (v, used) = read_varint(self.b.get(self.at..)?)?;
        self.at += used;
        Some(v)
    }

    fn text(&mut self) -> Option<String> {
        let n = usize::try_from(self.var()?).ok()?;
        Some(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

// ---------- the SRV record ----------

/// Where a DNS SRV record points: (host, port). The one of the lowest priority, of those the heaviest.
#[cfg(windows)]
fn srv(name: &str) -> Option<(String, u16)> {
    best(crate::os::srv(name)?)
}

#[cfg(not(windows))]
fn srv(name: &str) -> Option<(String, u16)> {
    // The name servers the system uses; systemd-resolved and the like answer on 127.0.0.53.
    let conf = std::fs::read_to_string("/etc/resolv.conf").unwrap_or_default();
    let servers = conf.lines().filter_map(|l| l.trim().strip_prefix("nameserver")).filter_map(|a| a.trim().parse::<std::net::IpAddr>().ok());
    servers.take(3).find_map(|ip| srv_from(SocketAddr::new(ip, 53), name))
}

fn best(mut found: Vec<(u16, u16, String, u16)>) -> Option<(String, u16)> {
    found.retain(|(_, _, host, port)| !host.is_empty() && host != "." && *port > 0);
    found.sort_by_key(|(priority, weight, _, _)| (*priority, std::cmp::Reverse(*weight)));
    found.into_iter().next().map(|(_, _, host, port)| (host.trim_end_matches('.').to_string(), port))
}

/// Asks one name server over UDP for the SRV record of `name`.
#[cfg_attr(windows, allow(dead_code))] // Windows asks its own resolver; this is for the other systems (and tests)
fn srv_from(server: SocketAddr, name: &str) -> Option<(String, u16)> {
    let socket = std::net::UdpSocket::bind(if server.is_ipv4() { "0.0.0.0:0" } else { "[::]:0" }).ok()?;
    socket.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    let id = dns_id();
    let question = dns_question(id, name)?;
    socket.send_to(&question, server).ok()?;
    let mut buf = [0u8; 1500];
    let (n, from) = socket.recv_from(&mut buf).ok()?;
    (from == server).then(|| dns_answer(&buf[..n], id)).flatten()
}

/// A number for a DNS question that a stranger cannot guess easily: from the clock's nanoseconds and this
/// program, well mixed.
#[cfg_attr(windows, allow(dead_code))] // with `srv_from`: the other systems (and tests)
fn dns_id() -> u16 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos() as u64 ^ d.as_secs());
    ((t ^ (std::process::id() as u64) << 32).wrapping_mul(0x2545_F491_4F6C_DD1D) >> 48) as u16
}

/// A DNS question for the SRV record of `name`.
fn dns_question(id: u16, name: &str) -> Option<Vec<u8>> {
    let mut q = Vec::new();
    q.extend_from_slice(&id.to_be_bytes());
    q.extend_from_slice(&[0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]); // recursion, one question
    for label in name.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            return None;
        }
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    q.extend_from_slice(&[0, 0, 33, 0, 1]); // the root; type SRV, class IN
    Some(q)
}

/// The SRV records in a DNS answer to question `id`.
fn dns_answer(b: &[u8], id: u16) -> Option<(String, u16)> {
    let u16_at = |at: usize| b.get(at..at + 2).map(|x| u16::from_be_bytes([x[0], x[1]]));
    if u16_at(0)? != id || b.get(3)? & 0x0F != 0 {
        return None; // another question's answer, or an error
    }
    let (questions, answers) = (u16_at(4)?, u16_at(6)?);
    let mut at = 12;
    for _ in 0..questions {
        at = dns_name(b, at)?.1 + 4;
    }
    let mut found = Vec::new();
    for _ in 0..answers {
        let after = dns_name(b, at)?.1;
        let (kind, len) = (u16_at(after)?, u16_at(after + 8)? as usize);
        let data = after + 10;
        if kind == 33 && len >= 7 {
            let (target, _) = dns_name(b, data + 6)?;
            found.push((u16_at(data)?, u16_at(data + 2)?, target, u16_at(data + 4)?));
        }
        at = data + len;
    }
    best(found)
}

/// A name in a DNS message, following its pointers: the name, and where the bytes after it start.
fn dns_name(b: &[u8], mut at: usize) -> Option<(String, usize)> {
    let (mut name, mut end, mut jumps) = (String::new(), None, 0);
    loop {
        let len = *b.get(at)? as usize;
        if len == 0 {
            return Some((name, end.unwrap_or(at + 1)));
        }
        if len & 0xC0 == 0xC0 {
            jumps += 1;
            if jumps > 16 {
                return None; // a loop
            }
            end.get_or_insert(at + 2);
            at = ((len & 0x3F) << 8) | *b.get(at + 1)? as usize;
            continue;
        }
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(&String::from_utf8_lossy(b.get(at + 1..at + 1 + len)?));
        at += 1 + len;
    }
}

// ---------- the server's mods against this game's ----------

/// A mod the server has and this game does not load.
#[derive(Clone, Debug, PartialEq)]
pub struct Missing {
    pub id: String,
    pub name: String,        // the mod's own name, when a file of it is here; else its id
    pub version: String,     // the server's
    pub off: Option<PathBuf>, // a switched-off file of it here
}

/// A mod in another version here.
#[derive(Clone, Debug, PartialEq)]
pub struct Other {
    pub name: String,
    pub theirs: String,
    pub ours: String,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    pub missing: Vec<Missing>,
    pub other: Vec<Other>,
    pub same: usize,
}

/// The server's mods held against this game's switched-on ones. Forge compares versions letter by letter, so
/// only the very same version counts as the same.
pub fn compare(mods: &[(String, String)], r: &Report) -> Check {
    // Every mod id the files here bring, with its version: switched-on files first.
    let mut here: HashMap<String, (&Item, String)> = HashMap::new();
    for it in r.items.iter().filter(|it| it.kind == Kind::Mod && r.profile.accepts(it)) {
        let own = (!it.local.id.is_empty()).then(|| (it.local.id.clone(), it.local.version.clone()));
        for (id, version) in own.into_iter().chain(it.local.provides.iter().cloned()) {
            let slot = here.entry(id.to_lowercase()).or_insert((it, version.clone()));
            if it.enabled && !slot.0.enabled {
                *slot = (it, version);
            }
        }
    }
    let mut c = Check::default();
    for (id, theirs) in mods {
        let key = id.to_lowercase();
        if NOT_MODS.contains(&key.as_str()) || theirs.starts_with(SERVER_ONLY) {
            continue;
        }
        match here.get(&key) {
            Some((it, ours)) if it.enabled => {
                if theirs.is_empty() || theirs == "ANY" || ours == theirs {
                    c.same += 1;
                } else {
                    c.other.push(Other { name: it.name().to_string(), theirs: theirs.clone(), ours: ours.clone(), path: it.path.clone() });
                }
            }
            found => {
                let name = found.map_or(id.clone(), |(it, _)| it.name().to_string());
                c.missing.push(Missing { id: id.clone(), name, version: theirs.clone(), off: found.map(|(it, _)| it.path.clone()) });
            }
        }
    }
    c.missing.sort_by(|a, b| a.id.cmp(&b.id));
    c.other.sort_by(|a, b| a.name.cmp(&b.name));
    c
}

/// The game's last refusal by the server at `address` (as written in the game's list or typed), if its log has one.
pub fn refusal_for<'a>(list: &'a [crate::game::crash::Refusal], address: &str) -> Option<&'a crate::game::crash::Refusal> {
    let (host, port) = split_address(address)?;
    let (host, port) = (host.to_lowercase(), port.unwrap_or(PORT));
    list.iter().find(|r| r.host == host && r.port == port)
}

/// The mods of a refusal the game still lacks: the server's version of them is not known (the log does not say it).
pub fn lacking(r: &crate::game::crash::Refusal, report: &Report) -> Vec<Missing> {
    if report.profile.unconfirmed || report.profile.old_forge() || report.busy_mod().is_some() {
        return Vec::new();
    }
    let ids: Vec<(String, String)> = r.ids.iter().map(|id| (id.clone(), String::new())).collect();
    compare(&ids, report).missing
}

/// Does a version name on Modrinth ("mc1.20.1-0.5.1.f") hold the server's version ("0.5.1.f")?
fn same_version(modrinth: &str, server: &str) -> bool {
    modrinth == server || modrinth.split(['-', '+', ' ', '_']).any(|part| part == server || part.strip_prefix('v') == Some(server))
}

/// What to put in for the mods the server has and this game lacks: a switched-off file here is switched on; else
/// the server's very version from Modrinth, or, when Modrinth has not that one for this game, its newest (not
/// ticked: it may not be let in). Asks Modrinth: run it off the window's thread. Also returns the mods it did
/// not find.
pub fn plan_missing(missing: &[Missing], p: &Profile) -> Result<(Vec<Choice>, Vec<String>), String> {
    let (on, same, near, newest) = (ts!("common-group-off"), ts!("server-group-same"), ts!("server-group-near"), ts!("server-group-newest"));
    let mut choices = Vec::new();
    for m in missing {
        if let Some(path) = &m.off {
            choices.push(Choice { look: None, group: on, text: m.name.clone(), more: String::new(), fix: Fix::Toggle { kind: Kind::Mod, path: path.clone(), on: true }, on: true });
        }
    }
    let ids: Vec<String> = missing.iter().filter(|m| m.off.is_none()).map(|m| m.id.clone()).collect();
    let projects = crate::net::modrinth::try_resolve(&ids)?;
    // Each mod's versions for this game, six questions at a time.
    let lacking: Vec<&Missing> = missing.iter().filter(|m| m.off.is_none()).collect();
    let found = crate::net::each(&lacking, 6, |&m| {
        let versions = projects.get(&m.id).map(|(id, title)| crate::net::modrinth::versions_only(id, Kind::Mod, p).map(|v| (title.clone(), v))).transpose();
        (m, versions)
    });
    let mut not_found = Vec::new();
    for (m, versions) in found {
        let Some((title, list)) = versions?.filter(|(_, l)| !l.is_empty()) else {
            // On Modrinth, but not for this game: by its title there.
            not_found.push(projects.get(&m.id).map_or(&m.id, |(_, title)| title).clone());
            continue;
        };
        match list.iter().find(|v| same_version(&v.version, &m.version)) {
            Some(v) => choices.push(Choice { look: None, group: same, text: t!("server-get-line", name = &title, version = &v.version), more: String::new(), fix: Fix::Get { kind: Kind::Mod, new: v.clone() }, on: true }),
            // The server's version is not known (a refusal in the game's log): the newest for this game.
            None if m.version.is_empty() => {
                let v = &list[0];
                choices.push(Choice { look: None, group: newest, text: t!("server-get-line", name = &title, version = &v.version), more: String::new(), fix: Fix::Get { kind: Kind::Mod, new: v.clone() }, on: true });
            }
            None => {
                let v = &list[0];
                let text = t!("server-near-line", name = &title, theirs = &m.version, ours = &v.version);
                choices.push(Choice { look: None, group: near, text, more: String::new(), fix: Fix::Get { kind: Kind::Mod, new: v.clone() }, on: false });
            }
        }
    }
    let order = [on, same, newest, near];
    choices.sort_by_key(|c| (order.iter().position(|g| *g == c.group), c.text.to_lowercase()));
    Ok((choices, not_found))
}

// ---------- what it means for this game ----------

/// How a server's answer looks for this game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    In,       // the same version and, as far as the server says, the same mods
    Version,  // the same version; the server does not say which mods it has
    Maybe,    // it may well let you in, but something differs (a mod's version, the server is full)
    Out,      // another game version, mods missing, or another loader
    Gone,     // no answer
}

/// The verdict for an answer. `mine`: this game's network version, `mc` and `loader` its version and loader.
pub fn verdict(st: &Status, check: Option<&Check>, mine: Option<i64>, mc: &str, loader: &str) -> Verdict {
    if !same_game(st, mine, mc) {
        return Verdict::Out;
    }
    if !forge_loader(loader) && st.mods.as_deref().is_some_and(|m| real_mods(m) > 0) {
        return Verdict::Out; // Forge mods on the server, and this game cannot load them
    }
    if let Some(c) = check {
        if !c.missing.is_empty() {
            return Verdict::Out;
        }
        if !c.other.is_empty() {
            return Verdict::Maybe;
        }
    }
    if st.full() {
        return Verdict::Maybe;
    }
    if st.mods.is_some() { Verdict::In } else { Verdict::Version }
}

/// Is this game's loader one that can load Forge mods?
pub fn forge_loader(loader: &str) -> bool {
    matches!(loader, "forge" | "neoforge")
}

/// How many of a server's mods the game must have too: not the game and the loader, not those only for servers.
pub fn real_mods(mods: &[(String, String)]) -> usize {
    mods.iter().filter(|(id, v)| !NOT_MODS.contains(&id.to_lowercase().as_str()) && !v.starts_with(SERVER_ONLY)).count()
}

/// Does the server run this game's version? By the network version when both are known, else by the name.
pub fn same_game(st: &Status, mine: Option<i64>, mc: &str) -> bool {
    match mine {
        Some(p) if st.protocol >= 0 => st.protocol == p,
        _ => st.names(mc),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::{TcpListener, UdpSocket};

    /// A refusal belongs to the address it was joined by (the game's port when none is written), and of its mods only
    /// those still lacking count: a switched-off copy here is named with its file.
    #[test]
    fn a_refusal_and_what_still_lacks() {
        let list = vec![crate::game::crash::Refusal { host: "friends.example.org".into(), port: 25565, ids: vec!["create".into(), "sodium".into(), "waystones".into()] }];
        assert!(refusal_for(&list, "Friends.Example.org").is_some() && refusal_for(&list, "friends.example.org:25565").is_some());
        assert!(refusal_for(&list, "friends.example.org:25570").is_none() && refusal_for(&list, "other.org").is_none());
        let sodium = crate::testkit::item("mods/sodium.jar", crate::testkit::fabric("sodium", "0.6"));
        let mut create = crate::testkit::item("mods/create.jar.disabled", crate::testkit::fabric("create", "6.0"));
        create.enabled = false;
        let r = Report { items: vec![sodium, create], ..Default::default() };
        let lacks = lacking(&list[0], &r);
        let ids: Vec<(&str, bool)> = lacks.iter().map(|m| (m.id.as_str(), m.off.is_some())).collect();
        assert_eq!(ids, [("create", true), ("waystones", false)]);
    }

    use crate::world::nbt::write::{V, file};

    /// A servers.dat as the game writes it (no gzip): two servers, and a hidden one added for a quick play.
    fn servers_dat() -> Vec<u8> {
        let server = |name, ip, hidden| V::C(vec![("icon", V::S("iVBORw0KGgo=")), ("ip", V::S(ip)), ("name", V::S(name)), ("hidden", V::B(hidden)), ("acceptTextures", V::B(1))]);
        file(V::C(vec![("servers", V::List(10, vec![server("Сервер Пети", "play.example.org", 0), server("Дома", "192.168.1.5:25566", 0), server("quick", "hidden.example.org", 1)]))]))
    }

    #[test]
    fn reads_the_games_list() {
        let root = crate::testkit::temp("servers");
        assert!(servers(&root).is_empty(), "no file: no servers");
        std::fs::write(root.join("servers.dat"), servers_dat()).unwrap();
        let list = servers(&root);
        assert_eq!(list, [Server { name: "Сервер Пети".into(), address: "play.example.org".into() }, Server { name: "Дома".into(), address: "192.168.1.5:25566".into() }]);
        std::fs::write(root.join("servers.dat"), &servers_dat()[..60]).unwrap();
        assert!(servers(&root).is_empty(), "cut short: none, as the game shows none");
        // A pack's list with colours in a name: the game paints them, the window leaves them out.
        let painted = file(V::C(vec![("servers", V::List(10, vec![V::C(vec![("ip", V::S("mc.example.org")), ("name", V::S("§a§lНаш §6★ сервер"))])]))]));
        std::fs::write(root.join("servers.dat"), painted).unwrap();
        assert_eq!(servers(&root), [Server { name: "Наш ★ сервер".into(), address: "mc.example.org".into() }]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn addresses() {
        let split = split_address;
        assert_eq!(split("play.example.org"), Some(("play.example.org".into(), None)));
        assert_eq!(split(" 192.168.1.5:25566 "), Some(("192.168.1.5".into(), Some(25566))));
        assert_eq!(split("[::1]:25570"), Some(("::1".into(), Some(25570))));
        assert_eq!(split("[::1]"), Some(("::1".into(), None)));
        assert_eq!(split("::1"), Some(("::1".into(), None)));
        assert_eq!(split("host:"), Some(("host".into(), None)), "the game's own port");
        // What the game refuses to join: not asked on its port instead.
        for odd in ["host:abc", "host:99999", "host:+25565", ":25565", "", "[::1]x", "[::1]:x"] {
            assert_eq!(split(odd), None, "«{odd}»");
        }
        assert_eq!(ask("play.example.org:255650", 777), Err(Trouble::NoName), "a port mistyped");
    }

    /// The game follows a name's SRV record whenever the port is its own, written or not; never for another port or
    /// for an address.
    #[test]
    fn srv_asked_as_the_game_does() {
        let srv = |a: &str| {
            let (host, port) = split_address(a)?;
            srv_name(&host, port)
        };
        assert_eq!(srv("play.example.org").as_deref(), Some("_minecraft._tcp.play.example.org"));
        assert_eq!(srv("play.example.org:25565").as_deref(), Some("_minecraft._tcp.play.example.org"));
        assert_eq!(srv("play.example.org:25570"), None);
        assert_eq!(srv("192.168.1.5"), None);
        assert_eq!(srv("[::1]:25565"), None);
        assert_eq!(srv("localhost"), None);
    }

    #[test]
    fn varints() {
        for v in [0, 1, 127, 128, 255, 25565, 2_097_151, i32::MAX, -1, i32::MIN] {
            let mut b = Vec::new();
            varint(v, &mut b);
            assert_eq!(read_varint(&b), Some((v, b.len())), "{v}");
        }
        let mut b = Vec::new();
        varint(-1, &mut b);
        assert_eq!(b.len(), 5);
        assert_eq!(read_varint(&[0x80, 0x80]), None, "cut short");
    }

    /// Forge's packing of bytes into letters, the other way round (as `encodeOptimized` does it).
    fn pack(b: &[u8]) -> String {
        let mut out = vec![(b.len() & 0x7FFF) as u32, (b.len() >> 15 & 0x7FFF) as u32];
        let (mut buf, mut bits) = (0u32, 0u32);
        for &x in b {
            if bits >= 15 {
                out.push(buf & 0x7FFF);
                buf >>= 15;
                bits -= 15;
            }
            buf |= (x as u32) << bits;
            bits += 8;
        }
        if bits > 0 {
            out.push(buf & 0x7FFF);
        }
        out.into_iter().map(|c| char::from_u32(c).unwrap()).collect()
    }

    /// A Forge mod list as `ServerStatusPing.toBuf` writes it.
    fn forge_list(mods: &[(&str, Option<&str>, usize)]) -> Vec<u8> {
        let mut b = vec![0u8]; // not cut short
        b.extend((mods.len() as u16).to_be_bytes());
        let text = |b: &mut Vec<u8>, t: &str| {
            varint(t.len() as i32, b);
            b.extend(t.as_bytes());
        };
        for (id, version, channels) in mods {
            varint(((channels << 1) | version.is_none() as usize) as i32, &mut b);
            text(&mut b, id);
            if let Some(v) = version {
                text(&mut b, v);
            }
            for c in 0..*channels {
                text(&mut b, &format!("channel{c}"));
                varint(3, &mut b);
                b.push(1);
            }
        }
        varint(1, &mut b); // a channel of no mod
        text(&mut b, "fml:handshake");
        varint(1, &mut b);
        b.push(1);
        b
    }

    #[test]
    fn reads_forges_packed_list() {
        // Forge's packing loses the top bits of the very last byte (it writes 15 bits where up to 22 are left):
        // its list ends with a yes-or-no, whose lowest bit always comes through.
        for n in 1..40 {
            let bytes: Vec<u8> = (0..n).map(|k| (k * 37 + 11) as u8).collect();
            let back = unpack(&pack(&bytes)).unwrap();
            assert_eq!((back.len(), &back[..n - 1], back[n - 1] & 1), (n, &bytes[..n - 1], bytes[n - 1] & 1), "{n} bytes");
        }
        let list = forge_list(&[("forge", Some("47.3.0"), 1), ("create", Some("0.5.1.f"), 2), ("serverstuff", None, 0)]);
        let (cut, mods) = packed_mods(&unpack(&pack(&list)).unwrap()).unwrap();
        assert!(!cut);
        assert_eq!(mods, [("forge".into(), "47.3.0".into()), ("create".into(), "0.5.1.f".into()), ("serverstuff".into(), SERVER_ONLY.into())]);
        assert!(packed_mods(&list[..list.len() / 2]).is_none(), "cut short");
    }

    #[test]
    fn reads_answers() {
        let plain = serde_json::json!({
            "version": {"name": "Paper 1.21.4", "protocol": 769},
            "players": {"max": 20, "online": 2, "sample": [{"name": "Steve", "id": "x"}, {"name": "§aAlex"}]},
            "description": {"text": "§6Привет, ", "extra": [{"text": "друг"}, "!"]},
        });
        let st = status(&plain);
        assert_eq!((st.version.as_str(), st.protocol, st.online, st.max), ("Paper 1.21.4", 769, 2, 20));
        assert_eq!(st.players, ["Steve", "Alex"]);
        assert_eq!(st.motd, "Привет, друг!");
        assert_eq!((st.loader, st.mods.is_none()), (Loader::Plain, true));
        assert_eq!(clean("§6★ ᴍᴇɢᴀ ꜱᴇʀᴠᴇʀ §7▶ ʙᴇᴅᴡᴀʀꜱ", 200), "★ MEGA SERVER ▶ BEDWARS", "small capitals as capitals");

        let forge = serde_json::json!({"version": {"name": "1.20.1", "protocol": 763}, "players": {"max": 5, "online": 0}, "description": "x",
            "forgeData": {"channels": [], "mods": [], "truncated": false, "fmlNetworkVersion": 3, "d": pack(&forge_list(&[("forge", Some("47.3.0"), 0), ("jei", Some("15.2.0.27"), 1)]))}});
        let st = status(&forge);
        assert_eq!(st.loader, Loader::Forge);
        assert_eq!(st.mods, Some(vec![("forge".into(), "47.3.0".into()), ("jei".into(), "15.2.0.27".into())]));
        let old = serde_json::json!({"version": {"name": "1.12.2", "protocol": 340}, "modinfo": {"type": "FML", "modList": [{"modid": "minecraft", "version": "1.12.2"}, {"modid": "ic2", "version": "2.8"}]}});
        assert_eq!(status(&old).mods.unwrap().len(), 2);
        let neo = serde_json::json!({"version": {"name": "1.21.1", "protocol": 767}, "isModded": true});
        assert_eq!((status(&neo).loader, status(&neo).mods), (Loader::NeoForge, None));
    }

    fn jar(id: &str, version: &str, enabled: bool) -> Item {
        let local = crate::game::model::Local { id: id.into(), name: id.to_uppercase(), version: version.into(), provides: vec![(id.into(), version.into())], ..Default::default() };
        Item { enabled, ..crate::testkit::item(&format!("mods/{id}.jar"), local) }
    }

    #[test]
    fn holds_the_servers_mods_against_ours() {
        let r = Report { items: vec![jar("create", "0.5.1.f", true), jar("jei", "15.2.0.26", true), jar("waystones", "14.1", false)], ..Default::default() };
        let theirs: Vec<(String, String)> = [("minecraft", "1.20.1"), ("forge", "47.3.0"), ("create", "0.5.1.f"), ("JEI", "15.2.0.27"), ("waystones", "14.1"), ("ftbchunks", "2001.3"), ("servercore", "OHNOES😱😱😱😱")]
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        let c = compare(&theirs, &r);
        assert_eq!(c.same, 1);
        assert_eq!(c.other, [Other { name: "JEI".into(), theirs: "15.2.0.27".into(), ours: "15.2.0.26".into(), path: PathBuf::from("mods/jei.jar") }]);
        assert_eq!(c.missing, [
            Missing { id: "ftbchunks".into(), name: "ftbchunks".into(), version: "2001.3".into(), off: None },
            Missing { id: "waystones".into(), name: "WAYSTONES".into(), version: "14.1".into(), off: Some(PathBuf::from("mods/waystones.jar")) },
        ]);
        assert!(same_version("mc1.20.1-0.5.1.f", "0.5.1.f") && same_version("0.5.1.f", "0.5.1.f") && same_version("v2.8", "2.8"));
        assert!(!same_version("1.21.2", "1.2"));

        let st = |protocol: i64, mods: Option<Vec<(String, String)>>| Status { version: "1.20.1".into(), protocol, max: 10, mods, ..Default::default() };
        assert_eq!(verdict(&st(763, None), None, Some(763), "1.20.1", "fabric"), Verdict::Version);
        assert_eq!(verdict(&st(767, None), None, Some(763), "1.20.1", "fabric"), Verdict::Out);
        assert_eq!(verdict(&st(-1, None), None, None, "1.20.1", ""), Verdict::Version, "by the name when there is no number");
        let forge = Some(theirs.clone());
        assert_eq!(verdict(&st(763, forge.clone()), Some(&c), Some(763), "1.20.1", "forge"), Verdict::Out);
        assert_eq!(verdict(&st(763, forge), None, Some(763), "1.20.1", "fabric"), Verdict::Out, "Forge mods for a Fabric game");
        let only_jei = Check { other: c.other.clone(), ..Default::default() };
        assert_eq!(verdict(&st(763, Some(vec![])), Some(&only_jei), Some(763), "1.20.1", "forge"), Verdict::Maybe);
        assert_eq!(verdict(&st(763, Some(vec![])), Some(&Check::default()), Some(763), "1.20.1", "forge"), Verdict::In);
    }

    /// A pretend server on this computer that answers the status question as a Minecraft server does, checks
    /// what it was asked, and echoes the ping.
    fn pretend_server(answer: Value) -> (u16, std::thread::JoinHandle<(i32, String, u16, i32)>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let hello = read_packet(&mut s, Instant::now() + WAIT).unwrap();
            let mut r = Bytes { b: &hello, at: 0 };
            assert_eq!(r.var(), Some(0));
            let protocol = r.var().unwrap();
            let host = r.text().unwrap();
            let port = u16::from_be_bytes(r.take(2).unwrap().try_into().unwrap());
            let state = r.var().unwrap();
            assert_eq!(read_packet(&mut s, Instant::now() + WAIT).unwrap(), [0x00], "the status request");
            let json = answer.to_string();
            let mut body = Vec::new();
            varint(0, &mut body);
            varint(json.len() as i32, &mut body);
            body.extend(json.as_bytes());
            let mut out = Vec::new();
            frame(&body, &mut out);
            s.write_all(&out).unwrap();
            let ping = read_packet(&mut s, Instant::now() + WAIT).unwrap();
            assert_eq!(ping[0], 0x01);
            let mut out = Vec::new();
            frame(&ping, &mut out);
            s.write_all(&out).unwrap();
            (protocol, host, port, state)
        });
        (port, handle)
    }

    #[test]
    fn asks_a_server_as_the_game_does() {
        let answer = serde_json::json!({"version": {"name": "26.3", "protocol": 777}, "players": {"max": 8, "online": 3}, "description": "Мир друга"});
        let (port, server) = pretend_server(answer);
        let st = ask(&format!("127.0.0.1:{port}"), 777).unwrap();
        assert_eq!((st.version.as_str(), st.protocol, st.online, st.max, st.motd.as_str()), ("26.3", 777, 3, 8, "Мир друга"));
        assert!(st.ms < 5000);
        assert_eq!(server.join().unwrap(), (777, "127.0.0.1".to_string(), port, 1), "handshake: our version, the address as written, then «status»");

        // Nobody there: a port just let go.
        let free = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(ask(&format!("127.0.0.1:{free}"), 777), Err(Trouble::Closed));
        // Something there that is not a Minecraft server: it says something else and hangs up.
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = other.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let (mut s, _) = other.accept().unwrap();
            let _ = s.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
        });
        assert_eq!(ask(&format!("127.0.0.1:{port}"), 777), Err(Trouble::Silent));
        t.join().unwrap();
        // No name at all, so nobody on the internet is asked about it.
        assert_eq!(ask("no..such..name", 777), Err(Trouble::NoName));
    }

    /// A server that sends its answer a byte now and then (never long enough apart to hit the wait of one read),
    /// or starts it and then says nothing, is given up on when the whole question's time is over.
    #[test]
    fn a_dripping_server_is_given_up() {
        for drip in [true, false] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let at = listener.local_addr().unwrap();
            std::thread::spawn(move || {
                let (mut s, _) = listener.accept().unwrap();
                let _ = s.read(&mut [0u8; 512]);
                let mut len = Vec::new();
                varint(200, &mut len);
                let _ = s.write_all(&len);
                for _ in 0..200 {
                    std::thread::sleep(Duration::from_millis(200));
                    if drip && s.write_all(b"x").is_err() {
                        return;
                    }
                }
            });
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let mut s = TcpStream::connect(at).unwrap();
                let now = Instant::now();
                let _ = tx.send((talk(&mut s, "127.0.0.1", at.port(), 777, now, now + Duration::from_secs(1)), now.elapsed()));
            });
            let (answer, took) = rx.recv_timeout(Duration::from_secs(8)).expect("still asking");
            assert_eq!(answer, Err(Trouble::Silent));
            assert!(took < Duration::from_secs(3), "drip {drip}: {took:?}");
        }
    }

    /// A DNS question's number changes from one question to the next, so a stranger cannot answer it in advance.
    #[test]
    fn dns_questions_are_numbered_anew() {
        let ids: std::collections::HashSet<u16> = (0..20)
            .map(|_| {
                std::thread::sleep(Duration::from_millis(2));
                dns_id()
            })
            .collect();
        assert!(ids.len() >= 15, "{ids:?}");
    }

    #[test]
    fn asks_dns_for_the_srv_record() {
        // A pretend name server: it answers the SRV question with two records, the lower priority first to use.
        let dns = UdpSocket::bind("127.0.0.1:0").unwrap();
        let at = dns.local_addr().unwrap();
        let t = std::thread::spawn(move || {
            let mut buf = [0u8; 512];
            let (n, from) = dns.recv_from(&mut buf).unwrap();
            let q = &buf[..n];
            let mut a = q[..2].to_vec(); // the same id
            a.extend_from_slice(&[0x81, 0x80, 0, 1, 0, 2, 0, 0, 0, 0]);
            a.extend_from_slice(&q[12..]); // the question again
            for (priority, port, host) in [(20u16, 1111u16, "backup"), (10, 25577, "node3")] {
                a.extend_from_slice(&[0xC0, 12, 0, 33, 0, 1, 0, 0, 1, 0]); // the question's name, SRV, IN, a TTL
                let mut data = Vec::new();
                data.extend(priority.to_be_bytes());
                data.extend(5u16.to_be_bytes());
                data.extend(port.to_be_bytes());
                data.push(host.len() as u8);
                data.extend(host.as_bytes());
                data.extend([4, b'h', b'o', b's', b't', 0]);
                a.extend((data.len() as u16).to_be_bytes());
                a.extend(data);
            }
            dns.send_to(&a, from).unwrap();
        });
        assert_eq!(srv_from(at, "_minecraft._tcp.friend.example.org"), Some(("node3.host".to_string(), 25577)));
        t.join().unwrap();
        assert!(dns_question(1, "a..b").is_none());
        assert_eq!(dns_answer(&[0, 1, 0x81, 0x83, 0, 0, 0, 0, 0, 0, 0, 0], 1), None, "no such name");
    }

    /// Real network: a Forge server's mods this game lacks are found on Modrinth in the server's very version; a mod
    /// Modrinth does not have is named as not found. Run with `--ignored`.
    #[test]
    #[ignore]
    fn finds_the_servers_mods_on_modrinth() {
        let p = Profile { id: "1.20.1-forge-47.3.0".into(), mc: "1.20.1".into(), loader: "forge".into(), loader_ver: "47.3.0".into(), ..Default::default() };
        let older = crate::net::modrinth::versions("jei", Kind::Mod, &p).unwrap().remove(1);
        let missing = [
            Missing { id: "jei".into(), name: "jei".into(), version: older.version.clone(), off: None },
            Missing { id: "no-such-mod-at-all-x".into(), name: "no-such-mod-at-all-x".into(), version: "1.0".into(), off: None },
        ];
        let (choices, not_found) = plan_missing(&missing, &p).unwrap();
        assert_eq!(not_found, ["no-such-mod-at-all-x"]);
        assert_eq!(choices.len(), 1, "{choices:?}");
        assert!(choices[0].on && choices[0].group == ts!("server-group-same"), "{:?}", choices[0]);
        assert!(matches!(&choices[0].fix, Fix::Get { new, .. } if new.version_id == older.version_id && new.url.starts_with("https://cdn.modrinth.com/")));
    }

    /// Real network: the game would follow hypixel.net's SRV record to mc.hypixel.net. Run with `--ignored`.
    #[test]
    #[ignore]
    fn follows_a_real_srv_record() {
        let (host, port) = srv("_minecraft._tcp.hypixel.net").expect("an SRV record");
        assert!(host.ends_with("hypixel.net") && port > 0, "{host}:{port}");
    }

    /// Real network: a big public server answers the status question as the game asks it (through its SRV record).
    /// Run with `--ignored`.
    #[test]
    #[ignore]
    fn asks_a_real_server() {
        let st = ask("hypixel.net", -1).expect("an answer");
        assert!(!st.version.is_empty() && st.protocol > 0 && st.max > 0, "{st:?}");
    }
}
