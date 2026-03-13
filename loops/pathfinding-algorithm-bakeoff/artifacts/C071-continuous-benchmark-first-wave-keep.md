# C071 Continuous Benchmark First Wave Keep

Captured for `pathfinding-algorithm-bakeoff/C071`.

## Hypothesis

If the first continuous benchmark/report packet lands cleanly for
`VisibilityGraph` and `TopologicalFractureSearch` on the same polygon-scene
pack, then the repo will have an honest benchmark baseline for the current
exact continuous pair and can reopen continuous selection from measured
evidence instead of pre-benchmark portfolio guesses.

## Validation

- inspect `specs/continuous-algorithm-comparison-benchmark-v0/requirements.md`
- inspect `specs/continuous-algorithm-comparison-benchmark-v0/design.md`
- inspect `specs/continuous-algorithm-comparison-benchmark-v0/tasks.md`
- inspect `artifacts/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json`
- inspect `artifacts/benchmark-reports/topological-fracture-search-polygon-scene-pack-v0-alpha.json`
- inspect `artifacts/benchmark-reports/visibility-graph-vs-topological-fracture-search-polygon-scene-pack-v0-alpha.md`
- `cargo bench --bench baseline 'visibility-graph/'`
- `cargo bench --bench baseline 'topological-fracture-search/'`
- `cargo run --example capture_benchmark_report -- continuous visibility-graph`
- `cargo run --example capture_benchmark_report -- continuous topological-fracture-search`
- `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/visibility-graph-polygon-scene-pack-v0-alpha.json artifacts/benchmark-reports/topological-fracture-search-polygon-scene-pack-v0-alpha.json artifacts/benchmark-reports/visibility-graph-vs-topological-fracture-search-polygon-scene-pack-v0-alpha.md`
- `cargo test --test continuous_benchmark_capture_v0 --test continuous_benchmark_comparison_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Implemented surface:

- extended the shared benchmark-report support so cross-algorithm validation
  compares scenario shape while treating `benchmark_id` as algorithm-scoped
- added the first continuous comparison regression coverage so the pairwise
  renderer accepts exact continuous reports and preserves epsilon-safe
  path-cost checks
- captured canonical continuous report artifacts for `VisibilityGraph` and
  `TopologicalFractureSearch` plus the first pairwise comparison markdown

Key evidence:

- `VisibilityGraph` is faster on `6/6` polygon scenes in the current frozen
  pack
- exact path-result consistency holds on `6/6` scenes between the two
  continuous algorithms
- `TopologicalFractureSearch` visits fewer reachable nodes on several detour
  scenes, but that lower search count does not overcome its higher current
  implementation overhead on the present six-scene evaluator

## Decision

- Keep `continuous-algorithm-comparison-benchmark-v0`.
- Mark the continuous lane as having its first canonical benchmark/report
  wave.
- Shift the next continuous selection toward the repeated-query exact branch
  before navmesh-specific families are opened.
