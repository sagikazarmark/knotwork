//! Export settings for the fabrication Purposes.

use knotwork_geom::Style;

use crate::Format;
use crate::laser::{LayerSelection, RegionParity, ScoreLines};
use crate::plotter::{PathOrder, PenGap};
use crate::profile::{Bed, CutOrder, KerfMode};
use crate::spec::{Labels, PrintSpec, TransferSheetSpec};
use crate::tools::Tool;

/// What the stencil will be traced or painted with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TracingTool {
    /// 0.5 mm mechanical pencil: offset 0.30 mm (S, JIS 0.55–0.58 mm lead).
    #[default]
    Pencil05,
    /// 0.7 mm pencil: 0.40 mm (U).
    Pencil07,
    /// 0.4 mm fineliner: 0.20 mm (U).
    Fineliner04,
    /// Brush, roller or spray: 0 (S).
    Paint,
}

impl TracingTool {
    /// The default pencil offset in mm.
    pub const fn offset_mm(self) -> f64 {
        match self {
            TracingTool::Pencil05 => 0.30,
            TracingTool::Pencil07 => 0.40,
            TracingTool::Fineliner04 => 0.20,
            TracingTool::Paint => 0.0,
        }
    }
}

/// Cut-stencil settings (`StencilSpec`; the geometry they drive —
/// windows, registration marks, two-layer sets, mat tiling — is the stencil pipeline's).
#[derive(Clone, Debug, PartialEq)]
pub struct StencilSpec {
    /// Frame margin in mm (default 15, minimum 10).
    pub frame_margin_mm: f64,
    /// Pencil offset in mm; `None` = the Material's calibrated value, else 0.
    pub pencil_offset_mm: Option<f64>,
    /// What the stencil is used with (C12 warns on an offset with paint).
    pub tool: TracingTool,
    /// `k` of `bridge ≥ max(min_bridge, k·width)`; `None` = the Material's.
    pub bridge_k: Option<f64>,
    /// Bridge length limit (S03); `None` = the Material's, which is off by default.
    pub max_bridge_length_mm: Option<f64>,
    /// Repeat length `L` of a Border (registration marks).
    pub repeat_mm: Option<f64>,
    /// Cut order; `None` = the Profile's.
    pub cut_order: Option<CutOrder>,
    /// Simplification tolerance once the budget is exceeded.
    pub simplify_mm: Option<f64>,
    /// Registration mark kind (default crosshair slots, 6 mm arms).
    pub registration: crate::stencil::RegistrationKind,
    /// Place a registration pair even without a repeat.
    pub registration_pair: bool,
    /// Add the asymmetry notch to the start mark (default true).
    pub asymmetry_notch: bool,
    /// Add a mirrored "F" mark pair for flipped repeats.
    pub flip_set: bool,
    /// Overs / unders stencil set.
    pub two_layer: Option<crate::stencil::TwoLayerSpec>,
    /// Split across the mat when the Frame exceeds it.
    pub mat_tiling: Option<crate::stencil::MatTiling>,
    /// Geometry edits recorded by applied fixes (Add Bridge, Merge Island).
    pub edits: alloc::vec::Vec<crate::stencil::StencilEdit>,
}

impl Default for StencilSpec {
    fn default() -> Self {
        StencilSpec {
            frame_margin_mm: 15.0,
            pencil_offset_mm: None,
            tool: TracingTool::Pencil05,
            bridge_k: None,
            max_bridge_length_mm: None,
            repeat_mm: None,
            cut_order: None,
            simplify_mm: None,
            registration: crate::stencil::RegistrationKind::default(),
            registration_pair: false,
            asymmetry_notch: true,
            flip_set: false,
            two_layer: None,
            mat_tiling: None,
            edits: alloc::vec::Vec::new(),
        }
    }
}

/// Laser settings.
#[derive(Clone, Debug, PartialEq)]
pub struct LaserSpec {
    /// Bed; `None` = the Profile's (none for LightBurn: no bed check).
    pub bed: Option<Bed>,
    /// Kerf handling; `None` = the Profile's default.
    pub kerf: Option<KerfMode>,
    /// Kerf in mm; `None` = the Material's.
    pub kerf_mm: Option<f64>,
    /// Score the centreline broken at under-crossings (default true).
    pub score_under_gaps: bool,
    /// Engrave the Region fills.
    pub engrave_regions: bool,
    /// The cut is a through-cut stencil: run the island check (C01).
    pub stencil: bool,
    /// What the Score layer carries (default Centrelines; Edges for a
    /// swivel-knife guide on leather).
    pub score: ScoreLines,
    /// Which Regions `engrave_regions` fills (default both parities).
    pub engrave_parity: RegionParity,
    /// Engrave the ribbon bodies (filled, with their under-gaps).
    pub engrave_ribbons: bool,
    /// Engrave with hatch or cross-hatch lines instead of fills (    /// [`crate::hatch`]); the Engrave layer is then stroked.
    pub shading: Option<crate::engrave::Shading>,
    /// Which operation layers are written (`--layers`; default all).
    pub layers: LayerSelection,
    /// Cut order; `None` = the Profile's.
    pub cut_order: Option<CutOrder>,
}

impl Default for LaserSpec {
    fn default() -> Self {
        LaserSpec {
            bed: None,
            kerf: None,
            kerf_mm: None,
            score_under_gaps: true,
            engrave_regions: false,
            stencil: false,
            score: ScoreLines::Centrelines,
            engrave_parity: RegionParity::Both,
            engrave_ribbons: false,
            shading: None,
            layers: LayerSelection::ALL,
            cut_order: None,
        }
    }
}

/// Pen or knife.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlotterMode {
    /// Knife: ribbon outlines.
    #[default]
    Cut,
    /// Pen: one Centreline per Strand.
    Draw,
}

/// Plotter settings.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotterSpec {
    /// Mat; `None` = the Profile's.
    pub mat: Option<Bed>,
    /// Cut or draw.
    pub mode: PlotterMode,
    /// Pen mode: path order (`--order`; default by Strand).
    pub order: PathOrder,
    /// Pen mode: continuous centrelines or breaks at under-crossings
    /// (`--under-gap none|<mm>`).
    pub under_gap: PenGap,
    /// Pen mode: line width of the pen layer in mm (default 0.35).
    pub pen_width_mm: f64,
}

impl Default for PlotterSpec {
    fn default() -> Self {
        PlotterSpec {
            mat: None,
            mode: PlotterMode::Cut,
            order: PathOrder::Strand,
            under_gap: PenGap::None,
            pen_width_mm: 0.35,
        }
    }
}

/// CNC settings.
#[derive(Clone, Debug, PartialEq)]
pub struct CncSpec {
    /// V-bit angle in degrees (90, 60, 30).
    pub bit_deg: f64,
    /// Stock thickness in mm; `None` = the Material's.
    pub stock_mm: Option<f64>,
    /// Write the closed ribbon outlines (layer `OUTLINE`; default true).
    pub outlines: bool,
    /// Write the stopped centrelines (layer `VCARVE`; default true).
    pub centrelines: bool,
    /// How far past the Gap boundary a V-carve centreline stops, measured
    /// along the under Centreline, mm; `None` = half the Width (the V-groove's
    /// surface edge then ends exactly at the Gap boundary).
    pub stop_mm: Option<f64>,
    /// Inlay pair (layers `INLAY_F`, `INLAY_M`); `None` = no inlay.
    pub inlay: Option<crate::cnc::InlaySpec>,
    /// Machine bed or job limit; `None` = the Profile's (VCarve Desktop's
    /// 610 × 610 mm job), else no check.
    pub bed: Option<Bed>,
}

impl Default for CncSpec {
    fn default() -> Self {
        CncSpec {
            bit_deg: 90.0,
            stock_mm: None,
            outlines: true,
            centrelines: true,
            stop_mm: None,
            inlay: None,
            bed: None,
        }
    }
}

/// Everything an export needs besides the Scene, Purpose, Profile and
/// Material. Purpose specs left `None` take their
/// defaults.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ExportSettings {
    /// The Style the Scene was laid out with (Print and Transfer sheet draw with it).
    pub style: Style,
    /// File type; `None` = the Profile's primary format.
    pub format: Option<Format>,
    /// Print.
    pub print: Option<PrintSpec>,
    /// Transfer sheet.
    pub transfer: Option<TransferSheetSpec>,
    /// Cut stencil.
    pub stencil: Option<StencilSpec>,
    /// Laser.
    pub laser: Option<LaserSpec>,
    /// Plotter.
    pub plotter: Option<PlotterSpec>,
    /// CNC.
    pub cnc: Option<CncSpec>,
    /// CNC heightmap PNG (`Format::Png` with Purpose::Cnc); `None` = defaults
    /// (10 px/mm, 16-bit, flat ribbons).
    pub heightmap: Option<crate::heightmap::HeightmapSpec>,
    /// Emit even when the report has errors (`fab-note-forced`).
    pub force: bool,
    /// Page strings for PDF output.
    pub labels: Labels,
    /// Curve tolerance for DXF arcs, mm (default 0.02).
    pub arc_tolerance_mm: Option<f64>,
    /// The hand or machine tool the result is worked with (check K01).
    pub tool: Option<Tool>,
    /// The Chart to emit for Purpose::Chart, built by [`crate::chart`] from
    /// the Grid Source and its Knot (the one Purpose that is not a
    /// function of the Scene).
    pub chart: Option<crate::chart::ChartModel>,
    /// Solid; `None` = flat, round section, weave height
    /// = thickness.
    pub solid: Option<crate::solid::SolidSpec>,
    /// Mesh file metadata (3MF Title, Designer, …; the OBJ object name).
    pub mesh_meta: Option<crate::mesh::MeshMeta>,
    /// The Document to embed where the format allows (3MF: a MustPreserve
    /// part), from `knotwork-format`.
    pub embedding: Option<crate::mesh::EmbeddingPayload>,
}
