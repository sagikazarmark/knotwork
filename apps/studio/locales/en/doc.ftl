# Knotwork Studio — Document lifecycle, Templates, Share, Random and Import (en).
# Terms follow CONTEXT.md.

## lifecycle

doc-new = New
doc-new-free = New Free graph
doc-open = Open…
doc-open-recent = Open Recent
doc-recent-empty = No recent Documents
doc-recent-missing = This file is no longer there
doc-clear-recent = Clear recent
doc-save = Save
doc-download = Download
doc-save-as = Save As…
doc-download-as = Download as…
doc-file-name = File name
doc-template-note = Original Template: { $note } Licence: { $licence }.
doc-share = Share…
doc-random = Random…
doc-import = Import…
doc-downloaded-copy = { $name } — downloaded copy
doc-saved = Saved
doc-saved-at = Saved { $time }
doc-autosaved = Autosaved { $time }
doc-autosaved-not-downloaded = Autosaved { $time } — not yet downloaded
doc-downloaded = Downloaded { $name } — look in your Downloads folder.
doc-saved-to = Saved { $name }
doc-download-bar = Your work is kept in this browser only for recovery. Download your file to keep it.
doc-download-now = Download your file
doc-unsaved-title = Unsaved changes
doc-unsaved-body = Save the changes to “{ $name }” before continuing?
doc-dont-save = Don’t save
doc-cancel = Cancel
doc-recover-title = Recover unsaved work?
doc-recover-body = Recover unsaved work on “{ $name }” from { $time }?
doc-recover-privacy = The copy was kept on this device only; nothing was sent anywhere.
doc-recover-more =
    { $n ->
        [one] { $n } more Document can be recovered after this one.
       *[other] { $n } more Documents can be recovered after this one.
    }
doc-recover = Recover
doc-discard = Discard
doc-keep = Keep for later
doc-recover-gone = The recovery copy of “{ $name }” is no longer there.
doc-autosave-failed = Autosave failed: { $msg }
doc-drop = Drop a .knot file, or an SVG/PNG exported by Knotwork Studio, to open it
doc-underlay = “{ $name }” has no Knotwork Document inside — use Import underlay… to trace over it.
doc-rejected = Cannot open this: { $reason }
doc-opened-embedded = Opened the Document embedded in “{ $name }” as a new Document.
doc-opened-code = Opened the shared code as a new Document.
a11y-opened = Opened { $name }
a11y-opened-copy = Opened a copy of { $name }
a11y-autosaved = Autosaved for recovery
err-permission-denied = Permission denied — choose where to save with Save As…
err-not-found = Not found: { $what }
err-unsupported = Not available here: { $what }
err-io = Could not read or write the file: { $msg }
err-quota = Browser storage is full — download your file now.
err-internal = Something went wrong: { $msg }

## Templates

templates-all = All
templates-thumb-alt = { $title }, Finished View
templates-licence = Licence: { $licence }
template-kind-plait = Plait
template-kind-frame = Frame
template-kind-cross = Cross
template-kind-window = Window
template-kind-rings = Rings
template-kind-trefoil = Trefoil
template-kind-solomon = Solomon’s knot
template-kind-emblem = Emblem

## Share

share-title = Share
share-code-aria = Compact code
share-copy-code = Copy code
share-copy-link = Copy link
share-sheet = Share…
share-text = A knot made with Knotwork Studio
share-code-copied = Code copied
share-link-copied = Link copied
share-url-aria = Share link
share-qr-aria = QR code of the share link
share-qr-too-long = This code is too long for a QR code; share the link or the .knot file instead.
share-losses = Not included in the code
share-loss-style = Style (Width, Gap, colours): the code carries only the Grid, Breaks, Masks and border
share-loss-flips = per-Crossing Flips
share-loss-stitch = stitch parameters
share-loss-terminations = Terminations
share-loss-overrides = per-Strand overrides
share-privacy = Nothing leaves this device unless you send this link yourself. The code describes only the Grid size, Breaks and Masks.
share-grid-only = Compact codes exist for Grid Designs only — share the .knot file instead.
share-half-rows = Compact codes carry whole rows only; this Grid has a half row — share the .knot file instead.
share-too-large = Compact codes carry Grids up to { $max } × { $max } — share the .knot file instead.
share-paste = Paste a code
share-paste-button = Paste
share-open = Open
share-code-error-at = Character { $index }: { $msg }
share-code-error = This code cannot be read: { $msg }

## Random

random-title = Random Design
random-density = Density
random-wall = Break run length
random-wall-min = Shortest run
random-wall-max = Longest run
random-sym-none = None
random-sym-four-fold = Four-fold
random-filters = Filters
random-filter-tails = No tails
random-filter-donuts = No one-cell Regions
random-filter-twists = No twists
random-filter-sinks = No sinks
random-filter-ladders = No ladders
random-single = Single Strand
random-masks = Use current Masks
random-masks-none = The Grid has no Masks
random-border-open = Open border
random-seed = Seed
random-copy-seed = Copy
random-seed-copied = Seed copied
random-shuffle = New seed
random-seed-invalid = The seed is a whole number from 0 to 18446744073709551615.
random-generate = Generate
random-determinism = The same seed and settings give the same Design in this version of Knotwork Studio.
random-result = { $label }: { $strands }.
random-single-failed = Joining into a single Strand was not possible with these settings.
history-random = Random { $cols }×{ $rows }, seed { $seed }
a11y-random = { $label }; { $strands }

## Import

import-title = Import
import-help = Paste a celtic-knot-maker link, an ASCII map (a “W H” line, then the map) or a Knotwork code. Nothing is sent anywhere.
import-kind = Kind
import-kind-auto = Detect
import-kind-ckm = celtic-knot-maker link
import-kind-ascii = ASCII map
import-kind-compact = Knotwork code or link
import-detected = Detected: { $kind }
import-text = Text to import
import-preview = { $size } Grid, { $strands }
import-losses = Not imported
import-assumptions = Assumed
import-open = Open as new Document
import-opened = Imported a { $kind } as a new Document.
import-empty = Paste something to import.
import-error = Cannot import: { $msg }
# Home and unified New Document
new-document-title = New Document
new-home-title = Design a Celtic knot
new-home-note = Shape the weave, then size it for your workpiece.
new-home-create = Start with a Grid, arrange rings or draw by hand.
new-from-template = From Template
new-create-tab = Create
new-grid = Grid
new-inspiration = Try an editable example
new-builtin = Built-in
new-source-note = Configure your Source before creating. Dimensions are cell counts; appearance and physical size can be adjusted in the editor.
new-free-note = Start with an empty Scaffold. Add your first vertex in the editor after creating.
new-template-copy-note = Creates an editable copy with the Template’s Style and attribution. The original stays in the catalogue.
new-select-template = Select an available Template matching your filters.
new-search = Search Templates
new-no-templates = No matching Templates. Adjust the search or Pattern pack filter.
new-import-packs = Import / manage Pattern packs…
new-back = Back to New Document
new-create-copy = Create editable copy
new-preview-label = Candidate preview
new-preview-large = Preview available in the editor after creating this larger Design.
new-underlay-needs-document = Create or open a Document before importing an underlay.

new-home-label = Home
new-home-create-title = Create a Document
new-home-template-title = Start from a Template
new-home-template-note = Adapt a plait, frame or motif from the collection.
new-choose-source = Create from scratch
new-browse-templates = Browse Templates
new-continue = Recent Documents
new-choose-source-note = Choose how to construct your Design
new-source-grid-note = Rows and columns. Start with an unbroken Plait.
new-source-free-note = Place vertices and draw edges by hand.
new-source-polar-note = Arrange cells in rings and sectors.
new-source-lattice-note = Triangular, hexagonal or tilted arrangements.
new-source-wrapped-note = Continue a lattice around a cylinder or torus.
new-source-border-note = Repeat a Unit along a straight or rectangular path.
new-cols-cells = Columns (cells)
new-rows-cells = Rows (cells)
new-grid-units-note = In Design, resize up to 200 cells per side or use Fit to field to set the physical size.
new-default-style-note = Starts with the default Style. Fine-tune appearance in the editor.
new-no-document-note = No active Document. Choose where to begin.
new-keep-current-note = Your current Document stays open until you create.
new-cancel-home = Cancel · return Home
new-cancel-document = Cancel · return to Document
new-create-document = Create Document

doc-retry = Retry
doc-persistence-error-title = Could not complete the operation
doc-recovery-copies = Recovery copies…
