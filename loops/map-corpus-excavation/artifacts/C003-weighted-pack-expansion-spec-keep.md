# C003 Weighted Pack Expansion Spec -- Keep

Date: 2026-03-12
Loop: `map-corpus-excavation`
Cycle: `C003`
Recommendation: `keep`

## Question

What is the first bounded packet that should follow the weighted corpus
direction work?

## Branches reviewed

1. `weighted-benchmark-pack-expansion-v0`
2. weighted `fixture-manifest-v0` descendant
3. emit both in one packet

## Repo-local evidence

- `fixtures/weighted_benchmark_scenario_pack_v0.toml` is still only three
  scenarios, but the existing manifest format already supports deterministic
  generator-backed expansion plus weighted cost rectangles.
- `src/benchmark_scenario_pack.rs` already supports enough generator kinds to
  widen the weighted evaluator without changing the public API or starting
  external ingest.
- `tests/weighted_benchmark_scenario_pack_v0.rs` and
  `tests/weighted_benchmark_capture_v0.rs` already provide the right
  verification footholds for a bounded pack-expansion packet.
- `docs/weighted-corpus-v0.md` already narrows the next leverage question to
  weighted evaluator breadth.

## Decision

Keep `weighted-benchmark-pack-expansion-v0` and emit it as the next bounded
packet.

Why this branch wins:

- highest benchmark leverage: every future weighted algorithm benefits from a
  broader weighted pack
- best reuse: the manifest, loader, capture path, and report comparison flow
  already exist
- bounded scope: no new ingest path, no new movement model, no new algorithm
  family required

Why the others were deferred:

- A weighted fixture-manifest descendant is useful later, but it is more about
  metadata generalization than widening the active evaluator right now.
- Emitting both together would blur the boundary between corpus expansion and
  manifest-schema generalization.

## Emitted spec

- `specs/weighted-benchmark-pack-expansion-v0/`

## Next move

Reserve `weighted-benchmark-pack-expansion-v0/T001` and widen the weighted
manifest with the first three additional weighted benchmark scenarios.
