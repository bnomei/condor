# Tasks -- topological-fracture-search-v0

Meta:
- Spec: topological-fracture-search-v0 -- first bounded continuous pathfinder
  for the polygon-scene lane
- Depends on: `continuous-polygonal-foundation-v0`,
  `polygon-scene-pack-expansion-v0`, `visibility-graph-v0`
- Global scope:
  - `src/`
  - `tests/`

## Done

- [x] T001: implement the first bounded `TopologicalFractureSearch` descendant
  for static point-agent polygon scenes using branch-and-fracture over obstacle
  perimeter chains on the existing continuous search contract (owner: mayor)
  (scope: `src/`) (depends: -)
  - Covers: R002, R003, R004, R007
  - Verification_mode: mayor
  - DoD:
    - the algorithm returns exact continuous solutions for reachable starter
      scenes in the current widened pack
    - the algorithm returns explicit no-path on boundary-separator scenes
    - the implementation remains within the bounded first-packet scope and does
      not add anytime or dynamic-update behavior
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/continuous.rs`
    - `src/polygonal.rs`
    - `src/visibility_graph.rs`
    - `docs/exp-algo.md`
  - Escalate_if:
    - the widened continuous pack exposes an algorithmic gap that requires
      additional evaluator packets before the algorithm can be bounded honestly

- [x] T002: add deterministic integration coverage for the widened polygon
  scene pack using the existing continuous helper surface plus the new
  continuous search contract and compare TFS against the same pack-level
  semantics already exercised by `VisibilityGraph` (owner: mayor) (scope:
  `tests/`) (depends: T001)
  - Covers: R001, R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - the widened polygon scene pack is exercised end-to-end through the new
      TFS surface
    - exact-cost and no-path semantics are asserted deterministically
    - the packet introduces no benchmark/report work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/continuous_polygonal_foundation_v0.rs`
    - `tests/visibility_graph_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - the test surface needs benchmark-harness changes or a broader oracle
      redesign

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)
