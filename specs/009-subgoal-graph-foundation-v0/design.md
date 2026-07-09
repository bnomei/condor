# Design: 009-subgoal-graph-foundation-v0

## Objective

Land the first prepared-grid acceleration descendant after the neutral foundation: a subgoal-graph builder on `PreprocessedGridBuilder` (`G-PREP-GRID`). Evidence stays capture-honest; no false acceleration claims.

## Scope

In scope:
- `SubgoalGraphBuilder` (+ prepared map type) on the preprocessed-grid contract
- build metadata with build-cost signals
- focused correctness tests (query parity / reachability honesty)
- capture example/report lane
- docs that separate contract proof from measured speedups

Out of scope:
- compressed path-database research slice
- dynamic grids / MAPF
- replacing HPA* or `Pathfinder`
- claiming atlas-scale wins without packs
- false acceleration language in scorecard/docs

## Reuse Targets

- `PreprocessedGridBuilder`, `PreparedGridSearch`, `PreprocessedGridMetadata` in `src/preprocessed_grid.rs`
- `StaticPreparedGridBuilder` / `HPAStarBuilder` as coexisting prepared consumers
- `Grid`, `SearchRequest`, `SearchResult`, `SearchStats`
- `examples/capture_preprocessed_grid_report.rs` capture shape
- existing uniform/atlas scenario packs for starter validation only

## Validation Plan

- foundation-style tests for subgoal-graph build + query semantics
- capture example writes a report with build metadata and per-query stats
- docs explicitly forbid unmeasured acceleration claims
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
