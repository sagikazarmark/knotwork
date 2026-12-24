//! `.knotpack` archives: a Pattern pack folder as one ZIP file, so a
//! pack can be mailed, downloaded or dropped on the app like any document.
//! A `.knotpack` is an ordinary ZIP — any zip tool makes and opens one — and
//! the folder stays the source of truth (CONTEXT.md *Pattern pack*).
//!
//! **Writing** ([`write()`], [`build`]) is deterministic: `pack.json` first, the
//! other members sorted by path, every timestamp 1980-01-01 00:00, Unix mode
//! 0644, UTF-8 names, no extra fields, Deflate level 6 through `miniz_oxide`
//! (a member is stored when Deflate does not make it smaller). The same folder
//! gives the same bytes on every machine.
//!
//! **Reading** ([`read`], [`open`]) is defensive, because a `.knotpack` comes
//! from someone else: stored and Deflate members only (no ZIP64, encryption or
//! multi-disk archives); member names must be relative UTF-8 paths that stay in
//! the pack — absolute paths, drive letters, `..` and empty segments are
//! refused (zip-slip), as are symlinks and duplicate names; every member's
//! CRC-32 is checked; [`Limits`] caps the archive, the total unpacked size, the
//! member count and the compression ratio (zip bombs), and Deflate output is
//! bounded by the declared size so a lying header cannot exhaust memory.
//! Directories and junk ([`super::is_junk`]) are skipped. A pack may sit at
//! the archive's root or inside one top-level folder ([`pack_root`]).

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use miniz_oxide::inflate::decompress_to_vec_with_limit;

use super::seal::{Integrity, integrity, is_junk, seal};
use super::{Entry, MANIFEST, PackError, PatternPack};

/// The file extension of a zipped pack.
pub const EXTENSION: &str = "knotpack";
/// The MIME type a `.knotpack` is offered as.
pub const MIME: &str = "application/zip";

const EOCD: u32 = 0x0605_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const LOCAL: u32 = 0x0403_4b50;
/// DOS date 1980-01-01 (the earliest a ZIP can say).
const DOS_DATE: u16 = 0x0021;
const S_IFMT: u32 = 0o170_000;
const S_IFLNK: u32 = 0o120_000;
const S_IFDIR: u32 = 0o040_000;
const MIB: usize = 1024 * 1024;

/// Caps applied by [`read_with`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Largest archive, bytes.
    pub max_archive: usize,
    /// Most unpacked bytes over all members.
    pub max_total: usize,
    /// Most members (directories included).
    pub max_entries: usize,
    /// Highest unpacked/packed ratio of a member (or of the archive) once it
    /// unpacks to more than 1 MiB.
    pub max_ratio: usize,
}

impl Limits {
    /// 64 MiB archive and unpacked, 4096 members, ratio 100.
    pub const DEFAULT: Limits =
        Limits { max_archive: 64 * MIB, max_total: 64 * MIB, max_entries: 4096, max_ratio: 100 };
}

impl Default for Limits {
    fn default() -> Self {
        Limits::DEFAULT
    }
}

/// Why an archive cannot be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ArchiveError {
    /// Not a ZIP archive (no end-of-central-directory record).
    NotZip,
    /// Truncated or inconsistent.
    Corrupt(&'static str),
    /// ZIP64, encryption, multi-disk, a method other than stored/Deflate, or a
    /// name that is not UTF-8.
    Unsupported(String),
    /// Over a [`Limits`] cap.
    TooLarge {
        /// What was too large.
        what: &'static str,
        /// The cap.
        max: u64,
    },
    /// A member unpacks far larger than it is packed (a zip bomb).
    Bomb {
        /// The member.
        path: String,
    },
    /// A member name that is absolute or leaves the pack (zip-slip).
    UnsafePath {
        /// The name.
        path: String,
    },
    /// A symbolic link.
    Symlink {
        /// The name.
        path: String,
    },
    /// Two members with one name.
    Duplicate {
        /// The name.
        path: String,
    },
    /// A member whose bytes do not match its CRC-32.
    Checksum {
        /// The member.
        path: String,
    },
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ArchiveError::NotZip => f.write_str("not a ZIP archive"),
            ArchiveError::Corrupt(w) => write!(f, "damaged ZIP archive ({w})"),
            ArchiveError::Unsupported(w) => write!(f, "unsupported ZIP feature: {w}"),
            ArchiveError::TooLarge { what, max } => write!(f, "archive too large: {what} (max {max})"),
            ArchiveError::Bomb { path } => write!(f, "{path}: compression ratio too high (zip bomb?)"),
            ArchiveError::UnsafePath { path } => {
                write!(f, "{path:?}: member path must be relative and stay in the pack")
            }
            ArchiveError::Symlink { path } => write!(f, "{path}: symbolic links are not allowed"),
            ArchiveError::Duplicate { path } => write!(f, "{path}: two members with this name"),
            ArchiveError::Checksum { path } => write!(f, "{path}: CRC-32 mismatch (damaged)"),
        }
    }
}

impl core::error::Error for ArchiveError {}

impl From<ArchiveError> for PackError {
    fn from(e: ArchiveError) -> PackError {
        PackError::Archive(e)
    }
}

fn u16_at(b: &[u8], i: usize) -> Result<u16, ArchiveError> {
    b.get(i..i.wrapping_add(2)).map(|s| u16::from_le_bytes([s[0], s[1]])).ok_or(ArchiveError::Corrupt("short record"))
}

fn u32_at(b: &[u8], i: usize) -> Result<u32, ArchiveError> {
    b.get(i..i.wrapping_add(4))
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        .ok_or(ArchiveError::Corrupt("short record"))
}

/// The member name as a safe pack path (`\` read as `/`), or why not.
/// Directories keep their trailing `/`.
fn safe_name(name: &str) -> Result<String, ArchiveError> {
    let p = name.replace('\\', "/");
    let body = p.strip_suffix('/').unwrap_or(&p);
    let bad = body.is_empty()
        || body.starts_with('/')
        || body.contains(':')
        || body.contains('\0')
        || body.split('/').any(|s| s.is_empty() || s == "." || s == "..");
    if bad {
        return Err(ArchiveError::UnsafePath { path: name.to_owned() });
    }
    Ok(p)
}

/// [`read_with`] under [`Limits::DEFAULT`].
pub fn read(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, ArchiveError> {
    read_with(bytes, &Limits::DEFAULT)
}

fn too_large(what: &'static str, max: usize) -> ArchiveError {
    ArchiveError::TooLarge { what, max: max as u64 }
}

/// The files of an archive as `(path, bytes)` in archive order (see the
/// module docs for what is refused and skipped).
pub fn read_with(bytes: &[u8], limits: &Limits) -> Result<Vec<(String, Vec<u8>)>, ArchiveError> {
    if bytes.len() > limits.max_archive {
        return Err(too_large("archive size", limits.max_archive));
    }
    if bytes.len() < 22 {
        return Err(ArchiveError::NotZip);
    }
    // The end record sits in the last 22 + 65535 (comment) bytes.
    let lo = bytes.len().saturating_sub(22 + 0xffff);
    let eocd =
        (lo..=bytes.len() - 22).rev().find(|&i| u32_at(bytes, i).ok() == Some(EOCD)).ok_or(ArchiveError::NotZip)?;
    if u16_at(bytes, eocd + 4)? != 0 || u16_at(bytes, eocd + 6)? != 0 {
        return Err(ArchiveError::Unsupported("multi-disk archive".into()));
    }
    let count = usize::from(u16_at(bytes, eocd + 10)?);
    let cd_size = u32_at(bytes, eocd + 12)? as usize;
    let cd_at = u32_at(bytes, eocd + 16)? as usize;
    if count == 0xffff || cd_at == 0xffff_ffff || cd_size == 0xffff_ffff {
        return Err(ArchiveError::Unsupported("ZIP64".into()));
    }
    if count > limits.max_entries {
        return Err(too_large("member count", limits.max_entries));
    }
    if cd_at.checked_add(cd_size).is_none_or(|e| e > eocd) {
        return Err(ArchiveError::Corrupt("central directory"));
    }
    let mut out: Vec<(String, Vec<u8>)> = Vec::with_capacity(count);
    let mut seen: alloc::collections::BTreeSet<String> = alloc::collections::BTreeSet::new();
    let mut total = 0usize;
    let mut at = cd_at;
    for _ in 0..count {
        if u32_at(bytes, at)? != CENTRAL {
            return Err(ArchiveError::Corrupt("central directory entry"));
        }
        let made_by = u16_at(bytes, at + 4)?;
        let flags = u16_at(bytes, at + 8)?;
        let method = u16_at(bytes, at + 10)?;
        let crc = u32_at(bytes, at + 16)?;
        let csize = u32_at(bytes, at + 20)? as usize;
        let usize_ = u32_at(bytes, at + 24)? as usize;
        let nlen = usize::from(u16_at(bytes, at + 28)?);
        let elen = usize::from(u16_at(bytes, at + 30)?);
        let clen = usize::from(u16_at(bytes, at + 32)?);
        let disk = u16_at(bytes, at + 34)?;
        let external = u32_at(bytes, at + 38)?;
        let local = u32_at(bytes, at + 42)? as usize;
        let name_bytes = bytes.get(at + 46..at + 46 + nlen).ok_or(ArchiveError::Corrupt("member name"))?;
        at += 46 + nlen + elen + clen;
        let raw = core::str::from_utf8(name_bytes)
            .map_err(|_| ArchiveError::Unsupported("a name that is not UTF-8".into()))?;
        let name = safe_name(raw)?;
        if flags & 0x41 != 0 {
            return Err(ArchiveError::Unsupported("encryption".into()));
        }
        if disk != 0 {
            return Err(ArchiveError::Unsupported("multi-disk archive".into()));
        }
        let mode = if matches!(made_by >> 8, 3 | 19) { external >> 16 } else { 0 };
        if mode & S_IFMT == S_IFLNK {
            return Err(ArchiveError::Symlink { path: name });
        }
        if name.ends_with('/') || mode & S_IFMT == S_IFDIR || is_junk(&name) {
            continue;
        }
        if csize == 0xffff_ffff || usize_ == 0xffff_ffff || local == 0xffff_ffff {
            return Err(ArchiveError::Unsupported("ZIP64".into()));
        }
        if !seen.insert(name.clone()) {
            return Err(ArchiveError::Duplicate { path: name });
        }
        total = total.saturating_add(usize_);
        if total > limits.max_total {
            return Err(too_large("unpacked size", limits.max_total));
        }
        if usize_ > MIB && usize_ / csize.max(1) > limits.max_ratio {
            return Err(ArchiveError::Bomb { path: name });
        }
        if u32_at(bytes, local)? != LOCAL {
            return Err(ArchiveError::Corrupt("local header"));
        }
        let data_at = local
            .checked_add(30 + usize::from(u16_at(bytes, local + 26)?) + usize::from(u16_at(bytes, local + 28)?))
            .ok_or(ArchiveError::Corrupt("local header"))?;
        let data = data_at
            .checked_add(csize)
            .and_then(|end| bytes.get(data_at..end))
            .ok_or(ArchiveError::Corrupt("member data"))?;
        let content = match method {
            0 if csize == usize_ => data.to_vec(),
            0 => return Err(ArchiveError::Corrupt("stored size mismatch")),
            8 => decompress_to_vec_with_limit(data, usize_.max(1))
                .map_err(|_| ArchiveError::Corrupt("deflate stream"))?,
            m => return Err(ArchiveError::Unsupported(format!("compression method {m}"))),
        };
        if content.len() != usize_ {
            return Err(ArchiveError::Corrupt("size mismatch"));
        }
        if crc32fast::hash(&content) != crc {
            return Err(ArchiveError::Checksum { path: name });
        }
        out.push((name, content));
    }
    if total > MIB && total / bytes.len().max(1) > limits.max_ratio {
        return Err(ArchiveError::Bomb { path: String::from("(archive)") });
    }
    Ok(out)
}

/// How [`write()`] stores members.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Uncompressed.
    Stored,
    /// Deflate level 6 (stored when that is not smaller).
    Deflate,
}

/// Writes a ZIP archive of `files` (see the module docs for the layout).
/// Refuses unsafe or duplicate paths and junk-free archives over the ZIP32
/// limits.
pub fn write(files: &[(String, Vec<u8>)], method: Method) -> Result<Vec<u8>, ArchiveError> {
    let mut list: Vec<(String, &[u8])> = Vec::with_capacity(files.len());
    for (p, b) in files {
        let name = safe_name(p)?;
        if name.ends_with('/') {
            return Err(ArchiveError::UnsafePath { path: p.clone() });
        }
        if list.iter().any(|(q, _)| *q == name) {
            return Err(ArchiveError::Duplicate { path: name });
        }
        if b.len() as u64 >= 0xffff_ffff || name.len() > 0xffff {
            return Err(too_large("member size", 0xffff_fffe));
        }
        list.push((name, b.as_slice()));
    }
    if list.len() >= 0xffff {
        return Err(too_large("member count", 0xfffe));
    }
    list.sort_by(|a, b| (a.0 != MANIFEST, &a.0).cmp(&(b.0 != MANIFEST, &b.0)));
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in &list {
        let deflated = (method == Method::Deflate).then(|| miniz_oxide::deflate::compress_to_vec(data, 6));
        let (body, code): (&[u8], u16) = match &deflated {
            Some(d) if d.len() < data.len() => (d, 8),
            _ => (data, 0),
        };
        let crc = crc32fast::hash(data);
        let offset = u32::try_from(out.len()).map_err(|_| too_large("archive size", 0xffff_fffe))?;
        let header = |sig: u32, central: bool| {
            let mut h = Vec::with_capacity(46 + name.len());
            h.extend_from_slice(&sig.to_le_bytes());
            if central {
                h.extend_from_slice(&((3u16 << 8) | 20).to_le_bytes()); // made by Unix, 2.0
            }
            h.extend_from_slice(&20u16.to_le_bytes()); // needed 2.0
            h.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
            h.extend_from_slice(&code.to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes()); // time 00:00
            h.extend_from_slice(&DOS_DATE.to_le_bytes());
            h.extend_from_slice(&crc.to_le_bytes());
            h.extend_from_slice(&(body.len() as u32).to_le_bytes());
            h.extend_from_slice(&(data.len() as u32).to_le_bytes());
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes()); // extra
            if central {
                h.extend_from_slice(&[0; 6]); // comment, disk, internal attributes
                h.extend_from_slice(&((0o100_644u32) << 16).to_le_bytes());
                h.extend_from_slice(&offset.to_le_bytes());
            }
            h.extend_from_slice(name.as_bytes());
            h
        };
        out.extend(header(LOCAL, false));
        out.extend_from_slice(body);
        central.extend(header(CENTRAL, true));
    }
    let cd_at = u32::try_from(out.len()).map_err(|_| too_large("archive size", 0xffff_fffe))?;
    out.extend_from_slice(&central);
    out.extend_from_slice(&EOCD.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(list.len() as u16).to_le_bytes());
    out.extend_from_slice(&(list.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_at.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
}

/// The files of the pack folder among an archive's members: `pack.json` at
/// the root, or the members of the one top-level folder that holds it.
pub fn pack_root(files: Vec<(String, Vec<u8>)>) -> Result<Vec<(String, Vec<u8>)>, PackError> {
    if files.iter().any(|(p, _)| p == MANIFEST) {
        return Ok(files);
    }
    let roots: Vec<&str> = files
        .iter()
        .filter_map(|(p, _)| p.strip_suffix(MANIFEST).filter(|r| r.matches('/').count() == 1 && r.ends_with('/')))
        .collect();
    let [root] = roots.as_slice() else { return Err(PackError::NotAPack) };
    let root = (*root).to_owned();
    Ok(files.into_iter().filter_map(|(p, b)| p.strip_prefix(&root).map(|r| (r.to_owned(), b))).collect())
}

/// A `.knotpack` opened by [`open`]: its files (root-relative) and whether
/// they match the seal.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    /// The pack's files, `pack.json` first.
    pub files: Vec<(String, Vec<u8>)>,
    /// The content hash check.
    pub integrity: Integrity,
}

impl Opened {
    /// The files as [`Entry`]s for [`super::read`].
    pub fn entries(&self) -> Vec<Entry<'_>> {
        self.files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect()
    }

    /// Reads the pack.
    pub fn read(&self) -> Result<PatternPack, PackError> {
        super::read(&self.entries())
    }
}

/// Opens a `.knotpack`: [`read`], [`pack_root`] and the seal check. The pack
/// itself is read by [`Opened::read`].
pub fn open(bytes: &[u8]) -> Result<Opened, PackError> {
    let files = pack_root(read(bytes)?)?;
    let integrity = integrity(&files)?;
    Ok(Opened { files, integrity })
}

/// A pack built by [`build`].
#[derive(Clone, Debug, PartialEq)]
pub struct Built {
    /// The `.knotpack` bytes.
    pub bytes: Vec<u8>,
    /// The content hash written into `pack.json`.
    pub hash: String,
    /// The pack as read back from the sealed files.
    pub pack: PatternPack,
}

/// Seals a pack folder's files (drops junk, writes `content_sha256` into
/// `pack.json`), checks that the pack reads, and archives it with Deflate.
/// Validation ([`super::validate_pack`]) is the caller's choice.
pub fn build(files: &[(String, Vec<u8>)]) -> Result<Built, PackError> {
    let mut files: Vec<(String, Vec<u8>)> = files.to_vec();
    for (p, _) in &mut files {
        *p = safe_name(p)?;
    }
    let hash = seal(&mut files)?;
    let entries: Vec<Entry<'_>> = files.iter().map(|(p, b)| Entry { path: p, bytes: Some(b) }).collect();
    let pack = super::read(&entries)?;
    let bytes = write(&files, Method::Deflate)?;
    Ok(Built { bytes, hash, pack })
}

/// `name-version.knotpack` for a pack id and version (`acme.corners` 1.0.0 →
/// `acme.corners-1.0.0.knotpack`).
pub fn file_name(id: &str, version: &str) -> String {
    let v: String = version.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+')).collect();
    if v.is_empty() { format!("{id}.{EXTENSION}") } else { format!("{id}-{v}.{EXTENSION}") }
}
