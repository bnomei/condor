# Tasks -- interpolated-replanning-capture-catalog-v0

Meta:
- Spec: interpolated-replanning-capture-catalog-v0 -- stable catalog for the landed interpolated replanning capture matrix
- Depends on:
  - interpolated-replanning-foundation-v0
  - moving-goal-replanning-foundation-v0
  - partial-path-replanning-foundation-v0
  - fallback-replanning-foundation-v0
  - field-d-star-v0
  - field-d-star-moving-goal-v0
  - field-d-star-partial-path-v0
  - field-d-star-fallback-v0
  - interpolated-replanning-shared-result-surface-v0
- Global scope:
  - specs/interpolated-replanning-capture-catalog-v0/
  - src/replanning_capture_catalog.rs
  - src/lib.rs
  - tests/
  - examples/
  - docs/
  - README.md
  - artifacts/replanning/
  - specs/index.md
  - specs/_handoff.md
  - loops/replanning-productization-selection/
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded catalog/export surface for the landed interpolated replanning capture matrix (owner: worker:codex) (scope: src/replanning_capture_catalog.rs, src/lib.rs, tests/, examples/, docs/, README.md, artifacts/replanning/, specs/, loops/, docs/grand-plan-v1.md) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: The interpolated replanning lane already has canonical fixed-goal, moving-goal, partial-path, and fallback capture surfaces, but those names and artifact paths are still scattered across `capture_replan_report` and docs instead of one stable catalog.
  - Read_allowlist: specs/interpolated-replanning-capture-catalog-v0/, docs/benchmark-harness-v0.md, docs/correctness-oracle-v0.md, docs/pathfinding-program.md, examples/capture_replan_report.rs, specs/index.md, specs/_handoff.md, loops/replanning-productization-selection/, loops/grand-plan-integration/, loops/_handoff.md
  - Reuse_targets: examples/capture_replan_report.rs, artifacts/benchmark-reports/, docs/benchmark-harness-v0.md
  - Autonomy: high
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: one stable interpolated replanning capture catalog exists, the export example writes a canonical JSON artifact, docs point users to it, and tests prove stable row coverage plus JSON export parsing.
  - Validation: cargo test --test interpolated_replanning_capture_catalog_v0; cargo run --example capture_interpolated_replanning_capture_catalog; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the packet requires algorithm-semantics changes, trace-pack changes, or non-replanning branch work.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T18:08:12Z
  - Completed_at: 2026-03-16T18:08:12Z
  - Completion note: Landed one bounded replanning productization packet that exposes the current interpolated capture/report matrix as a stable catalog and canonical JSON export without changing replanning semantics.
  - Validation result: cargo test --test interpolated_replanning_capture_catalog_v0, cargo run --example capture_interpolated_replanning_capture_catalog, cargo fmt --all, and cargo clippy --all-targets --all-features -- -D warnings passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: T001 completed on 2026-03-16; broader replanning follow-ons remain deferred outside this packet.
