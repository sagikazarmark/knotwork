# Knotwork Studio — accessibility strings, English. The English strings are the
# exact texts the screen-reader test plan listens for. `$strands`
# is a rendered `status-strands` phrase ("2 Strands").

## Canvas

canvas-aria = knot editor
canvas-empty = Nothing to draw yet
canvas-updating = Updating…
a11y-canvas-summary = { $cols } by { $rows } Grid; { $strands }; { $validity }
a11y-cursor-grid = Pivot cursor
a11y-canvas-help = Arrow keys move the Pivot cursor; Space or Enter cycles its Break; H and V set, Delete clears; F6 moves between regions.

## Live-region messages

a11y-cursor = row { $row }, column { $col }: { $brk }
a11y-pivot = row { $row }, column { $col }: { $brk }; { $strands }
# The Pivot cursor's description, also used for the gridcell text.
a11y-pivot-announce = row { $r }, column { $c }: { $state ->
        [none] no Break
        [horizontal] Horizontal Break
       *[vertical] Vertical Break
    }; strands: { $n }
a11y-painted = { $count } Breaks painted; { $strands }
a11y-mask = { $count } cells changed; { $strands }
a11y-symmetry = { $count } Pivots written by { $op }; { $strands }
a11y-edge = Edge of the Grid
a11y-undo = Undone: { $label }; { $strands }
a11y-redo = Redone: { $label }; { $strands }
a11y-view = View: { $view }
a11y-zoom = Zoom { $pct } percent
a11y-flip-offer = Mirror turned the weave over. Press F to apply Global flip.
a11y-resized = Grid resized to { $cols } by { $rows }; { $strands }
a11y-join = Join Strands: { $before } to { $after }
a11y-validity = Weave is now { $validity ->
        [alternating] Alternating
        [non-alternating] Non-alternating
        [non-alternating-open] Non-alternating, open
       *[open] Open
    }
a11y-tool = Tool: { $tool }
a11y-symmetry-on = { $op } on
a11y-symmetry-off = { $op } off

## Shell regions cycled by F6

a11y-region-canvas = Canvas
