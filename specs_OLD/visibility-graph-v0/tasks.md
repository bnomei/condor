# Tasks -- visibility-graph-v0

Meta:
- Spec: visibility-graph-v0 -- first exact continuous comparator baseline for
  the polygon-scene lane
- Depends on: `continuous-polygonal-foundation-v0`,
  `polygon-scene-pack-expansion-v0`
- Global scope:
  - `src/`
  - `tests/`

## Done

- [x] T001: add continuous path/result types and a separate continuous
  pathfinder contract for polygon scenes without modifying the current grid
  `Pathfinder` trait or grid search types (owner: mayor) (scope: `src/`)
  (depends: -)
  - Covers: R001, R006, R007
  - Verification_mode: mayor
  - DoD:
    - the crate exposes a continuous search surface distinct from the grid
      contract
    - continuous paths and costs are represented with `Point2` and `f64`
    - no grid API or manifest contract changes are introduced
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/search.rs`
    - `src/polygonal.rs`
  - Escalate_if:
    - the packet requires redesign of the existing grid search contract

- [x] T002: implement the first bounded `VisibilityGraph` descendant for static
  point-agent polygon scenes using the current raw polygon-scene substrate
  rather than a navmesh layer (owner: mayor) (scope: `src/`) (depends: T001)
  - Covers: R002, R003, R004, R007
  - Verification_mode: mayor
  - DoD:
    - the algorithm returns exact continuous solutions for reachable scenes in
      the current widened pack
    - the algorithm returns explicit no-path on boundary-separator scenes
    - the implementation remains within the bounded first-packet scope and does
      not add TFS, shortest-path-map, or navmesh work
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/polygonal.rs`
    - `docs/continuous-competitor-portfolio-v0.md`
  - Escalate_if:
    - the widened continuous pack exposes geometry semantics that require a
      deeper evaluator or oracle redesign before a visibility baseline is
      honest

- [x] T003: add deterministic integration coverage for the widened polygon
  scene pack using the existing continuous helper surface plus the new
  continuous search contract (owner: mayor) (scope: `tests/`) (depends:
  T001, T002)
  - Covers: R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - the widened polygon scene pack is exercised end-to-end through the new
      visibility-graph surface
    - exact-cost and no-path semantics are asserted deterministically
    - the packet introduces no benchmark/report work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/continuous_polygonal_foundation_v0.rs`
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
