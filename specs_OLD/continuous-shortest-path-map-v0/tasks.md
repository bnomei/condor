# Tasks -- continuous-shortest-path-map-v0

Meta:
- Spec: continuous-shortest-path-map-v0 -- first repeated-query exact polygonal
  family on the raw polygon-scene contract
- Depends on: `continuous-polygonal-foundation-v0`,
  `visibility-graph-v0`, `topological-fracture-search-v0`,
  `continuous-algorithm-comparison-benchmark-v0`
- Global scope:
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003: add deterministic repeated-query integration coverage using the
  current polygon-scene substrate plus at least one multi-goal reuse case
  (owner: mayor) (scope: `tests/`) (depends: T001, T002)
  - Started: `2026-03-13T08:39:24Z`
  - Completed: `2026-03-13T08:40:47Z`
  - Covers: R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - the widened polygon-scene substrate is exercised through the new
      source-rooted exact surface
    - at least one test proves the preprocessed state is reused across
      multiple goal queries
    - the packet introduces no new benchmark/report or navmesh work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/continuous_polygonal_foundation_v0.rs`
    - `tests/visibility_graph_v0.rs`
    - `tests/topological_fracture_search_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - deterministic repeated-query correctness cannot be expressed honestly on
      the current polygon-scene fixture/oracle surface

- [x] T002: implement the first bounded exact shortest-path-map / continuous
  Dijkstra descendant for static polygon scenes on the current raw polygon
  substrate (owner: mayor) (scope: `src/`) (depends: T001)
  - Started: `2026-03-13T08:38:20Z`
  - Completed: `2026-03-13T08:39:24Z`
  - Covers: R002, R003, R004, R006
  - Verification_mode: mayor
  - DoD:
    - the implementation preprocesses one scene/source pair and answers
      multiple exact goal queries
    - reachable queries return valid exact polylines and Euclidean cost
    - blocked separator queries return explicit no-path
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/visibility_graph.rs`
    - `src/topological_fracture_search.rs`
    - `docs/continuous-competitor-portfolio-v0.md`
  - Escalate_if:
    - exact repeated-query behavior needs a new polygon-scene corpus or oracle
      contract before a bounded first packet is honest

- [x] T001: add a dedicated source-rooted continuous shortest-path-map public
  surface without modifying the existing grid `Pathfinder` trait or the
  one-shot `PolygonPathfinder` contract (owner: mayor) (scope: `src/`)
  (depends: -)
  - Started: `2026-03-13T08:33:58Z`
  - Completed: `2026-03-13T08:38:20Z`
  - Covers: R001, R002, R006
  - Verification_mode: mayor
  - DoD:
    - the crate exposes a reusable source-preprocessed continuous surface
    - the new surface remains separate from grid and one-shot polygon search
      contracts
    - the packet introduces no navmesh or benchmark schema work
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/continuous.rs`
    - `src/polygonal.rs`
    - `src/visibility_graph.rs`
  - Escalate_if:
    - the packet requires redesign of the existing one-shot continuous
      contract before a bounded repeated-query surface can exist
