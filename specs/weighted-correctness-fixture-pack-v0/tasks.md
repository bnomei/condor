# Tasks -- weighted-correctness-fixture-pack-v0

Meta:
- Spec: weighted-correctness-fixture-pack-v0 -- manifest-backed weighted
  correctness pack
- Depends on: `weighted-grid-and-dijkstra-v0`, `weighted-benchmark-pack-v0`,
  `path-validation-helpers-v0`
- Global scope:
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add a manifest-backed weighted correctness integration test module
  that loads the frozen weighted scenario pack through the public API and runs
  both weighted pathfinders against it (owner: codex) (scope: `tests/`)
  (depends: -)
  - Covers: R002, R004, R005
  - Verification_status: passed
  - Validation: `cargo test`

- [x] T002: freeze the expected weighted scenario costs inside the integration
  pack and assert valid-path plus exact-cost behavior without forcing canonical
  step sequences, while preserving the current weighted toy no-path coverage
  (owner: codex) (scope: `tests/`) (depends: T001)
  - Covers: R001, R002, R003, R004
  - Verification_status: passed
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
