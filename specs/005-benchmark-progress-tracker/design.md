# Design: 005-benchmark-progress-tracker

## Objective

Add a static/export-first benchmark progress tracker over existing scorecard, atlas, roadmap-surface, and artifact evidence. The tracker productizes progress and gaps, integrates with public discovery/readiness surfaces, and remains a catalog/export surface rather than a benchmark runner or leaderboard.

## Scope

In scope:
- static Rust tracker catalog
- capture/export example
- canonical JSON artifact
- public discovery/readiness integration
- roadmap-surface rows for this wave
- stable row ids and structured evidence pointers
- docs
- tests

Out of scope:
- hosted service
- live benchmark execution
- online submissions
- leaderboard calculation
- third-party corpus download
- direct TUI-owned tracker data
- Markdown parsing as required source truth

## Current-State Facts

- `src/benchmark_scorecard.rs:20`, `src/benchmark_scorecard.rs:31`, and `src/benchmark_scorecard.rs:60` define current coverage status and rows.
- `docs/benchmark-scorecard-v0.md:3` says the scorecard is transparency, not ranking or a benchmark driver.
- `src/community_benchmark_atlas.rs:256` and `src/community_benchmark_atlas.rs:301` provide atlas family and scenario facts.
- `docs/community-benchmark-atlas-v0.md:7` states Condor does not claim official upstream parity.
- `src/consumer_surface_index.rs:61` and `src/stability_matrix.rs:42` show static catalog/matrix patterns.
- `Cargo.toml:14` excludes `artifacts/**` from crate packaging.

## Architecture

Add `src/benchmark_progress_tracker.rs` with static tracker rows. Rows should include domain, family or surface, tracked solver or surface, status label, evidence kind, optional artifact/doc paths, optional atlas family/provenance, optional standing summary, optional gap note, and rationale.

Capture follows existing examples: build rows, create parent directory, write pretty JSON to `artifacts/catalogs/benchmark-progress-tracker-v0.json`, and support an override path if practical.

Follow-up integration should expose the tracker command and artifact path through existing public discovery/readiness patterns. `condor-lab` should consume the public tracker API/artifact later rather than owning tracker rows directly.

## Reuse Targets

- `BenchmarkScorecard::rows()`
- `CoverageStatus::label()`
- `CommunityBenchmarkAtlas::families()`
- `CommunityBenchmarkAtlas::scenario_index()`
- `ConsumerSurfaceIndex` and `StabilityMatrix` productization patterns
- roadmap surfaces from `001` through `004` after they land

## Traceability

| Requirement | Task(s) | Validation | Risk/Open Decision |
| --- | --- | --- | --- |
| R001 | T001 | `cargo test --test benchmark_progress_tracker_v0` | None |
| R002 | T001 | `cargo test --test benchmark_progress_tracker_v0` | None |
| R003 | T001 | `cargo test --test benchmark_progress_tracker_v0` | No upstream parity claim |
| R004 | T001, T003 | `cargo run --example capture_benchmark_progress_tracker` | None |
| R005 | T001, T003 | docs review | None |
| R006 | T002 | `cargo test --test benchmark_progress_tracker_integration_v0` | Depends on prior roadmap surfaces |
| R007 | T002 | `cargo test --test consumer_surface_index_v0`; `cargo test --test stability_matrix_v0` | None |
| R008 | T003 | `cargo test --test benchmark_progress_tracker_v0` | None |
| R009 | T001, T002, T003 | code review against scope | Hosted/live work deferred |

## Validation Plan

- `cargo test --test benchmark_progress_tracker_v0`
- `cargo test --test benchmark_progress_tracker_integration_v0`
- `cargo run --example capture_benchmark_progress_tracker`
- `cargo test --test consumer_surface_index_v0`
- `cargo test --test stability_matrix_v0`
- `cargo test --test benchmark_scorecard_v0`
- `cargo test --test community_benchmark_atlas_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
