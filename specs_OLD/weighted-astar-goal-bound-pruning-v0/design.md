# Design -- weighted-astar-goal-bound-pruning-v0

## Summary

`weighted-astar-slack-churn-diagnostics-v0` closed the evidence gap left by
`C044`:

- `weighted-warehouse-lanes-24x18` discovers the goal after `70` visited nodes
  but then spends `231` more visited nodes and all `65` stale pops after first
  goal discovery.
- `weighted-comb-trap-20x10` and `weighted-ridge-bands-24x24` stay effectively
  single-phase controls with `1` visited node after first goal discovery and
  `0` stale pops.

That makes the next weighted branch narrower than another general guidance
packet. The strongest bounded candidate is to treat the first discovered goal
cost as an incumbent upper bound for weighted-only pruning, then measure
whether that trims the warehouse-like post-goal tail without disturbing the
uniform baseline or the current weighted controls.

## Proposed Shape

- Extend weighted `AStar` with a weighted-only incumbent goal-cost bound that
  becomes active after first goal discovery.
- Use the incumbent only for bounded pruning decisions that keep the search
  contract intact:
  - skip weighted-only successor pushes that cannot beat the incumbent
  - optionally stop once the frontier proves the incumbent cannot be improved,
    but only if that proof can be derived from current local search state
- Keep uniform `AStar` on the existing path.
- Add minimal diagnostics so the repo can see whether the incumbent bound
  actually engages on warehouse without turning the inspector into another
  open-ended diagnostics packet.
- Reuse the current weighted inspector and parity tests to compare warehouse,
  comb, and ridge before deciding keep or revert.

## Boundaries

- Do not change the weighted or uniform benchmark manifests.
- Do not introduce a new heuristic family, preprocessing pass, or weighted
  algorithm family.
- Do not widen the movement model beyond the current 4-way contract.
- Do not replace the current public API with a benchmark-specific result type.

## Discovery Findings

- `C038` already isolated warehouse as a weak-heuristic plus stale-pop slice
  and comb as a same-`f` plateau slice.
- `weighted-astar-slack-churn-diagnostics-v0` then proved that warehouse is
  dominated by post-goal-discovery work, while comb and ridge are not.
- That makes a post-goal incumbent-bound packet lower-risk than another broad
  weighted-guidance or heuristic-selection packet.
- The implementation seam remains local:
  - `src/algorithms/astar.rs` owns the weighted search behavior
  - `tests/weighted_benchmark_scenario_pack_v0.rs` owns widened weighted-pack
    assertions
  - `examples/inspect_weighted_astar.rs` is the evidence surface

## Verification

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline astar/`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
- `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-goal-bound-uniform-control.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
