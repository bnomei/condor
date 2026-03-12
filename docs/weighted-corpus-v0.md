# Weighted Corpus v0

This document is the output artifact for `map-corpus-excavation/C002`.
It freezes the first weighted-corpus expansion direction for `condor` now that
the frozen weighted `v0` pack is strong enough to distinguish `AStar` from
`Dijkstra`, but still too small to justify broad weighted algorithm
proliferation.

## 1. Why A Weighted Corpus Follow-Up Is Needed

The current weighted lane is useful but narrow:

- the frozen weighted benchmark pack contains only three scenarios
- all three weighted benchmark scenarios are small
- the executable weighted correctness pack still contains only three toy cases

That means the next leverage is evaluator breadth, not a third weighted
algorithm.

## 2. Selection Rule

The next weighted corpus additions should be:

- deterministic and reproducible from tracked seeds or parameters
- medium-sized enough to surface runtime shape differences
- explicitly weighted, not just blocked/unblocked with one expensive cell
- diverse across structured, terrain-like, and adversarial weighted behavior
- implementable without pulling raw external datasets into the repo yet

This keeps the next weighted pack inside the current `v0` provenance rules.

## 3. Starter Weighted Families

The first weighted expansion shortlist should be:

- `weighted-ridge-bands`
  - deterministic scalar-field or banded-terrain generator
  - purpose: broader terrain-like cost gradients without external ingest
- `weighted-rooms-detours`
  - rooms-and-corridors layouts where the geometrically direct route crosses
    expensive passages and the cheaper route requires a longer structural detour
  - purpose: separate geometric proximity from optimal weighted cost
- `weighted-city-tolls`
  - city-block or campus-style layouts with a few expensive arterial crossings
    and cheaper side-street alternatives
  - purpose: structured human-like weighted routing
- `weighted-warehouse-lanes`
  - aisle layouts with alternating cheap and expensive movement corridors
  - purpose: expose weighted tradeoffs on the existing structured synthetic lane
- `weighted-heuristic-traps`
  - adversarial maps whose Euclidean or Manhattan closeness hides high-cost
    plateaus or toll barriers
  - purpose: stress weighted heuristic quality rather than only frontier growth

## 4. Promotion Priority

The next bounded weighted expansion should prioritize:

1. one broader structured-terrain family
2. one structured human-like family
3. one adversarial weighted family

That mix gives better evaluator breadth than adding several variants of the
current toy detour/chokepoint shapes.

## 5. Deferred For Later

Still defer:

- raw topographical or city datasets
- external ingest and normalization pipelines
- licensing and refresh rules for third-party sources
- continuous polygonal scenes for TFS

Those all belong behind later foundation work rather than the next weighted
corpus packet.

## 6. Next Questions

The next bounded choices are:

- whether to emit `weighted-benchmark-pack-expansion-v0`
- whether to emit a broader `fixture-manifest-v0` descendant that can carry
  weighted corpus metadata cleanly
- which deterministic generator parameters and map sizes should define the
  first promoted weighted expansion wave
