# Design: 001-condor-lab-tui

## Objective

Create the first read-only full-screen `condor-lab` TUI over Condor's current public catalog and benchmark surfaces. This spec keeps a tracer-first first task, but that task is a durable foundation: it builds the model, adapters, navigation state, and `--summary` smoke path that the full-screen TUI will reuse.

## Scope

In scope:
- `src/condor_lab/` for model, adapters, app state, summary rendering, and Ratatui rendering.
- `src/bin/condor-lab.rs` for launch and help output.
- `src/lib.rs` exports.
- Ratatui/crossterm dependency work after the foundation slice.
- Tests and docs for the read-only summary mode and full-screen TUI behavior.

Out of scope:
- Live benchmark execution.
- Artifact mutation.
- Third-party dataset acquisition.
- Graphical path playback.

## Current-State Facts

- `Cargo.toml:20` has no current TUI dependency.
- `README.md:315` lists `condor lab` as future work.
- `src/community_benchmark_atlas.rs:289` and `src/community_benchmark_atlas.rs:301` expose family and scenario rows.
- `src/consumer_surface_index.rs:61` already carries doc, command, artifact, and rationale metadata.
- `src/benchmark_scorecard.rs:20` and `src/benchmark_scorecard.rs:60` expose coverage classes and rows.
- `src/stability_matrix.rs:57` exposes stability rows.

## Architecture

The command builds a transient `CondorLabModel` from existing static Rust APIs. `CondorLabApp` wraps the model with selection state that is independent of terminal rendering. `--summary` renders deterministic grouped text for validation. Plain `condor-lab` launches the full-screen Ratatui/crossterm UI once the TUI task lands.

Suggested contract names:
- `CondorLabModel`
- `CondorLabSection`
- `CondorLabRow`
- `CondorLabDetail`
- `CondorLabApp`
- `render_summary(&CondorLabModel) -> String`
- `run_tui(CondorLabApp) -> Result<(), CondorLabError>` or equivalent

## Reuse Targets

- `SolverPortfolio::catalog()`
- `ConsumerSurfaceIndex::catalog()`
- `BenchmarkScorecard::rows()`
- `StabilityMatrix::rows()`
- `CommunityBenchmarkAtlas::families()`
- `CommunityBenchmarkAtlas::scenario_index()`
- `InterpolatedReplanningCaptureCatalog::catalog()` if the row shape remains concise.

## Traceability

| Requirement | Task(s) | Validation | Risk/Open Decision |
| --- | --- | --- | --- |
| R001 | T002, T003 | `cargo test --test condor_lab_tui_v0` | Terminal lifecycle must restore cleanly |
| R002 | T001, T003 | `cargo test --test condor_lab_tui_v0` | None |
| R003 | T001, T003 | `cargo test --test condor_lab_tui_v0` | None |
| R004 | T001 | `cargo test --test condor_lab_tui_v0` | None |
| R005 | T001, T002 | `cargo run --bin condor-lab -- --summary` | None |
| R006 | T002, T003 | Ratatui `TestBackend` and app-state tests | None |
| R007 | T001, T002, T003 | tests and code review confirm read-only behavior | None |

## Task Plan

- `T001`: Build durable foundation. Add module tree, model/adapters, app navigation state, binary help/summary mode, tests, and docs scaffold. Do not add Ratatui yet.
- `T002`: Add full-screen TUI shell. Add Ratatui/crossterm dependencies, alternate-screen lifecycle, sidebar/list/detail/footer layout, keyboard navigation, and render tests.
- `T003`: Harden details and docs. Polish section-specific detail rendering, help/footer behavior, viewport coverage, README/docs, and validation coverage.

## Validation Plan

- `cargo test --test condor_lab_tui_v0`
- `cargo run --bin condor-lab -- --help`
- `cargo run --bin condor-lab -- --summary`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
