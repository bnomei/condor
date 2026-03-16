# Design -- fallback-replanning-foundation-v0

## Summary

This is a foundation packet, not a descendant packet.

It lands:
- one explicit `Fallback` branch on `InterpolatedSearchResult`
- one deterministic reusable helper that computes the best fallback path on
  the interpolated replanning surface
- one dedicated fallback trace pack that fits both fixed-goal and mutable-goal
  interpolated surfaces
- one canonical capture/report artifact on the existing interpolated report
  shape

It deliberately defers:
- direct `FieldDStar` fallback behavior
- mutable-start policy
- fallback-plus-partial rebundling
- broader replanning rebundling

## Why this boundary is honest

The repo control plane already proved:
- fallback now leads the remaining replanning branch
- partial-path is already landed as the shared multi-point progress surface
- the remaining narrower ambiguity is the degenerate start-only unreachable
  witness, not another broad return-contract redesign

The smallest reusable packet is therefore a fallback foundation on the
interpolated lane:
- it widens the shared result surface once
- it lets later descendants reuse the same result/helper/trace substrate
- it avoids rebundling fallback with partial-path or practical-navmesh work

## Public surface

Add one new interpolated result variant:
- `InterpolatedSearchResult::Fallback { path, stats }`

Add one new reusable helper:
- `best_fallback_interpolated_path(grid, request, cost_model) -> Option<InterpolatedPath>`

The helper returns a path only when:
- start and goal are both valid points on the interpolated lane
- the goal is unreachable from the start
- the best unreachable witness is the request start point itself

The helper does not redefine partial-path semantics.

## Deterministic fallback rule

For this packet, the fallback path is:
1. compute the current best partial path using the landed helper
2. treat the result as fallback only when that path contains exactly one point
3. preserve all multi-point unreachable witnesses as `PartialPath`

This rule is intentionally small and explicit:
- it reuses the landed partial-path helper rather than replacing it
- it stays compatible with both fixed-goal and mutable-goal request shapes
- it keeps the packet focused on the degenerate no-progress case only

## Validation plan

- add a dedicated fallback trace pack with:
  - one fixed-goal fallback case
  - one moving-goal fallback case
  - one invalid-goal guard
- validate through a test-only foundation replanner that reuses the new helper
  plus the landed partial-path helper
- capture one canonical artifact through `examples/capture_replan_report.rs`

## Files

Expected implementation surfaces:
- `src/replanning.rs`
- `src/lib.rs`
- `fixtures/interpolated_fallback_replan_trace_pack_v0.toml`
- `tests/fallback_replanning_foundation_v0.rs`
- `examples/capture_replan_report.rs`
- `docs/benchmark-harness-v0.md`
