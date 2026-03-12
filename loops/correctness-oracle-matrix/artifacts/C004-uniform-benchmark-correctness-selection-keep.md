# C004 Uniform Benchmark Correctness Selection Keep

Captured for `correctness-oracle-matrix/C004`.

## Hypothesis

Once the weighted correctness lane has manifest-backed smoke coverage and the
uniform benchmark pack is frozen, the next bounded correctness packet should be
a manifest-backed uniform benchmark smoke pack rather than leaving the uniform
benchmark lane benchmark-heavy and oracle-light.

## Validation

- inspect `docs/correctness-oracle-v0.md`
- inspect `tests/correctness_fixture_pack_v0.rs`
- inspect `fixtures/benchmark_scenario_pack_v0.toml`
- inspect `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- inspect `artifacts/benchmark-reports/astar-scenario-pack-v0-alpha.json`
- inspect `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`
- inspect `artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`
- inspect `artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Scope quality | Oracle leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| leave uniform benchmark correctness at toy-only scope | low | leaves the uniform lane benchmark-heavy and under-specified at medium fixture scale | low | rejected |
| `uniform-benchmark-correctness-fixture-pack-v0` | high | upgrades the uniform lane with exact-cost plus valid-path smoke coverage across the frozen five-scenario uniform pack | low | selected |
| broader manifest-general fixture schema | medium | potentially useful later, but larger than the current gap and not needed to strengthen the existing uniform lane now | medium | deferred |

Implemented surface:

- added `specs/uniform-benchmark-correctness-fixture-pack-v0/`
- added `tests/uniform_benchmark_correctness_fixture_pack_v0.rs`
- kept `tests/correctness_fixture_pack_v0.rs` as the uniform toy oracle
  surface, including explicit no-path coverage

The new uniform correctness pack now asserts:

- exact expected path cost for all five frozen uniform benchmark scenarios
- valid 4-way traversable paths for `Bfs`, `Dijkstra`, `AStar`,
  `BidirectionalBfs`, `JumpPointSearch`, and
  `RectangularSymmetryReduction`
- no forced canonical path shape for benchmark-scale uniform fixtures

## Decision

- Keep `uniform-benchmark-correctness-fixture-pack-v0`.
- Close the main uniform benchmark smoke-correctness gap.
- Leave broader manifest-general correctness work for a later cycle.
