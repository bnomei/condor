# Condor Lab TUI v0

`condor-lab` is a read-only terminal lab over Condor's current public catalog,
benchmark coverage, benchmark progress, stability, and community atlas
surfaces.

## Launch

Run the full-screen TUI:

```sh
cargo run -p condor-lab --bin condor-lab
```

Run the deterministic summary mode:

```sh
cargo run -p condor-lab --bin condor-lab -- --summary
```

Run help:

```sh
cargo run -p condor-lab --bin condor-lab -- --help
```

The full-screen UI is keyboard-driven and read-only. Use `j`/`k` or arrow keys
to move through rows, `h`/`l` or left/right to switch sections, `Home`/`End` to
jump within a section, and `q` or `Esc` to exit.

## Read-Only Scope

The lab builds a transient model from existing Rust APIs. It does not execute
benchmarks, mutate artifacts, download datasets, parse exported JSON artifacts,
or perform graphical playback.

## Core Sections

Summary mode and the full-screen TUI use the same model sections:

- Solver Picks from `SolverPortfolio::catalog()`
- Consumer Surfaces from `ConsumerSurfaceIndex::catalog()`
- Benchmark Coverage from `BenchmarkScorecard::rows()`
- Benchmark Progress from `BenchmarkProgressTracker::rows()`
- Stability from `StabilityMatrix::rows()`
- Atlas Families from `CommunityBenchmarkAtlas::families()`
- Atlas Scenarios from `CommunityBenchmarkAtlas::scenario_index()`

Rows include available doc paths, example commands, artifact paths, capture
targets, gap notes, evidence, and atlas provenance or inspiration text. The
details pane expands the selected row with section-specific text rather than a
raw debug dump, including explicit `covered`, `capture-only`, `gap`, `stable`,
`watch-only`, and `supporting` status labels where those statuses apply.

## Non-Goals

The lab is an inspection surface, not a benchmark runner or artifact editor. It
does not claim benchmark parity with upstream community suites, download
datasets, mutate generated files, or perform graphical path playback.

## Implementation Shape

The TUI is built from `CondorLabModel`, `CondorLabRow`, `CondorLabSection`,
`CondorLabDetail`, `CondorLabApp`, and `render_summary`. Full-screen rendering
and `--summary` share the same transient catalog model so noninteractive checks
exercise the same data surface as the terminal UI.
