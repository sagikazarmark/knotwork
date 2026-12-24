# Knotwork Studio — pen and touch, underlay, layers, copy/paste, per-element overrides,
# Polar and lattice Sources, English.
# Terms follow CONTEXT.md.

## Copy and paste

ui-edit = Edit
ui-copy = Copy
ui-cut = Cut
ui-paste = Paste
clip-selected = { $n ->
        [one] { $n } Pivot or cell selected
       *[other] { $n } Pivots and cells selected
    }
clip-help = Select Pivots and cells with the Select tool, then Copy (Mod+C); Paste (Mod+V) places them at the pointer or the Pivot cursor, in this or another Document.
clip-nothing = Nothing to copy: select Pivots or cells first.
clip-empty = Nothing to paste: copy part of a Design first.
clip-family = This piece was copied from a lattice of another shape and cannot be pasted here.
clip-outside = Nothing of the piece lands on the Design there.
clip-no-pivots = A Free graph has no Pivots to paste Breaks onto.
history-clip-cut = { $n ->
        [one] Cut { $n } element
       *[other] Cut { $n } elements
    }
history-paste = { $n ->
        [one] Pasted { $n } element
       *[other] Pasted { $n } elements
    }
a11y-copied = { $count ->
        [one] Copied { $count } element
       *[other] Copied { $count } elements
    }
a11y-clip-cut = { $count ->
        [one] Cut { $count } element
       *[other] Cut { $count } elements
    }; { $strands }
a11y-pasted = { $count ->
        [one] Pasted { $count } element
       *[other] Pasted { $count } elements
    }; { $strands }

## Context menu (right-click; long press)

ctx-title = Actions here
ctx-strand-colour = Strand colour…
ctx-clear-break = Clear this Break
ctx-paste-here = Paste here

## Layers

layers-title = Layers
layers-name = Layer
layers-visible = Visible
layers-locked = Locked
layers-visible-of = { $layer } visible
layers-locked-of = { $layer } locked
layer-underlay = Underlay
layer-knot = Knot
layer-construction = Construction
layer-guides = Guides
layer-locked-knot = The Knot layer is locked: unlock it in Layers to edit.
layer-locked-guides = The Guides layer is locked: unlock it in Layers to move guides.
a11y-layer-shown = { $layer } shown
a11y-layer-hidden = { $layer } hidden
a11y-layer-locked = { $layer } locked
a11y-layer-unlocked = { $layer } unlocked

## Reference-image underlay

doc-import-underlay = Import underlay…
underlay-import = Import underlay…
underlay-reimport = Import it again…
underlay-help = A PNG, JPEG or SVG to trace over, placed under the knot. You can also drop an image on the window. It stays on this device and is never exported.
underlay-opacity = Opacity
underlay-adjust = Adjust
    .tooltip = Drag the image to move it, a corner to scale it, the round handle to rotate it (Shift: 15° steps)
underlay-fit = Fit to design
underlay-upright = Upright
underlay-remove = Remove underlay
underlay-stored = Kept in the .knot file.
underlay-session-only = Over 1 MB: kept for this session only. The file remembers its name and placement; import it again after reopening.
underlay-missing = “{ $name }” was too large to keep in the file. Import it again to see it; it keeps its placement.
underlay-too-large = “{ $name }” is { $mb } MB, over the 1 MB that is kept in a .knot file: it stays for this session only.
underlay-unsupported = “{ $name }” is not a PNG, JPEG or SVG image.
underlay-privacy = The underlay never leaves this device and is in no export.
a11y-underlay-added = Underlay “{ $name }” placed under the knot
a11y-underlay-removed = Underlay removed

## Per-element Style overrides

inspector-title = Selected Strand
inspector-hint = Select a Strand to change its colour.
inspector-strand = Strand { $n }, { $crossings ->
        [one] { $crossings } Crossing
       *[other] { $crossings } Crossings
    }
inspector-fingerprint =
    .tooltip = The Strand’s fingerprint: the colour is stored under it and follows the Strand through edits
inspector-orphans = { $n ->
        [one] { $n } colour override matches no Strand
       *[other] { $n } colour overrides match no Strand
    }
inspector-drop = Drop
override-needs-per-strand = Strand colours show with Per Strand or Custom colouring.
history-strand-colour = Colour of Strand { $n }
history-strand-colour-reset = Palette colour for Strand { $n }
history-drop-orphans = Dropped unmatched colour overrides
history-vertex-cusp = Cusp of vertex { $n }
vertex-cusp = Cusp here
vertex-cusp-default = As the Style
vertex-cusp-note = Per-vertex Cusps are not available yet. The Scene uses the Style’s Cusp; any stored value is preserved in the Document.

## Polar and lattice Sources

doc-new-source = New Polar or lattice…
new-polar = Polar
new-lattice = Lattice
new-wrapped = Wrapped
new-annulus = Annulus
new-disc = Disc
new-rosette = Rosette
new-sectors = Sectors
new-rings = Rings
new-k = Corners
new-triangle = Triangle
new-hexagon = Hexagon
new-tilted = Tilted Grid
new-side = Points a side
new-radius = Radius
new-cylinder-around = Cylinder (left and right joined)
new-cylinder-up = Cylinder (top and bottom joined)
new-torus = Torus
new-create = Create
new-err-range = Sizes run from 1 to 120 (at least 3 sectors).
new-err-whole-rings = A Disc or Rosette needs a whole number of rings.
new-err-rosette-k = A Rosette needs 3 or more corners that divide the sectors.
new-err-core = This Design cannot be built.
source-title = Source
source-annulus = Annulus
source-disc = Disc
source-rosette = Rosette ({ $k } corners)
source-polar-size = { $kind }, { $sectors } sectors × { $rings } rings
source-triangle = Triangular lattice, { $size } points a side
source-hexagon = Hexagonal lattice, radius { $size }
source-tilted = Tilted Grid { $size }
source-lattice = Lattice { $size }
source-cylinder = Cylinder { $size }
source-torus = Torus { $size }
source-other = Another Source
source-polar-breaks = A Horizontal Break runs along the ring, a Vertical one along the radius.
source-relative-breaks = A Horizontal Break runs along its edge, a Vertical one across it.
source-wrapped-note = Drawn unrolled: Pivots on a joined edge appear on both sides.
source-clear = Clear
source-share-na = Compact codes exist for Grid Designs only — share the .knot file instead.
source-show-pivots = Show Pivots and Breaks
sym-polar-rot-label = Rotation
sym-polar-rot = { $k }-fold rotation
sym-polar-rot-off = No rotation
sym-polar-mirror = Mirror across a radius
sym-none-here = No symmetry tools on this lattice yet.
a11y-canvas-summary-source = { $source }; { $strands }; { $validity }
