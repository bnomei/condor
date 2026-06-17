# Design -- field-d-star-fallback-v0

## Summary

This packet is the first direct descendant on the landed fallback
interpolated replanning surface.

It reuses:
- `InterpolatedSearchResult::Fallback`
- `best_fallback_interpolated_path(...)`
- the dedicated fallback trace pack
- the existing interpolated capture/report surface

It defers:
- mutable-start policy
- fallback-plus-partial rebundling
- broader replanning rebundling

## Why this packet is honest now

Before the foundation packet landed, direct fallback `FieldDStar` work would
have had to invent the return surface. That blocker is now gone.

The descendant is now bounded because:
- the shared fallback result surface is already explicit
- the deterministic fallback selection rule is already explicit
- both fixed-goal and mutable-goal fallback traces already exist
- no broader practical-navmesh or fallback rebundling decision is required to
  land the descendant

## Expected implementation surfaces

- `src/algorithms/field_d_star.rs`
- `tests/field_d_star_fallback_v0.rs`
- `examples/capture_replan_report.rs`
- `docs/benchmark-harness-v0.md`
- `artifacts/benchmark-reports/`
