//! Box wrap: a Border laid
//! around a box's four sides, printed true scale as a box **net** (lid in the
//! middle, the sides folded out around it, fold lines dashed, the cut outline
//! solid) or as four **strips** with corner marks. Pure page planning
//! (`no_std + alloc`); `print_pdf` / `transfer_pdf` draw it when
//! [`PrintSpec::box_wrap`] is set.
//!
//! The design is one continuous band whose left end is the front-left
//! corner: it runs along the front (`width`), the right side (`depth`), the
//! back and the left side, so a design `2·(width + depth)` long closes on
//! itself at that corner. Side `i` shows the band between `sᵢ` and
//! `sᵢ + lenᵢ` (`s = 0, W, W + D, 2W + D`), centred on the side's height,
//! clipped to the side. Seen from outside the box the band reads left to
//! right on every side, and its top edge is the box's top edge — in the net
//! every side's top edge is the fold against the lid.

use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, Point, Rect, Shape, Size, Vec2};
use knotwork_geom::{Layer, Purpose, Rgba, Role, Scene, write_path_data};
use knotwork_render::{DisplayItem, LineCap, ResolvedPaint};

use crate::font::{label_width, stroke_label};
use crate::paper::{Orientation, Paper, shipped_papers};
use crate::plan::{mirror_about, single_marks};
use crate::report::{CheckCode, FixAction, Measure, Param, Params, Severity, ValidationReport};
use crate::spec::{BoxLayout, BoxWrap, Labels, PrintSpec};
use crate::tile::single_area;
use crate::validate::{fix, issue, mm, params};

/// Tolerance on the band length and height before a Warning, mm.
pub const BOX_TOLERANCE_MM: f64 = 0.5;
/// Dash pattern of fold lines, mm.
pub const FOLD_DASH_MM: [f64; 2] = [3.0, 2.0];
/// Length of a corner mark beyond a strip, mm.
pub const CORNER_MARK_MM: f64 = 4.0;
const MARK_MM: f64 = 0.25;
const LABEL_MM: f64 = 3.0;
const STRIP_GAP_MM: f64 = 6.0;

/// A side of the box, in band order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BoxSide {
    /// Width `W`, band `0 .. W`.
    Front,
    /// Depth `D`, band `W .. W + D`.
    Right,
    /// Width `W`, band `W + D .. 2W + D`.
    Back,
    /// Depth `D`, band `2W + D .. 2W + 2D`.
    Left,
}

impl BoxSide {
    /// The four sides in band order.
    pub const ALL: [BoxSide; 4] = [BoxSide::Front, BoxSide::Right, BoxSide::Back, BoxSide::Left];

    /// Index 0..4 (also into [`Labels::box_sides`]).
    pub const fn index(self) -> usize {
        match self {
            BoxSide::Front => 0,
            BoxSide::Right => 1,
            BoxSide::Back => 2,
            BoxSide::Left => 3,
        }
    }

    /// Start along the band and length, mm.
    pub fn span(self, wrap: &BoxWrap) -> (f64, f64) {
        let (w, d) = (wrap.width_mm, wrap.depth_mm);
        match self {
            BoxSide::Front => (0.0, w),
            BoxSide::Right => (w, d),
            BoxSide::Back => (w + d, w),
            BoxSide::Left => (2.0 * w + d, d),
        }
    }
}

/// One side drawn on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxPlacement {
    /// Which side.
    pub side: BoxSide,
    /// The side's panel on the page (the clip), page mm.
    pub panel: Rect,
    /// Scene mm → page mm (scale, rotation, translation; mirror when set).
    pub content: Affine,
    /// The uniform scale in `content` (stroke widths are multiplied by it).
    pub scale: f64,
}

/// One page of a box wrap.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxPage {
    /// Page size, mm.
    pub size_mm: Size,
    /// The sides on this page.
    pub placements: Vec<BoxPlacement>,
    /// The lid panel (net only), page mm.
    pub lid: Option<Rect>,
    /// Cut outline, fold lines, corner marks, labels and the footer, page mm.
    pub marks: Vec<DisplayItem>,
}

/// A planned box wrap.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxPlan {
    /// Pages in order (one for a net; as many as the strips need).
    pub pages: Vec<BoxPage>,
    /// Scale applied to the design (1 unless `scale_to_fit`).
    pub scale: f64,
    /// Size of what must fit one page: the net, or the largest strip with
    /// its labels and marks, mm.
    pub needed: Size,
    /// True when it fits the page's design area.
    pub fits: bool,
}

fn mark_item(path: &BezPath, width: f64, cap: LineCap, dash: Option<&[f64]>) -> DisplayItem {
    let mut d = String::new();
    write_path_data(&mut d, path, Vec2::ZERO, 3);
    let bbox = if path.elements().is_empty() { Rect::ZERO } else { path.bounding_box().inflate(width, width) };
    let mut paint = ResolvedPaint::stroke(Rgba::BLACK, width, cap);
    paint.dash = dash.map(<[f64]>::to_vec);
    DisplayItem {
        id: None,
        role: Role::Mark,
        layer: Layer::Marks,
        z: 0,
        group: None,
        path: knotwork_render::DisplayPath::from(d).into(),
        bbox,
        paint,
        hit: None,
    }
}

fn text(at: Point, s: &str, h: f64) -> DisplayItem {
    mark_item(&stroke_label(at, s, h), (h / 10.0).max(0.2), LineCap::Round, None)
}

fn centred_text(c: Point, s: &str, h: f64) -> DisplayItem {
    let w = label_width(s, h);
    text(Point::new(c.x - 0.5 * w, c.y + 0.5 * h), s, h)
}

fn poly(points: &[Point], close: bool) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in points.iter().enumerate() {
        if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
    }
    if close {
        p.close_path();
    }
    p
}

/// The design's scale on the box: `perimeter / length` with `scale_to_fit`.
pub fn box_scale(drawn: Rect, wrap: &BoxWrap) -> f64 {
    let l = drawn.width();
    if wrap.scale_to_fit && l > 1e-9 { wrap.perimeter_mm() / l } else { 1.0 }
}

/// Scene mm → band mm (`u` along the band from the front-left corner, `v`
/// down from the box's top edge), with the optional mirror.
fn band(drawn: Rect, wrap: &BoxWrap, k: f64, mirror: bool) -> Affine {
    let m = if mirror { mirror_about(drawn) } else { Affine::IDENTITY };
    Affine::translate((0.0, 0.5 * wrap.height_mm))
        * Affine::scale(k)
        * Affine::translate((-drawn.x0, -drawn.center().y))
        * m
}

fn net_size(wrap: &BoxWrap) -> Size {
    let (w, d, h) = (wrap.width_mm, wrap.depth_mm, wrap.height_mm);
    Size::new(w + 2.0 * h, d + 2.0 * h)
}

/// Side-local (band `u'` from the side's start, `v` down from the top
/// edge) → net mm, for the net layout.
fn net_side(side: BoxSide, wrap: &BoxWrap) -> (Affine, Rect) {
    let (w, d, h) = (wrap.width_mm, wrap.depth_mm, wrap.height_mm);
    match side {
        BoxSide::Front => (Affine::translate((h, h + d)), Rect::new(h, h + d, h + w, 2.0 * h + d)),
        // u' → −y (front to back), v → +x (away from the lid).
        BoxSide::Right => (Affine::new([0.0, -1.0, 1.0, 0.0, h + w, h + d]), Rect::new(h + w, h, 2.0 * h + w, h + d)),
        // u' → −x (right to left), v → −y.
        BoxSide::Back => (Affine::new([-1.0, 0.0, 0.0, -1.0, h + w, h]), Rect::new(h, 0.0, h + w, h)),
        // u' → +y (back to front), v → −x.
        BoxSide::Left => (Affine::new([0.0, 1.0, -1.0, 0.0, h, h]), Rect::new(0.0, h, h, h + d)),
    }
}

fn strip_row_height(wrap: &BoxWrap) -> f64 {
    LABEL_MM + 2.0 + CORNER_MARK_MM + wrap.height_mm + CORNER_MARK_MM
}

/// Plans a box wrap of a design whose drawn rectangle is `drawn` (Scene mm).
pub fn plan_box_wrap(drawn: Rect, spec: &PrintSpec, wrap: &BoxWrap, labels: &Labels) -> BoxPlan {
    let footer = spec.scale_bar || spec.instruction;
    let area = single_area(&spec.paper, footer);
    let k = box_scale(drawn, wrap);
    let b = band(drawn, wrap, k, spec.mirror);
    let size = spec.paper.size();
    let thin = |p: &BezPath| mark_item(p, MARK_MM, LineCap::Butt, None);
    match wrap.layout {
        BoxLayout::Net => {
            let n = net_size(wrap);
            let fits = n.width <= area.width() + 1e-3 && n.height <= area.height() + 1e-3;
            let o = Vec2::new(area.center().x - 0.5 * n.width, area.center().y - 0.5 * n.height);
            let to_page = Affine::translate(o);
            let (w, d, h) = (wrap.width_mm, wrap.depth_mm, wrap.height_mm);
            let mut placements = Vec::new();
            for side in BoxSide::ALL {
                let (local, panel) = net_side(side, wrap);
                let (s0, _) = side.span(wrap);
                placements.push(BoxPlacement {
                    side,
                    panel: panel + o,
                    content: to_page * local * Affine::translate((-s0, 0.0)) * b,
                    scale: k,
                });
            }
            let lid = Rect::new(h, h, h + w, h + d) + o;
            let pt = |x: f64, y: f64| Point::new(x, y) + o;
            let cut = poly(
                &[
                    pt(h, 0.0),
                    pt(h + w, 0.0),
                    pt(h + w, h),
                    pt(2.0 * h + w, h),
                    pt(2.0 * h + w, h + d),
                    pt(h + w, h + d),
                    pt(h + w, 2.0 * h + d),
                    pt(h, 2.0 * h + d),
                    pt(h, h + d),
                    pt(0.0, h + d),
                    pt(0.0, h),
                    pt(h, h),
                ],
                true,
            );
            let mut marks = vec![thin(&cut)];
            marks.push(mark_item(&lid.to_path(0.1), MARK_MM, LineCap::Butt, Some(&FOLD_DASH_MM)));
            // Side names inside the lid, against their fold; the lid's name in the middle.
            let inset = 2.0 + LABEL_MM;
            let names = &labels.box_sides;
            marks.push(centred_text(Point::new(lid.center().x, lid.y1 - inset), &names[0], LABEL_MM));
            marks.push(centred_text(Point::new(lid.center().x, lid.y0 + inset), &names[2], LABEL_MM));
            let side_w = |s: &str| label_width(s, LABEL_MM);
            marks.push(centred_text(
                Point::new(lid.x1 - 2.0 - 0.5 * side_w(&names[1]), lid.center().y),
                &names[1],
                LABEL_MM,
            ));
            marks.push(centred_text(
                Point::new(lid.x0 + 2.0 + 0.5 * side_w(&names[3]), lid.center().y),
                &names[3],
                LABEL_MM,
            ));
            marks.push(centred_text(lid.center(), &names[4], LABEL_MM));
            marks.extend(single_marks(area, spec, labels));
            let page = BoxPage { size_mm: size, placements, lid: Some(lid), marks };
            BoxPlan { pages: vec![page], scale: k, needed: n, fits }
        }
        BoxLayout::Strips => {
            let row_h = strip_row_height(wrap);
            let longest = wrap.width_mm.max(wrap.depth_mm);
            let needed = Size::new(longest, row_h);
            let fits = needed.width <= area.width() + 1e-3 && needed.height <= area.height() + 1e-3;
            let mut pages: Vec<BoxPage> = Vec::new();
            let mut y = area.y0;
            for side in BoxSide::ALL {
                let (s0, len) = side.span(wrap);
                if pages.is_empty() || (y + row_h > area.y1 + 1e-3 && y > area.y0 + 1e-3) {
                    pages.push(BoxPage {
                        size_mm: size,
                        placements: Vec::new(),
                        lid: None,
                        marks: single_marks(area, spec, labels),
                    });
                    y = area.y0;
                }
                let x = area.x0 + (0.5 * (area.width() - len)).max(0.0);
                let top = y + LABEL_MM + 2.0 + CORNER_MARK_MM;
                let panel = Rect::new(x, top, x + len, top + wrap.height_mm);
                let Some(page) = pages.last_mut() else { continue };
                page.placements.push(BoxPlacement {
                    side,
                    panel,
                    content: Affine::translate((x, top)) * Affine::translate((-s0, 0.0)) * b,
                    scale: k,
                });
                page.marks.push(thin(&panel.to_path(0.1)));
                let mut ticks = BezPath::new();
                for cx in [panel.x0, panel.x1] {
                    ticks.move_to((cx, panel.y0 - CORNER_MARK_MM));
                    ticks.line_to((cx, panel.y0));
                    ticks.move_to((cx, panel.y1));
                    ticks.line_to((cx, panel.y1 + CORNER_MARK_MM));
                }
                page.marks.push(thin(&ticks));
                let label = alloc::format!("{} {}", side.index() + 1, labels.box_sides[side.index()]);
                page.marks.push(text(Point::new(panel.x0, y + LABEL_MM), &label, LABEL_MM));
                y += row_h + STRIP_GAP_MM;
            }
            BoxPlan { pages, scale: k, needed, fits }
        }
    }
}

fn fits_on(needed: Size, paper: &Paper, footer: bool) -> bool {
    let a = single_area(paper, footer);
    needed.width <= a.width() + 1e-3 && needed.height <= a.height() + 1e-3
}

/// The box-wrap checks (C05), replacing the page-fit checks of a Print or
/// Transfer sheet when [`PrintSpec::box_wrap`] is set: an Error
/// `box-wrap-invalid` for non-positive dimensions, an Error
/// `box-wrap-page-fit` when the net (or a strip) does not fit the page
/// (fixes RotateToFit, ChoosePaper; the message suggests strips), Warnings
/// `box-wrap-perimeter` (band length ≠ `2(W + D)` by more than 0.5 mm) and
/// `box-wrap-height` (band taller than the sides: clipped).
pub(crate) fn box_report(
    drawn: Rect,
    purpose: Purpose,
    profile: &'static str,
    spec: &PrintSpec,
    wrap: &BoxWrap,
) -> ValidationReport {
    let mut r = ValidationReport::new(purpose, profile, [wrap.perimeter_mm(), wrap.height_mm]);
    let dims = [wrap.width_mm, wrap.depth_mm, wrap.height_mm];
    if dims.iter().any(|v| !(v.is_finite() && *v > 0.0)) {
        r.issues.push(issue(CheckCode::C05, Severity::Error, "box-wrap-invalid", Params::new()));
        r.finish();
        return r;
    }
    let footer = spec.scale_bar || spec.instruction;
    let plan = plan_box_wrap(drawn, spec, wrap, &Labels::default());
    r.summary.pages = plan.pages.len() as u32;
    r.summary.bed_fit = plan.fits;
    if !plan.fits {
        let area = single_area(&spec.paper, footer);
        let mut i = issue(
            CheckCode::C05,
            Severity::Error,
            "box-wrap-page-fit",
            params(&[
                ("w", mm(plan.needed.width)),
                ("h", mm(plan.needed.height)),
                ("avail_w", mm(area.width())),
                ("avail_h", mm(area.height())),
                ("paper", Param::Text(spec.paper.id.to_string())),
                ("layout", Param::Text(String::from(if wrap.layout == BoxLayout::Net { "net" } else { "strips" }))),
            ]),
        );
        let over_w = plan.needed.width / area.width().max(1e-9) >= plan.needed.height / area.height().max(1e-9);
        i.measured = Some(Measure::mm(if over_w { plan.needed.width } else { plan.needed.height }));
        i.limit = Some(Measure::mm(if over_w { area.width() } else { area.height() }));
        let rotated = spec.paper.clone().with_orientation(spec.paper.orientation.flipped());
        if fits_on(plan.needed, &rotated, footer) {
            i.fixes.push(fix(
                "rotate_to_fit",
                "fab-fix-rotate-to-fit",
                Params::new(),
                FixAction::RotateToFit { orientation: rotated.orientation },
            ));
        }
        let mut papers: Vec<&Paper> = shipped_papers().iter().filter(|p| p.id != spec.paper.id).collect();
        papers.sort_by(|a, b| (a.w_mm * a.h_mm).total_cmp(&(b.w_mm * b.h_mm)));
        'outer: for p in papers {
            for o in [Orientation::Portrait, Orientation::Landscape] {
                let cand = p.clone().with_orientation(o).with_margin(spec.paper.margin_mm);
                if fits_on(plan.needed, &cand, footer) {
                    i.fixes.push(fix(
                        "choose_paper",
                        "fab-fix-choose-paper",
                        params(&[("paper", Param::Text(cand.id.to_string()))]),
                        FixAction::ChoosePaper { paper: cand.id.clone(), orientation: o },
                    ));
                    break 'outer;
                }
            }
        }
        r.issues.push(i);
    }
    let k = plan.scale;
    let length = drawn.width() * k;
    if (length - wrap.perimeter_mm()).abs() > BOX_TOLERANCE_MM {
        let mut i = issue(
            CheckCode::C05,
            Severity::Warning,
            "box-wrap-perimeter",
            params(&[("length", mm(length)), ("perimeter", mm(wrap.perimeter_mm()))]),
        );
        i.measured = Some(Measure::mm(length));
        i.limit = Some(Measure::mm(wrap.perimeter_mm()));
        r.issues.push(i);
    }
    let height = drawn.height() * k;
    if height > wrap.height_mm + BOX_TOLERANCE_MM {
        let mut i = issue(
            CheckCode::C05,
            Severity::Warning,
            "box-wrap-height",
            params(&[("height", mm(height)), ("box_height", mm(wrap.height_mm))]),
        );
        i.measured = Some(Measure::mm(height));
        i.limit = Some(Measure::mm(wrap.height_mm));
        r.issues.push(i);
    }
    r.notes.push(Cow::Borrowed("fab-note-box-wrap"));
    if k != 1.0 {
        r.notes.push(Cow::Borrowed("fab-note-box-wrap-scaled"));
    }
    r
}

/// The band of a Scene for a box wrap: its Grid rectangle (the construction
/// dots' extent) when it has one — so a 40-cell Border at 10 mm is exactly
/// 400 mm long — else the drawn rectangle.
pub fn band_rect(scene: &Scene, drawn: Rect) -> Rect {
    let Some(c) = &scene.construction else { return drawn };
    let mut it = c.primary_dots.iter();
    let Some(first) = it.next() else { return drawn };
    let r = it.fold(Rect::from_points(*first, *first), |r, p| r.union_pt(*p));
    if r.width() > 0.0 && r.height() > 0.0 { r } else { drawn }
}

/// The rectangle the page checks measure: the band with a box wrap, else
/// `drawn`.
pub(crate) fn fit_rect(scene: &Scene, drawn: Rect, spec: &PrintSpec) -> Rect {
    if spec.box_wrap.is_some() { band_rect(scene, drawn) } else { drawn }
}
