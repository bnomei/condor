# Tasks — ta-star-v0

Meta:
- Spec: ta-star-v0 — TA*
- Depends on:
  - channel-search-v0
- Global scope:
  - specs/ta-star-v0/
  - src/algorithms/ta_star.rs
  - src/algorithms/channel_search.rs
  - src/algorithms/mod.rs
  - src/lib.rs
  - src/navmesh/mod.rs
  - src/navmesh/corridor.rs
  - src/navmesh/funnel.rs
  - tests/ta_star_v0.rs
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json

## In Progress

## Blocked

## Todo

- [ ] T002: Validate, clean, and close the packet (owner: mayor) (scope: specs/ta-star-v0/tasks.md, specs/_handoff.md, loops/_handoff.md) (depends: T001)
  - Covers: -
  - Context: Close the packet only after the worker result is validated and the control-plane surfaces record the narrowing decision separately from the broader pragmatic-navmesh family.
  - Verification_mode: mayor
  - DoD: validation evidence is recorded, the task ledger is closed consistently, and the follow-on recommendation remains `TRA*` or heavier acceleration only after `ta-star-v0` lands cleanly.
  - Validation: cargo clean; cargo test --test ta_star_v0; cargo bench --bench baseline 'ta-star/navmesh/starter-exact-detour/starter-l-bend-corner'; cargo run --example capture_benchmark_report -- navmesh ta-star; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the worker reports blocked-spec, unrelated repository breakage prevents a clean `fmt` or `clippy`, or the landing would require reopening the practical-navmesh family packet.

## Done

- [x] T001: Implement the bounded `TA*` descendant and deterministic coverage (owner: mayor) (scope: src/algorithms/ta_star.rs, src/algorithms/channel_search.rs, src/algorithms/mod.rs, src/lib.rs, src/navmesh/mod.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, tests/ta_star_v0.rs, examples/capture_benchmark_report.rs, benches/baseline.rs, artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json) (depends: -)
  - Covers: R001, R002, R003, R004, R005, R006, R007
  - Context: Implement `TA*` only as the next pragmatic navmesh descendant: static navmesh, current-query repeated refinement, deterministic stop rule, reuse-first geometry, no `TRA*`, and no offline or persistent preprocessing-heavy acceleration.
  - Read_allowlist: specs/ta-star-v0/, specs/channel-search-v0/, src/algorithms/channel_search.rs, src/navmesh/, src/polyanya.rs, tests/channel_search_v0.rs, tests/practical_navmesh_v0.rs, fixtures/navmesh_benchmark_pack_v0.toml, docs/grand-plan-v1.md, docs/continuous-competitor-portfolio-v0.md
  - Reuse_targets: src/algorithms/channel_search.rs, src/navmesh/mod.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/polyanya.rs, tests/channel_search_v0.rs, tests/practical_navmesh_v0.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: `TAStar` exists as the bounded descendant, is exported, stays query-local, reuses the current navmesh substrate, and lands deterministic correctness or report coverage without widening to `TRA*` or preprocessing-heavy acceleration.
  - Validation: cargo test --test ta_star_v0; cargo bench --bench baseline 'ta-star/navmesh/starter-exact-detour/starter-l-bend-corner'; cargo run --example capture_benchmark_report -- navmesh ta-star
  - Escalate if: bounded repeated refinement cannot be expressed without cross-query state or offline preprocessing; required reuse forces edits outside scope; current benchmark or report entry points cannot host `ta-star` without a new control-plane packet; the chosen refinement policy is no longer distinguishable from `TRA*` or a rebundled family rollout.
  - Verification_mode: mayor
  - Verification_status: passed
  - Started_at: 2026-03-15T14:43:31+00:00
  - Recovered_from_owner: worker:019cf1f3-b3df-78a0-8ca5-56a87efb7ab4
  - Recovered_at: 2026-03-15T14:47:00+00:00
  - Completed_at: 2026-03-15T14:56:30+00:00
  - Completion note: Recovered the packet after the reserved worker stalled, implemented `TAStar` as query-local repeated refinement over the existing channel corridor, wired navmesh benchmark capture, and generated the bounded benchmark artifact.
  - Validation result: `cargo test --test ta_star_v0` passed with 4 tests; `cargo bench --bench baseline 'ta-star/navmesh/starter-exact-detour/starter-l-bend-corner'` produced Criterion estimates; `cargo run --example capture_benchmark_report -- navmesh ta-star` emitted `artifacts/benchmark-reports/ta-star-navmesh-benchmark-pack-v0-alpha.json`.
  - Implemented_by: mayor
  - Verified_by: mayor

- [x] T002: Validate, clean, and close the packet (owner: mayor) (scope: specs/ta-star-v0/tasks.md, specs/_handoff.md, loops/_handoff.md) (depends: T001)
  - Covers: -
  - Context: Close the packet only after the worker result is validated and the control-plane surfaces record the narrowing decision separately from the broader pragmatic-navmesh family.
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: validation evidence is recorded, the task ledger is closed consistently, and the follow-on recommendation remains `TRA*` or heavier acceleration only after `ta-star-v0` lands cleanly.
  - Validation: cargo clean; cargo test --test ta_star_v0; cargo bench --bench baseline 'ta-star/navmesh/starter-exact-detour/starter-l-bend-corner'; cargo run --example capture_benchmark_report -- navmesh ta-star; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: the worker reports blocked-spec, unrelated repository breakage prevents a clean `fmt` or `clippy`, or the landing would require reopening the practical-navmesh family packet.
  - Started_at: 2026-03-15T14:56:30+00:00
  - Completed_at: 2026-03-15T14:56:30+00:00
  - Completion note: Closed the packet after interleaving `cargo clean`, running the targeted test and narrow benchmark capture, and completing repo-required `fmt` and `clippy`.
  - Validation result: `cargo clean`, `cargo test --test ta_star_v0`, `cargo bench --bench baseline 'ta-star/navmesh/starter-exact-detour/starter-l-bend-corner'`, `cargo run --example capture_benchmark_report -- navmesh ta-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` completed successfully.
  - Implemented_by: mayor
  - Verified_by: mayor
