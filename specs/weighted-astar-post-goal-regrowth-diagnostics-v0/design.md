# Design -- weighted-astar-post-goal-regrowth-diagnostics-v0

## Summary

`weighted-astar-post-goal-ordering-diagnostics-v0` sharpens the warehouse slice
enough to reject a naive post-goal comparator branch:

- warehouse first discovers the goal with only `26` queued entries, but `25`
  of them already have `f < goal_cost`
- warehouse then spends `230` post-goal visits and all `65` post-goal stale
  pops below that discovered goal cost
- comb and ridge stay effectively single-phase controls with only the goal
  pop after discovery

That proves the warehouse tail is not a goal-cost plateau problem. The next
missing discriminator is whether the post-goal tail is mostly inherited queue
drain or whether the phase keeps generating new accepted work after discovery.

## Proposed Shape

- Extend `AStarDiagnostics` with phase-local post-goal relaxation counters:
  - attempts after first goal discovery
  - accepted relaxations after first goal discovery
- Expose derived regrowth metrics through `examples/inspect_weighted_astar.rs`:
  - post-goal accepted-relaxation rate
  - post-goal accepted relaxations per post-goal visited node
  - post-goal regrowth ratio versus frontier width at first goal discovery
  - phase-local stale rate using the post-goal denominator instead of total
    pops
- Extend the widened weighted-pack assertions so warehouse proves non-trivial
  post-goal regrowth while comb and ridge stay near-zero controls.
- Keep the search algorithm unchanged; this packet is diagnostics-only.

## Boundaries

- Do not change weighted or uniform frontier ordering.
- Do not add pruning, stop rules, or new heuristic logic.
- Do not change the weighted or uniform benchmark manifests.
- Do not widen the movement model beyond the current 4-way weighted contract.

## Discovery Findings

- `C044` proves that warehouse is dominated by post-goal work, while comb and
  ridge are not.
- `C046` proves that incumbent-bound pruning does not materially cut the
  warehouse tail.
- `weighted-astar-post-goal-ordering-diagnostics-v0` proves that warehouse’s
  post-goal tail is overwhelmingly below the discovered goal cost rather than
  on the goal-cost plateau.
- The implementation seam stays local:
  - `src/algorithms/astar.rs`
  - `examples/inspect_weighted_astar.rs`
  - `tests/weighted_benchmark_scenario_pack_v0.rs`

## Verification

- `cargo test`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
