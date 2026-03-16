# Tasks -- tra-star-waypoint-database-fixed-promotion-rule-v0

Meta:
- Spec: tra-star-waypoint-database-fixed-promotion-rule-v0 -- Deterministic fixed promotion rule descendant for prepared `TRA*`
- Depends on:
  - prepared-navmesh-foundation-v0
  - tra-star-v0
  - tra-star-portal-transition-cache-v0
  - tra-star-waypoint-database-static-v0
  - tra-star-waypoint-database-lazy-query-v0
  - tra-star-waypoint-database-adaptive-lru-v0
  - tra-star-waypoint-database-two-tier-lru-v0
  - tra-star-waypoint-database-cost-aware-eviction-v0
  - tra-star-waypoint-database-fixed-admission-threshold-v0
- Global scope:
  - specs/tra-star-waypoint-database-fixed-promotion-rule-v0/
  - src/algorithms/tra_star.rs
  - src/lib.rs
  - tests/
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - specs/index.md
  - specs/_handoff.md
  - loops/post-fixed-admission-threshold-selection/
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md
  - artifacts/benchmark-reports/

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded deterministic fixed promotion rule for prepared `TRA*` waypoint retention after the landed fixed-admission-threshold packet (owner: worker:codex) (scope: src/algorithms/tra_star.rs, src/lib.rs, tests/, examples/capture_benchmark_report.rs, benches/baseline.rs, specs/, loops/, docs/grand-plan-v1.md, artifacts/benchmark-reports/) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Add exactly one post-threshold reuse-first descendant with a deterministic fixed promotion rule on top of the landed fixed-admission threshold and segmented cost-aware cache shape for prepared `TRA*`. Reuse existing prepared portal/connectivity surfaces and preserve deterministic invalid/no-path/path-endpoint semantics. Keep the promotion rule fixed and concrete in this packet. Do not widen into alternate promotion families, alternate admission families, alternate scoring formulas, broader multi-tier families, hybrid bundles, substrate changes, or non-practical-navmesh work.
  - Read_allowlist: specs/tra-star-waypoint-database-fixed-promotion-rule-v0/, specs/tra-star-waypoint-database-fixed-admission-threshold-v0/, specs/tra-star-waypoint-database-cost-aware-eviction-v0/, specs/tra-star-waypoint-database-two-tier-lru-v0/, specs/tra-star-waypoint-database-adaptive-lru-v0/, specs/tra-star-waypoint-database-lazy-query-v0/, specs/tra-star-waypoint-database-static-v0/, specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, src/navmesh/, src/algorithms/tra_star.rs, tests/, fixtures/navmesh_benchmark_pack_v0.toml, fixtures/navmesh_pack_v0.toml, examples/capture_benchmark_report.rs
  - Reuse_targets: src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/algorithms/tra_star.rs, examples/capture_benchmark_report.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: one deterministic fixed promotion rule exists for prepared `TRA*`, fixed-threshold admission remains intact, semantics parity is preserved for invalid/no-path/path endpoints, the promotion rule is concretely covered by fixture-backed tests, and bounded report evidence is captured on current navmesh surfaces.
  - Validation: cargo test --test tra_star_waypoint_database_fixed_promotion_rule_v0; cargo bench --bench baseline 'tra-star-waypoint-database-fixed-promotion-rule/navmesh/starter-exact-detour/starter-l-bend-corner'; cargo run --example capture_benchmark_report -- navmesh tra-star-waypoint-database-fixed-promotion-rule artifacts/benchmark-reports/tra-star-waypoint-database-fixed-promotion-rule-navmesh-benchmark-pack-v0-alpha.json; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires new public contract/substrate changes, cannot be expressed as one fixed promotion rule on top of the landed thresholded cost-aware cache, or forces family-level policy rebundling.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T14:13:43Z
  - Completed_at: 2026-03-16T14:17:34Z
  - Completion note: Landed one bounded deterministic fixed-promotion-rule descendant for prepared `TRA*`, preserving deterministic invalid/no-path/path endpoint semantics while reusing the landed fixed-admission threshold and segmented cost-aware cache shape.
  - Validation result: `cargo test --test tra_star_waypoint_database_fixed_promotion_rule_v0`, `cargo bench --bench baseline 'tra-star-waypoint-database-fixed-promotion-rule/navmesh/starter-exact-detour/starter-l-bend-corner'`, `cargo run --example capture_benchmark_report -- navmesh tra-star-waypoint-database-fixed-promotion-rule artifacts/benchmark-reports/tra-star-waypoint-database-fixed-promotion-rule-navmesh-benchmark-pack-v0-alpha.json`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-16; follow-on tasks remain deferred outside this packet.
