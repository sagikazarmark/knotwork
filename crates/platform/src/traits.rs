//! The capability traits. All async methods are `!Send`
//! (`#[async_trait(?Send)]`) so the app can hold `Rc<dyn Trait>`.

use async_trait::async_trait;

use crate::types::*;

/// Opening, saving, exporting, autosave slots and the recent list.
#[async_trait(?Send)]
pub trait DocumentStore {
    /// Opens a file; `Ok(None)` when the user cancelled the picker. Every
    /// successful open of a file with a name updates the recent list.
    async fn open(&self, hint: OpenHint) -> Result<Option<Opened>>;
    /// Overwrites the file behind `handle`. A Handle that cannot be saved in
    /// place behaves as `save_as(handle.name())`.
    async fn save(&self, handle: &Handle, bytes: &[u8]) -> Result<SaveOutcome>;
    /// Asks for a new location (pre-filled with `suggested`) and writes there;
    /// downloads when no save picker exists.
    async fn save_as(&self, suggested: &str, bytes: &[u8]) -> Result<SaveOutcome>;
    /// Writes an autosave slot (cap 10 slots, oldest evicted; 20 MB each, else `Quota`).
    async fn autosave(&self, slot: SlotId, bytes: &[u8], origin: Option<&Handle>, name: &str) -> Result<()>;
    /// Reads an autosave slot.
    async fn recover(&self, slot: SlotId) -> Result<Option<Recovered>>;
    /// Lists autosave slots, most recently written first.
    async fn list_recoverable(&self) -> Result<Vec<SlotInfo>>;
    /// Deletes an autosave slot; absent slots are not an error.
    async fn clear_slot(&self, slot: SlotId) -> Result<()>;
    /// The recent list, most recent first, at most 20 entries.
    async fn recent(&self) -> Result<Vec<RecentEntry>>;
    /// Removes one entry, or all of them with `None`.
    async fn forget_recent(&self, entry: Option<&RecentEntry>) -> Result<()>;
    /// Picks a non-Document file (an underlay image); does not touch the recent list.
    async fn import_file(&self, filter: &FileFilter) -> Result<Option<Opened>>;
    /// Writes an Artifact to a user-chosen location or downloads it; does not
    /// touch the recent list.
    async fn export(&self, suggested: &str, mime: &str, bytes: &[u8]) -> Result<ExportOutcome>;
}

/// The system clipboard.
#[async_trait(?Send)]
pub trait Clipboard {
    /// Writes plain text.
    async fn write_text(&self, text: &str) -> Result<()>;
    /// Writes SVG markup as `image/svg+xml` plus `text/plain` where possible,
    /// otherwise as text only (see [`Capabilities::clipboard_svg`]).
    async fn write_svg(&self, svg: &str) -> Result<()>;
    /// Writes a PNG image.
    async fn write_png(&self, png: &[u8]) -> Result<()>;
    /// Reads text (a pasted Compact code or link); `None` when the clipboard holds no text.
    async fn read_text(&self) -> Result<Option<String>>;
}

/// Hands PDFs to the OS or browser for printing.
#[async_trait(?Send)]
pub trait Printer {
    /// Prints a true-scale PDF (shows a dialog or opens a viewer).
    async fn print_pdf(&self, pdf: &[u8], title: &str) -> Result<PrintOutcome>;
    /// `window.print()` on web; `Unsupported` natively.
    async fn print_current_page(&self) -> Result<PrintOutcome>;
}

/// Share links.
#[async_trait(?Send)]
pub trait Share {
    /// `<base>#k=<code>` for a Compact code; the fragment never reaches a server.
    fn url(&self, code: &str) -> String;
    /// Shares via the system sheet where available, otherwise copies `url`.
    async fn share(&self, title: &str, text: &str, url: &str) -> Result<ShareOutcome>;
}

/// A small string key–value store for preferences (localStorage / `prefs.json`).
pub trait Prefs {
    /// The value of `key`.
    fn get(&self, key: &str) -> Option<String>;
    /// Sets `key`, persisting immediately.
    fn set(&self, key: &str, value: &str) -> Result<()>;
    /// Removes `key`; absent keys are not an error.
    fn remove(&self, key: &str) -> Result<()>;
}

/// Time and locale.
pub trait Clock {
    /// Unix milliseconds; `None` when no clock is available (tests).
    fn now(&self) -> Option<Timestamp>;
    /// A BCP 47 language tag such as `en-GB`: the most preferred of
    /// [`locales`](Self::locales).
    fn locale(&self) -> String;
    /// The user's language preferences, most preferred first (BCP 47 tags) —
    /// the browser's `navigator.languages`; a platform with one locale lists it
    /// alone.
    fn locales(&self) -> Vec<String> {
        vec![self.locale()]
    }
}

/// Pref keys read by the platform implementations.
pub mod pref_keys {
    /// `"false"` disables writing the recent list (privacy, A8).
    pub const RECENT_ENABLED: &str = "recent.enabled";
    /// Base URL for share links on native.
    pub const SHARE_BASE_URL: &str = "share.base_url";
}

/// The default share base URL on native, overridable by [`pref_keys::SHARE_BASE_URL`].
pub const DEFAULT_SHARE_BASE: &str = knotwork_format::compact::DEFAULT_SHARE_BASE;

pub(crate) fn recent_enabled(prefs: Option<&dyn Prefs>) -> bool {
    prefs.and_then(|p| p.get(pref_keys::RECENT_ENABLED)).is_none_or(|v| v != "false")
}
