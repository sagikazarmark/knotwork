# Implementation notes: planar-graph ("Mercat method") Celtic knot generators — source reading

Status: COMPLETE. Research only — no code written; pseudocode only. Snippets ≤15 lines, quoted with file path. Inferences are marked "(inferred)".

Scope: half-edge traversal with wall states, per-edge over/under, cusp/turn-back geometry, Bézier construction, ribbon/gap rendering, degenerate cases (degree-1/2 vertices, loops, multi-edges, isolated vertices, disconnected graphs).

Tools read, in priority order: (1) Knotter (C++/Qt), (2) BorisTheBrave/celtic-knot (Python/Blender), (3) Mercat's entrelacs.net web editor (inline JS), (4) jamis/celtic_knot (Ruby), (5) ensconced/icovellavna-logic (TS) and dsschwarz/weave (JS), (6) CelticGraph — not found.

---

## 1. Knotter (Mattia Basaglia) — GitLab `mattbas/Knotter`, branch `master`, GPL-3.0-or-later

Files read: `src/graph/{edge.hpp, edge_type.hpp, edge_type.cpp, graph.hpp, graph.cpp, traversal_info.hpp, node.hpp, node.cpp, node_style.hpp, node_style.cpp, node_cusp_shape.hpp, node_cusp_shape.cpp, path_builder.cpp, path_item.cpp, point_math.hpp, edge_style.hpp, knot_border.hpp}`, `src/io/{image_exporter.cpp, xml_exporter.cpp}`, `src/scripting/cusp_scripted.cpp`, `src/scripting/wrappers/script_edge_style.hpp`, `data/plugins/{example_cusp/example_cusp.js, example_edge/example_edge.js, star_cusp/star_cusp.js, remove_duplicates/remove_duplicates.js}`.

### 1.1 Graph model

- `Node` (`src/graph/node.hpp`): `pos()`, `QList<Edge*> m_edges` in **insertion order** (never sorted), `Node_Style`. `add_edge` dedups by pointer only; `has_edge_to(n)`/`edge_to(n)` exist for the UI to avoid parallel edges (inferred).
- `Edge` (`src/graph/edge.hpp`): `v1`, `v2`, `Edge_Style`, and a 4-bit mask of "handles":

```cpp
// src/graph/edge.hpp
enum Handle { NO_HANDLE=0x00, TOP_LEFT=0x01, TOP_RIGHT=0x02, BOTTOM_LEFT=0x04, BOTTOM_RIGHT=0x08 };
...
Handle_Flags available_handles;
void reset()        { available_handles |= TOP_LEFT|TOP_RIGHT|BOTTOM_LEFT|BOTTOM_RIGHT; }
void mark_traversed(Handle h) { available_handles &=~ h; }
bool traversed(Handle h) const { return !(available_handles & h); }
/// Get node in the direction of the handle
Node* vertex_for(Handle handle) const
{ return ( handle == TOP_RIGHT || handle == BOTTOM_RIGHT ) ? v2 : v1; }
```

A **handle** is one of the four strand-ends at the edge's single crossing: `LEFT` = toward `v1`, `RIGHT` = toward `v2`; `TOP`/`BOTTOM` = the two sides of the edge line (TOP is the counter-clockwise/left side of the `v1→v2` direction; for a rightward edge on screen, TOP is up). The (edge, handle) pair is Knotter's half-edge-with-side: exactly 4|E| traversal states.

- Edge types (`src/graph/edge_type.hpp`): abstract `Edge_Type` with `traverse(edge, handle, path) -> next_handle` and `handle(edge, handle) -> QLineF(p1 = on-path point, p2 = Bézier control)`. Concrete: `Edge_Normal` ("regular"), `Edge_Inverted : Edge_Normal` ("inverted"), `Edge_Wall` ("wall"), `Edge_Hole` ("hole"). Scripted edge types mirror these two functions (`data/plugins/example_edge/example_edge.js`).

- Style parameters (`edge_style.hpp`, `node_style.hpp`; UI/script/XML names from `script_edge_style.hpp` and `xml_exporter.cpp`):

| UI/XML name | Field | Default | Meaning |
|---|---|---|---|
| Gap | `Edge_Style::crossing_distance` | 10 | total length of the under-strand gap at a crossing |
| Slide | `Edge_Style::edge_slide` | 0.5 | parameter t∈[0,1] along the edge where the crossing sits |
| Curve | `Edge_Style::handle_length` | 24 | Bézier handle length at crossing strand-ends |
| Angle | `Node_Style::cusp_angle` | 225° | draw a cusp if the strand turns more than this around the node |
| Distance | `Node_Style::cusp_distance` | 32 | node → cusp tip distance |
| Curve (cusp) | `Node_Style::handle_length` | 24 | handle length used inside cusp shapes |
| stroke width | `Graph::pen` | 5 | ribbon width; `RoundJoin`, `FlatCap`, miter limit 128 |

Per-node/per-edge overrides use an `enabled_style` bitmask that falls back to graph defaults (`default_to`).

### 1.2 Crossing geometry: `Edge_Normal::handle`

```cpp
// src/graph/edge_type.cpp
long double handle_angle = 0;
if ( handle == Edge::TOP_RIGHT )        handle_angle = pi()/4.0;
else if ( handle == Edge::TOP_LEFT )    handle_angle = pi()*3.0/4.0;
else if ( handle == Edge::BOTTOM_LEFT ) handle_angle = pi()*5.0/4.0;
else if ( handle == Edge::BOTTOM_RIGHT )handle_angle = pi()*7.0/4.0;
handle_angle += deg2rad(edge->to_line().angle());
QPointF p1 = edge->to_line().pointAt(style.edge_slide);
p1.setX(p1.x()+style.crossing_distance/2*qCos(handle_angle));
p1.setY(p1.y()-style.crossing_distance/2*qSin(handle_angle));
QPointF p2;
p2.setX(p1.x()+style.handle_length*qCos(handle_angle));
p2.setY(p1.y()-style.handle_length*qSin(handle_angle));
return QLineF(p1,p2);
```

(`QLineF::angle()` is counter-clockwise *as seen on screen*, hence the `-sin`.)

```
handle_point(edge, h):                       # h ∈ {TL,TR,BL,BR}
    C      = lerp(v1.pos, v2.pos, slide)     # crossing centre
    θ_edge = screen-CCW angle of v1→v2
    θ      = θ_edge + {TR:45°, TL:135°, BL:225°, BR:315°}[h]
    u      = unit vector at θ (screen-CCW)
    p1 = C + (gap/2) * u                     # where the strand actually starts/stops
    p2 = p1 + curve * u                      # Bézier control, same diagonal direction
    return (p1, p2)
```

Every strand crosses an edge at exactly 45°; the two strands at a crossing are perpendicular; all four strand-ends lie on a circle of radius `gap/2` about `C`. The handle direction is the tangent the strand has as it leaves the crossing, so the crossing segment and the node-joint curve are G1-continuous.

### 1.3 Per-edge over/under: `Edge_Normal::traverse` / `Edge_Inverted::traverse`

```cpp
// src/graph/edge_type.cpp (Edge_Normal)
Edge::Handle next = Edge::NO_HANDLE;
if ( hand == Edge::TOP_RIGHT )        next = Edge::BOTTOM_LEFT;
else if ( hand == Edge::BOTTOM_RIGHT )next = Edge::TOP_LEFT;
else if ( hand == Edge::BOTTOM_LEFT ) next = Edge::TOP_RIGHT;
else if ( hand == Edge::TOP_LEFT )    next = Edge::BOTTOM_RIGHT;
if ( hand == Edge::TOP_LEFT || next == Edge::TOP_LEFT )
    path.add_line(handle(edge,hand).p1(), handle(edge,next).p1());
return next ;
```

`Edge_Inverted::traverse` is identical except the condition is `hand == TOP_RIGHT || next == TOP_RIGHT`.

- Each handle maps to its diagonal opposite. Only the **TL–BR diagonal** gets a straight segment through `C`; the TR–BL strand gets nothing, so that strand's path is **geometrically interrupted** — it stops at `p1` on one side and resumes at `p1` on the other, leaving a gap of exactly `crossing_distance`.
- **Over/under is a purely local, per-edge rule.** The over strand is the unoriented diagonal at `θ_edge − 45°` (≡ `+135°`): for a rightward edge on screen, the "\" diagonal (upper-left ↔ lower-right). Swapping `v1`/`v2` rotates `θ_edge` by 180°, which maps TL↔BR and TR↔BL, so the *same geometric diagonal* stays over: the rule is orientation-independent and fixed by one global chirality. "Inverted" flips which diagonal is drawn.
- Alternation along a strand follows (inferred, consistent with the hand-side bookkeeping in §1.4): a strand crossing an edge from its travel-left to travel-right has direction `travel − 45°`; after rounding the next node it crosses the next edge from travel-right to travel-left (`travel + 45°`). Those are the two diagonals, so consecutive crossings alternate.

### 1.4 Node traversal with hand-side: `Graph::traverse(Edge*, Handle, Path_Builder&)`

```cpp
// src/graph/graph.cpp
ti.node = edge->vertex_for(handle);
ti.in.angle = QLineF ( ti.node->pos(), ti.in.edge->other(ti.node)->pos() ).angle();
// select handside (as viewed from the edge)
if ( ti.in.edge->vertex1() == ti.node ) {          // RH = TL,  LH = BL
    if ( handle == Edge::TOP_LEFT )         ti.handside = Traversal_Info::RIGHT;
    else if ( handle == Edge::BOTTOM_LEFT ) ti.handside = Traversal_Info::LEFT;
    else return Traversal_Info(); }
else if ( ti.in.edge->vertex2() == ti.node ) {     // RH = BR,  LH = TR
    if ( handle == Edge::BOTTOM_RIGHT )     ti.handside = Traversal_Info::RIGHT;
    else if ( handle == Edge::TOP_RIGHT )   ti.handside = Traversal_Info::LEFT;
    else return Traversal_Info(); }
```

`handside` = side of the in-edge the strand is on **relative to its travel direction into the node** (arriving at `v1`, i.e. travelling `v2→v1`, the TOP side is on your right).

```cpp
// src/graph/graph.cpp — next edge = smallest angular gap in the turning direction
ti.out.angle = ti.in.angle; ti.angle_delta = 360; ti.out.edge = ti.in.edge;
foreach(Edge* i, ti.node->edges() ) {
    if ( i != ti.in.edge ) {
        double angle_out = QLineF ( ti.node->pos(),i->other(ti.node)->pos() ).angle();
        double delta = ti.in.angle - angle_out;
        if ( delta < 0 ) delta += 360;
        if ( ti.handside == Traversal_Info::RIGHT ) delta = 360-delta;
        if ( delta < ti.angle_delta ) { ti.angle_delta = delta; ti.out.edge = i; ti.out.angle = angle_out; }
    }
}
```

```cpp
// src/graph/graph.cpp — outgoing handle, then the joint is drawn immediately
if ( ti.out.edge->vertex1() == ti.node )        // RH -> BL,  LH -> TL
    ti.out.handle = ti.handside == RIGHT ? Edge::BOTTOM_LEFT : Edge::TOP_LEFT;
else if ( ti.out.edge->vertex2() == ti.node )   // RH -> TR,  LH -> BR
    ti.out.handle = ti.handside == RIGHT ? Edge::TOP_RIGHT : Edge::BOTTOM_RIGHT;
ti.success = true;
ti.node->style().build(ti,path,m_default_node_style);
```

**Cyclic order:** no stored rotation system. Each visit recomputes `atan2`-style angles (`QLineF::angle`) of all incident edges and picks the minimum rotation in the turning sense: clockwise (`in − out`) for `LEFT`, counter-clockwise (`360 − (in − out)`) for `RIGHT`. O(deg) per visit; effectively `next_cw`/`next_ccw` of an implicit atan2 ordering.

**Hand-side semantics (verified by hand-tracing):** `RIGHT` ⇒ strand is on the right of the edges relative to travel ⇒ it swings counter-clockwise around the node (node on its left = a left turn) ⇒ exits on the right of the out-edge. A regular crossing then flips TOP↔BOTTOM, so hand-side alternates RIGHT, LEFT, … and turns alternate left, right, … — the Celtic property. A wall or hole does **not** flip the hand-side, so the orbit sense is preserved across walls (the same holds in jamis, §4).

**Degenerate cases (from code):**
- *Degree-1 node:* no other edge ⇒ `out.edge = in.edge`, `angle_delta = 360` ⇒ turn-back on the same edge (TL→BL or TR→BR) with a cusp (360 > 225). Trace of one isolated edge: `TL →cusp(v1)→ BL ··gap·· TR →cusp(v2)→ BR →over→ TL`: one closed strand, one crossing (a twisted loop). Works.
- *Degree-2 collinear:* `angle_delta = 180` ⇒ smooth cubic. *Degree-2 right angle:* outer strand 270 ⇒ cusp; inner 90 ⇒ smooth.
- *Isolated node:* never visited (only edges iterate); draws nothing.
- *Disconnected graph:* trivial — the outer loop restarts a new thread from any edge with an untraversed handle.
- *Parallel (multi-)edges:* equal `angle_out` ⇒ for `LEFT` `delta = 0` (strict `<` picks the first in list order); for `RIGHT` `delta = 360 − 0 = 360`, which fails `360 < 360`, so the parallel edge is **ignored** and the strand bounces back as if degree-1. Asymmetric/undefined (inferred: the UI prevents duplicates via `has_edge_to`; `remove_duplicates.js` merges coincident nodes and reconnects edges).
- *Self-loop (`v1 == v2`):* `other(n)` returns the same node ⇒ zero-length `QLineF` ⇒ `angle() == 0` for every loop; nothing special-cased. Undefined (inferred: not creatable from the UI).

### 1.5 Outer traversal loop: `Graph::traverse(Path_Builder&)`

```cpp
// src/graph/graph.cpp
while(!m_edges.empty()) {
    Edge* edge = m_edges.front();
    Edge::Handle handle = edge->not_traversed();      // TL, TR, BL, BR priority
    if ( handle == Edge::NO_HANDLE ) { traversed_edges.push_back(edge); m_edges.pop_front(); continue; }
    path.new_group();                                  // begin new knot thread
    while ( ! edge->traversed(handle) ) {
        edge->mark_traversed(handle);
        Traversal_Info ti = traverse(edge,handle,path); // node turn + cusp drawn here
        edge = ti.out.edge;
        edge->mark_traversed(ti.out.handle);
        handle = edge->style().edge_type->traverse(edge,ti.out.handle,path); // cross/bounce
    }
}
```

**Strand closing/dedup:** every (edge, handle) is consumed once. The inner loop stops when the handle returned by the crossing is already marked — necessarily the starting handle. Each handle belongs to exactly one strand (turn∘cross is a permutation of the 4|E| states), so no dedup pass. Order is deterministic (edge insertion order × TL,TR,BL,BR).

### 1.6 Wall states

`Edge_Wall::traverse`: `TR→TL`, `BR→BL`, `BL→BR`, `TL→TR` — stay on the **side**, swap **end**: the "wall-along" barrier (barrier coincides with the edge; strands run parallel to it).

```cpp
// src/graph/edge_type.cpp (Edge_Wall::handle)
if ( handle == Edge::TOP_RIGHT || handle == Edge::TOP_LEFT ) handle_angle = pi()/2.0;
else                                                          handle_angle = pi()*3.0/2.0;
handle_angle += edge_angle;
QPointF p1 = edge->to_line().pointAt(style.edge_slide);     // + gap/2 along the perpendicular
p1.setX(p1.x()+style.crossing_distance/2*qCos(handle_angle));
p1.setY(p1.y()-style.crossing_distance/2*qSin(handle_angle));
if ( handle == Edge::TOP_RIGHT || handle == Edge::BOTTOM_RIGHT ) handle_angle = 0;
else                                                            handle_angle = pi();
handle_angle += edge_angle;                                  // p2 = p1 + curve along the edge
```

Both TOP handles share `p1 = C + (gap/2)·n̂`; their controls point along the edge toward `v2` (RIGHT) / `v1` (LEFT). `Edge_Wall::traverse` emits a line only if the two `p1` differ (`!qFuzzyCompare`), so normally **no segment**: the two node-joint curves meet tangentially at the wall point, tangent parallel to the wall.

`Edge_Hole::traverse`: `TR→BR`, `BR→TR`, `BL→TL`, `TL→BL` — stay at the **end**, swap **side**: the "wall-across" barrier (perpendicular to the edge at `C`; strands cross the edge line but turn back toward their own node). `Edge_Hole::handle`: `p1 = C ± (gap/2)·ê` (toward `v2` for RIGHT, `v1` for LEFT), `p2 = p1 + curve·(±n̂)` (up for TOP, down for BOTTOM): the strand crosses the edge perpendicularly `gap/2` from `C` on its own node's side. No segment emitted.

| state | TL→ | TR→ | BL→ | BR→ | segment through C |
|---|---|---|---|---|---|
| regular | BR | BL | TR | TL | TL–BR only (over); TR–BL left as gap |
| inverted | BR | BL | TR | TL | TR–BL only (over) |
| wall (along) | TR | TL | BR | BL | none; ends coincide at `C ± gap/2·n̂` |
| hole (across) | BL | BR | TL | TR | none; ends coincide at `C ± gap/2·ê` |

### 1.7 Cusp geometry (`src/graph/node_cusp_shape.cpp`)

Common: `start = in_edge.type.handle(in_edge, in_handle)`, `finish = out_edge.type.handle(out_edge, out_handle)` (each a `(p1 on-path, p2 control)` line). Cusp iff `angle_delta > cusp_angle`.

```cpp
// cusp tip: on the bisector of the turn, cusp_distance from the node
QLineF bisect(0,0,1,1);
bisect.setP1(ti.node->pos());
int d = ( ti.handside == Traversal_Info::LEFT ) ? -1 : 1;
bisect.setAngle(ti.in.angle + d*ti.angle_delta/2);
bisect.setLength(def_dist);          // Node_Style::cusp_distance
return bisect.p2();
```

- **Round**: chord direction `ĉ = unit(finish.p1 − start.p1)` translated to the tip; `h1 = tip − curve·ĉ`, `h2 = tip + curve·ĉ`; emits `cubic(start.p1, start.p2, h1, tip)` and `cubic(finish.p1, finish.p2, h2, tip)`. Tip tangent ⟂ bisector ⇒ rounded nose.
- **Pointed**: `quad(start.p1, start.p2, tip)` and `quad(tip, finish.p2, finish.p1)` — the crossing handle is the control, so the arms meet at the tip with a corner.
- **Ogee**: chord points at 1/5 and 4/5; tip controls `tip + curve·unit(chord₁/₅ − tip)` and `tip + curve·unit(chord₄/₅ − tip)`; `cubic(start.p1, start.p2, c1, tip)`, `cubic(tip, c2, finish.p2, finish.p1)`. Tip tangents aim back at the chord ⇒ S-curve arms, sharp tip.
- **Polygonal**: lines `start.p1→start.p2→tip→finish.p2→finish.p1`.
- **No cusp** (`default_path`): `cubic(start.p1, start.p2, finish.p2, finish.p1)`; if `|start.p1 − finish.p1| < L_s + L_f` **and** the handle vectors would cross (projection of `finish.p1 + (start.p2 − finish.p2)` onto the chord falls beyond its end), both handle lengths are scaled by `dist/(L_s+L_f)` to prevent a loop.

```
joint(ti, style):
    (s1, s2) = handle_point(in_edge,  in_handle)
    (f1, f2) = handle_point(out_edge, out_handle)
    if ti.turn_angle > style.cusp_angle:
        dir = (ti.handside == RIGHT) ? +1 : -1
        tip = node + cusp_distance * unit(in_angle + dir * turn_angle/2)
        switch style.shape:
          Round:     c = unit(f1 - s1); emit cubic(s1,s2,tip - L*c,tip); emit cubic(f1,f2,tip + L*c,tip)
          Pointed:   emit quad(s1,s2,tip); emit quad(tip,f2,f1)
          Ogee:      a = lerp(s1,f1,0.2); b = lerp(s1,f1,0.8)
                     emit cubic(s1,s2, tip + L*unit(a-tip), tip); emit cubic(tip, tip + L*unit(b-tip), f2, f1)
          Polygonal: emit lines s1→s2→tip→f2→f1
    else:
        if |f1-s1| < |s2-s1| + |f2-f1| and handles_cross(s1,s2,f1,f2):
            k = |f1-s1| / (|s2-s1|+|f2-f1|);  s2 = s1 + k*(s2-s1);  f2 = f1 + k*(f2-f1)
        emit cubic(s1,s2,f2,f1)
```

**Plugin interface** (`src/scripting/cusp_scripted.cpp`): a QtScript cusp receives `input_edge`, `output_edge` (node→other lines), `start_handle`, `finish_handle`, `node_point`, `cusp_point` (pre-computed tip), `angle` (= `angle_delta`), `handle_length`, `cusp_angle`, `cusp_distance`, `direction` (−1 LEFT / +1 RIGHT) and `path.add_line/add_quad/add_cubic`. `star_cusp.js` rotates the node→tip line by `direction*angle/4`, `/8`, `*3/8` to draw a serrated cusp. Edge-type plugins (`example_edge.js`) implement `traverse(edge, handle, style)` and `handle_line(edge, handle, style)` with `style.slide`, `style.gap`, `style.curve`.

### 1.8 Path assembly (`Path_Builder`, `path_item`)

Segments (`Line`, `Quad_Curve`, `Cubic_Curve`) go into the current group (= strand). `add_line` greedily merges with any existing segment whose endpoint fuzzily matches (`adjacent`), reversing if needed (`merge` swaps `begin/end` and `control1/control2`) into a `Compound`. `build()` makes one `QPainterPath` per group: `moveTo(first.begin)` then each compound. Because under-strand ends are not joined across the crossing, a strand's path contains **several sub-paths** (`M…C…M…C…`), one per over-arc between consecutive under-passes. Closure is implicit in the geometry.

### 1.9 Rendering, borders, colours, SVG emission order

```cpp
// src/graph/graph.cpp (const_paint)
if ( m_paint_border ) {
    QPen bp = pen;
    for ( int i = m_borders.size()-1; i >= 0; i-- ) {
        bp.setBrush(QBrush(m_borders[i].color,b.style()));
        bp.setWidthF(pen.widthF()+border_width_cache[i]);    // cumulative 2*width_j
        painter->setPen(bp);
        foreach(const QPainterPath&pp, paths) painter->drawPath(pp);
    }
}
for ( int i = 0; i < paths.size(); ++i ) {
    if ( auto_color ) b.setColor(QColor::fromHsv(i*360/paths.size(),192,170));
    else              b.setColor(m_colors[i%m_colors.size()]);
    p.setBrush(b); painter->setPen(p); painter->drawPath(paths[i]);
}
```

- **Gap technique:** geometric. The under strand is physically interrupted by `crossing_distance`; no masks or overpainting. With `FlatCap`, the visible clearance between an under-strand end and the over-strand's outer edge is `gap/2 − w/2 − Σborder_widths` (2.5 px with defaults and no border). Users must keep `gap > w + 2Σborders` (inferred).
- **Multi-outline borders:** `Border_List` of `(color, width)`; `border_width_cache[i] = Σ_{j≤i} 2·width_j`. Borders are stroked **outermost first, for all strands**, then all strand fills. Borders use the same interrupted paths, so they stop at the gap too.
- **Per-strand colour:** `paths[i]` ↦ `m_colors[i % n]` or auto-HSV `hue = i·360/n`.
- **SVG export** (`src/io/image_exporter.cpp`): `QSvgGenerator` + `QPainter`; viewBox from `full_image_bounding_rect()` (stroker-based, includes miter spikes); optional background image, optional graph (edges+nodes), then `const_paint`. Emission order = `[bg] [graph] border_outermost(all strands) … border_innermost(all strands) strand_0 … strand_{n−1}`; each `drawPath` ⇒ one `<path fill="none" stroke=… stroke-width=… d="M…C…M…C…">` (Qt generator, inferred). Under-gaps need no SVG trickery: they are already holes in `d`.
- **Native XML** (`xml_exporter.cpp`): `<knot><style><colors><color alpha>#rrggbb</color>…</colors><borders><border width alpha>…</border></borders><cusp><shape/><angle/><distance/><curve/></cusp><crossing><gap/><slide/><curve/></crossing><stroke><width/><style/><join/></stroke></style><graph><nodes><node id x y>[<style>]</node></nodes><edges><edge type="regular|inverted|wall|hole" v1 v2>[<style>]</edge></edges></graph></knot>`.

---

## 2. BorisTheBrave/celtic-knot — `celtic-knot.py` (Blender add-on, MIT, © 2013 Adam Newgas)

Works on a **mesh** (bmesh): the mesh 1-skeleton is the Mercat graph; cyclic order comes from face topology, not angles. A bmesh *loop* = face corner = (face, edge, vert); `loop.link_loop_next/prev` walk around the face; `loop.link_loops` are the *radial* loops of the same edge on other faces (empty for a boundary edge).

### 2.1 Directed loop and the walk (verbatim core)

```python
# celtic-knot.py — DirectedLoop
@property
def next_face_loop(self):
    loop = self.loop; forward = self.forward
    while True:                          # Follow the face around, ignoring boundary edges
        loop = loop.link_loop_next if forward else loop.link_loop_prev
        if not is_boundary(loop): break
    return DirectedLoop(loop, forward)

@property
def next_edge_loop(self):
    loop = self.loop; forward = self.forward
    v = loop.vert.index
    loop = loop.link_loops[0] if forward else loop.link_loops[-1]
    forward = (loop.vert.index == v) == forward
    return DirectedLoop(loop, forward)
```

```python
# celtic-knot.py — visit_strands.make_loop (forward branch; backward is symmetric with entered/exited swapped)
if loops_exited[d.loop]: break
loops_exited[d.loop] = True
d = d.next_face_loop
assert loops_entered[d.loop] == False
loops_entered[d.loop] = True
prev_loop = d.loop
twist = twists[d.loop.edge.index]
if twist in (TWIST_CCW, TWIST_CW):
    d = d.next_edge_loop
builder.add_loop(prev_loop, d.loop, twist, d.forward)
```

```python
# celtic-knot.py — visit_strands driver
for face in bm.faces:
    for loop in face.loops:
        if is_boundary(loop): continue
        if not loops_exited[loop]:  make_loop(DirectedLoop(loop, True))
        if not loops_entered[loop]: make_loop(DirectedLoop(loop, False))
```

- **States:** each loop (half-edge on one face) × {`exited`, `entered`} = 2 per loop = 4 per interior edge — the same 4 handles as Knotter. `forward` = circulating the face clockwise. Crossing an edge (`next_edge_loop`) jumps to the radial loop on the adjacent face and, on a consistently oriented mesh, **flips `forward`** (the alternation of turn sense). Closure = the next state is already consumed. Dedup = none needed.
- **Edge states:** `TWIST_CW`/`TWIST_CCW` = cross; `STRAIGHT` = don't switch faces (strand keeps circulating the same face past the edge) ≡ Knotter **wall-along**; `IGNORE` (boundary) = the loop is skipped in `next_face_loop` ≡ wall-along without a control point at that edge (inferred). There is no "hole/wall-across" state.
- **Cyclic order:** user-defined via mesh faces; no atan2; non-manifold edges take `link_loops[0]`/`[-1]` arbitrarily.
- **Strand identity:** `strand_part(prev_loop, loop, forward) = (forward, frozenset{prev.index, loop.index})`; `StrandAnalysisBuilder` records strand indices, per-edge crossings, and computes **braids** = greedy colouring so crossing strands get different colours.

### 2.2 Over/under: `get_offset` (local)

```python
def get_offset(weave_up, weave_down, twist, forward):
    if twist is TWIST_CW:    return weave_down if forward else weave_up
    elif twist is TWIST_CCW: return weave_up if forward else weave_down
    elif twist is STRAIGHT:  return (weave_down + weave_up) / 2.0
```

Per-edge twist × the strand's `forward` flag in the face it enters ⇒ a 3D offset along the averaged face normal. Local rule; no walk parity. The two strands at an edge have opposite `forward` (inferred from the flip in `next_edge_loop`), so they get opposite offsets. "Celtic" weave = all `TWIST_CW` (with `twist_proportion` randomly turning some to `STRAIGHT`); "Twill" uses a voting heuristic after Akleman et al. 2011 (not Celtic; skipped).

### 2.3 Aligned Bézier handles

```python
# BezierBuilder.__init__ / add_loop
self.s = sin(crossing_angle) * crossing_strength
self.c = cos(crossing_angle) * crossing_strength
...
tangent = loop.link_loop_next.vert.co - loop.vert.co; tangent.normalize()
binormal = normal.cross(tangent).normalized()
if not forward: tangent *= -1
handle_left  = midpoint - self.s * binormal - self.c * tangent
handle_right = midpoint + self.s * binormal + self.c * tangent
```

One Bézier point per crossing at `edge_midpoint + offset·normal`; tangent direction = `cos α·(±edge_dir) + sin α·binormal` with `α = crossing_angle` (default π/4) and magnitude `crossing_strength`. Flipping `tangent` with `forward` mirrors the two strands about the binormal, so with α = 45° they cross perpendicularly. `handle_type == "AUTO"` instead lets Blender compute smooth handles. No cusps exist because meshes have no degree-1 vertices with faces; the spline is `use_cyclic_u = True`.

### 2.4 Ribbon output and gaps

`RibbonBuilder` builds quad strips: the quad `(v1, face_center1, v2, face_center2)` around each crossing is shrunk by `length`/`breadth` percentages (`get_sub_face` lerps) and offset along the normal; consecutive sub-faces are bridged. Over/under is purely 3D (height offset); no 2D gap technique. Colouring by strand or braid via materials.

---

## 3. Mercat's web editor — `http://www.entrelacs.net/entrelacs-edit.html` (inline, unminified JS, French comments; no licence header)

Fetched successfully; all logic is inline `<script>` in the HTML (~1,780 lines). No external JS.

### 3.1 Graph structure and rotation system

```js
// entrelacs-edit.html — data model comment (translated): Vertex {id,x,y,friction,order[]};
// `order` = incident darts in trigonometric order. A loop appears twice in `order`.
// Edge {id,v1,v2,stiffness,restLength,mid:{x,y},priority:'right'|'left'}; v1===v2 allowed; multi-edges allowed.
function dartStr(eid,end){ return eid+':'+end; }          // end ∈ {'a' (v1 side), 'b' (v2 side)}
function recomputeOrder(vId){
  const v = vertices[vId];
  v.order.sort((sA, sB) => {
    const a = parseDart(sA), b = parseDart(sB);
    return dartAngle(a.eid,a.end) - dartAngle(b.eid,b.end);
  });
}
```

- **Darts** `eid:a` / `eid:b` are stored per vertex in `order`, sorted by `dartAngle` = `atan2` of the **exact tangent** of the edge's circular arc at that vertex (edges are arcs through `(A, mid, B)`; collinear ⇒ segment). This makes **loops** (two darts with opposite tangents, `ang` and `ang+π`) and **multi-edges** (`initEdgeMid` offsets `mid` perpendicular by `±18·⌈(k+1)/2⌉` px so siblings get distinct tangents) sortable. Equal angles are not special-cased (stable-ish JS sort).
- The order is recomputed on edge creation and **periodically during relaxation** (`if (Math.random()<0.05) recomputeAllOrders()`), so the rotation system follows geometry; the saved JSON stores `order` explicitly ("ordre trigonométrique").
- Relaxation forces (`step(dt)`): spring `f = gStiff·k·(d − restLength)` along the edge; vertex–vertex repulsion `gRepel/d²`; angular spreading at each vertex for consecutive darts with `da < minAngle` (tangential push `(minAngle − da)·40`); midpoint repulsion `gCurveRepel/d²` from foreign vertices and other midpoints; straightness pull `(chord_mid − mid)·gCurvature`; explicit anti-crossing push `gUncross` on chord segments `(A,mid)`,`(mid,B)` of vertex-disjoint edges; Euler integration with damping `1/(1+friction)` (anchored = `Infinity`).

### 3.2 Strand tracing as two involutions

```js
// entrelacs-edit.html
function crossingPartnerSlot(s){ return {eid:s.eid, end:s.end==='a'?'b':'a', role:s.role}; }
function neighborDartAt(eid,end,dir){ // dir=+1 (next) or -1 (prev)
  const vId = end==='a' ? edges[eid].v1 : edges[eid].v2;
  const order = vertices[vId].order;
  const idx = order.indexOf(dartStr(eid,end));
  const n = order.length;
  return parseDart(order[(idx + dir + n) % n]);
}
function portionNeighborSlot(s){
  const d = s.role==='next' ? neighborDartAt(s.eid,s.end,+1) : neighborDartAt(s.eid,s.end,-1);
  return { eid:d.eid, end:d.end, role: s.role==='next' ? 'prev' : 'next' };
}
```

```js
// entrelacs-edit.html — traceStrands (core loop)
let cur = s0, useCrossing = true, guard = 0;
do {
  const nxt = useCrossing ? crossingPartnerSlot(cur) : portionNeighborSlot(cur);
  if (!useCrossing) portions.push({ hingeV: hingeVertexOf(cur), from: cur, to: nxt });
  visited.add(slotKey(cur));
  cur = nxt; useCrossing = !useCrossing;
} while (!(cur.eid===s0.eid && cur.end===s0.end && cur.role===s0.role) && guard < 20000);
```

- **Slots** `(eid, end∈{a,b}, role∈{prev,next})` = 4 per edge = Knotter's handles. `role` = which rotational neighbour the strand heads for at the hinge vertex; it is the side of the edge (role `prev` at end `a` is the screen-upper-left corner for a rightward edge; `prev` at `b` is lower-right — so role ≡ a diagonal).
- `crossingPartnerSlot` keeps `role`, swaps `end` ("`(p,v)-(v,v')` continues as `(p',v')-(v,v')`" — Mercat's rule). `portionNeighborSlot` walks to the rotational neighbour and flips `role` (from the neighbour's viewpoint we are its `prev`). Both are involutions; strands = orbits of their alternating composition — "standard decomposition of a combinatorial map". Dedup: `visited` set. Loops handled naturally via the two darts; crossings on loops are skipped only at render time (`if (e.v1===e.v2) continue; // simplifié`).
- No wall states at all; only crossings (with per-edge flip).

### 3.3 Over/under (local, flippable)

```js
function isUnder(eid, role){
  const topRole = edges[eid].priority==='right' ? 'prev' : 'next';
  return role !== topRole;
}
```

Default `priority:'right'` ⇒ the `prev` diagonal is over — the same "\" diagonal as Knotter for a rightward edge. Right-click flips `priority` per edge. The UI hint calls this « priorité à droite » ↔ « à gauche ».

### 3.4 Tangents 30°–60° and the single-cubic portion

```js
function thetaFuncDeg(deg){
  if (deg<=60) return 60;
  if (deg<=90) return 60 + (deg-60)*(45-60)/(90-60);
  if (deg<=120) return 45 + (deg-90)*(30-45)/(120-90);
  if (deg<=180) return 30 + (deg-120)*(45-30)/(180-120);
  return 45;
}
function defaultThetaDeg(eid, role){
  const dir = role==='next' ? 1 : -1;
  const dA = cornerAngleDeg(eid,'a',dir), dB = cornerAngleDeg(eid,'b',dir);
  return (thetaFuncDeg(dA)+thetaFuncDeg(dB))/2;
}
```

```js
// getCrossState / departureDir / portionBezier
crossState[key] = { angle: edgeMidTangentAngle(eid) + sign*thetaRad, lenA: 34, lenB: 34 }; // sign=+1 prev, −1 next
function departureDir(eid, end, role){ const cs = getCrossState(eid, role); return end==='b' ? cs.angle : cs.angle+Math.PI; }
const C0 = { x:P0.x+Math.cos(dir0)*len0, y:P0.y+Math.sin(dir0)*len0 };
const C1 = { x:P1.x+Math.cos(dir1)*len1, y:P1.y+Math.sin(dir1)*len1 };
```

- One tangent **line** per (edge, role), shared by the two portions meeting there (G1 at the crossing). Its angle = local edge tangent at `mid` (arc-aware) ± θ, where θ is the mean over both ends of `f(corner angle)`: narrow corners (≤60°) ⇒ 60° (steeper, strand dives into the wedge), ~120° ⇒ 30°, straight ⇒ 45°. Handle lengths `lenA/lenB` default 34 px, user-draggable.
- A **portion** (crossing → crossing around one hinge vertex) is **one cubic** `P0 = e1.mid, C0, C1, P1 = e2.mid`. No cusps: a degree-1 vertex yields a portion with `P0 == P1` and two controls (a teardrop loop of size ~len) (inferred from `portionBezier` with `e1 == e2`).

### 3.5 Rendering, SVG, invariants

```js
// draw(): depth is "a pure painting effect": every strand is drawn whole, then at each crossing a
// small piece of the REAL over-strand curve is repainted on top — "never an imposed segment, never a hole".
const K = 4; // samples taken each side (of 16 per portion)
...
for (const id in edges){ ... const overPath = localPathAt(id, overRole);
  strokePts(overPath, overColor, width); strokePts(overPath, 'rgba(255,255,255,0.18)', Math.max(1,width*0.22)); }
```

- **Gap technique:** none physically — occlusion only. Pass 1: every strand full-width in its palette colour, then a translucent white highlight (22% width). Pass 2: per crossing, the over strand's local piece (last/first `K/N = 4/16` of the two adjacent portions) repainted (colour + highlight). With no border and same-colour strands, depth is conveyed only by the highlight stroke (inferred limitation).
- **SVG** (`exportSVG`): `<g fill="none" stroke-linecap="round" stroke-linejoin="round">`; per strand one closed path `M P0 C C0 C1 P1 C … Z` (×2: colour, highlight); then per crossing an overlay path built by **exact De Casteljau splits** (`splitCubic(…, 1−tFrac).right` + `splitCubic(…, tFrac).left`, `tFrac = 4/16`) (×2). Element order does the stacking. viewBox = vertex bbox + 60 margin.
- **Invariants** on the signed graph: `crossingSign` = sign of cross product of over- and under-strand departure directions (screen coords); writhe; pairwise linking numbers (half-sum of signs between different strands); Seifert circles by re-pairing slots at crossings (`seifertPartnerSlot`) and genus; Kauffman bracket by brute-force state sum over 2ⁿ smoothings (`kauffmanPartnerSlot` chooses end- or side-pairing per crossing; `n ≤ 20`); Jones via `(−1)^w A^{−3w}⟨D⟩`, `A^{−4}→t`. **PD code** (`pdCode`): arcs numbered per portion; per crossing the 4 slots `[(prev,b),(next,a),(prev,a),(next,b)]` rotated to start at the incoming under-arc; `exportSage` emits `Link(pd_code)` script. Save file = `entrelacs-graphe-planaire-v1` JSON with `order`, `mid`, `priority`, `crossState`.

---

## 4. jamis/celtic_knot (Ruby, public domain) — `lib/celtic_knot/{knot.rb, edge.rb, node.rb, thread.rb, knot_shape.rb, graph.rb, direction.rb}`

### 4.1 Model

Text format: `name: x y` nodes; edge chains `a , b = c - d` with `,` = `NormalEdge` (crossing), `=` = `ImperviousEdge` (wall), `-` = `IgnoredEdge`. `Node#add_edge` re-sorts: `sort_edges!` sorts by `first.angle_to(e)` (angle from the first edge, CCW) only when `edges.length > 2`; `nearest_edge_to(edge, dir)` = index ±1 with wrap — a **stored rotation system**, atan2-equivalent. Parallel edges have equal angles (unstable); loops unhandled (inferred).

### 4.2 Thread walk (state = node, edge, orbit direction)

```ruby
# lib/celtic_knot/knot.rb — follow_thread_from (abridged)
far = edge.other(node)
vector = edge.vector(far - node, direction)              # 45° for Normal, parallel for wall, ⟂ for ignored
break if thread.closes?(midpoint, vector)
far_edge = far.nearest_edge_to(edge, direction)         # rotation-system lookup
far_midpoint = far_edge.virtual_midpoint(far, direction, :enter)
arc = (far_edge == edge) ? 1.0 : edge.difference(far_edge, direction); arc = 1.0 if arc == 0.0
...
edge.mark(node, direction)
edge, midpoint = far_edge, far_midpoint
if edge.ignore? then node = edge.other(far)              # pass through, keep orbiting `far`
else node = far; direction = direction.opposite if edge.normal? end
```

- **States:** `@marked[[node, direction]]` per edge: 4 per edge. `NormalEdge#mark` marks `(node,dir)` and `(far,dir)`; `ImperviousEdge` marks `(far, dir.opposite)`; `IgnoredEdge` marks both directions at `node`. `finished?` when 2 passes.
- **Wall semantics:** crossing a Normal edge flips the orbit direction; a wall keeps it (strand runs to the other end on the same side: `vector = parallel`, `virtual_midpoint` offset `length/4` perpendicular on the orbit side — "FIXME: don't hard-code the cable width"); an Ignored edge is passed straight through (waypoints at 0.25/0.75 of its length, tangent perpendicular) and the strand keeps orbiting the same node ≡ Knotter **hole**. So jamis's three states map exactly to Knotter's regular/wall/hole.
- **Closure:** `thread.closes?(point, vector)` — back at the head's `(at, unit vector)`.
- **Degenerates:** degree-1 ⇒ `far_edge == edge`, `arc = 1.0` ⇒ obtuse branch (below). Isolated node ⇒ `new_singularity(node)` is called but **not defined** ("FIXME: implement this case") ⇒ raises (inferred).

### 4.3 Cusp ("obtuse" split) and tangents

```ruby
OBTUSE_THRESHOLD = 0.583 # 58.3% of 360 degrees == 210 degrees
...
nadir = midpoint + ((far_midpoint - midpoint) / 2)
horizon_vector = far - nadir
apex = nadir + horizon_vector * 1.5
apex_direction = horizon_vector.rotate_cw.normalize
apex_direction = apex_direction.inverse if apex_direction.dot(vector) < 0
```

Turn > 210° ⇒ insert an apex connection at `nadir + 1.5·(node − nadir)` (0.5× beyond the node), tangent ⟂ to the bisector; both halves get `arc/2`. Hermite tangents (`define_thread`/`best_vector_for`): direction = `unit(next.at − prev.at)` (central difference), falling back to one-sided or to the 45° `vector` when an adjacent arc ≥ 0.5; magnitude `weight = π·arc·distance`, `distance = |node−mid_in| + |node−mid_out|` (circle-arc-length heuristic). So the crossing angle is **not** fixed at 45° in jamis — it is smoothed from neighbours.

### 4.4 Over/under (walk/propagation) and gap by clipping

```ruby
# compute_overlaps_for(start, offset=1)
if c[:intersection]
  if c[:offset] then offset = c[:offset] else c[:offset] = offset end
  offset = -offset
  crosses = overlaps[c[:at]]
  other = crosses[0][:thread] == start[:thread] ? crosses[1] : crosses[0]
  compute_overlaps_for(other, offset) unless other[:offset]
end
```

Offsets ±1 alternate along a thread and propagate by DFS to the other thread at each shared crossing point — a **global walk-based** assignment (no geometric rule). `KnotShape`: each Hermite segment is sampled (t step 0.05) and inflated to left/right polylines at `±width/2`; `cull_interior_overlaps!` removes inner-offset self-intersections at tight bends; `subtract_intersections` builds the **upper** strand's outline at `width/2 + separation` over `[prev t=0.5 … t=0.5]` and trims the lower strand's left/right polylines where they intersect it, splicing in the boundary points. Polygons start at each under-crossing (`offset < 0`) and run to the next — one polygon per over-arc. Gap = `separation`, shaped exactly by the over strand's offset curve.

---

## 5. ensconced/icovellavna-logic (TypeScript, ISC-style licence © 2019 Joe Barnett) and dsschwarz/weave (JS, no licence file)

### 5.1 icovellavna-logic — `src/core/{strand.ts, line.ts, contour/contour.ts, offset-sketch.ts, knot.ts, pointed-return.ts, config.ts}`

```ts
// strand.ts — nextLine(): atan2 sort at the target node, pick ±1 by direction
const orderedLinesOut = roundabout.slice().sort(compareByAngle);   // angleOutFrom = atan2
const inIndex = orderedLinesOut.indexOf(strandState.currentLine);
if (strandState.direction === "R") { return orderedLinesOut[inIndex - 1] || orderedLinesOut[orderedLinesOut.length - 1]; }
else { orderedLinesOut.push(orderedLinesOut[0]); return orderedLinesOut[inIndex + 1]; }
```

- State = `(currentLine, direction∈{L,R}, targetNode)`; per line `{crossedLeft, crossedRight}` (2 per line — the strand element is the crossing point, so 2 passes per edge suffice; the node side is implied by `targetNode`). Each step: `nextLine()`, `direction = opposite`, `targetNode = other end`. End when the next (line, opposite direction) is already crossed. Degree-1: sort list has one element ⇒ `orderedLinesOut[inIndex−1]` undefined ⇒ falls back to the last = same line (turn-back). No wall states. Angle ties unhandled.
- **Pointed return:** `pointedReturn()` iff the smaller angle between `angleOutCP(current)` and `angleOutCP(next)` exceeds 1.6 rad (≈92°), where `angleOutCP` = edge vector rotated ±π/4 by direction (a fixed 45° crossing bearing). Apex = chord midpoint + perpendicular of the full chord (length = chord), side by direction.
- **Béziers:** one cubic per element (crossing → next crossing/apex); control points solved **globally per strand** by a linear system `Ax = B` (LU, cached per topology; WASM) imposing **C2 continuity at crossing points** and a constant tangent angle (`POINTED_RETURN_THETA`) at pointed returns (`contour.ts` header comment). A smoothing pass rather than per-crossing 45° handles.
- **Over/under:** local — `offset-sketch.ts`: `if (strandElement.direction === "R" || strandElement.pr === "L")` the outbound Bézier is tagged `over*` at this point and `under*` at the next. Direction alternates L/R each crossing and the two strands at a line have opposite directions, so this is Knotter's "one diagonal is over".
- **Gap:** offset polylines at `±(strokeWidth + borderWidth)/2 = 5` (`config.ts`); `trimUnders` cuts the under strand's offset polylines where they hit the over strand's left/right offset polylines (`collectionIntersect`) ⇒ gap = border width; `PointedReturn.fixInnerOffsets` clips the inner offsets at their self-intersection and mirrors a sharp outer tip.

### 5.2 dsschwarz/weave — `main.js`, `line.js`

```js
// main.js — 4 quadrants per edge; `internal` partner by type, `external` by rotation lookup
case "cross":    e.q1.internal={edge:e,quad:"q3"}; e.q3.internal={edge:e,quad:"q1"}; e.q2.internal={edge:e,quad:"q4"}; e.q4.internal={edge:e,quad:"q2"}; break;
case "parallel": e.q1.internal={edge:e,quad:"q4"}; e.q4.internal={edge:e,quad:"q1"}; e.q2.internal={edge:e,quad:"q3"}; e.q3.internal={edge:e,quad:"q2"}; break;
case "wall":     e.q1.internal={edge:e,quad:"q2"}; e.q2.internal={edge:e,quad:"q1"}; e.q3.internal={edge:e,quad:"q4"}; e.q4.internal={edge:e,quad:"q3"}; break;
```

- Quads `q1..q4` = handles at `os = 30` px from the edge centre: `q1`,`q4` at the `end` node, `q2`,`q3` at `start`. The rotation matrices are applied in screen y-down coordinates (the `// 135`/`// 225` comments on `q2`/`q3` are swapped relative to the actual matrices), giving on screen for a rightward edge: `q1` lower-right, `q4` upper-right, `q2` lower-left, `q3` upper-left. **Naming caveat:** dsschwarz's `"parallel"` (same end, swap side) is Knotter's **hole**, and `"wall"` (same side, swap end) is Knotter's **wall**.
- `makeConnection`: `Utilities.getClosest(edge, basepoint, clockwise)` finds the next edge CW/CCW around the base node using a **cross-product/dot comparator** (`closerCCW`), not atan2; `inSeries` (attached by the opposite end) decides the target quad. Degree-1 ⇒ returns itself ⇒ `q1↔q4` (turn-back). Each quad's external link is set once (`"Already connected"` guard).
- **Béziers:** external arcs are cubics whose controls are the **reflection of the internal partner quad through the quad point** (`control1 = 2·begin − coord(internal)`), i.e. tangent along the crossing diagonal with length `2·os = 60` px; internal links are straight lines.
- **Gap/over-under:** paint-order only — each piece stroked dark 20 px then white 14 px; for `cross`, the `q2–q4` diagonal is drawn before `q1–q3`, so `q1–q3` ("\" on screen) is over. Local rule; fragile where later strokes overlap.

---

## 6. CelticGraph

GitHub repository searches `q=celticgraph`, `q=celtic+knot+vanted`, `q=celtic+graph+drawing+knot` returned 0 results. No source code found; the threaded-circuit partition and cross-tangent construction could not be extracted.

---

## 7. Answers with evidence

### (a) Cyclic order computation

| Tool | Method | Equal angles | Loops | Multi-edges |
|---|---|---|---|---|
| Knotter | on-the-fly `QLineF::angle` (atan2) min rotation per visit; no stored order | strict `<`: LEFT picks first-in-list, RIGHT ignores the tie (bounces back) | zero-length line ⇒ angle 0; undefined | as equal angles; asymmetric |
| Boris | mesh face loops (user topology) | n/a | n/a (mesh) | non-manifold radial pick `[0]/[-1]` |
| Mercat | stored `order` of darts sorted by exact arc-tangent atan2; resorted on edit and 5%/frame during relaxation | JS sort, unspecified | two darts with opposite tangents; crossing render skipped | `mid` offset ±18·⌈(k+1)/2⌉ gives distinct tangents |
| jamis | stored, sorted by angle from the first edge when deg>2; index ±1 | unstable | unhandled | equal angles |
| icovellavna | atan2 sort at each step; R⇒idx−1, L⇒idx+1 | unspecified | unhandled | unhandled |
| dsschwarz | cross/dot comparator CW/CCW | first wins | removed by UI | removed by UI (`edgeExists`) |

### (b) Consolidated `next_half_edge` — see §8.3.

### (c) Over/under rule

- **Local:** Knotter (TL–BR diagonal over; `inverted` flips), Boris (`twist × forward`), Mercat (`role == prev` over; per-edge `priority` flip), icovellavna (`direction == "R"` out of a crossing is over), dsschwarz (`q1–q3` painted last).
- **Walk/propagation:** jamis (alternating `offset = ±1` along each thread, DFS across threads at shared crossing points).
- Three independent tools (Knotter, Mercat, dsschwarz) pick the same default chirality: for a rightward edge in screen coordinates the "\" strand (upper-left → lower-right) is over.

### (d) Bézier handle direction/length and smoothing

- Knotter: direction = ±45° diagonal (regular), along-edge (wall), ⟂ (hole); length `curve` (24); node joint = cubic between the two handle lines; handle shrink `dist/(L_s+L_f)` if they cross; no global pass.
- Boris: `±(cos α·t̂ + sin α·b̂)·strength` with α default 45°, or Blender AUTO.
- Mercat: angle = local edge tangent ± θ, θ = mean of piecewise-linear `f(corner)` ∈ [30°,60°]; length 34; one cubic per portion; no global pass; tangents user-editable.
- jamis: Hermite; direction = central difference of neighbouring points (fallback 45°); magnitude `π·arc·distance`.
- icovellavna: global per-strand C2 solve (LU), fixed angle at pointed returns.
- dsschwarz: control = quad reflected through its internal partner (diagonal, 60 px).

### (e) Knotter cusp geometry — §1.7 (threshold `angle_delta > 225°`, tip at `cusp_distance` along the bisector `in_angle + dir·angle_delta/2`; Round/Pointed/Ogee/Polygonal formulas).

### (f) Gap technique and SVG structure

| Tool | Technique | SVG/output structure |
|---|---|---|
| Knotter | geometric: under strand interrupted by `gap` | `[borders outermost→innermost, all strands] [strand fills]`; one `<path>` per strand with multiple `M` sub-paths |
| Mercat | occlusion overlay of exact over-piece (`tFrac = 4/16`) | per strand `M…C…Z` ×2 (colour, highlight), then per crossing overlay ×2 |
| jamis | polygon clipping of the lower strand by the upper's offset outline (`separation`) | polygons per over-arc |
| icovellavna | offset polylines; under trimmed at intersection with over outline | polylines (WebGL/canvas) |
| dsschwarz | paint order (dark 20 px then white 14 px; over drawn last) | canvas only |
| Boris | 3D normal offset (`weave_up/down`) | Blender curve/mesh |

---

## 8. Reusable pseudocode (language-neutral; synthesised from the above)

### 8.1 Half-edge structure

```
Vertex { pos; darts: ordered list of Dart }        # rotation order, CCW in a y-up frame
Edge   { v[2]; kind ∈ {CROSS, CROSS_INVERTED, WALL_ALONG, WALL_ACROSS}; slide=0.5; gap; curve }
Dart   = (edge e, end k ∈ {0,1})                    # the end of e at vertex e.v[k]
Slot   = (edge e, end k, side s ∈ {TOP, BOTTOM})    # 4 per edge; TOP = left of e.v[0]→e.v[1]
helpers:
  other_end(k) = 1 - k;  other_side(s)
  vertex(slot) = e.v[k]
  handside(slot) = RIGHT if (k==0 and s==TOP) or (k==1 and s==BOTTOM) else LEFT
      # side of the strand relative to travel INTO vertex(slot)
```

### 8.2 Rotation order

```
build_rotation(v):
    for each dart d=(e,k) with e.v[k]==v:
        θ(d) = atan2 of the outgoing tangent of e at v            # arc tangent if edges are curved
        for a self-loop create both darts (e,0),(e,1); θ differs by π
        for parallel edges perturb the midpoint so tangents differ (Mercat) or reject (UI)
    v.darts = sort by θ; ties: keep insertion order and warn (undefined geometry)
next_ccw(d) = v.darts[(i+1) mod n];  next_cw(d) = v.darts[(i-1+n) mod n]
    # degree 1 ⇒ both return d itself (turn-back)
```

### 8.3 Traversal with wall states (Knotter semantics)

```
turn(slot):                                   # from a slot heading INTO vertex v, round v to the next edge
    v = vertex(slot); d_in = (e,k)
    hs = handside(slot)
    d_out = (hs == RIGHT) ? next_ccw(d_in) : next_cw(d_in)      # RIGHT ⇒ swing CCW (left turn)
    turn_angle = ccw/cw angle from d_in to d_out (360 if d_out == d_in)
    (e', k') = d_out
    s' = (k'==0) ? (hs==RIGHT ? BOTTOM : TOP) : (hs==RIGHT ? TOP : BOTTOM)
    emit joint(slot, (e',k',s'), turn_angle, hs)              # §1.7
    return (e', k', s')                                       # slot heading AWAY from v, before e' crossing

cross(slot):                                  # from a slot arriving at e's crossing from end k, side s
    (e,k,s) = slot
    switch e.kind:
      CROSS, CROSS_INVERTED:  out = (e, other_end(k), other_side(s))
            over = ((k==0 and s==TOP) or (k==1 and s==BOTTOM))     # TL–BR diagonal
            if e.kind == CROSS_INVERTED: over = not over
            if over: emit line(p1(slot), p1(out))                  # straight through C
            else:    leave the path interrupted (gap = e.gap)
      WALL_ALONG:  out = (e, other_end(k), s);  no segment; p1(slot)==p1(out)== C + (gap/2)·n̂_s
      WALL_ACROSS: out = (e, k, other_side(s)); no segment; p1(slot)==p1(out)== C ± (gap/2)·ê_k
    return out                                # slot heading INTO vertex e.v[out.k]

next_half_edge(h) = cross(turn(h))            # one full step; a permutation of the 4|E| slots

all_strands():
    visited = ∅; strands = []
    for each edge e in insertion order, for each slot h0 of e in (0,TOP),(1,TOP),(0,BOTTOM),(1,BOTTOM):
        if h0 ∈ visited: continue
        path = new strand; h = h0
        repeat: visited += h; h = next_half_edge(h) until h == h0
        strands.append(path)
    return strands        # each slot in exactly one strand; disconnected components fall out naturally
```

Mercat's equivalent: two involutions `crossing(slot)` (swap end, keep role) and `portion(slot)` (rotational neighbour, flip role); strands = orbits of `crossing∘portion`.

### 8.4 Local over/under

```
is_over(e, k, s):                 # evaluated per edge, no walk state
    base = (k==0 and s==TOP) or (k==1 and s==BOTTOM)      # "\" diagonal for a rightward edge on screen
    return base xor e.inverted
# Alternation along any strand on a planar graph is automatic (turn sense alternates at crossings,
# is preserved at walls); flipping `inverted` on one edge breaks alternation locally by design.
```

### 8.5 Bézier build

```
p1(slot), p2(slot):                                # §1.2 / §1.6
    C = lerp(e.v[0], e.v[1], e.slide)
    CROSS: u = rotate(ê, {(0,TOP):135°, (1,TOP):45°, (0,BOTTOM):225°, (1,BOTTOM):315°}[k,s])  # CCW, y-up
           p1 = C + (gap/2)·u; p2 = p1 + curve·u
    WALL_ALONG:  p1 = C + (gap/2)·(s==TOP ? n̂ : −n̂);  p2 = p1 + curve·(k==1 ? ê : −ê)
    WALL_ACROSS: p1 = C + (gap/2)·(k==1 ? ê : −ê);    p2 = p1 + curve·(s==TOP ? n̂ : −n̂)
optional (Mercat): replace the fixed 45° by θ = mean(f(corner_a), f(corner_b)), f ∈ [30°,60°]
joint(in, out, turn_angle, hs): as §1.7 (cubic s1,s2,f2,f1 with overlap shrink; cusp if turn_angle > cusp_angle)
optional smoothing: jamis central-difference tangents, or icovellavna per-strand C2 solve
```

### 8.6 Cusp build (Knotter)

```
tip = v + cusp_distance · unit(θ_in + dir·turn_angle/2), dir = (hs==RIGHT ? +1 : −1)
Round:     c = unit(f1−s1); cubic(s1,s2,tip−L·c,tip); cubic(f1,f2,tip+L·c,tip)
Pointed:   quad(s1,s2,tip); quad(tip,f2,f1)
Ogee:      a=lerp(s1,f1,.2); b=lerp(s1,f1,.8); cubic(s1,s2,tip+L·unit(a−tip),tip); cubic(tip,tip+L·unit(b−tip),f2,f1)
Polygonal: s1→s2→tip→f2→f1
Alternatives: jamis apex at 0.5·|v−nadir| beyond v with ⟂ tangent (threshold 210°);
              icovellavna apex = chord mid + ⟂chord (threshold ≈92°); Mercat none (teardrop cubic).
```

### 8.7 SVG emission order

```
Option A — geometric gap (Knotter; robust, background shows through):
    ensure gap ≥ w + 2·Σborder_i (+ clearance)
    for border i from outermost to innermost: for each strand: <path d=strand_i stroke=border_color_i width=w+2·Σ_{j≤i}b_j fill=none>
    for each strand s: <path d=strand_s stroke=color_s width=w fill=none>        # d contains M…C… per over-arc
Option B — overlay (Mercat; continuous strands, occlusion only):
    for each strand: closed <path d="M…C…Z"> (border, fill)
    for each crossing: exact De Casteljau pieces of the over strand (split at t=k each side) (border, fill)
    (add a wider background-coloured stroke under the over-piece to fake a gap — not done by Mercat, inferred)
Option C — clipped outlines (jamis/icovellavna): emit filled polygons per over-arc with ends cut by the over strand's offset curve + separation.
```

---

## 9. Licences of code read

- Knotter — GPL-3.0-or-later (headers: "Copyright (C) 2012-2020 Mattia Basaglia … GNU General Public License … version 3 … or any later version"). Pseudocode derived here is fine; copying code into a non-GPL project is not.
- BorisTheBrave/celtic-knot — MIT (© 2013 Adam Newgas; licence text at the top of `celtic-knot.py`).
- Mercat web editor (`entrelacs-edit.html`) — no licence header in the file; site-wide licence not verified. Treat as all-rights-reserved; only the algorithmic ideas (Mercat's published method) reused.
- jamis/celtic_knot — public domain ("The author hereby places this library into the public domain", README.rdoc).
- ensconced/icovellavna-logic — ISC-style permissive licence (LICENSE.txt, © 2019 Joe Barnett).
- dsschwarz/weave — no licence file; README has no licence statement. All rights reserved by default.
- CelticGraph — no source found.
