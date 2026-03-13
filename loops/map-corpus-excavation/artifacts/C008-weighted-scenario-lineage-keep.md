# C008 Weighted Scenario Lineage -- Keep

Date: 2026-03-13
Loop: `map-corpus-excavation`
Cycle: `C008`
Recommendation: `keep`

## Question

After codifying the frozen six-scenario weighted manifest as a shared
benchmark-plus-smoke-correctness pack, what narrow lineage clarification still
reduces ambiguity without reopening weighted corpus breadth?

## Branches reviewed

1. Leave the six scenarios at the current "starter controls plus three broad buckets" summary
2. Codify a scenario-level lineage and usage-class matrix for the frozen six scenarios
3. Reopen weighted corpus breadth immediately

## Repo-local evidence

- `fixtures/weighted_benchmark_scenario_pack_v0.toml` already records one
  deterministic six-scenario weighted manifest with explicit `family`,
  `generator`, and `slice` metadata for every scenario.
- `tests/weighted_benchmark_scenario_pack_v0.rs` locks in the scenario-local
  geometry and cost-shape expectations for all six scenarios.
- `tests/weighted_correctness_fixture_pack_v0.rs` reuses the same six
  scenarios for exact-cost plus valid-path smoke correctness, which means the
  smaller starter cases still matter as shared controls even though the broader
  weighted discriminator families now dominate selection work.
- `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
  keeps the current weighted standing bounded inside the same six scenarios:
  `AStar` wins `4/6`, while `weighted-warehouse-lanes-24x18` and
  `weighted-comb-trap-20x10` remain the only loss slices.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C050-post-c049-selection-keep.md`
  and `C059-post-c058-selection-keep.md` both defer evaluator reopening because
  the current warehouse/comb/ridge controls are still discriminative enough.

## Decision

Keep the weighted corpus parked, but make the remaining scenario-level lineage
split explicit in `docs/weighted-corpus-v0.md`.

The selected clarification:

- treats `weighted-detour-7x3`, `weighted-gap-wall-9x9`, and
  `weighted-terrain-bands-12x12` as starter micro-controls inside the shared
  pack
- treats `weighted-ridge-bands-24x24`, `weighted-warehouse-lanes-24x18`, and
  `weighted-comb-trap-20x10` as the three current broad-family reopen
  discriminators
- records `weighted-warehouse-lanes-24x18` as the chosen structured
  human-like representative while `weighted-city-tolls` remains deferred
- ties those roles back to the manifest's existing `family`, `generator`, and
  `slice` metadata instead of inventing a new pack or new fixture tier

Why this branch wins:

- highest remaining ambiguity reduction: it answers whether the starter three
  scenarios are future breadth anchors or frozen control cases
- bounded scope: one documentation refinement sharpens lineage and usage-class
  policy without adding generators, manifests, or metadata formats
- aligns with active evidence: the bakeoff lane still only needs the
  ridge/warehouse/heuristic-traps trio as the broad weighted discriminator set

Why the others were deferred:

- Leaving the lineage split implicit would keep the starter controls looking
  like six equally open-ended family commitments, which is broader than the
  current evidence supports.
- Reopening corpus breadth now would ignore the repeated selection evidence
  that the current six-scenario pack is still sufficient for the active
  weighted questions.

## Next move

Keep the weighted corpus parked until either:

- a future weighted failure family cannot be classified inside the current
  terrain-like, structured, or adversarial discriminator trio
- a later weighted family is useful for benchmark comparison but too unstable
  for shared smoke correctness
