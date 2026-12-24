//! Platform shims for Knotwork: the editor talks
//! to small capability traits — [`DocumentStore`], [`Clipboard`], [`Printer`],
//! [`Share`], [`Prefs`], [`Clock`] — and adapts its UI to the
//! [`Capabilities`] the [`Platform`] reports, so the app never branches on
//! `cfg(target_arch)`.
//!
//! | module | target | backing |
//! |---|---|---|
//! | `native` | Windows, macOS, Linux | `rfd` dialogs, atomic `std::fs` writes, `arboard`, `open` |
//! | `web` | `wasm32` | File System Access → `<a download>`, IndexedDB, `navigator.clipboard`, Web Share |
//! | `memory` | all | in-memory fakes with scripted dialogs, for tests |
//!
//! Nothing here touches the network: the only URLs produced are
//! share links the user asks for, with the Compact code in the fragment.
//!
//! ```
//! use knotwork_platform::{DocumentStore, KNOT_FILTER, OpenHint, Platform, contract::DialogScript, memory::MemoryStore};
//!
//! let store = MemoryStore::new();
//! store.dialogs().pick("plait.knot", b"{}");
//! let opened = pollster::block_on(store.open(OpenHint::Dialog { filter: KNOT_FILTER })).unwrap().unwrap();
//! assert_eq!(opened.name, "plait.knot");
//! assert!(opened.handle.unwrap().can_save_in_place());
//!
//! let platform = Platform::memory();
//! assert!(platform.caps.save_in_place);
//! assert_eq!(platform.share.url("K10203000093"), "https://studio.knotwork.cc/#k=K10203000093");
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::rc::Rc;

pub mod contract;
mod incoming;
pub mod memory;
#[cfg(not(target_arch = "wasm32"))]
pub mod native;
mod qr;
mod store_common;
mod traits;
mod types;
#[cfg(target_arch = "wasm32")]
pub mod web;

pub use incoming::{Incoming, classify};
pub use qr::{QR_MODULE_PX, QR_QUIET_ZONE, qr_svg};
pub use store_common::{MAX_RECENT, MAX_SLOT_BYTES, MAX_SLOTS};
pub use traits::{Clipboard, Clock, DEFAULT_SHARE_BASE, DocumentStore, Prefs, Printer, Share, pref_keys};
pub use types::{
    Capabilities, DroppedFile, Error, ExportOutcome, FileFilter, Handle, KNOT_FILTER, KNOT_MIME, LaunchFile, OpenHint,
    Opened, PrintOutcome, RecentEntry, Recovered, Result, SaveOutcome, ShareOutcome, SlotId, SlotInfo, Timestamp,
    UNDERLAY_FILTER, mime_for_name,
};

/// Everything the app needs from the host, provided once at the root.
#[derive(Clone)]
pub struct Platform {
    /// Files, autosave and recent.
    pub store: Rc<dyn DocumentStore>,
    /// The clipboard.
    pub clipboard: Rc<dyn Clipboard>,
    /// Printing.
    pub printer: Rc<dyn Printer>,
    /// Share links.
    pub share: Rc<dyn Share>,
    /// Preferences.
    pub prefs: Rc<dyn Prefs>,
    /// Time and locale.
    pub clock: Rc<dyn Clock>,
    /// What this platform can do.
    pub caps: Capabilities,
}

impl Platform {
    /// The implementation for the compilation target, with feature detection
    /// on web. The only `cfg(target_arch)` branch the app depends on.
    pub fn detect() -> Platform {
        #[cfg(target_arch = "wasm32")]
        {
            web::detect()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            native::detect()
        }
    }

    /// In-memory fakes with every capability on (tests, previews).
    pub fn memory() -> Platform {
        let clipboard = Rc::new(memory::MemoryClipboard::default());
        let prefs: Rc<dyn Prefs> = Rc::new(memory::MemoryPrefs::default());
        let clock: Rc<dyn Clock> = Rc::new(memory::ManualClock::default());
        Platform {
            store: Rc::new(memory::MemoryStore::new().with_clock(clock.clone()).with_prefs(prefs.clone())),
            share: Rc::new(memory::MemoryShare::new(DEFAULT_SHARE_BASE, clipboard.clone())),
            clipboard,
            printer: Rc::new(memory::MemoryPrinter::default()),
            prefs,
            clock,
            caps: Capabilities::ALL,
        }
    }
}

impl std::fmt::Debug for Platform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Platform").field("caps", &self.caps).finish_non_exhaustive()
    }
}
