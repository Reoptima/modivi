//! Packs the window's texts, lists the article about what is new, and puts the app's icon and what it says of itself
//! (its Properties) into the exe on Windows. Their resource file is written here, byte by byte, so no resource compiler is needed: the linker takes a
//! `.res` file as it is.

#[path = "src/ui/app_icon.rs"]
mod app_icon;

use flate2::{
    Compression,
    write::{DeflateEncoder, ZlibEncoder},
};
use std::io::Write;
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

fn main() {
    println!("cargo:rerun-if-changed=src/ui/app_icon.rs");
    println!("cargo:rerun-if-changed=build.rs");
    texts();
    news();
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let path = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("modivi.res");
    fs::write(&path, res()).expect("the resources are written");
    println!("cargo:rustc-link-arg-bins={}", path.display());
}

/// The window's texts (`i18n/<language>/<file>.ftl`), deflated, one stream per language: packed they take about a
/// quarter of the room in the exe, and `i18n.rs` inflates only the languages it speaks. Written out as
/// `$OUT_DIR/i18n.rs`: each language's code, how many texts it has (for `i18n::ready`, so nothing is inflated to
/// know it) and its files as "name\0text\0…".
fn texts() {
    println!("cargo:rerun-if-changed=i18n");
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    let sorted = |dir: &Path| {
        let mut all: Vec<PathBuf> = fs::read_dir(dir).expect("the texts' folder reads").flatten().map(|e| e.path()).collect();
        all.sort();
        all
    };
    let mut code = String::from("pub const PACKED: &[(&str, usize, &[u8])] = &[\n");
    for dir in sorted(&here.join("i18n")).into_iter().filter(|p| p.is_dir()) {
        let lang = dir.file_name().expect("a folder has a name").to_string_lossy().into_owned();
        let (mut all, mut ids) = (String::new(), 0);
        for file in sorted(&dir).into_iter().filter(|p| p.extension().is_some_and(|e| e == "ftl")) {
            let text = fs::read_to_string(&file).expect("a file of texts reads");
            assert!(!text.contains('\0'), "{}: a zero byte", file.display());
            // The rule of `i18n::tests::ids`: a line that starts with a letter and has "=" in it.
            ids += text.lines().filter(|l| l.starts_with(|c: char| c.is_ascii_alphabetic()) && l.contains('=')).count();
            all += &format!("{}\0{text}\0", file.file_stem().expect("a file has a name").to_string_lossy());
        }
        let mut z = DeflateEncoder::new(Vec::new(), Compression::best());
        let packed = z.write_all(all.as_bytes()).and_then(|_| z.finish()).expect("the texts are deflated");
        let path = out.join(format!("{lang}.ftl.z"));
        fs::write(&path, packed).expect("the packed texts are written");
        code += &format!("    ({lang:?}, {ids}, include_bytes!({:?})),\n", path.display().to_string());
    }
    code += "];\n";
    fs::write(out.join("i18n.rs"), code).expect("the texts' list is written");
}

/// The article about what is new: the newest `news/<version>/` folder that is not newer
/// than this program goes into it, its texts (`<language>.md`) and pictures, written out as `$OUT_DIR/news.rs`
/// for `update.rs`. No folder: no article.
fn news() {
    println!("cargo:rerun-if-changed=news");
    let here = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    // In the order of `game::version::cmp_ver`: 0.2.0-beta.1 comes before 0.2.0, so a beta does not tell that article yet.
    let order = |v: &str| {
        let parts = |s: &str| s.split(['.', '-']).map(|p| p.parse::<u64>().map_err(|_| p.to_string())).collect::<Vec<_>>();
        let (core, pre) = v.split_once('-').unwrap_or((v, ""));
        (parts(core), pre.is_empty(), parts(pre))
    };
    let me = order(&env::var("CARGO_PKG_VERSION").unwrap_or_default());
    let version = fs::read_dir(here.join("news"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()) && order(v) <= me)
        .max_by_key(|v| order(v))
        .unwrap_or_default();
    let (mut texts, mut pictures) = (String::new(), String::new());
    if !version.is_empty() {
        let mut files: Vec<PathBuf> = fs::read_dir(here.join("news").join(&version)).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        for path in files {
            let (Some(name), Some(stem), Some(ext)) = (path.file_name(), path.file_stem(), path.extension()) else { continue };
            let (name, stem) = (name.to_string_lossy(), stem.to_string_lossy());
            match ext.to_string_lossy().to_ascii_lowercase().as_str() {
                "md" => texts += &format!("    ({stem:?}, include_str!({:?})),\n", path.display().to_string()),
                "webp" | "png" | "jpg" | "jpeg" => pictures += &format!("    ({name:?}, include_bytes!({:?})),\n", path.display().to_string()),
                _ => {}
            }
        }
    }
    let code = format!(
        "pub const VERSION: &str = {version:?};\npub const TEXTS: &[(&str, &str)] = &[\n{texts}];\npub const PICTURES: &[(&str, &[u8])] = &[\n{pictures}];\n"
    );
    let out = PathBuf::from(env::var("OUT_DIR").expect("cargo sets OUT_DIR")).join("news.rs");
    fs::write(out, code).expect("the article's list is written");
}

/// A `.res` file: an empty first entry (the format wants it), one icon image per size, the group that lists them, and
/// the version.
fn res() -> Vec<u8> {
    let mut out = Vec::new();
    entry(&mut out, 0, 0, 0, &[]);
    let images: Vec<Vec<u8>> = SIZES.iter().map(|&s| png(s)).collect();
    for (n, image) in images.iter().enumerate() {
        entry(&mut out, 3, n as u16 + 1, 0x1010, image); // RT_ICON
    }
    let mut group = Vec::new();
    for v in [0u16, 1, SIZES.len() as u16] {
        group.extend(v.to_le_bytes());
    }
    for (n, (&size, image)) in SIZES.iter().zip(&images).enumerate() {
        let side = if size >= 256 { 0 } else { size as u8 }; // 0 means 256
        group.extend([side, side, 0, 0]);
        group.extend(1u16.to_le_bytes()); // planes
        group.extend(32u16.to_le_bytes()); // bits per pixel
        group.extend((image.len() as u32).to_le_bytes());
        group.extend((n as u16 + 1).to_le_bytes());
    }
    entry(&mut out, 14, 1, 0x1030, &group); // RT_GROUP_ICON
    entry(&mut out, 16, 1, 0x0030, &version()); // RT_VERSION
    out
}

/// What the exe's Properties say (VS_VERSIONINFO). The version is four numbers for Windows and words for people:
/// 0.1.1-beta.1 is 0.1.1.0 marked as a test version, and whole in the words.
fn version() -> Vec<u8> {
    let var = |name: &str| env::var(name).expect("cargo sets the package's variables");
    let words = var("CARGO_PKG_VERSION");
    let [major, minor, patch] = ["MAJOR", "MINOR", "PATCH"].map(|p| var(&format!("CARGO_PKG_VERSION_{p}")).parse::<u32>().expect("a version is numbers"));
    let test = !var("CARGO_PKG_VERSION_PRE").is_empty();
    let (high, low) = (major << 16 | minor, patch << 16);
    let mut fixed = Vec::new();
    // VS_FIXEDFILEINFO: its mark and format, the file's version, the product's, which flags count, the flags
    // (VS_FF_PRERELEASE), the system (VOS_NT_WINDOWS32), the kind (VFT_APP), no subkind, no date.
    for v in [0xFEEF_04BD, 0x0001_0000, high, low, high, low, 0x3F, if test { 2 } else { 0 }, 0x0004_0004, 1, 0, 0, 0] {
        fixed.extend(v.to_le_bytes());
    }
    let license = format!("Copyright (C) 2026 Reoptima. License: {}", var("CARGO_PKG_LICENSE"));
    let strings: Vec<u8> = [
        ("CompanyName", "Reoptima"),
        ("FileDescription", "Modivi, a mod and world manager for Minecraft"), // the Task Manager shows it as the name
        ("FileVersion", &words),
        ("InternalName", "modivi"),
        ("LegalCopyright", &license),
        ("OriginalFilename", "Modivi.exe"),
        ("ProductName", "Modivi"),
        ("ProductVersion", &words),
    ]
    .iter()
    .flat_map(|(key, value)| {
        let value: Vec<u8> = wide(value);
        padded(block(key, value.len() / 2, true, &value))
    })
    .collect();
    let table = block("040904B0", 0, true, &strings); // English, Unicode
    let mut parts = padded(block("StringFileInfo", 0, true, &table));
    parts.extend(block("VarFileInfo", 0, true, &block("Translation", 4, false, &[0x09, 0x04, 0xB0, 0x04])));
    fixed.extend(parts); // 52 bytes come before it: no padding between
    block("VS_VERSION_INFO", 52, false, &fixed)
}

/// A block of VS_VERSIONINFO: its length, its value's (in letters, when it is words), whether it is words, its name;
/// then its value and the blocks in it, from a multiple of four bytes on.
fn block(key: &str, value: usize, words: bool, body: &[u8]) -> Vec<u8> {
    let mut out = vec![0, 0];
    out.extend((value as u16).to_le_bytes());
    out.extend(u16::from(words).to_le_bytes());
    out.extend(wide(key));
    out = padded(out);
    out.extend(body);
    let size = out.len() as u16;
    out[..2].copy_from_slice(&size.to_le_bytes());
    out
}

/// Windows' own letters (UTF-16), with the zero at the end.
fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn padded(mut b: Vec<u8>) -> Vec<u8> {
    b.resize(b.len().next_multiple_of(4), 0);
    b
}

/// One resource: its header (type and name are numbers), then its data, padded to four bytes.
fn entry(out: &mut Vec<u8>, kind: u16, name: u16, flags: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes()); // header size
    out.extend([0xFFFF, kind, 0xFFFF, name].iter().flat_map(|v: &u16| v.to_le_bytes()));
    out.extend(0u32.to_le_bytes()); // data version
    out.extend(flags.to_le_bytes());
    out.extend(0u16.to_le_bytes()); // language: neutral
    out.extend(0u32.to_le_bytes()); // version
    out.extend(0u32.to_le_bytes()); // characteristics
    out.extend(data);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

/// An icon image as a PNG file, which icons may hold since Windows Vista: eight-bit RGBA, rows unfiltered,
/// deflated. As unpacked bitmaps the seven sizes took ~370 KB of the exe.
fn png(size: u32) -> Vec<u8> {
    let rgba = app_icon::rgba(size);
    let mut rows = Vec::with_capacity(rgba.len() + size as usize);
    for row in rgba.chunks(size as usize * 4) {
        rows.push(0); // filter: none
        rows.extend_from_slice(row);
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
    let data = z.write_all(&rows).and_then(|_| z.finish()).expect("the icon is deflated");
    let mut head = Vec::new();
    head.extend(size.to_be_bytes()); // width
    head.extend(size.to_be_bytes()); // height
    head.extend([8, 6, 0, 0, 0]); // 8 bits, RGBA, deflate, the usual filters, not interlaced
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, body) in [(b"IHDR", &head[..]), (b"IDAT", &data[..]), (b"IEND", &[][..])] {
        let mut crc = flate2::Crc::new();
        crc.update(kind);
        crc.update(body);
        out.extend((body.len() as u32).to_be_bytes());
        out.extend(kind);
        out.extend(body);
        out.extend(crc.sum().to_be_bytes());
    }
    out
}
