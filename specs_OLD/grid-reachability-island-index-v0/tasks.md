# Tasks -- grid-reachability-island-index-v0

Meta:
- Spec: grid-reachability-island-index-v0 -- reusable connected-component index
  for the current 4-way grid contract
- Depends on: `-`
- Global scope:
  - `docs/`
  - `src/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T003: add disconnected-fixture coverage and short documentation so the
  reachability index becomes the canonical no-path proof surface for the
  current grid lane (owner: mayor) (scope: `docs/`, `tests/`) (depends:
  T001, T002)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R004, R005
  - Verification_mode: mayor
  - DoD:
    - disconnected grid fixtures exercise the new index and preserved
      `not_found` semantics
    - docs explain that partial paths and dynamic maintenance remain deferred
    - no benchmark-pack widening is introduced
  - Validation:
    - `cargo test`
    - `cargo fmt --all`
    - `cargo clippy --all-targets --all-features -- -D warnings`
  - Reuse_targets:
    - `tests/correctness_fixture_pack_v0.rs`
    - `tests/support/mod.rs`
    - `docs/correctness-oracle-v0.md`
  - Escalate_if:
    - the current disconnected fixtures are too weak to validate the shared
      index honestly without a separate oracle packet first

- [x] T002: integrate the reachability index as a shared disconnected-query
  precheck for current grid pathfinders without changing reachable-path
  semantics (owner: mayor) (scope: `src/`) (depends: T001)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R002, R004
  - Verification_mode: mayor
  - DoD:
    - disconnected valid start/goal pairs can short-circuit to `not_found`
    - reachable queries still return the same path and cost behavior as before
    - no algorithm duplicates the same flood-fill logic privately
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/algorithms/astar.rs`
    - `src/algorithms/bfs.rs`
    - `src/algorithms/dijkstra.rs`
  - Escalate_if:
    - integrating the precheck requires per-algorithm behavioral exceptions
      that should be factored into a separate shared helper first

- [x] T001: add a reusable grid reachability index that computes connected
  components over the current walkability contract and exposes component lookup
  plus same-island checks (owner: mayor) (scope: `src/`) (depends: -)
  - Started: `2026-03-15T11:55:42Z`
  - Completed: `2026-03-15T11:55:42Z`
  - Covers: R001, R003
  - Verification_mode: mayor
  - DoD:
    - a public reachability index exists for the current `Grid`
    - component lookup and same-island queries do not require running a full
      pathfinder
    - the new index does not change the existing `Pathfinder` trait
  - Validation:
    - `cargo test`
  - Reuse_targets:
    - `src/grid.rs`
    - `src/search.rs`
  - Escalate_if:
    - the smallest honest implementation requires redesign of the public search
      result contract
