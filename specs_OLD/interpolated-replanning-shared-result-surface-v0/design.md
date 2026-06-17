# Design -- interpolated-replanning-shared-result-surface-v0

## Summary

Add a small helper layer on top of `InterpolatedSearchResult` that centralizes
all path-bearing outcome access for interpolated replanning. The helper returns
borrowed views over already-landed `Found`, `PartialPath`, and `Fallback`
variants and exposes the common metadata that current call sites derive by
matching those variants repeatedly.

## Data surface

- Add `InterpolatedPathOutcomeKind` to classify `Found`, `PartialPath`, and
  `Fallback` path-bearing outcomes.
- Add `InterpolatedPathOutcomeRef<'a>` as a borrowed view over one path-bearing
  result. It carries:
  - the outcome kind
  - a borrowed `InterpolatedPath`
  - a borrowed `InterpolatedSearchStats`
- Add `InterpolatedSearchResult::path_outcome()` returning
  `Option<InterpolatedPathOutcomeRef<'_>>`.
- Add `InterpolatedSearchResult::expected_kind()` so all variants map to one
  stable `InterpolatedExpectedKind` surface.

## Behavior

`path_outcome()` returns `Some(...)` only for:
- `Found`
- `PartialPath`
- `Fallback`

It returns `None` for:
- `NoPath`
- `InvalidStart`
- `InvalidGoal`

The borrowed outcome view exposes:
- `kind()`
- `expected_kind()`
- `path()`
- `stats()`
- `witness_points()`
- `derived_cost(grid, cost_model)`

These helpers are pure projections over already-landed data. They do not alter
planning, interpolation, fallback rules, or moving-goal update behavior.

## Call-site reuse

Update the replanning report capture example to consume `path_outcome()` for
all path-bearing result aggregation. This removes duplicated matches over the
same three variants while preserving existing JSON/report semantics.

## Tests

Add a dedicated packet test that proves:
- classification across all `InterpolatedSearchResult` variants
- shared helper reuse on direct `Found`, `PartialPath`, and `Fallback`
  constructors
- shared helper reuse across fixed-goal and moving-goal `FieldDStar` outputs
  without changing their search semantics

## Deferred work

This packet does not:
- change any search algorithm semantics
- merge or rename the existing result enum variants
- introduce broader replanning orchestration or family rebundling
- reopen practical-navmesh policy work
