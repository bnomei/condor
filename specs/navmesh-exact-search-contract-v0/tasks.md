# Tasks -- navmesh-exact-search-contract-v0

Meta:
- Spec: navmesh-exact-search-contract-v0 -- exact-search contract and oracle
  surface for the deterministic navmesh lane
- Depends on: `navmesh-foundation-v0`
- Global scope:
  - `src/`
  - `fixtures/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003: add deterministic integration coverage and reusable navmesh
  path-validity helpers for future exact navmesh algorithms on the widened
  starter pack (owner: mayor) (scope: `tests/`) (depends: T001, T002)
  - Started: `2026-03-13T09:08:44Z`
  - Completed: `2026-03-13T09:22:19Z`
  - Covers: R004, R005
  - Verification_mode: mayor
  - DoD:
    - tests prove exact reachable-oracle loading and no-path loading on the
      widened starter pack
    - tests expose reusable navmesh path-validity assertions for the first
      exact navmesh algorithm packet
    - the packet still excludes Polyanya and benchmark-wave work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/navmesh_foundation_v0.rs`
    - `tests/continuous_shortest_path_map_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - reusable navmesh path validation cannot be expressed honestly before a
      first algorithm packet exists

- [x] T002: widen the starter navmesh fixture/oracle surface to support exact
  reachable oracles plus deterministic no-path cases instead of
  reachability-only expectations (owner: mayor) (scope: `src/`,
  `fixtures/`) (depends: T001)
  - Started: `2026-03-13T09:08:44Z`
  - Completed: `2026-03-13T09:22:19Z`
  - Covers: R003, R004, R006
  - Verification_mode: mayor
  - DoD:
    - the starter navmesh pack tracks exact-path or no-path semantics
    - invalid oracle metadata, invalid witness paths, and outside-coverage
      endpoints are rejected during fixture validation
    - the widened starter pack includes at least one non-trivial exact-path
      case beyond a same-corridor straight-line query
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `fixtures/navmesh_pack_v0.toml`
    - `fixtures/polygon_scene_pack_v0.toml`
    - `src/navmesh.rs`
    - `src/polygonal.rs`
  - Escalate_if:
    - honest exact navmesh oracles require a broader corpus/benchmark packet
      before the first exact navmesh algorithm can be specified

- [x] T001: add the dedicated exact navmesh search entrypoint without
  modifying the current grid `Pathfinder` trait or the raw polygon-scene
  `PolygonPathfinder` contract (owner: mayor) (scope: `src/`) (depends: -)
  - Started: `2026-03-13T09:08:44Z`
  - Completed: `2026-03-13T09:22:19Z`
  - Covers: R001, R002, R006
  - Verification_mode: mayor
  - DoD:
    - the crate exposes a stable navmesh algorithm-facing entrypoint on the
      current deterministic `Navmesh` substrate
    - the surface preserves continuous polyline semantics with exact `f64`
      path cost and explicit no-path outcomes
    - the packet introduces no Polyanya or benchmark/report work
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/continuous.rs`
    - `src/navmesh.rs`
    - `src/shortest_path_map.rs`
  - Escalate_if:
    - the smallest honest navmesh contract requires a broad continuous result
      refactor before any algorithm packet can land
