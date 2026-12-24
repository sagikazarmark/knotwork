# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Knotwork serves makers first. A wood carver fitting interlace to a panel, a stencil
maker preparing a cut, and a leatherworker planning a transfer all need to know
whether the weave fits the workpiece and will survive the next physical step.
When priorities compete, favour their path from editing to usable output.

Designers also use Knotwork for digital artwork, teachers and learners explore how
interlace is constructed, and developers and generative artists automate the
same operations through the CLI and libraries.

## Product Purpose

Knotwork is an open-source toolkit and editor for designing, rendering, analysing
and fabricating Celtic knotwork. Success means a maker can edit a Design,
check its Strands and dimensions, print or transfer it at true scale or prepare
it for cutting, and reopen it later to make a change without tracing it again.

## Positioning

A maker can place Breaks between dots on a Grid or draw a Free graph. Knotwork
derives the Strands, Crossings and over/under weave from that structure. The
same Design drives live analysis, the finished artwork and geometry for a
specific fabrication Purpose. A change to a Break can be checked against both
the Strand count and the intended physical result.

## Operating Context

- The browser and desktop editions share the Dioxus editor in `apps/studio`.
  Support offline work and local Documents in both, including on workshop
  machines. The web edition is also an installable PWA.
- From Home, create or open a Document. In Studio, edit the Design, inspect
  Strand counts and Validity, adjust dimensions and Style, then check the
  intended Purpose before printing or exporting.
- The Rust libraries, `knotwork` CLI and optional self-hosted server use
  the same engine. Equivalent inputs should produce
  reproducible results across clients.

## Capabilities and Constraints

- A `.knot` Document preserves a Design with its Style, View and Fabrication
  settings. SVG and PNG with embedded data can reopen for editing. A Compact
  code carries a Design, not every Document setting.
- Physical dimensions use millimetres, with conversions for other display
  units. Preserve scale through print, transfer sheets and fabrication exports.
- Validity describes the weave. Open or non-alternating Strands can be
  intentional. Explain their consequences and only block output when the
  selected Purpose requires it.
- The Purpose determines geometry and Validation. Where a cut needs a real
  boundary, a painted under-gap is insufficient. Report findings against the
  relevant Profile and Material so a maker can locate and correct them.
- Keep core work local and private by default. Opening a Document requires no
  upload, account, telemetry or third-party assets. The optional server supports
  private storage and explicit sharing of individual Documents, with no public
  gallery.

## Brand Commitments

Use **Knotwork** for the project at [knotwork.cc](https://knotwork.cc/) and
**Knotwork Studio** for the [web](https://studio.knotwork.cc/) and desktop
editor. Use the domain language in [CONTEXT.md](CONTEXT.md) consistently
across the editor, CLI, formats and documentation. A Document is what someone
saves; a Design is what they edit. Explain unfamiliar terms in context.
English is the only reviewed language currently offered for UI and worksheets.

## Evidence on Hand

- [Working Templates](apps/studio/templates/) include a Plait, a frame and a
  trefoil. Use these editable examples for demonstrations. The application
  mark is [logo.svg](logo.svg).
- The [requirements brief](docs/archive/requirements/brief.md) records intended
  workflows. Its [personas](docs/archive/requirements/personas.md) are simulations,
  not customer interviews or testimonials.
- Check the [device matrix](docs/device-matrix.md) and
  [hardware log](docs/spec/hardware-log.md) before making claims about device
  support, performance, assistive technology or physical output. Automated
  checks alone do not establish workshop results.

## Product Principles

1. Follow the maker's task through to the workpiece. A successful preview is
   only one step towards a correctly sized print or cut.
2. Make edits understandable and reversible. Show how a change affects the
   weave and let the maker decide whether to keep it.
3. Keep the Design portable. Preserve editability and reproducibility across
   devices, tools and sharing workflows.
4. Give makers control over their work. Keep it on their device unless they
   explicitly choose to share it.

## Accessibility & Inclusion

Target WCAG 2.2 AA and keyboard parity with pointer workflows, including
canvas editing. Preserve visible focus, screen-reader announcements for
changes to the Design, non-colour cues for state and reduced-motion support.
Treat conformance as a target until verified.
