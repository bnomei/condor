# Design -- weighted-astar-guidance-v0

## Summary

`C038` and `C039` narrow the next branch more tightly than the repo had before:

- the weighted lane is already broad enough to expose real `AStar` weaknesses
- the warehouse-like slice is the larger guidance/stale-pop failure
- the comb-like slice matters, but it is smaller and already moved with the
  same candidate that helped warehouse
- the first positive experiment is the `C039` cost-first equal-`f` candidate
- the reason it was reverted is not the weighted lane, but the fact that it
  applied globally and blew up uniform `AStar`

The next bounded packet is therefore a weighted-only guidance packet, not a new
family and not a broader plateau-only branch.

## Proposed Shape

- Detect whether the current search is weighted enough to use the weighted-only
  guidance path. The implementation can use a query-local weighted-mode check;
  it does not need to widen the public API.
- Keep the current uniform `AStar` frontier ordering unchanged.
- In weighted mode only, apply the bounded guidance candidate learned from
  `C039`: prefer lower realized cost before lower heuristic when `f` is equal.
- Reuse the current weighted inspection surface in
  `examples/inspect_weighted_astar.rs` and the current capture flow in
  `examples/capture_benchmark_report.rs`.
- Refresh weighted artifacts in place and generate temporary uniform-control
  evidence under loop artifacts so the mayor can keep or revert the packet
  without rewriting the canonical uniform artifact on failure.

## Boundaries

- Do not introduce a new weighted algorithm family in this packet.
- Do not change the frozen weighted manifest contents.
- Do not change the current uniform comparator path.
- Do not open continuous-polygonal planning, TFS, or broader heuristic-family
  work here.
- Do not force plateau-specialized behavior into the same packet unless it is a
  direct consequence of the weighted-only guidance change.

## Discovery Findings

- `C039` already proves that the candidate guidance policy can improve both
  current weighted loss slices, so the branch has positive implementation
  evidence instead of only diagnosis.
- The global version is unusable because uniform `AStar` visited-node counts
  explode on density, warehouse, and gap-wall, so gating is the critical
  design requirement.
- The current reusable touch points are already local: `src/algorithms/astar.rs`
  for the frontier policy, `tests/weighted_cost_fixture_pack_v0.rs` for weighted
  correctness, `examples/inspect_weighted_astar.rs` for targeted diagnostics,
  and the existing weighted capture/report artifacts for the comparison wave.

## Verification

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline astar/`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo run --example inspect_weighted_astar -- weighted-warehouse-lanes-24x18`
- `cargo run --example inspect_weighted_astar -- weighted-comb-trap-20x10`
- `cargo run --example capture_benchmark_report -- uniform astar /tmp/weighted-astar-guidance-uniform-control.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
