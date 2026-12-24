//! In-memory implementations of every trait: the fake used by the contract
//! suite and by the app's tests. Dialogs are scripted through
//! [`MemoryDialogs`] (a [`DialogScript`]); with no scripted response a dialog
//! behaves as cancelled.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use async_trait::async_trait;

use crate::contract::DialogScript;
use crate::store_common::{MAX_RECENT, MAX_SLOT_BYTES, MAX_SLOTS, recent_insert};
use crate::traits::*;
use crate::types::*;

/// A scripted dialog response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scripted {
    /// The open/import picker returns a file with this name and contents.
    Pick {
        /// File name.
        name: String,
        /// Contents.
        bytes: Vec<u8>,
    },
    /// The save picker returns this file name.
    Save {
        /// File name.
        name: String,
    },
    /// The picker is dismissed.
    Cancel,
}

/// A queue of dialog responses consumed in order by [`MemoryStore`].
#[derive(Debug, Default)]
pub struct MemoryDialogs {
    queue: RefCell<VecDeque<Scripted>>,
    shown: Cell<usize>,
}

impl MemoryDialogs {
    /// Queues a response.
    pub fn push(&self, r: Scripted) {
        self.queue.borrow_mut().push_back(r);
    }

    /// Number of dialogs shown so far.
    pub fn shown(&self) -> usize {
        self.shown.get()
    }

    /// Responses not yet consumed.
    pub fn pending(&self) -> usize {
        self.queue.borrow().len()
    }

    fn next(&self) -> Scripted {
        self.shown.set(self.shown.get() + 1);
        self.queue.borrow_mut().pop_front().unwrap_or(Scripted::Cancel)
    }
}

impl DialogScript for MemoryDialogs {
    fn pick(&self, name: &str, bytes: &[u8]) {
        self.push(Scripted::Pick { name: name.to_owned(), bytes: bytes.to_vec() });
    }
    fn choose_save(&self, name: &str) {
        self.push(Scripted::Save { name: name.to_owned() });
    }
    fn cancel(&self) {
        self.push(Scripted::Cancel);
    }
}

/// A file handed to the browser as a download (downloading mode).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Download {
    /// Offered name.
    pub name: String,
    /// MIME type.
    pub mime: String,
    /// Contents.
    pub bytes: Vec<u8>,
}

struct Slot {
    slot: SlotId,
    bytes: Vec<u8>,
    saved_at: Option<Timestamp>,
    origin_name: String,
    origin: Option<Handle>,
}

#[derive(Default)]
struct State {
    files: BTreeMap<u64, Vec<u8>>,
    next_id: u64,
    /// Oldest first.
    slots: Vec<Slot>,
    /// Most recent first.
    recent: Vec<RecentEntry>,
    downloads: Vec<Download>,
}

/// An in-memory [`DocumentStore`]. In the default mode it behaves like native
/// or Chromium (pickers, saving in place); [`MemoryStore::downloading`]
/// behaves like Firefox/Safari (open without a Handle, saves download).
pub struct MemoryStore {
    state: RefCell<State>,
    dialogs: Rc<MemoryDialogs>,
    clock: Rc<dyn Clock>,
    prefs: Option<Rc<dyn Prefs>>,
    in_place: bool,
}

impl Default for MemoryStore {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryStore {
    /// A store with pickers and in-place saving.
    pub fn new() -> Self {
        MemoryStore {
            state: RefCell::default(),
            dialogs: Rc::default(),
            clock: Rc::new(ManualClock::default()),
            prefs: None,
            in_place: true,
        }
    }

    /// A store without a save picker or Handles: `save_as` and `export` download.
    pub fn downloading() -> Self {
        MemoryStore { in_place: false, ..Self::new() }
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

    /// The dialog script.
    pub fn dialogs(&self) -> Rc<MemoryDialogs> {
        self.dialogs.clone()
    }

    /// Whether `save`/`save_as` write in place (vs. downloading).
    pub fn saves_in_place(&self) -> bool {
        self.in_place
    }

    /// Creates a file (as if it existed on disk) and returns its Handle.
    pub fn insert_file(&self, name: &str, bytes: &[u8]) -> Handle {
        let mut st = self.state.borrow_mut();
        Self::create(&mut st, name, bytes)
    }

    /// The current contents of the file behind `handle`.
    pub fn file_bytes(&self, handle: &Handle) -> Option<Vec<u8>> {
        match handle.location() {
            Location::Memory(id) => self.state.borrow().files.get(id).cloned(),
            _ => None,
        }
    }

    /// Deletes the file behind `handle` (its recent entry becomes `missing`).
    pub fn remove_file(&self, handle: &Handle) {
        if let Location::Memory(id) = handle.location() {
            self.state.borrow_mut().files.remove(id);
        }
    }

    /// Number of files.
    pub fn file_count(&self) -> usize {
        self.state.borrow().files.len()
    }

    /// Downloads so far, oldest first.
    pub fn downloads(&self) -> Vec<Download> {
        self.state.borrow().downloads.clone()
    }

    fn create(st: &mut State, name: &str, bytes: &[u8]) -> Handle {
        st.next_id += 1;
        let id = st.next_id;
        st.files.insert(id, bytes.to_vec());
        Handle::new(name, Some("memory".to_owned()), Location::Memory(id))
    }

    fn touch_recent(&self, name: &str, handle: Option<&Handle>) {
        if !recent_enabled(self.prefs.as_deref()) {
            return;
        }
        let entry = RecentEntry {
            name: name.to_owned(),
            handle: handle.cloned(),
            last_opened: self.clock.now(),
            location_hint: handle.and_then(Handle::location_hint),
            missing: false,
        };
        recent_insert(&mut self.state.borrow_mut().recent, entry, MAX_RECENT);
    }

    fn download(&self, name: &str, mime: &str, bytes: &[u8]) {
        self.state.borrow_mut().downloads.push(Download {
            name: name.to_owned(),
            mime: mime.to_owned(),
            bytes: bytes.to_vec(),
        });
    }

    fn opened_from(&self, src: &crate::types::FileSource) -> Result<Opened> {
        match src {
            FileSource::Bytes { name, bytes, mime } => Ok(Opened {
                bytes: bytes.clone(),
                handle: None,
                name: name.clone(),
                mime: mime.clone().or_else(|| mime_for_name(name).map(str::to_owned)),
            }),
            #[allow(unreachable_patterns)]
            _ => Err(Error::Unsupported("memory store opens byte sources only")),
        }
    }

    fn pick(&self) -> Result<Option<(String, Vec<u8>)>> {
        match self.dialogs.next() {
            Scripted::Pick { name, bytes } => Ok(Some((name, bytes))),
            Scripted::Cancel => Ok(None),
            Scripted::Save { .. } => Err(Error::Internal("scripted a save response for an open dialog".into())),
        }
    }

    fn choose_save(&self) -> Result<Option<String>> {
        match self.dialogs.next() {
            Scripted::Save { name } => Ok(Some(name)),
            Scripted::Cancel => Ok(None),
            Scripted::Pick { .. } => Err(Error::Internal("scripted a pick response for a save dialog".into())),
        }
    }
}

#[async_trait(?Send)]
impl DocumentStore for MemoryStore {
    async fn open(&self, hint: OpenHint) -> Result<Option<Opened>> {
        let opened = match hint {
            OpenHint::Dialog { .. } => {
                let Some((name, bytes)) = self.pick()? else { return Ok(None) };
                let handle = self.in_place.then(|| self.insert_file(&name, &bytes));
                Opened { mime: mime_for_name(&name).map(str::to_owned), bytes, handle, name }
            }
            OpenHint::Launch(LaunchFile(src)) | OpenHint::Dropped(DroppedFile(src)) => self.opened_from(&src)?,
            OpenHint::Recent(entry) => {
                let Some(handle) = entry.handle else {
                    return Err(Error::Unsupported("reopening a recent entry without a handle"));
                };
                let bytes = self.file_bytes(&handle).ok_or_else(|| Error::NotFound(entry.name.clone()))?;
                Opened {
                    bytes,
                    mime: mime_for_name(&entry.name).map(str::to_owned),
                    name: handle.name().to_owned(),
                    handle: Some(handle),
                }
            }
        };
        self.touch_recent(&opened.name, opened.handle.as_ref());
        Ok(Some(opened))
    }

    async fn save(&self, handle: &Handle, bytes: &[u8]) -> Result<SaveOutcome> {
        match handle.location() {
            Location::Memory(id) => {
                {
                    let mut st = self.state.borrow_mut();
                    let file = st.files.get_mut(id).ok_or_else(|| Error::NotFound(handle.name().to_owned()))?;
                    *file = bytes.to_vec();
                }
                self.touch_recent(handle.name(), Some(handle));
                Ok(SaveOutcome::InPlace(handle.clone()))
            }
            _ => self.save_as(handle.name(), bytes).await,
        }
    }

    async fn save_as(&self, suggested: &str, bytes: &[u8]) -> Result<SaveOutcome> {
        if !self.in_place {
            self.download(suggested, KNOT_MIME, bytes);
            self.touch_recent(suggested, None);
            return Ok(SaveOutcome::Downloaded { name: suggested.to_owned() });
        }
        let Some(name) = self.choose_save()? else { return Ok(SaveOutcome::Cancelled) };
        let handle = self.insert_file(&name, bytes);
        self.touch_recent(&name, Some(&handle));
        Ok(SaveOutcome::InPlace(handle))
    }

    async fn autosave(&self, slot: SlotId, bytes: &[u8], origin: Option<&Handle>, name: &str) -> Result<()> {
        if bytes.len() > MAX_SLOT_BYTES {
            return Err(Error::Quota);
        }
        let mut st = self.state.borrow_mut();
        st.slots.retain(|s| s.slot != slot);
        st.slots.push(Slot {
            slot,
            bytes: bytes.to_vec(),
            saved_at: self.clock.now(),
            origin_name: name.to_owned(),
            origin: origin.cloned(),
        });
        let excess = st.slots.len().saturating_sub(MAX_SLOTS);
        st.slots.drain(..excess);
        Ok(())
    }

    async fn recover(&self, slot: SlotId) -> Result<Option<Recovered>> {
        Ok(self.state.borrow().slots.iter().find(|s| s.slot == slot).map(|s| Recovered {
            bytes: s.bytes.clone(),
            saved_at: s.saved_at,
            origin_name: s.origin_name.clone(),
            origin: s.origin.clone(),
        }))
    }

    async fn list_recoverable(&self) -> Result<Vec<SlotInfo>> {
        Ok(self
            .state
            .borrow()
            .slots
            .iter()
            .rev()
            .map(|s| SlotInfo {
                slot: s.slot.clone(),
                origin_name: s.origin_name.clone(),
                saved_at: s.saved_at,
                size: s.bytes.len(),
            })
            .collect())
    }

    async fn clear_slot(&self, slot: SlotId) -> Result<()> {
        self.state.borrow_mut().slots.retain(|s| s.slot != slot);
        Ok(())
    }

    async fn recent(&self) -> Result<Vec<RecentEntry>> {
        let st = self.state.borrow();
        Ok(st
            .recent
            .iter()
            .map(|e| {
                let mut e = e.clone();
                if let Some(Location::Memory(id)) = e.handle.as_ref().map(Handle::location) {
                    e.missing = !st.files.contains_key(id);
                }
                e
            })
            .collect())
    }

    async fn forget_recent(&self, entry: Option<&RecentEntry>) -> Result<()> {
        let mut st = self.state.borrow_mut();
        match entry {
            None => st.recent.clear(),
            Some(e) => st.recent.retain(|r| !crate::store_common::same_recent(r, e)),
        }
        Ok(())
    }

    async fn import_file(&self, _filter: &FileFilter) -> Result<Option<Opened>> {
        let Some((name, bytes)) = self.pick()? else { return Ok(None) };
        Ok(Some(Opened { mime: mime_for_name(&name).map(str::to_owned), bytes, handle: None, name }))
    }

    async fn export(&self, suggested: &str, mime: &str, bytes: &[u8]) -> Result<ExportOutcome> {
        if !self.in_place {
            self.download(suggested, mime, bytes);
            return Ok(ExportOutcome::Downloaded { name: suggested.to_owned() });
        }
        let Some(name) = self.choose_save()? else { return Ok(ExportOutcome::Cancelled) };
        Ok(ExportOutcome::Saved(self.insert_file(&name, bytes)))
    }
}

/// What a [`MemoryClipboard`] holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClipContent {
    /// Plain text.
    Text(String),
    /// SVG markup (also readable as text).
    Svg(String),
    /// PNG bytes.
    Png(Vec<u8>),
}

/// An in-memory [`Clipboard`].
#[derive(Debug, Default)]
pub struct MemoryClipboard {
    content: RefCell<Option<ClipContent>>,
}

impl MemoryClipboard {
    /// The current content.
    pub fn content(&self) -> Option<ClipContent> {
        self.content.borrow().clone()
    }
}

#[async_trait(?Send)]
impl Clipboard for MemoryClipboard {
    async fn write_text(&self, text: &str) -> Result<()> {
        *self.content.borrow_mut() = Some(ClipContent::Text(text.to_owned()));
        Ok(())
    }
    async fn write_svg(&self, svg: &str) -> Result<()> {
        *self.content.borrow_mut() = Some(ClipContent::Svg(svg.to_owned()));
        Ok(())
    }
    async fn write_png(&self, png: &[u8]) -> Result<()> {
        *self.content.borrow_mut() = Some(ClipContent::Png(png.to_vec()));
        Ok(())
    }
    async fn read_text(&self) -> Result<Option<String>> {
        Ok(match &*self.content.borrow() {
            Some(ClipContent::Text(t) | ClipContent::Svg(t)) => Some(t.clone()),
            _ => None,
        })
    }
}

/// An in-memory [`Printer`] that records what it was asked to print.
#[derive(Debug, Default)]
pub struct MemoryPrinter {
    printed: RefCell<Vec<(String, Vec<u8>)>>,
    pages: Cell<usize>,
}

impl MemoryPrinter {
    /// `(title, pdf)` pairs printed so far.
    pub fn printed(&self) -> Vec<(String, Vec<u8>)> {
        self.printed.borrow().clone()
    }

    /// Number of `print_current_page` calls.
    pub fn pages_printed(&self) -> usize {
        self.pages.get()
    }
}

#[async_trait(?Send)]
impl Printer for MemoryPrinter {
    async fn print_pdf(&self, pdf: &[u8], title: &str) -> Result<PrintOutcome> {
        self.printed.borrow_mut().push((title.to_owned(), pdf.to_vec()));
        Ok(PrintOutcome::Dialog)
    }
    async fn print_current_page(&self) -> Result<PrintOutcome> {
        self.pages.set(self.pages.get() + 1);
        Ok(PrintOutcome::Dialog)
    }
}

/// An in-memory [`Share`]: copies the URL to its clipboard and returns `Copied`.
pub struct MemoryShare {
    base: String,
    clipboard: Rc<dyn Clipboard>,
}

impl MemoryShare {
    /// Share links start with `base`; shared URLs go to `clipboard`.
    pub fn new(base: impl Into<String>, clipboard: Rc<dyn Clipboard>) -> Self {
        MemoryShare { base: base.into(), clipboard }
    }
}

#[async_trait(?Send)]
impl Share for MemoryShare {
    fn url(&self, code: &str) -> String {
        knotwork_format::compact::url(code, &self.base)
    }
    async fn share(&self, _title: &str, _text: &str, url: &str) -> Result<ShareOutcome> {
        self.clipboard.write_text(url).await?;
        Ok(ShareOutcome::Copied)
    }
}

/// In-memory [`Prefs`].
#[derive(Debug, Default)]
pub struct MemoryPrefs {
    map: RefCell<BTreeMap<String, String>>,
}

impl Prefs for MemoryPrefs {
    fn get(&self, key: &str) -> Option<String> {
        self.map.borrow().get(key).cloned()
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        self.map.borrow_mut().insert(key.to_owned(), value.to_owned());
        Ok(())
    }
    fn remove(&self, key: &str) -> Result<()> {
        self.map.borrow_mut().remove(key);
        Ok(())
    }
}

/// A deterministic [`Clock`]: each `now()` returns the current value and
/// advances it by `step` ms. `ManualClock::none()` has no time.
#[derive(Debug)]
pub struct ManualClock {
    now: Cell<Option<Timestamp>>,
    step: Timestamp,
    locale: String,
}

impl Default for ManualClock {
    /// Starts at 2023-11-14T22:13:20Z, step 1 s, locale `en-GB`.
    fn default() -> Self {
        ManualClock::new(1_700_000_000_000, 1_000)
    }
}

impl ManualClock {
    /// Starts at `start`, advancing by `step` per reading.
    pub fn new(start: Timestamp, step: Timestamp) -> Self {
        ManualClock { now: Cell::new(Some(start)), step, locale: "en-GB".to_owned() }
    }

    /// A clock without time.
    pub fn none() -> Self {
        ManualClock { now: Cell::new(None), step: 0, locale: "en-GB".to_owned() }
    }

    /// Sets the time.
    pub fn set(&self, t: Option<Timestamp>) {
        self.now.set(t);
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Option<Timestamp> {
        let t = self.now.get();
        self.now.set(t.map(|t| t + self.step));
        t
    }
    fn locale(&self) -> String {
        self.locale.clone()
    }
}
