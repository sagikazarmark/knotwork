//! The Grid tool reducer: a pure state machine from pointer inputs to
//! effects. It never touches the Document; `Commit` effects carry gestures that
//! the session turns into [`Op`](super::ops::Op)s (expanding symmetry orbits).

use knotwork_core::{Break, Cell, GridSource, Pivot};

use super::geometry::{GridFrame, P2, RectMm, is_interior};

/// The active editing tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tool {
    /// Tap cycles a Break, drag paints a run.
    #[default]
    Break,
    /// Paint cells off/on.
    MaskPaint,
    /// Flood-fill a Break-bounded area.
    MaskFlood,
    /// Marquee selection of Pivots.
    Select,
    /// Drag the view.
    Pan,
    /// Measure a distance and angle in mm.
    Measure,
    // --- Free graph ---
    /// Free graph: click empty space to place a vertex.
    AddVertex,
    /// Free graph: click vertices one after another to draw edges; Esc ends.
    EdgeChain,
    /// Free graph: click an edge to cycle its Edge state.
    EdgeState,
    /// Free graph: drag vertices.
    MoveVertex,
    /// Free graph: click a vertex to pin it against Relax.
    Pin,
    // --- sandbox ---
    /// Click a Crossing to toggle its Flip.
    Flip,
    /// Click a strand piece to cut it with a Termination (or remove one).
    Cut,
}

impl Tool {
    /// Tools of the Grid Source only.
    pub const fn is_grid(self) -> bool {
        matches!(self, Tool::Break | Tool::MaskPaint | Tool::MaskFlood | Tool::Select)
    }

    /// Tools of the Free-graph Source only.
    pub const fn is_free(self) -> bool {
        matches!(self, Tool::AddVertex | Tool::EdgeChain | Tool::EdgeState | Tool::MoveVertex | Tool::Pin)
    }

    /// Sandbox tools (any Source, with the sandbox on).
    pub const fn is_sandbox(self) -> bool {
        matches!(self, Tool::Flip | Tool::Cut)
    }

    /// The tool's message id (label; `.tooltip` attribute).
    pub const fn label_id(self) -> &'static str {
        match self {
            Tool::Break => "tool-break",
            Tool::MaskPaint => "tool-mask",
            Tool::MaskFlood => "tool-flood",
            Tool::Select => "tool-select",
            Tool::Pan => "tool-pan",
            Tool::Measure => "tool-measure",
            Tool::AddVertex => "tool-add-vertex",
            Tool::EdgeChain => "tool-edge-chain",
            Tool::EdgeState => "tool-edge-state",
            Tool::MoveVertex => "tool-move",
            Tool::Pin => "tool-pin",
            Tool::Flip => "tool-flip",
            Tool::Cut => "tool-cut",
        }
    }

    /// The canvas CSS class suffix (`tool-…`).
    pub const fn class(self) -> &'static str {
        match self {
            Tool::Break => "break",
            Tool::MaskPaint | Tool::MaskFlood => "mask",
            Tool::Select => "select",
            Tool::Pan => "pan",
            Tool::Measure => "measure",
            Tool::AddVertex => "add-vertex",
            Tool::EdgeChain => "edge-chain",
            Tool::EdgeState => "edge-state",
            Tool::MoveVertex => "move",
            Tool::Pin => "pin",
            Tool::Flip => "flip",
            Tool::Cut => "cut",
        }
    }
}

/// Pointer button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Left / touch / pen tip.
    Primary,
    /// Middle (pans).
    Middle,
    /// Right (clears a Break).
    Secondary,
}

/// What kind of pointer (thresholds and hit radii differ).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PointerKind {
    /// Mouse.
    #[default]
    Mouse,
    /// Touch.
    Touch,
    /// Pen.
    Pen,
}

impl PointerKind {
    /// Drag threshold in px (6 mouse, 10 touch/pen).
    pub fn threshold_px(self) -> f64 {
        match self {
            PointerKind::Mouse => 6.0,
            _ => 10.0,
        }
    }

    /// Pivot hit radius in px given the cell size in px.
    pub fn hit_radius_px(self, cell_px: f64) -> f64 {
        match self {
            PointerKind::Mouse => 12f64.max(0.35 * cell_px),
            PointerKind::Touch => 44f64.max(0.45 * cell_px),
            PointerKind::Pen => 20f64.max(0.35 * cell_px),
        }
    }
}

/// Keyboard modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Mods {
    /// Shift.
    pub shift: bool,
    /// Alt/Option.
    pub alt: bool,
    /// Ctrl or Cmd (`Mod`).
    pub ctrl: bool,
}

/// Drag axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// Horizontal run (paints Horizontal Breaks).
    X,
    /// Vertical run (paints Vertical Breaks).
    Y,
}

impl Axis {
    /// The Break orientation a drag along this axis paints.
    pub fn orient(self) -> Break {
        match self {
            Axis::X => Break::Horizontal,
            Axis::Y => Break::Vertical,
        }
    }
}

/// Reducer state.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum GridTool {
    /// Nothing under the pointer.
    #[default]
    Idle,
    /// Over an editable Pivot.
    Hover {
        /// The Pivot.
        pivot: Pivot,
    },
    /// Primary button down on a Pivot: a tap candidate.
    Pressed {
        /// The Pivot.
        pivot: Pivot,
        /// Where it went down (px).
        down_px: P2,
        /// When (ms).
        t0: f64,
        /// Pointer kind.
        pointer: PointerKind,
    },
    /// Painting a run of Breaks.
    Dragging {
        /// Locked axis.
        axis: Axis,
        /// First Pivot.
        start: Pivot,
        /// Snapped end.
        end: Pivot,
        /// Value painted (decided by the first Pivot).
        value: Break,
        /// The run.
        painted: Vec<Pivot>,
        /// Where it went down (px).
        down_px: P2,
        /// Pointer kind.
        pointer: PointerKind,
    },
    /// Painting Masks.
    MaskPainting {
        /// Masked (true) or unmasked.
        value: bool,
        /// Cells entered so far.
        cells: Vec<Cell>,
    },
    /// Rubber-band selection.
    Marquee {
        /// Start (mm).
        from_mm: P2,
        /// Current (mm).
        to_mm: P2,
        /// Shift: add to the selection.
        add: bool,
        /// Alt: subtract.
        subtract: bool,
    },
    /// Dragging the view.
    Panning {
        /// Last pointer position (px).
        last_px: P2,
    },
}

/// A pointer input in canvas-local px with its list-mm position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Input {
    /// Pointer moved.
    Move {
        /// px
        px: P2,
        /// mm
        mm: P2,
        /// Modifiers.
        mods: Mods,
    },
    /// Button pressed.
    Down {
        /// px
        px: P2,
        /// mm
        mm: P2,
        /// Button.
        button: Button,
        /// Modifiers.
        mods: Mods,
        /// Pointer kind.
        pointer: PointerKind,
        /// Time (ms).
        t_ms: f64,
    },
    /// Button released.
    Up {
        /// px
        px: P2,
        /// mm
        mm: P2,
        /// Modifiers.
        mods: Mods,
        /// Time (ms).
        t_ms: f64,
    },
    /// Pointer left the canvas.
    Leave,
    /// Esc.
    Cancel,
}

/// What the gesture asks the session to write.
#[derive(Clone, Debug, PartialEq)]
pub enum Gesture {
    /// Tap: cycle (Shift: reverse).
    Cycle {
        /// Pivot.
        pivot: Pivot,
        /// Reverse order.
        reverse: bool,
    },
    /// Right-click / Alt+tap: clear.
    Clear {
        /// Pivot.
        pivot: Pivot,
    },
    /// Drag run.
    Paint {
        /// Pivots in the run.
        pivots: Vec<Pivot>,
        /// Value.
        value: Break,
    },
    /// Mask paint.
    Masks {
        /// Cells.
        cells: Vec<Cell>,
        /// Masked.
        value: bool,
    },
    /// Flood fill.
    Flood {
        /// Seed.
        cell: Cell,
        /// Masked.
        on: bool,
        /// Stop at Breaks.
        bounded: bool,
    },
}

/// Reducer outputs.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Hovered Pivot changed.
    SetHover(Option<Pivot>),
    /// Hovered cell (Mask tools).
    HoverCell(Option<Cell>),
    /// Drag ghost: what a commit would write.
    Ghost(Vec<(Pivot, Break)>),
    /// Marquee rectangle (mm).
    MarqueeRect(Option<RectMm>),
    /// Write to the Document.
    Commit(Gesture),
    /// Finish a marquee.
    SelectRect {
        /// Rectangle (mm).
        rect: RectMm,
        /// Add.
        add: bool,
        /// Subtract.
        subtract: bool,
    },
    /// Pan the view by px.
    Pan {
        /// dx
        dx: f64,
        /// dy
        dy: f64,
    },
    /// A drag started (true) or ended (false): LOD drops one level meanwhile.
    Dragging(bool),
}

/// What the reducer may read.
#[derive(Clone, Copy, Debug)]
pub struct Ctx<'a> {
    /// Active tool.
    pub tool: Tool,
    /// The Grid.
    pub grid: &'a GridSource,
    /// Where the Grid is in mm.
    pub frame: &'a GridFrame,
    /// Current px per mm.
    pub px_per_mm: f64,
    /// Space held (temporary Pan).
    pub space_held: bool,
    /// The kind of the hovering pointer (a pen hovers with its own radius).
    pub hover_kind: PointerKind,
}

impl Ctx<'_> {
    /// The editable Pivot under `mm` within the hit radius, if any.
    pub fn hit_pivot(&self, mm: P2, pointer: PointerKind) -> Option<Pivot> {
        let p = self.frame.nearest_pivot(mm);
        let d_px = self.frame.pivot_mm(p).dist(mm) * self.px_per_mm;
        let cell_px = self.frame.cell_mm * self.px_per_mm;
        let voronoi = pointer == PointerKind::Touch && cell_px < 44.0;
        ((voronoi || d_px <= pointer.hit_radius_px(cell_px)) && self.grid.is_user_pivot(p)).then_some(p)
    }

    fn cell(&self, mm: P2) -> Option<Cell> {
        self.frame.cell_at(mm).filter(|c| self.grid.contains(*c))
    }

    fn break_at(&self, p: Pivot) -> Break {
        self.grid.break_at(p)
    }
}

/// The next Break in the tap cycle (Shift reverses: None → Vertical → Horizontal).
pub fn cycle(b: Break, reverse: bool) -> Break {
    if reverse { b.cycle().cycle() } else { b.cycle() }
}

/// The run of a drag: Pivots `(x0 + 2k, y0)` (X) or `(x0, y0 + 2k)` (Y) from
/// `start` to `end`, keeping only editable Pivots.
pub fn run(grid: &GridSource, start: Pivot, end: Pivot, axis: Axis) -> Vec<Pivot> {
    let (a, b) = match axis {
        Axis::X => (start.x, end.x),
        Axis::Y => (start.y, end.y),
    };
    let step = if b >= a { 2 } else { -2 };
    let n = (b - a).abs() / 2;
    (0..=n)
        .map(|k| match axis {
            Axis::X => Pivot::new(a + step * k, start.y),
            Axis::Y => Pivot::new(start.x, a + step * k),
        })
        .filter(|p| grid.is_user_pivot(*p))
        .collect()
}

/// Snaps a pointer to Pivot parity on the locked axis through `start`, clamped
/// to the Grid's interior.
pub fn snap_parity(ctx: &Ctx, mm: P2, axis: Axis, start: Pivot) -> Pivot {
    let d = ctx.frame.doubled(mm);
    let w = 2 * ctx.grid.cols as i32;
    let h = 2 * ctx.grid.cell_rows() as i32;
    let clamp_steps = |from: i32, to: f64, max: i32| {
        let k = ((to - f64::from(from)) / 2.0).round() as i32;
        let mut v = from + 2 * k;
        while v < 1 {
            v += 2;
        }
        while v > max - 1 {
            v -= 2;
        }
        v
    };
    let p = match axis {
        Axis::X => Pivot::new(clamp_steps(start.x, d.x, w), start.y),
        Axis::Y => Pivot::new(start.x, clamp_steps(start.y, d.y, h)),
    };
    if is_interior(ctx.grid, p) { p } else { start }
}

fn clear_all() -> Vec<Effect> {
    vec![Effect::Ghost(Vec::new()), Effect::MarqueeRect(None), Effect::SetHover(None), Effect::HoverCell(None)]
}

fn hover_state(p: Option<Pivot>) -> GridTool {
    match p {
        Some(pivot) => GridTool::Hover { pivot },
        None => GridTool::Idle,
    }
}

/// The reducer: `(state, input) → (state, effects)`.
pub fn reduce(state: &GridTool, input: &Input, ctx: &Ctx) -> (GridTool, Vec<Effect>) {
    use GridTool as S;
    match (state, input) {
        (_, Input::Cancel) => {
            let mut fx = clear_all();
            if matches!(state, S::Dragging { .. } | S::MaskPainting { .. }) {
                fx.push(Effect::Dragging(false));
            }
            (S::Idle, fx)
        }
        (S::Panning { .. }, Input::Leave)
        | (S::Dragging { .. } | S::MaskPainting { .. } | S::Marquee { .. }, Input::Leave) => {
            let mut fx = clear_all();
            fx.push(Effect::Dragging(false));
            (S::Idle, fx)
        }
        (_, Input::Leave) => (S::Idle, clear_all()),

        // ── panning ────────────────────────────────────────────────────
        (S::Panning { last_px }, Input::Move { px, .. }) => {
            (S::Panning { last_px: *px }, vec![Effect::Pan { dx: px.x - last_px.x, dy: px.y - last_px.y }])
        }
        (S::Panning { .. }, Input::Up { mm, .. }) => {
            let p = ctx.hit_pivot(*mm, ctx.hover_kind);
            (hover_state(p), vec![Effect::SetHover(p)])
        }
        (S::Panning { .. }, _) => (state.clone(), Vec::new()),
        (_, Input::Down { px, button, .. }) if *button == Button::Middle || ctx.tool == Tool::Pan || ctx.space_held => {
            (S::Panning { last_px: *px }, vec![Effect::SetHover(None)])
        }

        // ── hover (all tools) ──────────────────────────────────────────
        (S::Idle | S::Hover { .. }, Input::Move { mm, .. }) => match ctx.tool {
            Tool::Break | Tool::Select => {
                let p = ctx.hit_pivot(*mm, ctx.hover_kind);
                (hover_state(p), vec![Effect::SetHover(p)])
            }
            _ => (S::Idle, vec![Effect::HoverCell(ctx.cell(*mm))]),
        },

        // ── Select tool: marquee ───────────────────────────────────────
        (S::Idle | S::Hover { .. }, Input::Down { mm, button: Button::Primary, mods, .. })
            if ctx.tool == Tool::Select =>
        {
            let st = S::Marquee { from_mm: *mm, to_mm: *mm, add: mods.shift, subtract: mods.alt };
            (st, vec![Effect::MarqueeRect(Some(RectMm::from_points(*mm, *mm)))])
        }
        (S::Marquee { from_mm, add, subtract, .. }, Input::Move { mm, .. }) => (
            S::Marquee { from_mm: *from_mm, to_mm: *mm, add: *add, subtract: *subtract },
            vec![Effect::MarqueeRect(Some(RectMm::from_points(*from_mm, *mm)))],
        ),
        (S::Marquee { from_mm, add, subtract, .. }, Input::Up { mm, .. }) => (
            S::Idle,
            vec![
                Effect::MarqueeRect(None),
                Effect::SelectRect { rect: RectMm::from_points(*from_mm, *mm), add: *add, subtract: *subtract },
            ],
        ),

        // ── Mask tools ─────────────────────────────────────────────────
        (S::Idle | S::Hover { .. }, Input::Down { mm, button: Button::Primary, mods, .. })
            if matches!(ctx.tool, Tool::MaskPaint | Tool::MaskFlood) =>
        {
            let Some(cell) = ctx.cell(*mm) else { return (S::Idle, Vec::new()) };
            let on = !ctx.grid.masks.contains(&cell);
            if ctx.tool == Tool::MaskFlood || mods.alt {
                let bounded = !mods.shift;
                return (S::Idle, vec![Effect::Commit(Gesture::Flood { cell, on, bounded })]);
            }
            (
                S::MaskPainting { value: on, cells: vec![cell] },
                vec![Effect::Dragging(true), Effect::HoverCell(Some(cell))],
            )
        }
        (S::MaskPainting { value, cells }, Input::Move { mm, .. }) => {
            let mut cells = cells.clone();
            let hc = ctx.cell(*mm);
            if let Some(c) = hc
                && !cells.contains(&c)
            {
                cells.push(c);
            }
            (S::MaskPainting { value: *value, cells }, vec![Effect::HoverCell(hc)])
        }
        (S::MaskPainting { value, cells }, Input::Up { .. }) => (
            S::Idle,
            vec![Effect::Dragging(false), Effect::Commit(Gesture::Masks { cells: cells.clone(), value: *value })],
        ),

        // ── Break tool ─────────────────────────────────────────────────
        (S::Idle | S::Hover { .. }, Input::Down { mm, button, mods, pointer, t_ms, px }) if ctx.tool == Tool::Break => {
            let Some(p) = ctx.hit_pivot(*mm, *pointer) else { return (S::Idle, vec![Effect::SetHover(None)]) };
            match button {
                Button::Secondary => (S::Hover { pivot: p }, vec![Effect::Commit(Gesture::Clear { pivot: p })]),
                _ if mods.alt => (S::Hover { pivot: p }, vec![Effect::Commit(Gesture::Clear { pivot: p })]),
                _ => (
                    S::Pressed { pivot: p, down_px: *px, t0: *t_ms, pointer: *pointer },
                    vec![Effect::SetHover(Some(p))],
                ),
            }
        }
        (S::Pressed { pivot, t0, down_px, pointer }, Input::Up { px, mods, t_ms, .. }) => {
            let tap = t_ms - t0 <= 700.0 && px.dist(*down_px) <= pointer.threshold_px();
            let fx = if tap {
                vec![Effect::Commit(Gesture::Cycle { pivot: *pivot, reverse: mods.shift })]
            } else {
                Vec::new()
            };
            (S::Hover { pivot: *pivot }, fx)
        }
        (S::Pressed { pivot, down_px, pointer, .. }, Input::Move { px, mm, .. }) => {
            let (dx, dy) = (px.x - down_px.x, px.y - down_px.y);
            if dx.hypot(dy) <= pointer.threshold_px() {
                return (state.clone(), Vec::new());
            }
            let axis = if dx.abs() >= dy.abs() { Axis::X } else { Axis::Y };
            let value = if ctx.break_at(*pivot) == axis.orient() { Break::None } else { axis.orient() };
            let end = snap_parity(ctx, *mm, axis, *pivot);
            let painted = run(ctx.grid, *pivot, end, axis);
            let ghost = painted.iter().map(|p| (*p, value)).collect();
            (
                S::Dragging { axis, start: *pivot, end, value, painted, down_px: *down_px, pointer: *pointer },
                vec![Effect::Dragging(true), Effect::Ghost(ghost)],
            )
        }
        (S::Dragging { axis, start, value, down_px, pointer, .. }, Input::Move { px, mm, .. }) => {
            if px.dist(*down_px) <= pointer.threshold_px() {
                // Back near the start: the axis unlocks.
                return (
                    S::Pressed { pivot: *start, down_px: *down_px, t0: f64::NEG_INFINITY, pointer: *pointer },
                    vec![Effect::Ghost(Vec::new())],
                );
            }
            let end = snap_parity(ctx, *mm, *axis, *start);
            let painted = run(ctx.grid, *start, end, *axis);
            let ghost = painted.iter().map(|p| (*p, *value)).collect();
            (
                S::Dragging {
                    axis: *axis,
                    start: *start,
                    end,
                    value: *value,
                    painted,
                    down_px: *down_px,
                    pointer: *pointer,
                },
                vec![Effect::Ghost(ghost)],
            )
        }
        (S::Dragging { end, value, painted, .. }, Input::Up { .. }) => (
            S::Hover { pivot: *end },
            vec![
                Effect::Ghost(Vec::new()),
                Effect::Dragging(false),
                Effect::Commit(Gesture::Paint { pivots: painted.clone(), value: *value }),
            ],
        ),

        // ── anything else is ignored ───────────────────────────────────
        (S::Idle | S::Hover { .. }, Input::Down { .. } | Input::Up { .. }) => (state.clone(), Vec::new()),
        (S::Pressed { .. } | S::Dragging { .. } | S::MaskPainting { .. } | S::Marquee { .. }, Input::Down { .. }) => {
            (state.clone(), Vec::new())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::Half;
    use proptest::prelude::*;

    const PX: f64 = 4.0; // px per mm

    fn frame(g: &GridSource) -> GridFrame {
        GridFrame { origin: P2::new(5.0, 5.0), cell_mm: 10.0, cols: g.cols, rows: g.cell_rows() }
    }

    fn ctx<'a>(g: &'a GridSource, f: &'a GridFrame, tool: Tool) -> Ctx<'a> {
        Ctx { tool, grid: g, frame: f, px_per_mm: PX, space_held: false, hover_kind: PointerKind::Mouse }
    }

    fn at(f: &GridFrame, p: Pivot) -> (P2, P2) {
        let mm = f.pivot_mm(p);
        (P2::new(mm.x * PX, mm.y * PX), mm)
    }

    fn down(f: &GridFrame, p: Pivot, mods: Mods) -> Input {
        let (px, mm) = at(f, p);
        Input::Down { px, mm, button: Button::Primary, mods, pointer: PointerKind::Mouse, t_ms: 0.0 }
    }

    fn up(f: &GridFrame, p: Pivot, mods: Mods) -> Input {
        let (px, mm) = at(f, p);
        Input::Up { px, mm, mods, t_ms: 100.0 }
    }

    fn mv(f: &GridFrame, p: Pivot) -> Input {
        let (px, mm) = at(f, p);
        Input::Move { px, mm, mods: Mods::default() }
    }

    fn commits(fx: &[Effect]) -> Vec<Gesture> {
        fx.iter().filter_map(|e| if let Effect::Commit(g) = e { Some(g.clone()) } else { None }).collect()
    }

    #[test]
    fn tap_cycles_and_shift_reverses() {
        let g = GridSource::new(4, 4);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let p = Pivot::new(3, 2);
        let (s, _) = reduce(&GridTool::Idle, &mv(&f, p), &c);
        assert_eq!(s, GridTool::Hover { pivot: p });
        let (s, _) = reduce(&s, &down(&f, p, Mods::default()), &c);
        let (_, fx) = reduce(&s, &up(&f, p, Mods::default()), &c);
        assert_eq!(commits(&fx), vec![Gesture::Cycle { pivot: p, reverse: false }]);
        let shift = Mods { shift: true, ..Mods::default() };
        let (s, _) = reduce(&GridTool::Hover { pivot: p }, &down(&f, p, shift), &c);
        let (_, fx) = reduce(&s, &up(&f, p, shift), &c);
        assert_eq!(commits(&fx), vec![Gesture::Cycle { pivot: p, reverse: true }]);
        assert_eq!(cycle(Break::None, false), Break::Horizontal);
        assert_eq!(cycle(Break::Horizontal, false), Break::Vertical);
        assert_eq!(cycle(Break::Vertical, false), Break::None);
        assert_eq!(cycle(Break::None, true), Break::Vertical);
        assert_eq!(cycle(Break::Vertical, true), Break::Horizontal);
        assert_eq!(cycle(Break::Horizontal, true), Break::None);
    }

    #[test]
    fn border_pivots_are_not_hit() {
        let g = GridSource::new(4, 4);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let (s, fx) = reduce(&GridTool::Idle, &mv(&f, Pivot::new(0, 1)), &c);
        assert_eq!(s, GridTool::Idle);
        assert_eq!(fx, vec![Effect::SetHover(None)]);
    }

    #[test]
    fn drag_paints_with_parity_snap() {
        let g = GridSource::new(6, 6);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let start = Pivot::new(2, 3);
        let (s, _) = reduce(&GridTool::Hover { pivot: start }, &down(&f, start, Mods::default()), &c);
        // Move to a point between Pivots on the X axis; snaps to x = 2 + 2k.
        let mm = f.at(7, 3);
        let mm = P2::new(mm.x + 1.2, mm.y + 2.0);
        let (s, fx) = reduce(&s, &Input::Move { px: P2::new(mm.x * PX, mm.y * PX), mm, mods: Mods::default() }, &c);
        let GridTool::Dragging { axis, painted, value, .. } = &s else { panic!("{s:?}") };
        assert_eq!(*axis, Axis::X);
        assert_eq!(*value, Break::Horizontal);
        assert_eq!(painted, &vec![Pivot::new(2, 3), Pivot::new(4, 3), Pivot::new(6, 3), Pivot::new(8, 3)]);
        assert!(fx.iter().any(|e| matches!(e, Effect::Ghost(g) if g.len() == 4)));
        let (s, fx) = reduce(&s, &up(&f, Pivot::new(8, 3), Mods::default()), &c);
        assert_eq!(s, GridTool::Hover { pivot: Pivot::new(8, 3) });
        assert_eq!(commits(&fx), vec![Gesture::Paint { pivots: painted.clone(), value: Break::Horizontal }]);
    }

    #[test]
    fn drag_from_same_orientation_erases() {
        let mut g = GridSource::new(6, 6);
        g.breaks.insert(Pivot::new(3, 2), Break::Vertical);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let start = Pivot::new(3, 2);
        let (s, _) = reduce(&GridTool::Idle, &down(&f, start, Mods::default()), &c);
        let (s, _) = reduce(&s, &mv(&f, Pivot::new(3, 8)), &c);
        let GridTool::Dragging { axis: Axis::Y, value: Break::None, painted, .. } = &s else { panic!("{s:?}") };
        assert_eq!(painted.len(), 4);
    }

    #[test]
    fn esc_cancels_drag_without_commit() {
        let g = GridSource::new(6, 6);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let (s, _) = reduce(&GridTool::Idle, &down(&f, Pivot::new(2, 1), Mods::default()), &c);
        let (s, _) = reduce(&s, &mv(&f, Pivot::new(8, 1)), &c);
        let (s, fx) = reduce(&s, &Input::Cancel, &c);
        assert_eq!(s, GridTool::Idle);
        assert!(commits(&fx).is_empty());
    }

    #[test]
    fn right_click_clears() {
        let g = GridSource::new(4, 4);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let (px, mm) = at(&f, Pivot::new(2, 1));
        let input = Input::Down {
            px,
            mm,
            button: Button::Secondary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let (_, fx) = reduce(&GridTool::Idle, &input, &c);
        assert_eq!(commits(&fx), vec![Gesture::Clear { pivot: Pivot::new(2, 1) }]);
    }

    #[test]
    fn mask_paint_and_flood() {
        let mut g = GridSource::new(4, 4);
        g.masks.insert(Cell::new(1, 1));
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::MaskPaint);
        let mm = f.at(1, 1); // centre of cell (0,0)
        let d = Input::Down {
            px: P2::new(mm.x * PX, mm.y * PX),
            mm,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let (s, _) = reduce(&GridTool::Idle, &d, &c);
        let mm2 = f.at(3, 1);
        let (s, _) =
            reduce(&s, &Input::Move { px: P2::new(mm2.x * PX, mm2.y * PX), mm: mm2, mods: Mods::default() }, &c);
        let (_, fx) = reduce(&s, &Input::Up { px: P2::default(), mm: mm2, mods: Mods::default(), t_ms: 1.0 }, &c);
        assert_eq!(commits(&fx), vec![Gesture::Masks { cells: vec![Cell::new(0, 0), Cell::new(1, 0)], value: true }]);
        // Erase decided by the first cell: starting on a masked cell unmasks.
        let mm3 = f.at(3, 3);
        let d = Input::Down {
            px: P2::default(),
            mm: mm3,
            button: Button::Primary,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let (s, _) = reduce(&GridTool::Idle, &d, &c);
        assert_eq!(s, GridTool::MaskPainting { value: false, cells: vec![Cell::new(1, 1)] });
        // Alt+click floods.
        let alt = Mods { alt: true, ..Mods::default() };
        let d = Input::Down {
            px: P2::default(),
            mm,
            button: Button::Primary,
            mods: alt,
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let (_, fx) = reduce(&GridTool::Idle, &d, &c);
        assert_eq!(commits(&fx), vec![Gesture::Flood { cell: Cell::new(0, 0), on: true, bounded: true }]);
    }

    #[test]
    fn marquee_selects_rect() {
        let g = GridSource::new(4, 4);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Select);
        let a = f.at(0, 0);
        let b = f.at(4, 4);
        let shift = Mods { shift: true, ..Mods::default() };
        let (s, _) = reduce(
            &GridTool::Idle,
            &Input::Down {
                px: P2::default(),
                mm: a,
                button: Button::Primary,
                mods: shift,
                pointer: PointerKind::Mouse,
                t_ms: 0.0,
            },
            &c,
        );
        let (s, _) = reduce(&s, &Input::Move { px: P2::default(), mm: b, mods: Mods::default() }, &c);
        let (s, fx) = reduce(&s, &Input::Up { px: P2::default(), mm: b, mods: Mods::default(), t_ms: 0.0 }, &c);
        assert_eq!(s, GridTool::Idle);
        assert!(fx.contains(&Effect::SelectRect { rect: RectMm::from_points(a, b), add: true, subtract: false }));
    }

    #[test]
    fn pan_by_middle_button() {
        let g = GridSource::new(4, 4);
        let f = frame(&g);
        let c = ctx(&g, &f, Tool::Break);
        let d = Input::Down {
            px: P2::new(10.0, 10.0),
            mm: P2::default(),
            button: Button::Middle,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        };
        let (s, _) = reduce(&GridTool::Idle, &d, &c);
        let (_, fx) = reduce(&s, &Input::Move { px: P2::new(15.0, 7.0), mm: P2::default(), mods: Mods::default() }, &c);
        assert_eq!(fx, vec![Effect::Pan { dx: 5.0, dy: -3.0 }]);
    }

    proptest! {
        /// Any drag yields Pivots on one line (same y for X, same x for Y), all of
        /// Pivot parity and editable.
        #[test]
        fn drags_stay_on_axis(cols in 2u32..12, rows in 2u32..12, sx in 0i32..30, sy in 0i32..30, ex in -5.0f64..130.0, ey in -5.0f64..130.0) {
            let g = GridSource::with_rows(cols, Half::int(rows));
            let f = frame(&g);
            let c = ctx(&g, &f, Tool::Break);
            let start = f.nearest_pivot(P2::new(5.0 + f64::from(sx % (2 * cols as i32)) * 5.0, 5.0 + f64::from(sy % (2 * rows as i32)) * 5.0));
            prop_assume!(g.is_user_pivot(start));
            let (s, _) = reduce(&GridTool::Idle, &down(&f, start, Mods::default()), &c);
            let mm = P2::new(ex, ey);
            let (s, _) = reduce(&s, &Input::Move { px: P2::new(mm.x * PX, mm.y * PX), mm, mods: Mods::default() }, &c);
            if let GridTool::Dragging { axis, painted, .. } = s {
                prop_assert!(!painted.is_empty());
                for p in &painted {
                    prop_assert!(p.has_pivot_parity());
                    prop_assert!(g.is_user_pivot(*p));
                    match axis {
                        Axis::X => prop_assert_eq!(p.y, start.y),
                        Axis::Y => prop_assert_eq!(p.x, start.x),
                    }
                }
            }
        }
    }
}
