//! The contract suites against every implementation available natively.

use knotwork_platform::contract::{run_clipboard, run_document_store, run_prefs};
use knotwork_platform::memory::{MemoryClipboard, MemoryPrefs, MemoryStore};
use knotwork_platform::{Capabilities, Platform};
use pollster::block_on;

#[test]
fn memory_store_in_place() {
    let store = MemoryStore::new();
    block_on(run_document_store(&store, &*store.dialogs(), &Capabilities::ALL));
    assert_eq!(store.dialogs().pending(), 0, "every scripted answer was consumed");
}

#[test]
fn memory_store_downloading() {
    let store = MemoryStore::downloading();
    let caps = Capabilities { save_in_place: false, save_as_dialog: false, recent_handles: false, ..Capabilities::ALL };
    block_on(run_document_store(&store, &*store.dialogs(), &caps));
    assert_eq!(store.dialogs().pending(), 0);
    let names: Vec<_> = store.downloads().into_iter().map(|d| d.name).collect();
    assert_eq!(names, ["copy.knot", "dropped.knot", "coaster_lightburn_89mm.svg"]);
    assert_eq!(store.downloads()[2].mime, "image/svg+xml");
}

#[test]
fn memory_platform_store() {
    let p = Platform::memory();
    // `Platform::memory()` hides the concrete store, so drive a fresh one with the same caps.
    let store = MemoryStore::new();
    block_on(run_document_store(&store, &*store.dialogs(), &p.caps));
}

#[test]
fn memory_prefs_and_clipboard() {
    run_prefs(&MemoryPrefs::default());
    block_on(run_clipboard(&MemoryClipboard::default()));
    run_prefs(&*Platform::memory().prefs);
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::rc::Rc;

    use knotwork_platform::native::{self, NativePrefs, NativeStore, ScriptedDialogs};

    #[test]
    fn native_store_in_temp_dir() {
        let tmp = tempfile::tempdir().unwrap();
        let dialogs = Rc::new(ScriptedDialogs::new(tmp.path().join("Designs")));
        let store = NativeStore::new(tmp.path().join("data"), dialogs.clone());
        block_on(run_document_store(&store, &*dialogs, &native::CAPABILITIES));
        // A second store over the same directories sees the same persisted state.
        let again = NativeStore::new(tmp.path().join("data"), dialogs.clone());
        assert!(block_on(knotwork_platform::DocumentStore::recent(&again)).unwrap().is_empty());
    }

    #[test]
    fn native_prefs() {
        let tmp = tempfile::tempdir().unwrap();
        let prefs = NativePrefs::open(tmp.path());
        run_prefs(&prefs);
    }

    /// Needs a display server and touches the user's clipboard: run with `--ignored`.
    #[test]
    #[ignore]
    fn native_clipboard() {
        block_on(run_clipboard(&native::NativeClipboard::new()));
    }
}
