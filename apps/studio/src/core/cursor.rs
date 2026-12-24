//! The keyboard Pivot cursor: a virtual focus on the brick lattice of
//! interior Pivots with a remembered goal column.

use knotwork_core::{GridSource, Pivot};

use super::geometry::is_interior;

/// Cursor movement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// ←
    Left,
    /// →
    Right,
    /// ↑
    Up,
    /// ↓
    Down,
    /// Home: first Pivot in the row.
    Home,
    /// End: last Pivot in the row.
    End,
    /// PageUp: five rows up.
    PageUp,
    /// PageDown: five rows down.
    PageDown,
    /// Mod+Home: the first interior Pivot.
    First,
}

/// The cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PivotCursor {
    /// Where it is.
    pub pivot: Pivot,
    /// The column Up/Down try to stay in.
    pub goal_x: i32,
}

impl Default for PivotCursor {
    fn default() -> Self {
        PivotCursor { pivot: Pivot::new(2, 1), goal_x: 2 }
    }
}

/// Row/column of a Pivot as people read it (1-based): row = doubled `y`,
/// column = `⌈x/2⌉`, so `(2, 1)` is "row 1, column 1".
pub fn pivot_row_col(p: Pivot) -> (i32, i32) {
    (p.y, (p.x + 1) / 2)
}

/// The first interior Pivot of a Grid (`(2, 1)` when `cols ≥ 2`).
pub fn first_pivot(g: &GridSource) -> Option<Pivot> {
    let w = 2 * g.cols as i32;
    let h = 2 * g.cell_rows() as i32;
    (1..h).flat_map(|y| (1..w).map(move |x| Pivot::new(x, y))).find(|p| is_interior(g, *p))
}

fn row_pivots(g: &GridSource, y: i32) -> impl Iterator<Item = Pivot> + '_ {
    let w = 2 * g.cols as i32;
    (1..w).map(move |x| Pivot::new(x, y)).filter(|p| is_interior(g, *p))
}

/// The best Pivot in row `y` for a goal column: the nearest, ties to the right.
fn nearest_in_row(g: &GridSource, y: i32, goal_x: i32) -> Option<Pivot> {
    row_pivots(g, y).min_by_key(|p| ((p.x - goal_x).abs(), -p.x))
}

/// The cursor cannot move past the edge of the Grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EdgeOfGrid;

/// Moves the cursor; [`EdgeOfGrid`] at the edge (the cursor stays).
pub fn move_cursor(c: PivotCursor, dir: Dir, g: &GridSource) -> Result<PivotCursor, EdgeOfGrid> {
    let p = c.pivot;
    let h = 2 * g.cell_rows() as i32;
    let set = |pivot: Pivot| PivotCursor { pivot, goal_x: pivot.x };
    let keep = |pivot: Pivot| PivotCursor { pivot, goal_x: c.goal_x };
    match dir {
        Dir::Left | Dir::Right => {
            let q = Pivot::new(if dir == Dir::Left { p.x - 2 } else { p.x + 2 }, p.y);
            if is_interior(g, q) { Ok(set(q)) } else { Err(EdgeOfGrid) }
        }
        Dir::Up | Dir::Down => {
            let y = if dir == Dir::Up { p.y - 1 } else { p.y + 1 };
            let cands = [Pivot::new(p.x - 1, y), Pivot::new(p.x + 1, y)];
            let best = cands
                .into_iter()
                .filter(|q| is_interior(g, *q))
                .min_by_key(|q| ((q.x - c.goal_x).abs(), -q.x))
                .or_else(|| (y > 0 && y < h).then(|| nearest_in_row(g, y, c.goal_x)).flatten());
            best.map(keep).ok_or(EdgeOfGrid)
        }
        Dir::Home => row_pivots(g, p.y).next().map(set).ok_or(EdgeOfGrid),
        Dir::End => row_pivots(g, p.y).last().map(set).ok_or(EdgeOfGrid),
        Dir::PageUp | Dir::PageDown => {
            let y = if dir == Dir::PageUp { (p.y - 5).max(1) } else { (p.y + 5).min(h - 1) };
            if y == p.y {
                return Err(EdgeOfGrid);
            }
            nearest_in_row(g, y, c.goal_x).map(keep).ok_or(EdgeOfGrid)
        }
        Dir::First => first_pivot(g).map(set).ok_or(EdgeOfGrid),
    }
}

/// Brings a cursor back inside a (resized) Grid.
pub fn clamp_cursor(c: PivotCursor, g: &GridSource) -> PivotCursor {
    if is_interior(g, c.pivot) {
        return c;
    }
    let h = 2 * g.cell_rows() as i32;
    let y = c.pivot.y.clamp(1, (h - 1).max(1));
    nearest_in_row(g, y, c.goal_x)
        .or_else(|| first_pivot(g))
        .map(|pivot| PivotCursor { pivot, goal_x: pivot.x })
        .unwrap_or(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::Half;
    use proptest::prelude::*;
    use std::collections::BTreeSet;

    #[test]
    fn goal_column_zigzag() {
        let g = GridSource::new(5, 5);
        let mut c = PivotCursor { pivot: Pivot::new(4, 1), goal_x: 4 };
        c = move_cursor(c, Dir::Down, &g).unwrap();
        assert_eq!(c.pivot, Pivot::new(5, 2), "tie goes right");
        c = move_cursor(c, Dir::Down, &g).unwrap();
        assert_eq!(c.pivot, Pivot::new(4, 3), "stays in the goal column");
        assert_eq!(c.goal_x, 4);
        c = move_cursor(c, Dir::Right, &g).unwrap();
        assert_eq!(c.pivot, Pivot::new(6, 3));
        assert_eq!(c.goal_x, 6);
    }

    #[test]
    fn edges_refuse() {
        let g = GridSource::new(3, 3);
        let c = PivotCursor::default();
        assert!(move_cursor(c, Dir::Up, &g).is_err());
        assert!(move_cursor(c, Dir::Left, &g).is_err());
        assert_eq!(pivot_row_col(c.pivot), (1, 1));
    }

    proptest! {
        /// Every interior Pivot is reachable from (2,1) with arrow keys.
        #[test]
        fn all_reachable(cols in 2u32..14, rows in 1u32..14, half in proptest::bool::ANY) {
            let rows = if half { Half::half_more(rows) } else { Half::int(rows) };
            let g = GridSource::with_rows(cols, rows);
            let Some(first) = first_pivot(&g) else { return Ok(()) };
            let mut seen = BTreeSet::new();
            let mut stack = vec![PivotCursor { pivot: first, goal_x: first.x }];
            while let Some(c) = stack.pop() {
                if !seen.insert(c.pivot) {
                    continue;
                }
                for d in [Dir::Left, Dir::Right, Dir::Up, Dir::Down] {
                    for goal in [c.pivot.x - 1, c.pivot.x, c.pivot.x + 1] {
                        if let Ok(n) = move_cursor(PivotCursor { pivot: c.pivot, goal_x: goal }, d, &g) {
                            stack.push(n);
                        }
                    }
                }
            }
            let w = 2 * cols as i32;
            let h = 2 * g.cell_rows() as i32;
            let all: BTreeSet<Pivot> = (1..h).flat_map(|y| (1..w).map(move |x| Pivot::new(x, y))).filter(|p| is_interior(&g, *p)).collect();
            prop_assert_eq!(seen, all);
        }
    }
}
