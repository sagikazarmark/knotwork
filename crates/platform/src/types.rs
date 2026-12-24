//! Values passed through the platform traits.

use std::fmt;
use std::rc::Rc;

use serde::Serialize;

/// Unix time in milliseconds.
pub type Timestamp = u64;

/// Result alias for platform calls.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// A platform failure. Every variant except [`Error::Cancelled`] becomes a toast
/// in the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The user dismissed a picker or a share sheet.
    Cancelled,
    /// The browser or OS refused access (FS Access permission, clipboard
    /// without a user gesture, read-only directory).
    PermissionDenied,
    /// The file, slot or entry does not exist; carries the name or path.
    NotFound(String),
    /// The operation is not available on this platform.
    Unsupported(&'static str),
    /// Any other I/O failure, with the system message.
    Io(String),
    /// Storage is full, or a value exceeds a size cap (autosave slots: 20 MB).
    Quota,
    /// A bug or an unexpected value from the platform.
    Internal(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Cancelled => f.write_str("cancelled"),
            Error::PermissionDenied => f.write_str("permission denied"),
            Error::NotFound(what) => write!(f, "not found: {what}"),
            Error::Unsupported(what) => write!(f, "not supported on this platform: {what}"),
            Error::Io(msg) => write!(f, "i/o error: {msg}"),
            Error::Quota => f.write_str("storage quota exceeded"),
            Error::Internal(msg) => write!(f, "internal error: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        use std::io::ErrorKind as K;
        match e.kind() {
            K::NotFound => Error::NotFound(e.to_string()),
            K::PermissionDenied | K::ReadOnlyFilesystem => Error::PermissionDenied,
            K::StorageFull | K::QuotaExceeded | K::FileTooLarge => Error::Quota,
            _ => Error::Io(e.to_string()),
        }
    }
}

/// Where a [`Handle`] points.
#[derive(Clone)]
pub(crate) enum Location {
    /// A file in a [`crate::memory::MemoryStore`].
    Memory(u64),
    /// A path on disk.
    #[cfg(not(target_arch = "wasm32"))]
    Path(std::path::PathBuf),
    /// A `FileSystemFileHandle` (Chromium File System Access).
    #[cfg(target_arch = "wasm32")]
    Web(wasm_bindgen::JsValue),
    /// Only a name: a dropped file, an `<input type=file>` pick, a download.
    Detached,
}

pub(crate) struct HandleInner {
    pub(crate) name: String,
    pub(crate) location_hint: Option<String>,
    pub(crate) location: Location,
}

/// An opaque reference to a file the user opened or saved. Cheap to clone;
/// `Debug` prints the name only.
#[derive(Clone)]
pub struct Handle(pub(crate) Rc<HandleInner>);

impl Handle {
    pub(crate) fn new(name: impl Into<String>, location_hint: Option<String>, location: Location) -> Self {
        Handle(Rc::new(HandleInner { name: name.into(), location_hint, location }))
    }

    /// A Handle that carries only a name and cannot be saved in place — e.g.
    /// for a Document received as bytes. Saving it behaves as Save As.
    pub fn detached(name: impl Into<String>) -> Self {
        Handle::new(name, None, Location::Detached)
    }

    /// The file name, e.g. `coaster.knot`.
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// The containing folder for display (`~/Designs` on native); `None` on web.
    pub fn location_hint(&self) -> Option<String> {
        self.0.location_hint.clone()
    }

    /// Whether `save` can overwrite the file: a native path, a web
    /// `FileSystemFileHandle`, or a memory file.
    pub fn can_save_in_place(&self) -> bool {
        !matches!(self.0.location, Location::Detached)
    }

    pub(crate) fn location(&self) -> &Location {
        &self.0.location
    }

    /// The path of a native Handle.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn path(&self) -> Option<&std::path::Path> {
        match &self.0.location {
            Location::Path(p) => Some(p),
            _ => None,
        }
    }
}

impl fmt::Debug for Handle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Handle").field(&self.0.name).finish()
    }
}

impl PartialEq for Handle {
    /// Two Handles are equal when they point at the same file (same memory id,
    /// same path, the same JS handle object); detached Handles compare by name.
    fn eq(&self, other: &Self) -> bool {
        match (&self.0.location, &other.0.location) {
            (Location::Memory(a), Location::Memory(b)) => a == b,
            #[cfg(not(target_arch = "wasm32"))]
            (Location::Path(a), Location::Path(b)) => a == b,
            #[cfg(target_arch = "wasm32")]
            (Location::Web(a), Location::Web(b)) => js_sys::Object::is(a, b),
            (Location::Detached, Location::Detached) => self.0.name == other.0.name,
            _ => false,
        }
    }
}

/// The result of opening or importing a file.
#[derive(Clone, Debug, PartialEq)]
pub struct Opened {
    /// File contents.
    pub bytes: Vec<u8>,
    /// Where it came from, when it can be saved back to (or reopened from).
    pub handle: Option<Handle>,
    /// File name.
    pub name: String,
    /// MIME type reported by the platform or guessed from the extension.
    pub mime: Option<String>,
}

#[derive(Clone)]
pub(crate) enum FileSource {
    Bytes {
        name: String,
        bytes: Vec<u8>,
        mime: Option<String>,
    },
    #[cfg(not(target_arch = "wasm32"))]
    Path(std::path::PathBuf),
    #[cfg(target_arch = "wasm32")]
    WebFile(web_sys::File),
    #[cfg(target_arch = "wasm32")]
    WebHandle(wasm_bindgen::JsValue),
}

impl fmt::Debug for FileSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileSource::Bytes { name, bytes, .. } => write!(f, "Bytes({name:?}, {} B)", bytes.len()),
            #[cfg(not(target_arch = "wasm32"))]
            FileSource::Path(p) => write!(f, "Path({p:?})"),
            #[cfg(target_arch = "wasm32")]
            FileSource::WebFile(file) => write!(f, "WebFile({:?})", file.name()),
            #[cfg(target_arch = "wasm32")]
            FileSource::WebHandle(_) => f.write_str("WebHandle"),
        }
    }
}

/// A file handed to the app by the OS file association or the PWA `launchQueue`.
#[derive(Clone, Debug)]
pub struct LaunchFile(pub(crate) FileSource);

/// A file from a drag-drop event.
#[derive(Clone, Debug)]
pub struct DroppedFile(pub(crate) FileSource);

macro_rules! file_ctors {
    ($t:ident) => {
        impl $t {
            /// From bytes already in memory (no Handle: the result cannot be saved in place).
            pub fn bytes(name: impl Into<String>, bytes: Vec<u8>, mime: Option<String>) -> Self {
                $t(FileSource::Bytes { name: name.into(), bytes, mime })
            }

            /// From a native path (argv, tao `FileDrop`); saved in place.
            #[cfg(not(target_arch = "wasm32"))]
            pub fn path(path: impl Into<std::path::PathBuf>) -> Self {
                $t(FileSource::Path(path.into()))
            }

            /// From a `web_sys::File` (a `DataTransfer` item); no Handle.
            #[cfg(target_arch = "wasm32")]
            pub fn web_file(file: web_sys::File) -> Self {
                $t(FileSource::WebFile(file))
            }

            /// From a `FileSystemFileHandle` (`launchQueue`, Chromium
            /// `DataTransferItem.getAsFileSystemHandle()`); saved in place.
            #[cfg(target_arch = "wasm32")]
            pub fn web_handle(handle: wasm_bindgen::JsValue) -> Self {
                $t(FileSource::WebHandle(handle))
            }
        }
    };
}
file_ctors!(LaunchFile);
file_ctors!(DroppedFile);

/// How [`crate::DocumentStore::open`] obtains the file.
#[derive(Clone, Debug)]
pub enum OpenHint {
    /// Show the open picker.
    Dialog {
        /// Accepted types.
        filter: FileFilter,
    },
    /// OS file association / PWA `launchQueue`.
    Launch(LaunchFile),
    /// A drag-drop event.
    Dropped(DroppedFile),
    /// Reopen an entry of the recent list.
    Recent(RecentEntry),
}

/// File types accepted by a picker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileFilter {
    /// Human label (`Knotwork document`).
    pub label: &'static str,
    /// Extensions without the dot.
    pub extensions: &'static [&'static str],
    /// MIME types (`image/*` allowed).
    pub mimes: &'static [&'static str],
}

/// The MIME type of a `.knot` Document.
pub const KNOT_MIME: &str = "application/vnd.knot+json";

/// `.knot` Documents.
pub const KNOT_FILTER: FileFilter =
    FileFilter { label: "Knotwork document", extensions: &["knot"], mimes: &[KNOT_MIME] };

/// Reference images for an underlay (A10).
pub const UNDERLAY_FILTER: FileFilter = FileFilter {
    label: "Image",
    extensions: &["svg", "png", "jpg", "jpeg"],
    mimes: &["image/svg+xml", "image/png", "image/jpeg"],
};

impl FileFilter {
    /// Whether `name` has one of the filter's extensions (case-insensitive).
    pub fn accepts_name(&self, name: &str) -> bool {
        match extension(name) {
            Some(ext) => self.extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)),
            None => false,
        }
    }

    /// A filter for exporting a file of the given MIME type and name.
    pub(crate) fn for_export(name: &str, mime: &str) -> (String, Vec<String>) {
        let mut exts: Vec<String> = Vec::new();
        if let Some(ext) = extension(name) {
            exts.push(ext.to_ascii_lowercase());
        }
        for e in extensions_for_mime(mime) {
            if !exts.iter().any(|x| x == e) {
                exts.push((*e).to_owned());
            }
        }
        let label = match exts.first() {
            Some(e) => format!("{} file", e.to_ascii_uppercase()),
            None => "File".to_owned(),
        };
        (label, exts)
    }
}

pub(crate) fn extension(name: &str) -> Option<&str> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    base.rsplit_once('.').map(|(_, e)| e).filter(|e| !e.is_empty())
}

const MIMES: &[(&str, &str)] = &[
    ("knot", KNOT_MIME),
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("pdf", "application/pdf"),
    ("dxf", "image/vnd.dxf"),
    ("json", "application/json"),
    ("3mf", "model/3mf"),
    ("stl", "model/stl"),
    ("glb", "model/gltf-binary"),
    ("tex", "application/x-tex"),
    ("txt", "text/plain"),
];

/// The MIME type for a file name, from its extension.
pub fn mime_for_name(name: &str) -> Option<&'static str> {
    let ext = extension(name)?;
    MIMES.iter().find(|(e, _)| e.eq_ignore_ascii_case(ext)).map(|(_, m)| *m)
}

pub(crate) fn extensions_for_mime(mime: &str) -> Vec<&'static str> {
    MIMES.iter().filter(|(_, m)| m.eq_ignore_ascii_case(mime)).map(|(e, _)| *e).collect()
}

/// The outcome of `save` / `save_as`.
#[derive(Clone, Debug, PartialEq)]
pub enum SaveOutcome {
    /// Written to the file the Handle points at (possibly a new Handle after Save As).
    InPlace(Handle),
    /// Handed to the browser as a download; the browser may rename it.
    Downloaded {
        /// The name offered to the browser.
        name: String,
    },
    /// The user cancelled the picker.
    Cancelled,
}

/// The outcome of `export`.
#[derive(Clone, Debug, PartialEq)]
pub enum ExportOutcome {
    /// Written to a user-chosen file.
    Saved(Handle),
    /// Handed to the browser as a download.
    Downloaded {
        /// The name offered to the browser.
        name: String,
    },
    /// The user cancelled the picker.
    Cancelled,
}

/// The outcome of a print request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum PrintOutcome {
    /// The browser print dialog was shown.
    Dialog,
    /// The PDF was opened in a viewer (system viewer, or a new tab on Safari);
    /// the user prints from there.
    OpenedViewer,
    /// Printing is not available.
    Unsupported,
}

/// The outcome of a share request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ShareOutcome {
    /// The system share sheet completed.
    Shared,
    /// The URL was copied to the clipboard ("Link copied").
    Copied,
    /// Neither sharing nor copying is available.
    Unsupported,
}

/// An autosave slot: the Document id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SlotId(pub String);

impl SlotId {
    /// A slot for the given Document id.
    pub fn new(id: impl Into<String>) -> Self {
        SlotId(id.into())
    }

    /// The id as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// A file-name-safe form of the id: `[A-Za-z0-9_-]` kept, anything else
    /// hex-escaped as `.xx` (so distinct ids never collide).
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(crate) fn file_stem(&self) -> String {
        let mut s = String::with_capacity(self.0.len());
        for b in self.0.bytes() {
            if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' {
                s.push(b as char);
            } else {
                s.push_str(&format!(".{b:02x}"));
            }
        }
        if s.is_empty() {
            s.push_str(".empty");
        }
        s
    }
}

impl fmt::Display for SlotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An autosaved Document.
#[derive(Clone, Debug, PartialEq)]
pub struct Recovered {
    /// The autosaved bytes.
    pub bytes: Vec<u8>,
    /// When it was autosaved.
    pub saved_at: Option<Timestamp>,
    /// The Document's file name at the time.
    pub origin_name: String,
    /// The file it was opened from, if any (native path; Chromium handle).
    pub origin: Option<Handle>,
}

/// A listing entry for an autosave slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotInfo {
    /// The slot.
    pub slot: SlotId,
    /// The Document's file name at the time.
    pub origin_name: String,
    /// When it was autosaved.
    pub saved_at: Option<Timestamp>,
    /// Bytes stored.
    pub size: usize,
}

/// An entry of the recent-files list.
#[derive(Clone, Debug, PartialEq)]
pub struct RecentEntry {
    /// File name.
    pub name: String,
    /// The file (native path, Chromium handle); `None` for name-only web entries.
    pub handle: Option<Handle>,
    /// When it was last opened or saved.
    pub last_opened: Option<Timestamp>,
    /// Containing folder for display.
    pub location_hint: Option<String>,
    /// The file is known to be gone (native: the path no longer exists) — shown greyed.
    pub missing: bool,
}

/// What the running platform can do; read once at start (A18), with per-call
/// outcomes telling the app what actually happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Capabilities {
    /// `save` can overwrite the opened file (native; Chromium FS Access).
    pub save_in_place: bool,
    /// Save As shows a picker (otherwise it downloads).
    pub save_as_dialog: bool,
    /// An open picker exists.
    pub open_dialog: bool,
    /// Autosave slots are available.
    pub autosave: bool,
    /// Recent entries keep a reopenable Handle (native paths; Chromium handles).
    pub recent_handles: bool,
    /// Text can be written to the clipboard.
    pub clipboard_text: bool,
    /// `image/svg+xml` can be written (otherwise SVG goes as text: "Copy SVG code").
    pub clipboard_svg: bool,
    /// `image/png` (or a native image) can be written.
    pub clipboard_png: bool,
    /// Text can be read from the clipboard.
    pub clipboard_read: bool,
    /// The print dialog appears over the PDF in place (false: a viewer or tab opens).
    pub print_pdf_inline: bool,
    /// The current page can be printed (`window.print()`).
    pub print_page: bool,
    /// A system share sheet exists.
    pub share_sheet: bool,
    /// The app works offline.
    pub offline: bool,
    /// `.knot` files can be opened from the OS (association / `launchQueue`).
    pub file_association: bool,
    /// Files can be dropped onto the app.
    pub drag_drop: bool,
}

impl Capabilities {
    /// Every capability on.
    pub const ALL: Capabilities = Capabilities {
        save_in_place: true,
        save_as_dialog: true,
        open_dialog: true,
        autosave: true,
        recent_handles: true,
        clipboard_text: true,
        clipboard_svg: true,
        clipboard_png: true,
        clipboard_read: true,
        print_pdf_inline: true,
        print_page: true,
        share_sheet: true,
        offline: true,
        file_association: true,
        drag_drop: true,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_stems_are_injective_and_safe() {
        assert_eq!(SlotId::new("abc-DEF_1").file_stem(), "abc-DEF_1");
        assert_eq!(SlotId::new("a/b").file_stem(), "a.2fb");
        assert_ne!(SlotId::new("a.2fb").file_stem(), SlotId::new("a/b").file_stem());
        assert_eq!(SlotId::new("").file_stem(), ".empty");
    }

    #[test]
    fn mimes_and_filters() {
        assert_eq!(mime_for_name("a.KNOT"), Some(KNOT_MIME));
        assert_eq!(mime_for_name("x"), None);
        assert!(KNOT_FILTER.accepts_name("lid.knot"));
        assert!(!KNOT_FILTER.accepts_name("lid.svg"));
        assert!(UNDERLAY_FILTER.accepts_name("Sketch.JPG"));
        let (label, exts) = FileFilter::for_export("coaster_lightburn_89mm.svg", "image/svg+xml");
        assert_eq!(label, "SVG file");
        assert_eq!(exts, ["svg"]);
        let (_, exts) = FileFilter::for_export("a", "image/jpeg");
        assert_eq!(exts, ["jpg", "jpeg"]);
    }

    #[test]
    fn io_errors_map() {
        let e: Error = std::io::Error::from(std::io::ErrorKind::PermissionDenied).into();
        assert_eq!(e, Error::PermissionDenied);
        let e: Error = std::io::Error::from(std::io::ErrorKind::NotFound).into();
        assert!(matches!(e, Error::NotFound(_)));
    }
}
