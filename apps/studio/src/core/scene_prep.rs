//! Shared Scene preparation for canvas and Artifacts. Keep topology, View
//! geometry requirements, installed Zoomorphs and Region geometry in agreement.
//! Callers may retain their own cooperative LayoutBuilder and bounds policy.

use knotwork_core::{Design, Knot};
use knotwork_geom::{Colouring, GeometryMode, LayoutOptions, Purpose, Scene, Style};

/// Apply Design Strand overrides before both layout and colour-slot resolution.
pub fn style(style: &Style, design: &Design) -> Style {
    super::overrides::with_strand_overrides(style, design)
}

/// Complete caller-specific options with the installed glyphs and the View's
/// geometry requirement. Capture this once when starting a cooperative job;
/// capture [`super::packs::glyph_revision`] alongside its Scene key.
pub fn layout_options(forced_true: bool, mut options: LayoutOptions) -> LayoutOptions {
    options.glyphs = super::packs::glyphs();
    geometry_options(forced_true, options)
}

/// Apply the View requirement to options whose glyph library has already been
/// captured by a cooperative job.
pub fn geometry_options(forced_true: bool, mut options: LayoutOptions) -> LayoutOptions {
    if forced_true {
        options.mode = Some(GeometryMode::True);
    }
    options
}

/// Add Region geometry required by colouring or a Region pattern. Run before
/// any canvas-only bounds pinning, and after a LayoutBuilder has finished.
pub fn finish(scene: Scene, style: &Style) -> Scene {
    if matches!(style.colouring, Colouring::Region { .. }) || style.effects.region_pattern.is_some() {
        knotwork_geom::with_region_fills(scene)
    } else {
        scene
    }
}

/// Synchronous counterpart of `style` → `layout_options` → LayoutBuilder →
/// `finish`. `style` must already include the Design's Strand overrides.
pub fn prepare(
    knot: &Knot,
    design: &Design,
    style: &Style,
    purpose: Purpose,
    forced_true: bool,
    options: LayoutOptions,
) -> Result<Scene, knotwork_geom::Error> {
    let options = layout_options(forced_true, options);
    knotwork_geom::layout(knot, design, style, purpose, &options).map(|scene| finish(scene, style))
}
