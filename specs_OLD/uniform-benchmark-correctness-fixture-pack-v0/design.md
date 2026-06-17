# Design -- uniform-benchmark-correctness-fixture-pack-v0

## Summary

Treat the current uniform correctness surface as two layers:

- `tests/correctness_fixture_pack_v0.rs` stays the tier-0 uniform toy oracle
  surface for unique-path, multi-shortest-path, chokepoint, and no-path cases.
- `tests/uniform_benchmark_correctness_fixture_pack_v0.rs` adds a
  manifest-backed smoke pack over the frozen five-scenario uniform benchmark
  corpus.

This packet improves evaluator quality for the uniform lane without changing
any search algorithm or widening the benchmark harness.

## Boundaries

- Do not change `fixtures/benchmark_scenario_pack_v0.toml`.
- Do not change `src/algorithms/`.
- Do not change the uniform benchmark-report schema or capture path.
- Do not require canonical step sequences for benchmark-scale uniform
  fixtures.

## Proposed Shape

- Reuse `benchmark_scenario_pack::load_scenario_pack()` to load the frozen
  uniform scenarios through the public crate surface.
- Add a dedicated integration test module that:
  - iterates over every current public uniform-capable pathfinder:
    `Bfs`, `Dijkstra`, `AStar`, `BidirectionalBfs`, `JumpPointSearch`, and
    `RectangularSymmetryReduction`
  - asserts exact expected path cost for each uniform scenario
  - asserts valid 4-way traversable paths from scenario start to goal
- Keep no-path coverage in the existing toy fixture pack because the uniform
  benchmark manifest intentionally contains only reachable scenarios.

## Expected Costs

The manifest-backed uniform smoke pack should freeze the current exact costs:

- `corpus-density-96` -> `190`
- `corpus-rooms-84x60` -> `400`
- `corpus-warehouse-96x64` -> `158`
- `corpus-gap-wall-128` -> `254`
- `stress-comb-80x48` -> `79`

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
