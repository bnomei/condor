# C009 Weighted Minimum Discriminator Ladder -- Keep

Date: 2026-03-13
Loop: `map-corpus-excavation`
Cycle: `C009`
Recommendation: `keep`

## Question

After `C008` froze the weighted six-scenario lineage split, is there any
concrete evidence that weighted corpus breadth still lacks a family, or is the
remaining ambiguity only about how to triage future corpus reopen requests?

## Branches reviewed

1. Reopen weighted corpus breadth again because several weighted mechanism
   packets have reverted
2. Leave the future "narrow provenance packet" rule implicit
3. Codify a minimum-discriminator ladder that distinguishes stay-parked,
   narrow-provenance, and true breadth-reopen cases

## Repo-local evidence

- `docs/weighted-corpus-v0.md` already freezes the current shared six-scenario
  pack into starter micro-controls plus the
  `weighted-ridge-bands` / `weighted-warehouse-lanes` /
  `weighted-heuristic-traps` discriminator trio, but it does not yet say how a
  future cycle should decide between another provenance clarification and a real
  breadth reopen.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C050-post-c049-selection-keep.md`
  explicitly defers evaluator reopening because the current weighted corpus and
  correctness surfaces remain discriminative enough for the active weighted
  questions.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C051-weighted-mechanism-surface-ranking-keep.md`
  and `C053-post-goal-ordering-diagnostics-keep.md` both narrow the unresolved
  work deeper inside the warehouse branch rather than surfacing a fourth
  weighted family.
- `loops/pathfinding-algorithm-bakeoff/artifacts/C059-post-c058-selection-keep.md`
  still defers evaluator/corpus reopening and records that a future
  lineage/provenance packet is only plausible if it becomes the minimum
  remaining discriminator after the mechanism evidence is exhausted.

## Decision

Keep the weighted corpus parked and codify the reopen triage ladder in
`docs/weighted-corpus-v0.md`.

The selected clarification makes three cases explicit:

- stay parked when the live weighted question is still mechanism-local inside
  the current warehouse/comb/ridge trio
- allow one narrow provenance packet only when the trio still classifies the
  behavior but corpus policy becomes the smallest unresolved question
- reopen breadth only when a new weighted family escapes the trio or when a
  benchmark-useful family is too unstable for the shared smoke-correctness pack

Why this branch wins:

- it matches the strongest post-`C008` evidence: repeated weighted selection
  cycles keep sharpening warehouse-local mechanism questions, not exposing a
  missing corpus family
- it reduces the remaining ambiguity honestly: the open question is now how to
  triage future reopen requests, not whether the current six-scenario pack is
  already too narrow
- it stays bounded to corpus policy and fixture-tier discipline without mixing
  in new generators, broader manifests, or algorithm-specific claims

Why the others were deferred:

- Reopening breadth now would contradict `C050` and `C059`, which both say the
  current warehouse/comb/ridge controls are still discriminative enough.
- Leaving the provenance rule implicit would keep future corpus cycles arguing
  from the same phrase without an operational distinction between
  documentation-only clarifications and real breadth gaps.

## Next move

Keep the weighted corpus parked until one of these becomes true:

- a future weighted failure cannot be classified inside the current
  `weighted-ridge-bands`, `weighted-warehouse-lanes`, and
  `weighted-heuristic-traps` trio
- a future weighted case is useful for benchmark comparison but is too unstable
  for the current shared smoke-correctness pack
- the smallest unresolved question becomes corpus policy on an already
  classified scenario, in which case reopen with one narrow provenance packet
  only
