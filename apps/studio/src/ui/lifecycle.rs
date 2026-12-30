//! Document lifecycle UI: the Document menu,
//! Save/Download, the title, autosave and the "Download your file" bar,
//! recovery prompts, the Save / Don't save / Cancel prompt, drag-drop and
//! launch files, `#k=` links on web start and the toasts. The platform comes
//! from context; every platform call is async and runs in the [`DocHost`]
//! scope ([`DocCtl::bg`]) so a route change cannot cancel it. The decisions are in
//! [`crate::core::lifecycle`] and [`crate::core::doc_io`].

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::{Runtime, ScopeId, current_scope_id};
use dioxus::html::HasFileData;
use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_format::Document;
use knotwork_platform::{DroppedFile, LaunchFile, OpenHint, Platform, RecentEntry, SaveOutcome, SlotId, SlotInfo};

use super::a11y::shortcut_label;
use super::ctl::{Ctl, now_ms, use_ctl};
use super::icons::icon_props;
use crate::core::doc_io::{self, Loaded, OpenError, Tick};
use crate::core::lifecycle::{
    AUTOSAVE_PREF, DocAction, Lifecycle, autosave_interval, download_name, mix64, new_doc_id,
};
use crate::core::share::{READ_HASH_JS, STRIP_HASH_JS, code_from_hash, document_from_code};
use crate::i18n::{t, tf};

/// Something that replaces the open Document, held while the user answers the
/// Save / Don't save / Cancel prompt.
#[derive(Clone, Debug, PartialEq)]
pub enum Pending {
    /// Document ▸ Open….
    Open,
    /// Document ▸ Open Recent ▸ entry.
    OpenRecent(RecentEntry),
    /// A Document already in hand (Template, Import, code, drop, recovery).
    Load(Box<Loaded>),
    /// Adoption and its presentation travel together through confirmation/save.
    Adopt {
        loaded: Box<Loaded>,
        learning: Option<Box<super::learn::LearningAdoption>>,
        after: Option<Box<crate::core::state::Action>>,
    },
    /// Closing the window (desktop; the web asks through `beforeunload`).
    Close,
}

/// How a save press writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveHow {
    /// Save / Download (in place when possible).
    Save,
    /// Save As… with the picker.
    SaveAs,
    /// "Download as…" under a typed name (no picker).
    Named(String),
}

/// Which non-lifecycle dialog is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialog {
    /// Unified New Document chooser.
    NewDocument,
    /// Share.
    Share,
    /// Random…
    Random,
    /// Import…
    Import,
}

/// A transient message.
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    /// Changes with every toast (the timer only clears its own).
    pub id: u64,
    /// Text.
    pub text: String,
    /// Shown as an error.
    pub error: bool,
}

/// A failed persistence operation, retained until resolved or dismissed.
#[derive(Clone, Debug, PartialEq)]
pub struct PersistenceError {
    pub text: String,
    pub retry: PersistenceRetry,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PersistenceRetry {
    Save { how: SaveHow, then: Option<Pending> },
    Autosave,
    DiscardSlot(SlotInfo),
}

/// Lifecycle UI state.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DocUi {
    /// The Save / Don't save / Cancel prompt and what follows it.
    pub confirm: Option<Pending>,
    /// Autosave slots still to offer (first one shown).
    pub recovery: Vec<SlotInfo>,
    /// Human-readable Design summaries keyed by recovery slot identity.
    pub recovery_summaries: std::collections::BTreeMap<String, String>,
    /// Destructive recovery deletion requires a second explicit decision.
    pub discard_recovery: Option<SlotInfo>,
    /// The open dialog.
    pub dialog: Option<Dialog>,
    /// The recent list (most recent first).
    pub recent: Vec<RecentEntry>,
    /// The current toast.
    pub toast: Option<Toast>,
    /// Kept separately so a clipboard success cannot hide a failed save.
    pub persistence_error: Option<PersistenceError>,
    /// A file is being dragged over the window.
    pub dragging: bool,
    /// The user hid the "Download your file" bar for this Document.
    pub bar_dismissed: bool,
    /// Minutes east of UTC (for `Saved 10:42`).
    pub tz_offset_min: i32,
    /// Autosave interval in seconds (0 = off).
    pub interval_s: u32,
    /// A save or open is in flight.
    pub busy: bool,
    /// Recovery I/O already in flight; foreground saves/deletion wait for it
    /// so an older autosave cannot recreate a slot after it was cleared.
    pub autosaving: bool,
    /// Recovery discovered at launch stays available on Home without
    /// interrupting an explicit open or a creation draft.
    pub show_recovery: bool,
    /// The "Download as…" name prompt is open with this text (no save picker).
    pub download_as: Option<String>,
    /// Staged by corpus/Border openers and captured by the next guarded Load.
    /// Once captured it belongs to that adoption, including during Save.
    pub after_load: Option<crate::core::state::Action>,
}

/// The lifecycle controller, provided as context by [`DocHost`].
#[derive(Clone, Copy)]
pub struct DocCtl {
    /// The file state, the Document id and autosave bookkeeping.
    pub life: Signal<Lifecycle>,
    /// Dialogs, prompts, toasts.
    pub ui: Signal<DocUi>,
    platform: CopyValue<Platform>,
    launches: CopyValue<Rc<RefCell<Vec<LaunchFile>>>>,
    counter: CopyValue<u64>,
    /// The [`DocHost`] scope: it wraps the Router and lives as long as the
    /// app, so tasks spawned here survive route changes and dialogs closing.
    scope: ScopeId,
    /// Capture in the host scope: asynchronous adoption must not look up
    /// context in the scope of a dismissed route or prompt.
    learn: Option<super::learn::LearnCtl>,
    output: super::export::OutputCtl,
}

/// The lifecycle controller from context.
pub fn use_doc() -> DocCtl {
    use_context::<DocCtl>()
}

/// Sleeps without blocking the UI (web timers; the desktop runtime's tokio).
pub async fn sleep_ms(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(ms).await;
    #[cfg(not(target_arch = "wasm32"))]
    tokio::time::sleep(std::time::Duration::from_millis(u64::from(ms))).await;
}

impl DocCtl {
    fn new(platform: Platform, output: super::export::OutputCtl) -> DocCtl {
        let id = new_doc_id(platform.clock.now().unwrap_or(0) ^ (now_ms().to_bits()));
        DocCtl {
            life: Signal::new(Lifecycle::untitled(id)),
            ui: Signal::new(DocUi { interval_s: 30, ..DocUi::default() }),
            platform: CopyValue::new(platform),
            launches: CopyValue::new(Rc::default()),
            counter: CopyValue::new(0),
            scope: current_scope_id(),
            learn: try_consume_context::<super::learn::LearnCtl>(),
            output,
        }
    }

    /// Runs a background task (platform calls, timers) in the [`DocHost`]
    /// scope, so a route change or a closing dialog cannot cancel it.
    pub fn bg(&self, fut: impl std::future::Future<Output = ()> + 'static) {
        Runtime::current().spawn(self.scope, fut);
    }

    /// The platform.
    pub fn platform(&self) -> Platform {
        self.platform.read().clone()
    }

    /// Fresh entropy (ids, default seeds): wall clock, app clock and a counter.
    pub fn entropy(&self) -> u64 {
        let mut c = self.counter;
        *c.write() += 1;
        let n = *c.read();
        mix64(self.platform().clock.now().unwrap_or(0) ^ now_ms().to_bits().rotate_left(17) ^ n.wrapping_mul(0x9e37))
    }

    /// A new Document id.
    pub fn fresh_id(&self) -> String {
        new_doc_id(self.entropy())
    }

    /// Whether the open Document has unsaved changes.
    pub fn modified(&self, ctl: &Ctl) -> bool {
        ctl.has_document() && self.life.peek().modified(ctl.session.peek().is_dirty())
    }

    /// Flush valid retained output controls before a synchronous lifecycle decision,
    /// rather than waiting for the next render/effect after the user's input.
    fn sync_output(&self, ctl: Ctl) {
        self.output.sync_session(&self.platform(), ctl);
    }

    /// Shows informational toasts for five seconds; errors require dismissal.
    pub fn toast(&self, text: String, error: bool) {
        let mut ui = self.ui;
        let id = self.entropy();
        ui.write().toast = Some(Toast { id, text, error });
        if error {
            return;
        }
        self.bg(async move {
            sleep_ms(5000).await;
            if ui.peek().toast.as_ref().is_some_and(|x| x.id == id) {
                ui.write().toast = None;
            }
        });
    }

    fn open_failed(&self, e: &OpenError) {
        if let Some(m) = e.message() {
            self.toast(m, true);
        }
    }

    fn persistence_failed(&self, text: String, retry: PersistenceRetry) {
        let mut ui = self.ui;
        ui.write().persistence_error = Some(PersistenceError { text, retry });
    }

    fn retry_persistence(&self, ctl: Ctl, retry: PersistenceRetry) {
        match retry {
            PersistenceRetry::Save { how, then } => self.save(ctl, how, then),
            PersistenceRetry::Autosave => {
                let doc = *self;
                self.bg(async move { doc.autosave(ctl).await });
            }
            PersistenceRetry::DiscardSlot(slot) => self.discard_slot(slot),
        }
    }

    /// Return from the error to the interrupted decision, retaining both its
    /// candidate and the mounted Import/Share draft. Dismissal is not Cancel.
    fn dismiss_persistence_error(&self) {
        let mut ui = self.ui;
        let mut u = ui.write();
        if let Some(PersistenceError { retry: PersistenceRetry::Save { then, .. }, .. }) = u.persistence_error.take()
            && u.confirm.is_none()
        {
            u.confirm = then;
        }
    }

    /// Performs a [`DocAction`] (toolbar, menu, shortcut).
    pub fn request(&self, ctl: Ctl, action: DocAction) {
        let mut ui = self.ui;
        if ui.peek().busy {
            return;
        }
        if !ctl.has_document() && !matches!(action, DocAction::New | DocAction::Open | DocAction::Import) {
            return;
        }
        match action {
            DocAction::New => ui.write().dialog = Some(Dialog::NewDocument),
            DocAction::Open => self.guard(ctl, Pending::Open),
            DocAction::Save => self.save(ctl, SaveHow::Save, None),
            DocAction::SaveAs if !self.platform().caps.save_as_dialog => {
                let name = self.life.peek().suggested(&ctl.session.peek().doc.document);
                ui.write().download_as = Some(name);
            }
            DocAction::SaveAs => self.save(ctl, SaveHow::SaveAs, None),
            DocAction::Share => ui.write().dialog = Some(Dialog::Share),
            DocAction::Random => ui.write().dialog = Some(Dialog::Random),
            DocAction::Import => ui.write().dialog = Some(Dialog::Import),
            DocAction::ImportUnderlay => self.import_underlay(ctl),
            DocAction::NewShapeFill => {
                let made = {
                    let s = ctl.session.peek();
                    crate::core::shape_fill::shape_fill_document(&s.doc.document, s.editor.underlay.as_ref())
                };
                match made {
                    Ok(document) => {
                        let lifecycle = Lifecycle::untitled(self.fresh_id());
                        self.guard(ctl, Pending::Load(Box::new(Loaded { document, lifecycle, notices: vec![] })));
                    }
                    Err(e) => self.toast(tf(e.message_id(), &[("detail", e.detail().into())]), true),
                }
            }
        }
    }

    /// Import underlay…: the platform's image picker
    /// (`UNDERLAY_FILTER`); `classify` decides — an image becomes the
    /// underlay, a Document (or an image with one embedded) opens as usual.
    pub fn import_underlay(&self, ctl: Ctl) {
        let p = self.platform();
        let doc = *self;
        let id = self.fresh_id();
        self.bg(async move {
            match p.store.import_file(&knotwork_platform::UNDERLAY_FILTER).await {
                Ok(Some(opened)) => {
                    doc.incoming(ctl, opened.name.clone(), opened.mime.clone(), opened.bytes.clone(), id)
                }
                Ok(None) => {}
                Err(e) => {
                    if let Some(m) = doc_io::platform_error(&e) {
                        doc.toast(m, true);
                    }
                }
            }
        });
    }

    /// A file's bytes from a picker or a drop: an image without a Document
    /// becomes the underlay; anything else opens as a Document.
    fn incoming(&self, ctl: Ctl, name: String, mime: Option<String>, bytes: Vec<u8>, id: String) {
        match knotwork_platform::classify(&name, mime.as_deref(), &bytes) {
            knotwork_platform::Incoming::Underlay { mime } => {
                if !ctl.has_document() {
                    self.toast(t("new-underlay-needs-document"), true);
                    return;
                }
                ctl.act(crate::core::state::Action::Underlay(crate::core::state::UnderlayAction::Import {
                    name,
                    mime: mime.to_owned(),
                    bytes,
                }));
            }
            _ => {
                let doc = *self;
                let p = self.platform();
                self.bg(async move {
                    let dropped = DroppedFile::bytes(name, bytes, mime);
                    match doc_io::open(&p, OpenHint::Dropped(dropped), id).await {
                        Ok(Some(loaded)) => doc.guard(ctl, Pending::Load(Box::new(loaded))),
                        Ok(None) => {}
                        Err(e) => doc.open_failed(&e),
                    }
                });
            }
        }
    }

    /// Runs `pending` now, or after the Save / Don't save / Cancel prompt when
    /// the open Document is modified.
    pub fn guard(&self, ctl: Ctl, pending: Pending) {
        self.sync_output(ctl);
        let mut ui = self.ui;
        if ui.peek().busy || ui.peek().confirm.is_some() {
            return;
        }
        let after = ui.write().after_load.take();
        let pending = match pending {
            Pending::Load(loaded) => Pending::Adopt { loaded, learning: None, after: after.map(Box::new) },
            other => other,
        };
        if self.modified(&ctl) {
            ui.write().confirm = Some(pending);
        } else {
            self.run(ctl, pending);
        }
    }

    /// Replaces the Document without asking.
    pub fn run(&self, ctl: Ctl, pending: Pending) {
        let doc = *self;
        match pending {
            Pending::Load(loaded) => self.load(ctl, *loaded),
            Pending::Adopt { loaded, learning, after } => {
                self.adopt(ctl, *loaded, learning.map(|l| *l));
                if let Some(action) = after {
                    ctl.act(*action);
                }
            }
            Pending::Close => close_window(),
            Pending::Open | Pending::OpenRecent(_) => {
                let p = self.platform();
                let id = self.fresh_id();
                let mut ui = self.ui;
                // `run` is already authorised. Only edits made during the
                // picker require another decision; cancelling keeps work dirty.
                let before = self.document_revision(ctl);
                ui.write().busy = true;
                self.bg(async move {
                    let r = match pending {
                        Pending::OpenRecent(entry) => doc_io::open_recent(&p, entry, id).await,
                        _ => doc_io::open_dialog(&p, id).await,
                    };
                    // Parsing a Free graph and replacing the inspector/canvas
                    // can each take most of an input task. Keep Open busy and
                    // recheck the document revision *after* yielding so edits
                    // made in the meantime still get the replacement prompt.
                    #[cfg(target_arch = "wasm32")]
                    if let Ok(Some(_)) = &r {
                        super::ctl::yield_now().await;
                    }
                    ui.write().busy = false;
                    match r {
                        Ok(Some(loaded)) => {
                            if doc.document_revision(ctl) == before {
                                doc.load(ctl, loaded);
                            } else {
                                doc.guard(ctl, Pending::Load(Box::new(loaded)));
                            }
                        }
                        Ok(None) => {}
                        Err(e) => {
                            doc.open_failed(&e);
                            doc.refresh_recent();
                        }
                    }
                });
            }
        }
    }

    fn document_revision(&self, ctl: Ctl) -> Option<(String, Document)> {
        self.sync_output(ctl);
        ctl.has_document().then(|| {
            let s = ctl.session.peek();
            (self.life.peek().doc_id.clone(), s.document_snapshot())
        })
    }

    /// Loads a Document: resets the undo log, adopts its lifecycle, rederives.
    pub fn load(&self, ctl: Ctl, loaded: Loaded) {
        self.adopt(ctl, loaded, None);
    }

    /// A learning start/step is committed only with its Document. The pending
    /// value owns the runner, so cancelling a prompt or save simply drops it.
    pub fn load_learning(&self, ctl: Ctl, loaded: Loaded, learning: super::learn::LearningAdoption, guard: bool) {
        let pending = Pending::Adopt { loaded: Box::new(loaded), learning: Some(Box::new(learning)), after: None };
        if guard {
            self.guard(ctl, pending);
        } else {
            self.run(ctl, pending);
        }
    }

    fn adopt(&self, ctl: Ctl, loaded: Loaded, learning: Option<super::learn::LearningAdoption>) {
        let Loaded { document, mut lifecycle, notices } = loaded;
        lifecycle.track_adoption(&document);
        ctl.adopt_document(document);
        self.sync_output(ctl);
        let mut session = ctl.session;
        {
            let mut s = session.write();
            let n = s.ui.announcement.0 + 1;
            let opened = match &lifecycle.example_title {
                Some(title) => tf("a11y-opened-copy", &[("name", title.as_str().into())]),
                None => tf("a11y-opened", &[("name", lifecycle.name().into())]),
            };
            s.ui.announcement = (n, opened);
        }
        let mut life = self.life;
        life.set(lifecycle);
        let mut ui = self.ui;
        {
            let mut u = ui.write();
            u.bar_dismissed = false;
            u.confirm = None;
            u.persistence_error = None;
            // Import/Share drafts stay mounted through confirmation and failed
            // saves. Successful adoption is the only implicit dismissal.
            if matches!(u.dialog, Some(Dialog::Import | Dialog::Share)) {
                u.dialog = None;
            }
            u.recovery.retain(|slot| slot.slot.as_str() != life.peek().doc_id);
        }
        if let Some(learning) = learning {
            if let Some(learn) = self.learn {
                learning.activate(ctl, learn);
            }
        } else if let Some(learn) = self.learn {
            super::learn::document_adopted(ctl, learn);
        }
        ctl.sync();
        ctl.fit_if_needed();
        if !notices.is_empty() {
            // Extraction/migration/integrity notices need explicit dismissal.
            self.toast(notices.join(" "), true);
        }
        self.refresh_recent();
    }

    /// Cancel the guarded replacement without touching the current Document
    /// or learning presentation.
    pub fn cancel_pending(&self) {
        let mut ui = self.ui;
        let mut u = ui.write();
        u.confirm = None;
        u.after_load = None;
        if let Some(PersistenceError { retry: PersistenceRetry::Save { then, .. }, .. }) = &mut u.persistence_error {
            *then = None;
        }
    }

    /// Opens a created, imported or decoded Document as a new Untitled Document.
    pub fn open_untitled(&self, ctl: Ctl, document: Document, notices: Vec<String>) {
        let lifecycle = Lifecycle::untitled(self.fresh_id());
        self.guard(ctl, Pending::Load(Box::new(Loaded { document, lifecycle, notices })));
    }

    /// Save, Save As or Download as. `then` runs after a successful save (the prompt's **Save**).
    pub fn save(&self, ctl: Ctl, how: SaveHow, then: Option<Pending>) {
        if !ctl.has_document() {
            return;
        }
        let mut ui = self.ui;
        if ui.peek().busy {
            return;
        }
        ui.write().busy = true;
        let doc = *self;
        let p = self.platform();
        self.sync_output(ctl);
        {
            let mut session = ctl.session;
            let captured = self.output.fab.peek().write_snapshots(&mut session.write().doc.document).is_ok();
            if captured {
                let mut fab = self.output.fab;
                fab.write().presets_inline = session.peek().doc.document.presets_inline.clone();
            }
        }
        let adoption = ctl.session.peek().loads;
        let document = {
            let s = ctl.session.peek();
            s.document_snapshot()
        };
        let mut life_sig = self.life;
        let mut life = life_sig.peek().clone();
        self.bg(async move {
            while ui.peek().autosaving {
                sleep_ms(10).await;
            }
            let r = match how.clone() {
                SaveHow::Save => doc_io::save(&p, &mut life, &document, false).await,
                SaveHow::SaveAs => doc_io::save(&p, &mut life, &document, true).await,
                SaveHow::Named(name) => doc_io::save_named(&p, &mut life, &document, name).await,
            };
            ui.write().busy = false;
            match r {
                Ok(SaveOutcome::Cancelled) => {}
                Ok(outcome) => {
                    if life_sig.peek().doc_id != life.doc_id || ctl.session.peek().loads != adoption {
                        return;
                    }
                    doc.sync_output(ctl);
                    ui.write().persistence_error = None;
                    if life_sig.peek().doc_id == life.doc_id {
                        life_sig.set(life);
                    }
                    let mut session = ctl.session;
                    {
                        let mut s = session.write();
                        s.mark_saved_snapshot(document.clone());
                    }
                    if let SaveOutcome::Downloaded { name } = &outcome {
                        doc.toast(tf("doc-downloaded", &[("name", name.clone().into())]), false);
                    } else if let SaveOutcome::InPlace(h) = &outcome {
                        doc.toast(tf("doc-saved-to", &[("name", h.name().to_owned().into())]), false);
                    }
                    doc.refresh_recent();
                    if let Some(next) = then {
                        if !ctl.session.peek().is_dirty() {
                            doc.run(ctl, next);
                        } else {
                            doc.guard(ctl, next);
                        }
                    }
                }
                Err(e) => {
                    if life_sig.peek().doc_id != life.doc_id || ctl.session.peek().loads != adoption {
                        return;
                    }
                    if let Some(m) = doc_io::platform_error(&e) {
                        doc.persistence_failed(m, PersistenceRetry::Save { how, then });
                    }
                }
            }
        });
    }

    /// The prompt's **Don't save**: clears the autosave slot, then
    /// proceeds (after the clear, so closing the window cannot cut it short).
    pub fn discard_and_run(&self, ctl: Ctl, pending: Pending) {
        let mut ui = self.ui;
        if ui.peek().busy {
            return;
        }
        ui.write().busy = true;
        let p = self.platform();
        let doc = *self;
        let slot = SlotId::new(&self.life.peek().doc_id);
        let id = self.life.peek().doc_id.clone();
        let before = self.document_revision(ctl);
        self.bg(async move {
            while ui.peek().autosaving {
                sleep_ms(10).await;
            }
            let _ = p.store.clear_slot(slot).await;
            ui.write().busy = false;
            if doc.life.peek().doc_id != id {
                return;
            }
            if doc.document_revision(ctl) == before {
                doc.run(ctl, pending);
            } else {
                doc.guard(ctl, pending);
            }
        });
    }

    /// Reloads the recent list.
    pub fn refresh_recent(&self) {
        let p = self.platform();
        let mut ui = self.ui;
        self.bg(async move {
            if let Ok(list) = p.store.recent().await {
                ui.write().recent = list;
            }
        });
    }

    /// Document ▸ Open Recent ▸ Clear.
    pub fn clear_recent(&self) {
        let p = self.platform();
        let doc = *self;
        self.bg(async move {
            let _ = p.store.forget_recent(None).await;
            doc.refresh_recent();
        });
    }

    /// Recover: loads the slot's Document (modified, same slot).
    pub fn recover(&self, ctl: Ctl, slot: SlotInfo) {
        let p = self.platform();
        let doc = *self;
        let mut ui = self.ui;
        if ui.peek().busy {
            return;
        }
        ui.write().busy = true;
        ui.write().show_recovery = false;
        self.bg(async move {
            let result = doc_io::recover(&p, &slot.slot).await;
            ui.write().busy = false;
            match result {
                Ok(Some(loaded)) => doc.guard(ctl, Pending::Load(Box::new(loaded))),
                Ok(None) => {
                    ui.write().recovery.retain(|s| s.slot != slot.slot);
                    doc.toast(tf("doc-recover-gone", &[("name", slot.origin_name.clone().into())]), true);
                }
                Err(e) => doc.open_failed(&e),
            }
        });
    }

    /// Discard: deletes the slot.
    pub fn discard_slot(&self, slot: SlotInfo) {
        let p = self.platform();
        let doc = *self;
        let mut ui = self.ui;
        if ui.peek().busy {
            return;
        }
        ui.write().busy = true;
        self.bg(async move {
            let result = p.store.clear_slot(slot.slot.clone()).await;
            ui.write().busy = false;
            match result {
                Ok(()) => {
                    let mut u = ui.write();
                    u.recovery.retain(|s| s.slot != slot.slot);
                    if u.recovery.is_empty() {
                        u.show_recovery = false;
                    }
                    if matches!(u.persistence_error.as_ref().map(|e| &e.retry), Some(PersistenceRetry::DiscardSlot(s)) if s.slot == slot.slot) {
                        u.persistence_error = None;
                    }
                }
                Err(e) => if let Some(m) = doc_io::platform_error(&e) {
                    doc.persistence_failed(m, PersistenceRetry::DiscardSlot(slot));
                },
            }
        });
    }

    /// Keep for later: retain the list for Home/Document menu; do not cycle
    /// back into a prompt until the user explicitly opens recovery again.
    pub fn keep_slot(&self, _slot: SlotInfo) {
        let mut ui = self.ui;
        ui.write().show_recovery = false;
    }

    /// Opens dropped files: the first usable one.
    pub fn drop_files(&self, ctl: Ctl, files: Vec<dioxus::html::FileData>) {
        let Some(f) = files.into_iter().next() else { return };
        let doc = *self;
        let p = self.platform();
        let id = self.fresh_id();
        self.bg(async move {
            // An image without an embedded Document is an underlay.
            if let Ok(bytes) = f.read_bytes().await
                && let knotwork_platform::Incoming::Underlay { mime } =
                    knotwork_platform::classify(&f.name(), f.content_type().as_deref(), &bytes)
            {
                if !ctl.has_document() {
                    doc.toast(t("new-underlay-needs-document"), true);
                    return;
                }
                ctl.act(crate::core::state::Action::Underlay(crate::core::state::UnderlayAction::Import {
                    name: f.name(),
                    mime: mime.to_owned(),
                    bytes: bytes.to_vec(),
                }));
                return;
            }
            let dropped = dropped_file(&f).await;
            let Some(dropped) = dropped else {
                doc.toast(tf("doc-rejected", &[("reason", f.name().into())]), true);
                return;
            };
            match doc_io::open(&p, OpenHint::Dropped(dropped), id).await {
                Ok(Some(loaded)) => doc.guard(ctl, Pending::Load(Box::new(loaded))),
                Ok(None) => {}
                Err(e) => doc.open_failed(&e),
            }
        });
    }

    fn open_launch(&self, ctl: Ctl, file: LaunchFile) {
        let doc = *self;
        let p = self.platform();
        let id = self.fresh_id();
        let mut ui = self.ui;
        ui.write().busy = true;
        self.bg(async move {
            let result = doc_io::open(&p, OpenHint::Launch(file), id).await;
            ui.write().busy = false;
            match result {
                Ok(Some(loaded)) => doc.guard(ctl, Pending::Load(Box::new(loaded))),
                Ok(None) => {}
                Err(e) => doc.open_failed(&e),
            }
        });
    }

    /// Opens a Compact code (a `#k=` link on start, a pasted code): a new
    /// Untitled Document, or a non-modal error naming the character.
    pub fn open_code(&self, ctl: Ctl, code: &str) {
        match document_from_code(code) {
            Ok(document) => self.open_untitled(ctl, document, vec![t("doc-opened-code")]),
            Err(e) => self.toast(e.render(), true),
        }
    }

    /// One autosave tick (every 5 s).
    async fn autosave(&self, ctl: Ctl) {
        if !ctl.has_document() || self.ui.peek().busy || self.ui.peek().autosaving {
            return;
        }
        let mut ui = self.ui;
        ui.write().autosaving = true;
        let p = self.platform();
        let interval = self.ui.peek().interval_s;
        self.sync_output(ctl);
        let (document, dirty) = {
            let s = ctl.session.peek();
            (s.document_snapshot(), s.is_dirty())
        };
        let mut life_sig = self.life;
        let mut life = life_sig.peek().clone();
        let before = life.clone();
        let r = doc_io::autosave_tick(&p, &mut life, &document, dirty, now_ms(), interval).await;
        ui.write().autosaving = false;
        if *life_sig.peek() != before {
            return;
        }
        if life.autosave != before.autosave {
            life_sig.write().autosave = life.autosave.clone();
        }
        match &r {
            Ok(Tick::Wrote) if self.life.peek().autosave.count == 1 => {
                let mut session = ctl.session;
                let mut s = session.write();
                let n = s.ui.announcement.0 + 1;
                s.ui.announcement = (n, t("a11y-autosaved"));
            }
            Err(e) => {
                if let Some(m) = doc_io::platform_error(e) {
                    // A failed save carries a continuation; do not overwrite it
                    // with a background recovery-write failure.
                    if !matches!(
                        self.ui.peek().persistence_error.as_ref().map(|e| &e.retry),
                        Some(PersistenceRetry::Save { .. })
                    ) {
                        self.persistence_failed(
                            tf("doc-autosave-failed", &[("msg", m.into())]),
                            PersistenceRetry::Autosave,
                        );
                    }
                }
            }
            _ => {}
        }
        if matches!(r, Ok(Tick::Wrote | Tick::Unchanged | Tick::Cleared)) {
            let mut ui = self.ui;
            if matches!(ui.peek().persistence_error.as_ref().map(|e| &e.retry), Some(PersistenceRetry::Autosave)) {
                ui.write().persistence_error = None;
            }
        }
    }

    /// Start-up: time zone, prefs, `#k=` fragment,
    /// launch file, recovery slots, recent list.
    async fn start(&self, ctl: Ctl, hash: document::Eval) {
        let p = self.platform();
        let mut ui = self.ui;
        let tz = document::eval("return -new Date().getTimezoneOffset();").join::<i32>().await.unwrap_or(0);
        let interval = autosave_interval(p.prefs.get(AUTOSAVE_PREF).as_deref());
        {
            let mut u = ui.write();
            u.tz_offset_min = tz;
            u.interval_s = interval;
        }
        if let Ok(hash) = hash.join::<String>().await {
            if let Some(code) = code_from_hash(&hash) {
                let _ = document::eval(STRIP_HASH_JS).join::<bool>().await;
                self.open_code(ctl, &code);
            } else if let Some(document) = crate::core::templates::gallery_document(&hash) {
                let _ = document::eval(STRIP_HASH_JS).join::<bool>().await;
                let mut lifecycle = Lifecycle::untitled(self.fresh_id());
                lifecycle.example_title = document.meta.title.clone();
                self.guard(ctl, Pending::Load(Box::new(Loaded { document, lifecycle, notices: vec![] })));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(f) = knotwork_platform::native::launch_file_from_args(std::env::args_os()) {
            self.launches.read().borrow_mut().push(f);
            self.drain_launches(ctl);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let queue = self.launches.read().clone();
            knotwork_platform::web::on_launch(move |f| queue.borrow_mut().push(f));
        }
        let current = self.life.peek().doc_id.clone();
        if let Ok(slots) = doc_io::recoverable(&p, &current).await {
            ui.write().recovery = slots.clone();
            for slot in slots {
                if let Ok(Some(loaded)) = doc_io::recover(&p, &slot.slot).await {
                    ui.write().recovery_summaries.insert(
                        slot.slot.as_str().to_owned(),
                        crate::core::lifecycle::design_summary(&loaded.document),
                    );
                }
            }
        }
        self.refresh_recent();
    }

    /// Documents queued by launch arguments, web `launchQueue` or macOS Opened events.
    fn drain_launches(&self, ctl: Ctl) {
        if self.ui.peek().busy || self.ui.peek().confirm.is_some() {
            return;
        }
        let queue = self.launches.read().clone();
        let next = {
            let mut q = queue.borrow_mut();
            if q.is_empty() { None } else { Some(q.remove(0)) }
        };
        if let Some(f) = next {
            self.open_launch(ctl, f);
        }
    }
}

/// Reads a dropped file: a native path where the webview gives one (so Save
/// writes back in place), else its bytes.
async fn dropped_file(f: &dioxus::html::FileData) -> Option<DroppedFile> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = f.path();
        if path.is_file() {
            return Some(DroppedFile::path(path));
        }
    }
    let bytes = f.read_bytes().await.ok()?;
    Some(DroppedFile::bytes(f.name(), bytes.to_vec(), f.content_type()))
}

/// The lifecycle host: wraps the router, provides [`DocCtl`], runs start-up
/// and autosave, sets the window title, handles drops, and shows the prompts,
/// dialogs, the "Download your file" bar and toasts over every route.
#[component]
pub fn DocHost(children: Element) -> Element {
    let ctl = use_ctl();
    let platform = use_context::<Platform>();
    let output = super::export::use_output();
    let doc = use_context_provider(|| DocCtl::new(platform.clone(), output));
    let host = super::style_panel::use_host();
    super::export::use_output_document(output, ctl, host);
    use_hook(move || {
        // Start the read before Router mounts. WebKit's navigation timing
        // entry can still name the first gallery link on a cached visit.
        let hash = document::eval(READ_HASH_JS);
        doc.bg(async move { doc.start(ctl, hash).await });
        doc.bg(async move {
            let mut n: u64 = 0;
            loop {
                sleep_ms(1000).await;
                doc.drain_launches(ctl);
                n += 1;
                if n.is_multiple_of(5) {
                    doc.autosave(ctl).await;
                }
            }
        });
    });
    // Clipboard text for the platform and paste requests.
    use_effect(move || {
        if !ctl.has_document() {
            return;
        }
        let (out, paste) = {
            let s = ctl.session.read();
            (s.ui.clipboard_out.clone(), s.ui.paste_request)
        };
        if out.is_none() && paste.is_none() {
            return;
        }
        spawn(async move {
            let mut session = ctl.session;
            {
                let mut s = session.write();
                s.ui.clipboard_out = None;
                s.ui.paste_request = None;
            }
            let p = doc.platform();
            if let Some(text) = out {
                // The internal clipboard already holds it; the platform's is a courtesy.
                let _ = p.clipboard.write_text(&text).await;
            }
            if let Some(at) = paste {
                let text = if p.caps.clipboard_read { p.clipboard.read_text().await.ok().flatten() } else { None };
                ctl.act(crate::core::state::Action::Clipboard(crate::core::state::ClipAction::Paste { text, at }));
            }
        });
    });
    // Shortcut and menu requests queued in the Session (Action::Doc).
    use_effect(move || {
        if !ctl.has_document() {
            return;
        }
        if let Some(req) = ctl.session.read().ui.doc_request {
            spawn(async move {
                let mut session = ctl.session;
                session.write().ui.doc_request = None;
                doc.request(ctl, req);
            });
        }
    });
    let dirty = ctl.dirty;
    let title =
        use_memo(move || if ctl.has_document() { doc.life.read().window_title(dirty()) } else { t("app-name") });
    let modified = use_memo(move || ctl.has_document() && doc.life.read().modified(dirty()));
    use_effect(move || {
        let m = modified();
        // Web: ask before closing a tab with unsaved work (A5).
        let _ = document::eval(&format!(
            "window.__knotDirty = {m}; if (!window.__knotBeforeUnload) {{ window.__knotBeforeUnload = true; \
             window.addEventListener('beforeunload', function (e) {{ if (window.__knotDirty) {{ e.preventDefault(); e.returnValue = ''; }} }}); }} return true;"
        ));
    });
    let dragging = doc.ui.read().dragging;
    let drop_enabled = platform.caps.drag_drop;
    #[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
    use_desktop_window(doc, ctl, modified, title);
    rsx! {
        // On the web the Editor shell sets the tab title: in route-split
        // release builds this host's title could come out empty and win.
        if cfg!(not(target_arch = "wasm32")) {
            document::Title { "{title}" }
        }
        div {
            class: "contents",
            "data-testid": "doc-host",
            ondragenter: move |e| {
                if drop_enabled && !doc.ui.peek().dragging {
                    e.prevent_default();
                    let mut ui = doc.ui;
                    ui.write().dragging = true;
                }
            },
            {children}
            if dragging {
                // `.doc-host` is `display: contents`, so the target is fixed to
                // the viewport; it must take pointer events (drop/leave fire on it).
                div {
                    class: "fixed inset-0 z-[1000] grid place-items-center bg-primary/10 border-4 border-dashed border-primary",
                    "data-testid": "drop-target",
                    role: "region",
                    aria_label: t("doc-drop"),
                    ondragover: move |e| e.prevent_default(),
                    ondragleave: move |_| {
                        let mut ui = doc.ui;
                        ui.write().dragging = false;
                    },
                    ondrop: move |e| {
                        e.prevent_default();
                        let mut ui = doc.ui;
                        ui.write().dragging = false;
                        doc.drop_files(ctl, e.files());
                    },
                    p { class: "pointer-events-none bg-base-100 rounded-box px-4 py-3 text-lg shadow-lg", {t("doc-drop")} }
                }
            }
            DownloadBar {}
            DownloadAsPrompt {}
            ConfirmPrompt {}
            RecoveryPrompt {}
            DocDialogs {}
            ToastView {}
        }
    }
}

/// Closes the window after the Save prompt (desktop; a no-op on the web,
/// where the tab closes itself after `beforeunload`).
fn close_window() {
    #[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
    if let Some(w) = try_consume_context::<dioxus::desktop::DesktopContext>() {
        w.set_close_behavior(dioxus::desktop::WindowCloseBehaviour::WindowCloses);
        w.close();
    }
}

/// Desktop window: the native title follows the lifecycle, and
/// closing a modified Document asks Save / Don't save / Cancel (A5). While
/// modified the window only hides on close; the request is turned into the
/// prompt and the window shown again.
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
fn use_desktop_window(doc: DocCtl, ctl: Ctl, modified: Memo<bool>, title: Memo<String>) {
    use dioxus::desktop::tao::event::{Event, WindowEvent};
    use dioxus::desktop::{DesktopContext, WindowCloseBehaviour, WryEventHandler};
    // No window under SSR or tests: nothing to do.
    let window = use_hook(try_consume_context::<DesktopContext>);
    let w = window.clone();
    use_effect(move || {
        let (title, modified) = (title(), modified());
        if let Some(w) = &w {
            w.set_title(&title);
            w.set_close_behavior(if modified {
                WindowCloseBehaviour::WindowHides
            } else {
                WindowCloseBehaviour::WindowCloses
            });
        }
    });
    dioxus::core::use_hook_with_cleanup(
        move || {
            let w = window?;
            let runtime = Runtime::current();
            let id = w.id();
            let handler = w.create_wry_event_handler(move |event, _| {
                #[cfg(target_os = "macos")]
                if let Event::Opened { urls } = event {
                    // Finder opens join the same queue as launch arguments and
                    // web launchQueue; busy operations and guards retain the queue.
                    runtime.in_scope(doc.scope, || {
                        let queue = doc.launches.read().clone();
                        for url in urls {
                            if let Ok(path) = url.to_file_path() {
                                queue.borrow_mut().push(LaunchFile::path(path));
                            }
                        }
                        doc.drain_launches(ctl);
                    });
                }
                if let Event::WindowEvent { event: WindowEvent::CloseRequested, window_id, .. } = event
                    && *window_id == id
                {
                    runtime.in_scope(doc.scope, || {
                        if doc.modified(&ctl) {
                            doc.bg(async move {
                                let w = dioxus::desktop::window();
                                w.set_visible(true);
                                w.set_focus();
                            });
                            doc.guard(ctl, Pending::Close);
                        }
                    });
                }
            });
            Some(handler)
        },
        |handler: Option<WryEventHandler>| {
            if let Some(h) = handler {
                h.remove();
            }
        },
    );
}

/// "Download as…" (no save picker): a name prompt, then a download.
#[component]
fn DownloadAsPrompt() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let Some(name) = doc.ui.read().download_as.clone() else { return rsx! {} };
    let mut ui = doc.ui;
    let mut close = move || ui.write().download_as = None;
    let mut go = move || {
        let typed = ui.peek().download_as.clone().unwrap_or_default();
        let fallback = doc.life.peek().suggested(&ctl.session.peek().doc.document);
        ui.write().download_as = None;
        doc.save(ctl, SaveHow::Named(download_name(&typed, &fallback)), None);
    };
    rsx! {
        Modal { title: t("doc-download-as"), onclose: move |_| close(),
            form {
                onsubmit: move |e| { e.prevent_default(); go(); },
                div { class: "flex items-center gap-2 my-2",
                    label { class: "label", r#for: "dl-name", {t("doc-file-name")} }
                    input {
                        id: "dl-name", class: "input input-sm flex-1 min-w-0", r#type: "text", autofocus: true, value: "{name}",
                        oninput: move |e| ui.write().download_as = Some(e.value()),
                    }
                }
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("doc-cancel")} }
                    button { r#type: "submit", class: "btn btn-sm btn-primary", {t("doc-download")} }
                }
            }
        }
    }
}

#[component]
fn DocDialogs() -> Element {
    let doc = use_doc();
    match doc.ui.read().dialog {
        Some(Dialog::Share) => rsx! { super::share::ShareDialog {} },
        Some(Dialog::Random) => rsx! { super::random::RandomDialog {} },
        Some(Dialog::Import) => rsx! { super::import::ImportDialog {} },
        Some(Dialog::NewDocument) => rsx! {},
        None => rsx! {},
    }
}

/// How much of the viewport a [`Modal`] takes.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ModalSize {
    /// daisyUI's default box (32 rem): prompts, Share, Random.
    #[default]
    Default,
    /// 44 rem: a form whose rows carry a control and a note (Import, Settings).
    Wide,
    /// Nearly the viewport (76 rem × 92 vh, scrolling): a page's worth of
    /// cards or lists over the Editor (Templates, Packs).
    Large,
}

impl ModalSize {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "modal-box",
            Self::Wide => "modal-box [max-inline-size:min(44rem,94vw)]",
            Self::Large => "modal-box [max-inline-size:min(76rem,97vw)] [max-block-size:92vh] overflow-y-auto",
        }
    }
}

/// A modal dialog frame: title, close on Esc, on the × button and on a click
/// on the backdrop, focus inside. daisyUI's `modal modal-open` is the
/// backdrop layer; `modal-box` carries the dialog role (ui::a11y traps focus
/// in `[role=dialog][aria-modal=true]`).
#[component]
pub fn Modal(
    title: String,
    onclose: EventHandler<()>,
    children: Element,
    size: Option<ModalSize>,
    #[props(default)] class: String,
    /// Optional fixed action region. Existing callers may keep actions in children.
    footer: Option<Element>,
) -> Element {
    let has_footer = footer.is_some();
    rsx! {
        div { class: "modal modal-open",
            div {
                class: "{size.unwrap_or_default().class()} {class}",
                class: if has_footer { "flex flex-col overflow-hidden! [max-block-size:92dvh]" } else { "" },
                "data-testid": "doc-modal",
                role: "dialog",
                aria_modal: "true",
                aria_label: "{title}",
                onkeydown: move |e| {
                    e.stop_propagation();
                    if e.key() == Key::Escape {
                        onclose.call(());
                    }
                },
                div { class: "modal-header flex shrink-0 items-center gap-2 mb-2 pe-8",
                    h2 { class: "text-lg font-bold flex-1 min-w-0 break-words m-0", "{title}" }
                    button { r#type: "button", class: "btn btn-sm btn-circle btn-ghost absolute top-2 end-2", "data-testid": "close", aria_label: t("ui-close"), onclick: move |_| onclose.call(()), lucide::X { ..icon_props() } }
                }
                if let Some(footer) = footer {
                    div { class: "modal-body min-h-0 min-w-0 overflow-y-auto overscroll-contain", {children} }
                    div { class: "modal-footer shrink-0", {footer} }
                } else {
                    // Existing full-height creation/output forms own their
                    // flex children. Preserve that structure for legacy callers.
                    {children}
                }
            }
            ModalBackdrop { onclose }
        }
    }
}

/// The click-to-close layer behind a dialog's `modal-box`: daisyUI's
/// `modal-backdrop` fills the `modal` grid cell beneath the box, so a click
/// that lands outside the box closes the dialog. Not a tab stop (Esc and the
/// × button are the keyboard's ways out); hidden from assistive technology.
#[component]
pub fn ModalBackdrop(onclose: EventHandler<()>) -> Element {
    rsx! {
        div {
            class: "modal-backdrop",
            "data-testid": "modal-backdrop",
            aria_hidden: "true",
            onclick: move |_| onclose.call(()),
        }
    }
}

#[component]
fn ConfirmPrompt() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let Some(pending) = doc.ui.read().confirm.clone() else { return rsx! {} };
    let name = doc.life.read().name();
    let close = move || {
        let mut ui = doc.ui;
        ui.write().confirm = None;
    };
    // Cancel: whatever was to follow the next load does not happen either.
    let cancel = move || doc.cancel_pending();
    let p_save = pending.clone();
    let p_discard = pending.clone();
    let primary = t(doc.life.read().primary(&doc.platform().caps).label_id());
    rsx! {
        Modal { title: t("doc-unsaved-title"), onclose: move |_| cancel(),
            footer: rsx! {
                div { class: "modal-action",
                    button {
                        r#type: "button", class: "btn btn-sm btn-outline btn-error me-auto",
                        onclick: move |_| { close(); doc.discard_and_run(ctl, p_discard.clone()); },
                        {t("doc-dont-save")}
                    }
                    button { r#type: "button", class: "btn btn-sm", autofocus: true, onclick: move |_| cancel(), {t("doc-cancel")} }
                    button {
                        r#type: "button", class: "btn btn-sm btn-primary",
                        onclick: move |_| { close(); doc.save(ctl, SaveHow::Save, Some(p_save.clone())); },
                        "{primary}"
                    }
                }
            },
            p { class: "my-2", {tf("doc-unsaved-body", &[("name", name.into())])} }
        }
    }
}

#[component]
fn RecoveryPrompt() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let ui = doc.ui.read();
    if let Some(slot) = ui.discard_recovery.clone() {
        let busy = ui.busy;
        let label = recovery_label(&slot, &ui);
        drop(ui);
        return rsx! {
            Modal { title: format!("{}?", t("doc-discard")),
                onclose: move |_| { let mut ui = doc.ui; ui.write().discard_recovery = None; },
                p { "{label}" }
                p { "This recovery copy will be permanently deleted. This cannot be undone." }
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm", autofocus: true,
                        onclick: move |_| { let mut ui = doc.ui; ui.write().discard_recovery = None; },
                        {t("doc-cancel")}
                    }
                    button { r#type: "button", class: "btn btn-sm btn-error", disabled: busy,
                        onclick: move |_| {
                            let mut ui = doc.ui;
                            ui.write().discard_recovery = None;
                            doc.discard_slot(slot.clone());
                        },
                        {t("doc-discard")}
                    }
                }
            }
        };
    }
    if ui.confirm.is_some() || !ui.show_recovery {
        return rsx! {};
    }
    let Some(slot) = ui.recovery.first().cloned() else { return rsx! {} };
    let tz = ui.tz_offset_min;
    let more = ui.recovery.len() - 1;
    let slots = ui.recovery.clone();
    let labels: Vec<_> = slots.iter().map(|s| recovery_label(s, &ui)).collect();
    let summary = ui.recovery_summaries.get(slot.slot.as_str()).cloned();
    let busy = ui.busy;
    drop(ui);
    let when = slot.saved_at.map(|w| crate::core::lifecycle::recovery_datetime(w, tz)).unwrap_or_else(|| "?".into());
    let (a, b, c, keep) = (slot.clone(), slot.clone(), slot.clone(), slot.clone());
    rsx! {
        Modal { title: t("doc-recover-title"), onclose: move |_| doc.keep_slot(c.clone()),
            footer: rsx! {
                div { class: "modal-action",
                    button { r#type: "button", class: "btn btn-sm btn-outline btn-error me-auto", disabled: busy,
                        onclick: move |_| { let mut ui = doc.ui; ui.write().discard_recovery = Some(b.clone()); }, {t("doc-discard")} }
                    button { r#type: "button", class: "btn btn-sm", autofocus: true, onclick: move |_| doc.keep_slot(keep.clone()), {t("doc-keep")} }
                    button { r#type: "button", class: "btn btn-sm btn-primary", disabled: busy, onclick: move |_| doc.recover(ctl, a.clone()), {t("doc-recover")} }
                }
            },
            if more > 0 {
                label { class: "label", r#for: "recovery-copy", {t("doc-recovery-copies")} }
                select { id: "recovery-copy", class: "select select-sm w-full min-w-0", disabled: busy,
                    onchange: move |e| {
                        let mut ui = doc.ui;
                        let mut u = ui.write();
                        if let Some(index) = u.recovery.iter().position(|s| s.slot.as_str() == e.value()) {
                            u.recovery.swap(0, index);
                        }
                    },
                    for (index, candidate) in slots.iter().enumerate() {
                        option { value: candidate.slot.as_str(), selected: index == 0, "{labels[index]}" }
                    }
                }
            }
            p { class: "my-2", {tf("doc-recover-body", &[("name", slot.origin_name.clone().into()), ("time", when.into())])} }
            if let Some(summary) = summary { p { "{summary}" } }
            p { class: "text-sm text-knot-muted", {t("doc-recover-privacy")} }
            if more > 0 { p { class: "text-sm text-knot-muted", {crate::t!("doc-recover-more", n = more)} } }
        }
    }
}

fn recovery_label(slot: &SlotInfo, ui: &DocUi) -> String {
    let when = slot
        .saved_at
        .map(|w| crate::core::lifecycle::recovery_datetime(w, ui.tz_offset_min))
        .unwrap_or_else(|| "?".into());
    let summary = ui.recovery_summaries.get(slot.slot.as_str()).map(String::as_str).unwrap_or("");
    format!("{} — {when} — {summary} — {}", slot.origin_name, slot.slot.as_str())
}

/// The persistent "Download your file" bar: a soft warning
/// strip fixed above the status bar, beneath dialogs.
#[component]
fn DownloadBar() -> Element {
    let ctl = use_ctl();
    if !ctl.has_document() {
        return rsx! {};
    }
    let doc = use_doc();
    let caps = doc.platform().caps;
    let dirty = (ctl.dirty)();
    let show = doc.life.read().show_download_bar(&caps, dirty) && !doc.ui.read().bar_dismissed;
    if !show {
        return rsx! {};
    }
    rsx! {
        div {
            class: "alert alert-warning alert-soft text-sm flex flex-wrap items-center gap-3 fixed inset-x-0 bottom-9 mx-auto w-fit [max-inline-size:94vw] z-20 shadow-lg",
            role: "status",
            span { {t("doc-download-bar")} }
            button {
                r#type: "button", class: "btn btn-sm btn-ghost",
                onclick: move |_| { let mut ui = doc.ui; ui.write().bar_dismissed = true; },
                {t("ui-not-now")}
            }
            button { r#type: "button", class: "btn btn-sm btn-primary", onclick: move |_| doc.save(ctl, SaveHow::Save, None), {t("doc-download-now")} }
        }
    }
}

/// Persistence failures own a managed modal; informational toasts remain in
/// the bottom end corner. Action buttons must participate in modal isolation.
#[component]
fn ToastView() -> Element {
    let doc = use_doc();
    let ctl = use_ctl();
    let failure = doc.ui.read().persistence_error.clone();
    let busy = doc.ui.read().busy;
    rsx! {
        // Last modal in DocHost: the shared a11y manager makes this the active
        // focus boundary and isolates retained origin dialogs, not the actions.
        if let Some(failure) = failure {
            Modal { title: t("doc-persistence-error-title"), onclose: move |_| { if !busy { doc.dismiss_persistence_error(); } },
                footer: rsx! {
                    div { class: "modal-action flex-wrap",
                        if ctl.has_document() && !matches!(failure.retry, PersistenceRetry::DiscardSlot(_)) {
                            button { r#type: "button", class: "btn btn-sm me-auto", disabled: busy,
                                onclick: {
                                    let then = match &failure.retry {
                                        PersistenceRetry::Save { then, .. } => then.clone(),
                                        _ => None,
                                    };
                                    move |_| doc.save(ctl, SaveHow::SaveAs, then.clone())
                                },
                                {t(if doc.platform().caps.save_as_dialog { "doc-save-as" } else { "doc-download" })}
                            }
                        }
                        button { r#type: "button", class: "btn btn-sm", autofocus: true, disabled: busy,
                            onclick: move |_| doc.dismiss_persistence_error(), {t("ui-close")}
                        }
                        button { r#type: "button", class: "btn btn-sm btn-primary", disabled: busy,
                            onclick: {
                                let retry = failure.retry.clone();
                                move |_| doc.retry_persistence(ctl, retry.clone())
                            },
                            {t("doc-retry")}
                        }
                    }
                },
                div { class: "alert alert-error text-sm break-words", "data-testid": "persistence-error", role: "alert",
                    "{failure.text}"
                }
            }
        }
        div { class: "studio-toast z-[1000] [max-inline-size:94vw]",
            ToastMessage {}
        }
    }
}

/// Output dialogs own their confirmation so it stays inside the focus boundary.
#[component]
pub(super) fn ToastMessage() -> Element {
    let Some(doc) = try_use_context::<DocCtl>() else { return rsx! {} };
    let toast = doc.ui.read().toast.clone();
    rsx! {
        if let Some(toast) = toast {
            div {
                // Spoken through the shell's live regions (ui::a11y::Announcer).
                class: if toast.error { "alert alert-error text-sm" } else { "alert alert-info text-sm" },
                span { "{toast.text}" }
                button {
                    r#type: "button", class: "btn btn-xs btn-circle btn-ghost justify-self-end text-inherit", aria_label: t("ui-close"),
                    onclick: move |_| { let mut ui = doc.ui; ui.write().toast = None; },
                    lucide::X { ..icon_props() }
                }
            }
        }
    }
}

/// The document title in the menu bar: `name ●` / `name — downloaded copy`.
#[component]
pub fn DocTitle() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let dirty = (ctl.dirty)();
    let title = doc.life.read().doc_title(dirty);
    // Keep Template attribution accessible alongside the lifecycle title.
    let note = use_memo(move || {
        let s = ctl.session.read();
        let meta = &s.doc.document.meta;
        crate::core::templates::template_id(&s.doc.document)
            .map(|_| (meta.notes.clone().unwrap_or_default(), meta.licence.clone().unwrap_or_default()))
    });
    let note =
        note().map(|(note, licence)| tf("doc-template-note", &[("note", note.into()), ("licence", licence.into())]));
    rsx! {
        span { class: "text-sm text-knot-muted truncate min-w-0", "data-testid": "doc-title", title: note.as_ref().map_or_else(|| title.clone(), |n| format!("{title} — {n}")), "{title}" }
        if let Some(n) = note.as_ref() { span { class: "sr-only", "{n}" } }
    }
}

/// The save segment of the status bar.
#[component]
pub fn SaveStatus() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let dirty = (ctl.dirty)();
    let tz = doc.ui.read().tz_offset_min;
    let text = doc.life.read().status(&doc.platform().caps, dirty, tz);
    rsx! { span { class: "text-sm text-knot-muted truncate", role: "status", "{text}" } }
}

/// Header lifecycle actions. Random and Import live in the Document menu.
#[component]
pub fn HeaderDocActions() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let caps = doc.platform().caps;
    let primary = doc.life.read().primary(&caps);
    let busy = doc.ui.read().busy;
    rsx! {
        div { class: "studio-doc-actions flex items-center gap-1",
            button {
                r#type: "button", class: "btn btn-sm", disabled: busy, title: "{t(primary.label_id())} ({shortcut_label(\"Mod+S\")})",
                onclick: move |_| doc.request(ctl, DocAction::Save),
                {t(primary.label_id())}
            }
            button { r#type: "button", class: "btn btn-sm", title: "{t(\"doc-share\")} ({shortcut_label(\"Mod+Shift+L\")})", onclick: move |_| doc.request(ctl, DocAction::Share), {t("doc-share")} }
        }
    }
}

/// Document commands. Native details is the sole disclosure state owner;
/// ui::a11y handles dismissal, command navigation and visible opener focus.
#[component]
pub fn FileMenu() -> Element {
    let ctl = use_ctl();
    let doc = use_doc();
    let caps = doc.platform().caps;
    let ui = doc.ui.read();
    let recent = ui.recent.clone();
    let has_recent = !recent.is_empty();
    let busy = ui.busy;
    let recoverable = !ui.recovery.is_empty();
    drop(ui);
    let primary = doc.life.read().primary(&caps);
    let save_as_id = if caps.save_as_dialog { "doc-save-as" } else { "doc-download-as" };
    let item = move |id: &'static str, keys: &'static str, action: DocAction| {
        rsx! {
            li { role: "none",
                button {
                    r#type: "button", role: "menuitem", disabled: busy,
                    class: "flex justify-between gap-4 border-0",
                    onclick: move |_| doc.request(ctl, action),
                    span { {t(id)} }
                    if !keys.is_empty() { kbd { class: "kbd kbd-sm", {shortcut_label(keys)} } }
                }
            }
        }
    };
    rsx! {
        details { class: "studio-dropdown", "data-testid": "file-menu", "data-studio-menu": "true",
            summary {
                class: "btn btn-sm btn-ghost",
                aria_haspopup: "menu",
                aria_controls: "document-menu",
                onclick: move |_| doc.refresh_recent(),
                {t("studio-document-menu")} lucide::ChevronDown { ..icon_props() }
            }
                ul {
                    id: "document-menu",
                    class: "knot-popover menu bg-base-100 border border-knot-border rounded-box shadow-lg flex-nowrap",
                    role: "menu", aria_label: t("studio-document-menu"),
                    {item("doc-new", "Mod+N", DocAction::New)}
                    {item("doc-new-shape-fill", "", DocAction::NewShapeFill)}
                    {item("doc-open", "Mod+O", DocAction::Open)}
                    li { role: "none",
                        span { class: "menu-title", {t("doc-open-recent")} }
                        ul { role: "group", aria_label: t("doc-open-recent"), class: "max-h-48 overflow-y-auto overscroll-contain min-w-0",
                            if !has_recent {
                                li { role: "none", span { class: "menu-title font-normal text-knot-muted", {t("doc-recent-empty")} } }
                            }
                            for (i, entry) in recent.into_iter().enumerate() {
                                li { role: "none", key: "{i}",
                                    button {
                                        r#type: "button", role: "menuitem",
                                        class: if entry.missing { "border-0 min-w-0 line-through text-knot-muted" } else { "border-0 min-w-0" },
                                        disabled: entry.missing || busy,
                                        title: format!("{} — {}", entry.name, if entry.missing { t("doc-recent-missing") } else { entry.location_hint.clone().unwrap_or_default() }),
                                        onclick: {
                                            let entry = entry.clone();
                                            move |_| {
                                                doc.guard(ctl, Pending::OpenRecent(entry.clone()));
                                            }
                                        },
                                        span { class: "truncate block min-w-0", "{entry.name}" }
                                    }
                                }
                            }
                            if has_recent {
                                li { role: "none",
                                    button {
                                        r#type: "button", role: "menuitem", class: "border-0",
                                        onclick: move |_| doc.clear_recent(),
                                        {t("doc-clear-recent")}
                                    }
                                }
                            }
                        }
                    }
                    {item(primary.label_id(), "Mod+S", DocAction::Save)}
                    {item(save_as_id, "Mod+Shift+S", DocAction::SaveAs)}
                    if recoverable {
                        li { role: "none", button { r#type: "button", role: "menuitem", disabled: busy,
                            onclick: move |_| { let mut ui = doc.ui; ui.write().show_recovery = true; },
                            {t("doc-recovery-copies")}
                        } }
                    }
                    // Empty `li`: daisyUI's menu draws it as a rule.
                    li { role: "separator" }
                    {item("doc-import", "", DocAction::Import)}
                    {item("doc-import-underlay", "", DocAction::ImportUnderlay)}
                    {item("doc-share", "Mod+Shift+L", DocAction::Share)}
                    {item("doc-random", "", DocAction::Random)}
                }
        }
    }
}

/// Formats a seed or code for the clipboard and confirms with a toast.
pub fn copy_text(doc: DocCtl, text: String, done_id: &'static str) {
    let p = doc.platform();
    doc.bg(async move {
        match p.clipboard.write_text(&text).await {
            Ok(()) => doc.toast(t(done_id), false),
            Err(e) => {
                if let Some(m) = doc_io::platform_error(&e) {
                    doc.toast(m, true);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Style;
    use knotwork_platform::contract::DialogScript;
    use knotwork_platform::memory::MemoryStore;

    fn new_grid(doc: DocCtl) -> Pending {
        Pending::Load(Box::new(Loaded {
            document: Document::new(Design::grid(GridSource::new(8, 8)), Style::default()),
            lifecycle: Lifecycle::untitled(doc.fresh_id()),
            notices: vec![],
        }))
    }

    #[derive(Clone)]
    struct Harness {
        platform: Platform,
        controls: Rc<RefCell<Option<(Ctl, DocCtl)>>>,
    }

    fn root(h: Harness) -> Element {
        let ctl = use_context_provider(|| Ctl::new(crate::core::state::Session::default()));
        let output = super::super::export::use_output();
        let doc = use_context_provider(|| DocCtl::new(h.platform.clone(), output));
        use_hook(move || doc.sync_output(ctl));
        *h.controls.borrow_mut() = Some((ctl, doc));
        rsx! { ConfirmPrompt {} RecoveryPrompt {} DocDialogs {} ToastView {} FileMenu {} }
    }

    fn harness() -> (VirtualDom, Ctl, DocCtl, Rc<MemoryStore>) {
        let store = Rc::new(MemoryStore::new());
        let mut platform = Platform::memory();
        platform.store = store.clone();
        let controls = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new_with_props(root, Harness { platform, controls: controls.clone() });
        dom.rebuild_in_place();
        let (ctl, doc) = controls.borrow().unwrap();
        (dom, ctl, doc, store)
    }

    fn flush(dom: &mut VirtualDom) {
        for _ in 0..8 {
            dom.render_immediate_to_vec();
        }
    }

    fn work_root(h: Harness) -> Element {
        use_context_provider(|| h.platform.clone());
        let ctl = use_context_provider(|| {
            Ctl::new(crate::core::state::Session::new(Document::new(
                Design::grid(GridSource::new(20, 20)),
                Style::default(),
            )))
        });
        let output = super::super::export::use_output();
        let doc = use_context_provider(|| DocCtl::new(h.platform.clone(), output));
        use_hook(move || doc.sync_output(ctl));
        *h.controls.borrow_mut() = Some((ctl, doc));
        rsx! { DocTitle {} SaveStatus {} DownloadBar {} super::super::style_panel::StyleContents { active: false } }
    }

    #[test]
    fn retained_editor_work_counts_20x20() {
        use crate::core::work_counts::take;
        let controls = Rc::new(RefCell::new(None));
        let mut dom =
            VirtualDom::new_with_props(work_root, Harness { platform: Platform::memory(), controls: controls.clone() });
        dom.rebuild_in_place();
        flush(&mut dom);
        let (mut ctl, doc) = controls.borrow().unwrap();
        take();
        for i in 0..10 {
            dom.runtime().in_scope(ScopeId::ROOT, || {
                // Geometry-independent input: retained controls and dirty consumers
                // should not redo their work for pointer/selection changes.
                ctl.session.write().editor.pointer_mm = Some(crate::core::geometry::P2 { x: i as f64, y: 1.0 });
            });
            flush(&mut dom);
        }
        let navigation = take();
        dom.runtime().in_scope(ScopeId::ROOT, || {
            for _ in 0..10 {
                ctl.session.write().act(crate::core::state::Action::GlobalFlip, None, 0.0);
                doc.sync_output(ctl);
            }
        });
        let edits = take();
        let mut fab = crate::core::fab_export::FabState::default();
        let mut document = ctl.session.peek().document_snapshot();
        fab.write_snapshots(&mut document).unwrap();
        fab.presets_inline = document.presets_inline;
        take();
        for _ in 0..10 {
            fab.checked_profile().unwrap();
            fab.material();
        }
        let presets = take();
        eprintln!("20x20 work: navigation={navigation:?}; edits={edits:?}; presets={presets:?}");
        assert_eq!(navigation.dirty, 10);
        assert_eq!(navigation.style, 0);
        assert_eq!(edits.output_settings, 0);
        assert!(presets.referenced <= 1);
        assert!(presets.profile <= 1);
    }

    #[test]
    fn foreground_save_waits_for_inflight_recovery_write() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, doc, store) = harness();
        store.dialogs().choose_save("after-recovery.knot");
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().autosaving = true;
            doc.save(ctl, SaveHow::Save, None);
        });
        flush(&mut dom);
        assert!(doc.ui.peek().busy);
        assert!(doc.life.peek().saved_wall.is_none());
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().autosaving = false;
        });
        runtime.block_on(tokio::time::sleep(std::time::Duration::from_millis(20)));
        flush(&mut dom);
        assert!(!doc.ui.peek().busy);
        assert_eq!(doc.life.peek().name(), "after-recovery.knot");
    }

    #[test]
    fn launch_queue_retains_opened_documents_while_busy_or_confirming() {
        let (mut dom, ctl, doc, _) = harness();
        let document = Document::new(Design::grid(GridSource::new(3, 7)), Style::default());
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let queue = doc.launches.read().clone();
            queue.borrow_mut().push(LaunchFile::bytes("finder.knot", doc_io::to_bytes(&document).unwrap(), None));
            let mut ui = doc.ui;
            ui.write().busy = true;
            doc.drain_launches(ctl);
            assert_eq!(queue.borrow().len(), 1);
            ui.write().busy = false;
            ui.write().confirm = Some(new_grid(doc));
            doc.drain_launches(ctl);
            assert_eq!(queue.borrow().len(), 1);
            doc.cancel_pending();
            doc.drain_launches(ctl);
            assert!(queue.borrow().is_empty());
        });
        flush(&mut dom);
        assert_eq!(ctl.session.peek().document_snapshot(), document);
        assert_eq!(doc.life.peek().name(), "finder.knot");
    }

    #[test]
    fn save_completion_does_not_mark_re_adopted_recovery_clean() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, doc, store) = harness();
        store.dialogs().choose_save("old.knot");
        dom.runtime().in_scope(ScopeId::ROOT, || {
            doc.save(ctl, SaveHow::Save, None);
            let id = doc.life.peek().doc_id.clone();
            doc.load(
                ctl,
                Loaded {
                    document: Document::new(Design::grid(GridSource::new(7, 3)), Style::default()),
                    lifecycle: Lifecycle::recovered(&id, None, "recovered.knot"),
                    notices: vec![],
                },
            );
        });
        flush(&mut dom);
        assert!(doc.modified(&ctl));
        assert!(doc.life.peek().unsaved_load);
        assert_eq!(ctl.session.peek().grid().unwrap().cols, 7);
    }

    #[test]
    fn delayed_first_save_preserves_output_edits_and_drafts_after_snapshot_capture() {
        use crate::core::quantity::NumLocale;
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, mut doc, store) = harness();
        let original_margin = doc.output.print.peek().margin_mm;
        assert!(ctl.session.peek().doc.document.presets_inline.is_empty());
        store.dialogs().choose_save("first-output.knot");
        dom.runtime().in_scope(ScopeId::ROOT, || {
            // Hold the actual foreground save at its recovery-I/O boundary.
            // No output edit precedes this first save: capture adds the initial
            // Preset snapshots after sync_output has recorded its baseline.
            doc.ui.write().autosaving = true;
            doc.save(ctl, SaveHow::Save, None);
        });
        flush(&mut dom);
        assert!(doc.ui.peek().busy);
        assert!(!ctl.session.peek().doc.document.presets_inline.is_empty());
        dom.runtime().in_scope(ScopeId::ROOT, || {
            doc.output.print.write().margin_mm = original_margin + 7.0;
            doc.output.export.write().filename = Some("pending-screen.svg".into());
            doc.output.export.write().set_size_text("unfinished size".into(), NumLocale::Point);
            doc.output.fab.write().filename = Some("pending-cut.svg".into());
            doc.ui.write().autosaving = false;
        });
        runtime.block_on(tokio::time::sleep(std::time::Duration::from_millis(20)));
        flush(&mut dom);
        assert!(!doc.ui.peek().busy);
        let crate::core::lifecycle::Origin::File(handle) = doc.life.peek().origin.clone() else { panic!() };
        let saved = knotwork_format::parse(&store.file_bytes(&handle).unwrap()).unwrap().document;
        assert_eq!(super::super::print::restore_print(saved.fabrication.as_ref()).margin_mm, original_margin);
        assert_eq!(doc.output.print.peek().margin_mm, original_margin + 7.0);
        assert_eq!(doc.output.export.peek().filename.as_deref(), Some("pending-screen.svg"));
        assert_eq!(doc.output.export.peek().size_text, "unfinished size");
        assert_eq!(doc.output.fab.peek().filename.as_deref(), Some("pending-cut.svg"));
        assert_eq!(doc.output.fab.peek().presets_inline, ctl.session.peek().doc.document.presets_inline);
        assert_eq!(
            super::super::print::restore_print(ctl.session.peek().doc.document.fabrication.as_ref()).margin_mm,
            original_margin + 7.0,
        );
        assert!(ctl.session.peek().is_dirty(), "only the original margin reached persistence");
    }

    #[test]
    fn save_flushes_output_before_effects_and_new_adoption_resets_controls() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, doc, store) = harness();
        store.dialogs().choose_save("output.knot");
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut output = doc.output;
            output.print.write().margin_mm = 23.5;
            doc.save(ctl, SaveHow::Save, None);
            // No render between these inputs: only the first value belongs to disk.
            output.print.write().margin_mm = 24.5;
        });
        flush(&mut dom);
        dom.runtime().in_scope(ScopeId::ROOT, || doc.sync_output(ctl));
        assert!(doc.modified(&ctl));
        let crate::core::lifecycle::Origin::File(handle) = doc.life.peek().origin.clone() else { panic!() };
        let saved = knotwork_format::parse(&store.file_bytes(&handle).unwrap()).unwrap().document;
        assert_eq!(super::super::print::restore_print(saved.fabrication.as_ref()).margin_mm, 23.5);
        dom.runtime().in_scope(ScopeId::ROOT, || {
            doc.run(ctl, new_grid(doc));
            assert_eq!(*doc.output.print.peek(), Default::default());
            assert!(!ctl.session.peek().is_dirty());
        });
    }

    #[test]
    fn async_save_b_then_undo_a_reprompts_and_redo_matches_disk() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, doc, store) = harness();
        store.dialogs().choose_save("saved-b.knot");
        dom.runtime().in_scope(ScopeId::ROOT, || {
            ctl.act(crate::core::state::Action::GlobalFlip);
            doc.save(ctl, SaveHow::Save, Some(new_grid(doc)));
            ctl.act(crate::core::state::Action::Undo);
        });
        flush(&mut dom);
        assert!(doc.modified(&ctl), "saving B must invalidate A's old saved marker");
        assert!(doc.ui.peek().confirm.is_some(), "replacement must ask about unsaved A");
        dom.runtime().in_scope(ScopeId::ROOT, || {
            doc.cancel_pending();
            ctl.act(crate::core::state::Action::Redo);
        });
        flush(&mut dom);
        assert!(!doc.modified(&ctl));
        let crate::core::lifecycle::Origin::File(handle) = doc.life.peek().origin.clone() else { panic!() };
        assert_eq!(
            store.file_bytes(&handle).unwrap(),
            doc_io::to_bytes(&ctl.session.peek().document_snapshot()).unwrap()
        );
    }

    #[test]
    fn editor_changes_during_picker_or_discard_are_guarded() {
        use crate::core::state::Action;
        for discard in [false, true] {
            let (mut dom, ctl, doc, store) = harness();
            store.dialogs().pick(
                "chosen.knot",
                &doc_io::to_bytes(&Document::new(Design::grid(GridSource::new(6, 5)), Style::default())).unwrap(),
            );
            dom.runtime().in_scope(ScopeId::ROOT, || {
                if discard {
                    doc.discard_and_run(ctl, new_grid(doc));
                } else {
                    doc.run(ctl, Pending::Open);
                }
                ctl.act(Action::SetView(crate::core::derive::ViewChoice::Skeleton));
            });
            flush(&mut dom);
            assert!(doc.ui.peek().confirm.is_some(), "persisted View changed during async decision");
            assert_eq!(ctl.session.peek().editor.view.kind, crate::core::derive::ViewKind::Skeleton);
        }
    }

    #[test]
    fn recovery_discard_confirmation_identifies_copy_and_keeps_it_until_confirmed() {
        let (mut dom, _, doc, _) = harness();
        let slot =
            SlotInfo { slot: SlotId::new("copy-id"), origin_name: "Untitled".into(), saved_at: Some(0), size: 1 };
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            let mut u = ui.write();
            u.recovery = vec![slot.clone()];
            u.recovery_summaries.insert("copy-id".into(), "Grid 4 × 5".into());
            u.discard_recovery = Some(slot.clone());
        });
        flush(&mut dom);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("1970-01-01") && html.contains("Grid 4 × 5") && html.contains("copy-id"));
        assert!(html.contains("permanently deleted") && html.contains("autofocus"));
        assert_eq!(doc.ui.peek().recovery, vec![slot]);
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().discard_recovery = None;
        });
        flush(&mut dom);
        assert_eq!(doc.ui.peek().recovery.len(), 1, "cancel retains the recovery copy");
    }

    #[test]
    fn guarded_draft_cancel_and_cancelled_save_preserve_dialog_until_adoption() {
        for dialog in [Dialog::Import, Dialog::Share] {
            let (mut dom, ctl, doc, _) = harness();
            dom.runtime().in_scope(ScopeId::ROOT, || {
                ctl.act(crate::core::state::Action::Resize(4, 4));
                let mut ui = doc.ui;
                ui.write().dialog = Some(dialog);
                let candidate = Document::new(Design::grid(GridSource::new(2, 5)), Style::default());
                doc.open_untitled(ctl, candidate, vec![]);
                assert!(doc.ui.peek().confirm.is_some());
                doc.cancel_pending();
                assert_eq!(doc.ui.peek().dialog, Some(dialog));
                assert_eq!(ctl.session.peek().doc.grid().unwrap().cols, 4);
                let candidate = Document::new(Design::grid(GridSource::new(2, 5)), Style::default());
                doc.open_untitled(ctl, candidate, vec![]);
                let pending = ui.write().confirm.take().unwrap();
                doc.save(ctl, SaveHow::Save, Some(pending));
            });
            flush(&mut dom);
            assert_eq!(doc.ui.peek().dialog, Some(dialog), "cancelled picker retains draft");
            assert!(doc.modified(&ctl));
            dom.runtime().in_scope(ScopeId::ROOT, || {
                doc.open_untitled(ctl, Document::new(Design::grid(GridSource::new(2, 5)), Style::default()), vec![]);
                let mut ui = doc.ui;
                let pending = ui.write().confirm.take().unwrap();
                doc.discard_and_run(ctl, pending);
            });
            flush(&mut dom);
            assert_eq!(doc.ui.peek().dialog, None);
            assert_eq!(ctl.session.peek().doc.grid().unwrap().cols, 2);
            assert!(doc.modified(&ctl), "imported content has never been persisted");
        }
    }

    #[test]
    fn dont_save_then_open_picker_does_not_ask_twice() {
        let (mut dom, ctl, doc, store) = harness();
        let bytes = doc_io::to_bytes(&Document::new(Design::grid(GridSource::new(2, 5)), Style::default())).unwrap();
        store.dialogs().pick("chosen.knot", &bytes);
        dom.runtime().in_scope(ScopeId::ROOT, || {
            ctl.act(crate::core::state::Action::Resize(4, 4));
            doc.request(ctl, DocAction::Open);
            let mut ui = doc.ui;
            let pending = ui.write().confirm.take().unwrap();
            doc.discard_and_run(ctl, pending);
        });
        flush(&mut dom);
        assert_eq!(store.dialogs().shown(), 1);
        assert!(doc.ui.peek().confirm.is_none());
        assert_eq!(doc.life.peek().name(), "chosen.knot");
        assert!(!doc.modified(&ctl));
    }

    #[test]
    fn cancelled_open_keeps_dirty_document_and_new_edits_require_confirmation() {
        let (mut dom, ctl, doc, store) = harness();
        dom.runtime().in_scope(ScopeId::ROOT, || {
            ctl.act(crate::core::state::Action::Resize(4, 4));
            doc.discard_and_run(ctl, Pending::Open);
        });
        flush(&mut dom);
        assert!(doc.modified(&ctl));
        assert_eq!(ctl.session.peek().doc.grid().unwrap().cols, 4);

        let bytes = doc_io::to_bytes(&Document::new(Design::grid(GridSource::new(2, 5)), Style::default())).unwrap();
        store.dialogs().pick("chosen.knot", &bytes);
        dom.runtime().in_scope(ScopeId::ROOT, || {
            doc.run(ctl, Pending::Open);
            ctl.act(crate::core::state::Action::Resize(6, 4));
        });
        flush(&mut dom);
        assert!(doc.ui.peek().confirm.is_some(), "edits during picker were not authorised for discard");
        assert_eq!(ctl.session.peek().doc.grid().unwrap().cols, 6);
    }

    #[test]
    fn kept_recovery_remains_accessible_without_reprompting() {
        let (mut dom, _, doc, _) = harness();
        let slot = SlotInfo { slot: SlotId::new("kept"), origin_name: "Retained".into(), saved_at: None, size: 1 };
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().recovery = vec![slot.clone()];
            ui.write().show_recovery = true;
            doc.keep_slot(slot.clone());
        });
        flush(&mut dom);
        assert_eq!(doc.ui.peek().recovery, vec![slot]);
        let html = dioxus_ssr::render(&dom);
        assert!(!html.contains("role=\"dialog\""));
        assert!(html.contains("Recovery copies…"));
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().show_recovery = true;
        });
        flush(&mut dom);
        assert!(dioxus_ssr::render(&dom).contains("Retained"));
    }

    #[test]
    fn unsaved_prompt_orders_destructive_cancel_primary_and_focuses_cancel() {
        let (mut dom, ctl, doc, _) = harness();
        dom.runtime().in_scope(ScopeId::ROOT, || {
            ctl.act(crate::core::state::Action::Resize(4, 4));
            doc.guard(ctl, Pending::Open);
        });
        flush(&mut dom);
        let html = dioxus_ssr::render(&dom);
        let start = html.find("modal-action").unwrap();
        let actions = &html[start..];
        let discard = actions.find("Don’t save").unwrap();
        let cancel = actions.find(">Cancel<").unwrap();
        let primary = actions.find(">Save<").unwrap();
        assert!(discard < cancel && cancel < primary);
        let cancel_button = &actions[actions[..cancel].rfind("<button").unwrap()..cancel];
        assert!(cancel_button.contains("autofocus"));
    }

    #[test]
    fn failed_save_is_actionable_and_does_not_consume_adoption() {
        let (mut dom, ctl, doc, store) = harness();
        let handle = store.insert_file("missing.knot", b"{}");
        store.remove_file(&handle);
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut life = doc.life;
            life.set(Lifecycle::opened("missing", Some(handle), "missing.knot"));
            ctl.act(crate::core::state::Action::Resize(4, 4));
            doc.save(ctl, SaveHow::Save, Some(Pending::Open));
        });
        flush(&mut dom);
        let failure = doc.ui.peek().persistence_error.clone().unwrap();
        assert!(matches!(failure.retry, PersistenceRetry::Save { then: Some(Pending::Open), .. }));
        assert!(doc.modified(&ctl));
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("persistence-error"));
        assert!(html.contains(">Retry<"));
        assert!(html.contains("Save As…"));
        dom.runtime().in_scope(ScopeId::ROOT, || {
            // A separate success notice must not replace the persistence error.
            let mut ui = doc.ui;
            ui.write().toast = Some(Toast { id: 1, text: "Code copied".into(), error: false });
        });
        flush(&mut dom);
        assert_eq!(doc.ui.peek().persistence_error, Some(failure));
    }

    /// The a11y manager isolates siblings of the last modal. Persistence
    /// actions must therefore be inside that dialog, not merely above it by z-index.
    fn assert_error_in_active_dialog(html: &str) {
        let error = html.find("data-testid=\"persistence-error\"").unwrap();
        let active = html.rfind("role=\"dialog\"").expect("an active modal");
        assert!(active < error, "persistence actions must follow the active dialog's opening tag");
        let mut depth = 1;
        for tag in html[active..error].split('<').skip(1) {
            if tag.starts_with("div ") || tag.starts_with("div>") {
                depth += 1;
            } else if tag.starts_with("/div>") {
                depth -= 1;
            }
            assert!(depth > 0, "persistence actions are an inert sibling outside the active modal");
        }
        assert!(depth > 0, "persistence actions are an inert sibling outside the active modal");
        assert!(html[active..].contains("autofocus"), "error dialog has a safe focus entry");
    }

    #[test]
    fn persistence_error_actions_stay_inside_active_modal_with_retained_origins() {
        for dialog in [Dialog::Import, Dialog::Share] {
            let (mut dom, ctl, doc, store) = harness();
            let handle = store.insert_file("missing.knot", b"{}");
            store.remove_file(&handle);
            dom.runtime().in_scope(ScopeId::ROOT, || {
                let mut life = doc.life;
                life.set(Lifecycle::opened("missing", Some(handle), "missing.knot"));
                let mut ui = doc.ui;
                ui.write().dialog = Some(dialog);
                doc.save(ctl, SaveHow::Save, Some(Pending::Open));
            });
            flush(&mut dom);
            assert_eq!(doc.ui.peek().dialog, Some(dialog));
            assert_error_in_active_dialog(&dioxus_ssr::render(&dom));
            assert!(matches!(
                doc.ui.peek().persistence_error.as_ref().map(|e| &e.retry),
                Some(PersistenceRetry::Save { then: Some(Pending::Open), .. })
            ));
        }

        let (mut dom, _, doc, _) = harness();
        let slot = SlotInfo { slot: SlotId::new("kept"), origin_name: "Retained".into(), saved_at: None, size: 1 };
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().recovery = vec![slot.clone()];
            ui.write().show_recovery = true;
            doc.persistence_failed("Cannot remove recovery copy".into(), PersistenceRetry::DiscardSlot(slot));
        });
        flush(&mut dom);
        assert_error_in_active_dialog(&dioxus_ssr::render(&dom));
        assert!(doc.ui.peek().show_recovery);
    }

    #[test]
    fn dismissing_error_returns_to_pending_decision_without_cancelling_draft() {
        let (mut dom, ctl, doc, _) = harness();
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut ui = doc.ui;
            ui.write().dialog = Some(Dialog::Import);
            doc.persistence_failed(
                "Save failed".into(),
                PersistenceRetry::Save { how: SaveHow::Save, then: Some(Pending::Open) },
            );
            doc.dismiss_persistence_error();
            assert_eq!(ui.peek().confirm, Some(Pending::Open));
            assert_eq!(ui.peek().dialog, Some(Dialog::Import));
            assert!(ui.peek().persistence_error.is_none());
        });
        flush(&mut dom);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("Unsaved changes"));
        assert!(html.contains("modal-body") && html.contains("modal-footer"));
        dom.runtime().in_scope(ScopeId::ROOT, || doc.cancel_pending());
        flush(&mut dom);
        assert_eq!(doc.ui.peek().dialog, Some(Dialog::Import));
        assert!(ctl.has_document());
    }

    #[test]
    fn failed_save_can_retry_save_as_then_adopt_without_closing_origin() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        let _runtime = runtime.enter();
        let (mut dom, ctl, doc, store) = harness();
        let handle = store.insert_file("missing.knot", b"{}");
        store.remove_file(&handle);
        dom.runtime().in_scope(ScopeId::ROOT, || {
            let mut life = doc.life;
            life.set(Lifecycle::opened("missing", Some(handle), "missing.knot"));
            let mut ui = doc.ui;
            ui.write().dialog = Some(Dialog::Share);
            let document = Document::new(Design::grid(GridSource::new(5, 2)), Style::default());
            let pending = Pending::Load(Box::new(Loaded {
                document,
                lifecycle: Lifecycle::untitled("candidate"),
                notices: vec![],
            }));
            doc.save(ctl, SaveHow::Save, Some(pending));
        });
        flush(&mut dom);
        let PersistenceRetry::Save { then, .. } = doc.ui.peek().persistence_error.clone().unwrap().retry else {
            panic!("save continuation")
        };
        // Cancelled Save As must leave the error, candidate and origin intact.
        dom.runtime().in_scope(ScopeId::ROOT, || doc.save(ctl, SaveHow::SaveAs, then.clone()));
        flush(&mut dom);
        assert_eq!(doc.ui.peek().dialog, Some(Dialog::Share));
        assert!(doc.ui.peek().persistence_error.is_some());
        assert_error_in_active_dialog(&dioxus_ssr::render(&dom));
        store.dialogs().choose_save("kept.knot");
        dom.runtime().in_scope(ScopeId::ROOT, || doc.save(ctl, SaveHow::SaveAs, then));
        flush(&mut dom);
        assert!(doc.ui.peek().persistence_error.is_none());
        assert_eq!(doc.ui.peek().dialog, None);
        assert_eq!(doc.life.peek().doc_id, "candidate");
        assert_eq!(ctl.session.peek().doc.grid().unwrap().cols, 5);
    }

    /// Uses the production SSR markup and production a11y script in Chromium.
    /// Run explicitly with --ignored; requires Bun and Chromium.
    #[test]
    #[ignore = "requires Bun and headless Chromium"]
    fn persistence_modal_browser_focus() {
        use std::io::Write;
        use std::process::{Command, Stdio};
        let mut fixtures = Vec::new();
        for dialog in [Some(Dialog::Import), Some(Dialog::Share), None] {
            let (mut dom, _, doc, _) = harness();
            let slot = SlotInfo { slot: SlotId::new("kept"), origin_name: "Retained".into(), saved_at: None, size: 1 };
            dom.runtime().in_scope(ScopeId::ROOT, || {
                let mut ui = doc.ui;
                ui.write().dialog = dialog;
                if dialog.is_none() {
                    ui.write().recovery = vec![slot.clone()];
                    ui.write().show_recovery = true;
                }
            });
            flush(&mut dom);
            let origin = dioxus_ssr::render(&dom);
            dom.runtime().in_scope(ScopeId::ROOT, || {
                let retry = if dialog.is_some() {
                    PersistenceRetry::Save { how: SaveHow::Save, then: Some(Pending::Open) }
                } else {
                    PersistenceRetry::DiscardSlot(slot)
                };
                doc.persistence_failed("Persistence failed".into(), retry);
            });
            flush(&mut dom);
            let failed = dioxus_ssr::render(&dom);
            fixtures.push(serde_json::json!({ "origin": origin, "failed": failed }));
        }
        let mut child = Command::new("bun")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/e2e/lifecycle_focus.ts"))
            .stdin(Stdio::piped())
            .spawn()
            .expect("Bun is required");
        child.stdin.take().unwrap().write_all(serde_json::to_string(&fixtures).unwrap().as_bytes()).unwrap();
        assert!(child.wait().unwrap().success(), "browser focus regression failed");
    }
}
