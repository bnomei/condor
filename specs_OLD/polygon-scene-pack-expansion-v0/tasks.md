# Tasks -- polygon-scene-pack-expansion-v0

Meta:
- Spec: polygon-scene-pack-expansion-v0 -- widen the deterministic continuous
  evaluator before direct TFS implementation
- Depends on: `continuous-polygonal-foundation-v0`
- Global scope:
  - `fixtures/`
  - `tests/`

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: extend `fixtures/polygon_scene_pack_v0.toml` with at least three
  new continuous scenes that widen the geometric families behind the current
  starter pack while preserving deterministic exact-cost or explicit no-path
  oracle metadata (owner: codex) (scope: `fixtures/`) (depends: -)
  - Covers: R001, R002, R003
  - Verification_status: passed
  - Validation: `cargo test`

- [x] T002: extend the continuous integration pack to assert the expanded
  continuous manifest loads and validates through the current polygon-scene
  helper surface without introducing a continuous search algorithm (owner:
  codex) (scope: `tests/`) (depends: T001)
  - Covers: R002, R004, R005, R006
  - Verification_status: passed
  - Validation: `cargo test`; `cargo fmt --all`; `cargo clippy --all-targets --all-features -- -D warnings`
