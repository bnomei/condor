# Design: 002-preprocessed-grid-foundation

## Objective

Add a neutral preprocess-once, query-many static-grid substrate, adapt the existing HPA* / hierarchical implementation as the first concrete prepared-grid consumer, and publish evidence that clearly separates the pass-through baseline from the HPA* consumer.

## Scope

In scope:
- `src/preprocessed_grid.rs`
- crate-root exports
- starter prepared-grid baseline
- existing HPA* / hierarchical prepared-grid adapter
- focused tests
- capture/report example
- scorecard/readiness evidence
- docs

Out of scope:
- subgoal graphs
- compressed path databases
- new HPA variant beyond adapting existing code
- replacing `Pathfinder`
- weighted, any-angle, dynamic, or MAPF support

## Current-State Facts

- `src/search.rs:58` defines the current online `Pathfinder` trait.
- `src/search.rs:16` defines `SearchStats` with query-only stats.
- `src/grid/mod.rs:11` defines `Grid`; `src/grid/mod.rs:35` exposes an optional reachability index.
- `src/hierarchical.rs` and `src/algorithms/hpastar.rs` already provide a family-specific prepared grid path.
- `src/navmesh/prepared.rs:12` and `src/navmesh/prepared.rs:20` show the prepared-builder/prepared-map pattern used in navmesh.

## Architecture

Add `src/preprocessed_grid.rs` with a neutral builder/prepared-map pair. The prepared map owns an immutable grid snapshot and build metadata. Query calls return normal `SearchResult` values, preserving current path semantics while making build metadata inspectable.

Suggested public contracts:
- `PreprocessedGridBuilder`
- `PreparedGridSearch`
- `PreprocessedGridMetadata`
- `PreprocessedGridBuildError`
- `StaticPreparedGridBuilder`
- `StaticPreparedGrid`

After the neutral contract lands, the existing HPA* / hierarchical path should implement or wrap that contract without changing `Pathfinder`. The docs and report output should name both lanes: the neutral pass-through prepared baseline as a contract proof, and HPA* as the first concrete prepared-grid consumer.

## Reuse Targets

- `Grid`, `SearchRequest`, `SearchResult`, and `SearchStats`
- `GridReachabilityIndex` for optional metadata if practical
- prepared-surface shape from `PreparedNavmeshBuilder`
- capture/report shape from hierarchical benchmark capture
- current scenario pack loaders for starter validation
- `HierarchicalGridBuilder`, `PreparedHierarchicalGrid`, and `HPAStarBuilder` for the concrete adapter
- `benchmark_scorecard` and `stability_matrix` rows for productization evidence

## Traceability

| Requirement | Task(s) | Validation | Risk/Open Decision |
| --- | --- | --- | --- |
| R001 | T001 | `cargo test --test preprocessed_grid_foundation_v0` | None |
| R002 | T001 | `cargo test --test preprocessed_grid_foundation_v0` | None |
| R003 | T001, T002 | `cargo test --test preprocessed_grid_foundation_v0`; `cargo test --test preprocessed_grid_hpastar_adapter_v0` | None |
| R004 | T001, T003 | `cargo run --example capture_preprocessed_grid_report` | None |
| R005 | T002 | `cargo test --test preprocessed_grid_hpastar_adapter_v0` | None |
| R006 | T003 | `cargo test --test benchmark_scorecard_v0`; `cargo test --test stability_matrix_v0` | None |
| R007 | T001, T002, T003 | code review against scope and docs | Descendant families deferred |

## Validation Plan

- `cargo test --test preprocessed_grid_foundation_v0`
- `cargo test --test preprocessed_grid_hpastar_adapter_v0`
- `cargo run --example capture_preprocessed_grid_report`
- `cargo test --test hierarchical_grid_v0`
- `cargo test --test hierarchical_benchmark_capture_v0`
- `cargo test --test benchmark_scorecard_v0`
- `cargo test --test stability_matrix_v0`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
