# Design -- partial-path-replanning-foundation-v0

## Summary

This is a foundation packet, not a descendant packet.

It lands:
- one explicit `PartialPath` branch on `InterpolatedSearchResult`
- one deterministic reusable helper that computes the best partial path on the
  interpolated grid surface
- one dedicated partial-path trace pack that fits both fixed-goal and
  mutable-goal interpolated surfaces
- one canonical capture/report artifact on the existing interpolated report
  shape

It deliberately defers:
- fallback semantics
- direct `FieldDStar` partial-path behavior
- mutable-start policy
- broader replanning rebundling

## Why this boundary is honest

The repo control plane already proved:
- partial-path/fallback outranks the parked post-cost-aware practical-navmesh
  branch
- fallback is still broader and more ambiguous than partial-path
- the missing piece is a shared return-surface decision, not another direct
  algorithm packet

The smallest reusable packet is therefore a partial-path foundation on the
interpolated lane, analogous to the earlier moving-goal foundation:
- it widens the shared surface once
- it lets later descendants reuse the same result/helper/trace substrate
- it avoids guessing fallback behavior

## Public surface

Add one new interpolated result variant:
- `InterpolatedSearchResult::PartialPath { path, stats }`

Add one new reusable helper:
- `best_partial_interpolated_path(grid, request, cost_model) -> Option<InterpolatedPath>`

The helper returns a path only when:
- start and goal are both valid points on the interpolated lane
- the goal is unreachable from the start
- at least one reachable interpolated partial-path witness can be built

The helper does not decide fallback semantics.

## Deterministic partial-path rule

For this packet, the best partial path is:
1. compute the reachable open-cell region from the request start cell
2. select the reachable cell center with minimum Euclidean distance to the
   request goal
3. break ties by fewer grid steps from the start
4. break remaining ties lexicographically by `(y, x)`
5. emit the path from the request start through the chosen cell-center chain

This rule is intentionally small and explicit:
- it reuses the current interpolated grid substrate
- it stays compatible with both fixed-goal and mutable-goal request shapes
- it does not guess any fallback contract beyond a partial path itself

## Validation plan

- add a dedicated partial-path trace pack with:
  - one fixed-goal partial-path case
  - one moving-goal partial-path case
  - one invalid-goal guard
- validate through a test-only foundation replanner that reuses the new helper
- capture one canonical artifact through `examples/capture_replan_report.rs`

## Files

Expected implementation surfaces:
- `src/replanning.rs`
- `src/lib.rs`
- `fixtures/interpolated_partial_path_replan_trace_pack_v0.toml`
- `tests/partial_path_replanning_foundation_v0.rs`
- `tests/interpolated_replanning_foundation_v0.rs`
- `tests/moving_goal_replanning_foundation_v0.rs`
- `tests/field_d_star_v0.rs`
- `tests/field_d_star_moving_goal_v0.rs`
- `examples/capture_replan_report.rs`
- `docs/benchmark-harness-v0.md`
