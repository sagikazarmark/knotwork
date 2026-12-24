# Borders and Capsules: Document ▸ New ▸ Border, the Design
# panel's Border section, Capsule library and placements, Terminations.

## Document ▸ New ▸ Border
doc-new-border = New Border…
new-border = Border
new-border-note = A Border is a strip of knotwork along a path: one Unit repeated, with Corner units at the corners. Polyline and closed paths are drawn on the canvas after Create.
source-border = { $kind } Border, { $repeats } Units, { $corners ->
    [one] 1 corner
   *[other] { $corners } corners
}

## Path
border-title = Border
border-path = Path
border-path-straight = Straight
border-path-rectangle = Rectangle
border-path-polyline = Polyline
border-path-closed = Closed path
border-length = Length (cells)
border-rect-w = Width (cells)
border-rect-h = Height (cells)
border-path-length = Centre line { $cells } cells = { $mm } mm
border-points = { $n ->
    [one] 1 point, drawn on the canvas
   *[other] { $n } points, drawn on the canvas
}
border-draw-note = Click points on the canvas after Create; Enter finishes.
border-draw-help = Click to add a point (snapped to half cells); click the first point of a closed path, press Enter or right-click to finish; Backspace removes the last point; Esc keeps the old path.
border-drawing = Drawing the path: { $n ->
    [one] 1 point
   *[other] { $n } points
}
border-path-finish = Finish path
border-path-undo = Remove last point
border-path-cancel = Cancel
border-redraw = Redraw the path on the canvas

## Unit and Corner unit
border-unit = Unit
border-unit-source = The Unit is
border-unit-inline = a Grid edited here
border-unit-capsule = Capsule “{ $id }”
border-unit-cols = Unit length (cells)
border-unit-rows = Border width (cells)
border-unit-editor = Unit: click a Pivot to cycle its Break
border-corner-editor = Corner unit: click a Pivot to cycle its Break
border-unit-note = The Break tool on the canvas edits the Unit through any repeat: every repeat changes with it.
border-unit-clear = Clear
border-mask-mode = Mask cells
border-cell-aria = row { $row }, column { $col }: { $masked ->
    [true] masked
   *[false] live
}
border-pivot-aria = row { $row }, column { $col }: { $brk }
border-corner = Corner style
border-corner-plait = Plait
border-corner-mitre = Mitre
border-corner-bend = Bend
border-corner-unit = Corner unit
border-corners = { $n ->
    [0] No Corner units on this path.
    [one] 1 Corner unit on this path.
   *[other] { $n } Corner units on this path.
}

## Fit and repeats
border-fit = Fit
border-fit-policy = Fit policy
border-fit-stretch = Stretch the Units
border-fit-spacer = Keep the Units, leave a spacer
border-fit-exact = Exact fills only
border-fit-tolerance = Tolerance (%)
border-fit-current = Now { $n } Units, stretched { $stretch } %.
border-fit-candidates = Fit candidates
border-fit-auto = Best fit (automatic)
border-fit-row = { $repeats } Units, stretch { $stretch } %: one Unit { $unit } mm of { $length } mm
border-repeats = Repeats
border-ends = Open ends
border-end-start = Start
border-end-end = End
border-ends-note = Without a Termination the Strands turn back at the end.

## Terminations
termination-none = None (turn back)
termination-point = Point
termination-loop = Loop
termination-merge = Merge
termination-zoomorph = Zoomorph
termination-glyph = Glyph

## Errors
border-err-range = Sizes must be between 1 and 24 cells for the Unit and positive for the path.
border-err-points = Draw at least two points (three for a closed path).
border-err-core = This Border cannot be built: { $msg }

## History
history-border-path = Border path changed
history-border-unit-size = Unit resized to { $cols } × { $rows }
history-border-unit-source = Unit source changed
history-border-corner = Corner style: { $corner ->
    [plait] Plait
    [mitre] Mitre
    [bend] Bend
   *[unit] Corner unit
}
history-border-fit = Fit policy changed
history-border-repeats = { $n ->
    [0] Repeats: best fit
   *[other] Repeats: { $n }
}
history-border-end = Border end changed
history-border-unit = Unit Break changed
history-border-mask = Unit Mask changed
history-border-clear = Unit cleared

## Announcements
a11y-path-started = Drawing a Border path: click points on the canvas, Enter finishes.
a11y-path-point = { $n ->
    [one] 1 point
   *[other] { $n } points
}
a11y-path-cancelled = Path drawing cancelled; the Border keeps its path.
border-unit-to-capsule = Save the Unit as a Capsule

## Capsules
capsule-title = Capsules
capsule-make = Make Capsule from selection
    .tooltip = The selected cells, with their Breaks, become a Capsule; its ports are the sides that face more of the Grid or an Open border
capsule-make-help = Select cells with the Select tool to make a Capsule of them.
capsule-library = Capsule library
capsule-library-empty = No Capsules in this Document yet.
capsule-thumb-alt = Capsule “{ $id }”
capsule-rename = Name of Capsule “{ $id }”
capsule-size = { $cols } × { $rows } cells, { $ports ->
    [one] 1 port
   *[other] { $ports } ports
}
capsule-place = Place
capsule-delete = Delete
capsule-placing = Placing “{ $id }”
capsule-placing-help = Move over the canvas and click to place it; its ports join the Grid’s Open-border stubs (or another Capsule’s) they touch. R turns, M mirrors, Esc or right-click stops.
capsule-turn = Turn 90°
capsule-mirror = Mirror
capsule-placements = Placed Capsules
capsule-placement = “{ $id }” at row { $row }, column { $col }, { $deg }°{ $mirror ->
    [true] , mirrored
   *[false] {""}
}
capsule-move-left = Move left one cell
capsule-move-up = Move up one cell
capsule-move-down = Move down one cell
capsule-move-right = Move right one cell
capsule-remove = Remove
capsule-ports = Ports: { $joined } of { $ports } joined
capsule-port-join = How port { $port } is joined
capsule-join-straight = Straight (Strands run through)
capsule-join-sealed = Sealed (a wall)
capsule-port-open = not joined: runs off
capsule-turned-over = This placement is mirrored, so its weave is the turned-over image.
capsule-err-grid = Capsules are made from and placed into Grid Designs.
capsule-err-empty = Select some cells first.
capsule-err-id = That name is empty or already used.
capsule-err-in-use = The Border uses this Capsule as its Unit.
capsule-err-unknown = No such Capsule.
capsule-err-core = The Capsule cannot go there: { $msg }

## History (Capsules)
history-capsule-make = Capsule “{ $id }” made
history-capsule-rename = Capsule renamed “{ $id }”
history-capsule-delete = Capsule “{ $id }” deleted
history-capsule-place = Capsule “{ $id }” placed
history-capsule-turn = Placed Capsule turned
history-capsule-mirror = Placed Capsule mirrored
history-capsule-move = Placed Capsule moved
history-capsule-remove = Placed Capsule removed
history-capsule-join = Port join changed

## Announcements (Capsules)
a11y-capsule-placing = Placing a Capsule: click on the canvas, R turns, M mirrors, Esc stops.

## The Cut tool's Terminations (sandbox)
cut-kind = The Cut tool makes
cut-zoomorph-note = Both ends of the cut get the glyph, fitted to the ribbon width and kept upright; Mirror turns it over. Pattern packs add their own heads (heads/*.json).
cut-merge-first = Merge: click the first end.
cut-merge-second = Merge: now click the second end (click the first again to cancel).
cut-refused = That Termination is refused: { $msg }
history-termination = { $kind ->
    [loop] Loop Termination added
    [merge] Merge Termination added
    [zoomorph] Zoomorph Termination added
   *[other] Termination added
}
a11y-termination = { $kind ->
    [loop] Loop Termination added
    [merge] Ends merged
    [zoomorph] Zoomorph Termination added
   *[other] Termination added
}; { $strands }
a11y-merge-first = First end picked; click the second end to merge them.
a11y-merge-cancelled = Merge cancelled.

## Polar and lattice resize
history-resize-source = Resized to { $a } × { $b }
