# Tasks -- polyanya-v0

Meta:
- Spec: polyanya-v0 -- first dependency-backed exact online navmesh pathfinder
  on the reusable exact navmesh contract
- Depends on: `navmesh-foundation-v0`, `navmesh-exact-search-contract-v0`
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

- [x] T003: add deterministic integration coverage for `Polyanya` on the
  starter exact navmesh pack using the reusable navmesh path-validity helpers
  (owner: mayor) (scope: `tests/`) (depends: T001, T002)
  - Started: `2026-03-13T09:26:31Z`
  - Completed: `2026-03-13T09:37:08Z`
  - Covers: R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - the starter exact navmesh pack is exercised end-to-end through `Polyanya`
    - exact-cost and no-path semantics are asserted deterministically
    - the packet introduces no benchmark/report work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/navmesh_exact_search_contract_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - the starter exact navmesh evaluator still lacks the semantics needed to
      judge the first `Polyanya` packet honestly

- [x] T002: implement the bounded dependency-backed exact `Polyanya` baseline
  and path reconstruction for the starter deterministic navmesh pack,
  including disconnected no-path handling (owner: mayor) (scope: `src/`)
  (depends: T001)
  - Started: `2026-03-13T09:26:31Z`
  - Completed: `2026-03-13T09:37:08Z`
  - Covers: R002, R003, R004, R006
  - Verification_mode: mayor
  - DoD:
    - reachable starter fixtures return exact valid polylines and exact `f64`
      cost
    - disconnected fixtures return explicit no-path
    - the implementation remains bounded to static point-agent convex navmeshes
      through a deterministic navmesh-to-mesh adapter local to this packet
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/navmesh.rs`
    - `fixtures/navmesh_pack_v0.toml`
  - Escalate_if:
    - the starter pack exposes algorithmic gaps that require a broader navmesh
      corpus or oracle packet before `Polyanya` can be bounded honestly

- [x] T001: add the first bounded `Polyanya` descendant on the exact navmesh
  contract without modifying the grid or raw polygon search contracts (owner:
  mayor) (scope: `src/`) (depends: -)
  - Started: `2026-03-13T09:26:31Z`
  - Completed: `2026-03-13T09:37:08Z`
  - Covers: R001, R002, R006
  - Verification_mode: mayor
  - DoD:
    - the crate exposes `Polyanya` as the first concrete navmesh algorithm
    - the implementation uses the reusable navmesh exact-search surface rather
      than inventing a bespoke contract
    - the packet introduces no channel-search work and no raw polygon-scene
      triangulation work
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/navmesh.rs`
    - `src/continuous.rs`
    - `src/visibility_graph.rs`
  - Escalate_if:
    - the smallest honest Polyanya packet requires redesign of the exact
      navmesh contract before any algorithm logic can land
