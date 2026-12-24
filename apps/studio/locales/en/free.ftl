# Knotwork Studio — Free graph, sandbox, Validity explanation and construction
# playback, English. Terms follow CONTEXT.md. `$state` is an
# Edge state key: cross | flip | wall-along | wall-across.

## Free-graph tools

tool-add-vertex = Add vertex
    .touch = Tap empty space to place a vertex.
    .tooltip = Click empty space to place a vertex (V)
tool-edge-chain = Edge chain
    .touch = Tap vertices to connect them or empty space for a new vertex. Tap End edge chain to finish.
    .tooltip = Click vertices one after another to draw edges; click empty space for a new vertex; Esc ends the chain (E)
tool-edge-state = Edge state
    .touch = Tap an edge to cycle through its Edge states.
    .tooltip = Click an edge to cycle its Edge state: Cross, Wall-along, Wall-across (Flip too in the sandbox); Shift reverses (T)
tool-move = Move
    .touch = Drag a vertex to move it.
    .tooltip = Drag a vertex; arrow keys move the focused vertex by 1 mm, Shift by 10 mm (O)
tool-pin = Pin
    .touch = Tap a vertex to pin or unpin it. Relax leaves pinned vertices in place.
    .tooltip = Click a vertex to pin it so that Relax leaves it in place (K)
free-panel = Free graph
free-counts = { $vertices ->
        [one] { $vertices } vertex
       *[other] { $vertices } vertices
    }, { $edges ->
        [one] { $edges } edge
       *[other] { $edges } edges
    }
free-relax = Relax
    .tooltip = Spread the unpinned vertices evenly without changing the knot (Shift+R)
free-snap = Snap to 5 mm
free-show-graph = Show the graph
free-pin = Pin vertex
free-unpin = Unpin vertex
free-delete = Delete
free-end-chain = End edge chain
free-focus-none = Nothing in focus — press ] for the first vertex.
free-focus-vertex = In focus: vertex { $n }
free-focus-edge = In focus: edge { $n }
free-keys = Keys
free-keys-help = ] and [ move the focus between vertices and edges; Enter applies the tool; A adds a vertex at the centre; C joins the focused vertex to the Edge chain; arrows move a vertex; Delete removes; Shift+R relaxes; right-click deletes.
free-refuse-crosses = Not drawn: the edge would cross another edge. Knotwork Studio needs a planar drawing.
free-refuse-through-vertex = Not drawn: an edge would pass through a vertex.
free-refuse-too-close = Not placed: too close to another vertex.
free-refuse-loop = Not drawn: an edge needs two different vertices.
free-refuse-parallel = Not drawn: these two vertices already have three edges.
free-refuse-missing = That vertex or edge no longer exists.
free-refuse-relax = Relax would make edges cross or change the knot; nothing moved. Pin or move a vertex first.
status-free-vertex = Vertex { $n }{ $pinned ->
        [true] {" "}(pinned)
       *[false] {""}
    }
status-free-edge = Edge { $n } · { $state ->
        [cross] Cross
        [flip] Flip
        [wall-along] Wall-along
       *[wall-across] Wall-across
    }

## History labels

history-free-add-vertex = Vertex { $n } added
history-free-add-edge = Edge from vertex { $a } to vertex { $b }
history-free-state = Edge { $n }: { $state ->
        [cross] Cross
        [flip] Flip
        [wall-along] Wall-along
       *[wall-across] Wall-across
    }
history-free-move = Vertex { $n } moved
history-free-pin = Vertex { $n } { $pinned ->
        [true] pinned
       *[false] unpinned
    }
history-free-delete-vertex = Vertex { $n } deleted
history-free-delete-edge = Edge { $n } deleted
history-free-relax = Relaxed { $n ->
        [one] { $n } vertex
       *[other] { $n } vertices
    }
history-flip = { $on ->
        [true] Flip
       *[false] Flip removed
    } at Crossing { $n }
history-cut = { $on ->
        [true] Strand cut
       *[false] Cut removed
    }
history-fix-remove-flip = Remove Flip at Crossing { $n }
history-fix-remove-all-flips = Remove all Flips
history-fix-move-termination = Move Termination by one Pass (Strand { $n })
history-fix-make-plain = Make weave Plain

## Announcements

a11y-free-vertex = Vertex { $n } added; { $strands }
a11y-free-edge = Edge from vertex { $a } to vertex { $b }; { $strands }
a11y-free-state = Edge { $n }: { $state ->
        [cross] Cross
        [flip] Flip
        [wall-along] Wall-along
       *[wall-across] Wall-across
    }; { $strands }
a11y-free-moved = Vertex { $n } moved; { $strands }
a11y-free-pin = Vertex { $n } { $pinned ->
        [true] pinned
       *[false] unpinned
    }
a11y-free-deleted-vertex = Vertex { $n } deleted; { $strands }
a11y-free-deleted-edge = Edge { $n } deleted; { $strands }
a11y-free-chain-start = Edge chain from vertex { $n }; choose the next vertex
a11y-free-chain-end = Edge chain ended
a11y-free-focus-vertex = Vertex { $n }, { $degree ->
        [one] { $degree } edge
       *[other] { $degree } edges
    }{ $pinned ->
        [true] , pinned
       *[false] {""}
    }
a11y-free-focus-edge = Edge { $n } from vertex { $a } to vertex { $b }: { $state ->
        [cross] Cross
        [flip] Flip
        [wall-along] Wall-along
       *[wall-across] Wall-across
    }
a11y-free-no-focus = Free graph: nothing in focus
a11y-free-relaxed = Relaxed { $n ->
        [one] { $n } vertex
       *[other] { $n } vertices
    }; { $strands }
a11y-free-relax-none = Relax: nothing to move
a11y-canvas-summary-free = Free graph, { $vertices ->
        [one] { $vertices } vertex
       *[other] { $vertices } vertices
    }, { $edges ->
        [one] { $edges } edge
       *[other] { $edges } edges
    }; { $strands }; { $validity }
a11y-sandbox = Sandbox { $on ->
        [true] on: Flip and Cut tools available
       *[false] off
    }
a11y-flip = Crossing { $n } { $on ->
        [true] flipped
       *[false] no longer flipped
    }; { $strands }
a11y-cut = { $on ->
        [true] Strand cut
       *[false] Cut removed
    }; { $strands }
a11y-located-crossing = Crossing { $n } selected
a11y-located-strand = Strand { $n } selected
a11y-playback-step = Step { $n } of 8: { $title }

## Sandbox

sandbox = Sandbox
sandbox-toggle = Sandbox: Flip and Cut
    .tooltip = Unlock per-Crossing Flips and Terminations; the Validity panel explains what they do
sandbox-help = Flip inverts one Crossing; Cut ends a Strand with a Termination. Both are reported, never forbidden.
sandbox-keys = Keys: I flips the Crossing at the cursor, U cuts there (Free graph: I and X on the focused edge).
tool-flip = Flip
    .touch = Tap a Crossing to swap which Strand goes over.
    .tooltip = Click a Crossing to invert its over/under (sandbox)
tool-cut = Cut
    .touch = Tap a Strand between Crossings to cut it. Tap the cut again to remove it.
    .tooltip = Click a Strand between Crossings to end it with a Termination; click the cut again to remove it (sandbox)

## Validity explanation

panel-validity = Validity
validity-heading = Validity
validity-aria-label = Validity: { $validity }
validity-crossings = Crossings that break alternation
validity-strands = Open Strands
validity-chip-crossing = Crossing { $n }
validity-chip-strand = Strand { $n }
validity-chip-odd = { $passes } Passes apart
validity-fixes = Fixes
fix-remove-flip = Remove Flip
fix-remove-all-flips = Remove all Flips ({ $n })
fix-move-termination = Move Termination by one Pass
fix-make-plain = Make weave Plain
validity-why-not-global-flip = Global flip inverts every Crossing at once, so the Crossings that do not alternate still do not: it cannot restore alternation. Remove the Flips, or make the weave Plain.
    .summary = Why not Global flip?
explain-break-removal = Removing this Break would { $delta ->
        [-1] join two Strands
        [1] split a Strand
       *[0] leave the count unchanged
    }.

## Construction playback

playback-open = Playback
    .tooltip = Construction playback: Bain's eight steps from dots to the finished knot
playback-title = Construction playback
playback-grid-only = Construction playback needs a Grid Design.
playback-stage-aria = construction step
playback-step-of = Step { $n } of 8: { $title }
playback-controls = Playback controls
playback-play = Play
playback-pause = Pause
playback-prev = Previous step
playback-next = Next step
playback-scrub = Step
playback-speed = Speed
playback-loop = Loop
playback-reduced = Reduced motion is on: use Next and Previous step.
construction-step-1 = Dots
construction-step-1-caption = Put a primary dot at every cell corner and a secondary dot at every cell centre.
construction-step-2 = Diagonals
construction-step-2-caption = Join the middles of each cell's sides with 45° diagonals: a diamond in every cell.
construction-step-3 = Extend
construction-step-3-caption = Extend the diagonals past the edge of the panel until they meet in points.
construction-step-4 = Cusps
construction-step-4-caption = Join the points with Ribbons of constant Width, forming Cusps; Cusps into corners are Pointed.
construction-step-5 = Erase dots
construction-step-5-caption = Rub out the dots: only the Ribbons remain.
construction-step-6 = Weave
construction-step-6-caption = At every Crossing interrupt one Ribbon, alternating over and under as you go.
construction-step-7 = Clean
construction-step-7-caption = Remove every guide line: this is the plait.
construction-step-8 = Break
construction-step-8-caption = Break the plait at the chosen Pivots: each Strand turns back instead of crossing.
