#![doc = include_str!("../README.md")]
//!
//! ## API map
//!
//! * Print: [`PrintSpec`], [`TilingSpec`], [`plan_print`] → [`PrintPlan`],
//!   [`tile`] → [`Tiling`], [`page_marks`], [`print_content`];
//! * Transfer sheet: [`TransferSheetSpec`], [`transfer_content`],
//!   [`stop_cut_ticks`];
//! * Validation: [`check_registry`], [`validate`] (and the Print/Transfer
//!   [`validate_print`], [`validate_transfer`]) → [`ValidationReport`] of
//!   [`Issue`]s with [`Fix`]es; [`export`] gates on errors unless `force`;
//!   [`ExportSettings`] with [`StencilSpec`], [`LaserSpec`], [`PlotterSpec`],
//!   [`CncSpec`]; [`bed_fit`], [`vbit_depth`], [`scan_forbidden`];
//! * Presets: [`Material`] ([`Graded`] values with [`Confidence`] and
//!   [`TestedBy`]), [`shipped_materials`], [`merge_material`], [`record_test`],
//!   [`calibrate_pencil_offset`]; [`Profile`], [`shipped_profiles`]; [`Bed`],
//!   [`shipped_beds`];
//! * Laser: [`laser_layers`] → [`Layered`] (cut, score, engrave,
//!   registration), [`bake_kerf`], [`order_cut`], [`layered_bed_fit`];
//!   [`layered_scene`] + [`laser_svg`] with [`svg_options`] (render's
//!   fabrication mode), or [`layered_svg`] in one call;
//! * Plotter: [`plotter_paths`] (one path per Strand), [`plotter_layers`],
//!   [`plotter_svg`], [`linemerge_noop`];
//! * Cut stencil: [`stencil`] → [`StencilGeometry`] (Frame,
//!   inset windows, Bridges, Islands, registration [`Mark`]s, cut order),
//!   [`simplify`], [`stencil_svg`], [`stencil_layered`],
//!   [`stencil_preview_scene`]; [`two_layer`], [`mat_tiles`],
//!   [`stencil_parts`]; fixes with [`apply_fix`] → [`FixOutcome`]
//!   ([`DesignDelta`] for the caller);
//! * Fit: [`fit_to_length`] over `knotwork_core::fit_border` candidates →
//!   [`LengthFit`]; [`fit_to_field`] → [`FieldFit`] with a [`CellRule`];
//! * Calibration: [`calibrate_pencil_offset`], [`tear_test_result`] →
//!   [`TearOutcome`], stored with [`record_test`];
//! * Batch: [`batch::size_run`] → [`batch::SizeStep`]s under a
//!   [`batch::Keep`], [`batch::FilenameTemplate`] with a [`batch::NameContext`];
//!   ring sizes: [`ring_inner_diameter`], [`ring_size_from_diameter`],
//!   [`ring::size_run`];
//! * Tools: [`Tool`], [`shipped_tools`], [`tool_issues`] (check K01),
//!   [`min_inner_radius`];
//! * DXF (feature `dxf`): [`layered`] → [`Layered`], `laser_dxf`, `profile_dxf`,
//!   `write_dxf`;
//! * Paper: [`Paper`], [`shipped_papers`], [`mm_to_pt`];
//! * Sheets: [`dot_grid`] → [`DotGridSheet`] (PDF: `dot_grid_pdf`) and the
//!   counts caption [`add_caption`] (PDF: `print_pdf_with_caption`);
//! * Worksheets: [`WorksheetSpec`] at a [`Level`] with an
//!   [`A11yPreset`], text from one [`WorksheetText`] per language
//!   ([`EnglishText`] built in) → [`worksheet_layout`] / [`worksheet_set_layout`]
//!   → [`WorksheetLayout`] of [`WorksheetPage`]s (PDF: `worksheet`,
//!   `worksheet_set`);
//! * Depth annotations and box wrap on Print / Transfer sheet:
//!   [`PrintSpec::depth_annotations`] ([`DepthAnnotations`], [`depth_labels`])
//!   and [`PrintSpec::box_wrap`] ([`BoxWrap`], [`plan_box_wrap`] → [`BoxPlan`]);
//! * Charts: [`chart`] of a Grid and its Knot under a
//!   [`ChartSpec`] ([`ChartMode`]: cross stitch, knitting at a [`Gauge`], beads
//!   per [`BeadSpec`]) → [`ChartModel`] (cells, [`LegendRow`]s with DMC
//!   [`Thread`]s, backstitch [`Segment`]s, [`ChartPage`]s); `chart_pdf`,
//!   [`chart_svg`], [`word_chart`] / [`parse_word_chart`], [`chart_issues`] (C14);
//!   `export` takes the model in [`ExportSettings::chart`];
//! * Solid: [`solid`] of a Scene under a [`SolidSpec`]
//!   ([`Surface`] flat or cylinder, [`CrossSection`], weave height, base band,
//!   ring size) → [`Solid`] (a closed [`Mesh`] fused at the Crossings and
//!   [`SolidStats`]); [`manifold_check`], [`solid_issues`] (C13, C03, M01),
//!   [`weight_g`], [`solid_curves`]; feature `mesh`: `mesh_3mf`, `mesh_stl`,
//!   `mesh_obj`, `blender_script`; `export` takes [`ExportSettings::solid`];
//! * CNC: [`cnc_outlines`] (closed ribbon outlines, shared
//!   edges once), [`cnc_centrelines`] (stopped short of every under-crossing
//!   by [`stop_half_length`]), [`depth_table`] ([`DepthRow`]s of
//!   [`vbit_depth`]), [`cnc_inlay`] → [`InlayPair`] under an [`InlaySpec`];
//!   [`cnc_layers`] → [`CncLayers`] (`OUTLINE`, `VCARVE`, `INLAY_F`,
//!   `INLAY_M`), [`cnc_svg`], `cnc_dxf` / `cnc_layers_dxf` (feature `dxf`);
//!   `export` takes [`ExportSettings::cnc`];
//! * Heightmap: [`heightmap`] of a True Scene under a
//!   [`HeightmapSpec`] ([`BitDepth`], [`RibbonProfile`]) → [`Heightmap`]
//!   (heights in mm from `knotwork_geom::lift_paths`, over above under, Gap at 0);
//!   `heightmap_png` (feature `png`: 16/8-bit grey, `pHYs`); `export` with
//!   Purpose::Cnc and `Format::Png` takes [`ExportSettings::heightmap`];
//! * Engrave shading and nesting: [`hatch`] /
//!   [`hatch_segments`] under a [`Shading`] ([`HatchPattern`] hatch or
//!   cross-hatch) — [`LaserSpec::shading`] turns the Engrave layer into
//!   stroked lines ([`shading_profile`]); [`nest`] of [`NestPart`]s on a
//!   [`NestSpec`] sheet ([`NestStrategy`] shelf or bottom-left, 0°/90°) →
//!   [`Nest`] of [`Placement`]s with utilisation, [`nest_layered`] for one
//!   sheet's layers;
//! * Single-stroke font: [`stroke_label`] (caps), [`stroke_text_face`] with a
//!   [`Face`], [`text_width`], [`wrap_text`].
//!
//! ```
//! use knotwork_core::{Design, GridSource};
//! use knotwork_geom::{layout, LayoutOptions, Purpose, Style};
//! use knotwork_fab::{validate_print, PrintSpec};
//!
//! let design = Design::grid(GridSource::new(5, 7));
//! let knot = design.weave().unwrap();
//! let style = Style::default();
//! let scene = layout(&knot, &design, &style, Purpose::Print, &LayoutOptions::default()).unwrap();
//! assert!(validate_print(&scene, &style, &PrintSpec::default()).ok());
//! # #[cfg(feature = "pdf")] {
//! let pdf = knotwork_fab::print_pdf(&scene, &style, &PrintSpec::default(), &Default::default()).unwrap();
//! assert_eq!(pdf.pages, Some(1));
//! # }
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use knotwork_geom::GeometryMode;
pub use knotwork_geom::Purpose;

mod annotate;
pub mod batch;
mod beads;
mod boxwrap;
mod calibration;
mod chart;
#[cfg(feature = "pdf")]
mod chart_pdf;
mod cnc;
mod content;
#[cfg(any(feature = "mesh", feature = "png"))]
mod crc;
mod engine;
mod engrave;
mod fit;
mod fix;
mod font;
mod heightmap;
mod laser;
mod mat;
mod material;
mod mesh;
mod mock;
mod nesting;
mod paper;
mod plan;
mod plotter;
mod prepare;
mod profile;
mod report;
pub mod ring;
mod settings;
mod sheet;
mod solid;
mod spec;
mod stencil;
mod thermal;
mod tile;
mod tools;
mod two_layer;
mod typeface;
mod validate;
mod worksheet;

#[cfg(feature = "dxf")]
mod dxf;

#[cfg(feature = "mesh")]
mod blender;
#[cfg(feature = "mesh")]
mod threemf;

#[cfg(feature = "pdf")]
mod pdf;
#[cfg(feature = "serde")]
mod serde_purpose;

pub use annotate::{DEPTH_STROKE_MM, DEPTH_TEXT_MM, DepthLabel, depth_labels, depth_text};
pub use beads::{BeadKind, BeadSpec, WordChartError, parse_word_chart, row_runs, word_chart, word_rows};
pub use boxwrap::{
    BOX_TOLERANCE_MM, BoxPage, BoxPlacement, BoxPlan, BoxSide, CORNER_MARK_MM, FOLD_DASH_MM, band_rect, box_scale,
    plan_box_wrap,
};
pub use chart::{
    BACKSTITCH_MM, CellLayout, ChartMode, ChartModel, ChartPage, ChartSpec, DEFAULT_THREADS, FabricRow, Gauge, Glyph,
    LegendRow, SKEIN_BACKSTITCH_M, SKEIN_M, SYMBOL_COUNT, SYMBOL_NAMES, Segment, THREAD_PER_STITCH, THREADS, Thread,
    backstitch_thread, chart, chart_issues, chart_report, chart_svg, glyph, legend_lines, nearest_thread,
    page_capacity, split_pages, text_chart, thread_by_code,
};
#[cfg(feature = "pdf")]
pub use chart_pdf::chart_pdf;
pub use cnc::{
    CncLayers, DEFAULT_GLUE_GAP_MM, DepthRow, INLAY_SPACING_MM, InlayPair, InlaySpec, STANDARD_BITS, STOCK_FLOOR_MM,
    carved_widths, cnc_centrelines, cnc_inlay, cnc_layers, cnc_outlines, cnc_svg, depth_table, mirror_x, outline_polys,
    stop_half_length,
};
#[cfg(feature = "dxf")]
pub use cnc::{cnc_dxf, cnc_layers_dxf};
pub use content::{
    Content, DrawItem, NON_PHOTO_BLUE, print_content, print_content_from_list, print_list_options, print_view,
    stop_cut_ticks, transfer_content,
};
pub use font::{Face, label_width, stroke_label, stroke_text_face, text_width, wrap_text};
#[cfg(feature = "png")]
pub use heightmap::heightmap_png;
pub use heightmap::{
    BitDepth, DEFAULT_PX_PER_MM, Heightmap, HeightmapSpec, MAX_HEIGHTMAP_PIXELS, RibbonProfile, heightmap,
    heightmap_text,
};
pub use paper::{DEFAULT_MARGIN_MM, Orientation, PT_PER_MM, Paper, mm_to_pt, shipped_papers};
#[cfg(feature = "pdf")]
pub use pdf::{dot_grid_pdf, print_pdf, print_pdf_with_caption, transfer_pdf, worksheet, worksheet_set};
pub use plan::{PAGE_LIMIT, PAGE_WARNING, PagePlan, PageRole, PrintPlan, page_marks, plan_print, scale_bar_mm};
pub use report::{
    CheckCode, Fix, FixAction, Issue, Location, Measure, Param, Params, REPORT_FORMAT, REPORT_FORMAT_VERSION, Severity,
    Summary, ValidationReport,
};
pub use sheet::{
    CHECK_BAR_MM, DotGridLabels, DotGridSheet, DotGridSpec, SHEET_FOOTER_MM, SHEET_HEADER_MM, SHEET_MARGIN_MM,
    add_caption, caption_marks, dot_grid,
};
pub use spec::{
    BoxLayout, BoxWrap, DepthAnnotations, DepthPer, Ink, Labels, LineWeight, PrintSpec, TilingSpec, TransferLines,
    TransferSheetSpec,
};
#[cfg(feature = "pdf")]
pub use thermal::thermal_pdf;
#[cfg(feature = "raster")]
pub use thermal::thermal_png;
pub use thermal::{
    THERMAL_MIN_LINE_MM, THERMAL_PROFILE, THERMAL_TICK_MM, ThermalMedia, ThermalPlan, ThermalRotate, ThermalSpec,
    thermal_plan, thermal_svg,
};
pub use tile::{
    CROP_MARK_MM, FOOTER_MM, REGISTRATION_MM, TILE_ROOM_MM, Tile, Tiling, neighbours, registration_points, single_area,
    tile, tile_area,
};
pub use typeface::{DYSLEXIA_LETTER_EM, DYSLEXIA_WORD_EM, EmbeddedFont, LIGHT_WGHT, TextMetrics, Typeface};
pub use validate::{validate_print, validate_print_content, validate_transfer, validate_transfer_content};
pub use worksheet::{
    A11yPreset, CREAM, EnglishText, Level, MAX_PITCH_MM, MIN_PITCH_MM, PageKind, TextRole, TextRun, WorksheetAnswer,
    WorksheetHeader, WorksheetItem, WorksheetLayer, WorksheetLayout, WorksheetPage, WorksheetSpec, WorksheetText,
    english_counts, format_mm, worksheet_layout, worksheet_set_layout,
};

#[cfg(feature = "mesh")]
pub use blender::{BLENDER_TOL_MM, blender_script, blender_script_for};
pub use calibration::{TEAR_SAFETY_FACTOR, TearBridge, TearOutcome, TearRecord, tear_test_result};
#[cfg(feature = "dxf")]
pub use dxf::{DxfEntities, DxfLayer, bulge_arc, default_dxf_layer, laser_dxf, profile_dxf, write_dxf};
pub use engine::{
    BedFit, CheckId, bed_fit, check_registry, check_svg, export, layered, scan_forbidden, validate, vbit_depth,
};
pub use engrave::{HatchPattern, MAX_HATCH_SEGMENTS, Shading, hatch, hatch_frame, hatch_segments};
pub use fit::{
    CellRule, DEFAULT_STRETCH_PCT, Exclusion, FieldFit, LengthFit, UnitRepeat, fit_to_field, fit_to_length, max_cells,
    round_tenth,
};
pub use fix::{DesignDelta, FabGeometry, FixOutcome, apply_fix, apply_fix_for};
pub use laser::{
    LayerSelection, RegionParity, ScoreLines, bake_kerf, kerf_for, laser_layers, laser_svg, layered_bed_fit,
    layered_scene, layered_svg, order_cut, shading_profile, svg_options,
};
pub use mat::{TAB_MM, mat_tiles};
pub use material::{
    Confidence, Fabric, FieldEdit, Graded, GradedField, GradedMm, LaserPolicy, Material, MaterialClass, MaterialPatch,
    Printability, Protocol, TestedBy, calibrate_pencil_offset, merge_material, record_test, shipped_material,
    shipped_materials,
};
pub use mesh::{EmbeddingPayload, MESH_DECIMALS, ManifoldReport, Mesh, MeshMeta, manifold_check};
#[cfg(feature = "mesh")]
pub use mesh::{mesh_obj, mesh_stl};
pub use mock::{EngraveFinish, EngravePreview, StitchPreview, engraved_preview, stitched_preview};
pub use nesting::{
    Nest, NestPart, NestSpec, NestStrategy, Placement, layered_extent, nest, nest_layered, placement_affine, sheet_svg,
};
pub use plotter::{PathOrder, PenGap, linemerge_noop, plotter_layers, plotter_paths, plotter_svg};
pub use prepare::Layered;
pub use profile::{
    Bed, Budget, Construct, CutOrder, CutterLimits, DxfFlavour, ForbiddenSet, KerfMode, LayerSpec, OPERATIONS, Profile,
    RegOutput, UnitDecl, default_profile, shipped_bed, shipped_beds, shipped_profile, shipped_profiles,
};
pub use ring::{RingRunSpec, RingSize, RingSystem, ring_inner_diameter, ring_size_from_diameter};
pub use settings::{CncSpec, ExportSettings, LaserSpec, PlotterMode, PlotterSpec, StencilSpec, TracingTool};
pub use solid::{
    CrossSection, D_FLAT_FRAC, MAX_GRID_POINTS, MAX_TRIANGLES, RING_ID_TOL_MM, RING_STRETCH_WARN, Solid, SolidCurve,
    SolidSpec, SolidStats, Surface, solid, solid_curves, solid_issues, solid_mesh, weight_g,
};
pub use stencil::{
    ArtifactPart, CutRef, Island, Mark, MarkKind, MatTiling, NOTCH_MM, RegistrationKind, StencilEdit, StencilGeometry,
    TwoLayerSpec, simplify, stencil, stencil_layered, stencil_parts, stencil_preview_scene, stencil_svg,
};
#[cfg(feature = "mesh")]
pub use threemf::{EMBED_PART, NS_3MF_CORE, NS_KNOT, mesh_3mf, model_xml, read_stored_zip};
pub use tools::{Tool, ToolKind, min_inner_radius, shipped_tool, shipped_tools, tool_issues};
pub use two_layer::two_layer;

/// File types an Artifact can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum Format {
    /// SVG.
    Svg,
    /// PNG.
    Png,
    /// PDF.
    Pdf,
    /// DXF.
    Dxf,
    /// 3MF.
    ThreeMf,
    /// STL.
    Stl,
    /// OBJ.
    Obj,
    /// JSON.
    Json,
}

impl Format {
    /// MIME type.
    pub const fn mime(self) -> &'static str {
        match self {
            Format::Svg => "image/svg+xml",
            Format::Png => "image/png",
            Format::Pdf => "application/pdf",
            Format::Dxf => "image/vnd.dxf",
            Format::ThreeMf => "model/3mf",
            Format::Stl => "model/stl",
            Format::Obj => "model/obj",
            Format::Json => "application/json",
        }
    }

    /// File extension without the dot.
    pub const fn ext(self) -> &'static str {
        match self {
            Format::Svg => "svg",
            Format::Png => "png",
            Format::Pdf => "pdf",
            Format::Dxf => "dxf",
            Format::ThreeMf => "3mf",
            Format::Stl => "stl",
            Format::Obj => "obj",
            Format::Json => "json",
        }
    }
}

/// Bytes produced from a Scene for a Purpose, with their Validation report.
#[derive(Clone, Debug, PartialEq)]
pub struct Artifact {
    /// File type.
    pub format: Format,
    /// MIME type.
    pub mime: &'static str,
    /// File extension.
    pub ext: &'static str,
    /// The file.
    pub bytes: Vec<u8>,
    /// The report the export was checked with.
    pub report: ValidationReport,
    /// Page count (PDF).
    pub pages: Option<u32>,
    /// Export notes (Fluent ids): `fab-note-mirrored`, `fab-note-tiled`,
    /// `fab-note-forced`.
    pub notes: Vec<Cow<'static, str>>,
}

/// Why an export produced no Artifact. User-fixable problems are
/// [`Issue`]s; [`Error::Blocked`] carries them when they are errors.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// Editor-only Screen detail cannot be used to fabricate an Artifact.
    NeedsFullScene,
    /// Validation found errors and `force` is off; the report says why.
    Blocked(Box<ValidationReport>),
    /// The Scene was laid out in the wrong geometry mode for the request.
    WrongGeometryMode {
        /// Needed.
        expected: GeometryMode,
        /// Given.
        got: GeometryMode,
    },
    /// Rendering the Scene failed.
    Render(knotwork_render::Error),
    /// The PDF writer failed.
    Pdf(String),
    /// An internal invariant broke (a bug).
    Internal(&'static str),
    /// The Profile does not serve the Purpose.
    UnsupportedPurpose {
        /// Requested Purpose.
        purpose: Purpose,
        /// Profile id.
        profile: String,
    },
    /// The Profile does not accept the file type.
    UnsupportedFormat {
        /// Requested format.
        format: Format,
        /// Profile id.
        profile: String,
    },
    /// The emitter needs a Cargo feature this build lacks (`pdf`, `dxf`).
    FeatureDisabled(&'static str),
    /// The requested emitter is not implemented yet.
    NotImplemented(&'static str),
    /// The geometry cannot be written (non-finite coordinates).
    InvalidGeometry(&'static str),
    /// Baking the kerf would close a hole (or a neck) narrower than the kerf,
    /// or merge two parts closer than it; `max_mm` is the
    /// largest kerf that keeps every hole and part.
    KerfTooLarge {
        /// Requested kerf, mm.
        kerf_mm: f64,
        /// Largest safe kerf, mm.
        max_mm: f64,
    },
    /// A filename template does not parse (`batch::FilenameTemplate::parse`).
    Template(batch::TemplateError),
    /// A setting the request needs is absent: a
    /// Chart export without its `ChartModel`, cross stitch without a fabric.
    MissingSetting(&'static str),
    /// A setting has a value that cannot be produced (chart stitch counts).
    InvalidSetting(&'static str),
    /// A Solid on a closed surface (a ring) needs closed Strands: the Knot has open Strands.
    RequiresClosedStrands,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NeedsFullScene => f.write_str("fabrication needs a Full Scene derived for its Purpose"),
            Error::Blocked(r) => {
                write!(f, "export blocked by {} validation error(s)", r.summary.errors)?;
                for i in r.issues.iter().filter(|i| i.severity == Severity::Error) {
                    write!(f, "; {} {}", i.code.as_str(), i.message_id)?;
                }
                Ok(())
            }
            Error::WrongGeometryMode { expected, got } => {
                write!(f, "the Scene is in {got:?} geometry mode; {expected:?} is needed")
            }
            Error::Render(e) => write!(f, "render: {e}"),
            Error::Pdf(m) => write!(f, "PDF writer: {m}"),
            Error::Internal(m) => write!(f, "internal error: {m}"),
            Error::UnsupportedPurpose { purpose, profile } => {
                write!(f, "the {profile} Profile does not serve the {purpose:?} Purpose")
            }
            Error::UnsupportedFormat { format, profile } => {
                write!(f, "the {profile} Profile does not accept {} files", format.ext())
            }
            Error::FeatureDisabled(feat) => write!(f, "this build lacks the `{feat}` feature"),
            Error::NotImplemented(what) => write!(f, "{what} is not implemented yet"),
            Error::InvalidGeometry(m) => write!(f, "invalid geometry: {m}"),
            Error::KerfTooLarge { kerf_mm, max_mm } => {
                write!(
                    f,
                    "a kerf of {kerf_mm} mm would close a hole or merge two parts; at most {max_mm:.3} mm keeps them apart"
                )
            }
            Error::Template(e) => write!(f, "{e}"),
            Error::MissingSetting(m) => write!(f, "missing setting: {m}"),
            Error::InvalidSetting(m) => write!(f, "invalid setting: {m}"),
            Error::RequiresClosedStrands => write!(f, "a ring needs closed Strands; this Knot has open ones"),
        }
    }
}

impl core::error::Error for Error {}

/// Physical entry points must not accept an editor's edge-free representation.
pub(crate) fn require_full_scene(scene: &knotwork_geom::Scene) -> Result<(), Error> {
    if scene.detail == knotwork_geom::ScreenDetail::Full { Ok(()) } else { Err(Error::NeedsFullScene) }
}

impl From<batch::TemplateError> for Error {
    fn from(e: batch::TemplateError) -> Error {
        Error::Template(e)
    }
}

/// `x mod m` in `[0, m)` for a positive `m` — `f64::rem_euclid` is `std`-only
/// (the heightmap's periodic blend and the plotter's cuts round a closed line).
pub(crate) fn rem_euclid(x: f64, m: f64) -> f64 {
    let r = libm::fmod(x, m);
    if r < 0.0 { r + m } else { r }
}
