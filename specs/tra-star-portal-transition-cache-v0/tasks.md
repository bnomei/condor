# Tasks -- tra-star-portal-transition-cache-v0

Meta:
- Spec: tra-star-portal-transition-cache-v0 -- Prepared `TRA*` portal-transition cache descendant
- Depends on:
  - prepared-navmesh-foundation-v0
  - tra-star-v0
- Global scope:
  - specs/tra-star-portal-transition-cache-v0/
  - src/algorithms/tra_star.rs
  - src/navmesh/prepared.rs
  - src/lib.rs
  - tests/tra_star_portal_transition_cache_v0.rs
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - specs/index.md
  - specs/_handoff.md
  - loops/_handoff.md

## In Progress

## Blocked

## Todo

- [x] T001: Implement one bounded prepared `TRA*` portal-transition cache strategy and deterministic query semantics (owner: worker:codex) (scope: src/algorithms/tra_star.rs, src/navmesh/prepared.rs, src/lib.rs, tests/tra_star_portal_transition_cache_v0.rs) (depends: -)
  - Covers: R001, R002, R003, R004, R006, R007
  - Context: Add exactly one post-`tra-star-v0` cache strategy that composes the landed prepared substrate. Reuse endpoint validation, connectivity/corridor hooks, and funnel helpers. Do not widen into waypoint databases, cache-family bundles, or mesh-repartitioning work.
  - Read_allowlist: specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, src/navmesh/, src/algorithms/tra_star.rs, tests/tra_star_v0.rs, fixtures/navmesh_benchmark_pack_v0.toml
  - Reuse_targets: src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/algorithms/tra_star.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: T002
  - DoD: one public cached prepared `TRA*` strategy exists, composes the existing prepared substrate, preserves deterministic invalid/no-path semantics, and proves bounded path-quality parity against baseline `TRA*`.
  - Validation: cargo test --test tra_star_portal_transition_cache_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementation requires changing prepared-navmesh substrate contracts, requires selecting among multiple incompatible cache/waypoint policies, or requires widening into mesh-repartitioning work.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-15T17:42:37Z
  - Completed_at: 2026-03-15T17:42:37Z
  - Completion note: Landed one public prepared `TRA*` portal-transition cache descendant that composes `PreparedTRAStar`, preserves query/no-path semantics, and reuses existing corridor and funnel substrate without opening broader cache-family or substrate work.
  - Validation result: `cargo test --test tra_star_portal_transition_cache_v0`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

- [x] T002: Add bounded preprocess/query benchmark-report coverage for the cached descendant on the existing navmesh pack (owner: worker:codex) (scope: examples/capture_benchmark_report.rs, benches/baseline.rs, tests/tra_star_portal_transition_cache_v0.rs) (depends: T001)
  - Covers: R005
  - Context: Extend only existing navmesh benchmark/report entry points for this one descendant. Keep schema and pack unchanged.
  - Read_allowlist: specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, examples/capture_benchmark_report.rs, benches/baseline.rs, src/algorithms/tra_star.rs, fixtures/navmesh_benchmark_pack_v0.toml
  - Reuse_targets: benches/baseline.rs, examples/capture_benchmark_report.rs
  - Autonomy: medium
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: cached descendant is selectable in bounded capture/benchmark paths with deterministic preprocess/query evidence on the current navmesh pack.
  - Validation: cargo test --test tra_star_portal_transition_cache_v0; cargo bench --bench baseline -- tra-star; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: honest measurement requires report-schema changes, pack changes, or family-wide leaderboard expansion.
  - Verification_mode: mayor
  - Verification_status: passed
  - Started_at: 2026-03-15T17:51:07Z
  - Completed_at: 2026-03-15T17:51:07Z
  - Completion note: Added bounded navmesh capture/benchmark support for `tra-star-portal-transition-cache` by reusing existing preprocess/query surfaces and report schema, and generated the canonical packet artifact without widening pack/schema scope.
  - Validation result: `cargo test --test tra_star_portal_transition_cache_v0` passed (3 tests); `cargo bench --bench baseline -- tra-star` passed with preprocess/query Criterion runs for `tra-star` and `tra-star-portal-transition-cache`; `cargo run --example capture_benchmark_report -- navmesh tra-star-portal-transition-cache` emitted `artifacts/benchmark-reports/tra-star-portal-transition-cache-navmesh-benchmark-pack-v0-alpha.json`; `cargo fmt --all` and `cargo clippy --all-targets --all-features -- -D warnings` passed.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

- [x] T003: Validate and close the packet (owner: mayor) (scope: specs/tra-star-portal-transition-cache-v0/tasks.md, specs/_handoff.md, loops/_handoff.md) (depends: T001, T002)
  - Covers: -
  - Context: Close only after bounded implementation and benchmark/report evidence confirm the packet stayed within this descendant's defers.
  - Read_allowlist: specs/tra-star-portal-transition-cache-v0/, specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/
  - Reuse_targets: specs/tra-star-v0/tasks.md
  - Autonomy: medium
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: validation evidence is recorded and follow-on notes keep `field-d-star-v0` and broader practical-navmesh policy families deferred.
  - Validation: cargo test --test tra_star_portal_transition_cache_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: T001 or T002 reports blocked-spec, or unrelated repo breakage prevents clean fmt/clippy closure.
  - Verification_mode: mayor
  - Verification_status: passed
  - Started_at: 2026-03-15T17:51:07Z
  - Completed_at: 2026-03-15T17:51:07Z
  - Completion note: Closed the packet after bounded implementation plus preprocess/query capture evidence landed on existing navmesh surfaces; defer stance remains unchanged for `field-d-star-v0` and broader practical-navmesh family rebundling.
  - Validation result: `cargo test --test tra_star_portal_transition_cache_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` all passed in this closure slice.
  - Implemented_by: worker:codex
  - Verified_by: worker:codex

## Done
