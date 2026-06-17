# Tasks -- tra-star-waypoint-database-static-v0

Meta:
- Spec: tra-star-waypoint-database-static-v0 -- Static prepared `TRA*` waypoint-database policy descendant
- Depends on:
  - prepared-navmesh-foundation-v0
  - tra-star-v0
  - tra-star-portal-transition-cache-v0
- Global scope:
  - specs/tra-star-waypoint-database-static-v0/
  - src/algorithms/tra_star.rs
  - src/navmesh/prepared.rs
  - src/lib.rs
  - tests/
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - specs/_handoff.md
  - loops/_handoff.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded static waypoint-database construction policy with rebuild-only invalidation for prepared `TRA*` (owner: worker:codex) (scope: src/algorithms/tra_star.rs, src/navmesh/prepared.rs, src/lib.rs, tests/, examples/capture_benchmark_report.rs, benches/baseline.rs) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Add exactly one prepared waypoint-database descendant policy. Build waypoints deterministically at prepare-time from existing prepared portal/connectivity surfaces, keep invalidation rebuild-only for static navmesh, and preserve existing invalid/no-path/query semantics. Do not widen into lazy insertion, adaptive eviction, cross-query family rebundling, or mesh-repartitioning substrate work.
  - Read_allowlist: specs/tra-star-waypoint-database-static-v0/, specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, src/navmesh/, src/algorithms/tra_star.rs, tests/, fixtures/navmesh_benchmark_pack_v0.toml, examples/capture_benchmark_report.rs, benches/baseline.rs
  - Reuse_targets: src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/algorithms/tra_star.rs, examples/capture_benchmark_report.rs, benches/baseline.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: one public static prepared waypoint-database policy exists, invalidation is rebuild-only, deterministic query semantics are preserved, and bounded preprocess/query benchmark-report evidence is captured on the current navmesh pack.
  - Validation: cargo test --test tra_star_waypoint_database_static_v0; cargo bench --bench baseline -- tra-star; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires new substrate/public contract changes, needs dynamic-navmesh invalidation semantics, or requires selecting among multiple waypoint policy variants.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-15T18:20:40Z
  - Completed_at: 2026-03-15T18:20:40Z
  - Completion note: Landed one static prepared `TRA*` waypoint-database descendant that builds deterministic waypoint entries from prepared portal connectivity at preprocess time and uses rebuild-only invalidation by construction on immutable prepared artifacts.
  - Validation result: `cargo test --test tra_star_waypoint_database_static_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done
