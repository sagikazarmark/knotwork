//! Page planning for Print and Transfer sheet: which pages, where the
//! design goes on each (a translation, plus the mirror — never a scale except
//! on the page map), and every mark, as `knotwork_render` DisplayItems in page mm.
//! Pure (`no_std + alloc`), so the app's print preview and the PDF emitter
//! share it.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, BezPath, Point, Rect, Shape, Size, Vec2};
use knotwork_geom::{Layer, Rgba, Role, write_path_data};
use knotwork_render::{DisplayItem, LineCap, ResolvedPaint, crop_marks, registration_marks, scale_bar};

use crate::font::{label_width, stroke_label};
use crate::spec::{Labels, PrintSpec, TilingSpec};
use crate::tile::{
    CROP_MARK_MM, EDGE_NORMALS, REGISTRATION_MM, Tile, Tiling, neighbours, registration_points, single_area, tile,
    tile_area,
};

/// Pages beyond which tiling is almost certainly the wrong paper: a
/// Warning above this many pages.
pub const PAGE_WARNING: u32 = 100;

/// Hard limit on pages per Artifact.
pub const PAGE_LIMIT: u32 = 1000;

/// What a page shows.
#[derive(Clone, Debug, PartialEq)]
pub enum PageRole {
    /// The whole design on one page.
    Single,
    /// A thumbnail of the design with the tile grid (page 1 of a tiled print).
    PageMap,
    /// One tile of a tiled print.
    Tile(Tile),
}

/// One planned page.
#[derive(Clone, Debug, PartialEq)]
pub struct PagePlan {
    /// Page size in mm.
    pub size_mm: Size,
    /// What it shows.
    pub role: PageRole,
    /// Scene mm → page mm for the design (translation and optional mirror;
    /// a scale only on the page map).
    pub content: Affine,
    /// Uniform scale in `content` (1 except on the page map); stroke widths
    /// are multiplied by it.
    pub content_scale: f64,
    /// Clip of the design (page mm): the trim of a tile, the map frame.
    pub clip: Option<Rect>,
    /// Marks in page mm, drawn after the design and never mirrored.
    pub marks: Vec<DisplayItem>,
}

/// All pages of a print.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintPlan {
    /// The drawn design rectangle (Scene mm).
    pub drawn: Rect,
    /// True when the design fits one page's design area.
    pub fits_single: bool,
    /// The tiling, when the design is tiled.
    pub tiling: Option<Tiling>,
    /// Pages in order.
    pub pages: Vec<PagePlan>,
}

const MARK_MM: f64 = 0.25;
const NON_TILE_FOOTER_INSET: f64 = 0.0;
const TILE_FOOTER_INSET: f64 = 3.0;

pub(crate) fn item(path: &BezPath, width: f64, cap: LineCap, layer: Layer) -> DisplayItem {
    let mut d = String::new();
    write_path_data(&mut d, path, Vec2::ZERO, 3);
    let bbox = if path.elements().is_empty() { Rect::ZERO } else { path.bounding_box().inflate(width, width) };
    DisplayItem {
        id: None,
        role: Role::Mark,
        layer,
        z: 0,
        group: None,
        path: knotwork_render::DisplayPath::from(d).into(),
        bbox,
        paint: ResolvedPaint::stroke(Rgba::BLACK, width, cap),
        hit: None,
    }
}

pub(crate) fn text(at: Point, s: &str, h: f64) -> DisplayItem {
    item(&stroke_label(at, s, h), (h / 10.0).max(0.2), LineCap::Round, Layer::Marks)
}

/// Text scaled down (from `h`) so it is at most `max_w` wide.
fn fit_text(at: Point, s: &str, h: f64, max_w: f64) -> DisplayItem {
    let w = label_width(s, h);
    let h = if w > max_w && w > 0.0 { (h * max_w / w).max(0.8) } else { h };
    text(at, s, h)
}

/// Scale-bar length for a printable width (50 mm below 110 mm).
pub fn scale_bar_mm(printable_w: f64) -> f64 {
    if printable_w < 110.0 { 50.0 } else { 100.0 }
}

/// The footer under `area` (page mm): scale bar, instruction, numbering.
fn footer(
    out: &mut Vec<DisplayItem>,
    area: Rect,
    printable: Rect,
    inset: f64,
    spec: &PrintSpec,
    labels: &Labels,
    numbers: &[String],
) {
    let f0 = area.y1;
    let x0 = area.x0 + inset;
    let x1 = area.x1 - inset;
    let mut num_w: f64 = 0.0;
    for (k, s) in numbers.iter().enumerate() {
        let w = label_width(s, 3.0);
        num_w = num_w.max(w);
        out.push(text(Point::new(x1 - w, f0 + 8.0 + 4.5 * k as f64), s, 3.0));
    }
    if spec.scale_bar {
        let len = scale_bar_mm(printable.width());
        let label = labels.scale_bar.replace("{n}", &format_len(len));
        out.extend(scale_bar(Point::new(x0, f0 + 5.0), len, 10.0, &label));
    }
    if spec.instruction {
        let avail = (x1 - x0).max(1.0);
        let lines: Vec<&str> = labels.print_at_100.split(" / ").collect();
        let (first, rest) = match lines.split_first() {
            Some((a, r)) if !r.is_empty() => (a.to_string(), r.join(" ")),
            _ => (labels.print_at_100.clone(), String::new()),
        };
        // One or two lines in the footer's second row.
        let mut y = f0 + 15.5;
        if !rest.is_empty() {
            out.push(fit_text(Point::new(x0, y), &first, 2.5, avail));
            y += 3.5;
            out.push(fit_text(Point::new(x0, y), &rest, 2.5, avail));
        } else {
            out.push(fit_text(Point::new(x0, y), &first, 2.5, avail));
        }
    }
}

fn format_len(v: f64) -> String {
    knotwork_geom::format_number(v, 3)
}

fn chevron(mid: Point, n: Vec2) -> BezPath {
    let t = Vec2::new(-n.y, n.x);
    let base = mid + n * 1.5;
    let mut p = BezPath::new();
    p.move_to(base + t * 1.5);
    p.line_to(base + n * 2.0);
    p.line_to(base - t * 1.5);
    p
}

/// Every mark of a tile page in page mm: crop marks,
/// registration crosses on the overlap strips, `"row-col"` and `"i / N"`,
/// neighbour arrows, the scale bar and the instruction. Positions are chosen
/// here and drawn with the `knotwork_render` print helpers.
pub fn page_marks(tile: &Tile, tiling: &Tiling, spec: &PrintSpec, labels: &Labels) -> Vec<DisplayItem> {
    let t = &spec.tiling;
    let trim = tile.trim;
    let printable = spec.paper.printable();
    let mut out = Vec::new();
    if t.crop_marks {
        out.extend(crop_marks(trim, CROP_MARK_MM.0, CROP_MARK_MM.1));
    }
    if t.registration {
        let to_page = tile.to_page();
        let centres: Vec<Point> = registration_points(tile, tiling).into_iter().map(|p| to_page * p).collect();
        let mut reg = registration_marks(&centres, REGISTRATION_MM);
        for m in &mut reg {
            m.layer = Layer::Marks;
        }
        out.extend(reg);
    }
    let mut numbers = Vec::new();
    if t.numbering {
        numbers.push(
            labels.tile.replace("{row}", &(tile.row + 1).to_string()).replace("{col}", &(tile.col + 1).to_string()),
        );
        numbers.push(labels.page_of.replace("{i}", &tile.index.to_string()).replace("{n}", &tiling.len().to_string()));
        let mids = [
            Point::new(trim.center().x, trim.y0),
            Point::new(trim.x1, trim.center().y),
            Point::new(trim.center().x, trim.y1),
            Point::new(trim.x0, trim.center().y),
        ];
        let mut p = BezPath::new();
        for ((has, mid), n) in neighbours(tile, tiling).iter().zip(mids).zip(EDGE_NORMALS) {
            if *has {
                p.extend(chevron(mid, n));
            }
        }
        if !p.elements().is_empty() {
            out.push(item(&p, MARK_MM, LineCap::Butt, Layer::Marks));
        }
    }
    footer(&mut out, trim, printable, TILE_FOOTER_INSET, spec, labels, &numbers);
    out
}

/// Marks of an untiled page: the footer under the design area.
pub(crate) fn single_marks(area: Rect, spec: &PrintSpec, labels: &Labels) -> Vec<DisplayItem> {
    let mut out = Vec::new();
    footer(&mut out, area, spec.paper.printable(), NON_TILE_FOOTER_INSET, spec, labels, &[]);
    out
}

/// The page map: heading, the design scaled into the frame, the tile grid
/// and tile labels, and the footer.
fn page_map(drawn: Rect, tiling: &Tiling, spec: &PrintSpec, labels: &Labels, mirror: Affine) -> PagePlan {
    let paper = &spec.paper;
    let area = single_area(paper, true);
    let heading = 8.0;
    let frame = Rect::new(area.x0, area.y0 + heading, area.x1, area.y1 - 2.0);
    // The whole tiled extent, so the grid fits too.
    let extent = tiling.tiles.iter().fold(drawn, |r, t| r.union(t.scene_rect));
    let s = (frame.width() / extent.width().max(1e-9)).min(frame.height() / extent.height().max(1e-9));
    let s = if s.is_finite() && s > 0.0 { s } else { 1.0 };
    let placed = Size::new(extent.width() * s, extent.height() * s);
    let origin = Point::new(frame.center().x - 0.5 * placed.width, frame.y0 + 0.5 * (frame.height() - placed.height));
    let to_map = Affine::translate(origin.to_vec2()) * Affine::scale(s) * Affine::translate(-extent.origin().to_vec2());
    let mut marks = vec![text(Point::new(area.x0, area.y0 + 4.0), &labels.page_map, 4.0)];
    let mut grid = BezPath::new();
    let mut tile_labels = Vec::new();
    for t in &tiling.tiles {
        let r = to_map.transform_rect_bbox(t.scene_rect);
        grid.extend(r.to_path(0.1));
        let label = labels.tile.replace("{row}", &(t.row + 1).to_string()).replace("{col}", &(t.col + 1).to_string());
        let h = (0.25 * r.height().min(r.width())).clamp(1.5, 8.0);
        let w = label_width(&label, h);
        tile_labels.push(text(Point::new(r.center().x - 0.5 * w, r.center().y + 0.5 * h), &label, h));
    }
    marks.push(item(&grid, MARK_MM, LineCap::Butt, Layer::Marks));
    marks.extend(tile_labels);
    footer(&mut marks, area, paper.printable(), NON_TILE_FOOTER_INSET, spec, labels, &[]);
    PagePlan {
        size_mm: paper.size(),
        role: PageRole::PageMap,
        content: to_map * mirror,
        content_scale: s,
        clip: Some(frame),
        marks,
    }
}

/// True when `drawn` fits `area` (1 µm tolerance).
pub(crate) fn fits(drawn: Size, area: Size) -> bool {
    drawn.width <= area.width + 1e-3 && drawn.height <= area.height + 1e-3
}

/// Reflection about the vertical centre line of `drawn`.
pub(crate) fn mirror_about(drawn: Rect) -> Affine {
    Affine::new([-1.0, 0.0, 0.0, 1.0, drawn.x0 + drawn.x1, 0.0])
}

/// Plans the pages for a design whose drawn rectangle is `drawn` (Scene mm):
/// one page when it fits the design area (printable area minus the footer)
/// or tiling is off; otherwise the [`tile`]s, preceded by a page map when
/// `tiling.page_map` and there is more than one tile.
pub fn plan_print(drawn: Rect, spec: &PrintSpec, labels: &Labels) -> PrintPlan {
    let paper = &spec.paper;
    let footer_on = spec.scale_bar || spec.instruction;
    let area = single_area(paper, footer_on);
    let fits_single = fits(drawn.size(), area.size());
    let mirror = if spec.mirror { mirror_about(drawn) } else { Affine::IDENTITY };
    if fits_single || !spec.tiling.enabled {
        let content = Affine::translate(area.center() - drawn.center()) * mirror;
        let page = PagePlan {
            size_mm: paper.size(),
            role: PageRole::Single,
            content,
            content_scale: 1.0,
            clip: None,
            marks: single_marks(area, spec, labels),
        };
        return PrintPlan { drawn, fits_single, tiling: None, pages: vec![page] };
    }
    let tiling = tile(drawn, paper, &spec.tiling);
    let mut pages = Vec::new();
    if tiling.len() > PAGE_LIMIT {
        return PrintPlan { drawn, fits_single, tiling: Some(tiling), pages };
    }
    if spec.tiling.page_map && tiling.len() > 1 {
        pages.push(page_map(drawn, &tiling, spec, labels, mirror));
    }
    for t in &tiling.tiles {
        pages.push(PagePlan {
            size_mm: paper.size(),
            role: PageRole::Tile(t.clone()),
            content: t.to_page() * mirror,
            content_scale: 1.0,
            clip: Some(t.trim),
            marks: page_marks(t, &tiling, spec, labels),
        });
    }
    PrintPlan { drawn, fits_single, tiling: Some(tiling), pages }
}

/// Page count a plan would have, without building marks.
pub(crate) fn page_count(drawn: Rect, spec: &PrintSpec) -> (bool, u32) {
    let area = single_area(&spec.paper, spec.scale_bar || spec.instruction);
    let fits_single = fits(drawn.size(), area.size());
    if fits_single || !spec.tiling.enabled {
        return (fits_single, 1);
    }
    let t = tile(drawn, &spec.paper, &spec.tiling);
    let map = u32::from(spec.tiling.page_map && t.len() > 1);
    (fits_single, t.len().saturating_add(map))
}

/// The usable tile area is positive.
pub(crate) fn tile_area_ok(spec: &PrintSpec, t: &TilingSpec) -> bool {
    let a = tile_area(&spec.paper);
    a.width() > t.overlap_mm.max(0.0) && a.height() > t.overlap_mm.max(0.0) && a.width() > 0.0 && a.height() > 0.0
}
