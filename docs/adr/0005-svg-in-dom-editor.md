---
status: accepted
---
# The editor draws the Scene as SVG in the DOM, not on a canvas or GPU surface

Dioxus desktop cannot call `web-sys`, so a `<canvas>`/WebGL editor would mean two rendering code paths; Dioxus Native is pre-release; and SVG in the DOM gives hit-testing, accessibility labels, CSS theming and printing for free. We render one `<path>` per Strand (or per layer), memoise `d` strings, cull to the viewport and reduce detail when zoomed out. The budget is a 200×200 Grid interactive at reduced level of detail and a 20×20 Grid updating its strand count within 100 ms. If profiling on a 4 GB Chromebook shows this cannot be met, the fallback is a canvas renderer behind the same `Scene` type, not a change to the model.
