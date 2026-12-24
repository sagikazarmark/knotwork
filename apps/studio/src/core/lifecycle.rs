//! The Document lifecycle: the save state machine,
//! capability-driven labels, the window title, autosave scheduling and
//! recovery decisions, and loading a Document into the [`Session`]. Pure: the
//! Dioxus layer (`ui::lifecycle`) performs the platform calls and feeds the
//! outcomes back in.
//!
//! The Document has no id field in `knotwork-format`, so the id that keys the
//! autosave slot lives here ([`Lifecycle::doc_id`]): generated once per new or
//! opened Document, inherited by a recovered one.

use knotwork_format::Document;
use knotwork_platform::{Capabilities, Handle, SaveOutcome, SlotInfo, Timestamp};

use super::cursor::clamp_cursor;
use super::state::Session;
use crate::i18n::{t, tf};

/// Document and sharing requests dispatched through
/// [`Action::Doc`](super::state::Action::Doc) by shortcuts and menus; the
/// Dioxus layer performs them (they need the platform and are async).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocAction {
    /// Document ▸ New (Mod+N).
    New,
    /// Document ▸ Open… (Mod+O).
    Open,
    /// Save / Download (Mod+S).
    Save,
    /// Save As… (Mod+Shift+S).
    SaveAs,
    /// Share… (Mod+Shift+L).
    Share,
    /// Random…
    Random,
    /// Import…
    Import,
    /// Import underlay…
    ImportUnderlay,
    /// Document ▸ Shape fill from underlay.
    NewShapeFill,
}

/// Where the Document's bytes last went.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Origin {
    /// Never saved (New, Template, Import, Random, a `#k=` link).
    #[default]
    Untitled,
    /// Opened from or saved to a file. Name-only files (Firefox open, a drop)
    /// carry a [`Handle::detached`], whose Save behaves as Save As.
    File(Handle),
    /// Last handed to the browser as a download under this name.
    Downloaded {
        /// The offered file name.
        name: String,
    },
}

/// The file state: the [`Origin`] combined with the dirty flag.
#[derive(Clone, Debug, PartialEq)]
pub enum SaveState {
    /// No file, no edits.
    Untitled,
    /// In step with a file.
    Saved(Handle),
    /// Edited since the last save (or never saved and edited).
    Modified {
        /// The file it came from, if any.
        handle: Option<Handle>,
        /// The last name it was saved or downloaded under.
        last_name: Option<String>,
    },
    /// Downloaded and not edited since (treated as saved for autosave).
    DownloadedCopy {
        /// The offered file name.
        name: String,
    },
}

/// The primary save button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primary {
    /// Writes in place, or shows a save picker.
    Save,
    /// Hands the bytes to the browser's downloads.
    Download,
}

impl Primary {
    /// Message id of the label.
    pub fn label_id(self) -> &'static str {
        match self {
            Primary::Save => "doc-save",
            Primary::Download => "doc-download",
        }
    }
}

/// What a Save press does.
#[derive(Clone, Debug, PartialEq)]
pub enum SavePlan {
    /// `DocumentStore::save(handle)` (a detached Handle downloads under its name).
    Save(Handle),
    /// `DocumentStore::save_as(suggested)`.
    SaveAs(String),
}

/// Autosave bookkeeping.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AutosaveState {
    /// When (app ms) the Document was first seen modified since the last save/autosave.
    pub dirty_since_ms: Option<f64>,
    /// When (app ms) the last autosave was written.
    pub last_at_ms: Option<f64>,
    /// Hash of the last autosaved bytes.
    pub last_hash: Option<u64>,
    /// Wall clock of the last autosave (status bar).
    pub last_wall: Option<Timestamp>,
    /// Autosaves since the last save (the "Download your file" bar appears after the first).
    pub count: u32,
}

/// Default autosave interval.
pub const AUTOSAVE_DEFAULT_S: u32 = 30;
/// The pref key for the interval (0 disables).
pub const AUTOSAVE_PREF: &str = "autosave.interval_s";

/// The interval from the pref value: default 30 s, `0` disables, junk → default.
pub fn autosave_interval(pref: Option<&str>) -> u32 {
    pref.and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(AUTOSAVE_DEFAULT_S)
}

/// FNV-1a 64 of the bytes (autosave writes only when the bytes changed).
pub fn content_hash(bytes: &[u8]) -> u64 {
    let mut h = knotwork_core::Fnv1a::new();
    h.write(bytes);
    h.finish()
}

impl AutosaveState {
    /// Records whether the Document is modified at `now_ms` (starts the 30 s clock).
    pub fn observe(&mut self, now_ms: f64, modified: bool) {
        if !modified {
            self.dirty_since_ms = None;
        } else if self.dirty_since_ms.is_none() {
            self.dirty_since_ms = Some(now_ms);
        }
    }

    /// Whether an autosave is due: enabled, modified, and `interval_s` since the
    /// Document became modified or since the last autosave, whichever is later.
    pub fn due(&self, now_ms: f64, modified: bool, interval_s: u32, enabled: bool) -> bool {
        if !enabled || interval_s == 0 || !modified {
            return false;
        }
        let Some(since) = self.dirty_since_ms else { return false };
        let base = self.last_at_ms.map_or(since, |a| a.max(since));
        now_ms - base >= f64::from(interval_s) * 1000.0
    }

    /// True when `bytes` differ from the last autosave.
    pub fn changed(&self, bytes: &[u8]) -> bool {
        self.last_hash != Some(content_hash(bytes))
    }

    /// Records a written autosave.
    pub fn record(&mut self, now_ms: f64, bytes: &[u8], wall: Option<Timestamp>) {
        self.last_at_ms = Some(now_ms);
        self.last_hash = Some(content_hash(bytes));
        self.last_wall = wall;
        self.count += 1;
    }

    /// Records an unchanged check (the clock restarts without a write).
    pub fn skip(&mut self, now_ms: f64) {
        self.last_at_ms = Some(now_ms);
    }
}

/// The lifecycle of the open Document.
#[derive(Clone, Debug, PartialEq)]
pub struct Lifecycle {
    /// Stable id of this Document (= its autosave slot).
    pub doc_id: String,
    /// Where it was last saved.
    pub origin: Origin,
    /// Display title for an unsaved gallery copy, never a file name or handle.
    pub example_title: Option<String>,
    /// Loaded content that is in no file (created/imported or recovered): modified even
    /// with an empty undo log.
    pub unsaved_load: bool,
    /// Autosave bookkeeping.
    pub autosave: AutosaveState,
    /// Wall clock of the last successful save.
    pub saved_wall: Option<Timestamp>,
}

impl Lifecycle {
    /// A new Untitled Document.
    pub fn untitled(doc_id: impl Into<String>) -> Lifecycle {
        Lifecycle {
            doc_id: doc_id.into(),
            origin: Origin::Untitled,
            example_title: None,
            unsaved_load: false,
            autosave: AutosaveState::default(),
            saved_wall: None,
        }
    }

    /// Nonempty, never-persisted Documents need protection even before the
    /// first edit. An empty Free graph remains a clean starting point. Inspect
    /// the Source directly rather than deriving a potentially large Scaffold.
    pub fn track_adoption(&mut self, document: &Document) {
        if self.origin == Origin::Untitled {
            let empty = matches!(&document.design.source, knotwork_core::Source::Free(g) if g.vertices.is_empty() && g.edges.is_empty())
                && document.design.capsules.is_empty();
            self.unsaved_load |= !empty;
        }
    }

    /// A Document opened from a file (`handle`), or a name-only file.
    pub fn opened(doc_id: impl Into<String>, handle: Option<Handle>, name: &str) -> Lifecycle {
        let origin = match handle {
            Some(h) => Origin::File(h),
            None if name.is_empty() => Origin::Untitled,
            None => Origin::File(Handle::detached(name)),
        };
        Lifecycle { origin, ..Lifecycle::untitled(doc_id) }
    }

    /// A recovered autosave: keeps the slot id and its origin, starts modified.
    pub fn recovered(slot: &str, origin: Option<Handle>, origin_name: &str) -> Lifecycle {
        let mut l = Lifecycle::opened(slot, origin, origin_name);
        if matches!(&l.origin, Origin::File(h) if !h.can_save_in_place()) {
            // A name without a file: the user still has to save it somewhere.
            l.origin = Origin::Untitled;
        }
        l.unsaved_load = true;
        l
    }

    /// Modified = the Document differs from its saved snapshot, or the content
    /// was created, imported or recovered and never saved.
    pub fn modified(&self, history_dirty: bool) -> bool {
        history_dirty || self.unsaved_load
    }

    /// The file state.
    pub fn state(&self, history_dirty: bool) -> SaveState {
        let modified = self.modified(history_dirty);
        match (&self.origin, modified) {
            (Origin::Untitled, false) => SaveState::Untitled,
            (Origin::Untitled, true) => SaveState::Modified { handle: None, last_name: None },
            (Origin::File(h), false) => SaveState::Saved(h.clone()),
            (Origin::File(h), true) => {
                SaveState::Modified { handle: Some(h.clone()), last_name: Some(h.name().to_owned()) }
            }
            (Origin::Downloaded { name }, false) => SaveState::DownloadedCopy { name: name.clone() },
            (Origin::Downloaded { name }, true) => SaveState::Modified { handle: None, last_name: Some(name.clone()) },
        }
    }

    /// The file name shown in the title (`Untitled` before the first save).
    pub fn name(&self) -> String {
        match &self.origin {
            Origin::Untitled => t("ui-untitled"),
            Origin::File(h) => h.name().to_owned(),
            Origin::Downloaded { name } => name.clone(),
        }
    }

    /// The document part of the title: `{name}{ ●}`, or `{name} — downloaded copy{ ●}`.
    pub fn doc_title(&self, history_dirty: bool) -> String {
        let mark = if self.modified(history_dirty) { " ●" } else { "" };
        match &self.origin {
            Origin::Untitled => format!("{}{mark}", self.example_title.clone().unwrap_or_else(|| self.name())),
            Origin::Downloaded { name } => {
                format!("{}{mark}", tf("doc-downloaded-copy", &[("name", name.clone().into())]))
            }
            Origin::File(_) => format!("{}{mark}", self.name()),
        }
    }

    /// The window / tab title: `{doc title} — Knotwork Studio`.
    pub fn window_title(&self, history_dirty: bool) -> String {
        format!("{} — {}", self.doc_title(history_dirty), t("app-name"))
    }

    /// The primary button: **Save** when the current Handle can be written in
    /// place (or, without one, when a save picker exists), else **Download**.
    pub fn primary(&self, caps: &Capabilities) -> Primary {
        let writable = match &self.origin {
            Origin::File(h) => h.can_save_in_place() || caps.save_as_dialog,
            Origin::Untitled | Origin::Downloaded { .. } => caps.save_in_place && caps.save_as_dialog,
        };
        if writable { Primary::Save } else { Primary::Download }
    }

    /// What Save does: write to the Handle, or Save As with a suggested name
    /// (Untitled behaves as Save As; a downloaded copy downloads again).
    pub fn plan_save(&self, document: &Document) -> SavePlan {
        match &self.origin {
            Origin::File(h) => SavePlan::Save(h.clone()),
            Origin::Downloaded { name } => SavePlan::SaveAs(name.clone()),
            Origin::Untitled => SavePlan::SaveAs(suggested_name(document)),
        }
    }

    /// The name Save As proposes.
    pub fn suggested(&self, document: &Document) -> String {
        match &self.origin {
            Origin::File(h) => h.name().to_owned(),
            Origin::Downloaded { name } => name.clone(),
            Origin::Untitled => suggested_name(document),
        }
    }

    /// Applies a save outcome. Returns true when the Document is now saved (the
    /// caller marks the undo log saved and clears the autosave slot).
    pub fn on_saved(&mut self, outcome: &SaveOutcome, wall: Option<Timestamp>) -> bool {
        match outcome {
            SaveOutcome::Cancelled => return false,
            SaveOutcome::InPlace(h) => self.origin = Origin::File(h.clone()),
            SaveOutcome::Downloaded { name } => self.origin = Origin::Downloaded { name: name.clone() },
        }
        self.example_title = None;
        self.unsaved_load = false;
        self.autosave = AutosaveState::default();
        self.saved_wall = wall;
        true
    }

    /// Whether the persistent "Download your file" bar shows:
    /// no save picker, autosaved at least once since the last save, still modified.
    pub fn show_download_bar(&self, caps: &Capabilities, history_dirty: bool) -> bool {
        !caps.save_in_place
            && self.autosave.count > 0
            && self.modified(history_dirty)
            && !matches!(&self.origin, Origin::File(h) if h.can_save_in_place())
    }

    /// The status-bar save segment: `Saved 10:42`, `Modified`,
    /// `Autosaved 10:43 — not yet downloaded`.
    pub fn status(&self, caps: &Capabilities, history_dirty: bool, tz_offset_min: i32) -> String {
        let modified = self.modified(history_dirty);
        if modified {
            if let Some(w) = self.autosave.last_wall
                && self.autosave.count > 0
            {
                let time = clock_hhmm(w, tz_offset_min);
                let id = if self.show_download_bar(caps, history_dirty) {
                    "doc-autosaved-not-downloaded"
                } else {
                    "doc-autosaved"
                };
                return tf(id, &[("time", time.into())]);
            }
            return t("ui-modified");
        }
        match (&self.origin, self.saved_wall) {
            (Origin::Untitled, _) => t("ui-unmodified"),
            (_, Some(w)) => tf("doc-saved-at", &[("time", clock_hhmm(w, tz_offset_min).into())]),
            (_, None) => t("doc-saved"),
        }
    }
}

/// The slots to offer on start: every slot except the current
/// Document's, most recent first (the platform lists them that way).
pub fn recovery_prompts(slots: Vec<SlotInfo>, current_id: &str) -> Vec<SlotInfo> {
    slots.into_iter().filter(|s| s.slot.as_str() != current_id).collect()
}

/// `HH:MM` of a Unix-ms timestamp at a UTC offset in minutes.
pub fn clock_hhmm(ts_ms: Timestamp, tz_offset_min: i32) -> String {
    let mins = (ts_ms / 60_000) as i64 + i64::from(tz_offset_min);
    let day = mins.rem_euclid(24 * 60);
    format!("{:02}:{:02}", day / 60, day % 60)
}

/// Local ISO calendar date and time, including the UTC offset. Recovery copies
/// from different days must not look identical just because the clock matches.
pub fn recovery_datetime(ts_ms: Timestamp, tz_offset_min: i32) -> String {
    let minutes = (ts_ms / 60_000) as i64 + i64::from(tz_offset_min);
    // Civil date from Unix days (Gregorian 400-year eras).
    let z = minutes.div_euclid(1440) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = y + i64::from(month <= 2);
    let offset = tz_offset_min.unsigned_abs();
    format!(
        "{year:04}-{month:02}-{day:02} {} UTC{}{:02}:{:02}",
        clock_hhmm(ts_ms, tz_offset_min),
        if tz_offset_min < 0 { '-' } else { '+' },
        offset / 60,
        offset % 60
    )
}

/// Cheap recovery identification: inspect the Source without deriving geometry.
pub fn design_summary(document: &Document) -> String {
    use knotwork_core::Source;
    let source = match &document.design.source {
        Source::Grid(g) => format!("Grid {} × {}; {} Breaks, {} Masks", g.cols, g.rows, g.breaks.len(), g.masks.len()),
        Source::Polar(p) => format!("Polar {}; {} sectors", p.rings, p.sectors),
        Source::Free(g) => format!("Free graph; {} Vertices, {} Edges", g.vertices.len(), g.edges.len()),
        Source::Lattice(_) => "Lattice Source".into(),
        Source::Border(_) => "Border Source".into(),
        _ => "Source".into(),
    };
    match document.meta.title.as_deref().filter(|s| !s.is_empty()) {
        Some(title) => format!("{title} — {source}"),
        None => source,
    }
}

/// A new Document id from caller-supplied entropy (wall clock, a counter, a
/// random draw): `doc-` + 16 hex digits of a SplitMix64 mix.
pub fn new_doc_id(entropy: u64) -> String {
    format!("doc-{:016x}", mix64(entropy))
}

/// SplitMix64 finaliser (ids and default seeds from weak entropy).
pub fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A file-name-safe slug: lower-case ASCII letters and digits, `×` → `x`,
/// everything else collapsed to single hyphens.
pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut hyphen = false;
    for c in s.chars() {
        let c = if c == '×' { 'x' } else { c.to_ascii_lowercase() };
        if c.is_ascii_alphanumeric() {
            if hyphen && !out.is_empty() {
                out.push('-');
            }
            hyphen = false;
            out.push(c);
        } else {
            hyphen = true;
        }
    }
    out
}

/// The default file name of a Document: its title, else `knot-{cols}x{rows}`.
pub fn suggested_name(document: &Document) -> String {
    let base = document.meta.title.as_deref().map(slug).filter(|s| !s.is_empty()).unwrap_or_else(|| {
        match document.design.as_grid() {
            Some(g) => format!("knot-{}x{}", g.cols, g.cell_rows()),
            None => "knot".to_owned(),
        }
    });
    format!("{base}.knot")
}

/// The file name typed into the "Download as…" prompt: trimmed, path separators
/// and control characters replaced by `-`,
/// `.knot` appended when missing; empty input falls back to `fallback`.
pub fn download_name(input: &str, fallback: &str) -> String {
    let cleaned: String =
        input
            .trim()
            .chars()
            .map(|c| {
                if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() {
                    '-'
                } else {
                    c
                }
            })
            .collect();
    let cleaned = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if cleaned.is_empty() || cleaned.eq_ignore_ascii_case("knot") {
        return fallback.to_owned();
    }
    if cleaned.to_ascii_lowercase().ends_with(".knot") { cleaned.to_owned() } else { format!("{cleaned}.knot") }
}

/// Loads `document` into the session as a fresh Document: the undo log
/// resets, selection and hover clear, the viewport refits; the tool,
/// preferences, panel and canvas size are kept. Revisions move forward so the
/// derivation chain reruns.
pub fn load_document(session: &mut Session, document: Document) {
    let mut fresh = Session::new(document);
    fresh.doc.design_rev = session.doc.design_rev + 1;
    fresh.doc.style_rev = session.doc.style_rev + 1;
    // Adoption and direct tool actions use the same capability rules.
    fresh.editor.tool = session.editor.tool;
    fresh.editor.sandbox = session.editor.sandbox;
    fresh.normalize_capabilities();
    fresh.ui.reduced_motion = session.ui.reduced_motion;
    fresh.editor.prefs = session.editor.prefs;
    fresh.editor.viewport.size_px = session.editor.viewport.size_px;
    fresh.editor.resize_anchor = session.editor.resize_anchor;
    fresh.ui.announcement = session.ui.announcement.clone();
    fresh.seed = session.seed;
    // The clipboard works across Documents; the panels and touch targets stay.
    fresh.editor.clipboard = session.editor.clipboard.clone();
    fresh.editor.hover_kind = session.editor.hover_kind;
    fresh.ui.coarse = session.ui.coarse;
    fresh.ui.narrow = session.ui.narrow;
    fresh.ui.phone = session.ui.phone;
    fresh.ui.inspector = session.ui.inspector;
    fresh.ui.inspector_wide_open = session.ui.inspector_wide_open;
    fresh.ui.inspector_compact_open = session.ui.inspector_compact_open;
    // A new Document drops lesson locks; a lesson adoption applies its own.
    fresh.loads = session.loads + 1;
    if let Some(g) = fresh.doc.grid() {
        fresh.editor.cursor = clamp_cursor(fresh.editor.cursor, g);
    }
    *session = fresh;
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::{Design, GridSource};
    use knotwork_geom::Style;

    fn doc(cols: u32, rows: u32) -> Document {
        Document::new(Design::grid(GridSource::new(cols, rows)), Style::default())
    }

    const WEB_FF: Capabilities = Capabilities { save_in_place: false, save_as_dialog: false, ..Capabilities::ALL };

    fn mem_handle(name: &str) -> Handle {
        knotwork_platform::memory::MemoryStore::new().insert_file(name, b"{}")
    }

    #[test]
    fn untitled_edit_save_edit_cycle() {
        let mut l = Lifecycle::untitled("doc-1");
        assert_eq!(l.state(false), SaveState::Untitled);
        assert_eq!(l.state(true), SaveState::Modified { handle: None, last_name: None });
        assert_eq!(l.plan_save(&doc(5, 7)), SavePlan::SaveAs("knot-5x7.knot".into()));
        let h = mem_handle("lid.knot");
        assert!(l.on_saved(&SaveOutcome::InPlace(h.clone()), Some(1)));
        assert_eq!(l.state(false), SaveState::Saved(h.clone()));
        assert_eq!(l.plan_save(&doc(5, 7)), SavePlan::Save(h.clone()));
        assert_eq!(l.state(true), SaveState::Modified { handle: Some(h.clone()), last_name: Some("lid.knot".into()) });
        // Save As gives a new Handle.
        let h2 = mem_handle("copy.knot");
        l.on_saved(&SaveOutcome::InPlace(h2.clone()), None);
        assert_eq!(l.state(false), SaveState::Saved(h2));
        // Cancelled changes nothing.
        let before = l.clone();
        assert!(!l.on_saved(&SaveOutcome::Cancelled, Some(9)));
        assert_eq!(l, before);
    }

    #[test]
    fn download_flow_and_title() {
        let mut l = Lifecycle::untitled("doc-1");
        assert_eq!(l.primary(&WEB_FF), Primary::Download);
        assert_eq!(l.primary(&Capabilities::ALL), Primary::Save);
        assert_eq!(l.window_title(true), "Untitled ● — Knotwork Studio");
        l.on_saved(&SaveOutcome::Downloaded { name: "plait-5x7.knot".into() }, None);
        assert_eq!(l.state(false), SaveState::DownloadedCopy { name: "plait-5x7.knot".into() });
        assert_eq!(l.window_title(false), "plait-5x7.knot — downloaded copy — Knotwork Studio");
        assert_eq!(l.window_title(true), "plait-5x7.knot — downloaded copy ● — Knotwork Studio");
        assert_eq!(l.state(true), SaveState::Modified { handle: None, last_name: Some("plait-5x7.knot".into()) });
        // The next Save downloads again under the same name.
        assert_eq!(l.plan_save(&doc(5, 7)), SavePlan::SaveAs("plait-5x7.knot".into()));
        assert_eq!(l.primary(&WEB_FF), Primary::Download);
    }

    #[test]
    fn opened_files_and_labels() {
        let h = mem_handle("lid.knot");
        let l = Lifecycle::opened("d", Some(h.clone()), "lid.knot");
        assert_eq!(l.window_title(false), "lid.knot — Knotwork Studio");
        assert_eq!(l.primary(&WEB_FF), Primary::Save, "a writable Handle saves in place");
        // Firefox open: name only → detached → Save downloads.
        let l = Lifecycle::opened("d", None, "plait.knot");
        assert_eq!(l.primary(&WEB_FF), Primary::Download);
        assert!(matches!(l.plan_save(&doc(2, 2)), SavePlan::Save(h) if !h.can_save_in_place()));
        assert_eq!(l.name(), "plait.knot");
        assert_eq!(Lifecycle::opened("d", None, "").origin, Origin::Untitled);
    }

    #[test]
    fn recovered_documents_start_modified() {
        let l = Lifecycle::recovered("slot-1", None, "Untitled");
        assert_eq!(l.doc_id, "slot-1");
        assert!(l.modified(false));
        assert_eq!(l.origin, Origin::Untitled);
        let h = mem_handle("lid.knot");
        let mut l = Lifecycle::recovered("slot-2", Some(h.clone()), "lid.knot");
        assert_eq!(l.state(false), SaveState::Modified { handle: Some(h.clone()), last_name: Some("lid.knot".into()) });
        assert!(l.on_saved(&SaveOutcome::InPlace(h), None));
        assert!(!l.modified(false));
    }

    #[test]
    fn nonempty_adoption_needs_persistence_but_empty_free_graph_does_not() {
        let mut created = Lifecycle::untitled("created");
        created.track_adoption(&doc(2, 3));
        assert!(created.modified(false), "an unedited Plait is still work to keep");
        assert!(!created.on_saved(&SaveOutcome::Cancelled, None));
        assert!(created.modified(false));
        created.on_saved(&SaveOutcome::Downloaded { name: "plait.knot".into() }, None);
        assert!(!created.modified(false));

        let mut empty = Lifecycle::untitled("empty");
        empty.track_adoption(&crate::core::free::new_document());
        assert!(!empty.modified(false));
        assert!(empty.modified(true), "editing the empty Source still needs saving");

        let mut opened = Lifecycle::opened("opened", None, "existing.knot");
        opened.track_adoption(&doc(2, 3));
        assert!(!opened.modified(false), "existing Documents already have a persisted copy");
    }

    #[test]
    fn autosave_schedule() {
        let mut a = AutosaveState::default();
        assert!(!a.due(0.0, true, 30, true), "never observed modified");
        a.observe(1_000.0, true);
        assert!(!a.due(30_999.0, true, 30, true));
        assert!(a.due(31_000.0, true, 30, true));
        assert!(!a.due(31_000.0, false, 30, true), "not modified");
        assert!(!a.due(31_000.0, true, 0, true), "0 disables");
        assert!(!a.due(31_000.0, true, 30, false), "no autosave capability");
        assert!(a.changed(b"abc"));
        a.record(31_000.0, b"abc", Some(5));
        assert!(!a.changed(b"abc"));
        assert!(a.changed(b"abd"));
        assert!(!a.due(60_000.0, true, 30, true));
        assert!(a.due(61_000.0, true, 30, true));
        a.skip(61_000.0);
        assert!(!a.due(90_000.0, true, 30, true));
        // Clean again: the clock stops; dirty again: it restarts from then.
        a.observe(100_000.0, false);
        assert!(!a.due(200_000.0, true, 30, true));
        a.observe(200_000.0, true);
        assert!(!a.due(229_000.0, true, 30, true));
        assert!(a.due(230_000.0, true, 30, true));
        assert_eq!(autosave_interval(None), 30);
        assert_eq!(autosave_interval(Some("0")), 0);
        assert_eq!(autosave_interval(Some(" 45 ")), 45);
        assert_eq!(autosave_interval(Some("soon")), 30);
    }

    #[test]
    fn download_bar_and_status() {
        let mut l = Lifecycle::untitled("d");
        assert!(!l.show_download_bar(&WEB_FF, true), "not before the first autosave");
        l.autosave.record(0.0, b"x", Some(10 * 3_600_000 + 43 * 60_000));
        assert!(l.show_download_bar(&WEB_FF, true));
        assert!(!l.show_download_bar(&Capabilities::ALL, true), "a save picker exists");
        assert!(!l.show_download_bar(&WEB_FF, false), "nothing unsaved");
        assert_eq!(l.status(&WEB_FF, true, 0), "Autosaved 10:43 — not yet downloaded");
        assert_eq!(l.status(&Capabilities::ALL, true, 60), "Autosaved 11:43");
        l.on_saved(&SaveOutcome::Downloaded { name: "a.knot".into() }, Some(10 * 3_600_000 + 42 * 60_000));
        assert_eq!(l.autosave.count, 0, "slot cleared on save");
        assert!(!l.show_download_bar(&WEB_FF, true));
        assert_eq!(l.status(&WEB_FF, false, 0), "Saved 10:42");
        assert_eq!(l.status(&WEB_FF, true, 0), "Modified");
    }

    #[test]
    fn recovery_excludes_the_current_document() {
        let s = |id: &str| SlotInfo {
            slot: knotwork_platform::SlotId::new(id),
            origin_name: "x".into(),
            saved_at: None,
            size: 1,
        };
        let out = recovery_prompts(vec![s("a"), s("me"), s("b")], "me");
        assert_eq!(out.iter().map(|s| s.slot.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    }

    #[test]
    fn names_ids_and_clock() {
        assert_eq!(slug("Plait 5×7"), "plait-5x7");
        assert_eq!(slug("  Solomon's knot! "), "solomon-s-knot");
        let mut d = doc(5, 7);
        assert_eq!(suggested_name(&d), "knot-5x7.knot");
        d.meta.title = Some("Plait 5×7".into());
        assert_eq!(suggested_name(&d), "plait-5x7.knot");
        assert_ne!(new_doc_id(1), new_doc_id(2));
        assert_eq!(new_doc_id(1).len(), 20);
        assert_eq!(clock_hhmm(0, 0), "00:00");
        assert_eq!(clock_hhmm(10 * 3_600_000 + 42 * 60_000 + 59_999, 0), "10:42");
        assert_eq!(clock_hhmm(30 * 60_000, -60), "23:30");
        assert_eq!(content_hash(b""), 0xcbf2_9ce4_8422_2325);
    }

    #[test]
    fn download_as_names() {
        assert_eq!(download_name("lid", "x.knot"), "lid.knot");
        assert_eq!(download_name("  Lid.KNOT ", "x.knot"), "Lid.KNOT");
        assert_eq!(download_name("a/b\\c:d", "x.knot"), "a-b-c-d.knot");
        assert_eq!(download_name("   ", "knot-5x7.knot"), "knot-5x7.knot");
        assert_eq!(download_name(".knot", "f.knot"), "f.knot");
        assert_eq!(download_name("..", "f.knot"), "f.knot");
        assert_eq!(download_name("plait 5×7", "f.knot"), "plait 5×7.knot");
    }

    #[test]
    fn load_resets_history_and_moves_revisions_forward() {
        let mut s = Session::default();
        s.act(super::super::state::Action::Resize(4, 4), None, 0.0);
        assert!(s.history.is_dirty());
        let (d, st) = (s.doc.design_rev, s.doc.style_rev);
        s.editor.viewport.size_px = super::super::geometry::P2::new(800.0, 600.0);
        load_document(&mut s, doc(5, 7));
        assert!(!s.history.is_dirty());
        assert!(!s.history.can_undo());
        assert!(s.doc.design_rev > d && s.doc.style_rev > st);
        assert_eq!(s.grid().unwrap().cols, 5);
        assert_eq!(s.editor.viewport.size_px.x, 800.0);
        assert!(!s.editor.fitted);
    }

    #[test]
    fn saved_b_while_undoing_to_a_tracks_the_actual_saved_snapshot() {
        use crate::core::state::Action;
        let mut s = Session::new(doc(4, 4));
        s.act(Action::GlobalFlip, None, 0.0);
        let saved_b = s.document_snapshot();
        s.act(Action::Undo, None, 1.0);
        assert!(!s.is_dirty());
        s.mark_saved_snapshot(saved_b.clone());
        assert!(s.is_dirty(), "A is no longer the content on disk");
        s.act(Action::Redo, None, 2.0);
        assert!(!s.is_dirty(), "redo reaches the exact saved B");
        s.act(Action::Undo, None, 3.0);
        s.act(Action::Resize(5, 4), None, 4.0);
        assert!(s.is_dirty(), "a new branch at B's former index is not B");
        s.mark_saved_snapshot(saved_b);
        assert!(s.is_dirty());
    }

    #[test]
    fn persisted_editor_changes_are_dirty_without_geometry_revisions_or_history() {
        use crate::core::appearance::AppearanceAction;
        use crate::core::derive::{ViewChoice, ViewOpts};
        use crate::core::guides::{Guide, GuideAxis};
        use crate::core::layers::LayerId;
        use crate::core::state::{Action, GuideAction, LayerAction, UnderlayAction};
        let actions = [
            Action::Guide(GuideAction::Add(Guide { axis: GuideAxis::X, mm: 12.0 })),
            Action::Layer(LayerAction::Locked(LayerId::Knot, true)),
            Action::SetView(ViewChoice::Skeleton),
            Action::Appearance(AppearanceAction::ViewOpts(ViewOpts {
                xray_translucent_pct: Some(35),
                ..ViewOpts::DEFAULT
            })),
            Action::ToggleSymmetry(knotwork_core::SymmetryOp::MirrorH),
            Action::Underlay(UnderlayAction::Import {
                name: "reference.svg".into(),
                mime: "image/svg+xml".into(),
                bytes: br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#.to_vec(),
            }),
        ];
        for action in actions {
            let mut s = Session::new(doc(4, 4));
            let before = s.document_snapshot();
            let revs = (s.doc.design_rev, s.doc.style_rev);
            s.act(action.clone(), None, 0.0);
            assert!(s.is_dirty(), "{action:?}");
            assert_ne!(s.document_snapshot(), before, "async adoption must detect {action:?}");
            assert_eq!((s.doc.design_rev, s.doc.style_rev), revs);
            assert!(s.history.entries().is_empty());
            s.mark_saved_snapshot(before);
            assert!(s.is_dirty(), "saving an older snapshot must not clear {action:?}");
            let current = s.document_snapshot();
            let parsed = knotwork_format::parse(&crate::core::doc_io::to_bytes(&current).unwrap()).unwrap().document;
            let mut adopted = Session::default();
            load_document(&mut adopted, parsed);
            assert_eq!(adopted.editor.view, s.editor.view);
            assert_eq!(adopted.editor.symmetry, s.editor.symmetry);
            assert_eq!(adopted.editor.guides, s.editor.guides);
            assert_eq!(adopted.editor.layers, s.editor.layers);
            assert_eq!(adopted.editor.underlay, s.editor.underlay);
            assert!(!adopted.is_dirty());
            s.mark_saved_snapshot(current);
            assert!(!s.is_dirty());
        }
    }

    #[test]
    fn adoption_does_not_inherit_previous_view_or_options() {
        use crate::core::appearance::AppearanceAction;
        use crate::core::derive::{ViewChoice, ViewOpts};
        let mut s = Session::new(doc(4, 4));
        s.appearance(AppearanceAction::ViewOpts(ViewOpts { xray_dashed: false, ..ViewOpts::DEFAULT }), 0.0);
        s.editor.view.kind = crate::core::derive::ViewKind::XRay;
        load_document(&mut s, doc(5, 5));
        assert_eq!(s.editor.view, ViewChoice::Finished);
        assert!(!s.is_dirty());
    }

    #[test]
    fn recovery_dates_distinguish_days_and_offset_rollover() {
        assert_eq!(recovery_datetime(0, 0), "1970-01-01 00:00 UTC+00:00");
        assert_eq!(recovery_datetime(0, -60), "1969-12-31 23:00 UTC-01:00");
        assert_eq!(recovery_datetime(86_400_000, 330), "1970-01-02 05:30 UTC+05:30");
        assert_eq!(recovery_datetime(951_782_400_000, 0), "2000-02-29 00:00 UTC+00:00");
        assert_ne!(design_summary(&doc(4, 4)), design_summary(&doc(5, 4)));
    }
}
