# Design -- weighted-benchmark-pack-expansion-v0

## Summary

The weighted lane already answers the first algorithm question:
weighted `AStar` beats weighted `Dijkstra` on the current frozen weighted pack.
The remaining weakness is evaluator breadth, not algorithm availability.

This packet therefore widens the weighted benchmark pack in place while the
weighted lane is still exploratory:

- keep `fixtures/weighted_benchmark_scenario_pack_v0.toml`
- preserve the existing three weighted scenarios and their ids
- add three more deterministic weighted scenarios
- reuse the current generator repertoire and cost-rectangle model
- refresh the canonical weighted artifacts in place

## Proposed shape

- Expand the weighted manifest with three additional deterministic weighted
  scenarios drawn from the weighted starter shortlist:
  - one broader terrain-like weighted map
  - one structured human-like weighted map
  - one adversarial weighted map
- Reuse only the current manifest-backed generators already supported by
  `src/benchmark_scenario_pack.rs`.
- Extend weighted scenario-pack tests so they validate:
  - the widened scenario count
  - scenario-specific cost-layout invariants for the new cases
  - `AStar` / `Dijkstra` path-cost parity across the full weighted pack
- Refresh the canonical weighted `Dijkstra` and weighted `AStar` report
  artifacts plus the weighted comparison markdown on the expanded pack.

## Boundaries

- Do not change the uniform benchmark manifest or its artifacts.
- Do not add raw external terrain or city ingest.
- Do not widen the movement model beyond `4-way`.
- Do not introduce a third weighted algorithm in this packet.
- Do not reopen TFS or continuous polygonal planning here.

## Versioning note

The weighted benchmark pack remains `v0-alpha`, so expanding the weighted
manifest is allowed as long as the canonical weighted artifacts are refreshed
in the same packet and the loop records that the weighted baseline resets.

## Reuse targets

- `fixtures/weighted_benchmark_scenario_pack_v0.toml`
- `src/benchmark_scenario_pack.rs`
- `tests/weighted_benchmark_scenario_pack_v0.rs`
- `tests/weighted_benchmark_capture_v0.rs`
- `examples/capture_benchmark_report.rs`
- `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`
- `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json`

## Verification

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- weighted dijkstra`
- `cargo run --example capture_benchmark_report -- weighted astar`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
