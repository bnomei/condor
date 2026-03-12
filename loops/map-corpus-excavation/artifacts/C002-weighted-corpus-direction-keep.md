# C002 Weighted Corpus Direction Keep

Captured for `map-corpus-excavation/C002`.

## Question

Now that the frozen weighted pack can distinguish `AStar` from `Dijkstra`, what
corpus follow-up has the highest leverage?

## Branches reviewed

1. Keep the weighted evaluator as-is and add another weighted algorithm packet
2. Expand the weighted corpus with deterministic in-repo generators
3. Begin external terrain- or city-derived ingest for weighted maps

## Repo-local evidence

- `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  already shows a clean `3/3` weighted head-to-head result.
- `fixtures/weighted_benchmark_scenario_pack_v0.toml` still contains only
  three weighted benchmark scenarios.
- `tests/weighted_cost_fixture_pack_v0.rs` still contains only three weighted
  toy correctness cases.
- `docs/map-corpus-v0.md` already defers raw terrain- and city-derived ingest
  until a later bounded source-normalization packet.

## Decision

Keep the deterministic weighted corpus-expansion branch and record the starter
direction in `docs/weighted-corpus-v0.md`.

Why this branch wins:

- highest information gain: it widens the evaluator instead of answering a
  question the current weighted lane already answered
- highest benchmark leverage: every future weighted algorithm benefits from a
  broader weighted corpus
- bounded enough to plan next: the deterministic weighted starter families are
  now concrete without forcing raw external ingest

Why the others were deferred:

- Another weighted algorithm packet is lower leverage because the current
  weighted evaluator is still only three small scenarios.
- External terrain or city ingest remains premature because provenance,
  licensing, and normalization still need a dedicated bounded packet.

## Next move

Run the next corpus cycle to choose whether the starter shortlist should emit
`weighted-benchmark-pack-expansion-v0`, a weighted `fixture-manifest-v0`
descendant, or both in sequence.
