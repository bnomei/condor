# Tasks -- tra-star-waypoint-database-fixed-demotion-rule-v0

Meta:
- Spec: tra-star-waypoint-database-fixed-demotion-rule-v0 -- Deterministic fixed demotion rule descendant for prepared `TRA*`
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
  - tra-star-waypoint-database-fixed-promotion-rule-v0
- Global scope:
  - specs/tra-star-waypoint-database-fixed-demotion-rule-v0/
  - src/algorithms/tra_star.rs
  - src/lib.rs
  - tests/
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - specs/index.md
  - specs/_handoff.md
  - loops/post-fixed-promotion-selection/
  - loops/grand-plan-integration/
  - loops/_handoff.md
  - docs/grand-plan-v1.md
  - artifacts/benchmark-reports/

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded deterministic fixed demotion rule for protected overflow in prepared `TRA*` waypoint retention after the landed fixed-promotion-rule packet (owner: worker:codex) (scope: src/algorithms/tra_star.rs, src/lib.rs, tests/, examples/capture_benchmark_report.rs, benches/baseline.rs, specs/, loops/, docs/grand-plan-v1.md, artifacts/benchmark-reports/) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Add exactly one post-promotion reuse-first descendant with a deterministic fixed demotion rule on top of the landed fixed-admission threshold, fixed two-hit promotion rule, and segmented cost-aware cache shape for prepared `TRA*`. Reuse existing prepared portal/connectivity surfaces and preserve deterministic invalid/no-path/path-endpoint semantics. Keep the demotion rule fixed and concrete in this packet. Do not widen into alternate demotion families, alternate promotion families, alternate admission families, alternate scoring formulas, broader multi-tier families, hybrid bundles, substrate changes, or non-practical-navmesh work.
  - Read_allowlist: specs/tra-star-waypoint-database-fixed-demotion-rule-v0/, specs/tra-star-waypoint-database-fixed-promotion-rule-v0/, specs/tra-star-waypoint-database-fixed-admission-threshold-v0/, specs/tra-star-waypoint-database-cost-aware-eviction-v0/, specs/tra-star-waypoint-database-two-tier-lru-v0/, specs/tra-star-waypoint-database-adaptive-lru-v0/, specs/tra-star-waypoint-database-lazy-query-v0/, specs/tra-star-waypoint-database-static-v0/, specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, src/navmesh/, src/algorithms/tra_star.rs, tests/, fixtures/navmesh_benchmark_pack_v0.toml, fixtures/navmesh_pack_v0.toml, examples/capture_benchmark_report.rs
  - Reuse_targets: src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/algorithms/tra_star.rs, examples/capture_benchmark_report.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: one deterministic fixed demotion rule exists for protected overflow in prepared `TRA*`, fixed-threshold admission and fixed promotion remain intact, semantics parity is preserved for invalid/no-path/path endpoints, protected-pressure behavior is concretely covered by a small-capacity unit test, and bounded report evidence is captured on current navmesh surfaces.
  - Validation: cargo test fixed_demotion_rule; cargo bench --bench baseline 'tra-star-waypoint-database-fixed-demotion-rule/navmesh/starter-exact-detour/starter-l-bend-corner'; cargo run --example capture_benchmark_report -- navmesh tra-star-waypoint-database-fixed-demotion-rule artifacts/benchmark-reports/tra-star-waypoint-database-fixed-demotion-rule-navmesh-benchmark-pack-v0-alpha.json; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires new public contract/substrate changes, cannot be expressed as one fixed overflow-demotion rule on top of the landed thresholded promoted cache, or forces family-level policy rebundling.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-16T14:32:48Z
  - Completed_at: 2026-03-16T14:32:48Z
  - Completion note: Landed one bounded deterministic fixed-demotion-rule descendant for prepared `TRA*`, preserving deterministic invalid/no-path/path endpoint semantics while reusing the landed fixed-admission threshold, fixed two-hit promotion rule, and segmented cost-aware cache shape.
  - Validation result: `cargo test fixed_demotion_rule`, `cargo bench --bench baseline 'tra-star-waypoint-database-fixed-demotion-rule/navmesh/starter-exact-detour/starter-l-bend-corner'`, `cargo run --example capture_benchmark_report -- navmesh tra-star-waypoint-database-fixed-demotion-rule artifacts/benchmark-reports/tra-star-waypoint-database-fixed-demotion-rule-navmesh-benchmark-pack-v0-alpha.json` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done

- Packet status: `T001` completed on 2026-03-16; follow-on tasks remain deferred outside this packet.
