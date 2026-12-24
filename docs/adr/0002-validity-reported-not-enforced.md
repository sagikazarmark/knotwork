---
status: accepted
---
# Validity is a reported property of a Knot, never a reason to refuse to build one

The planar-graph model with a local over/under rule produces an alternating weave by construction, and it is tempting to make the type system refuse anything else. Three real users need non-alternating or open knots: artists flipping a crossing for effect, teachers letting pupils diagnose a broken weave, and leatherworkers ending a strand at a buckle. We therefore compute a `Validity` value (Alternating | NonAlternating | Open, with locations and explanations) on every Knot and show it, and only the *export* step may refuse — and only when the declared Purpose physically requires closure (for example a one-piece laser lattice). The default path still guarantees alternation; we simply do not lock the door.
