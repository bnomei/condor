# Tasks

## Done

- [x] T003 Seed one canonical weighted `Dijkstra` benchmark report artifact and
  add deterministic verification that the weighted capture path stays valid.
  - Owner: `codex`
  - Started: `2026-03-12T12:51:46Z`
  - Completed: `2026-03-12T12:57:41Z`
  - Scope: `examples/`, `artifacts/benchmark-reports/`, `tests/`
  - Validation:
    - `cargo test`
- [x] T002 Extend benchmark execution and report capture so `Dijkstra` can run
  against the weighted pack without regressing the frozen uniform-pack flow.
  - Owner: `codex`
  - Started: `2026-03-12T12:37:42Z`
  - Completed: `2026-03-12T12:51:46Z`
  - Scope: `benches/`, `examples/`, `src/`, `tests/`
  - Validation:
    - `cargo test`
    - `cargo check --benches`

- [x] T001 Add a separate manifest-backed weighted benchmark scenario pack and
  extend shared scenario-pack loading to apply explicit traversal costs.
  - Owner: `codex`
  - Started: `2026-03-12T12:30:55Z`
  - Completed: `2026-03-12T12:37:42Z`
  - Scope: `fixtures/`, `benches/`, `tests/`
  - Validation:
    - `cargo test`
    - `cargo check --benches`
