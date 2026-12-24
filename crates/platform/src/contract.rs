//! Conformance suites every implementation must pass.
//!
//! Each suite is an `async fn` that panics on the first violated rule, so it
//! can run under any executor (`pollster::block_on` natively,
//! `wasm-bindgen-test` in a browser). Stores are driven through a
//! [`DialogScript`] that queues the user's picker answers.
//!
//! ```
//! use knotwork_platform::{Capabilities, contract, memory::MemoryStore};
//!
//! let store = MemoryStore::new();
//! pollster::block_on(contract::run_document_store(&store, &*store.dialogs(), &Capabilities::ALL));
//! ```

use crate::store_common::{MAX_RECENT, MAX_SLOT_BYTES, MAX_SLOTS};
use crate::traits::{Clipboard, DocumentStore, Prefs};
use crate::types::*;

/// Scripts the answers of the next pickers a store shows, in order.
pub trait DialogScript {
    /// The next open/import picker returns a file `name` with `bytes`
    /// (implementations create the file where their store can read it).
    fn pick(&self, name: &str, bytes: &[u8]);
    /// The next save picker chooses a file called `name`.
    fn choose_save(&self, name: &str);
    /// The next picker is dismissed.
    fn cancel(&self);
}

const DOC_A: &[u8] = br#"{"format_version":"1.0.0","a":1}"#;
const DOC_B: &[u8] = br#"{"format_version":"1.0.0","b":2}"#;
const DOC_C: &[u8] = br#"{"format_version":"1.0.0","c":3}"#;
const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg"/>"#;

fn knot_dialog() -> OpenHint {
    OpenHint::Dialog { filter: KNOT_FILTER }
}

async fn recent_names(store: &dyn DocumentStore) -> Vec<String> {
    store.recent().await.expect("recent").into_iter().map(|e| e.name).collect()
}

async fn reopen(store: &dyn DocumentStore, entry: RecentEntry) -> Opened {
    store.open(OpenHint::Recent(entry)).await.expect("open recent").expect("recent open is never cancelled")
}

/// The [`DocumentStore`] suite. `caps` tells the suite whether Save As shows a
/// picker (`save_as_dialog`) or downloads, and whether Handles save in place.
/// The store's recent list and autosave slots are cleared first.
pub async fn run_document_store(store: &dyn DocumentStore, script: &dyn DialogScript, caps: &Capabilities) {
    // Fresh state.
    store.forget_recent(None).await.expect("forget_recent(None)");
    for s in store.list_recoverable().await.expect("list_recoverable") {
        store.clear_slot(s.slot).await.expect("clear_slot");
    }
    assert!(store.recent().await.unwrap().is_empty(), "recent empty after forget_recent(None)");
    assert!(store.list_recoverable().await.unwrap().is_empty(), "no slots after clearing");

    cancellation(store, script, caps).await;
    let handle = open_save_round_trip(store, script, caps).await;
    save_as_updates_handle(store, script, caps, handle.as_ref()).await;
    detached_save(store, script, caps).await;
    dropped(store).await;
    recent_order_and_cap(store, script).await;
    autosave(store).await;
    export(store, script, caps).await;
}

async fn cancellation(store: &dyn DocumentStore, script: &dyn DialogScript, caps: &Capabilities) {
    script.cancel();
    assert_eq!(store.open(knot_dialog()).await.expect("cancelled open is Ok"), None, "cancelled open → None");
    script.cancel();
    assert_eq!(store.import_file(&UNDERLAY_FILTER).await.expect("cancelled import is Ok"), None);
    if caps.save_as_dialog {
        script.cancel();
        assert_eq!(store.save_as("a.knot", DOC_A).await.unwrap(), SaveOutcome::Cancelled);
        script.cancel();
        assert_eq!(store.export("a.svg", "image/svg+xml", SVG).await.unwrap(), ExportOutcome::Cancelled);
    }
    assert!(store.recent().await.unwrap().is_empty(), "cancelled operations leave the recent list alone");
}

async fn open_save_round_trip(
    store: &dyn DocumentStore,
    script: &dyn DialogScript,
    caps: &Capabilities,
) -> Option<Handle> {
    script.pick("plait.knot", DOC_A);
    let opened = store.open(knot_dialog()).await.expect("open").expect("picked");
    assert_eq!(opened.bytes, DOC_A);
    assert_eq!(opened.name, "plait.knot");
    assert_eq!(opened.mime.as_deref(), Some(KNOT_MIME));
    assert_eq!(recent_names(store).await, ["plait.knot"], "open adds to recent");

    match opened.handle.filter(|h| h.can_save_in_place()) {
        Some(h) if caps.save_in_place => {
            assert_eq!(h.name(), "plait.knot");
            let out = store.save(&h, DOC_B).await.expect("save");
            assert_eq!(out, SaveOutcome::InPlace(h.clone()), "save keeps the Handle");
            let entry = store.recent().await.unwrap().remove(0);
            assert_eq!(entry.handle.as_ref(), Some(&h));
            assert!(!entry.missing);
            let again = reopen(store, entry).await;
            assert_eq!(again.bytes, DOC_B, "open after save returns the saved bytes");
            assert_eq!(again.handle.as_ref(), Some(&h));
            Some(h)
        }
        _ => {
            assert!(!caps.save_in_place || !caps.save_as_dialog, "a picker-capable store returned no writable Handle");
            None
        }
    }
}

async fn save_as_updates_handle(
    store: &dyn DocumentStore,
    script: &dyn DialogScript,
    caps: &Capabilities,
    original: Option<&Handle>,
) {
    if caps.save_as_dialog {
        script.choose_save("copy.knot");
        let out = store.save_as("plait.knot", DOC_C).await.expect("save_as");
        let SaveOutcome::InPlace(h) = out else { panic!("save_as with a picker → InPlace, got {out:?}") };
        assert_eq!(h.name(), "copy.knot", "the chosen name wins over the suggestion");
        assert!(h.can_save_in_place());
        if let Some(orig) = original {
            assert_ne!(&h, orig, "save_as yields a new Handle");
        }
        assert_eq!(recent_names(store).await[..2], ["copy.knot", "plait.knot"], "save_as adds to recent first");
        let entry = store.recent().await.unwrap().remove(0);
        assert_eq!(reopen(store, entry).await.bytes, DOC_C);
        if let Some(orig) = original {
            let entry = store.recent().await.unwrap().into_iter().find(|e| e.handle.as_ref() == Some(orig)).unwrap();
            assert_eq!(reopen(store, entry).await.bytes, DOC_B, "save_as leaves the original file alone");
        }
    } else {
        let out = store.save_as("copy.knot", DOC_C).await.expect("save_as");
        assert_eq!(out, SaveOutcome::Downloaded { name: "copy.knot".into() });
        assert_eq!(recent_names(store).await[0], "copy.knot", "a download still updates recent");
    }
}

async fn detached_save(store: &dyn DocumentStore, script: &dyn DialogScript, caps: &Capabilities) {
    let detached = Handle::detached("dropped.knot");
    assert!(!detached.can_save_in_place());
    if caps.save_as_dialog {
        script.choose_save("dropped-saved.knot");
        let out = store.save(&detached, DOC_A).await.expect("save detached");
        let SaveOutcome::InPlace(h) = out else { panic!("detached save behaves as save_as, got {out:?}") };
        assert_eq!(h.name(), "dropped-saved.knot");
    } else {
        let out = store.save(&detached, DOC_A).await.expect("save detached");
        assert_eq!(out, SaveOutcome::Downloaded { name: "dropped.knot".into() }, "downloads with the same name");
    }
}

async fn dropped(store: &dyn DocumentStore) {
    let file = DroppedFile::bytes("drop.knot", DOC_A.to_vec(), None);
    let opened = store.open(OpenHint::Dropped(file)).await.expect("drop").expect("drops are never cancelled");
    assert_eq!(opened.bytes, DOC_A);
    assert_eq!(opened.name, "drop.knot");
    assert_eq!(opened.mime.as_deref(), Some(KNOT_MIME), "mime guessed from the extension");
    assert!(opened.handle.as_ref().is_none_or(|h| !h.can_save_in_place()), "dropped bytes cannot be saved in place");
    let launched = LaunchFile::bytes("launch.svg", SVG.to_vec(), Some("image/svg+xml".into()));
    let opened = store.open(OpenHint::Launch(launched)).await.unwrap().unwrap();
    assert_eq!(opened.mime.as_deref(), Some("image/svg+xml"));
}

async fn recent_order_and_cap(store: &dyn DocumentStore, script: &dyn DialogScript) {
    store.forget_recent(None).await.unwrap();
    for i in 0..MAX_RECENT + 5 {
        script.pick(&format!("f{i:02}.knot"), DOC_A);
        store.open(knot_dialog()).await.unwrap().expect("picked");
    }
    let names = recent_names(store).await;
    let expected: Vec<String> = (5..MAX_RECENT + 5).rev().map(|i| format!("f{i:02}.knot")).collect();
    assert_eq!(names, expected, "recent is capped at {MAX_RECENT}, most recent first");

    // Reopening an entry moves it to the front without duplicating it.
    let entry = store.recent().await.unwrap().into_iter().find(|e| e.name == "f10.knot").unwrap();
    if entry.handle.is_some() {
        reopen(store, entry).await;
    } else {
        script.pick("f10.knot", DOC_A);
        store.open(knot_dialog()).await.unwrap().unwrap();
    }
    let names = recent_names(store).await;
    assert_eq!(names[0], "f10.knot");
    assert_eq!(names.len(), MAX_RECENT);
    assert_eq!(names.iter().filter(|n| *n == "f10.knot").count(), 1, "no duplicates");
    let stamps: Vec<_> = store.recent().await.unwrap().iter().map(|e| e.last_opened).collect();
    if stamps.iter().all(Option::is_some) {
        assert!(stamps.windows(2).all(|w| w[0] >= w[1]), "last_opened descends: {stamps:?}");
    }

    let first = store.recent().await.unwrap().remove(0);
    store.forget_recent(Some(&first)).await.unwrap();
    let names = recent_names(store).await;
    assert_eq!(names.len(), MAX_RECENT - 1);
    assert!(!names.contains(&"f10.knot".to_owned()), "forget_recent(Some) removes the entry");
    store.forget_recent(None).await.unwrap();
    assert!(store.recent().await.unwrap().is_empty(), "forget_recent(None) clears");
}

async fn autosave(store: &dyn DocumentStore) {
    let a = SlotId::new("0b6f1c9e-2d4a-4f61-9a43-7f1d5b2c8e10");
    let b = SlotId::new("doc-b");
    let origin = Handle::detached("plait.knot");

    assert_eq!(store.recover(a.clone()).await.unwrap(), None, "unknown slot → None");
    store.autosave(a.clone(), DOC_A, Some(&origin), "plait.knot").await.expect("autosave");
    let r = store.recover(a.clone()).await.unwrap().expect("recover after autosave");
    assert_eq!(r.bytes, DOC_A);
    assert_eq!(r.origin_name, "plait.knot");

    store.autosave(a.clone(), DOC_B, None, "plait.knot").await.unwrap();
    let r = store.recover(a.clone()).await.unwrap().unwrap();
    assert_eq!(r.bytes, DOC_B, "autosave overwrites the slot");
    let list = store.list_recoverable().await.unwrap();
    assert_eq!(list.len(), 1, "one entry per slot");
    assert_eq!(list[0].slot, a);
    assert_eq!(list[0].size, DOC_B.len());
    assert_eq!(list[0].origin_name, "plait.knot");

    store.autosave(b.clone(), DOC_C, None, "untitled.knot").await.unwrap();
    let list = store.list_recoverable().await.unwrap();
    assert_eq!(list.iter().map(|s| s.slot.clone()).collect::<Vec<_>>(), [b.clone(), a.clone()], "most recent first");

    store.clear_slot(a.clone()).await.unwrap();
    assert_eq!(store.recover(a.clone()).await.unwrap(), None, "cleared slot → None");
    store.clear_slot(a.clone()).await.expect("clearing an absent slot is Ok");
    store.clear_slot(b.clone()).await.unwrap();
    assert!(store.list_recoverable().await.unwrap().is_empty());

    // Cap: the 11th slot evicts the oldest.
    let ids: Vec<SlotId> = (0..=MAX_SLOTS).map(|i| SlotId::new(format!("slot-{i}"))).collect();
    for id in &ids {
        store.autosave(id.clone(), id.as_str().as_bytes(), None, "n.knot").await.unwrap();
    }
    let list = store.list_recoverable().await.unwrap();
    assert_eq!(list.len(), MAX_SLOTS, "at most {MAX_SLOTS} slots");
    assert_eq!(list[0].slot, ids[MAX_SLOTS]);
    assert_eq!(store.recover(ids[0].clone()).await.unwrap(), None, "oldest slot evicted");
    assert_eq!(store.recover(ids[1].clone()).await.unwrap().unwrap().bytes, b"slot-1");

    // Rewriting an old slot makes it the newest.
    store.autosave(ids[1].clone(), b"again", None, "n.knot").await.unwrap();
    store.autosave(SlotId::new("slot-new"), b"new", None, "n.knot").await.unwrap();
    assert!(store.recover(ids[1].clone()).await.unwrap().is_some(), "a rewritten slot is not the oldest");
    assert_eq!(store.recover(ids[2].clone()).await.unwrap(), None);

    // Size cap.
    let big = vec![b' '; MAX_SLOT_BYTES + 1];
    assert_eq!(store.autosave(SlotId::new("big"), &big, None, "big.knot").await, Err(Error::Quota));
    assert_eq!(store.recover(SlotId::new("big")).await.unwrap(), None);

    for s in store.list_recoverable().await.unwrap() {
        store.clear_slot(s.slot).await.unwrap();
    }
}

async fn export(store: &dyn DocumentStore, script: &dyn DialogScript, caps: &Capabilities) {
    let before = recent_names(store).await;
    let name = "coaster_lightburn_89mm.svg";
    if caps.save_as_dialog {
        script.choose_save(name);
        let out = store.export(name, "image/svg+xml", SVG).await.expect("export");
        let ExportOutcome::Saved(h) = out else { panic!("export with a picker → Saved, got {out:?}") };
        assert_eq!(h.name(), name);
    } else {
        let out = store.export(name, "image/svg+xml", SVG).await.expect("export");
        assert_eq!(out, ExportOutcome::Downloaded { name: name.into() });
    }
    assert_eq!(recent_names(store).await, before, "export does not touch recent");

    script.pick("sketch.png", b"\x89PNG\r\n\x1a\n");
    let imported = store.import_file(&UNDERLAY_FILTER).await.unwrap().expect("picked");
    assert_eq!(imported.mime.as_deref(), Some("image/png"));
    assert_eq!(recent_names(store).await, before, "import does not touch recent");
}

/// The [`Prefs`] suite. Uses keys under `contract.`; removes them afterwards.
pub fn run_prefs(prefs: &dyn Prefs) {
    assert_eq!(prefs.get("contract.missing"), None);
    prefs.set("contract.units", "mm").unwrap();
    assert_eq!(prefs.get("contract.units").as_deref(), Some("mm"));
    prefs.set("contract.units", "in").unwrap();
    assert_eq!(prefs.get("contract.units").as_deref(), Some("in"), "set overwrites");
    prefs.set("contract.ünïcode", "tizedesvessző \"quoted\"\n").unwrap();
    assert_eq!(prefs.get("contract.ünïcode").as_deref(), Some("tizedesvessző \"quoted\"\n"));
    prefs.set("contract.empty", "").unwrap();
    assert_eq!(prefs.get("contract.empty").as_deref(), Some(""), "empty is not absent");
    prefs.remove("contract.units").unwrap();
    assert_eq!(prefs.get("contract.units"), None);
    prefs.remove("contract.units").expect("removing an absent key is Ok");
    prefs.remove("contract.ünïcode").unwrap();
    prefs.remove("contract.empty").unwrap();
}

/// The [`Clipboard`] suite (needs a real or fake clipboard; skip headless).
pub async fn run_clipboard(clipboard: &dyn Clipboard) {
    clipboard.write_text("K10203000093").await.expect("write_text");
    assert_eq!(clipboard.read_text().await.unwrap().as_deref(), Some("K10203000093"));
    let svg = std::str::from_utf8(SVG).unwrap();
    clipboard.write_svg(svg).await.expect("write_svg");
    assert_eq!(clipboard.read_text().await.unwrap().as_deref(), Some(svg), "SVG is readable as text");
}
