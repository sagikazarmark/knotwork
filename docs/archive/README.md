# Knotwork archive

These records explain how Knotwork took shape. Proposals, test results and
open issues describe the work at the time. For current behaviour and release
decisions, see [feature status](../feature-status.md), [release readiness](../release-readiness.md)
and the [implementation specification](../spec/README.md).

## Research and design

- [Knotwork research](research/README.md) covers construction methods, algorithms,
  rendering and other editors. The [Studio sidebar study](research/studio-sidebar-ux.md)
  looks at inspector navigation.
- [Requirements](requirements/README.md) collects the original [brief](requirements/brief.md),
  simulated interviews, stack evaluation and fabrication research.
- [New Document](new-document/experience.md) brings together the [research notes](new-document/notes/),
  [prototype](new-document/prototype.md) and [review](new-document/prototype-review.md).
  Source line numbers refer to the study period, before the app was renamed.
- [Tailwind and daisyUI trial](spike-tailwind-daisyui.md) informed
  [ADR 0009](../adr/0009-tailwind-daisyui-styling.md) and [ADR 0012](../adr/0012-registry-buttons.md).

## Implementation and verification

- [Milestones M0–M6](spec/10-milestones.md) records the original tickets and
  decisions. See also the [interface review](spec/REVIEW-interfaces.md),
  [terminology and traceability review](spec/REVIEW-terms-traceability.md)
  and [pre-release engineering history](pre-release-history.md).
- [Release checks](verification/web-release.md) and [device measurements](verification/device-matrix.md)
  cover the October and November 2026 builds.
- [Performance reports](performance/) include the [workflow comparison](performance/workflow-results.md),
  [five-target review](performance/perf-five-targets-final-reviewed.md) and
  [integrated review](performance/perf-four-items-reviewed.md). Use the
  [workflow guide](../perf-workflows.md) to measure a new build.
