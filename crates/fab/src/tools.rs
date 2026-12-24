//! Tool-aware constraint presets: the hand or machine tool a
//! Design will be worked with, and check **K01** that compares the Scene with
//! it.
//!
//! A [`Tool`] carries what limits the work, each value graded like a
//! Material's (most shipped values are based on workshop practice, so `U`): the
//! narrowest Ribbon it can work (`min_width_mm`), the narrowest Gap /
//! space between parallel cuts (`min_gap_mm` — a beveller's foot, a V-tool's
//! breathing room), and the tightest inside radius it follows cleanly
//! (`min_radius_mm` — a swivel knife tears the grain below ≈ 3 mm, a gouge
//! cannot follow a concave curve tighter than its sweep).
//!
//! **K01** (Warning — tools are worked by hand and the limits are soft, so
//! nothing blocks an export): one issue per violated limit, with the
//! measured value and the limit, located at the tightest point for radii. The
//! radius measured is that of the *inner ribbon edge* — the line a knife or
//! gouge actually follows — `r = 1/|κ| − w/2` from the Centreline's curvature
//! `κ`, sampled 16 times per curve segment; corners where segments meet at an
//! angle (Pointed Cusps, stop cuts) are not radii and are skipped. Fixes
//! follow "enlarge, don't thin": `ScaleToLegal` first, then
//! `WidenGapAll` for a narrow Gap; never a narrower ribbon.

use alloc::borrow::Cow;
use alloc::string::ToString;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{ParamCurve, ParamCurveCurvature, PathSeg, Point};
use knotwork_geom::{Role, Scene};

use crate::material::{Confidence, Graded, GradedMm};
use crate::report::{CheckCode, FixAction, Issue, Location, Measure, Param, Severity, round3};
use crate::validate::{fix, issue, mm, params};

/// What kind of tool a [`Tool`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum ToolKind {
    /// Leather swivel knife (cuts the ribbon edges; beveller follows).
    SwivelKnife,
    /// Leather beveller.
    Beveller,
    /// Woodcarving V-tool (parting tool).
    VTool,
    /// Woodcarving gouge.
    Gouge,
    /// Chip-carving knife.
    ChipKnife,
    /// Pyrography (wood-burning) pen.
    PyrographyPen,
    /// CNC V-bit.
    VBit,
    /// Anything else.
    Other,
}

impl ToolKind {
    /// Every kind, in declaration order.
    pub const ALL: [ToolKind; 8] = [
        ToolKind::SwivelKnife,
        ToolKind::Beveller,
        ToolKind::VTool,
        ToolKind::Gouge,
        ToolKind::ChipKnife,
        ToolKind::PyrographyPen,
        ToolKind::VBit,
        ToolKind::Other,
    ];

    /// The preset-file spelling (`"swivel_knife"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            ToolKind::SwivelKnife => "swivel_knife",
            ToolKind::Beveller => "beveller",
            ToolKind::VTool => "v_tool",
            ToolKind::Gouge => "gouge",
            ToolKind::ChipKnife => "chip_knife",
            ToolKind::PyrographyPen => "pyrography_pen",
            ToolKind::VBit => "v_bit",
            ToolKind::Other => "other",
        }
    }

    /// Parses the preset-file spelling.
    pub fn parse(s: &str) -> Option<ToolKind> {
        ToolKind::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

/// A tool preset: the limits a hand or machine tool puts on a Design.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Tool {
    /// Bare id for shipped presets (`"swivel_knife"`).
    pub id: Cow<'static, str>,
    /// Display name.
    pub label: Cow<'static, str>,
    /// Kind.
    pub kind: ToolKind,
    /// Cutting width (V-tool or gouge width, blade width, nib), mm.
    pub width_mm: Option<f64>,
    /// Included angle of a V-tool or V-bit, degrees.
    pub angle_deg: Option<f64>,
    /// Narrowest Ribbon the tool can work.
    pub min_width_mm: Option<GradedMm>,
    /// Narrowest Gap (space between parallel cuts).
    pub min_gap_mm: Option<GradedMm>,
    /// Tightest inside radius of a ribbon edge it follows cleanly.
    pub min_radius_mm: Option<GradedMm>,
    /// Fluent ids of notes (`fab-note-tool-oak`).
    pub notes: Cow<'static, [Cow<'static, str>]>,
}

const fn u(mm: f64) -> Option<GradedMm> {
    Some(Graded::new(mm, Confidence::Unverified))
}

const fn c(mm: f64) -> Option<GradedMm> {
    Some(Graded::new(mm, Confidence::Convention))
}

#[allow(clippy::too_many_arguments)]
const fn tool(
    id: &'static str,
    label: &'static str,
    kind: ToolKind,
    width_mm: Option<f64>,
    angle_deg: Option<f64>,
    min_width_mm: Option<GradedMm>,
    min_gap_mm: Option<GradedMm>,
    min_radius_mm: Option<GradedMm>,
    notes: &'static [Cow<'static, str>],
) -> Tool {
    Tool {
        id: Cow::Borrowed(id),
        label: Cow::Borrowed(label),
        kind,
        width_mm,
        angle_deg,
        min_width_mm,
        min_gap_mm,
        min_radius_mm,
        notes: Cow::Borrowed(notes),
    }
}

static TOOLS: [Tool; 6] = [
    // Leatherwork: strand ≥ ~6 mm, gap between parallel cuts =
    // bevel width 2–2.5 mm, inside radius ≥ ~3 mm (all the owner's guesses).
    tool(
        "swivel_knife",
        "Swivel knife with 2 mm beveller (veg-tan leather)",
        ToolKind::SwivelKnife,
        Some(6.35),
        None,
        u(6.0),
        u(2.0),
        u(3.0),
        &[Cow::Borrowed("fab-note-tool-case-leather")],
    ),
    tool("beveller_3", "Leather beveller, 3 mm face", ToolKind::Beveller, Some(3.0), None, None, c(3.0), None, &[]),
    // Wood carving: gap ≥ 2.5 mm in lime, ≥ 3.5 mm in oak.
    tool(
        "v_tool_60_6",
        "V-tool 60° × 6 mm (lime)",
        ToolKind::VTool,
        Some(6.0),
        Some(60.0),
        None,
        u(2.5),
        u(3.0),
        &[Cow::Borrowed("fab-note-tool-oak-gap")],
    ),
    tool("gouge_8", "Gouge 8 mm", ToolKind::Gouge, Some(8.0), None, u(8.0), None, u(4.0), &[]),
    tool("gouge_6", "Gouge 6 mm", ToolKind::Gouge, Some(6.0), None, u(6.0), None, u(3.0), &[]),
    tool(
        "pyrography_pen",
        "Pyrography pen, writing nib",
        ToolKind::PyrographyPen,
        Some(0.5),
        None,
        None,
        u(1.0),
        u(1.0),
        &[],
    ),
];

/// The shipped tool presets: `swivel_knife`, `beveller_3`,
/// `v_tool_60_6`, `gouge_8`, `gouge_6`, `pyrography_pen`.
pub fn shipped_tools() -> &'static [Tool] {
    &TOOLS
}

/// A shipped tool by id.
pub fn shipped_tool(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.id == id)
}

/// The tightest inner-edge radius of the Scene's Centrelines (`1/|κ| − w/2`,
/// clamped at 0) and where it occurs; `None` when every Centreline is
/// straight.
pub fn min_inner_radius(scene: &Scene) -> Option<(f64, Point)> {
    let half = if scene.width_mm.is_finite() { 0.5 * scene.width_mm.max(0.0) } else { 0.0 };
    let mut best: Option<(f64, Point)> = None;
    for it in scene.items.iter().filter(|i| i.role == Role::Centreline) {
        for seg in it.path.segments() {
            let curvature = |t: f64| match seg {
                PathSeg::Line(_) => 0.0,
                PathSeg::Quad(q) => q.curvature(t),
                PathSeg::Cubic(c) => c.curvature(t),
            };
            for k in 0..=16 {
                let t = f64::from(k) / 16.0;
                let kappa = curvature(t).abs();
                if !(kappa.is_finite() && kappa > 1e-9) {
                    continue;
                }
                let r = (1.0 / kappa - half).max(0.0);
                if best.is_none_or(|(b, _)| r < b) {
                    best = Some((r, seg.eval(t)));
                }
            }
        }
    }
    best
}

fn scale(s: f64, scene: &Scene) -> crate::report::Fix {
    let s = libm::ceil(s * 1000.0) / 1000.0;
    let b = scene.bounds;
    let new = [round3(b.width() * s), round3(b.height() * s)];
    fix(
        "scale_to_legal",
        "fab-fix-scale-to-legal",
        params(&[("s", Param::Number(s)), ("w", mm(new[0])), ("h", mm(new[1]))]),
        FixAction::ScaleToLegal { s, new_size_mm: new },
    )
}

/// Check K01: the Scene against a tool's limits (see the module docs). Pure,
/// never panics; an empty list when everything is within the limits.
pub fn tool_issues(scene: &Scene, tool: &Tool) -> Vec<Issue> {
    let mut out = Vec::new();
    let name = || Param::Text(tool.id.to_string());
    let w = scene.width_mm;
    if let Some(min) = tool.min_width_mm.as_ref().map(|g| g.value)
        && w.is_finite()
        && w < min - 1e-9
    {
        let mut i = issue(
            CheckCode::K01,
            Severity::Warning,
            "fab-k01-width",
            params(&[("tool", name()), ("width", mm(w)), ("min", mm(min))]),
        );
        i.measured = Some(Measure::mm(w));
        i.limit = Some(Measure::mm(min));
        if w > 0.0 {
            i.fixes.push(scale(min / w, scene));
        }
        out.push(i);
    }
    let g = scene.gap_mm;
    if let Some(min) = tool.min_gap_mm.as_ref().map(|g| g.value)
        && g.is_finite()
        && g < min - 1e-9
        && !scene.crossings.is_empty()
    {
        let mut i = issue(
            CheckCode::K01,
            Severity::Warning,
            "fab-k01-gap",
            params(&[("tool", name()), ("gap", mm(g)), ("min", mm(min))]),
        );
        i.measured = Some(Measure::mm(g));
        i.limit = Some(Measure::mm(min));
        if g > 0.0 {
            i.fixes.push(scale(min / g, scene));
        }
        i.fixes.push(fix(
            "widen_gap_all",
            "fab-fix-widen-gap-all",
            params(&[("gap", mm(min))]),
            FixAction::WidenGapAll { to_mm: round3(min) },
        ));
        out.push(i);
    }
    if let Some(min) = tool.min_radius_mm.as_ref().map(|g| g.value)
        && let Some((r, at)) = min_inner_radius(scene)
        && r < min - 1e-9
    {
        let mut i = issue(
            CheckCode::K01,
            Severity::Warning,
            "fab-k01-radius",
            params(&[("tool", name()), ("radius", mm(r)), ("min", mm(min))]),
        );
        i.location = Location::Point { at: [round3(at.x), round3(at.y)] };
        i.measured = Some(Measure::mm(r));
        i.limit = Some(Measure::mm(min));
        // Scaling by s grows the edge radius r = R − w/2 to s·r.
        if r > 0.0 {
            i.fixes.push(scale(min / r, scene));
        }
        out.push(i);
    }
    out
}
