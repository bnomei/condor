# Tasks -- tra-star-waypoint-database-two-tier-lru-v0

Meta:
- Spec: tra-star-waypoint-database-two-tier-lru-v0 -- Fixed-capacity two-tier segmented-LRU waypoint retention descendant for prepared `TRA*`
- Depends on:
  - prepared-navmesh-foundation-v0
  - tra-star-v0
  - tra-star-portal-transition-cache-v0
  - tra-star-waypoint-database-static-v0
  - tra-star-waypoint-database-lazy-query-v0
  - tra-star-waypoint-database-adaptive-lru-v0
- Global scope:
  - specs/tra-star-waypoint-database-two-tier-lru-v0/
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

- [x] T001: Implement one bounded fixed-capacity two-tier segmented-LRU waypoint retention policy for prepared `TRA*` (owner: worker:codex) (scope: src/algorithms/tra_star.rs, src/navmesh/prepared.rs, src/lib.rs, tests/, examples/capture_benchmark_report.rs, benches/baseline.rs) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Add exactly one post-adaptive-LRU reuse-first descendant with fixed-capacity two-tier segmented-LRU retention (`probation` + `protected`) for prepared `TRA*`. Reuse existing prepared portal/connectivity surfaces and preserve deterministic invalid/no-path/path-endpoint semantics. Do not widen into scored policy controls, broader multi-tier family variants, hybrid bundles, substrate changes, or non-practical-navmesh work.
  - Read_allowlist: specs/tra-star-waypoint-database-two-tier-lru-v0/, specs/tra-star-waypoint-database-adaptive-lru-v0/, specs/tra-star-waypoint-database-lazy-query-v0/, specs/tra-star-waypoint-database-static-v0/, specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, src/navmesh/, src/algorithms/tra_star.rs, tests/, fixtures/navmesh_benchmark_pack_v0.toml, examples/capture_benchmark_report.rs, benches/baseline.rs
  - Reuse_targets: src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/algorithms/tra_star.rs, examples/capture_benchmark_report.rs, benches/baseline.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: one fixed-capacity two-tier segmented-LRU waypoint retention policy exists for prepared `TRA*`, semantics parity is preserved for invalid/no-path/path endpoints, and bounded preprocess/query benchmark-report evidence is captured on current navmesh surfaces.
  - Validation: cargo test --test tra_star_waypoint_database_two_tier_lru_v0; cargo bench --bench baseline -- tra-star; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires scored eviction controls, requires substrate/public contract widening, or forces cross-family rebundling.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-15T19:11:51Z
  - Completed_at: 2026-03-15T19:21:37Z
  - Completion note: Landed one fixed-capacity segmented two-tier (`probation` + `protected`) waypoint-retention descendant for prepared `TRA*`, preserving deterministic invalid/no-path/path endpoint semantics while reusing landed prepared portal/connectivity surfaces.
  - Validation result: `cargo test --test tra_star_waypoint_database_two_tier_lru_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-15; follow-on tasks remain deferred outside this packet.
