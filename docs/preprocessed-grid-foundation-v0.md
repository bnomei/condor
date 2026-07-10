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
cargo run --example capture_preprocessed_grid_multi_query_report
```

writes `artifacts/benchmark-reports/static-prepared-grid-foundation-v0.json`
(starter contract proof) and
`artifacts/benchmark-reports/static-prepared-grid-story-multi-query-v0.json`
(story-grid `map_id` groups: build once, query many vs online A*).

The foundation report labels the pass-through static baseline separately from the HPA*
consumer lane. For each lane, it includes build metadata, per-query stats, and
simple wall-clock build/query timings for starter scenarios from
`fixtures/benchmark_scenario_pack_v0.toml`. The baseline lane is a contract
proof only; it does not claim acceleration. No separate
`fixtures/preprocessed_grid_pack_v0.toml` is needed for this foundation slice
because the existing uniform scenario pack already covers the pass-through
contract proof.

## HPA* Consumer

`HPAStarBuilder` is the first concrete consumer of the neutral prepared-grid
contract. It still supports the existing `HierarchicalGridBuilder` and
`PreparedHierarchicalGrid` surface, and it now also builds `PreparedHPAStar`
through `PreprocessedGridBuilder`. Queries through `PreparedGridSearch` delegate
to the existing HPA* prepared-map behavior and return normal `SearchResult`
values for static 4-way grid requests.

The adapter carries `PreprocessedGridMetadata` beside the existing prepared HPA*
state so build-time facts remain separate from per-query `SearchStats`.
`Pathfinder` is unchanged.

`HPAStarBuilder` is a uniform-cost HPA* consumer. It rejects grids with any
walkable traversal cost other than `1` at preprocessing time so callers do not
mistake its unit-step abstract edges for weighted-grid path costs.

The same capture report records HPA* under an `hpa-star-consumer` evidence lane
so consumers can distinguish the first concrete adapter from the neutral static
baseline.

## Future Descendants

### Story multi-query amortization (lab + stress open-field-128)

```sh
cargo run --example capture_preprocessed_grid_multi_query_report
cargo run --example capture_preprocessed_grid_multi_query_report -- stress
```

- Lab: 6 multi-query `map_id` groups (`static-prepared-grid-story-multi-query-v0.json`)
- Stress: open-field-128 with 32 queries
  (`static-prepared-grid-story-multi-query-stress-v0.json`)

Candid takeaways:

- Static prepared + subgoal + HPA\* (cluster_size=8, dense entrances): **cost-correct** vs A\*
- Even at 128×128 with 32 queries, build+query totals still lose to online A\*
  for HPA\*/subgoal (pass-through is ~parity). **No acceleration claim** at this scale.

Future prepared-grid descendants can implement the same neutral contract while
keeping their family-specific internals private. Subgoal graphs, compressed path
databases, broad prepared-grid acceleration coverage, and new hierarchical
acceleration families are intentionally outside this foundation.
