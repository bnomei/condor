# Program handoff

Last updated: 2026-03-11T16:06:28Z

## Current focus
- No spec tasks are currently reserved. `rectangular-symmetry-reduction-v0` is emitted and preferred for the current 4-way contract, while `jump-point-search-v0` remains emitted but deferred.
- Execution mode: adaptive (cap: 1, bundle depth: 1)

## Reservations
- (none)

## In progress tasks
- (none)

## Pending verification
- `scenario-pack-manifest-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R005, R006
- `scenario-pack-manifest-v0/T002`: mayor verification passed
  - Covers: R003, R004, R005, R006
- `benchmark-report-schema-v0/T001`: mayor verification passed
  - Covers: R001, R003, R005, R006
- `benchmark-report-schema-v0/T002`: mayor verification passed
  - Covers: R001, R002, R004, R005, R006, R007
- `astar-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004
- `astar-v0/T002`: mayor verification passed
  - Covers: R001, R005
- `algorithm-comparison-benchmark-v0/T001`: mayor verification passed
  - Covers: R001, R002, R004
- `algorithm-comparison-benchmark-v0/T002`: mayor verification passed
  - Covers: R002, R003, R004, R005
- `bidirectional-bfs-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `bidirectional-bfs-v0/T002`: mayor verification passed
  - Covers: R001, R002, R004, R007
- `bidirectional-bfs-v0/T003`: mayor verification passed
  - Covers: R006, R007
- `path-validation-helpers-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004
- `path-validation-helpers-v0/T002`: mayor verification passed
  - Covers: R005

## Blockers
- (none)

## Next ready tasks
- `rectangular-symmetry-reduction-v0/T001`: implement `RectangularSymmetryReduction` for the current uniform-cost 4-way grid and export it through the crate surface
- `rectangular-symmetry-reduction-v0/T002`: extend the shared correctness fixture pack to cover `RectangularSymmetryReduction`
- `rectangular-symmetry-reduction-v0/T003`: extend the baseline benchmark/report flow to capture `rectangular-symmetry-reduction`

## Notes
- `correctness-fixture-pack-v0` was emitted from `correctness-oracle-matrix/C001`.
- `correctness-fixture-pack-v0` is implemented and validated through `tests/correctness_fixture_pack_v0.rs`.
- `scenario-pack-manifest-v0` is implemented and validated through `fixtures/benchmark_scenario_pack_v0.toml` and the manifest-backed `benches/baseline.rs`.
- `benchmark-report-schema-v0` is implemented and validated through `benches/scenario_pack.rs`, `examples/capture_benchmark_report.rs`, and `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`.
- `astar-v0` is implemented and validated through `src/algorithms/astar.rs` plus the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`.
- `algorithm-comparison-benchmark-v0` is implemented and validated through the multi-algorithm `benches/baseline.rs`, the parameterized `examples/capture_benchmark_report.rs`, and the paired BFS/A* report artifacts in `artifacts/benchmark-reports/`.
- `bidirectional-bfs-v0` is implemented and validated through `src/algorithms/bidirectional_bfs.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`.
- `path-validation-helpers-v0` is implemented and validated through `tests/support/mod.rs` plus the refactored `tests/correctness_fixture_pack_v0.rs`.
- `jump-point-search-v0` was emitted from `pathfinding-algorithm-bakeoff/C013`, but it is now deferred for the current 4-way contract after a follow-up primary-source feasibility review.
- `rectangular-symmetry-reduction-v0` was emitted from `pathfinding-algorithm-bakeoff/C014` after primary-source review showed a cleaner fit with the current 4-connected rooms/corridors contract than direct Jump Point Search implementation.
