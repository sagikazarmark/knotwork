//! Native implementation (Windows, macOS, Linux): `rfd` dialogs, atomic
//! `std::fs` writes, autosave slots and the recent list in the data dir,
//! `prefs.json` in the config dir, `arboard` clipboard, PDFs opened in the
//! system viewer, share links copied to the clipboard.
//!
//! Every component takes its directories and collaborators explicitly so it
//! can be tested in a temporary directory; [`NativeStore::new`] takes a
//! [`DialogDriver`] — [`RfdDialogs`] in the app, [`ScriptedDialogs`] in tests.

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::contract::DialogScript;
use crate::store_common::{MAX_RECENT, MAX_SLOT_BYTES, MAX_SLOTS, recent_insert, same_recent};
use crate::traits::*;
use crate::types::*;

// ---------------------------------------------------------------------------
// Directories

/// The directories the native implementation writes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeDirs {
    /// Autosave slots (`recovery/`) and `recent.json`.
    pub data: PathBuf,
    /// `prefs.json`.
    pub config: PathBuf,
}

impl NativeDirs {
    /// `directories::ProjectDirs::from("", "knot", "knot")`; `None` without a home directory.
    pub fn detect() -> Option<NativeDirs> {
        let p = directories::ProjectDirs::from("", "knot", "knot")?;
        Some(NativeDirs { data: p.data_dir().to_path_buf(), config: p.config_dir().to_path_buf() })
    }

    /// Both directories under one root (tests, portable installs).
    pub fn rooted(root: impl AsRef<Path>) -> NativeDirs {
        let root = root.as_ref();
        NativeDirs { data: root.join("data"), config: root.join("config") }
    }
}

// ---------------------------------------------------------------------------
// Atomic writes

fn random6() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut h = RandomState::new().build_hasher();
    h.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    h.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    h.write_u32(std::process::id());
    let mut v = h.finish();
    const ALPHA: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    (0..6)
        .map(|_| {
            let c = ALPHA[(v % 36) as usize] as char;
            v /= 36;
            c
        })
        .collect()
}

/// Writes `bytes` to `path` atomically: a temp file `<name>.tmp-<random6>` in
/// the same directory, `sync_all`, the original's permissions, `rename` over
/// the target. On failure the temp file is removed and the target is untouched.
/// A read-only target is refused with `PermissionDenied`. Symlinks are written
/// through.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    write_atomic_with(path, bytes, |_| Ok(()))
}

pub(crate) fn write_atomic_with(
    path: &Path,
    bytes: &[u8],
    before_rename: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    let target = match fs::canonicalize(path) {
        Ok(p) => p,
        Err(e) if e.kind() == io::ErrorKind::NotFound => path.to_path_buf(),
        Err(e) => return Err(e),
    };
    let perms = match fs::metadata(&target) {
        Ok(m) if m.is_file() => {
            if m.permissions().readonly() {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, "the file is read-only"));
            }
            Some(m.permissions())
        }
        _ => None,
    };
    let dir = match target.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let name =
        target.file_name().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let mut tmp_name = name.to_os_string();
    tmp_name.push(format!(".tmp-{}", random6()));
    let tmp = dir.join(tmp_name);

    let result = (|| {
        let mut f = fs::OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        if let Some(p) = perms {
            f.set_permissions(p)?;
        }
        f.sync_all()?;
        drop(f);
        before_rename(&tmp)?;
        fs::rename(&tmp, &target)?;
        #[cfg(unix)]
        if let Ok(d) = fs::File::open(&dir) {
            let _ = d.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn write_atomic_mkdir(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    Ok(write_atomic(path, bytes)?)
}

fn read_file(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => Error::NotFound(path.display().to_string()),
        _ => e.into(),
    })
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|e| {
            tracing::warn!(path = %path.display(), error = %e, "ignoring unreadable JSON");
            T::default()
        }),
        Err(_) => T::default(),
    }
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(value).map_err(|e| Error::Internal(e.to_string()))?;
    write_atomic_mkdir(path, &bytes)
}

// ---------------------------------------------------------------------------
// Dialogs

/// A picker filter as passed to a [`DialogDriver`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogFilter {
    /// Human label.
    pub label: String,
    /// Extensions without the dot.
    pub extensions: Vec<String>,
}

impl From<&FileFilter> for DialogFilter {
    fn from(f: &FileFilter) -> Self {
        DialogFilter { label: f.label.to_owned(), extensions: f.extensions.iter().map(|e| (*e).to_owned()).collect() }
    }
}

/// Shows file pickers; `None` = cancelled.
#[async_trait(?Send)]
pub trait DialogDriver {
    /// An open picker.
    async fn pick_file(&self, filter: &DialogFilter, dir: Option<&Path>) -> Option<PathBuf>;
    /// A save picker pre-filled with `suggested`.
    async fn save_file(&self, suggested: &str, filter: &DialogFilter, dir: Option<&Path>) -> Option<PathBuf>;
}

/// Native dialogs through `rfd::AsyncFileDialog`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RfdDialogs;

#[async_trait(?Send)]
impl DialogDriver for RfdDialogs {
    async fn pick_file(&self, filter: &DialogFilter, dir: Option<&Path>) -> Option<PathBuf> {
        let mut d = rfd::AsyncFileDialog::new().add_filter(&filter.label, &filter.extensions);
        if let Some(dir) = dir {
            d = d.set_directory(dir);
        }
        d.pick_file().await.map(|h| h.path().to_path_buf())
    }

    async fn save_file(&self, suggested: &str, filter: &DialogFilter, dir: Option<&Path>) -> Option<PathBuf> {
        let mut d = rfd::AsyncFileDialog::new().set_file_name(suggested).set_can_create_directories(true);
        if !filter.extensions.is_empty() {
            d = d.add_filter(&filter.label, &filter.extensions);
        }
        if let Some(dir) = dir {
            d = d.set_directory(dir);
        }
        d.save_file().await.map(|h| h.path().to_path_buf())
    }
}

/// Scripted dialogs rooted in a directory: `pick` writes the file there and
/// queues its path; `choose_save` queues a path there; an empty queue cancels.
#[derive(Debug)]
pub struct ScriptedDialogs {
    dir: PathBuf,
    queue: RefCell<VecDeque<Option<PathBuf>>>,
}

impl ScriptedDialogs {
    /// Picked and saved files live in `dir` (created on demand).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        ScriptedDialogs { dir: dir.into(), queue: RefCell::default() }
    }

    /// Queues an explicit answer (`None` = cancel).
    pub fn push(&self, path: Option<PathBuf>) {
        self.queue.borrow_mut().push_back(path);
    }

    /// The directory files are picked from and saved to.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn next(&self) -> Option<PathBuf> {
        self.queue.borrow_mut().pop_front().flatten()
    }
}

impl DialogScript for ScriptedDialogs {
    fn pick(&self, name: &str, bytes: &[u8]) {
        let path = self.dir.join(name);
        fs::create_dir_all(&self.dir).expect("create script dir");
        fs::write(&path, bytes).expect("write picked file");
        self.push(Some(path));
    }
    fn choose_save(&self, name: &str) {
        fs::create_dir_all(&self.dir).expect("create script dir");
        self.push(Some(self.dir.join(name)));
    }
    fn cancel(&self) {
        self.push(None);
    }
}

#[async_trait(?Send)]
impl DialogDriver for ScriptedDialogs {
    async fn pick_file(&self, _filter: &DialogFilter, _dir: Option<&Path>) -> Option<PathBuf> {
        self.next()
    }
    async fn save_file(&self, _suggested: &str, _filter: &DialogFilter, _dir: Option<&Path>) -> Option<PathBuf> {
        self.next()
    }
}

// ---------------------------------------------------------------------------
// Document store

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct RecentRecord {
    path: PathBuf,
    name: String,
    last_opened: Option<Timestamp>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SlotRecord {
    slot: String,
    file: String,
    origin_name: String,
    origin_path: Option<PathBuf>,
    saved_at: Option<Timestamp>,
    size: usize,
    app_version: String,
}

/// The recovery index: oldest first.
#[derive(Debug, Default, Serialize, Deserialize)]
struct SlotIndex {
    slots: Vec<SlotRecord>,
}

fn location_hint(path: &Path) -> Option<String> {
    let parent = path.parent()?;
    if let Some(home) = directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf())
        && let Ok(rest) = parent.strip_prefix(&home)
    {
        return Some(if rest.as_os_str().is_empty() {
            "~".to_owned()
        } else {
            format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display())
        });
    }
    Some(parent.display().to_string())
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// A Handle for a native path.
pub fn path_handle(path: impl Into<PathBuf>) -> Handle {
    let path = path.into();
    Handle::new(file_name(&path), location_hint(&path), Location::Path(path))
}

/// The native [`DocumentStore`].
pub struct NativeStore {
    data: PathBuf,
    dialogs: Rc<dyn DialogDriver>,
    clock: Rc<dyn Clock>,
    prefs: Option<Rc<dyn Prefs>>,
    last_dir: RefCell<Option<PathBuf>>,
}

impl NativeStore {
    /// A store keeping `recovery/` and `recent.json` in `data_dir`.
    pub fn new(data_dir: impl Into<PathBuf>, dialogs: Rc<dyn DialogDriver>) -> Self {
        NativeStore {
            data: data_dir.into(),
            dialogs,
            clock: Rc::new(SystemClock),
            prefs: None,
            last_dir: RefCell::new(None),
        }
    }

    /// Uses `clock` for timestamps.
    pub fn with_clock(mut self, clock: Rc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Reads `recent.enabled` from `prefs`.
    pub fn with_prefs(mut self, prefs: Rc<dyn Prefs>) -> Self {
        self.prefs = Some(prefs);
        self
    }

    fn recent_path(&self) -> PathBuf {
        self.data.join("recent.json")
    }

    fn recovery_dir(&self) -> PathBuf {
        self.data.join("recovery")
    }

    fn index_path(&self) -> PathBuf {
        self.recovery_dir().join("index.json")
    }

    fn remember_dir(&self, path: &Path) {
        if let Some(d) = path.parent() {
            *self.last_dir.borrow_mut() = Some(d.to_path_buf());
        }
    }

    /// Records `path` in the recent list. A failure to write the list never
    /// fails the open or save that caused it; it is logged.
    fn touch_recent(&self, path: &Path) {
        if let Err(e) = self.try_touch_recent(path) {
            tracing::warn!(error = %e, "could not update the recent list");
        }
    }

    fn try_touch_recent(&self, path: &Path) -> Result<()> {
        self.remember_dir(path);
        if !recent_enabled(self.prefs.as_deref()) {
            return Ok(());
        }
        let records: Vec<RecentRecord> = read_json(&self.recent_path());
        let mut entries: Vec<RecentEntry> = records.into_iter().map(|r| self.entry(r)).collect();
        let handle = path_handle(path);
        let entry = RecentEntry {
            name: handle.name().to_owned(),
            location_hint: handle.location_hint(),
            handle: Some(handle),
            last_opened: self.clock.now(),
            missing: false,
        };
        recent_insert(&mut entries, entry, MAX_RECENT);
        self.write_recent(&entries)
    }

    fn entry(&self, r: RecentRecord) -> RecentEntry {
        let handle = path_handle(&r.path);
        RecentEntry {
            name: r.name,
            location_hint: handle.location_hint(),
            missing: !r.path.exists(),
            handle: Some(handle),
            last_opened: r.last_opened,
        }
    }

    fn write_recent(&self, entries: &[RecentEntry]) -> Result<()> {
        let records: Vec<RecentRecord> = entries
            .iter()
            .filter_map(|e| {
                let path = e.handle.as_ref()?.path()?.to_path_buf();
                Some(RecentRecord { path, name: e.name.clone(), last_opened: e.last_opened })
            })
            .collect();
        write_json(&self.recent_path(), &records)
    }

    fn open_path(&self, path: &Path) -> Result<Opened> {
        let bytes = read_file(path)?;
        let handle = path_handle(path);
        self.touch_recent(path);
        Ok(Opened {
            bytes,
            mime: mime_for_name(handle.name()).map(str::to_owned),
            name: handle.name().to_owned(),
            handle: Some(handle),
        })
    }

    fn open_source(&self, src: FileSource) -> Result<Opened> {
        match src {
            FileSource::Path(p) => self.open_path(&p),
            FileSource::Bytes { name, bytes, mime } => {
                let mime = mime.or_else(|| mime_for_name(&name).map(str::to_owned));
                Ok(Opened { bytes, handle: None, name, mime })
            }
        }
    }

    fn write_to(&self, path: &Path, bytes: &[u8]) -> Result<Handle> {
        write_atomic(path, bytes)?;
        Ok(path_handle(path))
    }

    fn dialog_dir(&self) -> Option<PathBuf> {
        self.last_dir.borrow().clone()
    }

    fn read_index(&self) -> SlotIndex {
        read_json(&self.index_path())
    }
}

#[async_trait(?Send)]
impl DocumentStore for NativeStore {
    async fn open(&self, hint: OpenHint) -> Result<Option<Opened>> {
        match hint {
            OpenHint::Dialog { filter } => {
                let dir = self.dialog_dir();
                match self.dialogs.pick_file(&DialogFilter::from(&filter), dir.as_deref()).await {
                    Some(path) => self.open_path(&path).map(Some),
                    None => Ok(None),
                }
            }
            OpenHint::Launch(LaunchFile(src)) | OpenHint::Dropped(DroppedFile(src)) => self.open_source(src).map(Some),
            OpenHint::Recent(entry) => {
                let path = entry
                    .handle
                    .as_ref()
                    .and_then(Handle::path)
                    .ok_or(Error::Unsupported("reopening a recent entry without a path"))?;
                self.open_path(path).map(Some)
            }
        }
    }

    async fn save(&self, handle: &Handle, bytes: &[u8]) -> Result<SaveOutcome> {
        match handle.path() {
            Some(path) => {
                let h = self.write_to(path, bytes)?;
                self.touch_recent(path);
                Ok(SaveOutcome::InPlace(h))
            }
            None => self.save_as(handle.name(), bytes).await,
        }
    }

    async fn save_as(&self, suggested: &str, bytes: &[u8]) -> Result<SaveOutcome> {
        let dir = self.dialog_dir();
        let Some(path) = self.dialogs.save_file(suggested, &DialogFilter::from(&KNOT_FILTER), dir.as_deref()).await
        else {
            return Ok(SaveOutcome::Cancelled);
        };
        let h = self.write_to(&path, bytes)?;
        self.touch_recent(&path);
        Ok(SaveOutcome::InPlace(h))
    }

    async fn autosave(&self, slot: SlotId, bytes: &[u8], origin: Option<&Handle>, name: &str) -> Result<()> {
        if bytes.len() > MAX_SLOT_BYTES {
            return Err(Error::Quota);
        }
        let dir = self.recovery_dir();
        let file = format!("{}.knot", slot.file_stem());
        write_atomic_mkdir(&dir.join(&file), bytes)?;
        let mut index = self.read_index();
        index.slots.retain(|s| s.slot != slot.0);
        index.slots.push(SlotRecord {
            slot: slot.0,
            file,
            origin_name: name.to_owned(),
            origin_path: origin.and_then(Handle::path).map(Path::to_path_buf),
            saved_at: self.clock.now(),
            size: bytes.len(),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
        });
        let excess = index.slots.len().saturating_sub(MAX_SLOTS);
        for old in index.slots.drain(..excess) {
            let _ = fs::remove_file(dir.join(&old.file));
        }
        write_json(&self.index_path(), &index)
    }

    async fn recover(&self, slot: SlotId) -> Result<Option<Recovered>> {
        let index = self.read_index();
        let Some(rec) = index.slots.into_iter().find(|s| s.slot == slot.0) else { return Ok(None) };
        let bytes = match fs::read(self.recovery_dir().join(&rec.file)) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        Ok(Some(Recovered {
            bytes,
            saved_at: rec.saved_at,
            origin_name: rec.origin_name,
            origin: rec.origin_path.map(path_handle),
        }))
    }

    async fn list_recoverable(&self) -> Result<Vec<SlotInfo>> {
        let dir = self.recovery_dir();
        Ok(self
            .read_index()
            .slots
            .into_iter()
            .rev()
            .filter(|s| dir.join(&s.file).is_file())
            .map(|s| SlotInfo { slot: SlotId(s.slot), origin_name: s.origin_name, saved_at: s.saved_at, size: s.size })
            .collect())
    }

    async fn clear_slot(&self, slot: SlotId) -> Result<()> {
        let mut index = self.read_index();
        let before = index.slots.len();
        index.slots.retain(|s| s.slot != slot.0);
        match fs::remove_file(self.recovery_dir().join(format!("{}.knot", slot.file_stem()))) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        if index.slots.len() != before {
            write_json(&self.index_path(), &index)?;
        }
        Ok(())
    }

    async fn recent(&self) -> Result<Vec<RecentEntry>> {
        let records: Vec<RecentRecord> = read_json(&self.recent_path());
        Ok(records.into_iter().take(MAX_RECENT).map(|r| self.entry(r)).collect())
    }

    async fn forget_recent(&self, entry: Option<&RecentEntry>) -> Result<()> {
        let entries = match entry {
            None => Vec::new(),
            Some(e) => {
                let mut entries = self.recent().await?;
                entries.retain(|r| !same_recent(r, e));
                entries
            }
        };
        self.write_recent(&entries)
    }

    async fn import_file(&self, filter: &FileFilter) -> Result<Option<Opened>> {
        let dir = self.dialog_dir();
        let Some(path) = self.dialogs.pick_file(&DialogFilter::from(filter), dir.as_deref()).await else {
            return Ok(None);
        };
        let bytes = read_file(&path)?;
        let handle = path_handle(&path);
        Ok(Some(Opened {
            bytes,
            mime: mime_for_name(handle.name()).map(str::to_owned),
            name: handle.name().to_owned(),
            handle: Some(handle),
        }))
    }

    async fn export(&self, suggested: &str, mime: &str, bytes: &[u8]) -> Result<ExportOutcome> {
        let (label, extensions) = FileFilter::for_export(suggested, mime);
        let dir = self.dialog_dir();
        let Some(path) = self.dialogs.save_file(suggested, &DialogFilter { label, extensions }, dir.as_deref()).await
        else {
            return Ok(ExportOutcome::Cancelled);
        };
        let h = self.write_to(&path, bytes)?;
        self.remember_dir(&path);
        Ok(ExportOutcome::Saved(h))
    }
}

/// The first launch argument naming an existing file (OS file association,
/// A1), skipping `argv[0]` and flags.
pub fn launch_file_from_args(args: impl IntoIterator<Item = OsString>) -> Option<LaunchFile> {
    args.into_iter()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| !p.to_string_lossy().starts_with('-') && p.is_file())
        .map(LaunchFile::path)
}

// ---------------------------------------------------------------------------
// Prefs

/// [`Prefs`] in `prefs.json` (a flat string map), written atomically on every change.
#[derive(Debug)]
pub struct NativePrefs {
    path: PathBuf,
    map: RefCell<BTreeMap<String, String>>,
}

impl NativePrefs {
    /// Loads `<config_dir>/prefs.json` (missing or unreadable → empty).
    pub fn open(config_dir: impl AsRef<Path>) -> Self {
        let path = config_dir.as_ref().join("prefs.json");
        let map = read_json(&path);
        NativePrefs { path, map: RefCell::new(map) }
    }

    /// The file backing these prefs.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn persist(&self, map: &BTreeMap<String, String>) -> Result<()> {
        write_json(&self.path, map)
    }
}

impl Prefs for NativePrefs {
    fn get(&self, key: &str) -> Option<String> {
        self.map.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        let mut next = self.map.borrow().clone();
        next.insert(key.to_owned(), value.to_owned());
        self.persist(&next)?;
        *self.map.borrow_mut() = next;
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<()> {
        if !self.map.borrow().contains_key(key) {
            return Ok(());
        }
        let mut next = self.map.borrow().clone();
        next.remove(key);
        self.persist(&next)?;
        *self.map.borrow_mut() = next;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Clipboard

/// The system clipboard through `arboard`. The `arboard::Clipboard` is kept
/// alive so contents survive on X11/Wayland.
#[derive(Default)]
pub struct NativeClipboard {
    inner: RefCell<Option<arboard::Clipboard>>,
}

fn clip_err(e: arboard::Error) -> Error {
    match e {
        arboard::Error::ClipboardNotSupported => Error::Unsupported("clipboard"),
        arboard::Error::ClipboardOccupied => Error::Io("the clipboard is in use by another program".into()),
        arboard::Error::ConversionFailure => Error::Internal("clipboard conversion failed".into()),
        other => Error::Io(other.to_string()),
    }
}

impl NativeClipboard {
    /// A clipboard connected on first use.
    pub fn new() -> Self {
        Self::default()
    }

    fn with<T>(&self, f: impl FnOnce(&mut arboard::Clipboard) -> std::result::Result<T, arboard::Error>) -> Result<T> {
        let mut slot = self.inner.borrow_mut();
        if slot.is_none() {
            *slot = Some(arboard::Clipboard::new().map_err(clip_err)?);
        }
        f(slot.as_mut().expect("initialised")).map_err(clip_err)
    }
}

/// Decodes a PNG into 8-bit RGBA: `(width, height, pixels)`.
pub fn png_to_rgba(png: &[u8]) -> Result<(usize, usize, Vec<u8>)> {
    let bad = |e: png::DecodingError| Error::Io(format!("invalid PNG: {e}"));
    let mut decoder = png::Decoder::new(io::Cursor::new(png));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(bad)?;
    let size = reader.output_buffer_size().ok_or(Error::Quota)?;
    let mut buf = vec![0; size];
    let info = reader.next_frame(&mut buf).map_err(bad)?;
    buf.truncate(info.buffer_size());
    let (w, h) = (info.width as usize, info.height as usize);
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf.as_chunks::<3>().0.iter().flat_map(|&[r, g, b]| [r, g, b, 255]).collect(),
        png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().flat_map(|&[g, a]| [g, g, g, a]).collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err(Error::Internal("indexed PNG not expanded".into())),
    };
    Ok((w, h, rgba))
}

#[async_trait(?Send)]
impl Clipboard for NativeClipboard {
    async fn write_text(&self, text: &str) -> Result<()> {
        self.with(|c| c.set_text(text))
    }

    async fn write_svg(&self, svg: &str) -> Result<()> {
        self.with(|c| c.set_text(svg))
    }

    async fn write_png(&self, png: &[u8]) -> Result<()> {
        let (width, height, rgba) = png_to_rgba(png)?;
        self.with(|c| c.set_image(arboard::ImageData { width, height, bytes: rgba.into() }))
    }

    async fn read_text(&self) -> Result<Option<String>> {
        self.with(|c| match c.get_text() {
            Ok(t) => Ok(Some(t)),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(e) => Err(e),
        })
    }
}

// ---------------------------------------------------------------------------
// Printer

/// Writes `knot-print-<id>.pdf` to a directory (the OS temp dir by default)
/// and opens it in the default viewer.
pub struct NativePrinter {
    dir: PathBuf,
    opener: Box<dyn Fn(&Path) -> io::Result<()>>,
}

const PRINT_PREFIX: &str = "knot-print-";

impl Default for NativePrinter {
    fn default() -> Self {
        NativePrinter::new(std::env::temp_dir(), |p| open::that_detached(p))
    }
}

impl NativePrinter {
    /// Prints through files in `dir`, opened with `opener`.
    pub fn new(dir: impl Into<PathBuf>, opener: impl Fn(&Path) -> io::Result<()> + 'static) -> Self {
        NativePrinter { dir: dir.into(), opener: Box::new(opener) }
    }

    /// Deletes print files left by earlier runs; returns how many were removed.
    pub fn cleanup(&self) -> usize {
        let Ok(rd) = fs::read_dir(&self.dir) else { return 0 };
        rd.flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                n.starts_with(PRINT_PREFIX) && n.ends_with(".pdf")
            })
            .filter(|e| fs::remove_file(e.path()).is_ok())
            .count()
    }
}

#[async_trait(?Send)]
impl Printer for NativePrinter {
    async fn print_pdf(&self, pdf: &[u8], _title: &str) -> Result<PrintOutcome> {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
        let path = self.dir.join(format!("{PRINT_PREFIX}{ms}-{}.pdf", random6()));
        fs::create_dir_all(&self.dir)?;
        fs::write(&path, pdf)?;
        (self.opener)(&path)?;
        Ok(PrintOutcome::OpenedViewer)
    }

    async fn print_current_page(&self) -> Result<PrintOutcome> {
        Ok(PrintOutcome::Unsupported)
    }
}

// ---------------------------------------------------------------------------
// Share

/// Share links with the base from the `share.base_url` pref; sharing copies
/// the URL to the clipboard (no share sheet on desktop).
pub struct NativeShare {
    prefs: Rc<dyn Prefs>,
    clipboard: Rc<dyn Clipboard>,
}

impl NativeShare {
    /// Reads the base URL from `prefs`; copies through `clipboard`.
    pub fn new(prefs: Rc<dyn Prefs>, clipboard: Rc<dyn Clipboard>) -> Self {
        NativeShare { prefs, clipboard }
    }
}

#[async_trait(?Send)]
impl Share for NativeShare {
    fn url(&self, code: &str) -> String {
        let base = self.prefs.get(pref_keys::SHARE_BASE_URL).filter(|b| !b.is_empty());
        knotwork_format::compact::url(code, base.as_deref().unwrap_or(DEFAULT_SHARE_BASE))
    }

    async fn share(&self, _title: &str, _text: &str, url: &str) -> Result<ShareOutcome> {
        match self.clipboard.write_text(url).await {
            Ok(()) => Ok(ShareOutcome::Copied),
            Err(Error::Unsupported(_)) => Ok(ShareOutcome::Unsupported),
            Err(e) => Err(e),
        }
    }
}

// ---------------------------------------------------------------------------
// Clock

/// The system clock; the locale from `LC_ALL` / `LC_MESSAGES` / `LANG`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

/// `hu_HU.UTF-8` → `hu-HU`; `C`/`POSIX`/empty → `None`.
pub(crate) fn posix_to_bcp47(v: &str) -> Option<String> {
    let base = v.split(['.', '@']).next()?.trim();
    if base.is_empty() || base == "C" || base == "POSIX" {
        return None;
    }
    Some(base.replace('_', "-"))
}

impl Clock for SystemClock {
    fn now(&self) -> Option<Timestamp> {
        SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_millis() as Timestamp)
    }

    fn locale(&self) -> String {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .find_map(|v| posix_to_bcp47(&v))
            .unwrap_or_else(|| "en".to_owned())
    }
}

// ---------------------------------------------------------------------------
// Capabilities and assembly

/// What the native platform offers.
pub const CAPABILITIES: Capabilities = Capabilities {
    save_in_place: true,
    save_as_dialog: true,
    open_dialog: true,
    autosave: true,
    recent_handles: true,
    clipboard_text: true,
    // SVG goes to the clipboard as text: the UI says "Copy SVG code".
    clipboard_svg: false,
    clipboard_png: true,
    clipboard_read: true,
    // The PDF opens in the system viewer rather than under a print dialog.
    print_pdf_inline: false,
    print_page: false,
    share_sheet: false,
    offline: true,
    file_association: true,
    drag_drop: true,
};

/// The native [`crate::Platform`] over `dirs` with the given dialog driver.
pub fn platform(dirs: &NativeDirs, dialogs: Rc<dyn DialogDriver>) -> crate::Platform {
    let prefs: Rc<dyn Prefs> = Rc::new(NativePrefs::open(&dirs.config));
    let clipboard: Rc<dyn Clipboard> = Rc::new(NativeClipboard::new());
    let clock: Rc<dyn Clock> = Rc::new(SystemClock);
    let store = NativeStore::new(&dirs.data, dialogs).with_clock(clock.clone()).with_prefs(prefs.clone());
    let printer = NativePrinter::default();
    printer.cleanup();
    crate::Platform {
        store: Rc::new(store),
        share: Rc::new(NativeShare::new(prefs.clone(), clipboard.clone())),
        clipboard,
        printer: Rc::new(printer),
        prefs,
        clock,
        caps: CAPABILITIES,
    }
}

/// The native platform in the user's directories with real dialogs.
pub fn detect() -> crate::Platform {
    let dirs = NativeDirs::detect().unwrap_or_else(|| {
        tracing::warn!("no home directory; keeping Knotwork data in the temp dir");
        NativeDirs::rooted(std::env::temp_dir().join("knot"))
    });
    platform(&dirs, Rc::new(RfdDialogs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_parsing() {
        assert_eq!(posix_to_bcp47("hu_HU.UTF-8").as_deref(), Some("hu-HU"));
        assert_eq!(posix_to_bcp47("cy_GB@euro").as_deref(), Some("cy-GB"));
        assert_eq!(posix_to_bcp47("C.UTF-8"), None);
        assert_eq!(posix_to_bcp47(""), None);
    }

    #[test]
    fn random6_shape() {
        let a = random6();
        assert_eq!(a.len(), 6);
        assert!(a.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()));
        assert_ne!(a, random6());
    }

    fn leftovers(dir: &Path) -> Vec<String> {
        fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains(".tmp-"))
            .collect()
    }

    #[test]
    fn failure_before_rename_keeps_original_and_removes_temp() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("lid.knot");
        fs::write(&path, b"original").unwrap();
        let mut seen = None;
        let err = write_atomic_with(&path, b"new contents", |t| {
            assert_eq!(fs::read(t).unwrap(), b"new contents", "temp is complete before rename");
            let name = t.file_name().unwrap().to_string_lossy().into_owned();
            assert!(name.starts_with("lid.knot.tmp-") && name.len() == "lid.knot.tmp-".len() + 6, "{name}");
            seen = Some(t.to_path_buf());
            Err(io::Error::other("simulated power cut"))
        })
        .unwrap_err();
        assert_eq!(err.to_string(), "simulated power cut");
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert!(!seen.unwrap().exists());
        assert!(leftovers(tmp.path()).is_empty());
    }
}
