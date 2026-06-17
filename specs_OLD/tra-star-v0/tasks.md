# Tasks — tra-star-v0

Meta:
- Spec: tra-star-v0 — Prepared TRA* descendant
- Depends on:
  - prepared-navmesh-foundation-v0
  - ta-star-v0
- Global scope:
  - specs/tra-star-v0/
  - src/algorithms/
  - src/navmesh/prepared.rs
  - src/lib.rs
  - tests/tra_star_v0.rs
  - examples/capture_benchmark_report.rs
  - benches/baseline.rs
  - specs/_handoff.md
  - loops/_handoff.md

## In Progress

## Blocked

## Todo

## Done

- [x] T001: Implement the bounded prepared `TRA*` builder or artifact and deterministic query semantics (owner: worker:019cf226-3d36-7113-a661-71a136792b8d) (scope: src/algorithms/, src/navmesh/prepared.rs, src/lib.rs, tests/tra_star_v0.rs) (depends: -)
  - Covers: R001, R002, R003, R004, R006, R007
  - Context: Land the first preprocessing-aware pragmatic-navmesh descendant on top of `PreparedNavmesh`. Keep one explicit prepared `TRA*` policy only. Reuse prepared endpoint validation, connectivity, portal lookup, corridor materialization, and funnel helpers. Do not widen into family rollout or alternative offline policy bundles.
  - Read_allowlist: specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, specs/ta-star-v0/, specs/channel-search-v0/, src/navmesh/, src/algorithms/, src/hierarchical.rs, tests/channel_search_v0.rs, tests/ta_star_v0.rs, fixtures/navmesh_benchmark_pack_v0.toml
  - Reuse_targets: src/navmesh/prepared.rs, src/navmesh/corridor.rs, src/navmesh/funnel.rs, src/algorithms/channel_search.rs, src/algorithms/ta_star.rs, src/hierarchical.rs
  - Autonomy: high
  - Risk: medium
  - Complexity: medium
  - Bundle_with: T002
  - DoD: a public `TRA*` builder or prepared artifact exists, composes the prepared-navmesh substrate, preserves current invalid-start, invalid-goal, and no-path semantics, returns walkable polylines, and lands deterministic tests without rebundling `Channel Search` or `TA*`.
  - Validation: cargo test --test tra_star_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: implementing `TRA*` requires changing prepared-navmesh semantics instead of consuming them; the algorithm cannot be bounded to one prepared policy without choosing among multiple incompatible offline acceleration schemes; required reuse forces edits outside scope; or correctness requires reopening `Channel Search` or `TA*` packet boundaries.
  - Verification_mode: required
  - Verification_status: passed
  - Started_at: 2026-03-15T15:38:46+00:00
  - Completed_at: 2026-03-15T15:52:56+00:00
  - Completion note: Landed the prepared `TRA*` builder or artifact above `PreparedNavmesh`, preserved current invalid and no-path semantics, and kept the packet below family rebundling or unrelated preprocessing-heavy policy choices.
  - Validation result: `cargo test --test tra_star_v0` passed with 3 tests, and a dedicated validator approved the bounded descendant as composing `StaticPreparedNavmeshBuilder`, reusing prepared corridor and funnel surfaces, and preserving required semantics.
  - Implemented_by: worker:019cf226-3d36-7113-a661-71a136792b8d
  - Verified_by: validator:019cf231-010b-7311-91d0-e74ad8650027

- [x] T002: Add bounded preprocess and query benchmark or capture coverage for `TRA*` on the existing navmesh pack (owner: worker:019cf226-3d36-7113-a661-71a136792b8d) (scope: examples/capture_benchmark_report.rs, benches/baseline.rs, tests/tra_star_v0.rs) (depends: T001)
  - Covers: R005
  - Context: Extend only the existing navmesh benchmark or report surfaces needed to measure one prepared descendant. Reuse the existing `HPA*` preprocess or query split pattern and the navmesh pack. Do not open a multi-descendant leaderboard packet.
  - Read_allowlist: specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, examples/capture_benchmark_report.rs, benches/baseline.rs, src/algorithms/, src/navmesh/, fixtures/navmesh_benchmark_pack_v0.toml
  - Reuse_targets: benches/baseline.rs, examples/capture_benchmark_report.rs, src/hierarchical.rs, src/navmesh/prepared.rs
  - Autonomy: medium
  - Risk: medium
  - Complexity: medium
  - Bundle_with: -
  - DoD: report selection can address `TRA*` on the navmesh pack, benchmark coverage distinguishes preprocess from query work where required, and the added measurement stays limited to this descendant.
  - Validation: cargo test --test tra_star_v0; cargo bench --bench baseline -- tra-star; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: measuring `TRA*` honestly requires a new artifact schema, pack format, or family-wide benchmark or control-plane change outside scope.
  - Verification_mode: mayor
  - Verification_status: passed
  - Started_at: 2026-03-15T15:52:56+00:00
  - Completed_at: 2026-03-15T16:16:36+00:00
  - Completion note: Added bounded capture selection support and split preprocess or query benchmark coverage for `TRA*`, then corrected the initial benchmark helper wiring so the descendant stayed within the existing navmesh report schema and benchmark pack surfaces.
  - Validation result: `cargo test --test tra_star_v0` passed with 5 tests; `cargo bench --bench baseline -- tra-star` produced preprocess and query Criterion runs; `cargo fmt --all` and `cargo clippy --all-targets --all-features -- -D warnings` passed after an interleaved `cargo clean`.
  - Implemented_by: worker:019cf226-3d36-7113-a661-71a136792b8d
  - Verified_by: mayor

- [x] T003: Validate and close the packet (owner: mayor) (scope: specs/tra-star-v0/tasks.md, specs/_handoff.md, loops/_handoff.md) (depends: T001, T002)
  - Covers: -
  - Context: Close only after implementation and bounded capture evidence prove that the descendant stays on top of the prepared substrate and all deferrals remain intact.
  - Read_allowlist: specs/tra-star-v0/, specs/prepared-navmesh-foundation-v0/, specs/ta-star-v0/
  - Reuse_targets: specs/prepared-navmesh-foundation-v0/tasks.md
  - Autonomy: medium
  - Risk: low
  - Complexity: low
  - Bundle_with: -
  - DoD: validation evidence is recorded, the task ledger is closed consistently, and the follow-on recommendation does not reopen family rebundling or unrelated preprocessing-heavy policy choices.
  - Validation: cargo test --test tra_star_v0; cargo fmt --all; cargo clippy --all-targets --all-features -- -D warnings
  - Escalate if: T001 or T002 reports blocked-spec, unrelated repository breakage prevents a clean `fmt` or `clippy`, or landing requires additional preprocessing policy choices outside this packet.
  - Verification_mode: mayor
  - Verification_status: passed
  - Started_at: 2026-03-15T16:16:36+00:00
  - Completed_at: 2026-03-15T16:16:36+00:00
  - Completion note: Closed the packet after the prepared descendant, capture or report selection, and preprocess or query benchmark coverage all validated cleanly without widening the family surface.
  - Validation result: `cargo clean`, `cargo test --test tra_star_v0`, `cargo bench --bench baseline -- tra-star`, `cargo fmt --all`, and `cargo clippy --all-targets --all-features -- -D warnings` completed successfully.
  - Implemented_by: mayor
  - Verified_by: mayor
