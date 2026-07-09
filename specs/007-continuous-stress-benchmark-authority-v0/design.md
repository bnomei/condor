# Design: 007-continuous-stress-benchmark-authority-v0

## Objective

Wire the continuous stress pack into Benchmark Authority: pack-kind selection, benches, capture, portfolio-usable reports, and honest scorecard/tracker rows (`G-BENCH` + `G-CONT-PREP`).

## Scope

In scope:
- pack-kind / selection surface labeled `continuous-stress`
- benches on stress pack for VG, TFS, and SPM (SPM may be capture-only)
- capture example(s) and report paths
- portfolio-friendly report emission
- scorecard + progress-tracker row updates
- docs

Out of scope:
- designing new stress families (owned by `006`)
- TFS internal diagnostics/engineering keep-revert (`008`)
- hosted leaderboard / online submission
- false Criterion promotion for SPM without evidence

## Reuse Targets

- `load_polygon_scene_stress_pack` from `006`
- `benches/baseline.rs` continuous pack loading pattern
- `examples/capture_continuous_shortest_path_map_report.rs`
- `examples/summarize_benchmark_portfolio.rs` / compare report tools
- `BenchmarkScorecard`, `BenchmarkProgressTracker`, `StabilityMatrix`

## Validation Plan

- stress pack kind/load path resolves to the `006` pack
- bench or harness path runs against stress scenes for applicable solvers
- capture example writes parseable stress report artifacts
- scorecard/tracker tests reflect continuous-stress and SPM standing honesty
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
