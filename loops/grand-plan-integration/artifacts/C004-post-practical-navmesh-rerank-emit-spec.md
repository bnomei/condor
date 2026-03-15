# C004 -- Post Practical Navmesh Rerank

## Hypothesis

Now that the first any-angle, replanning, and pragmatic-navmesh descendants
are all landed, the next honest roadmap step is to rank the remaining
post-foundation descendants by public-surface stability and evaluator
readiness, then emit only the strongest bounded packet.

## Baseline

The prior rerank in `docs/grand-plan-v1.md` is stale because the first queued
descendants from that packet are now landed:

- `d-star-lite-v0`
- `lazy-theta-star-v0`
- `channel-search-v0`
- `ta-star-v0`
- `prepared-navmesh-foundation-v0`
- `tra-star-v0`

The new decision starts from three plausible follow-ons:

- `anya-v0`
- `field-d-star-v0`
- a narrower post-`tra-star-v0` practical-navmesh follow-on

## Decision

Keep the rerank and emit `anya-v0` as the next ready packet.

Updated order:

1. `anya-v0`
2. `field-d-star-v0`
3. post-`tra-star-v0` practical-navmesh follow-on

## Why this order

- `anya-v0` is first because the any-angle lane already has a reusable public
  contract, shared line-of-sight helpers, two concrete descendants on that
  same surface, and a stable benchmark/report flow that explicitly prepares
  for `Anya`.
- `field-d-star-v0` is second because the replanning lane is strong, but the
  current control plane still treats `FieldDStar` as movement and evaluation
  widening rather than a drop-in descendant on the existing contract.
- practical-navmesh stays third because the lane now has four landed bounded
  packets, so the next move needs a narrower descendant choice than the old
  deferred family branch.

## Evidence

- `docs/grand-plan-v1.md` records the updated roadmap ranking.
- `specs/anya-v0/` captures the next bounded implementation packet.
- `specs/index.md` now promotes `anya-v0` into the ready-spec slot and keeps
  `field-d-star-v0` plus the broader pragmatic-navmesh family branch deferred.

## Defers

- keep `field-d-star-v0` deferred until a float/interpolated replanning
  surface is justified
- keep broader pragmatic-navmesh family rebundling deferred until one concrete
  post-`tra-star-v0` descendant outranks the alternatives
- keep atlas/corpus refill work, interactive visual lab, and MAPF outside this
  packet
