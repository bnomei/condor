# C008 weighted evaluator reopen check keep

## Objective

Determine whether the live six-scenario weighted evaluator has become too
narrow and now justifies one new bounded corpus or evaluator packet.

## Evidence reviewed

- `docs/weighted-corpus-v0.md`
- `loops/map-corpus-excavation/ledger.md`
- `loops/map-corpus-excavation/results.jsonl`
- `loops/_handoff.md`
- `specs/_handoff.md`

## Decision

Keep the lane parked. No spec is emitted.

## Why no spec was emitted

- The current six-scenario weighted pack is already codified as three starter
  micro-controls plus three broad-family discriminators.
- The live repo control plane does not document a new weighted failure family
  outside the current `weighted-ridge-bands`, `weighted-warehouse-lanes`, and
  `weighted-heuristic-traps` trio.
- The weighted reopen rule already says to stay parked while the active
  weighted question remains mechanism-local inside that trio.
- No narrower corpus-side metadata or provenance ambiguity has become the
  minimum remaining discriminator since the lineage and usage-class matrix was
  added.

## Exact next move

Keep `map-corpus-excavation` parked until a future weighted question cannot be
classified inside the current terrain-like, structured, and adversarial trio,
or until one narrower lineage/provenance decision becomes the minimum remaining
discriminator.
