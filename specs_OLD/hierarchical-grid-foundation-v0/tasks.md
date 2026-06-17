# Tasks -- hierarchical-grid-foundation-v0

Meta:
- Spec: hierarchical-grid-foundation-v0 -- preprocess/query grid hierarchy plus
  first `HPAStar` packet
- Depends on: `benchmark-atlas-foundation-v0`
- Global scope:
  - `artifacts/benchmark-reports/`
  - `docs/`
  - `examples/`
  - `fixtures/`
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003: add atlas-backed large-map evaluation and starter canonical
  artifacts that report preprocessing cost, query cost, and suboptimality
  against an exact baseline (owner: mayor) (scope:
  `artifacts/benchmark-reports/`, `docs/`, `examples/`, `fixtures/`, `tests/`)
  (depends: T001, T002)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - a larger atlas-backed hierarchy pack exists
    - evaluation reports preprocessing, query, and suboptimality metrics
    - docs state that multi-level hierarchy and HAA* remain deferred
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `docs/map-corpus-v0.md`
    - `examples/capture_benchmark_report.rs`
    - `artifacts/benchmark-reports/`
  - Escalate_if:
    - the atlas-backed larger-map corpus from `benchmark-atlas-foundation-v0`
      is still too immature to judge HPA* honestly

- [x] T002: implement single-level `HPAStar` with cluster/entrance abstraction
  and refinement back to cardinal grid paths on the current 4-way model
  (owner: mayor) (scope: `src/`) (depends: T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R002, R004, R005
  - Verification_mode: mayor
  - DoD:
    - `HPAStar` is publicly exposed on the hierarchy lane
    - queries refine back to concrete cardinal paths
    - the packet stays single-level and excludes HAA* plus dynamic updates
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - single-level refinement cannot preserve the current cardinal validators
      honestly on the chosen abstraction surface

- [x] T001: add a preprocess/query grid hierarchy contract with explicit
  builder and prepared-query types so hierarchical work no longer depends on
  the one-shot `Pathfinder` surface (owner: mayor) (scope: `src/`)
  (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R004
  - Verification_mode: mayor
  - DoD:
    - a public builder/query contract exists for hierarchical grid search
    - hierarchy construction is separate from per-query execution
    - the contract is shaped to return refined concrete paths
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/shortest_path_map.rs`
    - `src/search.rs`
  - Escalate_if:
    - the smallest honest hierarchy packet still requires a broader grid result
      surface than refined cardinal paths
