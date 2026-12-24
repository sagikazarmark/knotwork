# Knotwork Studio — Explain facts, English (normative templates).
# Parameters are raw values: integers, Half shown as text ("6½"), enum keys
# (`$break`: horizontal | vertical; `$state`: wall-along | wall-across;
# `$edge_dir`: horizontal | vertical; `$parity`: even | odd; booleans
# `true` | `false`); translations choose the words.

fact-grid-size = { $cols } × { $rows } cells ({ $cols } columns, { $rows } rows): { $primary } primary dots, { $secondary } secondary dots, { $pivots } pivots.
fact-strands-plait = A plait of { $p } × { $q } cells has gcd({ $p }, { $q }) = { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-annulus = A ring of { $p } rings × { $q } sectors has gcd(2·{ $p }, { $q }) = gcd({ $twop }, { $q }) = { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-frame = A frame of { $p } × { $q } cells, width { $n }, has 2·gcd(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-frame-half = A frame of { $p } × { $q } cells, width { $n }, has gcd(|{ $p } − { $q }|, 2·{ $n }) = { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-lshape = An L-shape { $p } × { $q } cells, width { $n }, has gcd(|{ $p } − { $q }|, { $n }) = { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-triangle = A triangle with { $p } vertices per side has ⌊({ $p } + 1)/2⌋ = { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-observed = This knot has { $value } { $value ->
        [one] strand
       *[other] strands
    }.
fact-strands-observed-plait = Without its { $breaks } { $breaks ->
        [one] Break
       *[other] Breaks
    } the plait would have { $plait ->
        [one] { $plait } Strand
       *[other] { $plait } Strands
    }.
fact-crossings = Crossings: 2·{ $p }·{ $q } − { $p } − { $q } − { $breaks } = { $value }.
fact-crossings-observed = Crossings: { $value }.
fact-regions = Regions: { $value } — { $at_centres } around cell centres and { $at_corners } around corner dots. They two-colour like a chequerboard.
fact-parity-holds = Parity check: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] ✓
       *[false] ✗
    }. Every Break here changes the strand count by exactly one.
# The same for print and screen readers (`-sr`: the symbol spelled out).
fact-parity-holds-sr = Parity check: { $strands } ≡ { $gcd } + { $breaks } (mod 2) { $holds ->
        [true] holds
       *[false] fails
    }. Every Break here changes the strand count by exactly one.
fact-parity-na = The parity rule does not apply: some Breaks run along their edge (Wall-along), so a toggle may leave the count unchanged.
fact-max-strands = The most Strands a { $p } × { $q } grid can have is { $p }·{ $q } = { $value }: one ring in every cell.
fact-monolinear-budget = To reach a single Strand from gcd = { $k } you need at least { $min } Breaks and never more than { $max }.
fact-alternation-theorem = Every closed knot made of crossings alone alternates: each over Pass is chosen locally from the chequerboard, so nothing global can go wrong.
fact-pass-over-grid = This Pivot is in { $parity ->
        [even] an even
       *[odd] an odd
    } column, so the { $diag } Pass is over.
fact-pass-over-region = This Pass is over because the Region on its left is shaded.
fact-pass-over-global-flip = Global flip is on, so the over/under rule is inverted everywhere.
fact-pass-flipped = This Crossing carries a Flip, so its over Pass is the opposite of the rule.
fact-break-mapping = A { $break ->
        [horizontal] Horizontal Break
       *[vertical] Vertical Break
    } here becomes { $state ->
        [wall-along] Wall-along
       *[wall-across] Wall-across
    } because the edge it sits on runs { $edge_dir ->
        [horizontal] horizontally
       *[vertical] vertically
    }.
fact-break-merge = This Break joined two Strands into one (−1).
fact-break-split = This Break split one Strand into two (+1).
fact-break-none = This Break re-routed a Strand without changing the count (0).
fact-break-predict = A { $break ->
        [horizontal] Horizontal Break
       *[vertical] Vertical Break
    } here would { $delta ->
        [-1] join two Strands
        [1] split a Strand
       *[0] leave the count unchanged
    }.
fact-validity-alternating = Alternating: every Strand goes over, under, over, under all the way round.
fact-validity-flip = Non-alternating: { $count } { $count ->
        [one] Crossing carries
       *[other] Crossings carry
    } a Flip, so a Strand passes over twice (or under twice) there.
fact-validity-free = Non-alternating: the weave is set by hand at { $count } { $count ->
        [one] crossing
       *[other] crossings
    }.
fact-validity-open = Open: { $count } { $count ->
        [one] Strand ends
       *[other] Strands end
    } at Terminations instead of closing.
fact-validity-termination-parity = Strand { $strand }'s two ends are { $passes } Passes apart — an odd number — so it cannot alternate. Move one end by one Pass.
fact-symmetry-reversing = Mirror symmetry copies the Breaks, but the weave comes out turned over, not mirrored. Use Global flip for the other handedness.
fact-symmetry-preserving = Rotation and translation copy both the Breaks and the weave exactly.
fact-known-knot = This is { $name ->
        [solomons-knot] Solomon's knot
        [trefoil] the trefoil
        [borromean-rings] the Borromean rings
       *[seven-four] the knot 7₄
    }.
fact-strand-detail = Strand { $index }: { $passes } Passes ({ $over } over, { $under } under), { $closed ->
        [true] closed
       *[false] open
    }.

## "Show the maths": formula and source

fact-detail = { $formula } — { $source }
source-fisher-mellor = Fisher & Mellor 2004, Theorem { $theorem }
source-gross-tucker = Gross & Tucker, { $item }
source-jablan = Jablan 2001
source-mercat = Mercat
source-bain = Bain 1951
source-derived = derived by Knotwork
explain-show-maths = Show the maths

## Counts caption of the construction-sheet print

caption-grid = { $cols } × { $rows } cells
caption-counts = { $strands }, { $crossings }, { $regions }
count-crossings = { $n ->
        [one] { $n } Crossing
       *[other] { $n } Crossings
    }
count-regions = { $n ->
        [one] { $n } Region
       *[other] { $n } Regions
    }
