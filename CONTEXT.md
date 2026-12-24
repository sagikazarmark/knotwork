# Knotwork

Knotwork designs, renders, analyses and fabricates Celtic knotwork (interlace). This glossary is the project's ubiquitous language: specs, code identifiers, UI strings and file formats use these terms and no others.

## Language

### The pipeline

**Document**:
The unit a user saves and opens: one Design plus its Style, View and Fabrication settings, serialised as `.knot` JSON.
_Avoid_: file, project, save

**Design**:
The user's editable description of a knot: a Source plus per-element overrides. It is what the editor modifies and what the Compact code encodes.
_Avoid_: pattern (reserved for Templates), drawing

**Source**:
The constructor and its parameters from which a Scaffold is derived — e.g. a Grid with its Breaks and Masks, a Polar lattice, or a Free graph.
_Avoid_: layout, lattice (use for the geometric arrangement only)

**Scaffold**:
The planar graph with a rotation system and an Edge state per edge that every algorithm operates on. One crossing lives at the midpoint of every edge in state Cross or Flip. Derived from the Source; never edited directly except in a Free graph Source.
_Avoid_: Tait graph (knot-theory name, use in docs only), skeleton (reserved for a View), mesh

**Knot**:
The topology derived from a Scaffold: its Strands, Crossings with over/under, Regions and Validity. Pure function of the Scaffold.
_Avoid_: link (knot-theory name), weave (use for the over/under pattern)

**Scene**:
The geometry derived from a Knot and a Style: centrelines, ribbons, under-gaps and marks as paths with roles and layers, in millimetres. Pure function of (Knot, Style, Purpose).
_Avoid_: drawing, render (verb only)

**Artifact**:
Bytes produced from a Scene for a Purpose and Profile — SVG, PNG, PDF, DXF, 3MF — together with its Validation report.
_Avoid_: export (verb only), output

### Scaffold and Knot

**Vertex / Edge**:
The elements of the Scaffold. An edge joins two vertices; vertices carry the cyclic order of their edges (the rotation system). Loops and parallel edges are allowed.

**Edge state**:
What happens at an edge's midpoint. One of **Cross** (normal crossing), **Flip** (crossing with over/under inverted), **Wall-along** (no crossing; strands run along the edge on either side — edge contraction), **Wall-across** (no crossing; strands turn back across the edge's line — edge deletion).
_Avoid_: wall/hole (Knotter), slashed/thickened (Mercat), type 1/type 2 (Kaplan & Cohen), primary/secondary breakline (Bain) — all map onto these two Wall states.

**Pivot**:
A crossing site on a grid Source: the midpoint of a cell edge, where a Break may be placed. In doubled coordinates a pivot has odd parity.
_Avoid_: crossing point, node, dot

**Break**:
The user-level operation on a grid Pivot: **None**, **Horizontal** or **Vertical**. The Grid constructor maps a Break to Wall-along or Wall-across according to the pivot's edge orientation.
_Avoid_: breakline, wall, barrier, cut (textile/stencil contexts)

**Dot**:
A construction point of the grid method: **primary dots** at cell corners, **secondary dots** at cell centres. Shown in the Construction sheet View; never part of the Scaffold.

**Mask**:
A set of grid cells switched off so that no strand enters them; produces L-shapes, frames and holes.
_Avoid_: block, region (reserved)

**Strand**:
One connected component of the Knot — a closed curve, or an open curve if it ends in Terminations. Has a stable identity within a Knot.
_Avoid_: thread, cord, band, rope, string, loop, component

**Pass**:
One traversal of a Strand through a Crossing; every Crossing has exactly two Passes, one **over** and one **under**.

**Crossing**:
The place where two Passes meet, at an edge midpoint. Carries which Pass is over.
_Avoid_: intersection, overlap

**Region**:
An area of the finished knot bounded by ribbons — the background between strands. Regions two-colour like a chequerboard.
_Avoid_: face (use only for Scaffold faces in algorithm text), zone, island (fabrication term)

**Validity**:
A reported property of a Knot: **Alternating** (every Strand alternates over/under), **Non-alternating** (at least one Flip or a hand edit breaks alternation), **Open** (at least one Strand has Terminations). Reported, never enforced; some Purposes require Alternating or closed Strands.
_Avoid_: correct/incorrect, legal/illegal

**Termination**:
A model object that ends a Strand legally at a point, a loop, a merge or a Zoomorph head. Terminations come in pairs an even number of Passes apart so that alternation survives.
_Avoid_: end cap, stub

**Zoomorph**:
A Termination drawn as an animal head, tail or limb with a neck port matched to ribbon width.

### Constructors and layout

**Grid**:
The rectangular Source: `cols × rows` cells (rows may be half-integer, giving a staggered edge) with primary and secondary dots, Breaks at Pivots, Masks, and an open or closed border. A plait is a Grid with no Breaks.
_Avoid_: panel (use for a filled rectangular area in art-historical text), board

**Plait**:
An unbroken weave — a Grid with no Breaks. Has `gcd(cols, rows)` Strands.

**Polar**:
A Source whose cells are arranged in rings and sectors (annulus, disc or rosette); rings may be half-integer.
_Avoid_: circular grid, radial

**Free graph**:
A Source that is a Scaffold edited directly: vertices placed by hand, edges drawn, states set.
_Avoid_: graph mode (UI term), custom

**Border**:
A strip of knotwork along a path — straight, around a rectangle or along an imported outline — made of repeated Units and Corner units, fitted to a length.
_Avoid_: frame (reserved for the stencil frame), band

**Unit**:
The repeating element of a Border or tiling; has a repeat length.
_Avoid_: tile (reserved for rendering tiles), motif, module

**Corner unit**:
The Unit that turns a Border through an angle while preserving the weave.

**Capsule**:
A reusable sub-Design with ports, placed, rotated, mirrored and snapped into another Design.
_Avoid_: component, symbol, group

**Symmetry**:
A mapping applied to Breaks or Scaffold edits (mirror, rotation, translation). A mirror of Breaks produces a knot that is the *turned-over* image, so the over/under pattern is not itself mirrored; the editor reports this and offers one **Global flip**.

**Template**:
A ready-made Design offered on the Templates page (plait, frame, cross, window, rings, trefoil, Solomon's knot, Allen's elementary knots, historical reconstructions).
_Avoid_: preset (reserved for Style, Material and Profile), pattern

### Rendering

**Centreline**:
The curve along the middle of a Strand; the Scene's primary geometry.
_Avoid_: path (generic), spine (zoomorph term), skeleton (View)

**Ribbon**:
A Strand drawn with Width; two edges offset from the Centreline.
_Avoid_: band, stroke, cord

**Width**:
Ribbon width, a quantity with a unit (mm, in, ratio of cell, stitches).

**Gap**:
The interruption of the under Ribbon at a Crossing, a quantity with a unit (mm, in, ratio of Width, stitches). In a stencil the Gap becomes the Bridge.
_Avoid_: separation, clearance, break

**Cusp**:
The shape of a Ribbon where a Strand turns back at a Wall: **Pointed**, **Round**, **Ogee** or **Polygonal**.
_Avoid_: corner (use for Border Corner units), return, arch

**Curve family**:
The rule that turns a Strand's crossing sequence into a Centreline: **Arc-line** (Bain), **Tangent Bézier** (Kaplan & Cohen), **Biarc** (circular arcs through the Tangent Bézier anchors), later Hobby and others.

**Style**:
Everything about appearance that is not topology: Curve family, Width, Gap, Cusp, outline mode, colours, palette, construction-line settings.
_Avoid_: theme (a named Style preset), skin

**View**:
A way of drawing a Scene: **Finished**, **Skeleton** (centrelines only), **Construction sheet** (dots, breaks and bands), **X-ray** (under passes visible), **Stencil preview**.
_Avoid_: mode (UI term), layer

**Ornament**:
A decoration drawn with the Scene that is no part of the Knot — it crosses nothing, so the Scaffold, Knot and Validity are unchanged. Part of the Style. The one kind so far is the **Ring**: a plain circular band around the drawing, fitted to it unless given a radius. A ring that interlaces with the knot is not an Ornament but a Strand of a (Free graph) Source.
_Avoid_: frame (reserved for the stencil frame), border (reserved), halo (the painted under-gap), circle/ring alone for the Polar Source's rings

### Fabrication

**Purpose**:
The declared intent of an export, which selects the pipeline: **Screen**, **Print**, **Transfer sheet**, **Cut stencil**, **Laser**, **Plotter**, **CNC**, **Solid** (3D), **Chart** (textile).
_Avoid_: target (reserved for Profile), mode, format (the file type)

**Profile**:
The conventions of a specific machine or program within a Purpose: layer names and colours, DXF flavour, path budgets, forbidden constructs, kerf handling — e.g. LightBurn, Glowforge, Cricut, Silhouette, Carbide Create.
_Avoid_: driver, target, exporter

**Material**:
A preset of physical limits for what is being cut or printed: thickness, minimum Bridge width, minimum feature, kerf, compatible cutters.
_Avoid_: stock, medium

**Bridge**:
In a Cut stencil, the material left where a Gap interrupts the under Ribbon; what holds Islands to the Frame. Must satisfy the Material's minimum width.
_Avoid_: tab (LightBurn hold-in tabs are different), web, tie

**Island**:
A piece of stencil material not connected to the Frame through uncut material; it would fall out. Computed on the cut geometry, not on the Knot.
_Avoid_: floating piece, orphan, region

**Frame**:
The closed boundary of material around a Cut stencil that everything else must connect to.
_Avoid_: border (reserved), margin (the distance to the frame)

**Pencil offset**:
The inset applied to Cut-stencil windows so that a pencil or marker tracing the edge draws the Ribbon at its intended Width.
_Avoid_: compensation, inset (the operation, not the quantity)

**Kerf**:
The width of material a cutter removes; compensated by offsetting closed cut contours by half the kerf.

**Registration mark**:
A mark cut or printed in the Frame, one repeat length apart, used to align successive placements of a Border stencil or tiled print.
_Avoid_: alignment mark, fiducial

**Tile (print)**:
One page of a Print tiled across several sheets, with overlap and crop marks.
_Avoid_: page (the physical sheet), sheet

**Validation report**:
The structured result of checking a Scene for a Purpose, Profile and Material: errors that block export, warnings, each with a location and offered fixes.
_Avoid_: lint, DFM check (industry term, docs only)

### Persistence

**Compact code**:
A short, URL-safe, lossy encoding of a Grid Design — size, Breaks and border, optionally Masks and Global flip; never Style — derived from the Document for sharing. Never canonical.
_Avoid_: letters format, share code, URL code

**Preset**:
A saved, named set of values for a Style, Material or Profile, shipped or user-defined, stored as a file.

**Pattern pack**:
A plain folder of Templates and Presets — and lesson flows, exercises and corpus entries with their messages — a user can share without tooling.
_Avoid_: library, bundle
