# Knotwork Studio — shell, toolbar, Design panel, status bar and history labels (en).
# Terms follow CONTEXT.md.

## Shell

app-name = Knotwork Studio
route-loading = Loading…
ui-untitled = Untitled
ui-modified = Modified
ui-unmodified = No changes
route-templates = Templates
route-packs = Packs
route-export = Export
route-print = Print
route-settings = Settings
route-help = Help
ui-back-to-editor = Back to the Editor
ui-close = Close
ui-language = Language
# A draft translation in the language picker, rendered in that language (locales/STATUS.md).
ui-language-draft = { $name } (draft)

## Studio shell

studio-analysis = Analysis
studio-inspector = Inspector
studio-close-inspector = Close inspector
studio-open-inspector = Open inspector
inspector-expand = Expand inspector
inspector-restore = Show canvas beside inspector
resize-pending = Grid: { $current } · Pending: { $draft }
resize-review = Apply the pending Grid resize?
resize-discard = Discard resize
resize-apply = Resize Design
dimensions-proof = Check size for export
hint-break-help = How Breaks work
hint-select-touch = Tap a Ribbon to select a Strand. Drag around dots to select Pivots.
fit-usable = Space inside margins
fit-grid-only = Grid only
fit-overrun = Artwork exceeds usable space (width × height)
fit-within = Ribbon edges fit inside the margins.
fit-unlock-cell = Turn off “Keep the cell size” to fit the artwork.
size-cut = Cut paths
size-tool = Tool paths
job-review = Review
job-recheck = Design or settings changed. Recheck the output.
strand-identifier = Strand identifier
zoom-to-edit = Zoom to edit
last-break = Last Break
break-consequence = A Break can join two Strands or split one. Check the Strand count in Analysis.
hint-flood-touch = Tap an area to fill or remove its Mask.
flood-ignore = Ignore Breaks
selection-horizontal = Horizontal
selection-vertical = Vertical
selection-clear = Clear Breaks
selection-pivots = Pivots: { $n }
selection-cells = Cells: { $n }
selection-strands = Strands: { $n }
studio-symmetry-off = Symmetry: Off
studio-style-scope = Whole Style · all Strands
studio-style-locked = Style is managed by the active lesson or exercise.
studio-learn = Learning
studio-tools-menu = Tools
studio-show-on-canvas = Show on canvas
studio-resize-inspector = Resize inspector (arrow keys; double-click to reset)
studio-application-menu = Application menu
studio-document-menu = Document
studio-tool-options = Tool options

## Offline and updates

ui-update-available = Update available — reload
ui-update-message = A new version of Knotwork Studio is ready. Save your work, then reload to use it.
ui-update-aria = App update
settings-section-offline = Offline
settings-offline-ready = Offline ready: Knotwork Studio works without a network connection on this device.
settings-offline-pending = Preparing offline use…
settings-offline-unavailable = Offline use is not available in this browser; keep this tab open or download your work often.

## Settings

settings-intro = Settings are kept on this device and are not part of any Document.
settings-section-language = Language and numbers
settings-section-display = Display
settings-language-draft-note = This translation is a machine-assisted draft awaiting review by a native speaker. English is the reference; corrections are welcome.
settings-decimal = Decimal separator
settings-decimal-follow = Follow the language
settings-decimal-point = Point (1,234.5)
settings-decimal-comma = Comma (1 234,5)
settings-units = Length units
settings-units-mm = Millimetres (mm)
settings-units-in = Inches (in)
settings-high-contrast = High-contrast theme
    .note = Black on white with strong outlines; the Style’s High contrast palette is separate.
settings-reduced-motion = Reduced motion
settings-motion-follow = Follow the system
settings-motion-on = On
settings-motion-off = Off
settings-dyslexia = Dyslexia-friendly text
    .note = Plain sans-serif letters, wider spacing, an off-white background and left-aligned text.
settings-ui-scale = Text size
settings-reset = Reset to defaults
settings-example = Example: { $sample }

## toolbar

toolbar-aria = Tools
tool-break = Break
    .tooltip = Click a Pivot to cycle its Break; drag to paint (B)
tool-mask = Mask
    .tooltip = Paint cells off or back on; Alt+click floods (M)
tool-flood = Flood
    .tooltip = Flood-fill the Mask of a Break-bounded area; Shift ignores Breaks
tool-select = Select
    .tooltip = Click a Ribbon to select a Strand. Drag around dots to select Pivots, then press H, V or Delete (S)
tool-pan = Pan
    .touch = Drag to move the view.
    .tooltip = Drag to move the view (P, or hold Space)
ui-symmetry = Symmetry
sym-mirror-h = Mirror H
    .tooltip = Mirror left ↔ right (Shift+H)
sym-mirror-v = Mirror V
    .tooltip = Mirror top ↔ bottom (Shift+V)
sym-rot2 = Rot 2
    .tooltip = Half-turn about the centre
sym-rot4 = Rot 4
    .tooltip = Quarter-turn about the centre
    .disabled = Rot 4 needs a square Grid
ui-view = View
ui-view-finished = Finished
ui-view-skeleton = Skeleton
ui-view-construction-sheet = Construction sheet
ui-view-xray = X-ray
ui-zoom-in = Zoom in
ui-zoom-out = Zoom out
ui-zoom-fit = Fit
ui-zoom-100 = 100 %
ui-undo = Undo
ui-redo = Redo
ui-global-flip = Global flip
    .tooltip = Invert every Crossing's over/under (F)
ui-rulers = Rulers
ui-what-if = What-if preview

## design panel

panel-design = Design
ui-grid = Grid
ui-cols = Columns
ui-rows = Rows
ui-anchor = Anchor
anchor-top-left = Top left
anchor-top = Top
anchor-top-right = Top right
anchor-left = Left
anchor-centre = Centre
anchor-right = Right
anchor-bottom-left = Bottom left
anchor-bottom = Bottom
anchor-bottom-right = Bottom right
ui-resize = Resize
ui-resize-note = Grids above 60 cells per side are slower to edit.
ui-border = Border
ui-border-closed = Closed
ui-border-open = Open
side-n = Top
side-e = Right
side-s = Bottom
side-w = Left
ui-join = Join Strands
    .tooltip = Add Breaks until the Strands are joined into as few as possible
join-minimal = Fewest Breaks
join-symmetric = Keep symmetry
ui-clear-breaks = Clear Breaks
ui-clear-masks = Clear Masks
panel-history = History
panel-explain = Explain
panel-style = Style
history-start = Opened Document

## Break names

brk-none = no Break
brk-horizontal = Horizontal Break
brk-vertical = Vertical Break

## status bar

status-aria = Status
status-strands =
    { $n ->
        [one] { $n } Strand
       *[other] { $n } Strands
    }
status-crossings-regions = { $c } { $c ->
        [one] Crossing
       *[other] Crossings
    } · { $r } { $r ->
        [one] Region
       *[other] Regions
    }
status-pivot = Pivot row { $row }, col { $col }
status-pivot-break = Pivot row { $row }, col { $col } · { $brk }
status-cell = Cell row { $row }, col { $col }
status-whatif = Next edit: { $strands }
studio-no-weave = No visible weave
studio-masked = The Mask covers the Grid. Clear Masks in Analysis or undo the last change.
studio-zoom = Zoom: Fit or 100%
fab-empty-recovery = No artwork to cut. Return to Design and unmask cells, add artwork or undo the last change.
fab-stencil-open = The weave is { $validity }. The stencil follows the open ends. Check their position in the cut preview.
fab-stencil-validity = The weave is { $validity }. Check the crossing gaps in the cut preview.
status-progress = { $stage } { $pct } %
stage-weaving = Weaving
stage-laying-out = Laying out
stage-listing = Drawing
validity-alternating = Alternating
validity-non-alternating = Non-alternating
validity-open = Open
validity-non-alternating-open = Non-alternating, open
validity-aria = Validity: { $validity }. Activate for an explanation.
symmetry-flip-offer = Mirror turned the weave over — apply Global flip?
ui-flip = Flip
ui-not-now = Not now
err-derive = Could not build the knot: { $msg }
hint-view-fallback = { $view } is not available for this Design; showing Finished.
hint-palette-exhausted = { $strands } Strands, { $colours } colours — colours repeat

## history labels

history-set-break = { $break ->
        [none] No Break
        [horizontal] Horizontal Break
       *[vertical] Vertical Break
    } at row { $row }, column { $col }
history-paint-breaks =
    { $n ->
        [one] { $n } Break painted
       *[other] { $n } Breaks painted
    }
history-symmetric =
    { $n ->
        [one] { $n } Pivot written by { $op }
       *[other] { $n } Pivots written by { $op }
    }
history-set-breaks =
    { $n ->
        [one] { $n } Break set
       *[other] { $n } Breaks set
    }
history-mask =
    { $n ->
        [one] { $n } cell masked
       *[other] { $n } cells masked
    }
history-unmask =
    { $n ->
        [one] { $n } cell unmasked
       *[other] { $n } cells unmasked
    }
history-flood = Flood: { $count } cells { $masked ->
        [true] masked
       *[false] unmasked
    }
history-resize = Grid resized to { $cols } × { $rows }
history-border = Border { $border }
history-global-flip-on = Global flip on
history-global-flip-off = Global flip off
history-join = Join Strands: { $before } → { $after }
history-clear-breaks = Clear Breaks
history-clear-masks = Clear Masks

# Help ▸ About: the version, the code licence and the bundled typeface's notice (OFL-1.1 §2).
about-title = About
about-version = Knotwork Studio { $version }.
about-code-licence = The code is free software under the MIT licence or the Apache licence 2.0, at your choice. Bundled templates and lessons are CC0; your own drawings, stencils and worksheets are yours.
about-typeface-title = Bundled typeface
about-typeface = Worksheet PDFs set their text in { $family }, which is embedded in them under the SIL Open Font License 1.1. Documents made with it are unrestricted.
about-typeface-source = Source { $source }; SHA-256 { $sha256 }.
about-typeface-licence = Show the font licence
