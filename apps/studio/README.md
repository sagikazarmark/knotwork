# Knotwork Studio

**Design a [Knotwork](../../README.md) pattern and print it at actual size.**
Studio traces the strands as you edit. You can work without an account or a
render server.

[Open Studio](https://studio.knotwork.cc/) · [Project](../../README.md) · [First knot tutorial](../../docs/first-knot.md)

[![Tidepool in the editor with six coloured strands and the Style controls open](../../site/images/studio.png)](https://studio.knotwork.cc/#example=tidepool)

## Try it

1. Open [Tidepool](https://studio.knotwork.cc/#example=tidepool). The status
   bar shows **6 Strands**.
2. Select **Style** and change **Width**. Watch the gaps between ribbons
   narrow or widen. Choose **Undo** to restore the pattern.
3. Choose **Export → Print**. Set **Size by** to **Finished artwork** and
   enter **80** in **Longest side** to fit the design to an 80 mm square.
4. Choose **Download PDF**. Print at **100%** and measure the 100 mm scale bar.
   Save a `.knot` copy to edit again later.

## Run locally

From the repository root with [devenv](https://devenv.sh/) installed:

```bash
devenv up studio:serve
```

Open the address printed by Dioxus (normally `http://127.0.0.1:8080`).
Choose **Create a Document** for a blank grid or **Open…** to load
[Tidepool](../../site/patterns/tidepool.knot).

## How it works

The [editor model](src/core/) records each change and its inverse for Undo.
The [interface](src/ui/) draws the result as SVG. The gallery links open
copies of [bundled patterns](src/core/templates.rs), so editing one never
changes the original.

## Limitations

Browser recovery copies are local to one device and site. Clearing site data
can erase them. In the hosted app, wait for **Offline ready** before disconnecting.
The development server does not install the offline worker.
