# Design -- weighted-astar-plateau-run-guidance-v0

## Summary

`C041` proved that the first weighted-only guidance packet was still too broad.
It preserved uniform control, but it overpaid on four weighted slices and
reduced the widened weighted standing from `4/6` wins to `3/6`.

The next bounded branch should therefore stay inside weighted `AStar` tuning,
but it should be narrower than "all weighted grids." The strongest current
local signal is the comb-like plateau case, not the warehouse-like
heuristic-slack/stale-pop case.

## Proposed Shape

- Keep the current `AStar` comparator path as the default for both uniform
  searches and ordinary weighted searches.
- Add a query-local plateau-run detector inside `src/algorithms/astar.rs`,
  active only for weighted searches.
- Track sustained equal-`f` pop runs, whether the current search has already
  discovered a goal-cost plateau, and local stale-pop pressure during the live
  search.
- Only when the search crosses a bounded plateau signature, a long same-`f`
  run on the known goal-cost plateau plus low stale-pop pressure, switch
  equal-`f` ordering to prefer lower realized cost before lower heuristic.
- Make plateau-run activation inspectable through the existing weighted
  inspector so the comb and warehouse slices can confirm whether the trigger is
  discriminating correctly.
- Refresh the weighted `AStar` report and weighted comparison artifact in
  place, and capture temporary uniform-control evidence so the loop can keep
  or revert the packet without disturbing the canonical uniform artifact on
  failure.

## Boundaries

- Do not revive the all-weighted-grid gate rejected in `C041`.
- Do not change the weighted benchmark manifest contents.
- Do not add a new weighted algorithm family in this packet.
- Do not widen the public movement model beyond the current 4-way contract.
- Do not reopen continuous-polygonal planning or TFS here.

## Discovery Findings

- `C038` isolates the current weighted losses into two different modes:
  - `weighted-warehouse-lanes-24x18`: stale-pop rate `17.76%`, mean slack
    `11.39`, longest same-`f` run `198`
  - `weighted-comb-trap-20x10`: stale-pop rate `0.00%`, goal-cost plateau
    share `86.71%`, longest same-`f` run `124`
- `C041` shows that enabling cost-first equal-`f` guidance on every weighted
  grid is too broad:
  - comb flips to a win
  - warehouse improves but still loses
  - detour, terrain, ridge, and the weighted gap-wall slice all regress
- The current weighted control win `weighted-ridge-bands-24x24` still has
  plateau-like behavior, but its longest same-`f` run is only `66` and it
  carries no stale-pop churn. That gives the repo a concrete ridge control for
  any plateau-run trigger.
- The implementation seam is already local:
  - `src/algorithms/astar.rs` owns the live frontier ordering
  - `tests/weighted_cost_fixture_pack_v0.rs` owns weighted toy correctness
  - `examples/inspect_weighted_astar.rs` already exposes weighted diagnostics

## Verification

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline astar/`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example inspect_weighted_astar -- weighted-ridge-bands-24x24`
- `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-plateau-run-uniform-control.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
