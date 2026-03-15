# Tasks -- navmesh-exact-mesh-adapter-v0

Meta:
- Spec: navmesh-exact-mesh-adapter-v0 -- reusable exact adapter layer between
  the manual navmesh contract and future exact navmesh algorithms
- Depends on: `navmesh-exact-search-contract-v0`, `polyanya-v0`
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

- [x] T002: add deterministic validation that the reusable adapter preserves
  the starter exact bend semantics and remains compatible with the existing
  exact/no-path starter pack (owner: mayor) (scope: `tests/`) (depends:
  T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R002, R003, R004
  - Verification_mode: mayor
  - DoD:
    - the starter bend fixture proves legal portal-endpoint turns remain
      available while blocked non-portal continuations stay unavailable
    - the adapter is exercised through deterministic coverage that later exact
      navmesh families can reuse directly
    - the packet introduces no benchmark/report work
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/navmesh_exact_search_contract_v0.rs`
    - `tests/polyanya_v0.rs`
    - `tests/support/mod.rs`
  - Escalate_if:
    - the current starter navmesh pack is too small to validate the adapter
      semantics honestly without a broader corpus packet first

- [x] T001: extract the current exact navmesh-to-mesh adaptation logic into a
  reusable algorithm-facing surface that stays separate from both the raw
  `Navmesh` substrate and any one concrete navmesh algorithm
  (owner: mayor) (scope: `src/`) (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R002, R003
  - Verification_mode: mayor
  - DoD:
    - a reusable exact adapter module exists for the current deterministic
      manual navmesh contract
    - portal-subsegment corner semantics are preserved without hiding the
      policy inside `Polyanya`
    - the packet introduces no new concrete navmesh algorithm and no
      benchmark/report widening
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/navmesh.rs`
    - `src/polyanya.rs`
  - Escalate_if:
    - extracting the adapter would require changing the public navmesh
      exact-search contract instead of refactoring internal geometry handling
