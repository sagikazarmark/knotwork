//! The asynchronous half of the lifecycle: open, save, autosave, recover and
//! the recent list as plain `async fn`s over a [`Platform`], so the Dioxus
//! layer only moves results into signals and the flows are tested with
//! `Platform::memory()` and scripted dialogs (`pollster::block_on`).

use knotwork_format::{Document, Layout};
use knotwork_platform::{
    Error, Incoming, KNOT_FILTER, OpenHint, Opened, Platform, RecentEntry, SaveOutcome, SlotId, SlotInfo,
};

use super::lifecycle::{Lifecycle, Origin, SavePlan, recovery_prompts};
use crate::i18n::{Msg, t};

/// A Document ready to load, with the lifecycle it starts in.
#[derive(Clone, Debug, PartialEq)]
pub struct Loaded {
    /// The Document.
    pub document: Document,
    /// Its lifecycle (id, origin).
    pub lifecycle: Lifecycle,
    /// Things to tell the user (migration notices, "opened the embedded Document").
    pub notices: Vec<String>,
}

/// Why opening produced no Document.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenError {
    /// The platform failed (Cancelled is silent).
    Platform(Error),
    /// An image without an embedded Document.
    Underlay(String),
    /// Not a Knotwork Document.
    Rejected(String),
}

impl OpenError {
    /// The toast text; `None` when nothing should be shown.
    pub fn message(&self) -> Option<String> {
        match self {
            OpenError::Platform(e) => platform_error(e),
            OpenError::Underlay(name) => Some(Msg::new("doc-underlay").arg("name", name.clone()).render()),
            OpenError::Rejected(reason) => Some(Msg::new("doc-rejected").arg("reason", reason.clone()).render()),
        }
    }
}

impl From<Error> for OpenError {
    fn from(e: Error) -> Self {
        OpenError::Platform(e)
    }
}

/// The toast for a platform error; `None` for `Cancelled`.
pub fn platform_error(e: &Error) -> Option<String> {
    Some(match e {
        Error::Cancelled => return None,
        Error::PermissionDenied => t("err-permission-denied"),
        Error::NotFound(what) => Msg::new("err-not-found").arg("what", what.clone()).render(),
        Error::Unsupported(what) => Msg::new("err-unsupported").arg("what", *what).render(),
        Error::Io(m) => Msg::new("err-io").arg("msg", m.clone()).render(),
        Error::Quota => t("err-quota"),
        Error::Internal(m) => Msg::new("err-internal").arg("msg", m.clone()).render(),
    })
}

/// The bytes a Document is saved as.
pub fn to_bytes(doc: &Document) -> Result<Vec<u8>, Error> {
    knotwork_format::write(doc, Layout::Pretty).map_err(|e| Error::Internal(e.to_string()))
}

/// Classifies an opened file: a `.knot` opens with its Handle; an
/// SVG/PNG with an embedded Document opens as Untitled (saving must not
/// overwrite the image); other images and junk are refused with a reason.
pub fn accept(opened: Opened, doc_id: String) -> Result<Loaded, OpenError> {
    match opened.classify() {
        Incoming::Document { document, notices } => Ok(Loaded {
            document: *document,
            lifecycle: Lifecycle::opened(doc_id, opened.handle, &opened.name),
            notices: notices.iter().map(|n| n.to_string()).collect(),
        }),
        Incoming::Embedded(x) => {
            let mut notices = vec![Msg::new("doc-opened-embedded").arg("name", opened.name.clone()).render()];
            notices.extend(x.notices.iter().map(ToString::to_string));
            if !x.checks.doc_ok {
                notices
                    .push("The embedded Document checksum does not match; its integrity could not be verified.".into());
            }
            if x.checks.geometry == knotwork_format::embed::Match::Changed {
                notices.push(
                    "The SVG geometry changed after export; the embedded Document may differ from the visible SVG."
                        .into(),
                );
            }
            Ok(Loaded { document: x.document, lifecycle: Lifecycle::untitled(doc_id), notices })
        }
        Incoming::Underlay { .. } => Err(OpenError::Underlay(opened.name)),
        Incoming::Rejected { reason } => Err(OpenError::Rejected(reason)),
    }
}

/// Opens through a hint (picker, drop, launch, recent); `Ok(None)` when the
/// picker was cancelled.
pub async fn open(platform: &Platform, hint: OpenHint, doc_id: String) -> Result<Option<Loaded>, OpenError> {
    match platform.store.open(hint).await {
        Ok(Some(opened)) => accept(opened, doc_id).map(Some),
        Ok(None) | Err(Error::Cancelled) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Document ▸ Open….
pub async fn open_dialog(platform: &Platform, doc_id: String) -> Result<Option<Loaded>, OpenError> {
    open(platform, OpenHint::Dialog { filter: KNOT_FILTER }, doc_id).await
}

/// A Recent entry: reopened directly when it has a Handle, else through the
/// picker (name-only web entries).
pub async fn open_recent(platform: &Platform, entry: RecentEntry, doc_id: String) -> Result<Option<Loaded>, OpenError> {
    if entry.handle.is_some() {
        open(platform, OpenHint::Recent(entry), doc_id).await
    } else {
        open_dialog(platform, doc_id).await
    }
}

/// Saves (or Saves As) and applies the outcome to `life`; on success the
/// autosave slot is cleared. Returns the outcome (`Cancelled` changes nothing).
pub async fn save(
    platform: &Platform,
    life: &mut Lifecycle,
    doc: &Document,
    save_as: bool,
) -> Result<SaveOutcome, Error> {
    let plan = if save_as { SavePlan::SaveAs(life.suggested(doc)) } else { life.plan_save(doc) };
    save_plan(platform, life, doc, plan).await
}

/// "Download as…" (no save picker): saves under a name the user typed.
pub async fn save_named(
    platform: &Platform,
    life: &mut Lifecycle,
    doc: &Document,
    name: String,
) -> Result<SaveOutcome, Error> {
    save_plan(platform, life, doc, SavePlan::SaveAs(name)).await
}

async fn save_plan(
    platform: &Platform,
    life: &mut Lifecycle,
    doc: &Document,
    plan: SavePlan,
) -> Result<SaveOutcome, Error> {
    let bytes = to_bytes(doc)?;
    let outcome = match plan {
        SavePlan::Save(h) => platform.store.save(&h, &bytes).await,
        SavePlan::SaveAs(name) => platform.store.save_as(&name, &bytes).await,
    };
    let outcome = match outcome {
        Err(Error::Cancelled) => SaveOutcome::Cancelled,
        o => o?,
    };
    if life.on_saved(&outcome, platform.clock.now()) {
        // Best effort: a stale slot only means one extra recovery prompt.
        let _ = platform.store.clear_slot(SlotId::new(&life.doc_id)).await;
    }
    Ok(outcome)
}

/// What an autosave tick did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tick {
    /// Nothing to do yet.
    NotDue,
    /// Due, but the bytes equal the last autosave.
    Unchanged,
    /// A slot was written.
    Wrote,
    /// The Document is no longer modified (undo back to the saved point): its slot was cleared.
    Cleared,
}

/// One autosave tick: writes the slot when due and changed; clears
/// it when an autosaved Document went back to its saved state.
pub async fn autosave_tick(
    platform: &Platform,
    life: &mut Lifecycle,
    doc: &Document,
    history_dirty: bool,
    now_ms: f64,
    interval_s: u32,
) -> Result<Tick, Error> {
    let modified = life.modified(history_dirty);
    life.autosave.observe(now_ms, modified);
    if !modified && life.autosave.count > 0 {
        platform.store.clear_slot(SlotId::new(&life.doc_id)).await?;
        life.autosave = Default::default();
        return Ok(Tick::Cleared);
    }
    if !life.autosave.due(now_ms, modified, interval_s, platform.caps.autosave) {
        return Ok(Tick::NotDue);
    }
    let bytes = to_bytes(doc)?;
    if !life.autosave.changed(&bytes) {
        life.autosave.skip(now_ms);
        return Ok(Tick::Unchanged);
    }
    let origin = match &life.origin {
        Origin::File(h) => Some(h.clone()),
        _ => None,
    };
    platform.store.autosave(SlotId::new(&life.doc_id), &bytes, origin.as_ref(), &life.name()).await?;
    life.autosave.record(now_ms, &bytes, platform.clock.now());
    Ok(Tick::Wrote)
}

/// The slots to prompt for on start.
pub async fn recoverable(platform: &Platform, current_id: &str) -> Result<Vec<SlotInfo>, Error> {
    if !platform.caps.autosave {
        return Ok(Vec::new());
    }
    Ok(recovery_prompts(platform.store.list_recoverable().await?, current_id))
}

/// Recover: the slot's Document, modified, keeping the slot id and origin.
pub async fn recover(platform: &Platform, slot: &SlotId) -> Result<Option<Loaded>, OpenError> {
    let Some(r) = platform.store.recover(slot.clone()).await? else { return Ok(None) };
    let parsed = knotwork_format::parse(&r.bytes).map_err(|e| OpenError::Rejected(e.to_string()))?;
    Ok(Some(Loaded {
        document: parsed.document,
        lifecycle: Lifecycle::recovered(slot.as_str(), r.origin, &r.origin_name),
        notices: parsed.notices.iter().map(|n| n.to_string()).collect(),
    }))
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Style;
    use knotwork_platform::memory::{MemoryDialogs, MemoryStore};
    use knotwork_platform::{Capabilities, DocumentStore, DroppedFile, contract::DialogScript};
    use pollster::block_on;

    use super::super::lifecycle::{SaveState, content_hash};
    use super::*;

    fn platform(store: MemoryStore) -> (Platform, Rc<MemoryStore>, Rc<MemoryDialogs>) {
        let store = Rc::new(store);
        let dialogs = store.dialogs();
        let mut p = Platform::memory();
        p.store = store.clone();
        (p, store, dialogs)
    }

    fn doc(cols: u32, rows: u32) -> Document {
        Document::new(Design::grid(GridSource::new(cols, rows)), Style::default())
    }

    #[test]
    fn save_untitled_then_in_place() {
        let (p, store, dialogs) = platform(MemoryStore::new());
        let mut life = Lifecycle::untitled("d1");
        let d = doc(5, 7);
        dialogs.choose_save("plait-5x7.knot");
        let out = block_on(save(&p, &mut life, &d, false)).unwrap();
        let SaveOutcome::InPlace(h) = out else { panic!("{out:?}") };
        assert_eq!(life.state(false), SaveState::Saved(h.clone()));
        assert_eq!(store.file_bytes(&h).unwrap(), to_bytes(&d).unwrap());
        // The next Save writes in place without a dialog.
        let shown = dialogs.shown();
        let d2 = doc(6, 7);
        block_on(save(&p, &mut life, &d2, false)).unwrap();
        assert_eq!(dialogs.shown(), shown);
        assert_eq!(store.file_bytes(&h).unwrap(), to_bytes(&d2).unwrap());
        // Save As cancelled: nothing changes.
        let before = life.clone();
        dialogs.cancel();
        assert_eq!(block_on(save(&p, &mut life, &d2, true)).unwrap(), SaveOutcome::Cancelled);
        assert_eq!(life, before);
        // Recent list updated by the store.
        let recent = block_on(p.store.recent()).unwrap();
        assert_eq!(recent[0].name, "plait-5x7.knot");
    }

    #[test]
    fn downloading_store_gives_a_downloaded_copy() {
        let (mut p, store, _) = platform(MemoryStore::downloading());
        p.caps = Capabilities { save_in_place: false, save_as_dialog: false, ..Capabilities::ALL };
        let mut life = Lifecycle::untitled("d1");
        let mut d = doc(5, 7);
        d.meta.title = Some("Plait 5×7".into());
        block_on(save(&p, &mut life, &d, false)).unwrap();
        assert_eq!(life.state(false), SaveState::DownloadedCopy { name: "plait-5x7.knot".into() });
        assert_eq!(store.downloads()[0].name, "plait-5x7.knot");
        assert_eq!(life.window_title(false), "plait-5x7.knot — downloaded copy — Knotwork Studio");
        // Save again downloads again under the same name.
        block_on(save(&p, &mut life, &d, false)).unwrap();
        assert_eq!(store.downloads().len(), 2);
        assert_eq!(store.downloads()[1].name, "plait-5x7.knot");
        // "Download as…" uses the typed name and the title follows it.
        block_on(save_named(&p, &mut life, &d, "lid.knot".into())).unwrap();
        assert_eq!(store.downloads()[2].name, "lid.knot");
        assert_eq!(life.state(false), SaveState::DownloadedCopy { name: "lid.knot".into() });
    }

    #[test]
    fn open_dialog_drop_and_rejections() {
        let (p, _, dialogs) = platform(MemoryStore::new());
        let bytes = to_bytes(&doc(3, 4)).unwrap();
        dialogs.pick("lid.knot", &bytes);
        let l = block_on(open_dialog(&p, "d2".into())).unwrap().unwrap();
        assert_eq!(l.document, doc(3, 4));
        assert!(
            matches!(l.lifecycle.state(false), SaveState::Saved(h) if h.name() == "lid.knot" && h.can_save_in_place())
        );
        // Cancelled picker.
        dialogs.cancel();
        assert_eq!(block_on(open_dialog(&p, "d3".into())).unwrap(), None);
        // Drop of a .knot: name only, Save downloads/asks.
        let drop = DroppedFile::bytes("drop.knot", bytes.clone(), None);
        let l = block_on(open(&p, OpenHint::Dropped(drop), "d4".into())).unwrap().unwrap();
        assert_eq!(l.lifecycle.name(), "drop.knot");
        assert!(matches!(l.lifecycle.plan_save(&l.document), SavePlan::Save(h) if !h.can_save_in_place()));
        // An SVG without a Document is an underlay; junk is rejected.
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>"#.to_vec();
        let e = block_on(open(&p, OpenHint::Dropped(DroppedFile::bytes("u.svg", svg, None)), "x".into())).unwrap_err();
        assert!(matches!(e, OpenError::Underlay(ref n) if n == "u.svg"));
        assert!(e.message().unwrap().contains("u.svg"));
        let e = block_on(open(&p, OpenHint::Dropped(DroppedFile::bytes("x.bin", vec![0, 0], None)), "x".into()))
            .unwrap_err();
        assert!(matches!(e, OpenError::Rejected(_)));
        assert_eq!(OpenError::Platform(Error::Cancelled).message(), None);
    }

    #[test]
    fn embedded_svg_opens_untitled() {
        let (p, _, _) = platform(MemoryStore::new());
        let d = doc(2, 3);
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>"#;
        let payload = knotwork_format::embed::svg_payload(&d, None, svg, &Default::default()).unwrap();
        let svg = knotwork_format::embed::inject_svg(svg, &payload);
        let drop = DroppedFile::bytes("knot.svg", svg.into_bytes(), Some("image/svg+xml".into()));
        let l = block_on(open(&p, OpenHint::Dropped(drop), "d".into())).unwrap().unwrap();
        assert_eq!(l.document, d);
        assert_eq!(l.lifecycle.state(false), SaveState::Untitled);
        assert_eq!(l.notices.len(), 1);
    }

    #[test]
    fn embedded_svg_preserves_conflict_and_changed_geometry_notices() {
        use knotwork_format::embed::{EmbedPayload, inject_svg, svg_payload};
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0L1 1"/></svg>"#;
        let a = doc(2, 3);
        let pa = svg_payload(&a, None, svg, &Default::default()).unwrap();
        let pb = svg_payload(&doc(4, 5), None, svg, &Default::default()).unwrap();
        let mixed = inject_svg(svg, &EmbedPayload { metadata_xml: pa.metadata_xml, comment_block: pb.comment_block });
        let edited = mixed.replace("M0 0L1 1", "M0 0L2 2");
        let (p, _, _) = platform(MemoryStore::new());
        let dropped = DroppedFile::bytes("edited.svg", edited.into_bytes(), Some("image/svg+xml".into()));
        let loaded = block_on(open(&p, OpenHint::Dropped(dropped), "embedded".into())).unwrap().unwrap();
        assert_eq!(loaded.document, a);
        assert!(loaded.notices.contains(&knotwork_format::Notice::EmbedConflict.to_string()));
        assert!(loaded.notices.iter().any(|n| n.contains("geometry changed")));
    }

    #[test]
    fn editor_only_changes_autosave_and_restore() {
        use crate::core::state::{Action, Session};
        let (p, _, _) = platform(MemoryStore::new());
        let mut s = Session::new(doc(4, 4));
        let mut life = Lifecycle::opened("editor-only", None, "existing.knot");
        s.act(Action::ToggleSymmetry(knotwork_core::SymmetryOp::MirrorH), None, 0.0);
        assert!(s.history.entries().is_empty());
        let snapshot = s.document_snapshot();
        assert_eq!(block_on(autosave_tick(&p, &mut life, &snapshot, s.is_dirty(), 0.0, 1)).unwrap(), Tick::NotDue);
        assert_eq!(block_on(autosave_tick(&p, &mut life, &snapshot, s.is_dirty(), 1000.0, 1)).unwrap(), Tick::Wrote);
        let recovered = block_on(recover(&p, &SlotId::new("editor-only"))).unwrap().unwrap();
        assert_eq!(Session::new(recovered.document).editor.symmetry, s.editor.symmetry);
        s.act(Action::ToggleSymmetry(knotwork_core::SymmetryOp::MirrorH), None, 1001.0);
        assert!(!s.is_dirty());
        assert_eq!(
            block_on(autosave_tick(&p, &mut life, &s.document_snapshot(), s.is_dirty(), 1002.0, 1)).unwrap(),
            Tick::Cleared
        );
    }

    #[test]
    fn autosave_recover_and_clear() {
        let (p, store, dialogs) = platform(MemoryStore::new());
        let mut life = Lifecycle::untitled("doc-a");
        let d = doc(4, 4);
        assert_eq!(block_on(autosave_tick(&p, &mut life, &d, true, 0.0, 30)).unwrap(), Tick::NotDue);
        assert_eq!(block_on(autosave_tick(&p, &mut life, &d, true, 29_000.0, 30)).unwrap(), Tick::NotDue);
        assert_eq!(block_on(autosave_tick(&p, &mut life, &d, true, 30_000.0, 30)).unwrap(), Tick::Wrote);
        assert_eq!(life.autosave.last_hash, Some(content_hash(&to_bytes(&d).unwrap())));
        assert_eq!(block_on(autosave_tick(&p, &mut life, &d, true, 60_000.0, 30)).unwrap(), Tick::Unchanged);
        let d2 = doc(5, 4);
        assert_eq!(block_on(autosave_tick(&p, &mut life, &d2, true, 90_000.0, 30)).unwrap(), Tick::Wrote);
        // Next start: one slot to offer (not for the current Document).
        assert_eq!(block_on(recoverable(&p, "doc-a")).unwrap(), vec![]);
        let slots = block_on(recoverable(&p, "doc-b")).unwrap();
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].origin_name, "Untitled");
        let l = block_on(recover(&p, &slots[0].slot)).unwrap().unwrap();
        assert_eq!(l.document, d2);
        assert_eq!(l.lifecycle.doc_id, "doc-a");
        assert!(l.lifecycle.modified(false), "recovered work is unsaved");
        // Saving clears the slot.
        let mut life = l.lifecycle;
        dialogs.choose_save("rec.knot");
        block_on(save(&p, &mut life, &l.document, false)).unwrap();
        assert!(block_on(store.list_recoverable()).unwrap().is_empty());
        // Undo back to the saved state after an autosave clears the slot too.
        let mut life = Lifecycle::untitled("doc-c");
        block_on(autosave_tick(&p, &mut life, &d, true, 0.0, 30)).unwrap();
        block_on(autosave_tick(&p, &mut life, &d, true, 30_000.0, 30)).unwrap();
        assert_eq!(block_on(store.list_recoverable()).unwrap().len(), 1);
        assert_eq!(block_on(autosave_tick(&p, &mut life, &d, false, 31_000.0, 30)).unwrap(), Tick::Cleared);
        assert!(block_on(store.list_recoverable()).unwrap().is_empty());
        // No autosave capability: never due, nothing listed.
        let (mut q, _, _) = platform(MemoryStore::new());
        q.caps.autosave = false;
        let mut life = Lifecycle::untitled("doc-d");
        block_on(autosave_tick(&q, &mut life, &d, true, 0.0, 30)).unwrap();
        assert_eq!(block_on(autosave_tick(&q, &mut life, &d, true, 99_000.0, 30)).unwrap(), Tick::NotDue);
        assert!(block_on(recoverable(&q, "x")).unwrap().is_empty());
    }

    #[test]
    fn recent_reopen_and_missing() {
        let (p, store, dialogs) = platform(MemoryStore::new());
        let bytes = to_bytes(&doc(3, 3)).unwrap();
        dialogs.pick("a.knot", &bytes);
        block_on(open_dialog(&p, "x".into())).unwrap().unwrap();
        let recent = block_on(p.store.recent()).unwrap();
        assert_eq!(recent.len(), 1);
        let l = block_on(open_recent(&p, recent[0].clone(), "y".into())).unwrap().unwrap();
        assert_eq!(l.document, doc(3, 3));
        store.remove_file(recent[0].handle.as_ref().unwrap());
        let recent = block_on(p.store.recent()).unwrap();
        assert!(recent[0].missing, "greyed in the menu");
        let e = block_on(open_recent(&p, recent[0].clone(), "z".into())).unwrap_err();
        assert!(matches!(e, OpenError::Platform(Error::NotFound(_))));
        // A name-only entry goes through the picker.
        let name_only = RecentEntry { handle: None, ..recent[0].clone() };
        dialogs.pick("a.knot", &bytes);
        assert!(block_on(open_recent(&p, name_only, "w".into())).unwrap().is_some());
    }
}
