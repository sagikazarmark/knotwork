//! Poster tiling. Pure arithmetic.

use alloc::vec::Vec;

use knotwork_geom::kurbo::{Affine, Point, Rect, Size, Vec2};

use crate::paper::Paper;
use crate::spec::TilingSpec;

/// Height reserved at the bottom of the printable area of every page for the
/// scale bar, its label, the tile numbers and the "Print at 100 %"
/// instruction, in mm.
pub const FOOTER_MM: f64 = 20.0;

/// Room kept around the trim rectangle of a tiled page (top, left, right) for
/// crop marks (3 mm offset + 5 mm length) and neighbour arrows, in mm.
pub const TILE_ROOM_MM: f64 = 8.0;

/// Crop-mark length and offset outside the trim, mm.
pub const CROP_MARK_MM: (f64, f64) = (5.0, 3.0);

/// Registration-cross diameter, mm.
pub const REGISTRATION_MM: f64 = 5.0;

/// Where the design goes on an untiled page: the printable area minus the
/// footer when one is drawn (page mm).
pub fn single_area(paper: &Paper, footer: bool) -> Rect {
    let p = paper.printable();
    let f = if footer { FOOTER_MM } else { 0.0 };
    Rect::new(p.x0, p.y0, p.x1, (p.y1 - f).max(p.y0))
}

/// The trim rectangle of a tiled page: the printable area minus the crop-mark
/// room and the footer (page mm).
pub fn tile_area(paper: &Paper) -> Rect {
    let p = paper.printable();
    let r = TILE_ROOM_MM;
    let x0 = p.x0 + r;
    let y0 = p.y0 + r;
    Rect::new(x0, y0, (p.x1 - r).max(x0), (p.y1 - FOOTER_MM).max(y0))
}

/// One tile: which part of the design it shows and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    /// Row, 0-based from the top.
    pub row: u32,
    /// Column, 0-based from the left.
    pub col: u32,
    /// Tile number, 1-based, row-major (the `i` of `"i / N"`).
    pub index: u32,
    /// The part of the design (Scene mm) the tile shows: `P` wide and high.
    pub scene_rect: Rect,
    /// The trim rectangle on the page (page mm); `scene_rect` maps onto it.
    pub trim: Rect,
}

impl Tile {
    /// Scene mm → page mm for this tile (a translation: never a scale).
    pub fn to_page(&self) -> Affine {
        Affine::translate(self.trim.origin() - self.scene_rect.origin())
    }
}

/// The result of [`tile`].
#[derive(Clone, Debug, PartialEq)]
pub struct Tiling {
    /// Tiles in row-major order.
    pub tiles: Vec<Tile>,
    /// Column count.
    pub cols: u32,
    /// Row count.
    pub rows: u32,
    /// The trim size `P` (mm).
    pub area: Size,
    /// Tile pitch `P − o` (mm).
    pub pitch: Size,
    /// Overlap `o` actually used (mm; clamped to at most half the trim).
    pub overlap_mm: f64,
    /// The design bounds tiled (Scene mm).
    pub bounds: Rect,
}

impl Tiling {
    /// The tile at `(row, col)`.
    pub fn get(&self, row: u32, col: u32) -> Option<&Tile> {
        if row < self.rows && col < self.cols { self.tiles.get((row * self.cols + col) as usize) } else { None }
    }

    /// Tile count `N`.
    pub fn len(&self) -> u32 {
        self.cols * self.rows
    }

    /// True when there is no tile (never: at least one).
    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }
}

fn count(d: f64, o: f64, pitch: f64) -> u32 {
    if pitch <= 0.0 || !d.is_finite() {
        return 1;
    }
    let n = libm::ceil((d - o) / pitch - 1e-9);
    if n.is_finite() && n > 1.0 { n.min(f64::from(u32::MAX)) as u32 } else { 1 }
}

/// Splits `bounds` (the drawn design, Scene mm) into tiles for `paper`: `P` =
/// [`tile_area`], `pitch = P − o`,
/// `cols = max(1, ⌈(Dw − o) / pitch.w⌉)`, `rows = max(1, ⌈(Dh − o) / pitch.h⌉)`.
/// Tile `(r, c)` shows `[c·pitch.w, c·pitch.w + Pw] × [r·pitch.h, r·pitch.h + Ph]`
/// offset from `bounds.min`; the last row and column are not shrunk, so
/// neighbours always share an `o`-wide strip. A single tile is centred on the
/// design. `tiling.enabled` is not consulted (the caller decides to tile).
pub fn tile(bounds: Rect, paper: &Paper, tiling: &TilingSpec) -> Tiling {
    let trim = tile_area(paper);
    let (pw, ph) = (trim.width(), trim.height());
    let o = tiling.overlap_mm.max(0.0).min(0.5 * pw.min(ph));
    let pitch = Size::new(pw - o, ph - o);
    let cols = count(bounds.width(), o, pitch.width);
    let rows = count(bounds.height(), o, pitch.height);
    let mut tiles = Vec::with_capacity((cols as usize).saturating_mul(rows as usize).min(1 << 16));
    if cols == 1 && rows == 1 {
        let c = bounds.center();
        let scene_rect = Rect::from_center_size(c, Size::new(pw, ph));
        tiles.push(Tile { row: 0, col: 0, index: 1, scene_rect, trim });
    } else {
        for r in 0..rows {
            for c in 0..cols {
                let origin =
                    Point::new(bounds.x0 + f64::from(c) * pitch.width, bounds.y0 + f64::from(r) * pitch.height);
                let scene_rect = Rect::from_origin_size(origin, Size::new(pw, ph));
                tiles.push(Tile { row: r, col: c, index: r * cols + c + 1, scene_rect, trim });
            }
        }
    }
    Tiling { tiles, cols, rows, area: Size::new(pw, ph), pitch, overlap_mm: o, bounds }
}

/// Registration-cross centres of a tile in Scene mm: on the centre line of
/// every overlap strip the tile shares with a neighbour, at a quarter and
/// three quarters along the seam. Neighbours compute identical points for
/// their shared strip, so the crosses coincide when the tiles are overlaid.
pub fn registration_points(tile: &Tile, tiling: &Tiling) -> Vec<Point> {
    let mut out = Vec::new();
    if tiling.len() <= 1 {
        return out;
    }
    let (o, b, pitch) = (tiling.overlap_mm, tiling.bounds, tiling.pitch);
    let r = tile.scene_rect;
    let seam_x = |c: u32| b.x0 + f64::from(c) * pitch.width + 0.5 * o;
    let seam_y = |row: u32| b.y0 + f64::from(row) * pitch.height + 0.5 * o;
    let along_y = [r.y0 + 0.25 * r.height(), r.y0 + 0.75 * r.height()];
    let along_x = [r.x0 + 0.25 * r.width(), r.x0 + 0.75 * r.width()];
    // Vertical seams: with the left neighbour (strip starts at this tile's
    // left edge) and with the right neighbour (strip starts at its left edge).
    if tile.col > 0 {
        out.extend(along_y.iter().map(|&y| Point::new(seam_x(tile.col), y)));
    }
    if tile.col + 1 < tiling.cols {
        out.extend(along_y.iter().map(|&y| Point::new(seam_x(tile.col + 1), y)));
    }
    if tile.row > 0 {
        out.extend(along_x.iter().map(|&x| Point::new(x, seam_y(tile.row))));
    }
    if tile.row + 1 < tiling.rows {
        out.extend(along_x.iter().map(|&x| Point::new(x, seam_y(tile.row + 1))));
    }
    out
}

/// Which trim edges of a tile have a neighbour: `[top, right, bottom, left]`.
pub fn neighbours(tile: &Tile, tiling: &Tiling) -> [bool; 4] {
    [tile.row > 0, tile.col + 1 < tiling.cols, tile.row + 1 < tiling.rows, tile.col > 0]
}

/// The unit outward normals of `[top, right, bottom, left]` (page mm, +y down).
pub(crate) const EDGE_NORMALS: [Vec2; 4] =
    [Vec2::new(0.0, -1.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(-1.0, 0.0)];
