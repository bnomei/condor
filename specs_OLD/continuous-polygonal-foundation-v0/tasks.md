# Tasks -- continuous-polygonal-foundation-v0

Meta:
- Spec: continuous-polygonal-foundation-v0 -- bounded polygon-scene API,
  starter corpus, and oracle substrate
- Depends on: `path-validation-helpers-v0`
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

- [x] T001: add public bounded polygon-scene foundation types and a
  manifest-backed loader for deterministic continuous fixtures (owner: codex)
  (scope: `src/`, `fixtures/`) (depends: -)
  - Covers: R001, R002, R003, R003A, R007
  - Verification_status: passed
  - Validation: `cargo test`

- [x] T002: add starter polygonal toy scenes with exact-cost and no-path
  oracle metadata (owner: codex) (scope: `fixtures/`, `tests/`) (depends:
  T001)
  - Covers: R002, R003, R004, R005A, R007
  - Verification_status: passed
  - Validation: `cargo test`

- [x] T003: add test-local polygonal validation helpers and an integration pack
  that validates scene invariants plus oracle metadata without implementing a
  continuous pathfinder yet (owner: codex) (scope: `tests/`) (depends: T001,
  T002)
  - Covers: R004, R005, R005A, R006, R007
  - Verification_status: passed
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
