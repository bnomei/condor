# Program handoff

Last updated: 2026-03-11T19:59:39Z

## Current focus
- No spec tasks are currently reserved. `weighted-grid-and-dijkstra-v0` is now implemented and validated on top of the closed harness and RSR packets. The next decision point is which weighted fixture and benchmark packet should make that new problem model comparable.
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
- `rectangular-symmetry-reduction-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005, R006
- `rectangular-symmetry-reduction-v0/T002`: mayor verification passed
  - Covers: R001, R004, R007
- `rectangular-symmetry-reduction-v0/T003`: mayor verification passed
  - Covers: R008
- `jump-point-search-cardinal-pruning-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `jump-point-search-cardinal-pruning-v0/T002`: mayor verification passed
  - Covers: R001, R003, R004, R007
- `jump-point-search-cardinal-pruning-v0/T003`: mayor verification passed
  - Covers: R006, R007
- `benchmark-capture-reliability-v0/T001`: mayor verification passed
  - Covers: R001, R004, R005
- `benchmark-capture-reliability-v0/T002`: mayor verification passed
  - Covers: R002, R003, R006
- `rectangular-symmetry-reduction-materialization-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003, R004, R005
- `rectangular-symmetry-reduction-materialization-v0/T002`: mayor verification passed
  - Covers: R003, R004, R005, R006
- `rectangular-symmetry-reduction-materialization-v0/T003`: mayor verification passed
  - Covers: R006, R007
- `weighted-grid-and-dijkstra-v0/T001`: mayor verification passed
  - Covers: R001, R002, R003
- `weighted-grid-and-dijkstra-v0/T002`: mayor verification passed
  - Covers: R004, R005
- `weighted-grid-and-dijkstra-v0/T003`: mayor verification passed
  - Covers: R006, R007, R008

## Blockers
- (none)

## Next ready tasks
- (none)

## Notes
- `correctness-fixture-pack-v0` was emitted from `correctness-oracle-matrix/C001`.
- `correctness-fixture-pack-v0` is implemented and validated through `tests/correctness_fixture_pack_v0.rs`.
- `scenario-pack-manifest-v0` is implemented and validated through `fixtures/benchmark_scenario_pack_v0.toml` and the manifest-backed `benches/baseline.rs`.
- `benchmark-report-schema-v0` is implemented and validated through `benches/scenario_pack.rs`, `examples/capture_benchmark_report.rs`, and `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`.
- `astar-v0` is implemented and validated through `src/algorithms/astar.rs` plus the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`.
- `algorithm-comparison-benchmark-v0` is implemented and validated through the multi-algorithm `benches/baseline.rs`, the parameterized `examples/capture_benchmark_report.rs`, and the paired BFS/A* report artifacts in `artifacts/benchmark-reports/`.
- `bidirectional-bfs-v0` is implemented and validated through `src/algorithms/bidirectional_bfs.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/bidirectional-bfs-scenario-pack-v0-alpha.json`.
- `path-validation-helpers-v0` is implemented and validated through `tests/support/mod.rs` plus the refactored `tests/correctness_fixture_pack_v0.rs`.
- `jump-point-search-v0` was emitted from `pathfinding-algorithm-bakeoff/C013`, but it is now superseded for the current 4-way contract by `jump-point-search-cardinal-pruning-v0`, which was emitted from `C024`.
- `jump-point-search-cardinal-pruning-v0` was emitted from `pathfinding-algorithm-bakeoff/C024` and is now implemented and validated through `src/algorithms/jump_point_search.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`.
- `rectangular-symmetry-reduction-v0` is implemented and validated through `src/algorithms/rectangular_symmetry_reduction.rs`, the shared correctness fixture pack in `tests/correctness_fixture_pack_v0.rs`, and the canonical report artifact `artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`.
- `rectangular-symmetry-reduction-materialization-v0` was emitted from `pathfinding-algorithm-bakeoff/C016` after the kept hot-path refactor proved the remaining loss is dominated by repeated room-structure work rather than search-shape failure; `C017` reverted eager full-graph materialization, `C019` rejected broader decomposition-side precompute, `C020` and `C021` rejected emitter-level rewrites, `C022` rejected touched-room materialization, and `C023` kept only the inserted-endpoint adapter subset.
- `rectangular-symmetry-reduction-materialization-v0` is now implemented and validated through the materialized room-side structure in `src/algorithms/rectangular_symmetry_reduction.rs`, the refreshed canonical report artifact `artifacts/benchmark-reports/rectangular-symmetry-reduction-scenario-pack-v0-alpha.json`, and the updated pairwise comparison artifacts.
- `weighted-grid-and-dijkstra-v0` is now implemented and validated through weighted traversal-cost support in `src/grid.rs`, explicit path-cost support in `src/path.rs`, `src/algorithms/dijkstra.rs`, and the weighted toy correctness fixtures in `tests/weighted_cost_fixture_pack_v0.rs`.
- `benchmark-capture-reliability-v0` was emitted from `pathfinding-algorithm-bakeoff/C029` to harden benchmark report capture after the earlier full-suite recapture left BFS without the expected Criterion directories and required a targeted rerun.
- `benchmark-capture-reliability-v0` is now implemented and validated through `src/benchmark_capture.rs`, the hardened `examples/capture_benchmark_report.rs`, and the deterministic verification in `tests/benchmark_capture_reliability_v0.rs`.
