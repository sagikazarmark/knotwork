//! The editor's state model and its pure command surface. The
//! [`Session`] owns the Document (with revisions), the undo log, the editor
//! state (tool, reducer, selection, hover, cursor, symmetry, viewport) and the
//! UI state; every mutation goes through [`Session::act`], [`Session::pointer`]
//! or [`Session::key`], which the Dioxus layer calls from event handlers.
//! Nothing here depends on Dioxus.

use std::collections::BTreeSet;
use std::rc::Rc;

use knotwork_core::{
    Anchor, Border, Break, Cell, ChaCha8Rng, Design, FreeVertexId, GridSource, Half, JoinPolicy, Knot, Pivot,
    SeedableRng, Side, SideSet, StrandId, SymmetryOp, join_strands,
};
use knotwork_format::Document;

use super::cursor::{Dir, PivotCursor, clamp_cursor, move_cursor, pivot_row_col};
use super::derive::{ViewChoice, pivot_count};
use super::doc::DocState;
use super::explain::break_id;
use super::free::FreeHit;
use super::free_tool::{ClickTool, Hit};
use super::geometry::{GridFrame, P2, RectMm, Viewport, is_interior};
use super::grid_tool::{Ctx, Effect, Gesture, GridTool, Input, Mods, PointerKind, Tool, cycle, reduce};
use super::guides::{Guide, GuideAxis, GuideDrag, Measurement};
use super::history::History;
use super::ops::Op;
use super::playback::{Playback, PlaybackAction};
use super::sandbox::SandboxHits;
use crate::i18n::{Arg, Msg, t, tf};

/// The plait-2x3 fixture: the tracer document.
pub const PLAIT_2X3: &str = include_str!("../../../../docs/spec/fixtures/1.0.0/plait-2x3/fixture.knot");

/// Editor preferences (a later change persists them through
/// `knotwork-platform` Prefs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefs {
    /// `editor.what_if`: hover predicts the Strand count.
    pub what_if: bool,
    /// Show rulers.
    pub rulers: bool,
    /// Draw the construction overlay (cell lines, Break bars, Pivot dots) over every View.
    pub grid_overlay: bool,
    /// Dimension labels for the overall size.
    pub dimensions: bool,
    /// Guides and measure ends snap to Pivots and Dots.
    pub snap: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { what_if: true, rulers: true, grid_overlay: true, dimensions: true, snap: true }
    }
}

/// What the pointer is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Hover {
    /// Nothing editable.
    #[default]
    None,
    /// An editable Pivot.
    Pivot(Pivot),
    /// A cell (Mask tools).
    Cell(Cell),
}

/// The selection. Not an undo entry; survives undo/redo; pruned on resize.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Selection {
    /// Pivots.
    pub pivots: BTreeSet<Pivot>,
    /// Cells.
    pub cells: BTreeSet<Cell>,
    /// Strands (by index in the current Knot).
    pub strands: BTreeSet<u32>,
}

impl Selection {
    /// Nothing selected.
    pub fn is_empty(&self) -> bool {
        self.pivots.is_empty() && self.cells.is_empty() && self.strands.is_empty()
    }
}

/// A what-if prediction for the hovered Pivot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhatIf {
    /// The Pivot.
    pub pivot: Pivot,
    /// The Break a tap would write.
    pub to: Break,
    /// Strand count after.
    pub strands_after: usize,
    /// Δ Strands.
    pub delta: i64,
    /// Strands affected (merged or split), for tinting.
    pub affected: Vec<u32>,
}

/// The Studio inspector's selected category (session UI, never Document data).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InspectorCategory {
    /// Source and editing settings.
    #[default]
    Design,
    /// Ribbon appearance and selected-Strand overrides.
    Style,
    /// Explain and Validity.
    Analysis,
    /// Design and Style undo log.
    History,
    /// The active Lesson or Exercise.
    Learn,
}

/// Editor state.
#[derive(Clone, Debug, PartialEq)]
pub struct EditorState {
    /// Active tool.
    pub tool: Tool,
    /// Explicit touch equivalent of holding Shift while using Flood.
    pub flood_ignore_breaks: bool,
    /// Grid tool reducer state.
    pub grid_tool: GridTool,
    /// Selection.
    pub selection: Selection,
    /// Hovered Pivot/cell.
    pub hover: Hover,
    /// Hovered Strand.
    pub hover_strand: Option<u32>,
    /// Keyboard cursor.
    pub cursor: PivotCursor,
    /// The Pivot cursor's ring is shown: after keyboard navigation while the
    /// canvas has focus, until the pointer is used or focus leaves (the
    /// `:focus-visible` convention — a click into the canvas shows no ring).
    pub cursor_visible: bool,
    /// Symmetry toggles (editor settings, not undo entries).
    pub symmetry: BTreeSet<SymmetryOp>,
    /// Reversing ops for which the Global flip offer was already shown.
    pub flip_offered: BTreeSet<SymmetryOp>,
    /// The pending non-modal Global flip offer.
    pub flip_offer: Option<SymmetryOp>,
    /// The chosen View (navigation, not an undo entry).
    pub view: ViewChoice,
    /// Pan/zoom.
    pub viewport: Viewport,
    /// Whether the viewport has been fitted to the Design yet.
    pub fitted: bool,
    /// The user zoomed or panned (window resizes then keep the view instead of refitting).
    pub navigated: bool,
    /// Drag ghost (run being painted).
    pub ghost: Vec<(Pivot, Break)>,
    /// Symmetry ghosts for the hovered Pivot.
    pub sym_ghost: Vec<(Pivot, Break)>,
    /// Marquee rectangle.
    pub marquee: Option<RectMm>,
    /// What-if prediction.
    pub what_if: Option<WhatIf>,
    /// Strand count of the last completed Design, cleared on every design edit.
    strand_count: Option<usize>,
    /// Last single Break and its starting count, independent of hover.
    pub last_break: Option<(Pivot, Break, usize)>,
    /// A drag is in progress (LOD drops one level).
    pub dragging: bool,
    /// Space is held (temporary Pan).
    pub space_held: bool,
    pub(super) space_panned: bool,
    /// Anchor used by Resize.
    pub resize_anchor: Anchor,
    /// Join keeps symmetry.
    pub join_symmetric: bool,
    /// Preferences.
    pub prefs: Prefs,
    /// Where the Grid lies in list mm (from the last derivation).
    pub frame: Option<GridFrame>,
    /// The drawing's extent in list mm (from the last derivation).
    pub bounds: Option<RectMm>,
    /// Pointer position in list mm (ruler markers).
    pub pointer_mm: Option<P2>,
    /// Guides (editor state, persisted in the Document's `editor` block).
    pub guides: Vec<Guide>,
    /// A guide being dragged out of a ruler or moved.
    pub guide_drag: Option<GuideDrag>,
    /// The measure tool's segment.
    pub measure: Option<Measurement>,
    // --- Free graph, sandbox, playback ---
    /// Pointer reducer of the Free-graph and sandbox tools.
    pub click_tool: ClickTool,
    /// What the Free-graph or sandbox tool is over.
    pub hit_hover: Option<Hit>,
    /// The keyboard's element in a Free graph (`]`/`[` move it).
    pub free_focus: Option<FreeHit>,
    /// The vertex the Edge chain continues from (Esc ends the chain).
    pub chain: Option<FreeVertexId>,
    /// Scene → list mm (the DisplayList offset of the last derivation).
    pub list_offset: P2,
    /// The sandbox: Flip and Cut tools, Flip in the Edge-state cycle.
    pub sandbox: bool,
    /// Where the sandbox tools act (published after a derivation while on).
    pub sandbox_hits: Option<Rc<SandboxHits>>,
    /// Crossing positions of the current Knot, list mm (chips locate them).
    pub crossing_at: Rc<Vec<P2>>,
    /// The Crossing or Strand a Validity chip located.
    pub located: Option<Locate>,
    /// Construction playback.
    pub playback: Playback,
    /// A Relax being animated (the command is committed when it ends).
    pub relax_anim: Option<RelaxAnim>,
    // --- pen/touch, underlay, copy/paste, layers, Polar and lattice Sources ---
    /// Pinch, long-press and palm-rejection state.
    pub gestures: super::pointer::Gestures,
    /// The kind of the pointer last seen hovering (its hit radius applies).
    pub hover_kind: PointerKind,
    /// Pointer reducer of the Polar and lattice Sources.
    pub site_tool: super::sites::SiteTool,
    /// Pivot and cell sites of a Polar or lattice Design (published after a derivation).
    pub sites: Option<Rc<super::sites::Sites>>,
    /// The reference-image underlay.
    pub underlay: Option<super::underlay::Underlay>,
    /// The underlay's handles are active (pointer edits the underlay).
    pub underlay_edit: bool,
    /// An underlay handle drag in progress.
    pub underlay_drag: Option<super::underlay::UnderlayDrag>,
    /// Layer visibility and locks.
    pub layers: super::layers::Layers,
    /// The internal clipboard (kept across Documents).
    pub clipboard: Option<super::clipboard::Fragment>,
    /// The canvas context menu (right-click, long press).
    pub context: Option<ContextMenu>,
    /// A Border path being drawn point by point on the canvas.
    pub path_draw: Option<super::borders::PathDraw>,
    /// A Capsule being placed on the canvas.
    pub placing: Option<super::capsules::PlaceDraft>,
    /// What the sandbox's Cut tool makes (Terminations library).
    pub cut_kind: super::sandbox::CutKind,
    /// The glyph id of a Zoomorph cut (drawn as a glyph).
    pub zoomorph_glyph: String,
    /// The first end picked for a Merge.
    pub merge_first: Option<knotwork_core::DartRef>,
    // --- lesson presentation ---
    /// How a running lesson presents the editor (locks, hidden counts, reveal marks).
    pub edu: super::learning::EduView,
}

/// The canvas context menu (K: long press = secondary action).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContextMenu {
    /// Where it opened (canvas px).
    pub px: P2,
    /// Where it opened (list mm).
    pub mm: P2,
    /// The Strand under it.
    pub strand: Option<u32>,
    /// The editable Pivot under it.
    pub pivot: Option<Pivot>,
}

/// What a Validity chip points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locate {
    /// A Crossing (index).
    Crossing(u32),
    /// A Strand (index).
    Strand(u32),
}

/// A Relax shown as motion before it is committed (not with reduced motion).
#[derive(Clone, Debug, PartialEq)]
pub struct RelaxAnim {
    /// The command (from the start positions to the relaxed ones).
    pub op: Op,
    /// Frames shown so far.
    pub frame: u32,
    /// Frames in all.
    pub frames: u32,
}

impl Default for EditorState {
    fn default() -> Self {
        EditorState {
            tool: Tool::Break,
            flood_ignore_breaks: false,
            grid_tool: GridTool::Idle,
            selection: Selection::default(),
            hover: Hover::None,
            hover_strand: None,
            cursor: PivotCursor::default(),
            cursor_visible: false,
            symmetry: BTreeSet::new(),
            flip_offered: BTreeSet::new(),
            flip_offer: None,
            view: ViewChoice::Finished,
            viewport: Viewport::default(),
            fitted: false,
            navigated: false,
            ghost: Vec::new(),
            sym_ghost: Vec::new(),
            marquee: None,
            what_if: None,
            strand_count: None,
            last_break: None,
            dragging: false,
            space_held: false,
            space_panned: false,
            resize_anchor: Anchor::TopLeft,
            join_symmetric: false,
            prefs: Prefs::default(),
            frame: None,
            bounds: None,
            pointer_mm: None,
            guides: Vec::new(),
            guide_drag: None,
            measure: None,
            click_tool: ClickTool::Idle,
            hit_hover: None,
            free_focus: None,
            chain: None,
            list_offset: P2::default(),
            sandbox: false,
            sandbox_hits: None,
            crossing_at: Rc::new(Vec::new()),
            located: None,
            playback: Playback::default(),
            relax_anim: None,
            gestures: super::pointer::Gestures::default(),
            hover_kind: PointerKind::Mouse,
            site_tool: super::sites::SiteTool::Idle,
            sites: None,
            underlay: None,
            underlay_edit: false,
            underlay_drag: None,
            layers: super::layers::Layers::default(),
            clipboard: None,
            context: None,
            path_draw: None,
            placing: None,
            cut_kind: super::sandbox::CutKind::Point,
            zoomorph_glyph: crate::core::packs::DEFAULT_GLYPH.to_owned(),
            merge_first: None,
            edu: super::learning::EduView::default(),
        }
    }
}

/// Shell state: panels, popovers, announcements. Later
/// tickets add the modal route, toasts, locale and the prefs cache here.
#[derive(Clone, Debug, PartialEq)]
pub struct UiState {
    /// Selected Studio inspector category.
    pub inspector: InspectorCategory,
    /// Visibility preference at widths of at least 1024 CSS px.
    pub inspector_wide_open: bool,
    /// Independent visibility preference below 1024 CSS px.
    pub inspector_compact_open: bool,
    /// The shell is narrower than 640 CSS px (horizontal tool rail).
    pub phone: bool,
    /// The last polite announcement and a counter that changes with every one.
    pub announcement: (u64, String),
    /// An announcement waiting for the new Strand count (`…; 2 Strands`).
    pub pending: Option<String>,
    /// The Validity key last announced or seen (`a11y-validity` on change).
    pub last_validity: Option<&'static str>,
    /// Transient messages (errors) for the status bar.
    pub notice: Option<String>,
    // --- document & sharing ---
    /// A pending [`Action::Doc`] request, taken by the UI layer.
    pub doc_request: Option<super::lifecycle::DocAction>,
    /// Reduced motion is in effect (the UI resolves Settings and
    /// `prefers-reduced-motion`): no playback autoplay, no Relax animation.
    pub reduced_motion: bool,
    // --- tablet layout and clipboard ---
    /// A touch or pen was used: 44 px targets everywhere.
    pub coarse: bool,
    /// The inspector uses its compact visibility preference below 1024 px.
    pub narrow: bool,
    /// Text for the platform clipboard, taken by the UI layer.
    pub clipboard_out: Option<String>,
    /// A paste was asked for: the UI reads the platform clipboard and
    /// answers with [`Action::Clipboard`] `Paste`.
    pub paste_request: Option<PasteAt>,
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            inspector: InspectorCategory::default(),
            inspector_wide_open: true,
            inspector_compact_open: false,
            phone: false,
            announcement: (0, String::new()),
            pending: None,
            last_validity: None,
            notice: None,
            doc_request: None,
            reduced_motion: false,
            coarse: false,
            narrow: false,
            clipboard_out: None,
            paste_request: None,
        }
    }
}

impl UiState {
    /// Whether the inspector is open at the current shell width.
    pub fn inspector_open(&self) -> bool {
        if self.narrow { self.inspector_compact_open } else { self.inspector_wide_open }
    }

    fn set_inspector_open(&mut self, open: bool) {
        if self.narrow {
            self.inspector_compact_open = open;
        } else {
            self.inspector_wide_open = open;
        }
    }
}

/// Where a paste lands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PasteAt {
    /// At the pointer when it is over the canvas, else the Pivot cursor.
    Pointer,
    /// At the Pivot cursor.
    Cursor,
    /// At a list-mm point (the context menu).
    Mm(P2),
}

/// Clipboard actions.
#[derive(Clone, Debug, PartialEq)]
pub enum ClipAction {
    /// Copy the selection.
    Copy,
    /// Copy and clear the selection (one undo entry).
    Cut,
    /// Ask the UI for the platform clipboard, then paste.
    RequestPaste(PasteAt),
    /// Paste the platform clipboard's text when it is a fragment, else the
    /// internal clipboard.
    Paste {
        /// The platform clipboard's text, if it could be read.
        text: Option<String>,
        /// Where.
        at: PasteAt,
    },
}

/// Underlay actions.
#[derive(Clone, Debug, PartialEq)]
pub enum UnderlayAction {
    /// An imported image (name, MIME, bytes).
    Import {
        /// File name.
        name: String,
        /// MIME type.
        mime: String,
        /// Bytes.
        bytes: Vec<u8>,
    },
    /// Opacity 0–1 (slider).
    Opacity(f64),
    /// Locked (no handles).
    Lock(bool),
    /// Hidden.
    Hide(bool),
    /// The handles on or off.
    Adjust(bool),
    /// Fit to the drawing.
    Fit,
    /// Upright again.
    ResetRotation,
    /// Remove it.
    Remove,
}

/// Layer actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerAction {
    /// Show or hide.
    Visible(super::layers::LayerId, bool),
    /// Lock or unlock.
    Locked(super::layers::LayerId, bool),
}

/// Per-element overrides.
#[derive(Clone, Debug, PartialEq)]
pub enum OverrideAction {
    /// Set (or clear) the colour of the Strand with this index in the current Knot.
    StrandColour(u32, Option<knotwork_geom::Rgba>),
    /// Drop every orphaned override.
    DropOrphans,
    /// Set (or clear) the Cusp override of a Free-graph vertex.
    VertexCusp(FreeVertexId, Option<String>),
}

/// Keys the editor understands (mapped from the platform key by the UI).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyName {
    /// Arrow, Home, End, PageUp, PageDown.
    Nav(Dir),
    /// Space.
    Space,
    /// Enter.
    Enter,
    /// Escape.
    Escape,
    /// Delete.
    Delete,
    /// Backspace.
    Backspace,
    /// A printable character (lower-case for letters).
    Char(char),
}

/// Toolbar / menu / shortcut actions.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Choose a tool.
    SetTool(Tool),
    /// Flood across Break boundaries without a keyboard modifier.
    FloodIgnoreBreaks(bool),
    /// Set only the selected Pivots, never fall back to the cursor.
    SelectionBreak(Break),
    /// Toggle a symmetry op.
    ToggleSymmetry(SymmetryOp),
    /// Choose a View.
    SetView(ViewChoice),
    /// Zoom in one step.
    ZoomIn,
    /// Zoom out one step.
    ZoomOut,
    /// Fit the Design.
    ZoomFit,
    /// 100 %.
    Zoom100,
    /// Continuous zoom about a canvas px (wheel/pinch).
    ZoomAbout(P2, f64),
    /// Pan by px.
    PanBy(f64, f64),
    /// Undo.
    Undo,
    /// Redo.
    Redo,
    /// Jump in history.
    Jump(usize),
    /// Toggle Global flip.
    GlobalFlip,
    /// Accept the flip offer.
    AcceptFlipOffer,
    /// Dismiss the flip offer.
    DismissFlipOffer,
    /// Join Strands.
    Join,
    /// Join keeps symmetry.
    SetJoinSymmetric(bool),
    /// Resize the Grid.
    Resize(u32, u32),
    /// Choose the Resize anchor.
    SetAnchor(Anchor),
    /// Border Closed.
    BorderClosed,
    /// Border Open on all sides.
    BorderOpen,
    /// Toggle one open side.
    ToggleBorderSide(Side),
    /// Clear all Breaks.
    ClearBreaks,
    /// Clear all Masks.
    ClearMasks,
    /// Select all Pivots.
    SelectAll,
    /// Clear the selection.
    ClearSelection,
    /// Toggle rulers.
    ToggleRulers,
    /// Toggle the construction overlay.
    ToggleGridOverlay,
    /// Toggle the what-if pref.
    ToggleWhatIf,
    /// Guides.
    Guide(GuideAction),
    /// Toggle the dimension labels.
    ToggleDimensions,
    /// Toggle snapping of guides and measure ends.
    ToggleSnap,
    /// Forget the measured segment.
    ClearMeasure,
    /// Select and open a Studio category; repeated requests never toggle it closed.
    OpenInspector(InspectorCategory),
    /// Close the inspector at the current width, retaining its category.
    CloseInspector,
    /// The canvas gained (true) or lost keyboard focus.
    CanvasFocus(bool),
    /// The canvas was resized (px).
    CanvasSize(f64, f64),
    /// Hovered Strand changed.
    HoverStrand(Option<u32>),
    // --- appearance & output ---
    /// A Style panel or View switcher request ([`super::appearance`]).
    Appearance(super::appearance::AppearanceAction),
    // --- document & sharing ---
    /// A Document/sharing request (New, Open, Save…, Share…, Random…, Import…):
    /// queued in [`UiState::doc_request`] for the platform-aware UI layer.
    Doc(super::lifecycle::DocAction),
    // --- Free graph, sandbox, playback ---
    /// A Free-graph command (Design panel buttons, keys).
    Free(FreeAction),
    /// The sandbox on or off.
    SetSandbox(bool),
    /// A Validity fix.
    Fix(Fix),
    /// Select and show a Crossing or Strand (Validity chips); `None` clears.
    Locate(Option<Locate>),
    /// The construction player.
    Playback(PlaybackAction),
    /// Reduced motion in effect (resolved by the UI).
    SetReducedMotion(bool),
    // --- pen/touch, underlay, copy/paste, overrides, layers ---
    /// The long-press timer of a pointer fired.
    LongPress(i32),
    /// Clipboard.
    Clipboard(ClipAction),
    /// The underlay.
    Underlay(UnderlayAction),
    /// Layer visibility and locks.
    Layer(LayerAction),
    /// Per-element overrides.
    Override(OverrideAction),
    /// Select a Strand (`None` clears; `add` toggles membership).
    SelectStrand(Option<u32>, bool),
    /// Close the context menu.
    CloseContext,
    /// Open the context menu at the Pivot cursor (Shift+F10, the Menu key).
    ContextAtCursor,
    /// Resize a Polar or lattice Source (`a`, `b`: see `new_source::source_size`).
    ResizeSource(u32, Half),
    /// What the Cut tool makes.
    SetCutKind(super::sandbox::CutKind),
    /// The glyph id of Zoomorph cuts.
    SetZoomorphGlyph(String),
    /// The shell's width in CSS px.
    ShellWidth(f64),
    /// Choose the Polar rotation symmetry `PolarRot(k)` (`None`: off).
    SetPolarRot(Option<u32>),
    /// Write a Break at a Pivot (context menu; symmetry applies).
    SetBreakAt(Pivot, Break),
    // --- Borders and Capsules ---
    /// A Border setting, Unit edit or path drawing step.
    Border(super::borders::BorderAction),
    /// A Capsule library, placement or placing step.
    Capsule(super::capsules::CapsuleAction),
    /// A lesson step's presentation (not an undo entry).
    Present(Box<super::learning::Presentation>),
}

/// Free-graph commands that are not pointer gestures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FreeAction {
    /// Relax the unpinned vertices (animated unless reduced motion).
    Relax,
    /// The next frame of an animated Relax (the UI's timer).
    RelaxFrame,
    /// Delete the focused vertex or edge.
    DeleteFocused,
    /// Pin or unpin the focused vertex.
    TogglePinFocused,
    /// End the Edge chain.
    EndChain,
    /// Move the keyboard focus.
    Focus(Option<FreeHit>),
}

/// The fixes of the Validity panel; each is one undo entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    /// *Remove Flip* at a Crossing.
    RemoveFlip(u32),
    /// *Remove Flip* everywhere.
    RemoveAllFlips,
    /// *Move Termination by one Pass* on a Strand.
    MoveTermination(u32),
    /// *Make weave Plain*.
    MakePlain,
}

/// Guide gestures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GuideAction {
    /// Pointer down on a ruler (`index: None`, a new guide) or on a guide.
    Start {
        /// Axis.
        axis: GuideAxis,
        /// The guide moved.
        index: Option<usize>,
    },
    /// The pointer moved: over the canvas at list mm, or off it (`None`).
    Move(Option<P2>),
    /// Pointer up: over the canvas the guide lands, off it a moved guide is
    /// removed (dragged back onto the ruler).
    End,
    /// Remove a guide.
    Remove(usize),
    /// Remove every guide.
    Clear,
    /// Add a guide at a Grid-relative position, mm (keyboard entry).
    Add(Guide),
}

/// The whole editor model.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// Document and revisions.
    pub doc: DocState,
    /// Undo log.
    pub history: History,
    /// Editor state.
    pub editor: EditorState,
    /// Shell state.
    pub ui: UiState,
    /// Seed for Join's orbit search (deterministic per session).
    pub seed: u64,
    /// Documents loaded into this session so far (Strand overrides are
    /// re-keyed only between Knots of one Document).
    pub loads: u64,
    /// Exact persisted content at adoption or the last successful save. This
    /// includes editor settings, independently of the undo log and geometry revisions.
    saved_document: Rc<Document>,
}

impl Default for Session {
    fn default() -> Self {
        Session::new(start_document())
    }
}

/// The start Document: the `plait-2x3` fixture (falls back to a 2×3 Plait).
pub fn start_document() -> Document {
    knotwork_format::parse(PLAIT_2X3.as_bytes())
        .map(|p| p.document)
        .unwrap_or_else(|_| Document::new(Design::grid(GridSource::new(2, 3)), knotwork_geom::Style::default()))
}

fn sym_name(op: SymmetryOp) -> String {
    t(match op {
        SymmetryOp::MirrorH => "sym-mirror-h",
        SymmetryOp::MirrorV => "sym-mirror-v",
        SymmetryOp::Rot2 => "sym-rot2",
        SymmetryOp::Rot4 => "sym-rot4",
        SymmetryOp::PolarRot(k) => return crate::t!("sym-polar-rot", k = k),
        _ => "ui-symmetry",
    })
}

fn read_symmetry(document: &Document) -> BTreeSet<SymmetryOp> {
    document
        .editor
        .symmetry
        .as_deref()
        .unwrap_or("")
        .split(',')
        .filter_map(|name| {
            Some(match name {
                "mirror_h" => SymmetryOp::MirrorH,
                "mirror_v" => SymmetryOp::MirrorV,
                "mirror_hv" | "mirror_4" => SymmetryOp::MirrorHV,
                "rot2" => SymmetryOp::Rot2,
                "rot4" => SymmetryOp::Rot4,
                _ => {
                    let parts: Vec<_> = name.split(':').collect();
                    match parts.as_slice() {
                        ["polar_rot", k] => SymmetryOp::PolarRot(k.parse().ok()?),
                        ["translate", x, y] => {
                            SymmetryOp::Translate { dx_cells: x.parse().ok()?, dy_cells: y.parse().ok()? }
                        }
                        _ => return None,
                    }
                }
            })
        })
        .collect()
}

impl Session {
    /// A session on a Document.
    pub fn new(document: Document) -> Session {
        let mut s = Session {
            saved_document: Rc::new(document.clone()),
            doc: DocState::new(document),
            history: History::default(),
            editor: EditorState::default(),
            ui: UiState::default(),
            seed: 42,
            loads: 0,
        };
        s.history.bind_colours(&mut s.doc);
        if let Some(g) = s.doc.grid() {
            s.editor.cursor = clamp_cursor(s.editor.cursor, g);
        }
        if super::free::is_free(s.doc.design()) {
            s.editor.tool = Tool::AddVertex;
        }
        s.editor.guides = super::guides::read(&s.doc.document);
        s.editor.underlay = super::underlay::read(&s.doc.document);
        s.editor.layers = super::layers::Layers::read(&s.doc.document);
        s.editor.view = super::appearance::view_choice_of_document(&s.doc.document);
        s.editor.symmetry = read_symmetry(&s.doc.document);
        s.normalize_capabilities();
        if super::sites::uses_sites(s.doc.design()) {
            // The first editable Pivot in doubled order (the sites arrive with the first derivation).
            if let Some(p) = s.doc.design().source.user_pivots().first() {
                s.editor.cursor = PivotCursor { pivot: *p, goal_x: p.x };
            }
        }
        s
    }

    /// All persisted content, including View, Symmetry, guides, layers and underlay.
    /// Use this snapshot for save/export and async adoption comparisons.
    pub fn document_snapshot(&self) -> Document {
        self.doc.document.clone()
    }

    /// Account for colours recorded by list publication in the history cap.
    /// Called for visible Skeleton checkpoints as well as complete Scenes.
    pub fn record_colours(&mut self, derived: &super::derive::Derived) {
        if derived.knot_for == self.doc.design_rev
            && derived.colour_position.as_ref() == Some(&self.doc.colours.position)
        {
            self.history.trim_colours();
        }
    }

    /// Modified relative to the exact last saved/adopted Document, not an undo index.
    pub fn is_dirty(&self) -> bool {
        #[cfg(test)]
        super::work_counts::record(|c| c.dirty += 1);
        self.doc.document != *self.saved_document
    }

    /// Record what actually reached persistence, even when editing/undo continued
    /// during the save. Saving B while undoing to A makes A dirty and redo to B clean.
    pub fn mark_saved_snapshot(&mut self, document: Document) {
        self.saved_document = Rc::new(document);
        if self.is_dirty() {
            self.history.invalidate_saved();
        } else {
            self.history.mark_saved();
        }
    }

    fn store_symmetry(&mut self) {
        let names: Vec<String> = self
            .editor
            .symmetry
            .iter()
            .map(|op| match op {
                SymmetryOp::MirrorH => "mirror_h".into(),
                SymmetryOp::MirrorV => "mirror_v".into(),
                SymmetryOp::MirrorHV => "mirror_hv".into(),
                SymmetryOp::Rot2 => "rot2".into(),
                SymmetryOp::Rot4 => "rot4".into(),
                SymmetryOp::PolarRot(k) => format!("polar_rot:{k}"),
                SymmetryOp::Translate { dx_cells, dy_cells } => format!("translate:{dx_cells}:{dy_cells}"),
            })
            .collect();
        self.doc.document.editor.symmetry = (!names.is_empty()).then(|| names.join(","));
    }

    /// Shows the Document in another Style without an undo entry (a lesson's
    /// predict and reveal presentation): the Style is replaced and
    /// the Scene re-laid-out.
    pub fn present_style(&mut self, style: knotwork_geom::Style) {
        if self.doc.document.style != style {
            self.doc.document.style = style;
            self.doc.style_rev += 1;
        }
    }

    /// True for a Free-graph Design.
    pub fn is_free(&self) -> bool {
        super::free::is_free(self.doc.design())
    }

    /// Source/sandbox capabilities shared by the rail, tool actions and adoption.
    /// Editing locks are enforced when an operation is committed, not by hiding tools.
    pub fn tool_available(&self, tool: Tool) -> bool {
        match tool {
            Tool::Pan | Tool::Measure => true,
            Tool::AddVertex | Tool::EdgeChain | Tool::EdgeState | Tool::MoveVertex | Tool::Pin => self.is_free(),
            Tool::Flip | Tool::Cut => self.editor.sandbox,
            Tool::Break | Tool::Select => !self.is_free(),
            Tool::MaskPaint => !self.is_free() && !super::borders::is_border(self.doc.design()),
            Tool::MaskFlood => self.doc.grid().is_some(),
        }
    }

    /// Whether a Symmetry operation is supported by the current Source.
    pub fn symmetry_available(&self, op: SymmetryOp) -> bool {
        use knotwork_core::Source;
        match &self.doc.design().source {
            Source::Polar(p) => match op {
                SymmetryOp::MirrorH => true,
                SymmetryOp::PolarRot(k) => k >= 2 && p.sectors.is_multiple_of(k),
                SymmetryOp::Rot2 => p.sectors.is_multiple_of(2),
                SymmetryOp::Translate { dy_cells: 0, .. } => true,
                _ => false,
            },
            Source::Grid(_) | Source::Lattice(_) => {
                if self.doc.design().as_lattice().is_some_and(|l| l.has_relative_breaks()) {
                    return false;
                }
                match op {
                    SymmetryOp::PolarRot(_) => false,
                    SymmetryOp::Rot4 => self.is_square(),
                    _ => true,
                }
            }
            _ => false,
        }
    }

    /// Reconcile editor capabilities after a Source or sandbox change. Adoption
    /// starts with fresh reducers; in-place changes discard incompatible previews.
    pub(super) fn normalize_capabilities(&mut self) {
        if !self.tool_available(self.editor.tool) {
            self.editor.tool = if self.is_free() { Tool::AddVertex } else { Tool::Break };
            self.editor.grid_tool = GridTool::Idle;
            self.editor.site_tool = super::sites::SiteTool::Idle;
            // The old preview belongs to the previous Source: do not restore it
            // into a newly adopted graph with potentially reused vertex ids.
            self.editor.click_tool = ClickTool::Idle;
            self.editor.gestures = super::pointer::Gestures::default();
            self.editor.ghost.clear();
            self.editor.sym_ghost.clear();
            self.editor.marquee = None;
            self.editor.dragging = false;
            self.editor.hover = Hover::None;
            self.editor.hit_hover = None;
            self.editor.what_if = None;
            self.editor.context = None;
            self.editor.chain = None;
            self.editor.merge_first = None;
            self.editor.relax_anim = None;
        }
        let supported = self.editor.symmetry.iter().copied().filter(|op| self.symmetry_available(*op)).collect();
        self.editor.symmetry = supported;
        if self.editor.flip_offer.is_some_and(|op| !self.symmetry_available(op)) {
            self.editor.flip_offer = None;
        }
    }

    fn open_inspector(&mut self, category: InspectorCategory) {
        // The learning controller additionally gates Style while a runner is
        // active: EduView alone cannot distinguish a revealed lesson from editing.
        if (category == InspectorCategory::Analysis && self.editor.edu.counts_hidden)
            || (category == InspectorCategory::Style && self.editor.edu.counts_hidden)
        {
            return;
        }
        self.ui.inspector = category;
        self.ui.set_inspector_open(true);
    }

    /// The Grid, if any.
    pub fn grid(&self) -> Option<&GridSource> {
        self.doc.grid()
    }

    fn ops(&self) -> Vec<SymmetryOp> {
        self.editor.symmetry.iter().copied().collect()
    }

    pub(super) fn announce(&mut self, s: String) {
        self.ui.announcement = (self.ui.announcement.0 + 1, s);
    }

    /// Queues an announcement completed by [`Session::finish_announcement`].
    pub(super) fn announce_with_count(&mut self, s: String) {
        self.ui.pending = Some(s);
    }

    /// Completes a pending announcement with the new Strand count (called after
    /// the derivation of the edit). `validity` is the new Knot's Validity key
    /// (`alternating`, `open`, …); when it differs from the last one,
    /// `a11y-validity` is appended to the same message or spoken alone.
    pub fn finish_announcement(&mut self, strands: usize, validity: Option<&'static str>) {
        self.editor.strand_count = (!self.editor.edu.counts_hidden).then_some(strands);
        let changed = matches!((self.ui.last_validity, validity), (Some(a), Some(b)) if a != b);
        if validity.is_some() {
            self.ui.last_validity = validity;
        }
        let hidden = self.editor.edu.counts_hidden;
        let v = validity.filter(|_| changed && !hidden).map(|v| crate::t!("a11y-validity", validity = v));
        match (self.ui.pending.take(), v) {
            (Some(p), v) => {
                // Before a lesson's reveal the count is not spoken either.
                let count = if hidden { t("edu-count-hidden") } else { crate::t!("status-strands", n = strands) };
                let mut s = p.replace("{strands}", &count);
                if let Some(v) = v {
                    s.push_str("; ");
                    s.push_str(&v);
                }
                self.announce(s);
            }
            (None, Some(v)) => self.announce(v),
            (None, None) => {}
        }
    }

    // ── committing ─────────────────────────────────────────────────────

    pub(super) fn dispatch(&mut self, op: Op, label: Msg, now_ms: f64) -> bool {
        // The shared mutation boundary covers keyboard, inspector and pointer
        // commands (including batches). Style-only commands do not edit the Knot.
        fn edits_knot(op: &Op) -> bool {
            match op {
                Op::SetStyle { .. } => false,
                Op::Batch(ops) => ops.iter().any(edits_knot),
                _ => true,
            }
        }
        if edits_knot(&op) && self.knot_locked() {
            return false;
        }
        // A lesson's locks: every Design change passes here.
        if let Some(id) = self.editor.edu.locks.refuses(&op) {
            let text = t(id);
            self.ui.notice = Some(text.clone());
            self.announce(text);
            return false;
        }
        match self.history.dispatch(&mut self.doc, op, label, None, now_ms) {
            Ok(changed) => {
                if changed {
                    self.after_design_change();
                }
                changed
            }
            Err(e) => {
                self.ui.notice = Some(e.to_string());
                false
            }
        }
    }

    /// Commits a command built outside the editor (an Export-dialog Fix, a
    /// wizard's fit) as one undo entry and announces it with the new Strand
    /// count. Returns true when the Document changed.
    pub fn commit(&mut self, op: Op, label: Msg, now_ms: f64) -> bool {
        let text = label.render();
        let ok = self.dispatch(op, label, now_ms);
        if ok {
            self.announce_with_count(format!("{text}; {{strands}}"));
        }
        ok
    }

    pub(super) fn after_design_change(&mut self) {
        self.editor.strand_count = None;
        self.editor.last_break = None;
        let symmetry = self.editor.symmetry.clone();
        self.normalize_capabilities();
        if self.editor.symmetry != symmetry {
            self.store_symmetry();
        }
        self.editor.what_if = None;
        self.editor.sym_ghost.clear();
        self.ui.notice = None;
        if let Some(g) = self.doc.grid().cloned() {
            self.editor.cursor = clamp_cursor(self.editor.cursor, &g);
            self.editor.selection.pivots.retain(|p| g.is_user_pivot(*p));
            self.editor.selection.cells.retain(|c| g.contains(*c));
        } else if super::sites::uses_sites(self.doc.design()) {
            let src = self.doc.design().source.clone();
            let keep: BTreeSet<Pivot> =
                self.editor.selection.pivots.iter().copied().filter(|p| self.user_pivot(*p)).collect();
            self.editor.selection.pivots = keep;
            self.editor.selection.cells.retain(|c| src.check_cell(*c).is_ok());
        }
        self.editor.context = None;
        self.editor.selection.strands.clear();
        self.editor.hover_strand = None;
        self.editor.located = None;
        self.editor.hit_hover = None;
        let g = super::free::free(self.doc.design());
        let exists = |h: FreeHit| match (h, g) {
            (FreeHit::Vertex(v), Some(g)) => g.vertices.contains_key(&v),
            (FreeHit::Edge(e), Some(g)) => g.edges.contains_key(&e),
            _ => false,
        };
        self.editor.free_focus = self.editor.free_focus.filter(|h| exists(*h));
        self.editor.chain = self.editor.chain.filter(|v| exists(FreeHit::Vertex(*v)));
    }

    /// Writes Breaks (expanded to symmetry orbits) as one undo entry.
    fn write_breaks(&mut self, writes: Vec<(Pivot, Break)>, label: Msg, now_ms: f64) -> bool {
        // A Border's Breaks live in its Unit: no symmetry (the repeats are the symmetry).
        let border = super::borders::is_border(self.doc.design());
        let ops = if border { Vec::new() } else { self.ops() };
        let design = self.doc.design().clone();
        let (all, reversing) = if ops.is_empty() {
            (writes.clone(), false)
        } else {
            let mut probe = design.clone();
            let mut all = Vec::new();
            let mut rev = false;
            for (p, b) in &writes {
                if let Ok(w) = probe.apply_symmetric(&ops, *p, *b) {
                    all.extend(w.written);
                    rev |= w.reversing;
                }
            }
            (all, rev)
        };
        let op = if border {
            let Ok(map) = super::borders::strip_map(&design) else { return false };
            super::borders::strip_breaks_op(&design, &map, &all)
        } else {
            let Ok(op) = Op::set_breaks(&design, all.clone()) else { return false };
            op
        };
        let n_written = match &op {
            Op::SetBreaks(e) => e.len(),
            _ => all.len(),
        };
        let label = if !ops.is_empty() && all.len() > writes.len() {
            let names: Vec<String> = ops.iter().map(|o| sym_name(*o)).collect();
            Msg::new("history-symmetric").arg("n", all.len()).arg("op", names.join(" + "))
        } else {
            label
        };
        let before = self.editor.strand_count;
        let committed = self.dispatch(op, label.clone(), now_ms);
        if committed {
            if let ([(p, b)], Some(count)) = (writes.as_slice(), before)
                && !self.editor.edu.counts_hidden
            {
                self.editor.last_break = Some((*p, *b, count));
            }
            let text = if !ops.is_empty() && all.len() > writes.len() {
                let names: Vec<String> = ops.iter().map(|o| sym_name(*o)).collect();
                tf(
                    "a11y-symmetry",
                    &[
                        ("count", Arg::from(n_written)),
                        ("op", Arg::from(names.join(" + "))),
                        ("strands", Arg::from("{strands}")),
                    ],
                )
            } else if writes.len() == 1 {
                let (p, b) = writes[0];
                let (row, col) = pivot_row_col(p);
                tf(
                    "a11y-pivot",
                    &[
                        ("row", row.into()),
                        ("col", col.into()),
                        ("brk", t(break_id(b)).into()),
                        ("strands", "{strands}".into()),
                    ],
                )
            } else {
                tf("a11y-painted", &[("count", Arg::from(n_written)), ("strands", Arg::from("{strands}"))])
            };
            self.announce_with_count(text);
            if reversing {
                let first_new = ops.iter().copied().find(|o| o.is_reversing() && !self.editor.flip_offered.contains(o));
                if let Some(op) = first_new {
                    self.editor.flip_offered.insert(op);
                    self.editor.flip_offer = Some(op);
                    self.announce(t("a11y-flip-offer"));
                }
            }
        }
        committed
    }

    pub(super) fn commit_gesture(&mut self, g: Gesture, now_ms: f64) -> bool {
        if self.doc.design().source.breaks().is_none() && !super::borders::is_border(self.doc.design()) {
            return false;
        }
        match g {
            Gesture::Cycle { pivot, reverse } => {
                let b = cycle(self.break_of(pivot), reverse);
                self.write_breaks(vec![(pivot, b)], set_break_label(pivot, b), now_ms)
            }
            Gesture::Clear { pivot } => {
                self.write_breaks(vec![(pivot, Break::None)], set_break_label(pivot, Break::None), now_ms)
            }
            Gesture::Paint { pivots, value } => {
                let n = pivots.len();
                let label = if n == 1 {
                    set_break_label(pivots[0], value)
                } else {
                    Msg::new("history-paint-breaks").arg("n", n)
                };
                self.write_breaks(pivots.into_iter().map(|p| (p, value)).collect(), label, now_ms)
            }
            Gesture::Masks { cells, value } => {
                let Ok(op) = Op::set_masks(self.doc.design(), cells, value) else { return false };
                let n = match &op {
                    Op::SetMasks { cells, .. } => cells.len(),
                    _ => 0,
                };
                let label = Msg::new(if value { "history-mask" } else { "history-unmask" }).arg("n", n);
                let ok = self.dispatch(op, label, now_ms);
                if ok {
                    self.announce_with_count(tf("a11y-mask", &[("count", n.into()), ("strands", "{strands}".into())]));
                }
                ok
            }
            Gesture::Flood { cell, on, bounded } => {
                let Ok(op) = Op::flood(self.doc.design(), cell, on, bounded) else { return false };
                let n = match &op {
                    Op::SetMasks { cells, .. } => cells.len(),
                    _ => 0,
                };
                let ok = self.dispatch(op, Msg::new("history-flood").arg("count", n).arg("masked", on), now_ms);
                if ok {
                    self.announce_with_count(tf("a11y-mask", &[("count", n.into()), ("strands", "{strands}".into())]));
                }
                ok
            }
        }
    }

    // ── pointer ────────────────────────────────────────────────────────

    /// Feeds a pointer input through the Grid tool reducer and applies its
    /// effects. `knot` is the current Knot (for the what-if preview), or `None`
    /// while a derivation is pending. Returns true when the Document changed.
    pub fn pointer(&mut self, mut input: Input, frame: Option<&GridFrame>, knot: Option<&Knot>, now_ms: f64) -> bool {
        if self.editor.tool == Tool::MaskFlood
            && self.editor.flood_ignore_breaks
            && let Input::Down { mods, .. } = &mut input
        {
            mods.shift = true;
        }
        if self.editor.relax_anim.is_some() {
            self.finish_relax(now_ms);
        }
        // --- guides & measure ---
        if self.editor.guide_drag.is_some() {
            match input {
                Input::Move { mm, .. } => {
                    self.editor.pointer_mm = Some(mm);
                    self.guide(GuideAction::Move(Some(mm)), frame);
                }
                Input::Up { .. } => self.guide(GuideAction::End, frame),
                Input::Cancel => self.editor.guide_drag = None,
                _ => {}
            }
            return false;
        }
        if self.editor.tool == Tool::Measure && self.measure_input(&input, frame) {
            return false;
        }
        // --- a Border path drawn point by point ---
        if let Some(changed) = self.path_input(&input, now_ms) {
            return changed;
        }
        // --- a Capsule being placed ---
        if let Some(changed) = self.place_input(&input, frame, now_ms) {
            return changed;
        }
        // --- underlay handles, the Knot layer's lock ---
        if self.underlay_input(&input) {
            return false;
        }
        if self.refuse_locked(&input) {
            return false;
        }
        // --- Free graph and sandbox tools ---
        if self.is_free() || self.editor.tool.is_sandbox() {
            return self.click_pointer(input, knot, now_ms);
        }
        // --- Polar and lattice Sources ---
        if super::sites::uses_sites(self.doc.design()) {
            return self.site_pointer(input, knot, now_ms);
        }
        let (Some(frame), Some(grid)) = (frame, self.doc.grid().cloned()) else { return false };
        if let Input::Down { .. } = input
            && self.editor.space_held
        {
            self.editor.space_panned = true;
        }
        let ctx = Ctx {
            tool: self.editor.tool,
            grid: &grid,
            frame,
            px_per_mm: self.editor.viewport.scale(),
            space_held: self.editor.space_held,
            hover_kind: self.editor.hover_kind,
        };
        match input {
            Input::Move { mm, .. } | Input::Down { mm, .. } => self.editor.pointer_mm = Some(mm),
            Input::Leave => self.editor.pointer_mm = None,
            _ => {}
        }
        let (next, effects) = reduce(&self.editor.grid_tool, &input, &ctx);
        self.editor.grid_tool = next;
        let frame = *frame;
        self.apply_effects(effects, knot, now_ms, &|s, rect, add, subtract| {
            s.select_rect(&grid, &frame, rect, add, subtract)
        })
    }

    /// The overlay and pointer reducer must agree about when the Pivots
    /// can be drawn. Keep room for partially visible rows at the edges.
    pub fn break_zoom(&self) -> Option<f64> {
        if self.editor.tool != Tool::Break || self.doc.grid().is_none() {
            return None;
        }
        let vp = self.editor.viewport;
        let frame = self.editor.frame?;
        let pitch = frame.cell_mm * super::geometry::PX_PER_MM;
        // Two marks per cell, allowing for partial cells at both edges.
        // A large viewport alone must not disable editing of a small Grid.
        let editable = |px: f64| {
            let cols = (vp.size_px.x / px + 2.0).min(f64::from(frame.cols));
            let rows = (vp.size_px.y / px + 2.0).min(f64::from(frame.rows));
            px >= super::geometry::PIVOT_MIN_PX && 2.0 * cols * rows <= super::geometry::PIVOT_LIMIT as f64
        };
        if editable(pitch * vp.zoom) {
            return None;
        }
        let mut zoom = (36.0 / pitch).max(vp.zoom);
        while zoom < super::geometry::ZOOM_MAX && !editable(pitch * zoom) {
            zoom *= 1.25;
        }
        Some(zoom.min(super::geometry::ZOOM_MAX))
    }

    /// Applies the effects of a pointer reducer (Grid or sites); `select`
    /// performs a marquee selection.
    pub(super) fn apply_effects(
        &mut self,
        effects: Vec<Effect>,
        knot: Option<&Knot>,
        now_ms: f64,
        select: &dyn Fn(&mut Session, RectMm, bool, bool),
    ) -> bool {
        let mut changed = false;
        for e in effects {
            match e {
                Effect::SetHover(p) => {
                    let h = p.map_or(Hover::None, Hover::Pivot);
                    if h != self.editor.hover {
                        self.editor.hover = h;
                        self.refresh_hover(knot);
                    }
                }
                Effect::HoverCell(c) => self.editor.hover = c.map_or(Hover::None, Hover::Cell),
                Effect::Ghost(g) => self.editor.ghost = g,
                Effect::MarqueeRect(r) => self.editor.marquee = r,
                Effect::Commit(Gesture::Cycle { .. } | Gesture::Clear { .. } | Gesture::Paint { .. })
                    if self.break_zoom().is_some() =>
                {
                    self.announce(t("zoom-to-edit"));
                }
                Effect::Commit(g) => changed |= self.commit_gesture(g, now_ms),
                Effect::SelectRect { rect, add, subtract } => {
                    // A click (not a drag) on a Strand selects the Strand.
                    let s = self.editor.viewport.scale();
                    if rect.width() * s < 4.0 && rect.height() * s < 4.0 && self.editor.hover_strand.is_some() {
                        self.select_strand(self.editor.hover_strand, add);
                    } else {
                        select(self, rect, add, subtract);
                    }
                }
                Effect::Pan { dx, dy } => {
                    self.editor.navigated = true;
                    self.editor.viewport.pan_px(dx, dy);
                    self.clamp_view();
                }
                Effect::Dragging(d) => self.editor.dragging = d,
            }
        }
        changed
    }

    // ── guides & measure ───────────────────────────────────────

    /// The snap tolerance in mm (8 px at the current zoom), 0 when off.
    fn snap_mm(&self) -> f64 {
        if self.editor.prefs.snap { super::guides::SNAP_PX / self.editor.viewport.scale() } else { 0.0 }
    }

    fn store_guides(&mut self) {
        let guides = self.editor.guides.clone();
        super::guides::write(&mut self.doc.document, &guides);
    }

    /// A guide gesture. Guides are editor state: no undo entry.
    pub fn guide(&mut self, a: GuideAction, frame: Option<&GridFrame>) {
        match a {
            GuideAction::Start { .. } if self.editor.layers.locked(super::layers::LayerId::Guides) => {
                let msg = t("layer-locked-guides");
                self.ui.notice = Some(msg.clone());
                self.announce(msg);
            }
            GuideAction::Start { axis, index } => {
                let index = index.filter(|i| *i < self.editor.guides.len());
                let at = index.map(|i| self.editor.guides[i].mm);
                self.editor.guide_drag = Some(GuideDrag { axis, index, at, snap: None });
            }
            GuideAction::Move(mm) => {
                let tol = self.snap_mm();
                if let Some(d) = self.editor.guide_drag.as_mut() {
                    match mm {
                        Some(mm) => {
                            let (at, snap) = super::guides::guide_at(d.axis, mm, frame, tol);
                            d.at = Some(at);
                            d.snap = snap;
                        }
                        None => {
                            d.at = None;
                            d.snap = None;
                        }
                    }
                }
            }
            GuideAction::End => {
                let Some(d) = self.editor.guide_drag.take() else { return };
                match (d.index, d.at) {
                    (Some(i), Some(at)) => self.editor.guides[i].mm = at,
                    (Some(i), None) => {
                        self.editor.guides.remove(i);
                        self.announce(t("a11y-guide-removed"));
                    }
                    (None, Some(at)) => {
                        self.editor.guides.push(Guide { axis: d.axis, mm: at });
                        let pos = super::guides::length_text(at, crate::i18n::length_unit(), crate::i18n::num_locale());
                        self.announce(tf("a11y-guide-added", &[("pos", pos.into())]));
                    }
                    (None, None) => {}
                }
                self.store_guides();
            }
            GuideAction::Remove(i) => {
                if i < self.editor.guides.len() {
                    self.editor.guides.remove(i);
                    self.store_guides();
                    self.announce(t("a11y-guide-removed"));
                }
            }
            GuideAction::Clear => {
                self.editor.guides.clear();
                self.editor.guide_drag = None;
                self.store_guides();
            }
            GuideAction::Add(g) => {
                if g.mm.is_finite() {
                    self.editor.guides.push(g);
                    self.store_guides();
                }
            }
        }
    }

    /// The measure tool's pointer handling; true when the input was used
    /// (pans with the middle button or Space still go to the reducer).
    fn measure_input(&mut self, input: &Input, frame: Option<&GridFrame>) -> bool {
        let tol = self.snap_mm();
        let snap = |mm: P2| match frame {
            Some(f) if tol > 0.0 => super::guides::snap_point(mm, f, tol),
            _ => (mm, None),
        };
        match *input {
            Input::Down { mm, button: super::grid_tool::Button::Primary, .. } if !self.editor.space_held => {
                if self.editor.grid_tool != GridTool::Idle {
                    return false;
                }
                let (p, k) = snap(mm);
                self.editor.pointer_mm = Some(mm);
                self.editor.measure = Some(Measurement { from: p, to: p, active: true, snaps: (k, k) });
                true
            }
            Input::Move { mm, .. } => {
                self.editor.pointer_mm = Some(mm);
                match self.editor.measure.as_mut() {
                    Some(m) if m.active => {
                        let (p, k) = snap(mm);
                        m.to = p;
                        m.snaps.1 = k;
                        true
                    }
                    _ => self.editor.grid_tool == GridTool::Idle,
                }
            }
            Input::Up { .. } => match self.editor.measure.as_mut() {
                Some(m) if m.active => {
                    m.active = false;
                    let m = *m;
                    if m.length_mm() > 1e-9 {
                        self.announce(super::guides::measure_label(
                            &m,
                            crate::i18n::length_unit(),
                            crate::i18n::num_locale(),
                        ));
                    } else {
                        self.editor.measure = None;
                    }
                    true
                }
                _ => false,
            },
            Input::Leave => {
                self.editor.pointer_mm = None;
                false
            }
            _ => false,
        }
    }

    fn select_rect(&mut self, grid: &GridSource, frame: &GridFrame, rect: RectMm, add: bool, subtract: bool) {
        let pivots: BTreeSet<Pivot> = grid.user_pivots().filter(|p| rect.contains(frame.pivot_mm(*p))).collect();
        let cells: BTreeSet<Cell> = (0..grid.cell_rows())
            .flat_map(|r| (0..grid.cols).map(move |c| Cell::new(c, r)))
            .filter(|c| {
                let (x, y) = c.centre();
                rect.contains(frame.at(x, y))
            })
            .collect();
        let sel = &mut self.editor.selection;
        if subtract {
            sel.pivots.retain(|p| !pivots.contains(p));
            sel.cells.retain(|c| !cells.contains(c));
        } else if add {
            sel.pivots.extend(pivots);
            sel.cells.extend(cells);
        } else {
            sel.pivots = pivots;
            sel.cells = cells;
        }
    }

    /// Recomputes symmetry ghosts and the what-if prediction for the hovered Pivot.
    pub fn refresh_hover(&mut self, knot: Option<&Knot>) {
        self.editor.sym_ghost.clear();
        self.editor.what_if = None;
        let (p, keyboard) = match self.editor.hover {
            Hover::Pivot(p) => (p, false),
            Hover::None
                if self.editor.cursor_visible
                    && self.doc.grid().is_some()
                    && self.editor.selection.pivots.is_empty()
                    && self.user_pivot(self.editor.cursor.pivot) =>
            {
                (self.editor.cursor.pivot, true)
            }
            _ => return,
        };
        if self.doc.design().source.breaks().is_none() {
            return;
        }
        let next = cycle(self.doc.design().source.break_at(p), false);
        let ops = self.ops();
        let mut orbit: Vec<(Pivot, Break)> = vec![(p, next)];
        if !ops.is_empty() {
            let mut probe = self.doc.design().clone();
            if let Ok(w) = probe.apply_symmetric(&ops, p, next) {
                orbit = w.written.clone();
                self.editor.sym_ghost = w.written.into_iter().filter(|(q, _)| *q != p).collect();
            }
        }
        // Re-deriving a completed touch edit must not recreate a hover forecast.
        if (!keyboard && self.editor.hover_kind == PointerKind::Touch)
            || !self.editor.prefs.what_if
            || self.editor.tool != Tool::Break
            || self.editor.edu.no_what_if()
        {
            return;
        }
        let Some(knot) = knot else { return };
        let n = knot.strands().len();
        let pivots = pivot_count(&self.doc);
        if orbit.len() == 1 {
            let simple =
                knot.validity().is_closed() && knot.validity().is_alternating() && self.doc.design().flips.is_empty();
            if pivots > 3600 && !simple {
                return;
            }
            if let Ok(e) = self.doc.design().toggle_break(knot, p, next) {
                if pivots > 3600 && !e.exact {
                    return;
                }
                let mut affected = Vec::new();
                if let Some((StrandId(a), StrandId(b))) = e.merged {
                    affected.extend([a, b]);
                }
                if let Some(StrandId(s)) = e.split {
                    affected.push(s);
                }
                let after = (n as i64 + i64::from(e.delta)).max(0) as usize;
                self.editor.what_if =
                    Some(WhatIf { pivot: p, to: next, strands_after: after, delta: i64::from(e.delta), affected });
            }
        } else if pivots <= super::derive::FAST_PATH_PIVOTS {
            let mut probe = self.doc.design().clone();
            if probe.apply_symmetric(&ops, p, next).is_ok()
                && let Ok(k) = probe.weave()
            {
                let after = k.strands().len();
                self.editor.what_if = Some(WhatIf {
                    pivot: p,
                    to: next,
                    strands_after: after,
                    delta: after as i64 - n as i64,
                    affected: Vec::new(),
                });
            }
        }
    }

    // ── keyboard ───────────────────────────────────────────────────────

    /// Handles a key press on the canvas. Returns true when the key was used
    /// (the UI then prevents the default action).
    pub fn key(&mut self, key: KeyName, mods: Mods, knot: Option<&Knot>, now_ms: f64) -> bool {
        use KeyName as K;
        if mods.ctrl {
            let action = match key {
                K::Char('z') if mods.shift => Action::Redo,
                K::Char('z') => Action::Undo,
                K::Char('y') => Action::Redo,
                K::Char('=') | K::Char('+') => Action::ZoomIn,
                K::Char('-') => Action::ZoomOut,
                K::Char('0') => Action::ZoomFit,
                K::Char('1') => Action::Zoom100,
                K::Char('a') => Action::SelectAll,
                K::Char('c') => Action::Clipboard(ClipAction::Copy),
                K::Char('x') => Action::Clipboard(ClipAction::Cut),
                K::Char('v') => Action::Clipboard(ClipAction::RequestPaste(PasteAt::Pointer)),
                // --- document & sharing ---
                K::Char('n') => Action::Doc(super::lifecycle::DocAction::New),
                K::Char('o') => Action::Doc(super::lifecycle::DocAction::Open),
                K::Char('s') if mods.shift => Action::Doc(super::lifecycle::DocAction::SaveAs),
                K::Char('s') => Action::Doc(super::lifecycle::DocAction::Save),
                K::Char('l') if mods.shift => Action::Doc(super::lifecycle::DocAction::Share),
                K::Nav(Dir::Home) => {
                    self.move_cursor(Dir::First, knot);
                    return true;
                }
                _ => return false,
            };
            self.act(action, knot, now_ms);
            return true;
        }
        if self.editor.relax_anim.is_some() {
            self.finish_relax(now_ms);
        }
        // --- a Border path being drawn ---
        if let Some(used) = self.path_key(key, now_ms) {
            return used;
        }
        if let Some(used) = self.place_key(key, now_ms) {
            return used;
        }
        // --- Free graph and sandbox keys ---
        if let Some(used) = self.free_key(key, mods, knot, now_ms) {
            return used;
        }
        match key {
            K::Nav(d) => {
                self.move_cursor(d, knot);
                true
            }
            K::Space => {
                if !self.editor.space_held {
                    self.editor.space_held = true;
                    self.editor.space_panned = false;
                }
                true
            }
            K::Enter => {
                self.cycle_at_cursor(mods.shift, now_ms);
                true
            }
            K::Escape => {
                if self.editor.grid_tool != GridTool::Idle {
                    self.editor.grid_tool = GridTool::Idle;
                    self.editor.ghost.clear();
                    self.editor.marquee = None;
                    self.editor.dragging = false;
                }
                self.editor.measure = None;
                self.editor.guide_drag = None;
                self.editor.selection = Selection::default();
                self.editor.tool = Tool::Break;
                self.editor.context = None;
                self.editor.underlay_edit = false;
                true
            }
            K::Delete | K::Backspace | K::Char('n') => {
                self.set_at_cursor(Break::None, now_ms);
                true
            }
            K::Char('h') if mods.shift => {
                self.act(Action::ToggleSymmetry(SymmetryOp::MirrorH), knot, now_ms);
                true
            }
            K::Char('v') if mods.shift => {
                self.act(Action::ToggleSymmetry(SymmetryOp::MirrorV), knot, now_ms);
                true
            }
            K::Char('h') => {
                self.set_at_cursor(Break::Horizontal, now_ms);
                true
            }
            K::Char('v') => {
                self.set_at_cursor(Break::Vertical, now_ms);
                true
            }
            K::Char('x') => {
                self.toggle_mask_at_cursor(mods.shift, now_ms);
                true
            }
            K::Char(c) => {
                let action = match c {
                    'b' => Action::SetTool(Tool::Break),
                    'm' => Action::SetTool(Tool::MaskPaint),
                    's' => Action::SetTool(Tool::Select),
                    'p' => Action::SetTool(Tool::Pan),
                    '1' => Action::SetView(ViewChoice::Finished),
                    '2' => Action::SetView(ViewChoice::Skeleton),
                    '3' => Action::SetView(ViewChoice::Construction),
                    '4' => Action::SetView(ViewChoice::XRay),
                    'r' => Action::ToggleRulers,
                    'g' => Action::ToggleGridOverlay,
                    'f' => Action::GlobalFlip,
                    _ => return false,
                };
                self.act(action, knot, now_ms);
                true
            }
        }
    }

    /// Key release: Space cycles at the cursor unless it was used to pan.
    pub fn key_up(&mut self, key: KeyName, mods: Mods, now_ms: f64) -> bool {
        if key == KeyName::Space && self.editor.space_held {
            self.editor.space_held = false;
            if !self.editor.space_panned {
                if self.is_free() {
                    self.free_enter(mods.shift, None, now_ms);
                } else {
                    self.cycle_at_cursor(mods.shift, now_ms);
                }
            }
            self.editor.space_panned = false;
            return true;
        }
        false
    }

    fn move_cursor(&mut self, d: Dir, knot: Option<&Knot>) {
        if super::sites::uses_sites(self.doc.design()) {
            self.move_site_cursor(d);
            return;
        }
        let Some(g) = self.doc.grid() else { return };
        self.editor.cursor_visible = true;
        match move_cursor(self.editor.cursor, d, g) {
            Ok(c) => {
                self.editor.cursor = c;
                let (row, col) = pivot_row_col(c.pivot);
                let b = g.break_at(c.pivot);
                self.editor.hover = Hover::None;
                self.refresh_hover(knot);
                let mut message =
                    tf("a11y-cursor", &[("row", row.into()), ("col", col.into()), ("brk", t(break_id(b)).into())]);
                if let Some(w) = &self.editor.what_if {
                    message.push_str("; ");
                    message.push_str(&crate::t!(
                        "status-whatif",
                        strands = crate::t!("status-strands", n = w.strands_after)
                    ));
                }
                self.announce(message);
                self.ensure_cursor_visible();
            }
            Err(_) => self.announce(t("a11y-edge")),
        }
    }

    /// Scrolls the viewport so the cursor is visible with a 2-cell margin.
    fn ensure_cursor_visible(&mut self) {
        let Some((at, cell)) = self.cursor_mm() else { return };
        let m = 2.0 * cell;
        let vb = self.editor.viewport.view_box();
        let c = &mut self.editor.viewport.centre;
        if at.x - m < vb.x0 {
            c.x -= vb.x0 - (at.x - m);
        } else if at.x + m > vb.x1 {
            c.x += at.x + m - vb.x1;
        }
        if at.y - m < vb.y0 {
            c.y -= vb.y0 - (at.y - m);
        } else if at.y + m > vb.y1 {
            c.y += at.y + m - vb.y1;
        }
    }

    fn targets(&self) -> Vec<Pivot> {
        if self.editor.selection.pivots.is_empty() {
            vec![self.editor.cursor.pivot]
        } else {
            self.editor.selection.pivots.iter().copied().collect()
        }
    }

    fn cycle_at_cursor(&mut self, reverse: bool, now_ms: f64) {
        if self.knot_locked() {
            return;
        }
        self.editor.cursor_visible = true;
        let writes: Vec<(Pivot, Break)> = self
            .targets()
            .into_iter()
            .filter(|p| self.user_pivot(*p))
            .map(|p| (p, cycle(self.break_of(p), reverse)))
            .collect();
        self.write_target_breaks(writes, now_ms);
    }

    fn set_at_cursor(&mut self, b: Break, now_ms: f64) {
        if self.knot_locked() {
            return;
        }
        self.editor.cursor_visible = true;
        let writes: Vec<(Pivot, Break)> =
            self.targets().into_iter().filter(|p| self.user_pivot(*p)).map(|p| (p, b)).collect();
        self.write_target_breaks(writes, now_ms);
    }

    fn write_target_breaks(&mut self, writes: Vec<(Pivot, Break)>, now_ms: f64) {
        match writes.as_slice() {
            [] => {}
            [(p, b)] => {
                let label = set_break_label(*p, *b);
                self.write_breaks(writes, label, now_ms);
            }
            _ => {
                let label = Msg::new("history-set-breaks").arg("n", writes.len());
                self.write_breaks(writes, label, now_ms);
            }
        }
    }

    fn toggle_mask_at_cursor(&mut self, before: bool, now_ms: f64) {
        if self.knot_locked() {
            return;
        }
        self.editor.cursor_visible = true;
        if super::sites::uses_sites(self.doc.design()) {
            self.toggle_site_mask_at_cursor(now_ms);
            return;
        }
        let Some(g) = self.doc.grid().cloned() else { return };
        let cells: Vec<Cell> = if !self.editor.selection.cells.is_empty() {
            self.editor.selection.cells.iter().copied().collect()
        } else {
            let p = self.editor.cursor.pivot;
            let (col, row) = if p.joins_horizontal_neighbours() {
                let col = p.x / 2 - i32::from(before);
                (col, (p.y - 1) / 2)
            } else {
                let row = p.y / 2 - i32::from(before);
                ((p.x - 1) / 2, row)
            };
            if col < 0 || row < 0 {
                return;
            }
            vec![Cell::new(col as u32, row as u32)]
        };
        let cells: Vec<Cell> = cells.into_iter().filter(|c| g.contains(*c)).collect();
        let Some(first) = cells.first() else { return };
        let on = !g.masks.contains(first);
        self.commit_gesture(Gesture::Masks { cells, value: on }, now_ms);
    }

    // ── actions ────────────────────────────────────────────────────────

    /// Performs an action. `knot` is the current Knot when up to date (Join and
    /// the what-if preview need it).
    pub fn act(&mut self, action: Action, knot: Option<&Knot>, now_ms: f64) -> bool {
        let navigation = matches!(action, Action::OpenInspector(_) | Action::CloseInspector | Action::ShellWidth(_));
        if self.editor.relax_anim.is_some() && action != Action::Free(FreeAction::RelaxFrame) && !navigation {
            self.finish_relax(now_ms);
        }
        let design = self.doc.design().clone();
        match action {
            Action::FloodIgnoreBreaks(value) => self.editor.flood_ignore_breaks = value,
            Action::SelectionBreak(value) => {
                if self.editor.tool == Tool::Select && !self.editor.selection.pivots.is_empty() {
                    let rev = self.doc.design_rev;
                    self.set_at_cursor(value, now_ms);
                    return self.doc.design_rev != rev;
                }
            }
            Action::SetTool(tool) => {
                self.normalize_capabilities();
                if !self.tool_available(tool) {
                    return false;
                }
                self.editor.site_tool = super::sites::SiteTool::Idle;
                self.editor.context = None;
                if self.editor.tool != tool {
                    self.editor.flood_ignore_breaks = false;
                    let name = t(tool.label_id());
                    self.announce(crate::t!("a11y-tool", tool = name));
                }
                if tool != Tool::Measure {
                    self.editor.measure = None;
                }
                if tool != Tool::EdgeChain {
                    self.editor.chain = None;
                }
                self.editor.tool = tool;
                self.editor.grid_tool = GridTool::Idle;
                self.cancel_click_tool();
                self.editor.hover = Hover::None;
                self.editor.hit_hover = None;
                self.editor.what_if = None;
                self.editor.sym_ghost.clear();
                self.editor.ghost.clear();
                self.editor.marquee = None;
                if tool != Tool::Cut {
                    self.editor.merge_first = None;
                }
            }
            Action::ToggleSymmetry(op) => {
                let on = if self.editor.symmetry.remove(&op) {
                    false
                } else {
                    if !self.symmetry_available(op) {
                        return false;
                    }
                    self.editor.symmetry.insert(op);
                    true
                };
                self.announce(tf(
                    if on { "a11y-symmetry-on" } else { "a11y-symmetry-off" },
                    &[("op", sym_name(op).into())],
                ));
                self.refresh_hover(knot);
                self.store_symmetry();
            }
            Action::SetView(v) => {
                // The View only: its options stay (options via
                // `Appearance`); recorded in the Document's View settings.
                return self.appearance(super::appearance::AppearanceAction::View(v.kind), now_ms);
            }
            Action::ZoomIn => {
                self.editor.navigated = true;
                self.editor.viewport.step_zoom(1);
                self.announce_zoom();
            }
            Action::ZoomOut => {
                self.editor.navigated = true;
                self.editor.viewport.step_zoom(-1);
                self.announce_zoom();
            }
            Action::ZoomFit => {
                self.editor.fitted = false;
                self.editor.navigated = false;
            }
            Action::Zoom100 => {
                self.editor.navigated = true;
                let s = self.editor.viewport.size_px;
                self.editor.viewport.zoom_about(P2::new(s.x / 2.0, s.y / 2.0), 1.0);
            }
            Action::ZoomAbout(px, z) => {
                self.editor.navigated = true;
                self.editor.viewport.zoom_about(px, z);
                self.clamp_view();
            }
            Action::PanBy(dx, dy) => {
                self.editor.navigated = true;
                self.editor.viewport.pan_px(dx, dy);
                self.clamp_view();
            }
            Action::Undo | Action::Redo => {
                self.cancel_click_tool();
                let undo = action == Action::Undo;
                let r = if undo { self.history.undo(&mut self.doc) } else { self.history.redo(&mut self.doc) };
                match r {
                    Ok(Some(label)) => {
                        self.after_design_change();
                        let id = if undo { "a11y-undo" } else { "a11y-redo" };
                        // Join's label carries counts independently of the deferred
                        // {strands} count masked by finish_announcement.
                        let label = if self.editor.edu.counts_hidden && label.id == "history-join" {
                            t("ui-join")
                        } else {
                            label.render()
                        };
                        self.announce_with_count(tf(id, &[("label", label.into()), ("strands", "{strands}".into())]));
                        return true;
                    }
                    Ok(None) => return false,
                    Err(e) => self.ui.notice = Some(e.to_string()),
                }
            }
            Action::Jump(i) => {
                self.cancel_click_tool();
                if let Err(e) = self.history.jump(&mut self.doc, i) {
                    self.ui.notice = Some(e.to_string());
                }
                self.after_design_change();
                return true;
            }
            Action::GlobalFlip | Action::AcceptFlipOffer => {
                self.editor.flip_offer = None;
                let after = if action == Action::AcceptFlipOffer { true } else { !design.global_flip };
                let label = Msg::new(if after { "history-global-flip-on" } else { "history-global-flip-off" });
                return self.dispatch(Op::global_flip(&design, after), label, now_ms);
            }
            Action::DismissFlipOffer => self.editor.flip_offer = None,
            Action::Join => return self.join(knot, now_ms),
            Action::SetJoinSymmetric(b) => self.editor.join_symmetric = b,
            Action::Resize(cols, rows) => {
                let anchor = self.editor.resize_anchor;
                let cols = cols.clamp(1, 200);
                let rows = rows.clamp(1, 200);
                let Ok(op) = Op::resize(&design, cols, Half::int(rows), anchor) else { return false };
                let ok = self.dispatch(op, Msg::new("history-resize").arg("cols", cols).arg("rows", rows), now_ms);
                if ok {
                    if !self.is_square() {
                        self.editor.symmetry.remove(&SymmetryOp::Rot4);
                    }
                    self.announce_with_count(tf(
                        "a11y-resized",
                        &[("cols", cols.into()), ("rows", rows.into()), ("strands", "{strands}".into())],
                    ));
                }
                return ok;
            }
            Action::SetAnchor(a) => self.editor.resize_anchor = a,
            Action::BorderClosed => return self.set_border(&design, Border::Closed, now_ms),
            Action::BorderOpen => return self.set_border(&design, Border::Open { sides: SideSet::ALL }, now_ms),
            Action::ToggleBorderSide(side) => {
                let mut sides = design.as_grid().map_or(SideSet::NONE, |g| g.border.open_sides());
                if sides.contains(side) {
                    sides = SideSet(sides.0 & !SideSet::of(&[side]).0);
                } else {
                    sides.insert(side);
                }
                let b = if sides.is_empty() { Border::Closed } else { Border::Open { sides } };
                return self.set_border(&design, b, now_ms);
            }
            Action::ClearBreaks if super::borders::is_border(&design) => {
                let ops: Vec<Op> = [super::borders::UnitPart::Unit, super::borders::UnitPart::Corner]
                    .into_iter()
                    .filter_map(|part| super::borders::clear_unit_op(&design, part))
                    .collect();
                return !ops.is_empty() && self.dispatch(Op::Batch(ops), Msg::new("history-clear-breaks"), now_ms);
            }
            Action::ClearBreaks => {
                let Some(b) = design.source.breaks() else { return false };
                let writes: Vec<(Pivot, Break)> = b.keys().map(|p| (*p, Break::None)).collect();
                let Ok(op) = Op::set_breaks(&design, writes) else { return false };
                return self.dispatch(op, Msg::new("history-clear-breaks"), now_ms);
            }
            Action::ClearMasks => {
                let Some(m) = super::ops::source_masks(&design) else { return false };
                let Ok(op) = Op::set_masks(&design, m.iter().copied(), false) else { return false };
                return self.dispatch(op, Msg::new("history-clear-masks"), now_ms);
            }
            Action::SelectAll => {
                if let Some(m) = self.editor.sites.as_deref().and_then(|s| s.strip.as_ref()) {
                    self.editor.selection.pivots = m.keys().copied().collect();
                } else if design.source.breaks().is_some() {
                    self.editor.selection.pivots = design.source.user_pivots().into_iter().collect();
                }
            }
            Action::ClearSelection => self.editor.selection = Selection::default(),
            Action::ToggleRulers => self.editor.prefs.rulers = !self.editor.prefs.rulers,
            Action::ToggleGridOverlay => self.editor.prefs.grid_overlay = !self.editor.prefs.grid_overlay,
            Action::ToggleWhatIf => {
                // Forced off while a lesson hides the counts.
                if self.editor.edu.no_what_if() {
                    return false;
                }
                self.editor.prefs.what_if = !self.editor.prefs.what_if;
                self.refresh_hover(knot);
            }
            Action::Guide(a) => {
                let frame = self.editor.frame;
                self.guide(a, frame.as_ref());
            }
            Action::ToggleDimensions => self.editor.prefs.dimensions = !self.editor.prefs.dimensions,
            Action::ToggleSnap => self.editor.prefs.snap = !self.editor.prefs.snap,
            Action::ClearMeasure => self.editor.measure = None,
            Action::OpenInspector(category) => self.open_inspector(category),
            Action::CloseInspector => self.ui.set_inspector_open(false),
            Action::CanvasFocus(f) => {
                self.editor.cursor_visible = f;
                if !f && self.editor.hover == Hover::None {
                    self.editor.what_if = None;
                    self.editor.sym_ghost.clear();
                }
            }
            Action::CanvasSize(w, h) => {
                let size = P2::new(w.max(1.0), h.max(1.0));
                if size != self.editor.viewport.size_px && !self.editor.navigated {
                    self.editor.fitted = false;
                }
                self.editor.viewport.size_px = size;
            }
            Action::HoverStrand(s) => self.editor.hover_strand = s,
            // --- appearance & output ---
            Action::Appearance(a) => return self.appearance(a, now_ms),
            // --- document & sharing ---
            Action::Doc(request) => self.ui.doc_request = Some(request),
            // --- Free graph, sandbox, playback ---
            Action::Free(a) => return self.free_action(a, knot, now_ms),
            Action::SetSandbox(on) => {
                if !on {
                    self.cancel_click_tool();
                    self.editor.merge_first = None;
                }
                self.set_sandbox(on);
                self.normalize_capabilities();
            }
            Action::Fix(f) => return self.fix(f, knot, now_ms),
            Action::Locate(l) => self.locate(l, knot),
            Action::Playback(a) => self.playback(a),
            Action::SetReducedMotion(r) => self.ui.reduced_motion = r,
            Action::LongPress(id) => return self.long_press(id, knot, now_ms),
            Action::Clipboard(a) => return self.clipboard(a, now_ms),
            Action::Underlay(a) => self.underlay_action(a),
            Action::Layer(a) => self.layer_action(a),
            Action::Override(a) => return self.override_action(a, knot, now_ms),
            Action::SelectStrand(s, add) => self.select_strand(s, add),
            Action::CloseContext => self.editor.context = None,
            Action::ResizeSource(a, b) => {
                let op = match super::new_source::resize_op(&design, a, b) {
                    Ok(op) => op,
                    Err(e) => {
                        let msg = t(e.message_id());
                        self.ui.notice = Some(msg.clone());
                        self.announce(msg);
                        return false;
                    }
                };
                let label = Msg::new("history-resize-source").arg("a", a).arg("b", crate::i18n::num(b.to_f64(), 1));
                let ok = self.commit(op, label, now_ms);
                if ok && !self.is_square() {
                    self.editor.symmetry.remove(&SymmetryOp::Rot4);
                }
                return ok;
            }
            Action::SetCutKind(k) => {
                self.editor.cut_kind = k;
                self.editor.merge_first = None;
            }
            Action::SetZoomorphGlyph(g) => self.editor.zoomorph_glyph = g,
            Action::ContextAtCursor => {
                if let Some((mm, _)) = self.cursor_mm() {
                    let px = self.editor.viewport.mm_to_px(mm);
                    let pivot = Some(self.editor.cursor.pivot).filter(|p| self.user_pivot(*p));
                    self.editor.context = Some(ContextMenu { px, mm, strand: None, pivot });
                }
            }
            Action::SetBreakAt(p, b) => {
                self.editor.context = None;
                if self.knot_locked() || !self.user_pivot(p) {
                    return false;
                }
                return self.write_breaks(vec![(p, b)], set_break_label(p, b), now_ms);
            }
            Action::ShellWidth(w) => {
                if !w.is_finite() || w <= 0.0 {
                    return false;
                }
                self.ui.phone = w < 640.0;
                self.ui.narrow = w < 1024.0;
            }
            Action::SetPolarRot(k) => {
                if k.is_some_and(|k| !self.symmetry_available(SymmetryOp::PolarRot(k))) {
                    return false;
                }
                self.editor.symmetry.retain(|o| !matches!(o, SymmetryOp::PolarRot(_)));
                if let Some(k) = k {
                    self.editor.symmetry.insert(SymmetryOp::PolarRot(k));
                }
                let name = k.map_or_else(|| t("sym-polar-rot-off"), |k| crate::t!("sym-polar-rot", k = k));
                self.announce(name);
                self.refresh_hover(knot);
                self.store_symmetry();
            }
            Action::Border(a) => return self.border_action(a, now_ms),
            Action::Capsule(a) => return self.capsule_action(a, now_ms),
            Action::Present(p) => self.present(*p),
        }
        false
    }

    pub(super) fn clamp_view(&mut self) {
        if let Some(b) = self.editor.bounds {
            self.editor.viewport.clamp_to(b);
        }
    }

    fn announce_zoom(&mut self) {
        let pct = self.editor.viewport.percent();
        self.announce(tf("a11y-zoom", &[("pct", pct.into())]));
    }

    /// True for a square Grid or square tilted/wrapped lattice (Rot 4 applies).
    pub fn is_square(&self) -> bool {
        match &self.doc.design().source {
            knotwork_core::Source::Grid(g) => g.rows.is_integer() && g.cols == g.cell_rows(),
            knotwork_core::Source::Lattice(l) => {
                matches!(l.extent, knotwork_core::LatticeExtent::Rect { cols, rows } if cols == rows)
                    && !l.has_relative_breaks()
            }
            _ => false,
        }
    }

    fn set_border(&mut self, design: &Design, b: Border, now_ms: f64) -> bool {
        let Ok(op) = Op::border(design, b) else { return false };
        let name = t(if b == Border::Closed { "ui-border-closed" } else { "ui-border-open" });
        self.dispatch(op, Msg::new("history-border").arg("border", name), now_ms)
    }

    fn join(&mut self, knot: Option<&Knot>, now_ms: f64) -> bool {
        let Some(knot) = knot else { return false };
        let design = self.doc.design().clone();
        let Some(g) = design.as_grid() else { return false };
        let policy = if self.editor.join_symmetric {
            JoinPolicy::Symmetric { ops: self.ops(), passes: 4 }
        } else {
            JoinPolicy::Minimal
        };
        let mut probe = design.clone();
        let mut rng = ChaCha8Rng::seed_from_u64(self.seed);
        self.seed = self.seed.wrapping_add(1);
        let outcome = match join_strands(&mut probe, knot, &policy, &mut rng) {
            Ok(o) => o,
            Err(e) => {
                self.ui.notice = Some(e.to_string());
                return false;
            }
        };
        let after = probe.as_grid().map(|g| g.breaks.clone()).unwrap_or_default();
        let mut pivots: BTreeSet<Pivot> = g.breaks.keys().copied().collect();
        pivots.extend(after.keys().copied());
        let writes: Vec<(Pivot, Break)> =
            pivots.into_iter().map(|p| (p, after.get(&p).copied().unwrap_or_default())).collect();
        let Ok(op) = Op::set_breaks(&design, writes) else { return false };
        let label = Msg::new("history-join").arg("before", outcome.before).arg("after", outcome.after);
        let ok = self.dispatch(op, label, now_ms);
        if ok {
            self.announce(if self.editor.edu.counts_hidden {
                t("ui-join")
            } else {
                tf("a11y-join", &[("before", outcome.before.into()), ("after", outcome.after.into())])
            });
        }
        ok
    }

    /// Fits the viewport to `bounds` once (after the first derivation and on
    /// Fit / Resize).
    pub fn ensure_fit(&mut self, bounds: RectMm) {
        if !self.editor.fitted && self.editor.viewport.size_px.x > 1.0 {
            self.editor.viewport.fit(bounds);
            self.editor.fitted = true;
        }
    }

    /// True when the cursor Pivot is an editable interior Pivot.
    pub fn cursor_editable(&self) -> bool {
        let p = self.editor.cursor.pivot;
        match self.doc.grid() {
            Some(g) => is_interior(g, p) && g.is_user_pivot(p),
            None => self.user_pivot(p),
        }
    }
}

/// The undo label of one Break write; the Break is a selector key so the
/// label re-renders in a newly chosen language.
fn set_break_label(p: Pivot, b: Break) -> Msg {
    let (row, col) = pivot_row_col(p);
    Msg::new("history-set-break").arg("break", super::explain_text::break_key(b)).arg("row", row).arg("col", col)
}

#[cfg(test)]
mod a11y_tests {
    use super::*;
    use crate::i18n::{Lang, with_lang};

    #[test]
    fn validity_change_is_appended_to_the_edit_announcement() {
        with_lang(Lang::En, || {
            let mut s = Session::default();
            // The first Knot only records its Validity.
            s.finish_announcement(1, Some("alternating"));
            assert_eq!(s.ui.announcement.0, 0);
            s.ui.pending = Some("row 1, column 2: Horizontal Break; {strands}".into());
            s.finish_announcement(2, Some("non-alternating"));
            assert_eq!(
                s.ui.announcement.1,
                "row 1, column 2: Horizontal Break; 2 Strands; Weave is now Non-alternating"
            );
            // Unchanged Validity and nothing pending: silence.
            s.finish_announcement(2, Some("non-alternating"));
            assert_eq!(s.ui.announcement.0, 1);
            // A change without an edit message is spoken alone.
            s.finish_announcement(2, Some("alternating"));
            assert_eq!(s.ui.announcement.1, "Weave is now Alternating");
        });
    }

    #[test]
    fn tool_and_symmetry_changes_are_announced() {
        with_lang(Lang::En, || {
            let mut s = Session::default();
            s.act(Action::SetTool(Tool::MaskPaint), None, 0.0);
            assert_eq!(s.ui.announcement.1, "Tool: Mask");
            s.act(Action::ToggleSymmetry(SymmetryOp::MirrorV), None, 0.0);
            assert_eq!(s.ui.announcement.1, "Mirror V on");
            s.act(Action::ToggleSymmetry(SymmetryOp::MirrorV), None, 0.0);
            assert_eq!(s.ui.announcement.1, "Mirror V off");
        });
    }

    #[test]
    fn history_labels_follow_the_language() {
        let label = set_break_label(Pivot::new(3, 2), Break::Horizontal);
        assert_eq!(with_lang(Lang::En, || label.render()), "Horizontal Break at row 2, column 2");
        assert_eq!(with_lang(Lang::Hu, || label.render()), "Vízszintes törés: 2. sor, 2. oszlop");
    }
}

#[cfg(test)]
mod guide_tests {
    use super::*;
    use crate::core::grid_tool::{Button, PointerKind};
    use crate::core::guides::SnapKind;

    fn frame() -> GridFrame {
        GridFrame { origin: P2::new(10.0, 10.0), cell_mm: 10.0, cols: 4, rows: 4 }
    }

    fn mv(mm: P2) -> Input {
        Input::Move { px: P2::default(), mm, mods: Mods::default() }
    }

    fn down(mm: P2) -> Input {
        Input::Down {
            px: P2::default(),
            mm,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        }
    }

    fn up(mm: P2) -> Input {
        Input::Up { px: P2::default(), mm, mods: Mods::default(), t_ms: 0.0 }
    }

    #[test]
    fn guide_dragged_from_a_ruler_snaps_lands_moves_and_is_removed_on_the_ruler() {
        let mut s = Session::new(Document::new(Design::grid(GridSource::new(4, 4)), knotwork_geom::Style::default()));
        s.editor.frame = Some(frame());
        let f = frame();
        s.act(Action::Guide(GuideAction::Start { axis: GuideAxis::X, index: None }), None, 0.0);
        // Off the canvas: nothing lands.
        s.act(Action::Guide(GuideAction::Move(None)), None, 0.0);
        // Over the canvas near x = 25 mm from the origin (a secondary-Dot line).
        assert!(!s.pointer(mv(P2::new(10.0 + 25.4, 30.0)), Some(&f), None, 0.0));
        let d = s.editor.guide_drag.unwrap();
        assert_eq!((d.at, d.snap), (Some(25.0), Some(SnapKind::SecondaryDot)));
        s.pointer(up(P2::new(35.4, 30.0)), Some(&f), None, 0.0);
        assert_eq!(s.editor.guides, vec![Guide { axis: GuideAxis::X, mm: 25.0 }]);
        assert!(s.history.entries().is_empty(), "guides are not undo entries");
        assert_eq!(crate::core::guides::read(&s.doc.document), s.editor.guides, "persisted in the editor block");
        // Move it to 30 with snapping off.
        s.act(Action::ToggleSnap, None, 0.0);
        s.act(Action::Guide(GuideAction::Start { axis: GuideAxis::X, index: Some(0) }), None, 0.0);
        s.pointer(mv(P2::new(40.3, 30.0)), Some(&f), None, 0.0);
        s.pointer(up(P2::new(40.3, 30.0)), Some(&f), None, 0.0);
        assert!((s.editor.guides[0].mm - 30.3).abs() < 1e-9);
        // Dragged back onto the ruler: removed.
        s.act(Action::Guide(GuideAction::Start { axis: GuideAxis::X, index: Some(0) }), None, 0.0);
        s.act(Action::Guide(GuideAction::Move(None)), None, 0.0);
        s.act(Action::Guide(GuideAction::End), None, 0.0);
        assert!(s.editor.guides.is_empty() && crate::core::guides::read(&s.doc.document).is_empty());
        // Guides come back with the Document.
        s.act(Action::Guide(GuideAction::Add(Guide { axis: GuideAxis::Y, mm: 5.0 })), None, 0.0);
        let again = Session::new(s.doc.document.clone());
        assert_eq!(again.editor.guides, vec![Guide { axis: GuideAxis::Y, mm: 5.0 }]);
    }

    #[test]
    fn measure_tool_drags_a_snapped_segment_without_editing() {
        let mut s = Session::new(Document::new(Design::grid(GridSource::new(4, 4)), knotwork_geom::Style::default()));
        let f = frame();
        s.act(Action::SetTool(Tool::Measure), None, 0.0);
        let zoom = s.editor.viewport.scale();
        // Within 8 px of doubled (4, 1) — a Pivot — at (30, 15).
        let near = P2::new(30.0 + 1.0 / zoom, 15.0);
        assert!(!s.pointer(down(near), Some(&f), None, 0.0));
        s.pointer(mv(P2::new(70.0, 45.0)), Some(&f), None, 0.0);
        s.pointer(up(P2::new(70.0, 45.0)), Some(&f), None, 0.0);
        let m = s.editor.measure.unwrap();
        assert!(!m.active);
        assert_eq!(m.from, f.at(4, 1));
        assert_eq!(m.snaps, (Some(SnapKind::Pivot), Some(SnapKind::Pivot)));
        assert!((m.length_mm() - 50.0).abs() < 1e-9, "{}", m.length_mm());
        assert!(s.history.entries().is_empty());
        assert!(s.ui.announcement.1.contains("50"), "{}", s.ui.announcement.1);
        s.act(Action::SetTool(Tool::Break), None, 0.0);
        assert!(s.editor.measure.is_none());
    }
}
