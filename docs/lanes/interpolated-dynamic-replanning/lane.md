# Interpolated Dynamic Replanning Lane

## Canonical state

- Public lane remains `FieldDStar` (`watch` posture in portfolio surfaces).
- Current implementation is useful but not yet an incremental Field-D stencil
  recurrence implementation.

## Active candidates

- `C001-incremental-stencil-repair`
- `C002-certified-adaptive-intervals`
- `C003-exact-incremental-center-graph`

## Core gates

- `correctness/stencil-or-center-graph-contract-parity`
- `contract/partial-fallback-semantics-preserved`
- `performance/update-locality-scaling-improvement`

## Retained failed-attempt records

- **Conflating fixture witness parity with global continuous optimality**:
  retained as rejected claim model; this lane tracks explicit quality classes and
  contract labels.

## Evidence references

- interpolated replanning capture catalogs and fixture packs
- benchmark scorecard and capture artifacts
