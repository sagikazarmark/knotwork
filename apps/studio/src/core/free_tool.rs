//! The pointer reducer of the Free-graph and sandbox tools (the same reducer
//! pattern as the Grid tool): hover, tap → click, drag
//! a vertex (Move tool), pan. Pure; hit-testing is the caller's (a closure
//! over the Free graph or the sandbox sites) and the session turns clicks
//! into commands.

use knotwork_core::{FreeVertex, FreeVertexId};

use super::free::FreeHit;
use super::geometry::P2;
use super::grid_tool::{Button, Input, Mods, PointerKind, Tool};
use super::sandbox::SandboxHit;

/// What a click can land on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A Free-graph vertex or edge.
    Free(FreeHit),
    /// A Crossing or strand piece (sandbox tools).
    Sandbox(SandboxHit),
}

/// Reducer state.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum ClickTool {
    /// Nothing pressed.
    #[default]
    Idle,
    /// A button is down: a click unless it becomes a drag.
    Pressed {
        /// What was under the pointer.
        hit: Option<Hit>,
        /// Where it went down (px).
        down_px: P2,
        /// Where it went down (list mm).
        at: P2,
        /// Pointer kind.
        pointer: PointerKind,
        /// The secondary button (deletes).
        secondary: bool,
    },
    /// Dragging a vertex (Move tool); the Document shows it live.
    Dragging {
        /// The vertex.
        vertex: FreeVertexId,
        /// The vertex before the drag (restored on Esc).
        origin: FreeVertex,
        /// Vertex − pointer at the press, list mm.
        grab: P2,
    },
    /// Dragging the view.
    Panning {
        /// Last pointer position (px).
        last_px: P2,
    },
}

/// What the reducer may read.
pub struct ClickCtx<'a> {
    /// Active tool.
    pub tool: Tool,
    /// Space is held (temporary Pan).
    pub space_held: bool,
    /// Hit-test at a list-mm point for a pointer kind.
    pub hit: &'a dyn Fn(P2, PointerKind) -> Option<Hit>,
    /// A vertex's list-mm position and data (drags).
    pub vertex: &'a dyn Fn(FreeVertexId) -> Option<(P2, FreeVertex)>,
}

/// Reducer outputs.
#[derive(Clone, Debug, PartialEq)]
pub enum ClickEffect {
    /// The hovered element changed (or not).
    Hover(Option<Hit>),
    /// A tap: the tool acts on `hit` (or on empty space at `at`, list mm).
    Click {
        /// What was hit at the press.
        hit: Option<Hit>,
        /// Where (list mm).
        at: P2,
        /// Modifiers at release.
        mods: Mods,
        /// Secondary button.
        secondary: bool,
    },
    /// Move the dragged vertex to `to` (list mm, before snapping).
    DragTo {
        /// The vertex.
        vertex: FreeVertexId,
        /// Target, list mm.
        to: P2,
    },
    /// The drag ended: commit one command, or restore `origin`.
    DragEnd {
        /// The vertex.
        vertex: FreeVertexId,
        /// Where it started.
        origin: FreeVertex,
        /// Commit (pointer up) or cancel (Esc, leaving the canvas).
        commit: bool,
    },
    /// Pan the view by px.
    Pan {
        /// dx
        dx: f64,
        /// dy
        dy: f64,
    },
    /// A drag started or ended (LOD drops one level meanwhile).
    Dragging(bool),
}

/// The reducer: `(state, input) → (state, effects)`.
pub fn reduce(state: &ClickTool, input: &Input, ctx: &ClickCtx) -> (ClickTool, Vec<ClickEffect>) {
    use ClickEffect as E;
    use ClickTool as S;
    match (state, input) {
        (S::Dragging { vertex, origin, .. }, Input::Cancel | Input::Leave) => (
            S::Idle,
            vec![E::DragEnd { vertex: *vertex, origin: *origin, commit: false }, E::Dragging(false), E::Hover(None)],
        ),
        (S::Panning { .. }, Input::Cancel | Input::Leave) => (S::Idle, vec![E::Dragging(false), E::Hover(None)]),
        (_, Input::Cancel | Input::Leave) => (S::Idle, vec![E::Hover(None)]),

        (S::Panning { last_px }, Input::Move { px, .. }) => {
            (S::Panning { last_px: *px }, vec![E::Pan { dx: px.x - last_px.x, dy: px.y - last_px.y }])
        }
        (S::Panning { .. }, Input::Up { mm, .. }) => {
            (S::Idle, vec![E::Dragging(false), E::Hover((ctx.hit)(*mm, PointerKind::Mouse))])
        }
        (S::Panning { .. }, Input::Down { .. }) => (state.clone(), Vec::new()),

        (S::Idle, Input::Move { mm, .. }) => (S::Idle, vec![E::Hover((ctx.hit)(*mm, PointerKind::Mouse))]),
        (S::Idle, Input::Down { px, mm, button, pointer, .. }) => {
            if *button == Button::Middle || ctx.space_held || (ctx.tool == Tool::Pan && *button == Button::Primary) {
                return (S::Panning { last_px: *px }, vec![E::Dragging(true), E::Hover(None)]);
            }
            let hit = (ctx.hit)(*mm, *pointer);
            (
                S::Pressed { hit, down_px: *px, at: *mm, pointer: *pointer, secondary: *button == Button::Secondary },
                vec![E::Hover(hit)],
            )
        }
        (S::Idle, Input::Up { .. }) => (S::Idle, Vec::new()),

        (S::Pressed { hit, down_px, at, pointer, secondary }, Input::Move { px, mm, .. }) => {
            if px.dist(*down_px) <= pointer.threshold_px() || *secondary || ctx.tool != Tool::MoveVertex {
                return (state.clone(), Vec::new());
            }
            let Some(Hit::Free(FreeHit::Vertex(v))) = hit else { return (state.clone(), Vec::new()) };
            let Some((p, data)) = (ctx.vertex)(*v) else { return (state.clone(), Vec::new()) };
            let grab = P2::new(p.x - at.x, p.y - at.y);
            (
                S::Dragging { vertex: *v, origin: data, grab },
                vec![E::Dragging(true), E::DragTo { vertex: *v, to: P2::new(mm.x + grab.x, mm.y + grab.y) }],
            )
        }
        (S::Pressed { hit, at, secondary, .. }, Input::Up { mm, mods, .. }) => (
            S::Idle,
            vec![
                E::Click { hit: *hit, at: *at, mods: *mods, secondary: *secondary },
                E::Hover((ctx.hit)(*mm, PointerKind::Mouse)),
            ],
        ),
        (S::Pressed { .. }, Input::Down { .. }) => (state.clone(), Vec::new()),

        (S::Dragging { vertex, grab, .. }, Input::Move { mm, .. }) => {
            (state.clone(), vec![E::DragTo { vertex: *vertex, to: P2::new(mm.x + grab.x, mm.y + grab.y) }])
        }
        (S::Dragging { vertex, origin, .. }, Input::Up { .. }) => {
            (S::Idle, vec![E::DragEnd { vertex: *vertex, origin: *origin, commit: true }, E::Dragging(false)])
        }
        (S::Dragging { .. }, Input::Down { .. }) => (state.clone(), Vec::new()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use knotwork_core::FreeEdgeId;

    fn mv(x: f64) -> Input {
        Input::Move { px: P2::new(x * 4.0, 0.0), mm: P2::new(x, 0.0), mods: Mods::default() }
    }

    fn down(x: f64, button: Button) -> Input {
        Input::Down {
            px: P2::new(x * 4.0, 0.0),
            mm: P2::new(x, 0.0),
            button,
            mods: Mods::default(),
            pointer: PointerKind::Mouse,
            t_ms: 0.0,
        }
    }

    fn up(x: f64) -> Input {
        Input::Up { px: P2::new(x * 4.0, 0.0), mm: P2::new(x, 0.0), mods: Mods::default(), t_ms: 0.0 }
    }

    fn hit(at: P2, _: PointerKind) -> Option<Hit> {
        if at.x.abs() < 1.0 {
            Some(Hit::Free(FreeHit::Vertex(FreeVertexId(0))))
        } else if (at.x - 10.0).abs() < 1.0 {
            Some(Hit::Free(FreeHit::Edge(FreeEdgeId(0))))
        } else {
            None
        }
    }

    fn vertex(_: FreeVertexId) -> Option<(P2, FreeVertex)> {
        Some((P2::new(0.5, 0.0), FreeVertex { pos: [0.5, 0.0], pinned: false }))
    }

    fn run(tool: Tool, inputs: &[Input]) -> Vec<ClickEffect> {
        let ctx = ClickCtx { tool, space_held: false, hit: &hit, vertex: &vertex };
        let mut s = ClickTool::Idle;
        let mut out = Vec::new();
        for i in inputs {
            let (n, fx) = reduce(&s, i, &ctx);
            s = n;
            out.extend(fx);
        }
        out
    }

    #[test]
    fn tap_is_a_click_on_what_was_pressed() {
        let fx = run(Tool::EdgeState, &[mv(10.0), down(10.0, Button::Primary), up(10.2)]);
        assert!(fx.contains(&ClickEffect::Hover(Some(Hit::Free(FreeHit::Edge(FreeEdgeId(0)))))));
        assert!(
            fx.iter().any(|e| matches!(
                e,
                ClickEffect::Click { hit: Some(Hit::Free(FreeHit::Edge(_))), secondary: false, .. }
            ))
        );
        let fx = run(Tool::AddVertex, &[down(30.0, Button::Secondary), up(30.0)]);
        assert!(fx.iter().any(|e| matches!(e, ClickEffect::Click { hit: None, secondary: true, .. })));
    }

    #[test]
    fn move_tool_drags_a_vertex_and_esc_cancels() {
        let fx = run(Tool::MoveVertex, &[down(0.0, Button::Primary), mv(5.0), mv(8.0), up(8.0)]);
        assert!(fx.contains(&ClickEffect::DragTo { vertex: FreeVertexId(0), to: P2::new(8.5, 0.0) }));
        assert!(fx.iter().any(|e| matches!(e, ClickEffect::DragEnd { commit: true, .. })));
        assert!(!fx.iter().any(|e| matches!(e, ClickEffect::Click { .. })), "a drag is not a click");
        let fx = run(Tool::MoveVertex, &[down(0.0, Button::Primary), mv(5.0), Input::Cancel]);
        assert!(fx.iter().any(|e| matches!(e, ClickEffect::DragEnd { commit: false, .. })));
        // Other tools do not drag vertices: the release is still a click.
        let fx = run(Tool::EdgeChain, &[down(0.0, Button::Primary), mv(5.0), up(5.0)]);
        assert!(fx.iter().any(|e| matches!(e, ClickEffect::Click { .. })));
    }

    #[test]
    fn pan_with_the_middle_button() {
        let fx = run(Tool::AddVertex, &[down(0.0, Button::Middle), mv(2.0), up(2.0)]);
        assert!(fx.contains(&ClickEffect::Pan { dx: 8.0, dy: 0.0 }));
        assert!(!fx.iter().any(|e| matches!(e, ClickEffect::Click { .. })));
    }
}
