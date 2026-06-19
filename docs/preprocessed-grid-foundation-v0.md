# Preprocessed Grid Foundation v0

This document describes the neutral static-grid preprocess/query lane added for
`PreprocessedGridBuilder` and `PreparedGridSearch`.

## Contract

The preprocessed-grid lane is separate from `Pathfinder`. `Pathfinder` remains
the online grid-search trait for algorithms that accept a borrowed `Grid` on
each query. `PreprocessedGridBuilder` builds an owned prepared map once from a
static `Grid`; `PreparedGridSearch` then answers repeated `SearchRequest`
queries against that immutable snapshot.

Build metadata is exposed through `PreprocessedGridMetadata`. It records the
builder name, delegated query algorithm, dimensions, cell counts, movement
model, and cost model. Query-time `SearchStats` stay only on each
`SearchResult`, so build metadata and query statistics are not mixed.

## Starter Baseline

`StaticPreparedGridBuilder` builds `StaticPreparedGrid`. This starter baseline
does not claim acceleration. It exists to prove the public contract, own a grid
snapshot, and return normal `SearchResult` values by delegating query behavior
to `AStar`.

The capture example:

```text
cargo run --example capture_preprocessed_grid_report
```

writes `artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json`.
The report includes build metadata, per-query stats, and simple wall-clock
build/query timings for starter scenarios from
`fixtures/benchmark_scenario_pack_v0.toml`. No separate
`fixtures/preprocessed_grid_pack_v0.toml` is needed for this foundation slice
because the existing uniform scenario pack already covers the pass-through
contract proof.

## Future Descendants

Future prepared-grid descendants can implement the same neutral contract while
keeping their family-specific internals private. HPA* is the first existing
prepared-grid consumer planned for this lane. Subgoal graphs, compressed path
databases, and new hierarchical acceleration families are intentionally outside
this foundation.
