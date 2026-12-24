//! The Export dialog: a Purpose
//! picker over two panels. **Screen** (SVG, PNG) with a physical size that
//! needs a unit, DPI, background, View, the embed-Document toggle (on by
//! default), a suggested filename, a live preview, **Copy SVG** and
//! **Export** through `DocumentStore::export`; **Cut stencil**, **Laser**
//! and **Plotter** in [`super::fab_export::FabExport`] (Profile → Material →
//! settings → validation with Fix buttons → Export / Force). Print and
//! Transfer sheet open the Print dialog; CNC, Solid and Chart are listed as
//! coming later.

use dioxus::prelude::*;
use dioxus_icons::lucide;
use knotwork_geom::{Quantity, Rgb, Rgba, Unit, UnitContext, resolve};
use knotwork_platform::ExportOutcome;

use super::Route;
use super::ctl::use_ctl;
use super::style_panel::use_host;
use super::style_panel::use_num_locale;
use crate::core::derive::{ViewChoice, ViewKind};
use crate::core::export::{
    BackgroundChoice, ExportArtifact, ExportFormat, ExportOptions, JobSize, SizeChoice, export, format_mm_pair,
    png_size_for, suggest_filename, with_ext,
};
use crate::core::fab_export::{FabState, PurposeChoice, stencil_edit_identity};
use crate::core::print::PrintOptions;
use crate::core::quantity::{NumLocale, QtyRule, parse_quantity};
use crate::core::style_edit::hex;
use crate::i18n::{Arg, t, tf};

/// How the size is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SizeMode {
    /// The Style's cell pitch.
    #[default]
    AsDesigned,
    /// The longest side of the Grid.
    Longest,
    /// Outer Ribbon edges.
    Artwork,
    /// The cell pitch.
    Cell,
}

/// The underlay an export draws: the session's, when "Include underlay" is
/// on, the format is SVG and the image bytes are at hand.
fn underlay_for(st: &ExportUi, format: ExportFormat, ctl: &super::ctl::Ctl) -> Option<crate::core::underlay::Underlay> {
    if !st.include_underlay || format != ExportFormat::Svg {
        return None;
    }
    ctl.session.peek().editor.underlay.clone().filter(|u| u.data.is_some())
}

/// The dialog's state, kept while the dialog is closed.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportUi {
    /// Settings except the size.
    pub opts: ExportOptions,
    /// How the size is given.
    pub size_mode: SizeMode,
    /// The transient size draft (`89 mm`, `3,5 in`); update through `set_size_text`.
    pub size_text: String,
    /// Locale of the draft, independent of later preference changes.
    size_locale: NumLocale,
    /// Last valid physical size; invalid drafts never enter the Document.
    size_quantity: Quantity,
    /// A filename the user typed (otherwise the suggestion).
    pub filename: Option<String>,
    /// Draw the reference underlay beneath the knot (SVG).
    pub include_underlay: bool,
}

impl Default for ExportUi {
    fn default() -> Self {
        ExportUi {
            opts: ExportOptions::default(),
            size_mode: SizeMode::AsDesigned,
            size_text: "100 mm".into(),
            size_locale: NumLocale::Point,
            size_quantity: Quantity::mm(100.0),
            filename: None,
            include_underlay: false,
        }
    }
}

/// Persist the selected output View and all its options independently of the editor View.
pub fn output_view_value(view: ViewChoice) -> serde_json::Value {
    serde_json::json!({"kind": view.kind.key(), "skeleton_break": view.opts.skeleton_break,
        "skeleton_width_um": view.opts.skeleton_width_um, "xray_dashed": view.opts.xray_dashed,
        "xray_translucent_pct": view.opts.xray_translucent_pct})
}

/// Old Documents may name just the View; absent options take their standard defaults.
pub fn restore_output_view(value: Option<&serde_json::Value>) -> ViewChoice {
    let mut view = ViewChoice::Finished;
    if let Some(v) = value {
        if let Some(k) = v.as_str().or_else(|| v.get("kind").and_then(|v| v.as_str())).and_then(ViewKind::from_key) {
            view.kind = k;
        }
        if let Some(b) = v.get("skeleton_break").and_then(|v| v.as_bool()) {
            view.opts.skeleton_break = b;
        }
        if let Some(n) =
            v.get("skeleton_width_um").and_then(|v| v.as_u64()).and_then(|n| u16::try_from(n).ok()).filter(|n| *n > 0)
        {
            view.opts.skeleton_width_um = n;
        }
        if let Some(b) = v.get("xray_dashed").and_then(|v| v.as_bool()) {
            view.opts.xray_dashed = b;
        }
        view.opts.xray_translucent_pct = v
            .get("xray_translucent_pct")
            .and_then(|v| v.as_u64())
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| *n <= 100);
    }
    view
}

impl ExportUi {
    /// Capture the input convention at the time the user types it.
    pub fn set_size_text(&mut self, text: String, locale: NumLocale) {
        self.size_text = text;
        self.size_locale = locale;
        if let Ok(quantity) = self.parsed_size() {
            self.size_quantity = quantity;
        }
    }

    fn parsed_size(&self) -> Result<Quantity, crate::core::quantity::QtyError> {
        let quantity = parse_quantity(&self.size_text, self.size_locale, &QtyRule::physical(), None)?;
        if !valid_physical_size(quantity) {
            return Err(crate::core::quantity::QtyError::NotPositive);
        }
        Ok(quantity)
    }

    /// Reformat valid text without reinterpreting it or changing persisted data.
    /// An unfinished draft retains its original convention until the next input.
    pub fn set_size_locale(&mut self, locale: NumLocale) {
        if self.size_locale != locale
            && let Ok(quantity) = self.parsed_size()
        {
            self.size_text = quantity_text(quantity, locale);
            self.size_locale = locale;
        }
    }

    /// Canonical settings only: filenames and reference-underlay inclusion are transient.
    pub fn write_document(&self, dto: &mut knotwork_format::FabricationDto) {
        use serde_json::json;
        let quantity = self.size_quantity;
        let background = match self.opts.background {
            BackgroundChoice::FromStyle => json!("style"),
            BackgroundChoice::Transparent => json!("transparent"),
            BackgroundChoice::Colour(c) => json!({"r": c.0, "g": c.1, "b": c.2, "a": c.3}),
        };
        crate::core::fab_export::merge_output_spec(
            dto,
            "screen",
            json!({
                "format": self.opts.format.ext(), "dpi": self.opts.dpi, "embed": self.opts.embed,
                "size_mode": match self.size_mode { SizeMode::AsDesigned => "as-designed", SizeMode::Longest => "longest", SizeMode::Artwork => "artwork", SizeMode::Cell => "cell" },
                "size_quantity": {
                    "value": quantity.value,
                    "unit": if quantity.unit == Unit::In { "in" } else { "mm" },
                },
                "view": output_view_value(self.opts.view), "background": background,
            }),
        );
        if let Some(values) =
            dto.specs.0.iter_mut().find(|(key, _)| key == "screen").and_then(|(_, value)| value.as_object_mut())
        {
            values.remove("size_text");
        }
    }

    /// Restore Screen settings on adoption, discarding the previous Document's draft/filename.
    pub fn from_document(dto: Option<&knotwork_format::FabricationDto>) -> Self {
        Self::from_document_in_locale(dto, crate::i18n::num_locale())
    }

    /// Restore the canonical quantity, formatting its draft in the requested locale.
    pub fn from_document_in_locale(dto: Option<&knotwork_format::FabricationDto>, locale: NumLocale) -> Self {
        let mut s = Self::default();
        s.set_size_locale(locale);
        let Some(v) = dto.and_then(|d| d.specs.get("screen")) else { return s };
        s.opts.format = match v.get("format").and_then(|v| v.as_str()) {
            Some("png") => ExportFormat::Png,
            // Legacy PDF selections now use the explicit Print handoff.
            _ => ExportFormat::Svg,
        };
        if let Some(n) = v.get("dpi").and_then(|v| v.as_f64()).filter(|n| (36.0..=1200.0).contains(n)) {
            s.opts.dpi = n;
        }
        if let Some(b) = v.get("embed").and_then(|v| v.as_bool()) {
            s.opts.embed = b;
        }
        s.size_mode = match v.get("size_mode").and_then(|v| v.as_str()) {
            Some("longest") => SizeMode::Longest,
            Some("artwork") => SizeMode::Artwork,
            Some("cell") => SizeMode::Cell,
            _ => SizeMode::AsDesigned,
        };
        let quantity = v
            .get("size_quantity")
            .and_then(|q| {
                let value = q.get("value")?.as_f64().filter(|v| v.is_finite() && *v > 0.0)?;
                match q.get("unit")?.as_str()? {
                    "mm" => Some(Quantity::mm(value)),
                    "in" => Some(Quantity { value, unit: Unit::In }),
                    _ => None,
                }
            })
            .or_else(|| {
                // Legacy drafts had no locale tag. Use a fixed convention so the
                // current user's preferences can never change their interpretation.
                parse_quantity(v.get("size_text")?.as_str()?, NumLocale::Point, &QtyRule::physical(), None).ok()
            })
            .filter(|q| valid_physical_size(*q));
        if let Some(q) = quantity {
            s.size_quantity = q;
            s.size_text = quantity_text(q, locale);
        }
        s.opts.view = restore_output_view(v.get("view"));
        if let Some(b) = v.get("background") {
            s.opts.background = if b.as_str() == Some("transparent") {
                BackgroundChoice::Transparent
            } else if b.is_object() {
                let channel =
                    |key| b.get(key).and_then(|v| v.as_u64()).and_then(|n| u8::try_from(n).ok()).unwrap_or(255);
                BackgroundChoice::Colour(Rgba(channel("r"), channel("g"), channel("b"), channel("a")))
            } else {
                BackgroundChoice::FromStyle
            };
        }
        s
    }
}

fn quantity_text(quantity: Quantity, locale: NumLocale) -> String {
    // Shortest roundtrippable decimal, without grouping or display rounding.
    let number = quantity.value.to_string().replace('.', &locale.decimal().to_string());
    format!("{number} {}", if quantity.unit == Unit::In { "in" } else { "mm" })
}

fn valid_physical_size(quantity: Quantity) -> bool {
    quantity.value.is_finite()
        && quantity.value > 0.0
        && resolve(quantity, &UnitContext::default()).is_ok_and(|mm| mm.is_finite() && mm > 0.0)
}

#[derive(Clone, Debug, PartialEq)]
struct OutputDocument {
    adoption: u64,
    stored: Option<knotwork_format::FabricationDto>,
    baseline: knotwork_format::FabricationDto,
    presets_inline: knotwork_format::PresetsInline,
    inputs: OutputInputs,
}

/// Retained controls at the last serialization. Exact value comparisons keep
/// direct edits visible without making geometry revisions rebuild all specs.
#[derive(Clone, Debug, PartialEq)]
struct OutputInputs {
    export: ExportUi,
    print: PrintOptions,
    fab: FabState,
}

/// The Export and Print dialogs' settings, owned by the root scope so they
/// survive closing the dialogs.
#[derive(Clone, Copy)]
pub struct OutputCtl {
    /// Export dialog (Screen).
    pub export: Signal<ExportUi>,
    /// Print dialog.
    pub print: Signal<PrintOptions>,
    /// Export dialog (fabrication Purposes) and the Tool of the Style panel.
    pub fab: Signal<FabState>,
    pub(super) last_job: Signal<Option<super::fab_export::JobSummary>>,
    /// `fab` was restored from Prefs and the Document.
    fab_restored: Signal<bool>,
    document: Signal<Option<OutputDocument>>,
}

impl OutputCtl {
    /// Restores the fabrication choice: the
    /// Document's Fabrication settings, else Prefs.
    pub fn restore_fab(&self, platform: &knotwork_platform::Platform, doc: &knotwork_format::Document) {
        let mut restored = self.fab_restored;
        restored.set(true);
        let prefs = platform.prefs.clone();
        let mut fab = self.fab;
        fab.set(FabState::restore(|k| prefs.get(k), Some(doc)));
    }

    /// Called for every Document adoption, even when settings equal the previous Document's.
    pub fn adopt_document(
        &self,
        platform: &knotwork_platform::Platform,
        doc: &knotwork_format::Document,
        adoption: u64,
        revs: (u64, u64),
    ) {
        self.restore_fab(platform, doc);
        let mut last_job = self.last_job;
        last_job.set(None);
        let mut fab = self.fab;
        if !fab.peek().stencil.edits.is_empty() {
            fab.write().edits_for = Some(stencil_edit_identity(revs));
        }
        let mut print = self.print;
        print.set(super::print::restore_print(doc.fabrication.as_ref()));
        let mut export = self.export;
        export.set(ExportUi::from_document(doc.fabrication.as_ref()));
        let baseline = self.document_settings(doc.fabrication.clone(), revs);
        let mut document = self.document;
        document.set(Some(OutputDocument {
            adoption,
            stored: doc.fabrication.clone(),
            baseline,
            presets_inline: doc.presets_inline.clone(),
            inputs: self.inputs(),
        }));
    }

    fn inputs(&self) -> OutputInputs {
        OutputInputs {
            export: self.export.peek().clone(),
            print: self.print.peek().clone(),
            fab: self.fab.peek().clone(),
        }
    }

    /// Check before acquiring the Session's write guard: a no-op output sync
    /// must not wake every editor subscriber. Peeks also avoid effect feedback.
    fn needs_sync(&self, session: &crate::core::state::Session) -> bool {
        let previous = self.document.peek();
        let Some(p) = previous.as_ref() else { return true };
        let fab = self.fab.peek();
        p.adoption != session.loads
            || p.stored != session.doc.document.fabrication
            || p.presets_inline != session.doc.document.presets_inline
            || p.inputs.export != *self.export.peek()
            || p.inputs.print != *self.print.peek()
            || p.inputs.fab != *fab
            || (!fab.stencil.edits.is_empty()
                && fab.edits_for != Some(stencil_edit_identity((session.doc.design_rev, session.doc.style_rev))))
    }

    pub(super) fn sync_session(&self, platform: &knotwork_platform::Platform, ctl: super::ctl::Ctl) {
        if ctl.has_document() && self.needs_sync(&ctl.session.peek()) {
            let mut session = ctl.session;
            self.sync_document(platform, &mut session.write());
        }
    }

    /// Complete Document settings, retaining unknown fields and unrelated Purpose specs.
    pub fn document_settings(
        &self,
        base: Option<knotwork_format::FabricationDto>,
        revs: (u64, u64),
    ) -> knotwork_format::FabricationDto {
        #[cfg(test)]
        crate::core::work_counts::record(|c| c.output_settings += 1);
        let mut dto = base.unwrap_or_default();
        self.fab.peek().effective(revs).write_fabrication(&mut dto, false);
        if self.fab.peek().purpose.is_print() {
            dto.purpose = Some(
                if self.print.peek().sheet == crate::core::print::SheetKind::Transfer {
                    PurposeChoice::Transfer.key()
                } else {
                    PurposeChoice::Print.key()
                }
                .into(),
            );
        }
        super::print::write_print(&self.print.peek(), &mut dto);
        self.export.peek().write_document(&mut dto);
        dto
    }

    /// Synchronize retained drafts with adoption/undo, or commit changed settings to the Session.
    /// This narrow boundary can be routed through SetFabrication when the shared Op is available.
    pub fn sync_document(&self, platform: &knotwork_platform::Platform, session: &mut crate::core::state::Session) {
        if !self.needs_sync(session) {
            return;
        }
        let stored = session.doc.document.fabrication.clone();
        let revs = (session.doc.design_rev, session.doc.style_rev);
        let previous = self.document.peek().clone();
        if previous.as_ref().is_none_or(|p| p.adoption != session.loads || p.stored != stored) {
            self.adopt_document(platform, &session.doc.document, session.loads, revs);
            return;
        }
        // Save may capture the first Preset snapshots after output sync. This
        // is not adoption/undo: refresh only the reference values, preserving
        // edits and transient drafts typed while persistence was in flight.
        if previous.as_ref().is_some_and(|p| p.presets_inline != session.doc.document.presets_inline)
            && self.fab.peek().presets_inline != session.doc.document.presets_inline
        {
            let mut fab = self.fab;
            fab.write().presets_inline = session.doc.document.presets_inline.clone();
        }
        // Geometry-relative edits must also disappear from the retained controls:
        // otherwise reopening a dialog can adopt stale edits at the new revisions.
        let mut fab = self.fab;
        if fab.peek().edits_for != Some(stencil_edit_identity(revs)) && !fab.peek().stencil.edits.is_empty() {
            let mut state = fab.write();
            state.stencil.edits.clear();
            state.edits_for = None;
        }
        let dto = self.document_settings(stored, revs);
        if previous.as_ref().is_some_and(|p| p.baseline != dto) {
            session.set_output_fabrication(dto.clone());
            // Missing presets remain referenced and block Fabrication, but do
            // not prevent saving the Document that needs them.
            let captured = self.fab.peek().write_snapshots(&mut session.doc.document).is_ok();
            if captured {
                let mut fab = self.fab;
                fab.write().presets_inline = session.doc.document.presets_inline.clone();
            }
        }
        // Also remember invalid/locale-only drafts whose canonical DTO did not
        // change, so the next lifecycle check does not serialize them again.
        let mut document = self.document;
        document.set(Some(OutputDocument {
            adoption: session.loads,
            stored: session.doc.document.fabrication.clone(),
            baseline: dto,
            presets_inline: session.doc.document.presets_inline.clone(),
            inputs: self.inputs(),
        }));
    }

    /// Restores only the Tool (the Style panel's K01 warnings) before the
    /// Export dialog has restored everything.
    pub fn restore_tool(&self, platform: &knotwork_platform::Platform) {
        if *self.fab_restored.peek() || self.fab.peek().tool.is_some() {
            return;
        }
        let tool = platform.prefs.get(crate::core::fab_export::pref::TOOL);
        if tool.as_deref().is_some_and(|t| crate::core::fab_export::tool_by_id(t).is_some()) {
            let mut fab = self.fab;
            fab.write().tool = tool;
        }
    }

    /// Writes the remembered choice to Prefs, reporting persistence failures.
    pub fn save_fab(&self, platform: &knotwork_platform::Platform) -> knotwork_platform::Result<()> {
        for (k, v) in self.fab.peek().pref_entries() {
            match v {
                Some(v) => platform.prefs.set(k, &v),
                None => platform.prefs.remove(k),
            }?;
        }
        Ok(())
    }

    /// Remembers settings and surfaces a failure through the output host.
    pub fn remember_fab(&self, host: super::style_panel::Host) {
        if let Err(e) = self.save_fab(&host.platform()) {
            host.toast(tf("cal-save-failed", &[("msg", e.to_string().into())]), true);
        }
    }
}

/// The dialogs' settings from the root context.
pub fn use_output() -> OutputCtl {
    use_root_context(|| OutputCtl {
        export: Signal::new_in_scope(ExportUi::default(), ScopeId::ROOT),
        print: Signal::new_in_scope(PrintOptions::default(), ScopeId::ROOT),
        fab: Signal::new_in_scope(FabState::default(), ScopeId::ROOT),
        last_job: Signal::new_in_scope(None, ScopeId::ROOT),
        fab_restored: Signal::new_in_scope(false, ScopeId::ROOT),
        document: Signal::new_in_scope(None, ScopeId::ROOT),
    })
}

/// Bind output controls while mounted; adoption is also exposed for the lifecycle owner.
pub fn use_output_document(out: OutputCtl, ctl: super::ctl::Ctl, host: super::style_panel::Host) {
    // DocHost owns the binding in the app. Standalone dialogs/tests still bind
    // themselves, but descendants share the existing adoption/effect boundary.
    // Decide once per mount so context lookup cannot change hook order later.
    let inherited = use_hook(|| try_consume_context::<OutputBinding>().is_some());
    if inherited {
        return;
    }
    use_context_provider(|| OutputBinding);
    let locale = use_num_locale();
    let glyph_revision = super::ctl::use_glyph_revision();
    use_effect(use_reactive((&locale,), move |(locale,)| {
        let mut export = out.export;
        if export.peek().size_locale != locale {
            export.write().set_size_locale(locale);
        }
    }));
    let session = ctl.session;
    use_hook(move || {
        out.sync_session(&host.platform(), ctl);
    });
    let persisted = use_memo(move || {
        #[cfg(test)]
        output_mount_tests::record_snapshot();
        if !ctl.has_document() {
            return None;
        }
        let s = session.read();
        Some((
            s.loads,
            s.doc.design_rev,
            s.doc.style_rev,
            s.doc.document.fabrication.clone(),
            s.doc.document.presets_inline.clone(),
        ))
    });
    use_effect(move || {
        // Track persisted inputs, not hover/selection. Peeks inside sync avoid feedback subscriptions.
        let _ = out.export.read();
        let _ = out.print.read();
        let _ = out.fab.read();
        let _ = glyph_revision();
        if persisted().is_some() {
            out.sync_session(&host.platform(), ctl);
        }
    });
}

#[derive(Clone, Copy)]
struct OutputBinding;

#[cfg(test)]
#[path = "output_mount_tests.rs"]
mod output_mount_tests;

#[cfg(test)]
mod document_tests {
    use super::*;

    #[test]
    #[cfg(not(feature = "desktop"))]
    fn preview_debounce_keeps_input_immediate_and_rejects_late_results() {
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
            task::{Poll, Waker},
        };
        #[derive(Clone, Default)]
        struct Harness {
            input: Rc<RefCell<Option<Signal<u32>>>>,
            result: Rc<RefCell<Option<Memo<Result<Rc<u32>, String>>>>>,
            started: Rc<RefCell<Vec<u32>>>,
            release: Rc<Cell<bool>>,
            waiter: Rc<RefCell<Option<Waker>>>,
        }
        fn root(h: Harness) -> Element {
            let input = use_signal(|| 0u32);
            *h.input.borrow_mut() = Some(input);
            let key = use_memo(move || input());
            let started = h.started.clone();
            let release = h.release.clone();
            let waiter = h.waiter.clone();
            let result = use_output_preview(key, move |key, cache: u32, _request| {
                let (started, release, waiter) = (started.clone(), release.clone(), waiter.clone());
                async move {
                    started.borrow_mut().push(key);
                    // Deliberately ignore cancellation inside the builder: the
                    // publication boundary must reject late success as well.
                    if key == 1 {
                        std::future::poll_fn(|cx| {
                            if release.get() {
                                Poll::Ready(())
                            } else {
                                *waiter.borrow_mut() = Some(cx.waker().clone());
                                Poll::Pending
                            }
                        })
                        .await;
                    }
                    assert_eq!(cache, 0, "stale job must not publish its cache");
                    (key, Ok(Some(Rc::new(key))))
                }
            });
            *h.result.borrow_mut() = Some(result);
            rsx! { input { value: "{input}" } }
        }
        fn flush(dom: &mut VirtualDom) {
            for _ in 0..10 {
                dom.process_events();
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
            }
        }
        let h = Harness::default();
        let mut dom = VirtualDom::new_with_props(root, h.clone());
        dom.rebuild_in_place();
        let mut input = h.input.borrow().unwrap();
        dom.in_runtime(|| input.set(1));
        flush(&mut dom);
        assert!(h.started.borrow().contains(&1));
        dom.in_runtime(|| input.set(2));
        // The new field value is available before any task/effect is serviced.
        assert_eq!(*input.peek(), 2);
        dom.in_runtime(|| assert!(h.result.borrow().unwrap()().is_err(), "old result hidden immediately"));
        flush(&mut dom);
        dom.in_runtime(|| assert_eq!(*h.result.borrow().unwrap()().unwrap(), 2));
        h.release.set(true);
        if let Some(waker) = h.waiter.borrow_mut().take() {
            waker.wake();
        }
        flush(&mut dom);
        dom.in_runtime(|| assert_eq!(*h.result.borrow().unwrap()().unwrap(), 2, "late job replaced current preview"));
    }

    #[test]
    fn sync_tracks_direct_settings_snapshots_and_does_not_publish_noop_session_writes() {
        fn root() -> Element {
            let mut out = use_output();
            use_hook(move || {
                let platform = knotwork_platform::Platform::memory();
                let mut ctl = super::super::ctl::Ctl::new(crate::core::state::Session::default());
                out.sync_session(&platform, ctl);
                // Observe all writes, rather than only canonical changes.
                let runs = std::rc::Rc::new(std::cell::Cell::new(0));
                let counted = runs.clone();
                let writes = Memo::new(move || {
                    let _ = ctl.session.read();
                    counted.set(counted.get() + 1);
                    counted.get()
                });
                let before = writes();
                out.sync_session(&platform, ctl);
                assert_eq!(writes(), before);
                out.print.write().margin_mm = 23.5;
                out.sync_session(&platform, ctl);
                assert_eq!(
                    super::super::print::restore_print(ctl.session.peek().doc.document.fabrication.as_ref()).margin_mm,
                    23.5
                );
                let before = writes();
                out.sync_session(&platform, ctl);
                assert_eq!(writes(), before);
                let external = PrintOptions { margin_mm: 11.5, ..PrintOptions::default() };
                super::super::print::write_print(
                    &external,
                    ctl.session.write().doc.document.fabrication.as_mut().unwrap(),
                );
                out.sync_session(&platform, ctl);
                assert_eq!(out.print.peek().margin_mm, 11.5);
                // A direct snapshot edit must reach retained Fabrication even
                // when neither the fabrication DTO nor geometry revisions change.
                ctl.session.write().doc.document.presets_inline.ext.insert("future".into(), serde_json::json!(1));
                out.sync_session(&platform, ctl);
                assert_eq!(out.fab.peek().presets_inline, ctl.session.peek().doc.document.presets_inline);
            });
            rsx! {}
        }
        VirtualDom::new(root).rebuild_in_place();
    }

    #[test]
    fn screen_quantity_roundtrips_across_locales_without_changing_physical_size() {
        let canonical = |settings: &knotwork_format::FabricationDto| {
            let mut document = crate::core::state::Session::default().document_snapshot();
            document.fabrication = Some(settings.clone());
            crate::core::doc_io::to_bytes(&document).unwrap()
        };
        for (text, unit, value, mm) in [("1.234 mm", "mm", 1.234, 1.234), ("1.234 in", "in", 1.234, 1.234 * 25.4)] {
            let mut ui = ExportUi { size_mode: SizeMode::Cell, ..ExportUi::default() };
            ui.set_size_text(text.into(), NumLocale::Point);
            let mut dto = knotwork_format::FabricationDto::default();
            ui.write_document(&mut dto);
            let mut document = crate::core::state::Session::default().document_snapshot();
            document.fabrication = Some(dto);
            let document = knotwork_format::parse(&crate::core::doc_io::to_bytes(&document).unwrap()).unwrap().document;
            let stored = document.fabrication.unwrap();
            let screen = stored.specs.get("screen").unwrap();
            assert_eq!(screen["size_quantity"], serde_json::json!({"value": value, "unit": unit}));
            assert!(screen.get("size_text").is_none());
            let mut restored = ExportUi::from_document_in_locale(Some(&stored), NumLocale::Comma);
            assert!(restored.size_text.starts_with("1,234 "));
            assert_eq!(size_choice(&restored, NumLocale::Comma), Ok(SizeChoice::Cell(mm)));
            for locale in [NumLocale::Point, NumLocale::CommaNarrowSpace, NumLocale::Comma] {
                restored.set_size_locale(locale);
                let mut rewritten = stored.clone();
                restored.write_document(&mut rewritten);
                assert_eq!(
                    canonical(&rewritten),
                    canonical(&stored),
                    "preference changes must not change the Document"
                );
            }
            restored.set_size_text("unfinished".into(), NumLocale::Comma);
            let mut rewritten = stored.clone();
            restored.write_document(&mut rewritten);
            assert_eq!(canonical(&rewritten), canonical(&stored), "invalid drafts retain the last valid quantity");
            assert!(size_choice(&restored, NumLocale::Comma).is_err());
            let reopened = ExportUi::from_document_in_locale(Some(&rewritten), NumLocale::Point);
            assert_eq!(size_choice(&reopened, NumLocale::Point), Ok(SizeChoice::Cell(mm)));
        }
    }

    #[test]
    fn legacy_screen_size_uses_fixed_locale_and_invalid_quantities_are_not_adopted() {
        let mut dto = knotwork_format::FabricationDto::default();
        crate::core::fab_export::merge_output_spec(
            &mut dto,
            "screen",
            serde_json::json!({
                "size_mode": "cell", "size_text": "1.234 mm",
            }),
        );
        for locale in [NumLocale::Point, NumLocale::Comma] {
            let restored = ExportUi::from_document_in_locale(Some(&dto), locale);
            assert_eq!(size_choice(&restored, locale), Ok(SizeChoice::Cell(1.234)));
        }
        for quantity in
            [serde_json::json!({"value": -1, "unit": "mm"}), serde_json::json!({"value": 1e308, "unit": "in"})]
        {
            let mut invalid = knotwork_format::FabricationDto::default();
            crate::core::fab_export::merge_output_spec(
                &mut invalid,
                "screen",
                serde_json::json!({
                    "size_mode": "cell", "size_quantity": quantity,
                }),
            );
            let restored = ExportUi::from_document_in_locale(Some(&invalid), NumLocale::Comma);
            assert_eq!(size_choice(&restored, NumLocale::Comma), Ok(SizeChoice::Cell(100.0)));
        }
    }

    #[test]
    fn size_preferences_and_invalid_drafts_do_not_dirty_saved_document() {
        fn root() -> Element {
            let mut out = use_output();
            use_hook(move || {
                let platform = knotwork_platform::Platform::memory();
                let mut session = crate::core::state::Session::default();
                out.sync_document(&platform, &mut session);
                out.export.write().size_mode = SizeMode::Cell;
                out.export.write().set_size_text("1.234 mm".into(), NumLocale::Point);
                out.sync_document(&platform, &mut session);
                session.mark_saved_snapshot(session.document_snapshot());
                let saved = session.document_snapshot();
                out.export.write().set_size_locale(NumLocale::Comma);
                out.sync_document(&platform, &mut session);
                assert!(!session.is_dirty());
                assert_eq!(session.document_snapshot(), saved);
                out.export.write().set_size_text("bad".into(), NumLocale::Comma);
                out.sync_document(&platform, &mut session);
                assert!(!session.is_dirty());
                assert_eq!(session.document_snapshot(), saved);
                out.export.write().set_size_locale(NumLocale::Point);
                out.sync_document(&platform, &mut session);
                assert!(!session.is_dirty());
                assert_eq!(out.export.peek().size_text, "bad");
            });
            rsx! {}
        }
        VirtualDom::new(root).rebuild_in_place();
    }

    #[test]
    fn geometry_changes_remove_persisted_stencil_edits_without_a_dialog() {
        fn root() -> Element {
            let out = use_output();
            use_hook(move || {
                let platform = knotwork_platform::Platform::memory();
                let mut session = crate::core::state::Session::default();
                out.sync_document(&platform, &mut session);
                let mut fab = out.fab;
                {
                    let mut state = fab.write();
                    state.stencil.edits.push(knotwork_fab::StencilEdit::MergeIsland { at: [1.0, 2.0] });
                    state.edits_for = Some(stencil_edit_identity((1, 1)));
                }
                out.sync_document(&platform, &mut session);
                session.act(crate::core::state::Action::GlobalFlip, None, 0.0);
                out.sync_document(&platform, &mut session);
                assert!(fab.peek().stencil.edits.is_empty());
                let snapshot = session.document_snapshot();
                assert_eq!(
                    snapshot.fabrication.as_ref().unwrap().specs.get("cut_stencil").unwrap()["edits"],
                    serde_json::json!([])
                );
                crate::core::lifecycle::load_document(&mut session, snapshot);
                out.sync_document(&platform, &mut session);
                assert!(fab.peek().stencil.edits.is_empty());
                fab.write().set_purpose(PurposeChoice::Print);
                let mut print = out.print;
                print.write().sheet = crate::core::print::SheetKind::Transfer;
                out.sync_document(&platform, &mut session);
                assert_eq!(
                    session.doc.document.fabrication.as_ref().unwrap().purpose.as_deref(),
                    Some("transfer_sheet")
                );
            });
            rsx! {}
        }
        let mut dom = VirtualDom::new(root);
        dom.rebuild_in_place();
    }

    #[test]
    fn malformed_output_view_options_use_defaults() {
        let view = restore_output_view(Some(&serde_json::json!({
            "kind": "skeleton", "skeleton_width_um": 0, "xray_translucent_pct": 101,
        })));
        assert_eq!(view.opts, crate::core::derive::ViewOpts::DEFAULT);
        assert_eq!(view.kind, ViewKind::Skeleton);
    }
}

/// Keep automatic output within the measured budget: topology, Region expansion,
/// Print pattern expansion and final SVG encoding still have synchronous phases.
pub fn automatic_output_allowed(doc: &crate::core::doc::DocState) -> bool {
    crate::core::derive::pivot_count(doc) <= crate::core::derive::FAST_PATH_PIVOTS
}

/// A request remains valid only while both its generation and live inputs match.
/// Checking the Memo directly also catches an input before the next effect runs.
#[derive(Clone)]
pub struct PreviewRequest<K: Clone + PartialEq + 'static> {
    inputs: Memo<K>,
    key: K,
    generation: std::rc::Rc<std::cell::Cell<u64>>,
    ticket: u64,
}

impl<K: Clone + PartialEq + 'static> PreviewRequest<K> {
    fn current(&self) -> bool {
        self.generation.get() == self.ticket && *self.inputs.peek() == self.key
    }

    /// Yield to input/rendering and reject obsolete work before the next slice.
    pub async fn pause(&self) -> bool {
        super::ctl::yield_now().await;
        self.current()
    }
}

/// Debounced, spawned preview work. Field signals update immediately; completed
/// geometry and serialized images are published atomically for the exact key.
/// A superseded task can neither replace the result nor poison the retained cache.
pub fn use_output_preview<K, C, V, F>(
    inputs: Memo<K>,
    build: impl Fn(K, C, PreviewRequest<K>) -> F + 'static,
) -> Memo<Result<std::rc::Rc<V>, String>>
where
    K: Clone + PartialEq + 'static,
    C: Clone + Default + 'static,
    V: PartialEq + 'static,
    F: std::future::Future<Output = (C, Result<Option<std::rc::Rc<V>>, String>)> + 'static,
{
    let cache = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(C::default())));
    let generation = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(0u64)));
    let mut result = use_signal(|| None::<(K, Result<std::rc::Rc<V>, String>)>);
    let build = use_callback(move |(key, cache, request)| build(key, cache, request));
    use_effect(move || {
        let key = inputs();
        let ticket = generation.get().wrapping_add(1);
        generation.set(ticket);
        let request = PreviewRequest { inputs, key: key.clone(), generation: generation.clone(), ticket };
        let cache = cache.clone();
        spawn(async move {
            #[cfg(any(target_arch = "wasm32", feature = "desktop"))]
            super::lifecycle::sleep_ms(150).await;
            #[cfg(all(not(target_arch = "wasm32"), not(feature = "desktop")))]
            super::ctl::yield_frame().await;
            if !request.current() {
                return;
            }
            let previous = cache.borrow().clone();
            let (next, value) = build.call((key.clone(), previous, request.clone())).await;
            if !request.current() {
                return;
            }
            let value = match value {
                Ok(Some(v)) => Ok(v),
                Ok(None) => return,
                Err(e) => Err(e),
            };
            *cache.borrow_mut() = next;
            result.set(Some((key, value)));
        });
    });
    use_memo(move || {
        let key = inputs();
        match result.read().as_ref() {
            Some((built, value)) if *built == key => value.clone(),
            _ => Err(t("export-validating-layout")),
        }
    })
}

/// Only geometry/paint inputs belong in the SVG preview key (not filename, DPI or embedding).
pub fn screen_preview_options(st: &ExportUi, loc: crate::core::quantity::NumLocale) -> Result<ExportOptions, String> {
    Ok(ExportOptions {
        format: ExportFormat::Svg,
        size: size_choice(st, loc)?,
        background: st.opts.background,
        view: st.opts.view,
        embed: false,
        ..ExportOptions::default()
    })
}

/// The size of [`ExportUi`] as a [`SizeChoice`], or the inline error.
pub fn size_choice(ui: &ExportUi, _loc: crate::core::quantity::NumLocale) -> Result<SizeChoice, String> {
    if ui.size_mode == SizeMode::AsDesigned {
        return Ok(SizeChoice::AsDesigned);
    }
    let q = ui.parsed_size().map_err(|e| {
        let arg = match &e {
            crate::core::quantity::QtyError::NotANumber(s) | crate::core::quantity::QtyError::UnknownUnit(s) => {
                s.clone()
            }
            crate::core::quantity::QtyError::UnitNotAllowed(u) => u.suffix().to_string(),
            _ => String::new(),
        };
        tf(e.message_id(), &[("input", Arg::from(arg.clone())), ("unit", Arg::from(arg))])
    })?;
    let mm = resolve(q, &UnitContext::default()).map_err(|e| e.to_string())?;
    Ok(match ui.size_mode {
        SizeMode::Longest => SizeChoice::Longest(mm),
        SizeMode::Artwork => SizeChoice::Artwork(mm),
        _ => SizeChoice::Cell(mm),
    })
}

fn bg_key(b: BackgroundChoice) -> &'static str {
    match b {
        BackgroundChoice::FromStyle => "style",
        BackgroundChoice::Transparent => "transparent",
        BackgroundChoice::Colour(_) => "colour",
    }
}

/// Settings `fieldset` of the output dialogs (daisyUI `fieldset`, Knot's border).
pub const FIELDSET: &str = "fieldset border border-knot-border rounded-box p-2 mb-2 text-sm";
/// A row of controls inside a fieldset.
pub const ROW: &str = "flex flex-wrap items-center gap-2 my-1";
/// The two-column body of the output dialogs: settings, preview.
pub const BODY: &str = "knot-output-body";
/// The action row at the foot of the output dialogs.
pub const ACTIONS: &str =
    "knot-output-footer flex shrink-0 flex-wrap items-center justify-end gap-2 border-t border-knot-border pt-3";
/// Scrollable settings and preview; the header and actions are siblings.
pub const SCROLL: &str = "knot-output-scroll flex min-h-0 min-w-0 flex-col gap-3 overflow-y-auto overscroll-contain";

/// Focus an in-dialog destination after the DOM commit, including offscreen
/// validation and the first active invalid draft. Selectors are internal.
pub fn reveal(selector: &str) {
    let _ = document::eval(&format!(
        r#"
        requestAnimationFrame(() => {{
            const el = document.querySelector('.knot-output-frame {selector}');
            el?.focus({{preventScroll:true}});
            el?.scrollIntoView({{block:el.hasAttribute('data-output-review') ? 'start' : 'center', inline:'nearest'}});
        }}); return true;
    "#
    ));
}

pub(super) fn dimensions(pair: (f64, f64), loc: NumLocale) -> String {
    let (w, h, unit) = format_mm_pair(pair, loc);
    tf("export-dimensions", &[("w", w.into()), ("h", h.into()), ("unit", unit.into())])
}

/// Only diagnose an empty Design after derivation, never a pending preview
/// or a different output error (e.g. bad paper settings).
pub(super) fn empty_output(ctl: super::ctl::Ctl) -> Option<String> {
    let session = ctl.session.read();
    let d = ctl.derived.read();
    (d.knot_for == session.doc.design_rev && d.no_weave()).then(|| super::validity::empty_message(session.doc.design()))
}

#[component]
pub(super) fn EmptyOutput(message: String) -> Element {
    use crate::core::state::{Action, InspectorCategory};
    let ctl = use_ctl();
    let nav = navigator();
    rsx! {
        div { class: "text-sm",
            p { "{message}" }
            button { class: "btn btn-sm", onclick: move |_| {
                ctl.act(Action::OpenInspector(InspectorCategory::Analysis));
                nav.replace(Route::Editor {});
            }, {t("output-analysis")} }
        }
    }
}

/// Compare actual Ribbon bounds, not the two nominal longest-side settings:
/// those may refer to different boundaries. Do not change Print on Cancel.
#[component]
fn PdfSizeChoice(screen: (f64, f64), oncancel: EventHandler<()>) -> Element {
    use crate::core::print::{PrintPreviewCache, SheetKind};
    let ctl = use_ctl();
    let host = use_host();
    let out = use_output();
    let loc = use_num_locale();
    let mut print = out.print;
    let mut fab = out.fab;
    let glyph = super::ctl::use_glyph_revision();
    let inputs = use_memo(move || {
        let session = ctl.session.read();
        let options = PrintOptions { sheet: SheetKind::Design, ..print() };
        (session.doc.design_rev, session.doc.style_rev, glyph(), options, fab.read().size_for(PurposeChoice::Print))
    });
    let proof =
        use_output_preview(inputs, move |(_, _, _, options, size), mut cache: PrintPreviewCache, request| async move {
            let document = ctl.session.peek().doc.document.clone();
            let result = cache.prepare_sized(document, &options, size, None, || request.pause()).await;
            (cache, result)
        });
    let mut open = move |use_screen: bool| {
        print.write().sheet = SheetKind::Design;
        if use_screen {
            fab.write().set_size(PurposeChoice::Print, JobSize::Artwork(screen.0.max(screen.1)));
        }
        fab.write().set_purpose(PurposeChoice::Print);
        out.remember_fab(host);
        reveal("#paper-margin");
    };
    let saved = proof();
    let checking = saved.as_ref().is_err_and(|e| *e == t("export-validating-layout"));
    let same = saved
        .as_ref()
        .ok()
        .and_then(|p| p.artwork_mm)
        .is_some_and(|pair| dimensions(pair, loc) == dimensions(screen, loc));
    rsx! {
        section { id: "pdf-sizes", class: "fab-review", tabindex: "-1", aria_labelledby: "pdf-size-title", "data-output-review": "true",
            onmounted: move |_| reveal("#pdf-sizes"),
            onkeydown: move |e| if e.key() == Key::Escape { e.stop_propagation(); oncancel.call(()); },
            h3 { id: "pdf-size-title", class: "text-base font-semibold", {t("pdf-size-title")} }
            p { {crate::t!("pdf-screen", size = dimensions(screen, loc))} }
            p { role: "status",
                match &saved {
                    Ok(p) => rsx! { {crate::t!("pdf-saved", size = dimensions(p.artwork_mm.unwrap_or(p.prep.summary.drawn_mm), loc))} },
                    Err(m) => rsx! { "{m}" },
                }
            }
            div { class: ROW,
                if !same {
                    button { id: "pdf-use-screen", class: "btn btn-sm btn-primary", disabled: checking,
                        onclick: move |_| open(true), {t("pdf-use-screen")} }
                }
                button { id: "pdf-use-print", class: "btn btn-sm", disabled: checking,
                    onclick: move |_| open(false), {t(if same { "export-open-print" } else { "pdf-use-print" })} }
                button { class: "btn btn-sm btn-ghost", onclick: move |_| oncancel.call(()), {t("export-cancel")} }
            }
        }
    }
}

#[component]
pub fn JobSizing(purpose: PurposeChoice, framed: bool, construction: bool) -> Element {
    let mut fab = use_output().fab;
    let size = fab.read().size_for(purpose);
    let (basis, mm) = size.parts();
    let grid = use_ctl().session.read().doc.document.design.as_grid().is_some();
    let first = if framed {
        "frame"
    } else if construction && grid {
        "grid"
    } else {
        "artwork"
    };
    rsx! {
        fieldset { class: FIELDSET,
            legend { class: "fieldset-legend", {t("size-by")} }
            select { class: "select select-sm w-full", aria_label: t("size-by"),
                onchange: move |e| fab.write().set_size(purpose, JobSize::from_parts(&e.value(), mm)),
                option { value: "as-designed", selected: basis == "as-designed", {t("size-as-designed")} }
                for key in [first, "frame", "artwork", "grid"].into_iter().enumerate()
                    .filter(|(i,k)| (*i == 0 || *k != first) && (*k != "frame" || framed || basis == "frame")) {
                    option { key: "{key.1}", value: key.1, selected: basis == key.1, disabled: key.1 == "grid" && !grid,
                        {t(match key.1 { "frame" => "size-frame", "grid" => "size-grid",
                            _ if purpose.is_fab() => super::fab_export::path_label(purpose), _ => "size-ribbon" })}
                    }
                }
            }
            if basis != "as-designed" {
                super::print::MmField {
                    id: "job-length", label_id: "size-longest", value: mm, min: 0.001,
                    on_change: move |v| fab.write().set_size(purpose, JobSize::from_parts(basis, v)),
                }
            }
        }
    }
}

/// A miniature dimension key. Rectangles compare extents at one scale; they
/// are not overlaid on the page, where registration and offsets can differ.
#[component]
pub fn SizeProof(
    grid: Option<(f64, f64)>,
    artwork: Option<(f64, f64)>,
    footprint: Option<(f64, f64)>,
    basis: &'static str,
    #[props(default = "size-artwork")] artwork_label: &'static str,
) -> Element {
    let loc = use_num_locale();
    let rows = [("grid", "size-grid", grid), ("artwork", artwork_label, artwork), ("frame", "size-frame", footprint)];
    let max = rows.iter().filter_map(|r| r.2).fold(1.0_f64, |m, (w, h)| m.max(w).max(h));
    rsx! {
        dl { class: "knot-size-proof",
            for (key,label,pair) in rows {
                if let Some((w,h)) = pair {
                    div { key: "{key}", "data-selected": basis == key,
                        dt {
                            svg { view_box: "0 0 32 32", "aria-hidden": "true",
                                rect { x: "2", y: "2", width: "{28.0*w/max}", height: "{28.0*h/max}", fill: "none", stroke: "currentColor", stroke_width: if basis == key { "3" } else { "1" } }
                            }
                            {t(label)}
                        }
                        dd { {format!("{} × {} {}", crate::core::quantity::format_num(w, 2, loc), crate::core::quantity::format_num(h, 2, loc), t("unit-mm"))} }
                    }
                }
            }
        }
    }
}

/// Shared Print/Export frame. Panels supply a scroll body followed by actions.
#[component]
pub fn OutputFrame(
    title: String,
    onclose: EventHandler<()>,
    children: Element,
    #[props(default)] wide: bool,
) -> Element {
    rsx! {
        div { class: "modal modal-open",
            div {
                // Plain utilities outrank daisyUI's utilities sublayer. Keep the
                // physical dimensions here so modal-box cannot cap us at 32rem.
                class: if wide {
                    "modal-box knot-output-frame flex flex-col gap-3 w-[97vw] max-w-[76rem] max-h-[92dvh] overflow-hidden"
                } else {
                    "modal-box knot-output-frame flex flex-col gap-3 w-[96vw] max-w-[64rem] max-h-[92dvh] overflow-hidden"
                },
                role: "dialog",
                aria_modal: "true",
                aria_label: "{title}",
                onkeydown: move |e| {
                    e.stop_propagation();
                    if e.key() == Key::Escape { onclose.call(()); }
                },
                div { class: "knot-output-header flex shrink-0 items-center gap-2 pe-8",
                    h2 { class: "text-lg font-bold flex-1 min-w-0 break-words m-0", "{title}" }
                    button { r#type: "button", class: "btn btn-sm btn-circle btn-ghost absolute top-2 end-2", "data-testid": "close", aria_label: t("ui-close"), onclick: move |_| onclose.call(()), lucide::X { ..super::icons::icon_props() } }
                }
                {children}
            }
            super::lifecycle::ModalBackdrop { onclose }
        }
    }
}

/// `/export`: the dialog over the Editor (the shell is the route layout's,
/// `ui::EditorLayout`): the Purpose picker and the panel of the chosen
/// Purpose.
#[component]
pub fn ExportDialog() -> Element {
    let ctl = use_ctl();
    let host = use_host();
    let out = use_output();
    let nav = navigator();
    use_output_document(out, ctl, host);
    let mut fab = out.fab;
    let mut print = out.print;
    let purpose = fab.read().purpose;
    let adoption = ctl.session.read().loads;
    // Print and Transfer sheet share the Print settings; the picker follows
    // the sheet chosen there so the two never disagree.
    let purpose = match (purpose, print.read().sheet) {
        (PurposeChoice::Print | PurposeChoice::Transfer, crate::core::print::SheetKind::Transfer) => {
            PurposeChoice::Transfer
        }
        (PurposeChoice::Print | PurposeChoice::Transfer, _) => PurposeChoice::Print,
        (p, _) => p,
    };
    let close = move || {
        nav.replace(Route::Editor {});
    };
    rsx! {
        OutputFrame { title: t("route-export"), onclose: move |_| close(), wide: purpose.is_fab(),
                div { class: "knot-output-header flex shrink-0 flex-wrap items-center gap-2",
                    label { class: "label font-semibold min-w-28", r#for: "export-purpose", {t("export-purpose")} }
                    select {
                        id: "export-purpose",
                        class: "select select-sm w-auto",
                        onchange: move |e| {
                            match PurposeChoice::from_key(&e.value()) {
                                // The Print settings open in this dialog, so the
                                // Purpose picker stays in reach to go back.
                                Some(p @ PurposeChoice::Print) => {
                                    print.write().sheet = crate::core::print::SheetKind::Design;
                                    fab.write().set_purpose(p);
                                    out.remember_fab(host);
                                }
                                Some(p @ PurposeChoice::Transfer) => {
                                    let preset = print.peek().transfer_preset();
                                    print.set(preset);
                                    fab.write().set_purpose(p);
                                    out.remember_fab(host);
                                }
                                Some(p) if p.available() => {
                                    fab.write().set_purpose(p);
                                    out.remember_fab(host);
                                }
                                _ => {}
                            }
                        },
                        for p in PurposeChoice::ALL {
                            option {
                                key: "{p.key()}",
                                value: p.key(),
                                selected: p == purpose,
                                disabled: !p.available(),
                                if p.available() { {t(p.label_id())} } else { {tf("export-purpose-later", &[("purpose", t(p.label_id()).into())])} }
                            }
                        }
                    }
                }
                if purpose.is_fab() {
                    super::fab_export::FabExport { key: "{adoption}" }
                } else if purpose.is_print() {
                    super::print::PrintBody { key: "{adoption}", onclose: move |_| close() }
                } else {
                    ScreenExport { key: "{adoption}" }
                }
        }
    }
}

/// The Screen Purpose: SVG / PNG.
#[component]
fn ScreenExport() -> Element {
    let ctl = use_ctl();
    let glyph_revision = super::ctl::use_glyph_revision();
    let host = use_host();
    let out = use_output();
    let loc = use_num_locale();
    let nav = navigator();
    let mut ui = out.export;
    let mut pdf_choice = use_signal(|| false);
    // Keep an invalid draft out of the Document without silently exporting
    // at the last valid DPI. The independent SVG geometry stays available.
    let mut dpi_draft = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let caps = host.platform().caps;
    // Re-derive only when the Document changes (not on hover).
    let revs = use_memo(move || {
        let s = ctl.session.read();
        (s.doc.design_rev, s.doc.style_rev)
    });
    // The preview: SVG without the embedded Document (fast), at the export
    // size; recomputed when the settings or the Document change.
    let preview_inputs = use_memo(move || {
        let st = ui.read();
        let mut opts = screen_preview_options(&st, loc);
        if let Ok(o) = &mut opts
            && st.include_underlay
            && st.opts.format == ExportFormat::Svg
        {
            o.underlay = ctl.session.read().editor.underlay.clone().filter(|u| u.data.is_some());
        }
        opts
    });
    let slots = use_memo(move || ctl.derived.read().slots.clone());
    let preview_key = use_memo(move || (revs(), glyph_revision(), preview_inputs(), slots()));
    let preview = use_output_preview(
        preview_key,
        move |(_, _, options, slots), mut cache: crate::core::export::ScreenPreviewCache, request| async move {
            let value = async {
                let o = options?;
                if !automatic_output_allowed(&ctl.session.peek().doc) {
                    return Err(
                        "Automatic preview is paused for this large Design. Export builds the full Artifact.".into()
                    );
                }
                let document = ctl.session.peek().doc.document.clone();
                cache.prepare(&document, &o, Some(&slots), || request.pause()).await
            }
            .await;
            (cache, value)
        },
    );
    let state = ui();
    let size_err = size_choice(&state, loc).err();
    let basis = match state.size_mode {
        SizeMode::Longest | SizeMode::Cell => "grid",
        SizeMode::Artwork => "artwork",
        _ => "",
    };
    let size_label = (matches!(state.size_mode, SizeMode::Longest | SizeMode::Artwork) && size_err.is_none())
        .then(|| format!("{basis}-{}", state.size_text));
    let (suggested, is_grid, background) = {
        let session = ctl.session.read();
        let document = &session.doc.document;
        (
            suggest_filename(document, state.opts.format.ext(), size_label.as_deref()),
            document.design.as_grid().is_some(),
            document.style.background,
        )
    };
    let filename = state.filename.clone().unwrap_or(suggested);
    let pv = preview();
    let (dims, px, data_uri) = match &pv {
        Ok(a) => {
            let px = png_size_for(a.size_mm, state.opts.dpi);
            (Some(dimensions(a.size_mm, loc)), Some(px), Some(a.data_uri.as_str()))
        }
        Err(_) => (None, None, None),
    };
    let fmt = state.opts.format;
    let invalid_dpi = fmt == ExportFormat::Png && dpi_draft.read().is_some();
    let empty = pv.is_err().then(|| empty_output(ctl)).flatten();
    let can_export = size_err.is_none()
        && !invalid_dpi
        && empty.is_none()
        && !busy()
        && (pv.is_ok() || !automatic_output_allowed(&ctl.session.peek().doc));
    let close = move || {
        nav.replace(Route::Editor {});
    };
    let build = move |format: ExportFormat| -> Result<ExportArtifact, String> {
        let mut session = ctl.session;
        out.sync_document(&host.platform(), &mut session.write());
        let st = ui.peek().clone();
        if format == ExportFormat::Png && dpi_draft.peek().is_some() {
            return Err(t("export-dpi-error"));
        }
        let size = size_choice(&st, loc)?;
        let underlay = underlay_for(&st, format, &ctl);
        let o = ExportOptions { format, size, size_label: Some(st.size_text.clone()), underlay, ..st.opts.clone() };
        let document = ctl.session.peek().doc.document.clone();
        let slots = ctl.derived.peek().slots.clone();
        export(&document, &o, Some(&slots)).map_err(|e| e.to_string())
    };
    let name_for_export = filename.clone();
    let do_export = move |_| {
        if *busy.peek() || size_choice(&ui.peek(), loc).is_err() {
            return;
        }
        let name = name_for_export.clone();
        busy.set(true);
        let platform = host.platform();
        spawn(async move {
            super::ctl::yield_frame().await;
            let result = build(fmt);
            match result {
                Ok(a) => match platform.store.export(&name, a.mime, &a.bytes).await {
                    Ok(ExportOutcome::Saved(h)) => {
                        host.toast(tf("export-saved", &[("name", h.name().to_owned().into())]), false);
                        nav.replace(Route::Editor {});
                    }
                    Ok(ExportOutcome::Downloaded { name }) => {
                        host.toast(tf("export-downloaded", &[("name", name.into())]), false);
                        nav.replace(Route::Editor {});
                    }
                    Ok(ExportOutcome::Cancelled) | Err(knotwork_platform::Error::Cancelled) => {}
                    Err(e) => host.toast(tf("export-failed", &[("msg", e.to_string().into())]), true),
                },
                Err(m) => host.toast(tf("export-failed", &[("msg", m.into())]), true),
            }
            busy.set(false);
        });
    };
    let copy = move |format: ExportFormat| {
        let platform = host.platform();
        spawn(async move {
            let r = match build(format) {
                Ok(a) => match (format, a.svg()) {
                    (ExportFormat::Svg, Some(svg)) if platform.caps.clipboard_svg => {
                        platform.clipboard.write_svg(svg).await
                    }
                    (ExportFormat::Svg, Some(svg)) => platform.clipboard.write_text(svg).await,
                    _ => platform.clipboard.write_png(&a.bytes).await,
                },
                Err(m) => {
                    host.toast(tf("export-failed", &[("msg", m.into())]), true);
                    return;
                }
            };
            match r {
                Ok(()) => host.toast(t("export-copied"), false),
                Err(knotwork_platform::Error::Cancelled) => {}
                Err(e) => host.toast(tf("export-failed", &[("msg", e.to_string().into())]), true),
            }
        });
    };
    let bg = state.opts.background;
    let bg_colour = match bg {
        BackgroundChoice::Colour(c) => c,
        _ => background.unwrap_or(Rgba::WHITE),
    };
    let has_underlay = ctl.session.read().editor.underlay.as_ref().is_some_and(|u| u.data.is_some() && !u.hidden);
    let transparent_preview =
        matches!(bg, BackgroundChoice::Transparent) || (bg == BackgroundChoice::FromStyle && background.is_none());
    rsx! {
                div { class: SCROLL,
                div { class: BODY,
                    div {
                        fieldset { class: FIELDSET,
                            legend { class: "fieldset-legend", {t("export-format")} }
                            div { class: "flex flex-wrap items-center gap-3", role: "radiogroup", aria_label: t("export-format"),
                                for (f, id) in [(ExportFormat::Svg, "format-svg"), (ExportFormat::Png, "format-png")] {
                                    label { key: "{id}", class: "label cursor-pointer gap-2",
                                        input {
                                            r#type: "radio",
                                            class: "radio radio-sm",
                                            name: "format",
                                            checked: fmt == f,
                                            onchange: move |_| {
                                                pdf_choice.set(false);
                                                let mut w = ui.write();
                                                w.opts.format = f;
                                                if let Some(n) = w.filename.clone() {
                                                    w.filename = Some(with_ext(&n, f.ext()));
                                                }
                                            },
                                        }
                                        {t(id)}
                                    }
                                }
                            }
                            button { id: "pdf-open", r#type: "button", class: "btn btn-sm",
                                disabled: pv.is_err(), aria_expanded: pdf_choice() && pv.is_ok(),
                                onclick: move |_| pdf_choice.toggle(), {t("format-pdf")}
                            }
                            if pdf_choice() && let Ok(a) = &pv {
                                PdfSizeChoice {
                                    screen: a.artwork_mm,
                                    oncancel: move |_| {
                                        pdf_choice.set(false);
                                        reveal("#pdf-open");
                                    }
                                }
                            }
                        }
                        fieldset { class: FIELDSET,
                            legend { class: "fieldset-legend", {t("export-size")} }
                            div { class: ROW,
                                select {
                                    class: "select select-sm w-auto",
                                    aria_label: t("export-size"),
                                    onchange: move |e| {
                                        ui.write().size_mode = match e.value().as_str() {
                                            "longest" => SizeMode::Longest,
                                            "artwork" => SizeMode::Artwork,
                                            "cell" => SizeMode::Cell,
                                            _ => SizeMode::AsDesigned,
                                        };
                                    },
                                    option { value: "as-designed", selected: state.size_mode == SizeMode::AsDesigned, {t("size-as-designed")} }
                                    option { value: "artwork", selected: state.size_mode == SizeMode::Artwork, {t("size-artwork-longest")} }
                                    option { value: "longest", selected: state.size_mode == SizeMode::Longest, disabled: !is_grid, {t("size-grid-longest")} }
                                    option { value: "cell", selected: state.size_mode == SizeMode::Cell, {t("size-cell")} }
                                }
                                if state.size_mode != SizeMode::AsDesigned {
                                    input {
                                        r#type: "text",
                                        class: if size_err.is_some() { "input input-sm w-24 input-error" } else { "input input-sm w-24" },
                                        aria_label: t("export-size-value"),
                                        aria_invalid: if size_err.is_some() { "true" } else { "false" },
                                        size: "8",
                                        value: "{state.size_text}",
                                        oninput: move |e| ui.write().set_size_text(e.value(), loc),
                                    }
                                }
                            }
                            if let Some(m) = size_err.clone() {
                                p { class: "text-sm text-error m-0", role: "alert", "{m}" }
                            }
                            p { class: "text-sm text-knot-muted", {t("export-size-note")} }
                        }
                        if fmt == ExportFormat::Png {
                            fieldset { class: FIELDSET,
                                legend { class: "fieldset-legend", {t("export-dpi")} }
                                div { class: ROW,
                                    input {
                                        r#type: "number",
                                        class: "input input-sm w-20",
                                        min: "36",
                                        max: "1200",
                                        step: "any",
                                        id: "png-dpi",
                                        aria_invalid: invalid_dpi,
                                        aria_describedby: invalid_dpi.then_some("png-dpi-error"),
                                        aria_label: t("export-dpi"),
                                        value: dpi_draft().unwrap_or_else(|| state.opts.dpi.to_string()),
                                        oninput: move |e| {
                                            if let Ok(v) = e.value().trim().parse::<f64>()
                                                && (36.0..=1200.0).contains(&v)
                                            {
                                                ui.write().opts.dpi = v;
                                                dpi_draft.set(None);
                                            } else {
                                                dpi_draft.set(Some(e.value()));
                                            }
                                        },
                                    }
                                    if invalid_dpi {
                                        span { id: "png-dpi-error", class: "text-sm text-error", role: "alert", {t("export-dpi-error")} }
                                    } else if let Some((w, h)) = px {
                                        span { class: "text-sm text-knot-muted", {tf("export-px", &[("w", w.into()), ("h", h.into())])} }
                                    }
                                }
                            }
                        }
                        fieldset { class: FIELDSET,
                            legend { class: "fieldset-legend", {t("export-background")} }
                            div { class: ROW,
                                select {
                                    class: "select select-sm w-auto",
                                    aria_label: t("export-background"),
                                    onchange: move |e| {
                                        ui.write().opts.background = match e.value().as_str() {
                                            "transparent" => BackgroundChoice::Transparent,
                                            "colour" => BackgroundChoice::Colour(bg_colour),
                                            _ => BackgroundChoice::FromStyle,
                                        };
                                    },
                                    for (k, id) in [("style", "bg-style"), ("transparent", "bg-transparent"), ("colour", "bg-colour")] {
                                        option { key: "{k}", value: k, selected: bg_key(bg) == k, {t(id)} }
                                    }
                                }
                                if let BackgroundChoice::Colour(c) = bg {
                                    input {
                                        r#type: "color",
                                        class: "h-8 w-10 p-0.5 rounded-field border border-knot-control bg-base-100 cursor-pointer",
                                        aria_label: t("bg-colour"),
                                        value: hex(c.rgb()),
                                        oninput: move |e| {
                                            if let Some(c) = Rgb::parse_hex(&e.value()) {
                                                ui.write().opts.background = BackgroundChoice::Colour(c.opaque());
                                            }
                                        },
                                    }
                                }
                            }
                            if transparent_preview {
                                p { class: "text-sm text-warning my-1", {t("hint-transparent-true")} }
                            }
                        }
                        fieldset { class: FIELDSET,
                            legend { class: "fieldset-legend", {t("export-view")} }
                            // In a row: a bare child of the `fieldset` grid would stretch.
                            div { class: ROW,
                                select {
                                    class: "select select-sm w-auto",
                                    aria_label: t("export-view"),
                                    onchange: move |e| {
                                        if let Some(k) = ViewKind::from_key(&e.value()) {
                                            let mut w = ui.write();
                                            w.opts.view = w.opts.view.with_kind(k);
                                        }
                                    },
                                    for k in ViewKind::ALL {
                                        option { key: "{k.key()}", value: k.key(), selected: state.opts.view.kind == k, {t(ViewChoice::of(k).label_id())} }
                                    }
                                }
                            }
                        }
                        label { class: "label flex cursor-pointer gap-2 my-1 text-sm",
                            input {
                                r#type: "checkbox",
                                class: "checkbox checkbox-sm",
                                checked: state.opts.embed,
                                onchange: move |e| ui.write().opts.embed = e.checked(),
                            }
                            {t("export-embed")}
                        }
                        if has_underlay {
                            label { class: "label flex cursor-pointer gap-2 my-1 text-sm",
                                input {
                                    r#type: "checkbox",
                                    class: "checkbox checkbox-sm",
                                    id: "export-underlay",
                                    disabled: fmt != ExportFormat::Svg,
                                    checked: state.include_underlay && fmt == ExportFormat::Svg,
                                    onchange: move |e| ui.write().include_underlay = e.checked(),
                                }
                                {t("export-underlay")}
                            }
                            if fmt != ExportFormat::Svg {
                                p { class: "text-sm text-knot-muted", {t("export-underlay-svg-only")} }
                            }
                        }
                        ArtOutputs { disabled: invalid_dpi || size_err.is_some() || empty.is_some() }
                        div { class: ROW,
                            label { class: "label min-w-28", r#for: "export-filename", {t("export-filename")} }
                            input {
                                id: "export-filename",
                                class: "input input-sm flex-1 min-w-0",
                                r#type: "text",
                                size: "28",
                                value: "{filename}",
                                oninput: move |e| ui.write().filename = Some(e.value()),
                            }
                        }
                    }
                    div {
                        h3 { id: "screen-proof", tabindex: "-1", class: "text-base font-semibold mt-0 mb-2", {t("export-preview")} }
                        div { class: "preview card card-border border-knot-border bg-knot-canvas p-2 grid place-items-center min-h-64",
                            match (&pv, data_uri) {
                                (Ok(_), Some(uri)) => rsx! {
                                    img {
                                        class: if transparent_preview { "max-w-full [max-block-size:26rem] shadow knot-checker" } else { "max-w-full [max-block-size:26rem] shadow bg-base-100" },
                                        src: "{uri}", alt: t("export-preview"),
                                    }
                                },
                                (Err(_), _) if empty.is_some() => rsx! { EmptyOutput { message: empty.clone().unwrap() } },
                                (Err(m), _) if *m == t("export-validating-layout") => rsx! { p { class: "text-sm", role: "status", "{m}" } },
                                (Err(m), _) => rsx! { p { class: "text-sm text-error", {tf("export-failed", &[("msg", m.clone().into())])} } },
                                _ => rsx! {},
                            }
                        }
                        if let Ok(a) = &pv {
                            SizeProof { grid: a.grid_mm, artwork: Some(a.artwork_mm), footprint: None, basis, artwork_label: "size-ribbon" }
                            if let Some(d) = dims { p { class: "text-sm m-0", "{fmt.ext().to_uppercase()} · {d}" } }
                        }
                    }
                }
                }
                super::lifecycle::ToastMessage {}
                div { class: ACTIONS,
                    div { class: "proof-status", aria_live: "polite",
                        if invalid_dpi || size_err.is_some() {
                            button { class: "link text-error", onclick: move |_| reveal("[aria-invalid=true]"), {t("proof-invalid")} }
                        } else if let Ok(a) = &pv {
                            button { class: "link text-pretty", onclick: move |_| reveal("#screen-proof"),
                                {t("size-artwork")} " " {dimensions(a.artwork_mm, loc)}
                            }
                        } else if let Err(m) = &pv {
                            button { class: "link", onclick: move |_| reveal("#screen-proof"), {empty.as_deref().unwrap_or(m)} }
                        }
                    }
                    // Utilities left; Close followed by the primary action.
                    if caps.clipboard_text || caps.clipboard_svg {
                        button {
                            r#type: "button",
                            class: "btn btn-sm",
                            disabled: !can_export,
                            onclick: move |_| copy(ExportFormat::Svg),
                            if caps.clipboard_svg { {t("export-copy-svg")} } else { {t("export-copy-svg-text")} }
                        }
                    }
                    if fmt == ExportFormat::Png && caps.clipboard_png {
                        button { r#type: "button", class: "btn btn-sm", disabled: !can_export, onclick: move |_| copy(ExportFormat::Png), {t("export-copy-png")} }
                    }
                    span { class: "ms-auto" }
                    button { r#type: "button", class: "btn btn-sm", onclick: move |_| close(), {t("ui-close")} }
                    button {
                        r#type: "button",
                        class: "btn btn-sm btn-primary",
                        disabled: !can_export,
                        onclick: do_export,
                        if busy() { {t("export-busy")} } else { {t("export-do")} " {fmt.ext().to_uppercase()}" }
                    }
                }
    }
}

/// More outputs: layered PSD or PNGs, mock previews,
/// animations and the thermal stencil, at the dialog's size, DPI and
/// background. A component of its own (web-release.md: keep templates small).
#[component]
fn ArtOutputs(disabled: bool) -> Element {
    use crate::core::art_export::{ArtKind, art_export};
    let ctl = use_ctl();
    let host = use_host();
    let out = use_output();
    let loc = use_num_locale();
    let ui = out.export;
    let mut kind = use_signal(|| ArtKind::Psd);
    let mut busy = use_signal(|| false);
    let go = move |_| {
        if disabled || *busy.peek() {
            return;
        }
        let k = kind();
        let st = ui.peek().clone();
        let platform = host.platform();
        busy.set(true);
        spawn(async move {
            super::ctl::yield_frame().await;
            let document = ctl.session.peek().doc.document.clone();
            let slots = ctl.derived.peek().slots.clone();
            let result = size_choice(&st, loc).and_then(|size| {
                art_export(&document, k, size, st.opts.dpi, st.opts.background, Some(&slots)).map_err(|e| e.to_string())
            });
            match result {
                Ok(a) => {
                    let name = suggest_filename(&document, a.ext, None);
                    match platform.store.export(&name, a.mime, &a.bytes).await {
                        Ok(ExportOutcome::Saved(h)) => {
                            host.toast(tf("export-saved", &[("name", h.name().to_owned().into())]), false)
                        }
                        Ok(ExportOutcome::Downloaded { name }) => {
                            host.toast(tf("export-downloaded", &[("name", name.into())]), false)
                        }
                        Ok(ExportOutcome::Cancelled) | Err(knotwork_platform::Error::Cancelled) => {}
                        Err(e) => host.toast(tf("export-failed", &[("msg", e.to_string().into())]), true),
                    }
                }
                Err(m) => host.toast(tf("export-failed", &[("msg", m.into())]), true),
            }
            busy.set(false);
        });
    };
    rsx! {
        details { id: "art-outputs", class: FIELDSET,
            summary { class: "font-semibold cursor-pointer", {t("art-out")} }
            div { class: ROW,
                select {
                    id: "art-out-kind",
                    class: "select select-sm w-auto",
                    aria_label: t("art-out"),
                    onchange: move |e| {
                        if let Some(k) = ArtKind::from_key(&e.value()) {
                            kind.set(k);
                        }
                    },
                    for k in ArtKind::ALL {
                        option { key: "{k.key()}", value: k.key(), selected: *k == kind(), {t(k.label_id())} }
                    }
                }
                button { r#type: "button", id: "art-out-do", class: "btn btn-sm", disabled: disabled || busy(), onclick: go,
                    if busy() { {t("export-busy")} } else { {t("art-out-do")} }
                }
            }
        }
    }
}
