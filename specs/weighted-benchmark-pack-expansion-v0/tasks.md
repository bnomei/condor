# Tasks

## Ready

- (none)

## In Progress

- (none)

## Done

- [x] T003 Refresh the canonical weighted `Dijkstra` and weighted `AStar`
  artifacts plus the weighted comparison markdown on the widened pack.
  - Owner: `codex`
  - Started: `2026-03-12T13:24:37Z`
  - Completed: `2026-03-12T13:32:01Z`
  - Scope: `benches/`, `examples/`, `artifacts/benchmark-reports/`
  - Validation:
    - `cargo check --benches`
    - `cargo bench --bench baseline`
    - `cargo run --example capture_benchmark_report -- weighted dijkstra`
    - `cargo run --example capture_benchmark_report -- weighted astar`
    - `cargo run --example compare_benchmark_reports -- artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- [x] T002 Extend weighted scenario-pack verification so the widened pack is
  validated for scenario metadata, scenario-specific cost invariants, and
  `AStar` / `Dijkstra` path-cost parity across the full weighted pack.
  - Owner: `codex`
  - Started: `2026-03-12T13:23:26Z`
  - Completed: `2026-03-12T13:24:37Z`
  - Scope: `tests/`
  - Validation:
    - `cargo test`
- [x] T001 Expand `fixtures/weighted_benchmark_scenario_pack_v0.toml` with at
  least three additional deterministic weighted scenarios that reuse the
  current manifest-backed generator surfaces.
  - Owner: `codex`
  - Started: `2026-03-12T13:23:26Z`
  - Completed: `2026-03-12T13:24:37Z`
  - Scope: `fixtures/`, `tests/`
  - Validation:
    - `cargo test`
