//! Applying an offered [`Fix`].
//!
//! Fab never mutates a Design: a fix that changes the Design — scale
//! to legal, widen the Gap — comes back as a [`DesignDelta`] for the caller to
//! apply upstream and re-lay-out; a fix that changes export settings comes
//! back as new [`ExportSettings`]; a fix that edits the stencil geometry
//! (add a Bridge, merge an Island) comes back as the new [`StencilGeometry`]
//! together with the settings that reproduce it (the edit is recorded in
//! [`StencilSpec::edits`], so a later [`crate::export`] cuts the same thing).

use alloc::borrow::Cow;
use alloc::boxed::Box;

use knotwork_geom::kurbo::Point;
use knotwork_geom::{Quantity, Scene, StrokeStyle, Style, Unit};

use crate::material::Material;
use crate::paper::Paper;
use crate::profile::{KerfMode, Profile, default_profile};
use crate::report::{Fix, FixAction};
use crate::settings::{CncSpec, ExportSettings, LaserSpec, StencilSpec};
use crate::spec::{PrintSpec, TilingSpec};
use crate::stencil::{BuildError, MatTiling, StencilEdit, StencilGeometry, arr, build, island_point, pt};

/// A change to the Design the caller applies upstream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DesignDelta {
    /// Scale the whole Design uniformly by `s` (> 1): cell pitch, Width, Gap
    /// and outlines — "enlarge, don't thin".
    Scale {
        /// Factor.
        s: f64,
    },
    /// Set the Gap (per side) to `to_mm` at one Crossing, or everywhere.
    Gap {
        /// The Crossing; `None` = every Crossing.
        crossing: Option<u32>,
        /// New Gap, mm.
        to_mm: f64,
    },
}

fn scale_q(q: &mut Quantity, s: f64) {
    match q.unit {
        Unit::Mm | Unit::In | Unit::Pt | Unit::Px { .. } => q.value *= s,
        Unit::CellRatio | Unit::WidthRatio | Unit::Stitch => {}
    }
}

impl DesignDelta {
    /// Applies the delta to a Grid Design's Style. `Scale` makes every length
    /// exactly `s` times what the Style resolved to: cell pitch, Width, Gap and
    /// kerb widths are rewritten in mm (a Width-ratio kerb is otherwise clamped
    /// to 0.2–0.6 mm by layout and would not scale, so a Bridge `g + o` would
    /// fall short), and absolute turn and cusp radii are multiplied. `Gap` sets
    /// the Style's Gap in mm — a per-Crossing Gap is applied to every Crossing,
    /// since the Style has no per-Crossing Gap (the result is never narrower).
    /// Free graphs also need their vertex positions scaled by `s`, which is the
    /// caller's (it owns the Source). Returns false when the delta is not
    /// finite, would shrink something, or the Style does not resolve.
    pub fn apply_to_style(&self, style: &mut Style) -> bool {
        match *self {
            DesignDelta::Scale { s } => {
                if !(s.is_finite() && s >= 1.0) {
                    return false;
                }
                let Ok(r) = knotwork_geom::resolve_style(style, knotwork_geom::Purpose::CutStencil) else {
                    return false;
                };
                style.cell = Quantity::mm(r.cell_mm * s);
                style.width = Quantity::mm(r.width_mm * s);
                style.gap = Quantity::mm(r.gap_mm * s);
                let mut kerbs = r.outline_mm.iter().map(|o| Quantity::mm(o * s));
                match &mut style.stroke {
                    StrokeStyle::Ribbon { outline } => {
                        if let (Some(k), Some(q)) = (outline, kerbs.next()) {
                            k.width = q;
                        }
                    }
                    StrokeStyle::DoubleLine { kerb, separator } => {
                        if let Some(q) = kerbs.next() {
                            kerb.width = q;
                        }
                        if let Some(k) = separator {
                            scale_q(&mut k.width, s);
                        }
                    }
                    StrokeStyle::Stacked { outlines } => {
                        for k in outlines.iter_mut() {
                            match kerbs.next() {
                                Some(q) => k.width = q,
                                None => scale_q(&mut k.width, s),
                            }
                        }
                    }
                    StrokeStyle::Centreline { width_mm } => *width_mm *= s,
                }
                if let Some(knotwork_geom::CurveFamily::ArcLine(al)) = &mut style.family {
                    scale_q(&mut al.turn_radius, s);
                }
                if let knotwork_geom::Cusp::Round { r } = &mut style.cusp {
                    scale_q(r, s);
                }
                true
            }
            DesignDelta::Gap { to_mm, .. } => {
                if !(to_mm.is_finite() && to_mm >= 0.0) {
                    return false;
                }
                style.gap = Quantity::mm(to_mm);
                true
            }
        }
    }
}

/// A stencil geometry edit and the settings that reproduce it.
#[derive(Clone, Debug, PartialEq)]
pub struct FabGeometry {
    /// The stencil after the edit.
    pub stencil: StencilGeometry,
    /// The settings with the edit recorded in `stencil.edits`.
    pub settings: ExportSettings,
}

/// What applying a fix gives the caller.
#[derive(Clone, Debug, PartialEq)]
pub enum FixOutcome {
    /// New export settings; re-validate with them.
    Settings(Box<ExportSettings>),
    /// A stencil geometry edit (Add Bridge, Merge Island).
    Geometry(Box<FabGeometry>),
    /// A Design change for the caller to apply upstream and re-lay-out.
    DesignEdit(DesignDelta),
    /// The fix cannot be applied here; the Fluent id says why
    /// (`fab-fix-needs-caller` for Profile/Material switches the caller owns,
    /// `fab-fix-not-applicable` otherwise).
    Unapplicable(Cow<'static, str>),
}

/// Applies a fix with the Purpose's default Profile and no Material; see [`apply_fix_for`].
pub fn apply_fix(fix: &Fix, scene: &Scene, settings: &ExportSettings) -> FixOutcome {
    apply_fix_for(fix, scene, default_profile(scene.purpose), None, settings)
}

fn with(settings: &ExportSettings, f: impl FnOnce(&mut ExportSettings)) -> FixOutcome {
    let mut s = settings.clone();
    f(&mut s);
    FixOutcome::Settings(Box::new(s))
}

fn stencil_spec(s: &mut ExportSettings) -> &mut StencilSpec {
    s.stencil.get_or_insert_with(StencilSpec::default)
}

fn not_applicable() -> FixOutcome {
    FixOutcome::Unapplicable(Cow::Borrowed("fab-fix-not-applicable"))
}

/// Applies a fix of a Validation report: never panics, whatever the
/// fix. `profile` and `material` are the export's (stencil geometry edits
/// rebuild the stencil with them).
pub fn apply_fix_for(
    fix: &Fix,
    scene: &Scene,
    profile: &Profile,
    material: Option<&Material>,
    settings: &ExportSettings,
) -> FixOutcome {
    match fix.action {
        FixAction::ScaleToLegal { s, .. } if s.is_finite() && s >= 1.0 => {
            FixOutcome::DesignEdit(DesignDelta::Scale { s })
        }
        FixAction::WidenGap { crossing, to_mm } if to_mm.is_finite() && to_mm >= 0.0 => {
            FixOutcome::DesignEdit(DesignDelta::Gap { crossing: Some(crossing), to_mm })
        }
        FixAction::WidenGapAll { to_mm } if to_mm.is_finite() && to_mm >= 0.0 => {
            FixOutcome::DesignEdit(DesignDelta::Gap { crossing: None, to_mm })
        }
        FixAction::AddBridge { island, at, width_mm } => {
            island_edit(scene, profile, material, settings, island, |isl| {
                let to = pt(at);
                let from = nearest_on(&isl.polygon, to).unwrap_or(isl.centroid);
                StencilEdit::AddBridge { from: arr(from), to: at, width_mm }
            })
        }
        FixAction::MergeIsland { island } => island_edit(scene, profile, material, settings, island, |isl| {
            StencilEdit::MergeIsland { at: [island_point(isl).x, island_point(isl).y] }
        }),
        FixAction::SimplifyPaths { tol_mm } if tol_mm.is_finite() && tol_mm > 0.0 => {
            with(settings, |s| stencil_spec(s).simplify_mm = Some(tol_mm))
        }
        FixAction::SetPencilOffset { mm } if mm.is_finite() && mm >= 0.0 => {
            with(settings, |s| stencil_spec(s).pencil_offset_mm = Some(mm))
        }
        FixAction::SetFrameMargin { mm } if mm.is_finite() && mm > 0.0 => {
            // The Frame is geom's: the caller re-lays-out with this margin.
            with(settings, |s| stencil_spec(s).frame_margin_mm = mm)
        }
        FixAction::SplitPages | FixAction::EnableTiling => match scene.purpose {
            knotwork_geom::Purpose::CutStencil => {
                with(settings, |s| stencil_spec(s).mat_tiling = Some(MatTiling::default()))
            }
            knotwork_geom::Purpose::Print | knotwork_geom::Purpose::TransferSheet => with(settings, |s| {
                let p = s.print.get_or_insert_with(PrintSpec::default);
                p.tiling = TilingSpec::on();
                if let Some(t) = &mut s.transfer {
                    t.print.tiling = TilingSpec::on();
                }
            }),
            _ => not_applicable(),
        },
        FixAction::ChoosePaper { ref paper, orientation } => match Paper::preset(paper) {
            Some(p) => with(settings, |s| {
                let p = p.with_orientation(orientation);
                s.print.get_or_insert_with(PrintSpec::default).paper = p.clone();
                if let Some(t) = &mut s.transfer {
                    t.print.paper = p;
                }
            }),
            None => not_applicable(),
        },
        FixAction::RotateToFit { orientation } => match scene.purpose {
            knotwork_geom::Purpose::Print | knotwork_geom::Purpose::TransferSheet => with(settings, |s| {
                let pr = s.print.get_or_insert_with(PrintSpec::default);
                pr.paper = pr.paper.clone().with_orientation(orientation);
            }),
            // Turning a cut job is the caller's (it owns the placement on the bed).
            _ => FixOutcome::Unapplicable(Cow::Borrowed("fab-fix-needs-caller")),
        },
        FixAction::SetKerfMode { ref mode } => {
            let m = match mode.as_ref() {
                "baked" => KerfMode::Baked,
                "cam" => KerfMode::Cam,
                "none" => KerfMode::None,
                _ => return not_applicable(),
            };
            with(settings, |s| s.laser.get_or_insert_with(LaserSpec::default).kerf = Some(m))
        }
        FixAction::ReduceDepth { bit_deg } if bit_deg.is_finite() && bit_deg > 0.0 && bit_deg < 180.0 => {
            with(settings, |s| s.cnc.get_or_insert_with(CncSpec::default).bit_deg = bit_deg)
        }
        FixAction::SwitchProfile { .. } | FixAction::SwitchMaterial { .. } => {
            FixOutcome::Unapplicable(Cow::Borrowed("fab-fix-needs-caller"))
        }
        _ => not_applicable(),
    }
}

/// The point of a polygon set's boundary nearest to `to` (sampled every 0.1 mm).
fn nearest_on(p: &knotwork_geom::Polys, to: Point) -> Option<Point> {
    let mut best: Option<(f64, Point)> = None;
    for g in &p.polygons {
        for c in g.contours() {
            let n = c.len();
            for i in 0..n {
                let (a, b) = (c[i], c[(i + 1) % n]);
                let ab = b - a;
                let l2 = ab.hypot2();
                let t = if l2 > 0.0 { ((to - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
                let q = a + ab * t;
                let d = (q - to).hypot();
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, q));
                }
            }
        }
    }
    best.map(|b| b.1)
}

/// Records a stencil edit for the Island `id` of the current (edited)
/// stencil and rebuilds it.
fn island_edit(
    scene: &Scene,
    profile: &Profile,
    material: Option<&Material>,
    settings: &ExportSettings,
    id: u32,
    edit: impl FnOnce(&crate::stencil::Island) -> StencilEdit,
) -> FixOutcome {
    let spec = settings.stencil.clone().unwrap_or_default();
    let current = match build(scene, &spec, material, profile, false) {
        Ok(g) => g,
        Err(_) => return not_applicable(),
    };
    let Some(isl) = current.islands.iter().find(|i| i.id == id) else {
        return FixOutcome::Unapplicable(Cow::Borrowed("fab-fix-island-gone"));
    };
    let mut s = settings.clone();
    stencil_spec(&mut s).edits.push(edit(isl));
    let spec = s.stencil.clone().unwrap_or_default();
    let geom = match build(scene, &spec, material, profile, true) {
        Ok(g) => g,
        Err(BuildError::OffsetRefused { .. }) => match build(scene, &spec, material, profile, false) {
            Ok(g) => g,
            Err(_) => return not_applicable(),
        },
        Err(_) => return not_applicable(),
    };
    FixOutcome::Geometry(Box::new(FabGeometry { stencil: geom, settings: s }))
}
