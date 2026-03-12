# Design -- weighted-correctness-fixture-pack-v0

## Summary

Treat the current weighted correctness surface as two layers:

- `tests/weighted_cost_fixture_pack_v0.rs` stays the tier-0 weighted toy oracle
  surface for cheaper-detour, chokepoint, and no-path cases.
- `tests/weighted_correctness_fixture_pack_v0.rs` adds a manifest-backed
  weighted smoke pack over the frozen six-scenario weighted benchmark corpus.

This packet improves evaluator quality without changing any weighted search
algorithm or widening the benchmark harness again.

## Boundaries

- Do not change `fixtures/weighted_benchmark_scenario_pack_v0.toml`.
- Do not change `src/algorithms/`.
- Do not change the weighted benchmark-report schema or capture path.
- Do not require canonical step sequences for benchmark-scale weighted
  fixtures.

## Proposed Shape

- Reuse `benchmark_scenario_pack::load_weighted_scenario_pack()` to load the
  frozen weighted scenarios through the public crate surface.
- Add a dedicated integration test module that:
  - iterates over `AStar` and `Dijkstra`
  - asserts exact expected path cost for each weighted scenario
  - asserts valid 4-way traversable paths from scenario start to goal
- Keep weighted no-path coverage in the existing toy fixture pack because the
  weighted benchmark manifest intentionally contains only reachable scenarios.

## Expected Costs

The manifest-backed weighted smoke pack should freeze the current exact costs:

- `weighted-detour-7x3` -> `8`
- `weighted-gap-wall-9x9` -> `16`
- `weighted-terrain-bands-12x12` -> `41`
- `weighted-ridge-bands-24x24` -> `39`
- `weighted-warehouse-lanes-24x18` -> `43`
- `weighted-comb-trap-20x10` -> `37`

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
