# Tasks — channel-search-v0

Meta:
- Spec: channel-search-v0 — Channel Search
- Depends on:
  - practical-navmesh-foundation-v0
- Global scope:
  - specs/channel-search-v0/
  - src/algorithms/channel_search.rs
  - src/algorithms/mod.rs
  - src/lib.rs
  - src/navmesh/
  - tests/channel_search_v0.rs
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - artifacts/benchmark-reports/channel-search-navmesh-benchmark-pack-v0-alpha.json
  - specs/index.md
  - specs/_handoff.md
  - loops/_handoff.md

## In Progress

## Blocked

## Todo

## Done

- [x] T001: Narrow the practical-navmesh family to `channel-search-v0` and reserve the worker packet (owner: mayor) (scope: specs/channel-search-v0/, specs/index.md, specs/_handoff.md, loops/_handoff.md) (depends: -)
  - Covers: -
  - Context: The broad family packet remains deferred. The next honest packet is `Channel Search` only: static navmesh, single-shot query, reuse-first geometry, no preprocessing-heavy acceleration, no `TA*`, and no `TRA*`.
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `channel-search-v0` exists as a bounded spec and the handoff surfaces record the narrowing decision.
  - Validation: spec packet created; index and handoff notes appended.
  - Escalate if: repository evidence contradicts the narrowing decision.
  - Started_at: 2026-03-15T14:04:04+00:00
  - Completed_at: 2026-03-15T14:04:04+00:00
  - Completion note: Narrowed the deferred practical-navmesh family to one concrete descendant, `channel-search-v0`, and reserved the implementation packet for a worker lease.
  - Validation result: `requirements.md`, `design.md`, and `tasks.md` created and the control-plane notes were appended.
  - Implemented_by: mayor
  - Verified_by: mayor

- [x] T002: Implement the bounded `Channel Search` descendant and deterministic coverage (owner: worker:019cf1ca-20bd-7112-b7d3-ffe30e7834b6) (scope: src/algorithms/channel_search.rs, src/algorithms/mod.rs, src/lib.rs, src/navmesh/, tests/channel_search_v0.rs, examples/capture_benchmark_report.rs, benches/baseline.rs, artifacts/benchmark-reports/channel-search-navmesh-benchmark-pack-v0-alpha.json) (depends: T001)
  - Covers: R001, R002, R003, R004, R005, R006
  - Context: First packet only: static navmesh, single-shot `Channel Search`. Reuse the existing exact adapter, corridor extraction, and funnel or string-pulling substrate. Do not add `TA*`, `TRA*`, repeated-refinement logic, or preprocessing-heavy acceleration.
  - Read_allowlist: specs/channel-search-v0/, src/, tests/, fixtures/navmesh_benchmark_pack_v0.toml, docs/grand-plan-v1.md, docs/continuous-competitor-portfolio-v0.md
  - Reuse_targets: src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/polyanya.rs, src/navmesh/adapter.rs, tests/practical_navmesh_v0.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: `ChannelSearch` exists as the bounded descendant, is exported, reuses the existing navmesh substrate, and lands deterministic correctness or report coverage without widening to `TA*` or `TRA*`.
  - Validation: cargo test --test channel_search_v0; cargo bench --bench baseline 'channel-search/navmesh/starter-exact-detour/starter-l-bend-corner'; cargo run --example capture_benchmark_report -- navmesh channel-search
  - Escalate if: reuse requires edits outside scope; current benchmark or report entry points cannot support a navmesh descendant without another control-plane packet; the bounded `Channel Search` definition is insufficient to choose one single-query search policy.
  - Started_at: 2026-03-15T14:04:04+00:00
  - Completed_at: 2026-03-15T14:17:17+00:00
  - Completion note: Landed the first pragmatic navmesh descendant as `ChannelSearch`, exported it through the algorithm surface, added targeted navmesh capture coverage, and generated the bounded benchmark report artifact.
  - Validation result: `cargo test --test channel_search_v0` passed with 4 tests; `cargo bench --bench baseline 'channel-search/navmesh/starter-exact-detour/starter-l-bend-corner'` produced Criterion estimates; `cargo run --example capture_benchmark_report -- navmesh channel-search` emitted `artifacts/benchmark-reports/channel-search-navmesh-benchmark-pack-v0-alpha.json`.
  - Implemented_by: worker:019cf1ca-20bd-7112-b7d3-ffe30e7834b6
  - Verified_by: mayor

- [x] T003: Validate, clean, and close the packet (owner: mayor) (scope: specs/channel-search-v0/tasks.md, specs/_handoff.md, loops/_handoff.md) (depends: T002)
  - Covers: -
  - Context: Close the packet only after the worker result is validated and the control-plane surfaces reflect the outcome.
  - Verification_mode: mayor
  - Verification_status: passed
  - DoD: validation evidence is recorded, `cargo clean` has been interleaved, and the task ledger plus handoff surfaces are closed consistently.
  - Validation: cargo clean; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings; targeted tests and capture commands from T002
  - Escalate if: the worker reports blocked-spec, unrelated repository breakage prevents a clean `fmt` or `clippy`, or the landing would require reopening the family packet.
  - Started_at: 2026-03-15T14:17:17+00:00
  - Completed_at: 2026-03-15T14:17:17+00:00
  - Completion note: Verified the bounded packet after interleaving `cargo clean`, closed the ledger, and preserved the next-packet recommendation separately from this implementation packet.
  - Validation result: `cargo clean`, `cargo test --test channel_search_v0`, `cargo bench --bench baseline 'channel-search/navmesh/starter-exact-detour/starter-l-bend-corner'`, `cargo run --example capture_benchmark_report -- navmesh channel-search`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` completed successfully.
  - Implemented_by: mayor
  - Verified_by: mayor
