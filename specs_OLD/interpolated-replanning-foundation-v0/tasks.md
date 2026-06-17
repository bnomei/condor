# Tasks -- interpolated-replanning-foundation-v0

Meta:
- Spec: interpolated-replanning-foundation-v0 -- sibling float/interpolated
  replanning surface before `field-d-star-v0`
- Depends on:
  - dynamic-replanning-foundation-v0
  - d-star-lite-v0
- Global scope:
  - specs/interpolated-replanning-foundation-v0/
  - src/
  - fixtures/
  - examples/
  - tests/
  - docs/

## In Progress

- (none)

## Blocked

- (none)

## Todo

- (none)

## Done

- [x] T001: add the dedicated interpolated replanning contract with float-cost
  request/result/path types and explicit coexistence with the current integer
  replanning lane (owner: worker:codex) (scope: src/replanning.rs, src/, src/lib.rs) (depends: -)
  - Covers: R001, R002, R005, R006, R007
  - Verification_mode: mayor
  - Started_at: 2026-03-15T19:55:26Z
  - Finished_at: 2026-03-15T20:02:45Z
  - DoD:
    - a public interpolated replanning contract exists separate from the
      current integer `GridReplanner`
    - the lane models continuous-valued endpoints and float-cost outcomes
    - the current integer replanning surface remains unchanged except for
      explicit coexistence
  - Validation:
    - cargo test --test interpolated_replanning_foundation_v0
  - Reuse_targets:
    - src/replanning.rs
    - src/any_angle.rs
    - src/polygonal.rs
    - src/search.rs
  - Read_allowlist:
    - specs/interpolated-replanning-foundation-v0/
    - specs/dynamic-replanning-foundation-v0/
    - specs/d-star-lite-v0/
    - specs/any-angle-grid-foundation-v0/
    - src/replanning.rs
    - src/any_angle.rs
    - src/polygonal.rs
    - src/search.rs
    - docs/correctness-oracle-v0.md
  - Escalate_if:
    - the smallest honest contract still requires mutating the current integer
      replanning API in place
    - more than one incompatible interpolated evaluation model is required to
      make the lane coherent
- [x] T002: add deterministic interpolated replanning fixtures and a distinct
  capture/report surface so the widened lane is judged honestly before
  `field-d-star-v0` (owner: worker:codex) (scope: fixtures/, examples/, tests/, docs/) (depends: T001)
  - Covers: R003, R004, R006, R007
  - Verification_mode: mayor
  - Started_at: 2026-03-15T20:02:45Z
  - Finished_at: 2026-03-15T20:02:45Z
  - DoD:
    - repo-tracked interpolated replanning traces exist with float-cost or
      no-path expectations on tiny hand-auditable grids
    - capture/reporting distinguishes integer and interpolated replanning
      surfaces explicitly
    - docs keep `field-d-star-v0` deferred until this foundation lands
  - Validation:
    - cargo test --test interpolated_replanning_foundation_v0
    - cargo run --example capture_replan_report -- interpolated-foundation
    - cargo clean
    - cargo fmt --all
    - cargo clippy --all-targets --all-features -- -D warnings
  - Reuse_targets:
    - fixtures/replan_trace_pack_v0.toml
    - examples/capture_replan_report.rs
    - tests/dynamic_replanning_v0.rs
    - docs/correctness-oracle-v0.md
  - Read_allowlist:
    - specs/interpolated-replanning-foundation-v0/
    - specs/dynamic-replanning-foundation-v0/
    - specs/d-star-lite-v0/
    - fixtures/replan_trace_pack_v0.toml
    - examples/capture_replan_report.rs
    - tests/dynamic_replanning_v0.rs
    - docs/correctness-oracle-v0.md
    - docs/grand-plan-v1.md
  - Escalate_if:
    - the interpolated lane cannot be judged honestly without first widening
      the shared correctness baseline again
    - capture/reporting requires mutating the current integer trace contract
      rather than adding a distinct interpolated surface
