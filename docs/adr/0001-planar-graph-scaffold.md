---
status: accepted
---
# The Scaffold is a planar graph with a rotation system; grids are constructors over it

Every existing tool is either a rectangular break-grid (fast, intuitive, cannot do circles, free shapes or meshes) or a planar-graph editor (general, but tedious for regular plaits). The literature shows the grid is a special case of the graph: a p×q plait is the medial graph of the grid graph on cell centres, and a breakline is an edge deletion or contraction (Gross & Tucker 2011, Thm 3.6; Mercat). We therefore store one model — the Scaffold: vertices with cyclic edge order, edges with a state in {Cross, Flip, Wall-along, Wall-across} — and make Grid, Polar, Border, Free graph and shape-fill *constructors* that produce it. The grid remains the primary UI because that is how most users think, but symmetry, counting, repair, rendering and every export are written once against the Scaffold.

## Consequences

- Any new layout (hexagonal lattice, outline-following border, knot on a mesh) is a constructor, not a new engine.
- Grid-specific niceties (tap-to-cycle Breaks, Compact code, parity rules) live in the Grid constructor and the app, not in the topology code.
- The Scaffold of a Grid is the *inner* grid graph (cell centres), not the corner graph; the border is the outer face and needs no explicit perimeter breaks. This must not be "fixed" by someone adding perimeter walls.
