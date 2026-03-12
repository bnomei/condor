# Design -- weighted-astar-post-goal-ordering-diagnostics-v0

## Summary

`C051` ranked post-goal comparator-style work above the remaining weighted
branches, but the current diagnostics surface is still one step too coarse to
justify a bounded packet. The repo knows that warehouse-like losses are
post-goal and stale-pop heavy, but it still does not know whether that tail is
dominated by:

- sub-incumbent work that no comparator tweak can safely skip
- goal-cost plateau work where ordering might matter
- or super-incumbent stale backlog that suggests a different frontier cleanup
  branch

Before another weighted `AStar` descendant is emitted, the repo should make
that post-goal surface explicit without changing search behavior.

## Proposed Shape

- Extend `AStarDiagnostics` with goal-cost-band counters that compare
  `estimated_total_cost` against the first discovered goal cost:
  - queued frontier entries below / at / above the first discovered goal cost
    at discovery time
  - post-goal visited nodes below / at / above the first discovered goal cost
  - post-goal stale pops below / at / above the first discovered goal cost
- Keep the search algorithm unchanged; this packet is diagnostics-only.
- Expose the new fields through `examples/inspect_weighted_astar.rs` with a
  compact post-goal ordering section and derived shares.
- Extend weighted-pack assertions so warehouse, comb, and ridge prove the new
  counters are internally consistent while weighted `AStar` vs `Dijkstra`
  path-cost parity stays intact.
- Capture refreshed weighted diagnostics artifacts for the three inspection
  scenarios so the next mayor cycle can decide whether a selective post-goal
  comparator packet is finally bounded.

## Boundaries

- Do not change weighted or uniform frontier ordering.
- Do not add pruning or early-exit behavior.
- Do not change the weighted or uniform benchmark manifests.
- Do not widen the movement model beyond the current 4-way weighted contract.

## Discovery Findings

- `C044` proves that warehouse is overwhelmingly post-goal, while comb and
  ridge are effectively single-phase controls.
- `C046` proves that an incumbent-bound descendant barely engages and is not
  enough by itself.
- `C050` and `C051` both keep weighted work in selection mode and require a
  sharper warehouse-specific mechanism before another implementation packet.
- The implementation seam is still local:
  - `src/algorithms/astar.rs` owns the inspectable search diagnostics
  - `examples/inspect_weighted_astar.rs` is the human-facing evidence surface
  - `tests/weighted_benchmark_scenario_pack_v0.rs` owns the widened weighted
    assertions

## Verification

- `cargo test`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
