# Design -- field-d-star-partial-path-v0

## Summary

This packet is the first direct descendant on the landed partial-path
interpolated replanning surface.

It reuses:
- `InterpolatedSearchResult::PartialPath`
- `best_partial_interpolated_path(...)`
- the dedicated partial-path trace pack
- the existing interpolated capture/report surface

It defers:
- fallback semantics
- mutable-start policy
- broader replanning rebundling

## Why this packet is honest now

Before the foundation packet landed, direct partial-path `FieldDStar` work
would have had to invent the return surface. That blocker is now gone.

The descendant is now bounded because:
- the shared result surface is already explicit
- the deterministic partial-path selection rule is already explicit
- both fixed-goal and mutable-goal partial-path traces already exist
- no broader fallback decision is required to land the descendant

## Expected implementation surfaces

- `src/algorithms/field_d_star.rs`
- `tests/field_d_star_partial_path_v0.rs`
- `examples/capture_replan_report.rs`
- `docs/benchmark-harness-v0.md`
- `artifacts/benchmark-reports/`
