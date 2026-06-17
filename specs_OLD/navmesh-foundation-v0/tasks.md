# Tasks -- navmesh-foundation-v0

Meta:
- Spec: navmesh-foundation-v0 -- first deterministic navmesh substrate for the
  continuous lane
- Depends on: `continuous-polygonal-foundation-v0`,
  `continuous-shortest-path-map-v0`
- Global scope:
  - `src/`
  - `tests/`
  - `fixtures/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003: add deterministic integration coverage for navmesh validation,
  point placement, adjacency traversal, and explicit no-path semantics on the
  starter fixtures (owner: mayor) (scope: `tests/`) (depends: T001, T002)
  - Started: `2026-03-13T08:53:12Z`
  - Completed: `2026-03-13T08:54:30Z`
  - Covers: R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - tests prove invalid navmesh fixtures are rejected
    - tests prove point-location and disconnected-region semantics on the new
      substrate
    - the packet still excludes Polyanya and benchmark-wave work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/continuous_polygonal_foundation_v0.rs`
    - `tests/continuous_shortest_path_map_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - navmesh correctness cannot be expressed honestly without introducing an
      algorithm packet in the same wave

- [x] T002: add deterministic starter navmesh fixtures and loaders so the new
  substrate is testable without a geometry-generation pipeline (owner: mayor)
  (scope: `src/`, `fixtures/`) (depends: T001)
  - Started: `2026-03-13T08:52:10Z`
  - Completed: `2026-03-13T08:53:12Z`
  - Covers: R002, R003, R005, R006
  - Verification_mode: mayor
  - DoD:
    - the repo tracks a small starter navmesh fixture set
    - fixtures exercise convexity, adjacency, and disconnected-region cases
    - the packet introduces no benchmark/report work
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `fixtures/polygon_scene_pack_v0.toml`
    - `src/polygonal.rs`
  - Escalate_if:
    - honest starter fixtures require an automatic triangulation builder first

- [x] T001: add the dedicated navmesh data model, validation rules, and
  point-location/query primitives without changing the grid API or the raw
  polygon one-shot contract (owner: mayor) (scope: `src/`) (depends: -)
  - Started: `2026-03-13T08:47:58Z`
  - Completed: `2026-03-13T08:52:10Z`
  - Covers: R001, R002, R003, R004, R006
  - Verification_mode: mayor
  - DoD:
    - the crate exposes a reusable navmesh contract with convex cells and
      portal-based adjacency
    - the navmesh surface stays separate from grid and raw polygon search
      contracts
    - the packet introduces no Polyanya or automatic triangulation logic
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/polygonal.rs`
    - `src/continuous.rs`
    - `src/shortest_path_map.rs`
  - Escalate_if:
    - freezing the navmesh contract requires solving automatic triangulation
      policy in the same packet
