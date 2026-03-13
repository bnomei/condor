# C006 Weighted Corpus Reopen Rule -- Keep

Date: 2026-03-13
Loop: `map-corpus-excavation`
Cycle: `C006`
Recommendation: `keep`

## Question

Now that `weighted-benchmark-pack-expansion-v0` is implemented and later
weighted selection work has accumulated, should the corpus loop reopen for more
weighted breadth right now?

## Branches reviewed

1. Reopen weighted corpus breadth immediately
2. Keep the corpus lane parked and codify a sharper reopen rule
3. Start a broader provenance or external-ingest planning branch

## Repo-local evidence

- `fixtures/weighted_benchmark_scenario_pack_v0.toml` now freezes six weighted
  scenarios spanning starter controls, broader terrain-like structure,
  structured warehouse toll routing, and adversarial comb stress.
- `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  shows the widened pack changed the weighted standing from the old `3/3`
  sweep to a more informative `4/6`, which means the extra breadth already paid
  off.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C038-weighted-astar-loss-diagnostics-keep.md`
  classifies the remaining weighted losses into two distinct failure modes:
  warehouse-style post-goal churn and comb-style equal-`f` plateau behavior.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C047-weighted-focus-shift-to-oracle-keep.md`,
  `C050-post-c049-selection-keep.md`,
  `C052-post-c051-selection-keep.md`, and
  `C059-post-c058-selection-keep.md` all explicitly defer evaluator reopening
  because the current six-scenario pack is still discriminative enough for the
  current weighted selection questions.
- `loops/correctness-oracle-matrix/artifacts/C003-weighted-correctness-fixture-selection-keep.md`
  upgraded the weighted oracle lane to exact-cost plus valid-path smoke checks
  across the same frozen six-scenario pack, so the current corpus is no longer
  benchmark-only evidence.

## Decision

Keep the corpus lane parked and tighten its reopen rule in
`docs/weighted-corpus-v0.md`.

Why this branch wins:

- highest ambiguity reduction: it records exactly why the current weighted
  breadth is sufficient for current selection work
- best reuse: it leans on the existing six-scenario benchmark and correctness
  surfaces instead of opening another packet before the current discriminators
  are exhausted
- bounded scope: one documentation refinement closes the policy gap without
  forcing new generators, ingest work, or manifest generalization

Why the others were deferred:

- Immediate corpus reopening is premature because current weighted selection
  artifacts still say the warehouse, comb, and ridge controls are enough.
- Broader provenance or external-ingest planning remains lower leverage than
  the unresolved in-pack weighted mechanism questions.

## Next move

Reopen `map-corpus-excavation` only if a later weighted cycle shows that the
current six-scenario terrain/structured/adversarial mix is no longer enough to
bound the next packet honestly, or if a narrow provenance packet becomes the
minimum remaining discriminator.
