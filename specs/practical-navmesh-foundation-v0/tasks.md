# Tasks -- practical-navmesh-foundation-v0

Meta:
- Spec: practical-navmesh-foundation-v0 -- shared corridor and funnel substrate
  for the practical navmesh lane
- Depends on: `navmesh-exact-mesh-adapter-v0`, `polyanya-v0`
- Global scope:
  - `docs/`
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

- [x] T003: add deterministic practical-navmesh fixtures and validation for
  corridor bends, wide portals, and equal-cost crossing choices so later
  practical families inherit a stable proof surface (owner: mayor)
  (scope: `docs/`, `fixtures/`, `tests/`) (depends: T001, T002)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R003, R004, R005
  - Verification_mode: mayor
  - DoD:
    - starter fixtures exercise corridor-specific semantics that the current
      exact pack does not cover
    - tests validate the shared corridor/funnel substrate directly
    - docs state that Channel Search, TA*, TRA*, and off-mesh links remain
      deferred
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `fixtures/navmesh_pack_v0.toml`
    - `tests/navmesh_exact_search_contract_v0.rs`
    - `docs/continuous-competitor-portfolio-v0.md`
  - Escalate_if:
    - corridor/funnel correctness cannot be expressed honestly without a
      broader navmesh benchmark/corpus packet first

- [x] T002: extract a shared funnel/string-pulling utility and rehome the
  current tautening behavior from `Polyanya` onto that reusable surface
  (owner: mayor) (scope: `src/`) (depends: T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R002, R004
  - Verification_mode: mayor
  - DoD:
    - a shared funnel/string-pulling utility exists for legal corridors
    - `Polyanya` can reuse the shared utility instead of keeping a private
      tautening pass
    - the packet adds no new concrete practical navmesh algorithm
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/polyanya.rs`
    - `tests/polyanya_v0.rs`
  - Escalate_if:
    - exact and practical corridor semantics diverge enough that one shared
      funnel surface would be misleading

- [x] T001: add reusable navmesh corridor and portal infrastructure on top of
  the exact adapter surface so later practical families can operate on shared
  corridor data instead of algorithm-private geometry (owner: mayor)
  (scope: `src/`) (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R004
  - Verification_mode: mayor
  - DoD:
    - corridor/portal infrastructure is public and reusable
    - the current navmesh exact-search contract stays compatible
    - corridor extraction does not remain hidden inside `Polyanya`
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/navmesh.rs`
    - `src/polyanya.rs`
  - Escalate_if:
    - reusable corridor extraction requires further widening of the exact
      adapter packet before practical substrate work can begin honestly
