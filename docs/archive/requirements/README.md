# Requirements workspace

Input-gathering for the Knot project specification (2026-10-24). Read in this order:

| File | Purpose |
|---|---|
| [`overview.md`](./overview.md) | One-page vision, audience, scope, principles, fixed constraints |
| [`brief.md`](./brief.md) | **The requirements brief**: principles, users, 21 use cases with acceptance criteria, ~90 functional requirements with MoSCoW priority and provenance, technical and non-functional requirements, 16 decisions with proposed answers, milestone sketch, risks |
| [`features.md`](./features.md) | Full "dream big" feature list, sections A–I (v0.1) plus J (persona additions), with stable IDs referenced by the brief |
| [`personas.md`](./personas.md) | Nine personas: profiles, consensus, conflicts and resolutions, must-have vote counts per feature, added features, questions back to the team |
| [`personas/*.md`](./personas/) | Full interview transcripts (10 sections each, with web-verified domain facts) |
| [`research-rust-dioxus-stack.md`](./research-rust-dioxus-stack.md) | Verified crate/version landscape and recommended stack: Dioxus 0.7, kurbo, i_overlay, cavalier_contours, resvg, krilla, dxf, threemf, serde/schemars, rfd/web-sys shims, workspace layout, risks |
| [`stencil-rules-review.md`](./stencil-rules-review.md) | Claim-by-claim review of the owner's stencil rules against suppliers, cutter vendors and laser bureaus; revised material presets, geometric rules, registration geometry, validation checks, and the tear-test / pencil-offset calibration protocols (decision D16) |
| [`research-fabrication-export.md`](./research-fabrication-export.md) | Verified rules per fabrication target (Cricut, Silhouette, LightBurn, Glowforge, Ponoko laser limits, Carbide/Easel/Vectric, 3MF/Shapeways, ring sizes, textiles, print tiling, SVG interchange, embedding, DXF) and the consolidated rule set + validation checklist |

Upstream research (domain, algorithms, tools, implementation notes) lives in [`../research/`](../research/README.md).

Method: owner goals → draft overview/features → nine role-played persona interviews (each grounded in 2–4 web-verified facts) in parallel with two technical research tracks → synthesis into the brief. Personas are simulated; the brief flags the three assumptions to confirm with real users before the detailed spec is frozen.
