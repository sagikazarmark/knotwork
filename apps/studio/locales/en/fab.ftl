# Export dialog (fabrication), fab-* report messages, wizards, guides and measure.

## Purposes
purpose-transfer = Transfer sheet
purpose-cut-stencil = Cut stencil
purpose-laser = Laser
purpose-plotter = Plotter
purpose-cnc = CNC
purpose-solid = Solid (3D)
purpose-chart = Chart (textile)
export-purpose-later = { $purpose } (coming later)

## Profile, Material, Tool
export-profile = Profile
export-material = Material
export-tool = Tool
export-tool-none = No tool
export-gate-never-laser = never laser (PVC)
export-gate-laser-only = laser only
export-gate-thickness = { $t } mm thick, the cutter takes { $max } mm
confidence-verified = Verified
confidence-supported = Supported
confidence-convention = Convention
confidence-unverified = Unverified
export-tested-by = tested by { $who } on { $date }
export-untested = not tested by you
export-min-bridge = minimum Bridge { $mm }
format-dxf = DXF

## Cut stencil settings
export-frame-margin = Frame margin
export-frame-margin-note = At least 10 mm; 15 mm is the default.
export-tracing-tool = Traced with
tracing-pencil05 = 0.5 mm pencil
tracing-pencil07 = 0.7 mm pencil
tracing-fineliner04 = 0.4 mm fineliner
tracing-paint = Brush, roller or spray
export-pencil-offset = Pencil offset
export-calibrate = Calibrate…
export-tear-test = Tear test…
export-registration = Registration
registration-crosshair = Crosshair slots
registration-tick = Pencil-tick holes
registration-none = None
export-registration-pair = Marks without a repeat
export-repeat = Repeat length
export-flip-set = Flip set
export-two-layer = Two-layer set (overs and unders)
export-mat-tiling = Split across the mat
export-stencil-edits =
    { $n ->
        [one] { $n } stencil edit from a Fix
       *[other] { $n } stencil edits from Fixes
    }
export-stencil-edits-clear = Undo the edits

## Laser and plotter settings
export-kerf-mode = Kerf
kerf-profile-default = Profile default ({ $mode })
kerf-baked = Baked into the geometry
kerf-cam = Left to the cutter software
kerf-none = None
export-kerf = Kerf width
export-kerf-effective = In use: { $mode }, { $mm }
export-layers = Layers
export-score = Score
score-centrelines = Centrelines
score-edges = Ribbon edges
score-none = Nothing
export-score-under-gaps = Break the score at under-crossings
export-engrave-regions = Engrave Regions
export-engrave-parity = Which Regions
parity-both = All
parity-a = Chequerboard A
parity-b = Chequerboard B
export-engrave-ribbons = Engrave Ribbons
export-laser-stencil = Through-cut stencil (Frame and Island check)
export-plotter-mode = Plotter mode
plotter-cut = Knife (Ribbon outlines)
plotter-draw = Pen (Centrelines)
export-order = Path order
order-strand = By Strand
order-layer = As drawn
order-inner-first = Inner first
export-under-gap = Under gap
export-under-gap-none = none
export-pen-width = Pen width

## Preview and validation
export-preview-stencil = Preview — Stencil preview View
export-preview-layers = Preview — cut, score and engrave layers
size-width-conflict = A { $width } mm ribbon is too wide for a { $cell } mm cell. Increase the output size or reduce the ribbon width in Style.
export-paths =
    { $n ->
        [one] { $n } path
       *[other] { $n } paths
    }
export-islands =
    { $n ->
        [one] { $n } Island
       *[other] { $n } Islands
    }
export-narrowest-bridge = narrowest Bridge { $mm }
export-validation = Validation
export-validating-layout = Laying out…
export-validating-checks = Checking…
export-validating-preview = Drawing the preview…
export-no-knot = The Design cannot be woven.
export-errors = Errors
export-warnings = Warnings
export-notes = Notes
export-show-location = Show where this is
proof-previous = Previous preview. These settings have not passed validation.
proof-failed = Output unavailable. Review the size and geometry.
proof-reset-size = Restore designed size
proof-try-scale = Preview output · Scale × { $factor }
proof-try-margin = Preview Frame margin of { $margin }
proof-apply-margin = Apply Frame margin
proof-margin-frame = The Frame’s longest side stays fixed. The artwork changes to fit inside the Frame.
proof-margin-art = The artwork stays the same size. The outside edge of the Frame moves.
proof-fab-boundary = Cut and tool paths can extend beyond the Ribbon edges shown in Analysis. If the job has a Frame, check its outside dimensions against the material.
proof-try-gap = Preview Document edit · All Gaps to { $gap }
proof-occurrences = { $n } locations
proof-narrow-bridges = { $n } Bridges are too narrow
proof-all-locations = Show all locations
proof-hide-locations = Hide locations
proof-locate = Locate
proof-return = Return to finding
proof-job-only = This changes the output size only. The editable Design keeps its dimensions.
proof-edit-style = This changes every Gap in the Document, including other outputs. Review the new proof before applying.
proof-apply-output = Apply output size
proof-apply-style = Edit Document
proof-style-changed = Document Style changed.
proof-no-improvement = This change would not reduce the errors. Try a different size or Material.
proof-trial-failed = This correction cannot produce a usable proof. Try a larger size or a different Material.
export-measured = measured { $measured }
export-measured-limit = { $measured }, limit { $limit }
export-loc-point = at { $x } × { $y } mm
export-loc-island = Island { $id } at { $x } × { $y } mm
export-loc-bridge = Bridge at Crossing { $id } ({ $x } × { $y } mm)
export-loc-crossing = Crossing { $id }
export-loc-strand = Strand { $id }
export-loc-path = { $layer } path { $id }
export-loc-layer = { $layer } layer
export-loc-page = page { $page }
export-blocked = { $errors ->
        [one] { $errors } error blocks the export.
       *[other] { $errors } errors block the export.
    }
export-force = Force
export-force-title = Export despite these errors?
export-force-note = The file records that it was forced. The cutter may produce pieces that fall out or tear.
export-force-confirm = Allow export with these errors
export-do-forced = Export anyway
export-saved-forced = Exported despite errors: { $name }
history-apply-fix = Fix: { $fix }

## Words used in report messages
fab-word-window = window
fab-word-gap = Gap
fab-word-cut = Cut
fab-word-score = Score
fab-word-engrave = Engrave
fab-word-registration = Registration

## knotwork-fab report messages
fab-c01-island = A piece of { $area } would fall out (an Island).
fab-c01-not-computed = Islands were not computed for this layout.
fab-c02-bridge = Bridge { $width } is narrower than { $required }.
fab-bridge-below = The Bridge falls just below the { $required } minimum before rounding.
fab-feature-below = The { $feature } falls just below the { $min } minimum before rounding.
fab-c02-not-measured = Bridges were not measured for this layout.
fab-c03-feature = The { $feature } is { $width }, below the minimum { $min }.
fab-c04-small-part = A free piece is smaller than { $min }.
fab-c05-bed-fit = The design ({ $w } × { $h }) does not fit { $bed } ({ $bed_w } × { $bed_h }).
fab-c05-job-size = The job ({ $w } × { $h }) is larger than { $bed } ({ $bed_w } × { $bed_h }).
fab-c06-open =
    { $count ->
        [one] { $count } cut path is open.
       *[other] { $count } cut paths are open.
    }
fab-c07-duplicate = Two cut segments lie on top of each other (a double cut).
fab-c08-forbidden = The file contains a construct this Profile rejects ({ $construct }).
fab-c08-stroke-as-geometry = Strokes would be cut as outlines ({ $construct }).
fab-c09-paths = { $count } paths exceed this Profile's budget of { $max }.
fab-c09-nodes = { $count } nodes exceed this Profile's budget of { $max }.
fab-c10-empty = There is nothing to cut.
fab-c10-format-not-accepted = This Profile does not take { $format } files.
fab-c10-implausible-size = A size of { $size } looks implausible; check the units.
fab-c10-unit-decl = The { $format } file cannot declare its units for this Profile.
fab-c11-colour-clash = Two layers share the colour of the { $layer } layer.
fab-c11-layer-missing = The Profile has no paint for the { $layer } layer.
fab-c12-negative = The pencil offset is negative.
fab-c12-offset-refused = A pencil offset of { $offset } would close a window; at most { $max } works.
fab-c12-offset-too-large = A pencil offset of { $offset } is more than half the smallest Gap ({ $gap }).
fab-c12-offset-with-paint = A pencil offset of { $offset } is set for paint; paint needs none.
fab-s03-bridge-length = A Bridge { $length } long is longer than { $max }.
fab-s05-small-piece =
    { $count ->
        [one] { $count } waste piece is smaller than { $min } (knife blade).
       *[other] { $count } waste pieces are smaller than { $min } (knife blade).
    }
fab-s06-never-laser = { $material } must never be lasered ({ $profile }).
fab-s06-laser-only = { $material } is cut by a laser only, not by { $profile }.
fab-s06-thickness = { $material } is thicker than { $profile } can cut.
fab-s06-clearance = { $material } is thicker than the roller clearance of { $profile }.
fab-s06-blade-exposure = { $material } is thicker than the blade exposure of { $profile }.
fab-s06-width = The stencil is wider than { $profile } takes for { $material }.
fab-s06-untested-material = { $material } has not been tear-tested yet.
fab-s07-no-frame = The stencil has no Frame.
fab-s07-margin = The Frame margin is below 10 mm.
fab-s07-margin-setting = The Frame margin setting is below 10 mm.
fab-s07-marks =
    { $count ->
        [one] { $count } registration mark is not inside the Frame margin.
       *[other] { $count } registration marks are not inside the Frame margin.
    }
fab-s09-scale-to-legal = Enlarging the design by × { $s } makes every Bridge and feature legal.
fab-n01-depth = A { $bit }° V-bit cuts { $depth } deep for a { $width } Ribbon.
fab-n01-depth-stock = The cut depth { $depth } leaves less than 1 mm of { $stock } stock.
fab-n01-inlay = Inlay: pocket { $pocket } deep, plug start depth { $start }, glue gap { $gap } (plug ribbon { $plug_width }); set these in the V-carve inlay toolpath.
fab-n01-pocket-stock = The inlay pocket { $depth } deep leaves less than 1 mm of { $stock } stock.
fab-n01-layers = The CNC layers could not be built: { $error }
fab-k01-width = The Ribbon Width { $width } is narrower than { $tool } works ({ $min }).
fab-k01-gap = The Gap { $gap } is narrower than { $tool } needs ({ $min }).
fab-k01-radius = An inside curve of radius { $radius } is tighter than { $tool } follows ({ $min }).
fab-c13-build = The solid could not be built: { $error }
fab-c13-manifold = The mesh is not a closed solid: { $edges } open edges, { $inconsistent } flipped, { $vertices } pinched vertices, { $degenerate } degenerate triangles.
fab-c13-shells = The solid falls apart into { $shells } pieces.
fab-c13-ring-id = The inner diameter is not the ring size's { $id }.
fab-c13-ring-stretch = The design is stretched { $pct } % to go round the ring ({ $design } for { $circumference }); size it with the ring.
fab-c13-seam = The Source is not wrapped: its borders meet at the ring's seam.
fab-c13-wall = The section is thinner than the material's minimum wall ({ $min }).
fab-c13-wire = The strand is thinner than the material's minimum wire ({ $min }).
fab-c13-mesh = { $triangles } triangles, { $volume }, { $section } section { $width } × { $thickness }, weave height { $weave_height }.
fab-c13-weight = About { $grams } in this material.
fab-c13-overhang = { $pct } % of the surface overhangs more than 45° as placed; it needs supports.
fab-c03-clearance = An opening between strands is narrower than the material's clearance ({ $min }).
fab-c03-detail = The weave height is below the material's smallest detail ({ $min }).
fab-m01-triangles = The mesh has more than { $max } triangles.

## Fixes
fab-fix-scale-to-legal = Scale × { $s } to { $w } × { $h }
fab-fix-widen-gap = Widen the Gap to { $gap }
fab-fix-widen-gap-all = Widen every Gap to { $gap }
fab-fix-add-bridge = Add a Bridge ({ $width })
fab-fix-merge-island = Cut the Island away
fab-fix-simplify = Simplify to { $tol }
fab-fix-split-pages = Split across the mat
fab-fix-auto-close = Close paths within { $tol }
fab-fix-remove-construct = Remove it
fab-fix-remove-duplicate = Remove the double cut
fab-fix-switch-profile = Use { $profile }
fab-fix-switch-material = Use { $material }
fab-fix-set-pencil-offset = Set the pencil offset to { $offset }
fab-fix-set-frame-margin = Set the Frame margin to { $margin }
fab-fix-reduce-depth = Use a { $bit }° V-bit
fab-fix-thicken-strand = Make the strand { $to }
fab-fix-island-gone = That Island is no longer there; validating again.
fab-fix-needs-caller = This Fix needs a choice of yours (Profile, Material or placement).
fab-fix-not-applicable = This Fix does not apply here.

## Export notes
fab-note-72dpi = Silhouette Studio keeps the size only at 72 dpi; check the size after import.
fab-note-bureau-test-cut = Bureaus charge for failed cuts; order a small test first.
fab-note-dxf-size = Silhouette Studio ignores DXF units; check that 1 unit = 1 mm after import.
fab-note-easel-dxf = Easel needs joined DXF paths; they are joined.
fab-note-glowforge-score = Glowforge cuts every stroke; set the blue layer to Score.
fab-note-missing-glyph = The Zoomorph glyph { $glyph } is not installed; its ends are drawn as points.
fab-note-kerf-baked = The kerf is baked into the outlines.
fab-note-kerf-cam = Set the kerf offset to { $kerf } in the cutter software.
fab-note-knife-tape = Tape all four sides to the mat; at most 11 in wide.
fab-note-mat-tiled =
    { $sections ->
        [one] { $sections } mat section, aligned by the registration marks.
       *[other] { $sections } mat sections, aligned by the registration marks.
    }
fab-note-one-sheet = Cut one sheet of film at a time.
fab-note-tabs = Knotwork Studio adds no hold-in tabs; the Bridges hold the pieces.
fab-note-tool-case-leather = Case the leather before tooling.
fab-note-tool-oak-gap = In oak, keep the Gap at least 3.5 mm.
fab-note-two-layer = Two stencils: overs and unders share the registration marks.
fab-note-weed-negatives = Weed the cut-out windows before lifting the stencil.
fab-note-xtool-unverified = xTool uses LightBurn's palette; not yet tested on hardware.
fab-note-casting-shrink = Cast metal shrinks about 3 % after polishing; the casting house keeps the ring size.
fab-note-stl-units = STL has no units: the numbers are millimetres.
fab-note-obj-units = OBJ has no units: the numbers are millimetres (import at scale 1 into a millimetre scene).
fab-note-document-embedded = The Knotwork Document is inside the 3MF.
fab-note-inlay = The plug (INLAY_M) is mirrored and lies to the right of the pocket (INLAY_F).
fab-note-heightmap = White is the top of an over Pass, black the background; the scale is in the PNG text "knot:heightmap".

## Material notes
fab-material-note-pet-100 = Easiest to cut, least durable; light enough to lift in the wind.
fab-material-note-pet-190 = The plotter default; a little less durable than 10 mil.
fab-material-note-pet-250 = The most used film indoors; fine detail is fine.
fab-material-note-pet-360 = Rollers on flat surfaces only; not for fine decorative work.
fab-material-note-petg-laser = Bureau laser stock; a Frame is required.
fab-material-note-pp-sheet = No vendor data; record a tear test before relying on it.
fab-material-note-ldpe = Laser-cut letter stencils; for spray.
fab-material-note-lldpe = Spray-gun stock; rollers and brushes are not recommended.
fab-material-note-board = Laser only; leave 1 mm of breathing room.
fab-material-note-vinyl = Single use; never laser (PVC).
fab-material-note-card-diode = Card for a diode laser.
fab-material-note-cast-shrink = Cast metal shrinks about 3 % after polishing.

## Calibration wizards
cal-pencil-title = Calibrate the pencil offset
cal-tear-title = Record a tear test
cal-base = Calibrating { $material }; the result is saved as your own Material.
cal-pencil-step1 = Cut the 20 mm test square.
cal-download-square = Download the test square (SVG)
cal-pencil-step2 = Trace the window three times with your pencil.
cal-pencil-step3 = Measure the outer edge of the graphite and enter the readings in mm.
cal-readings = Readings (mm)
cal-pencil-result = Pencil offset { $mm } mm
cal-err-too-few = Enter at least three readings.
cal-err-unreadable = A reading is not a number.
cal-err-spread = The readings differ by more than 0.2 mm; measure again.
cal-err-no-survivor = No Bridge survived; try a thicker Material.
cal-tear-help = Cut the coupon, then trace 20 times, roll 20 times and wipe 5 times. Untick every Bridge that tore.
cal-tear-width = Bridge width
cal-tear-cell = Bridge { $w } mm × { $l } mm survived
cal-tear-result = Minimum Bridge { $min }, longest Bridge { $len }
cal-who = Tested by
cal-tool = Tool
cal-save = Save to my Materials
cal-saved = Saved { $material }
cal-save-failed = Could not save fabrication settings: { $msg }
cal-download-preset = Download the Material file

## Fit wizards
fit-field-open = Fit to field…
fit-length-open = Fit to length…
fit-field-title = Fit to field
fit-intent = Resizing the Grid can change the weave and remove Breaks outside it. To keep this weave and change only its size, use Print or Export.
fit-positive = { $field } must be greater than 0 mm.
fit-nonnegative = { $field } must be 0 mm or more.
fit-invalid-stretch = Enter a numeric stretch percentage.
fit-current = Current
fit-proposed = Proposed
fit-breaks = Breaks: { $n }
fit-cell = Cell: { $cell }
fit-slack = Space outside Grid: { $slack }
fit-show-all = Show all { $count } sizes
fit-length-title = Fit to length
fit-field-width = Field width
fit-field-height = Field height
fit-margin = Margin
fit-keep-cell = Keep the cell size
fit-field-row = { $cols } × { $rows } cells of { $cell }: { $w } × { $h } mm, slack { $slack }
fit-length-strip = { $border }: the path is scaled to the usable length at the Style's cell size and the repeat count is fixed.
fit-length-target = Length
fit-length-excluded = Excluded (buckle, holes)
fit-length-stretch = Stretch (%)
fit-length-row = { $repeats } repeats ({ $cells } cells) of { $cell }, stretch { $stretch } %: { $length }
fit-length-spacer = and a spacer of { $mm }
fit-none = Nothing fits; try a larger field or a smaller margin.
fit-apply = Apply
history-fit-field = Fit to field: { $cols } × { $rows }
history-fit-length = Fit to length: { $repeats } repeats

## Tool-aware warnings (Style panel)
tool-ok = The design suits this tool.

## Guides, dimensions and measure
tool-measure = Measure
    .tooltip = Drag to measure a distance and angle in mm
guides-title = Guides
guides-dimensions = Dimensions
guides-snap = Snap to Pivots and Dots
guides-help = Drag a guide out of a ruler; drag it back onto the ruler or double-click it to remove it.
guide-x = Vertical guide at { $pos }
guide-y = Horizontal guide at { $pos }
guide-tooltip = Guide at { $pos }: drag to move, double-click to remove
guide-remove = Remove guide
guide-axis = Guide direction
guide-axis-x = Vertical
guide-axis-y = Horizontal
guide-position = Guide position (mm)
guide-add = Add guide
guides-clear = Clear guides
snap-primary-dot = primary Dot
snap-secondary-dot = secondary Dot
snap-pivot = Pivot
measure-label = { $length } · { $angle }°
measure-readout = Measured: { $m }
measure-clear = Clear
a11y-guide-added = Guide added at { $pos }
a11y-guide-removed = Guide removed
