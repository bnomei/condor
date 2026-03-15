# C004 -- Next Wave Rerank

## Hypothesis

Now that the post-adapter program wave is implemented, the next honest roadmap
step is to rank descendants by reusable contract leverage and evaluator
readiness, then emit only the strongest bounded packet.

## Baseline

The prior roadmap packet in `docs/grand-plan-v0.md` is fully landed. The new
decision starts from the likely next candidates recorded in `specs/index.md`:

- `d-star-lite-v0`
- `lazy-theta-star-v0`
- `channel-search-family-v0`

## Decision

Keep the rerank and emit `d-star-lite-v0` as the next ready packet.

Updated order:

1. `d-star-lite-v0`
2. `lazy-theta-star-v0`
3. `channel-search-family-v0`

## Why this order

- `d-star-lite-v0` is first because the replanning lane now has a reusable
  public contract, deterministic trace fixtures, and a canonical report
  artifact, but only one concrete algorithm on that surface.
- `lazy-theta-star-v0` is second because the any-angle lane is stable and
  benchmarkable, but proving a second replanner against the new trace-report
  shape has higher immediate leverage than a second any-angle search variant.
- `channel-search-family-v0` is third because the practical-navmesh substrate
  is ready, but the family still spans more first-descendant narrowing than
  the other two candidates.

## Evidence

- `docs/grand-plan-v1.md` records the updated roadmap ranking.
- `specs/d-star-lite-v0/` captures the next bounded implementation packet.
- `specs/index.md` now promotes `d-star-lite-v0` into the ready-spec slot and
  keeps the other two descendants queued behind it.

## Defers

- keep atlas/corpus refill work behind reopen-on-evidence
- keep `Anya`, `FieldDStar`, `TA*`, and `TRA*` deferred
- keep interactive visual lab and MAPF outside this wave
