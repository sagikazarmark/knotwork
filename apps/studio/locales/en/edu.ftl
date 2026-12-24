# Pattern packs, lesson runner, exercises, corpus browser and
# worksheets. Pack content (titles,
# instructions, prompts, hints) comes from each pack's own i18n/<lang>/*.ftl.

## Pattern packs

packs-title = Pattern packs
packs-import = Import pack…
packs-import-note = Pick a .knotpack (or .zip) file: a Pattern pack folder zipped, with pack.json at its root. Knotwork Studio checks it and shows what it holds before anything is installed. It stays on this device.
packs-imported = Pattern pack “{ $name }” added.
packs-import-failed = This pack cannot be used: { $msg }
packs-remove = Remove
packs-bundled = Bundled
packs-counts =
    { $templates ->
        [one] { $templates } Template
       *[other] { $templates } Templates
    }, { $lessons ->
        [one] { $lessons } lesson
       *[other] { $lessons } lessons
    }, { $exercises ->
        [one] { $exercises } exercise
       *[other] { $exercises } exercises
    }, { $corpus ->
        [one] { $corpus } corpus entry
       *[other] { $corpus } corpus entries
    }
packs-not-kept = Too large to keep after Knotwork Studio closes: import it again next time.
packs-page-note = Pattern packs are plain files. You choose what to import, and you export a pack yourself to share it; Knotwork Studio has no online gallery and sends nothing anywhere.
packs-source-imported = Imported
packs-no-licence = no licence
packs-presets =
    { $n ->
        [one] { $n } preset
       *[other] { $n } presets
    }
packs-shadows =
    { $n ->
        [one] Replaces an item loaded before it: { $ids }
       *[other] Replaces { $n } items loaded before it: { $ids }
    }
packs-integrity-verified = Sealed: the files are intact.
packs-integrity-unsealed = Not sealed (zipped by hand).
packs-integrity-mismatch = The files changed after the pack was built.
packs-enabled = Use this pack
packs-export = Export .knotpack…
packs-exported = Pack { $name } exported.
packs-preview-label = Pack check
packs-preview-title = Check “{ $name }” before installing
packs-preview-meta = { $id } { $version } · Licence: { $licence }
packs-preview-replaces = Replaces the installed version { $version }.
packs-preview-ok = No problems found.
packs-preview-errors =
    { $n ->
        [one] One error: this pack cannot be installed.
       *[other] { $n } errors: this pack cannot be installed.
    }
packs-preview-warnings =
    { $n ->
        [one] One warning.
       *[other] { $n } warnings.
    }
packs-preview-shadows =
    { $n ->
        [one] It replaces one item already loaded:
       *[other] It replaces { $n } items already loaded:
    }
packs-install = Install
packs-cancel = Cancel
packs-make-title = Save my work as a pack
packs-make-note = Puts the open Design (with its Capsules) as a Template, its Style as a preset and your calibrated Materials into one sealed .knotpack file to keep or share.
packs-make-id = Pack id (vendor.name)
packs-make-name = Name
packs-make-licence = Licence (SPDX)
packs-make-include = Include
packs-make-design =
    { $capsules ->
        [0] The open Design as a Template
        [one] The open Design as a Template, with its Capsule
       *[other] The open Design as a Template, with its { $capsules } Capsules
    }
packs-make-style = Its Style as a preset
packs-make-materials =
    { $n ->
        [0] My calibrated Materials (none yet)
        [one] My calibrated Material
       *[other] My { $n } calibrated Materials
    }
packs-make-save = Save .knotpack…
packs-make-saved = Pack “{ $name }” saved.
packs-make-failed = The pack cannot be made: { $msg }
packs-make-bad-id = Give the pack an id such as yourname.knots: lowercase letters, digits, _ and - joined by dots; knot.* is reserved.
packs-make-bad-licence = Give the licence as an SPDX id, such as CC0-1.0 or CC-BY-4.0.
packs-make-empty = Choose something to put in the pack.

## Learning sections

templates-cat-allen = Allen’s elementary knots
templates-cat-border = Border strips
templates-cat-other = More Templates
corpus-date-circa = c. { $year }
corpus-date-range = { $from }–{ $to }

## Lessons

lesson-steps = Lesson steps
lesson-step-of = Step { $n } of { $total }
lesson-step-opened = Step { $n }: { $title }
lesson-leave = Leave lesson
lesson-locked-size = The grid size is fixed in this step; you can place Breaks.
lesson-locked-breaks = The grid and its Breaks are fixed in this step.
lesson-predict-first = Predict first: the counts appear after Reveal.
lesson-skip = Skip
lesson-reveal = Reveal
lesson-reveal-disabled = Answer every question (or skip it) to reveal
lesson-facts = What the knot shows
lesson-next = Next step
lesson-finish = Finish lesson
lesson-finished = Lesson complete. Well done!
lesson-design-missing = This step’s Design “{ $id }” is not in any loaded Pattern pack.
prediction-correct = You said { $guess }; it is { $answer }. Correct!
prediction-off-by = You said { $guess }; it is { $answer }.
prediction-skipped = Skipped; it is { $answer }.
prediction-not-computable = The answer cannot be worked out for this Design.
edu-count-hidden = count hidden until the reveal
edu-validity-hidden = Validity hidden until the reveal
edu-counts-after-reveal = Strands, Crossings and Validity appear after Reveal
edu-pivot-announce = row { $r }, column { $c }: { $state ->
        [none] no Break
        [horizontal] Horizontal Break
       *[vertical] Vertical Break
    }
edu-locked-size = The grid size is fixed in this lesson.
edu-locked-breaks = The Breaks are fixed in this lesson.

## Historical corpus

corpus-citation = Citation
corpus-licence-note = Images
corpus-reconstruction = About this reconstruction
corpus-reviewed-by = Checked against the source by { $name }.
corpus-region-irish = Irish
corpus-region-northumbrian = Northumbrian
corpus-region-welsh = Welsh
corpus-region-pictish = Pictish
corpus-region-scottish = Scottish
corpus-region-other = Other
corpus-confidence-exact = Exact
corpus-confidence-close = Close
corpus-confidence-schematic = Schematic
corpus-open-read-only = Open read-only
corpus-open-copy = Open as a copy
corpus-opened-read-only = Opened read-only: the grid and its Breaks are locked. Open it as a copy to edit.
corpus-opened-copy = Opened as an editable copy.

## Lessons in Learning

lessons-title = Lessons
lessons-note = Lesson flows from the Pattern packs: each step opens a Design, asks you to predict, then reveals. Progress is saved on this device only.
lessons-steps =
    { $n ->
        [one] { $n } step
       *[other] { $n } steps
    }
lessons-start = Start
lessons-resume = Resume at step { $n }
lessons-reset = Reset progress

## Pack Templates, exercises and the corpus

templates-repeat =
    { $n ->
        [one] repeat { $n } cell
       *[other] repeat { $n } cells
    }
templates-unverified = unverified
    .tooltip = The Break positions are read from Allen’s figures and not yet checked against the plates.
templates-allen-note = J. Romilly Allen’s eight elementary knots (1904) as Grid strips with their repeat, ready to use as Border Units. Knots marked unverified still need checking against Allen’s plates.
exercises-title = Exercises
exercises-note = Practise the graph method: predict a count, or change the Design until Check says it is right. Hints come one at a time.
exercises-start = Start
exercise-panel = Exercise
exercise-leave = Leave exercise
exercise-your-strands = Your answer: how many Strands?
exercise-your-crossings = Your answer: how many Crossings?
exercise-build-note = Edit the Design on the canvas, then press Check.
exercise-check = Check
exercise-hint = Hint ({ $n } of { $total })
exercise-hints = Hints
exercise-reveal = Show the answer
exercise-correct = Correct — well done!
exercise-not-yet = Not yet. Try again, or ask for a hint.
exercise-no-guess = Type your answer first.
exercise-error = This Design cannot be checked: { $msg }
exercise-answer-strands =
    { $n ->
        [one] The answer is { $n } Strand.
       *[other] The answer is { $n } Strands.
    }
exercise-answer-crossings =
    { $n ->
        [one] The answer is { $n } Crossing.
       *[other] The answer is { $n } Crossings.
    }
exercise-answer-design = The answer, drawn beside your Design:
exercise-open-answer = Open the answer as a copy
exercise-answer-fingerprints = Any Design whose Strands match is accepted: { $n ->
        [one] { $n } Strand
       *[other] { $n } Strands
    } with { $passes } Passes.
exercise-source = After: { $source }
corpus-title = Historical corpus
corpus-note = Reconstructions of knotwork from manuscripts and carved stones, drawn as Designs — never photographs. Each names its source and where a licensed image can be seen.
corpus-filter = Filter by region

## Worksheets: the printed text, then the dialog

worksheet-title = Celtic knot: count the strands
worksheet-answer-key = answer key
worksheet-name = Name
worksheet-class = Class
worksheet-date = Date
worksheet-prompt-l1 = Join the dots with diagonals and finish the plait. How many strands?
worksheet-prompt-l2 = Finish the arches and weave over-under. Count the strands and write gcd(p, q).
worksheet-prompt-l3 =
    { $target ->
        [one] Half the Breaks are marked. Add the rest so the knot has { $target } strand. Check: strands ≡ gcd + Breaks (mod 2).
       *[other] Half the Breaks are marked. Add the rest so the knot has { $target } strands. Check: strands ≡ gcd + Breaks (mod 2).
    }
worksheet-level = Level { $n }
worksheet-grid-size = { $cols } × { $rows } cells
worksheet-check-bar = 10 mm - measure to check the print is true size
worksheet-alt-grid = A dot grid of { $cols } by { $rows } cells at { $pitch } mm.
worksheet-answer = Answer: { $strands }.
worksheet-answer-gcd = Answer: { $strands }; gcd({ $cols }, { $rows }) = { $gcd }.
worksheet-answer-parity = Answer: { $strands }; { $n } ≡ { $gcd } + { $breaks } (mod 2).
worksheet-alt-answer =
    { $n ->
        [one] The finished knot has { $n } strand, numbered on the drawing.
       *[other] The finished knot has { $n } strands, numbered on the drawing.
    }
worksheet-dialog-title = Worksheet
worksheet-open = Worksheet…
worksheet-level-label = Level
worksheet-level-1 = Level 1: dots
worksheet-level-2 = Level 2: dots and diagonals
worksheet-level-3 = Level 3: construction and half the Breaks
worksheet-set = A set of all three levels
worksheet-steps = Bain steps drawn
worksheet-pitch = Dot pitch
worksheet-paper = Paper
worksheet-paper-a4 = A4
worksheet-paper-letter = Letter
worksheet-langs = Languages
worksheet-answer-key-label = Answer key on its own page
worksheet-dyslexia = Dyslexia-friendly (cream paper, clear letters, wider spacing)
worksheet-design = Breaks at Level 3 come from the current Design ({ $cols } × { $rows } cells).
worksheet-plait = The current Design is not a Grid: a plait of the size below is drawn.
worksheet-cols = Columns
worksheet-rows = Rows
worksheet-download = Download PDF
worksheet-print = Print
worksheet-pages =
    { $n ->
        [one] { $n } page
       *[other] { $n } pages
    }
worksheet-true-size = Print at 100 % (“actual size”); the 10 mm bar checks it.
worksheet-pitch-range = The pitch must be between 5 and 25 mm.
worksheet-unsupported = Worksheets need a Grid with whole rows.
worksheet-saved = Worksheet saved.
