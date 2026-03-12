# Design -- weighted-astar-first-touch-regrowth-slack-diagnostics-v0

## Summary

`C056` proves that warehouse regrowth is mostly first-touch discovery rather
than improvement churn. The next useful discriminator is the slack shape of
those first-touch discoveries:

- if first-touch post-goal discoveries are mostly high-slack, the next branch
  should lean toward a warehouse-specific heuristic/regrowth explanation
- if they are mostly low-slack, a different structural or frontier branch may
  outrank that

The repo can answer this without changing search behavior.

## Proposed Shape

- Extend `AStarDiagnostics` with heuristic-slack-band counters for accepted
  first-touch post-goal relaxations:
  - zero
  - 1..=4
  - 5..=16
  - 17+
  - slack sum and max for the same set
- Expose the new counts and derived shares through
  `examples/inspect_weighted_astar.rs`.
- Extend weighted-pack assertions so warehouse proves non-trivial first-touch
  slack composition while comb and ridge remain near-zero controls.
- Keep the search algorithm unchanged; this packet is diagnostics-only.

## Boundaries

- Do not change weighted or uniform frontier ordering.
- Do not add pruning, stop rules, or new heuristic logic.
- Do not change the weighted or uniform benchmark manifests.
- Do not widen the movement model beyond the current 4-way weighted contract.

## Discovery Findings

- `C054` proves that warehouse is a sub-incumbent post-goal regrowth problem.
- `C056` proves that warehouse regrowth is mostly first-touch discovery rather
  than improvement churn.
- The next narrow question is whether those first-touch discoveries are
  concentrated in high-slack regions that the current heuristic undershoots.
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
