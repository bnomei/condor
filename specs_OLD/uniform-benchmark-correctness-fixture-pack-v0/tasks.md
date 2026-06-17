# Tasks -- uniform-benchmark-correctness-fixture-pack-v0

Meta:
- Spec: uniform-benchmark-correctness-fixture-pack-v0 -- manifest-backed
  uniform benchmark correctness pack
- Depends on: `scenario-pack-manifest-v0`, `path-validation-helpers-v0`,
  `benchmark-report-schema-v0`
- Global scope:
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add a manifest-backed uniform correctness integration test module
  that loads the frozen uniform scenario pack through the public API and runs
  every current public uniform-capable pathfinder against it (owner: codex)
  (scope: `tests/`) (depends: -)
  - Covers: R002, R004, R005
  - Verification_status: passed
  - Validation: `cargo test`

- [x] T002: freeze the expected uniform scenario costs inside the integration
  pack and assert valid-path plus exact-cost behavior without forcing canonical
  step sequences, while preserving the current toy no-path coverage in the
  starter correctness pack (owner: codex) (scope: `tests/`) (depends: T001)
  - Covers: R001, R002, R003, R004
  - Verification_status: passed
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
