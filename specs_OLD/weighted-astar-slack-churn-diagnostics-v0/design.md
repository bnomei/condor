# Design -- weighted-astar-slack-churn-diagnostics-v0

## Summary

`C043` ruled out the current comb-like plateau branch as the immediate next
weighted packet. The remaining unresolved failure is the warehouse-like
stale-pop/slack slice from `C038`.

The repo does not yet need another tuning packet. It first needs better
diagnostics for when stale pops and heuristic slack accumulate relative to
first goal discovery so the next warehouse-like guidance branch can be chosen
from evidence instead of guesswork.

## Proposed Shape

- Extend `AStarDiagnostics` with phase-aware counters for weighted inspection:
  - whether and when the goal was first discovered
  - stale pops before first goal discovery vs after first goal discovery
  - visited-node counts before first goal discovery vs after first goal
    discovery
  - heuristic-slack accumulation before first goal discovery vs after first
    goal discovery
  - optional frontier-width snapshot at first goal discovery if it can be added
    locally without widening public API beyond `AStarInspection`
- Keep the search algorithm unchanged; this packet is diagnostics-only.
- Expose the new fields through `examples/inspect_weighted_astar.rs`.
- Add weighted-pack assertions that the new diagnostics are populated on the
  current warehouse, comb, and ridge slices while preserving `AStar` vs
  `Dijkstra` path-cost parity.
- Capture refreshed warehouse, comb, and ridge diagnostics for the next loop
  cycle.

## Boundaries

- Do not change `AStar` frontier ordering or search behavior.
- Do not change the weighted benchmark manifest.
- Do not add a new weighted algorithm family.
- Do not widen the movement model beyond the current 4-way contract.

## Discovery Findings

- `C038` isolates the warehouse-like slice as a stale-pop and heuristic-slack
  case, not a clean goal-cost plateau case.
- `C043` proves that a goal-cost plateau gate is too late to rescue the comb
  slice and irrelevant to the warehouse slice.
- The current six-scenario weighted pack is already sufficient to provide:
  - warehouse as the target stale-pop/slack loss
  - comb as a non-warehouse weighted loss control
  - ridge as a zero-stale weighted win control
- The implementation seam is local:
  - `src/algorithms/astar.rs` owns the inspectable diagnostics
  - `tests/weighted_benchmark_scenario_pack_v0.rs` owns widened weighted-pack
    assertions
  - `examples/inspect_weighted_astar.rs` is the human-facing evidence surface

## Verification

- `cargo test`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
