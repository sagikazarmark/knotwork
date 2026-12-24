# Knotwork Studio — Style panel, View switcher, Export and Print dialogs (en).
# Terms follow CONTEXT.md.

## quantity input

qty-err-empty = Enter a value.
qty-err-number = “{ $input }” is not a number.
qty-err-unit-required = Add a unit: mm or in.
qty-err-unknown-unit = Unknown unit “{ $unit }”.
qty-err-unit-not-allowed = { $unit } is not offered here.
qty-err-positive = Must be more than 0.
qty-kept = The last valid value is kept.
qty-unit-of = Unit of { $field }
unit-mm = mm
unit-cm = cm
unit-in = in
unit-cell = cell
unit-edge = edge
unit-width = ×Width
unit-stitch = stitch
# Suffixes written after a typed number (the parser reads every language’s).
unit-sfx-mm = mm
unit-sfx-cm = cm
unit-sfx-in = in
unit-sfx-cell = cell
unit-sfx-width = ×w
unit-sfx-stitch = st

## Style panel

style-width = Width
style-gap = Gap
style-cell = Cell size
style-family = Curve family
family-auto = Auto (Tangent Bézier)
family-tangent-bezier = Tangent Bézier
family-arc-line = Arc-line
family-biarc = Arcs (biarc)
style-meta-offset = Turn offset
style-meta-offset-auto = Auto
style-meta-offset-hint = How far the turn-back point sits from the Wall's centre, as a fraction of the edge: smaller reaches deeper into the Break and makes bigger lobes; larger is shallower. Auto: ¼ for Tangent Bézier, 0.29 for Arcs.
style-slide = Crossing slide
style-slide-hint = Where each crossing sits along its cell edge, as a fraction of the edge from the corner Dot of even parity: ½ is the Pivot. Below ½ the holes round those Dots shrink and the lobes grow — the proportion of a carved Solomon's knot; above ½ the reverse. Meant for motifs on small Grids; on a Free graph it slides crossings along their edges.
style-space-between-runs = { $value } cell between parallel runs
style-space-between-runs-none = Parallel runs touch.
style-cusp = Cusp
cusp-pointed = Pointed
cusp-round = Round
cusp-ogee = Ogee
cusp-polygonal = Polygonal
style-cusp-radius = Cusp radius
style-cusp-segments = Segments
style-colouring = Colouring
colouring-single = Single
colouring-per-strand = Per Strand
colouring-per-braid = Per braid
colouring-region = Region
colouring-custom = Custom (from file)
style-colour = Colour
style-region-colours = Region colours
style-palette = Palette
palette-okabe-ito = Okabe–Ito
palette-tol-bright = Tol Bright
palette-high-contrast = High contrast
palette-greys = Greys
palette-custom = Custom
style-custom-palette = Custom colours
    .hint = #rrggbb separated by spaces or commas
    .error = Not a list of #rrggbb colours: { $input }
style-stroke = Stroke style
stroke-ribbon = Ribbon with outline
stroke-double-line = Double line
stroke-stacked = Stacked
stroke-centreline = Centreline
style-outline = Outline
style-outline-width = Outline width
style-outline-colour = Outline colour
style-line-width = Line width (mm)
style-background = Background
style-transparent = Transparent
style-preset = Preset
style-preset-manage = Manage presets and reset Style
style-preset-load = Load
style-preset-save = Save as…
style-preset-open = Open file…
style-preset-reset = Reset
style-preset-name = Name
style-preset-saved = Preset saved as { $name }
style-preset-bad = Not a Style preset: { $msg }
style-preset-choose = Choose a preset…
hint-low-contrast = A Strand colour on this background is { $ratio }:1 — below 3:1.
hint-mode-forced = True draw mode: { $reason }
hint-no-region-geometry = Region colouring needs Region geometry; Strands are drawn plain.
hint-orphan-override = A colour override matches no Strand.
hint-transparent-true = Transparent background forces True draw mode.
hint-gap-overlap = Half the Width + Gap + outline = { $sum } cell, more than { $limit } cell (half the distance between crossings): under-gaps cut into the next crossing's turn-backs. Reduce the Gap or the outline so the two stay within { $room } cell together.
hint-wall-overlap = Ribbons overlap where two Strands pass a Wall ({ $spacing } cell apart). Raise the turn offset above { $offset } or reduce the Width.
history-style-width = Width { $value }
history-style-gap = Gap { $value }
history-style-cell = Cell size { $value }
history-style-family = Curve family { $value }
history-style-meta-offset = Turn offset { $value }
history-style-slide = Crossing slide { $value }
history-style-cusp = Cusp { $value }
history-style-cusp-radius = Cusp radius { $value }
history-style-cusp-segments = Cusp segments { $value }
history-style-colouring = Colouring { $value }
history-style-colours = Colours
history-style-palette = Palette { $value }
history-style-custom-palette =
    { $n ->
        [one] Custom palette ({ $n } colour)
       *[other] Custom palette ({ $n } colours)
    }
history-style-stroke = Stroke style { $value }
history-style-outline = Outline
history-style-outline-width = Outline width { $value }
history-style-line-width = Line width { $value }
history-style-background = Background
history-style-construction = Construction sheet settings
history-style-preset = Style preset { $name }
history-style-reset = Style reset

## View switcher

view-options = View options
view-forces-true = Always drawn in True mode: the under-gaps are real geometry.
view-true-badge = True
view-mode-painted = Draw mode: Painted
view-mode-true = Draw mode: True
view-keys = With the canvas focused, keys 1–4 switch Views.
skeleton-break = Break at under-gaps
skeleton-width = Line width (mm)
xray-hidden = Hidden passes
xray-dashed = Dashed
xray-translucent = Translucent
xray-opacity = Opacity (%)
construction-dots = Dots
construction-breaks = Break marks
construction-bands = Ribbons
construction-cell-lines = Cell lines
construction-grey = Grey (%K)
construction-note = Construction settings belong to the Style (undoable).

## Export dialog

export-purpose = Purpose
purpose-screen = Screen
purpose-print = Print
export-format = Format
format-svg = SVG
format-png = PNG
format-pdf = PDF via Print…
pdf-size-title = Choose the artwork size for Print
pdf-screen = Current artwork: { $size }
pdf-saved = Saved Print size: { $size }
pdf-use-screen = Use current artwork size
pdf-use-print = Keep Print size
output-analysis = Open Analysis
export-size = Size
size-as-designed = As designed
size-longest = Longest side
size-by = Size by
size-grid = Construction Grid
size-artwork = Finished artwork
size-ribbon = Finished artwork · Ribbon edges
size-frame = Outside Frame
size-grid-longest = Grid · longest side
size-artwork-longest = Artwork · longest side
size-unreachable = This size cannot accommodate the artwork. Increase the length or reduce the margin.
proof-last-valid = Previous preview. Correct the highlighted fields to check the new size.
proof-invalid = Check the highlighted settings
proof-retained = The Document keeps your Print settings when you close this window.
hint-break-touch = Tap a dot (Pivot) to turn the weave. Drag to paint Breaks.
hint-break-grid = Click a dot (Pivot) to turn the weave. Or use arrows and Enter.
size-cell = Cell size
export-size-value = Length
export-size-note = Physical sizes need a unit: 89 mm, 3,5 in.
export-dimensions = { $w } × { $h } { $unit }
export-dpi = Resolution (DPI)
export-dpi-error = Enter a resolution from 36 to 1200 DPI.
export-px = { $w } × { $h } px
export-background = Background
bg-style = From the Style
bg-transparent = Transparent
bg-colour = Colour
export-view = View
export-embed = Embed the Document (the file reopens in Knotwork Studio)
export-underlay = Include the underlay (the reference image beneath the knot)
export-underlay-svg-only = The underlay can be included in SVG exports only.
export-filename = Filename
export-copy-svg = Copy SVG
export-copy-svg-text = Copy SVG code
export-copy-png = Copy PNG
export-do = Export
export-cancel = Cancel
export-open-print = Open Print…
export-busy = Exporting…
art-out = More outputs
art-out-do = Save this output
art-out-psd = Layered PSD (Procreate, Photoshop)
art-out-layers-zip = Layer PNGs (zip)
art-out-wall = Preview: painted wall
art-out-stitched = Preview: cross stitch
art-out-engraved-wood = Preview: carved wood
art-out-engraved-metal = Preview: engraved metal
art-out-gif = Animation: GIF (crossing by crossing)
art-out-apng = Animation: APNG (strand by strand)
art-out-thermal-300 = Thermal stencil, 300 dpi (mirrored)
art-out-thermal-203 = Thermal stencil, 203 dpi (mirrored)
export-saved = Saved to { $name }
export-downloaded = Downloaded { $name }
export-copied = Copied to the clipboard
export-failed = Export failed: { $msg }
export-preview = Preview

## Print dialog

print-sheet = Sheet
sheet-design = Design
sheet-transfer = Transfer sheet
sheet-dot-grid = Dot grid
print-paper = Paper
paper-a5 = A5
paper-a4 = A4
paper-a3 = A3
paper-letter = Letter
paper-legal = Legal
paper-tabloid = Tabloid
paper-custom = Custom
print-custom-size = Custom size
print-custom-w = Paper width
print-custom-h = Paper height
print-transfer-preset = Transfer-sheet preset
    .tooltip = Ribbon edges at 0.35 mm with stop-cut ticks, for tracing or iron-on transfer
print-dot-grid-note = Primary dots at cell corners, secondary dots at cell centres, and a 10 mm bar to check the print.
print-unsupported = printing is not available here; use Download PDF
print-orientation = Orientation
orientation-portrait = Portrait
orientation-landscape = Landscape
print-margin = Margin
print-mm-min = Enter a length of at least { $min } mm.
print-invalid-fields = Correct the highlighted Print fields before continuing.
print-scale = Scale
print-scale-locked = 100 % (actual size)
print-scale-note = Knotwork Studio never rescales a print; choose a paper size or tiling instead.
print-tiling = Tile across pages
print-overlap = Overlap
print-crop-marks = Crop marks
print-registration = Registration marks
print-scale-bar = Scale bar ({ $length } mm)
print-mirror = Mirror (iron-on transfer)
print-view = View
print-construction = Construction lines
construction-grey-15 = Grey K 15 %
construction-grey-25 = Grey K 25 %
construction-npb = Non-photo blue
print-transfer-lines = Lines
transfer-edges = Edges only
transfer-centreline = Centreline only
transfer-both = Edges and centreline
print-line-weight = Line weight
print-ticks = Stop-cut ticks
print-caption = Counts caption
print-pitch = Dot pitch
print-grid-size = Grid { $cols } × { $rows } cells
print-pages =
    { $n ->
        [one] { $n } page
       *[other] { $n } pages
    }
print-tiles = { $cols } × { $rows } pages
print-page-map = plus a page map
print-page-map-heading = Page map
print-fits = Fits one page
print-drawn = Design { $w } × { $h } { $unit }
print-at-100 = Print at 100 % / Actual size — do not “fit to page”. The bar on the page must measure { $length } mm.
    .pdf = Print at 100 % / Actual size - do not fit to page
print-do = Print
print-download = Download PDF
print-busy = Building the PDF…
print-sent = Sent to the print dialog.
print-opened-viewer = The PDF opened in a viewer; print it from there at 100 %.
print-inline-note = This browser opens the PDF in a new tab; print from there at 100 %.
print-issues = Issues
print-no-issues = ✓ No issues
print-summary-errors = ● { $errors ->
        [one] { $errors } error
       *[other] { $errors } errors
    } · { $warnings ->
        [one] { $warnings } warning
       *[other] { $warnings } warnings
    }
print-failed = Could not build the PDF: { $msg }
print-preview = First page
fab-c05-page-fit = The design ({ $w } × { $h }) does not fit the page ({ $avail_w } × { $avail_h }).
fab-c05-paper-too-small = The paper is too small for tiles with this overlap.
fab-c05-too-many-pages = This would print more than 1000 pages.
fab-c05-many-pages = This prints over 100 pages; larger paper is advisable.
fab-s12-validity = The knot is { $validity }; it prints as drawn.
fab-t01-fill = { $count } filled paths on a transfer sheet.
fab-t01-line-weight = A line weight is not 0.25, 0.35 or 0.5 mm.
fab-fix-enable-tiling = Enable tiling
fab-fix-choose-paper = Choose larger paper ({ $paper })
fab-fix-rotate-to-fit = Rotate
fab-note-mirrored = Mirrored for an iron-on transfer.
fab-note-tiled = Tiled across pages with overlap.
fab-note-forced = Exported despite errors.
fab-c05-thermal-width = The design is { $w } across the feed; the { $media } printable width is { $avail_w }.
fab-t01-thermal-thin = Lines of { $line } may not transfer from thermal paper at { $dpi } dpi (at least { $min }).
fab-note-thermal-rotated = Turned 90° to run along the feed.
fab-note-thermal-split = Split into overlapping pieces; align the registration ticks.
fab-note-thermal-dpi = Print at 100 % on the thermal printer at the PNG’s resolution.
worksheet-grid-too-large = The grid does not fit at this pitch: at most { $max_cols } × { $max_rows } cells.
dotgrid-name = Name
dotgrid-date = Date
dotgrid-check-bar = 10 mm - measure to check the print is true size
label-scale-bar = {"{"}n{"}"} mm
