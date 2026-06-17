# Design -- weighted-astar-post-goal-regrowth-composition-diagnostics-v0

## Summary

`C054` proves that warehouse is a sub-incumbent post-goal regrowth problem, but
it still leaves one branch-ranking question unresolved:

- if most accepted post-goal work is improving already-seen nodes, the next
  branch should lean toward stale-entry/frontier work
- if most accepted post-goal work is first-touch discovery, the next branch is
  less about churn cleanup and more about a deeper regrowth/heuristic seam

The repo can answer that question without changing search behavior.

## Proposed Shape

- Extend `AStarDiagnostics` with post-goal accepted-regrowth composition:
  - accepted post-goal first-touch discoveries
  - accepted post-goal improvements to already-seen nodes
- Expose derived shares through `examples/inspect_weighted_astar.rs`.
- Extend the widened weighted-pack assertions so:
  - warehouse proves non-trivial post-goal regrowth composition
  - comb and ridge stay near-zero controls
- Keep the search algorithm unchanged; this packet is diagnostics-only.

## Boundaries

- Do not change weighted or uniform frontier ordering.
- Do not add pruning, stop rules, or new heuristic logic.
- Do not change the weighted or uniform benchmark manifests.
- Do not widen the movement model beyond the current 4-way weighted contract.

## Discovery Findings

- `C053` proves warehouse’s post-goal tail is overwhelmingly below the
  discovered goal cost.
- `C054` proves warehouse keeps generating substantial accepted work after
  first goal discovery, while comb and ridge do not.
- The next useful discriminator is composition of that accepted work, because
  it determines whether stale-entry/frontier work should be promoted again.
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
