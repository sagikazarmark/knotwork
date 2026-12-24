#![doc = include_str!("../README.md")]
//!
//! ## API map
//!
//! * [`layout`] / [`LayoutBuilder`]: Knot + [`Style`] + [`Purpose`] → [`Scene`];
//! * [`mode_for`] picks the [`GeometryMode`]; [`resolve_style`] resolves every
//!   [`Quantity`] of a Style to millimetres;
//! * [`flatten`], [`measure`], [`format_number`], [`write_path_data`],
//!   [`scene_fingerprint`], [`contour_contains`], [`nesting_depths`] and
//!   [`dist_to_segment`] are the shared numeric helpers render and fab use;
//! * fabrication geometry: [`Polys`] with the [`Booleans`] trait and its
//!   1 µm [`IntOverlay`] backend; [`apply_offset`] (pencil inset, kerf);
//!   [`material_map`] / [`stencil_scene`] (windows, Bridges, Island graph —
//!   also produced by [`layout`] with `LayoutOptions::with_islands`);
//!   [`scene_with_items`]; [`to_arc_polyline`] (biarcs for DXF);
//! * Solid: [`lift`] / [`lift_paths`] with a [`LiftProfile`] (Glassner or
//!   linear) — the 2.5D height of every Centreline; [`with_lift`] fills
//!   [`Scene::lift`] (layout does it for `Purpose::Solid` at weave height = Width);
//! * art: [`VariableWidth`] (taper, swell, per-Strand
//!   [`WidthProfile`]) with [`WidthTrack`]s on the Scene and [`variable_outline`];
//!   [`Deformation`] ([`Envelope`], arc, [`FlowField`]) and the [`Warp`] hook
//!   ([`LayoutBuilder::with_warp`], [`warp_path`]); Zoomorph [`Glyph`]s, the built-in
//!   [`GlyphLibrary`], [`GlyphRef`] and [`fit_glyph`].
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod error;
mod scene;
mod style;
mod units;

pub use error::Error;
pub use scene::*;
pub use style::*;
pub use units::{Quantity, Unit, UnitContext, resolve};

pub use kurbo;
mod reuse;
pub use reuse::{LayoutReuse, LayoutReuseStats};

#[cfg(feature = "layout-profile")]
pub mod profile;

/// Tolerances.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerances {
    /// Flattening tolerance (0.02 mm).
    pub flatten_mm: f64,
    /// Boolean integer scale (1 µm).
    pub boolean_scale: f64,
    /// Shortest segment kept (0.05 mm).
    pub min_segment_mm: f64,
    /// Decimals emitted (3).
    pub precision_decimals: u8,
}

impl Default for Tolerances {
    fn default() -> Self {
        Tolerances { flatten_mm: 0.02, boolean_scale: 1e-3, min_segment_mm: 0.05, precision_decimals: 3 }
    }
}

/// Options of [`layout`].
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LayoutOptions {
    /// Explicit Screen representation; Full preserves the ordinary Scene contract.
    pub detail: ScreenDetail,
    /// Force a geometry mode instead of [`mode_for`].
    pub mode: Option<GeometryMode>,
    /// Frame margin for Cut stencil / Laser: sets `Scene::frame =
    /// bounds.inflate(m, m)`.
    pub frame_margin_mm: Option<f64>,
    /// With a `frame_margin_mm`, on Cut stencil / Laser (True mode): also add
    /// the stencil — `Window`, `Frame`, `Island` and `Bridge` items, the
    /// [`BridgeMetric`]s and the [`IslandGraph`] — exactly as
    /// [`stencil_scene`] does.
    pub with_islands: bool,
    /// Tolerances.
    pub tolerances: Tolerances,
    /// Zoomorph glyphs beyond the built-in library (e.g. from Pattern packs);
    /// looked up first.
    pub glyphs: Option<alloc::sync::Arc<GlyphLibrary>>,
}

impl ScreenDetail {
    /// Whether the narrow Painted display representation supports these inputs.
    /// Breaks are supported; all other geometry and Style extensions use Full.
    pub fn supports_painted(design: &knotwork_core::Design, style: &Style, opts: &LayoutOptions) -> bool {
        matches!(&design.source, knotwork_core::Source::Grid(g) if g.rows.is_integer()
            && g.border == knotwork_core::Border::Closed && g.masks.is_empty())
            && design.weave == knotwork_core::WeaveMode::Plain
            && !design.global_flip
            && design.flips.is_empty()
            && design.terminations.is_empty()
            && design.capsules.is_empty()
            && design.capsule_library.is_empty()
            && design.strand_overrides.is_empty()
            && *style == Style::default()
            && opts.mode != Some(GeometryMode::True)
            && opts.tolerances == Tolerances::default()
            && !opts.with_islands
            && opts.frame_margin_mm.is_none()
    }
}

/// The geometry mode a Purpose and Style call for: Painted for
/// Screen, Print and Transfer sheet on an opaque background without Region fills
/// or translucent colours; True otherwise.
pub fn mode_for(purpose: Purpose, style: &Style) -> GeometryMode {
    let opaque_bg = style.background.is_some_and(|c| c.is_opaque());
    let region = matches!(style.colouring, Colouring::Region { .. });
    let translucent = match &style.colouring {
        Colouring::Single(c) => !c.is_opaque(),
        Colouring::PerStrand { overrides } => overrides.values().any(|c| !c.is_opaque()),
        Colouring::Custom { map, fallback } => !fallback.is_opaque() || map.values().any(|c| !c.is_opaque()),
        _ => false,
    };
    if purpose.allows_painted() && opaque_bg && !region && !translucent {
        GeometryMode::Painted
    } else {
        GeometryMode::True
    }
}

mod fmt_num;
pub use fmt_num::{format_number, write_path_data, write_path_elements};

mod layout;
pub use layout::{LayoutBuilder, flatten, layout, measure, resolve_style, scene_fingerprint};

mod centre;
mod embed;
mod geo;
mod grid;
pub use geo::dist_to_segment;
pub use grid::CellGrid;
mod path;
mod ribbon;
#[cfg(feature = "serde")]
mod ser;

mod arcs;
mod deform;
mod glyph;
mod lift;
mod offset;
mod poly;
mod regions;
mod stencil;
mod width;

pub use arcs::{ArcPolyline, to_arc_polyline};
pub use deform::{Deformation, Envelope, FlowField, FrameWarp, Warp, warp_path};
pub use glyph::{
    FittedGlyph, Glyph, GlyphError, GlyphKind, GlyphLibrary, GlyphRef, NeckPort, builtin_glyph_ids, fit_glyph,
};
pub use lift::{GLASSNER_N, LIFT_STEP_MM, LiftPoint, LiftProfile, LiftedPath, lift, lift_paths, with_lift};
pub use offset::{OffsetKind, apply_offset, apply_offset_with_gap};
pub use poly::{Booleans, IntOverlay, Polygon, Polys, contour_contains, nesting_depths};
pub use regions::{region_fills, with_region_fills};
pub use stencil::{BridgeShape, MaterialMap, material_map, stencil_scene};
pub use width::{WIDTH_STEP_MM, WidthTrack, variable_outline};

pub use embed::{Embedding, GRID_SLIDE_MIN, embed};

/// Re-exported so downstream crates name the Progress type of incremental builds.
pub use knotwork_core::Progress;
