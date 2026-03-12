# C003 Weighted Correctness Fixture Selection Keep

Captured for `correctness-oracle-matrix/C003`.

## Hypothesis

Once weighted traversal costs, `Dijkstra`, the weighted benchmark manifest, and
the weighted `AStar` comparison lane all exist, the next bounded correctness
packet should be a manifest-backed weighted correctness pack rather than
waiting for a broader fixture schema or another algorithm packet.

## Validation

- inspect `docs/correctness-oracle-v0.md`
- inspect `tests/weighted_cost_fixture_pack_v0.rs`
- inspect `fixtures/weighted_benchmark_scenario_pack_v0.toml`
- inspect `tests/weighted_benchmark_scenario_pack_v0.rs`
- inspect `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Scope quality | Oracle leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| wait and keep weighted correctness at toy-only scope | low | leaves the weighted lane benchmark-heavy and under-specified at medium fixture scale | low | rejected |
| `weighted-correctness-fixture-pack-v0` | high | upgrades the weighted lane with exact-cost plus valid-path smoke coverage across the frozen six-scenario weighted pack | low | selected |
| broader manifest-general fixture schema | medium | potentially useful later, but larger than the current gap and not needed to strengthen the existing weighted lane now | medium | deferred |

Implemented surface:

- added `specs/weighted-correctness-fixture-pack-v0/`
- added `tests/weighted_correctness_fixture_pack_v0.rs`
- kept `tests/weighted_cost_fixture_pack_v0.rs` as the weighted toy oracle
  surface, including explicit no-path coverage

The new weighted correctness pack now asserts:

- exact expected path cost for all six frozen weighted benchmark scenarios
- valid 4-way traversable paths for `AStar` and `Dijkstra`
- no forced canonical path shape for benchmark-scale weighted fixtures

## Decision

- Keep `weighted-correctness-fixture-pack-v0`.
- Close the first weighted correctness-expansion gap.
- Leave broader manifest-general correctness work for a later cycle.
