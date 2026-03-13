# Weighted Corpus v0

This document is the output artifact for `map-corpus-excavation/C002`.
It freezes the first weighted-corpus expansion direction for `condor` and now
also records the post-expansion reopen rule plus the shared
benchmark/smoke-correctness classification after the weighted `v0` pack grew
from three scenarios to six.

## 1. Why A Weighted Corpus Follow-Up Was Needed

At `C002`, the weighted lane was useful but narrow:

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

## 5. Implemented Breadth Checkpoint

`weighted-benchmark-pack-expansion-v0` is now implemented, so the active
weighted benchmark pack is no longer the original three-scenario starter set.

The current six-scenario `v0` weighted benchmark pack now covers:

- starter control cases: `weighted-detour-7x3`, `weighted-gap-wall-9x9`,
  `weighted-terrain-bands-12x12`
- broader terrain-like control: `weighted-ridge-bands-24x24`
- structured human-like toll routing: `weighted-warehouse-lanes-24x18`
- adversarial weighted stress: `weighted-comb-trap-20x10`

That mix is sufficient for current weighted selection work because it already
separates three distinct behavior buckets:

- terrain-like directional-bias wins where `AStar` remains clearly ahead
- structured warehouse-style losses driven by weak-heuristic post-goal churn
- adversarial comb-style losses driven by long equal-`f` plateaus

### Scenario Lineage Matrix

| Scenario | Family lineage | Generator lineage | Usage class in the shared pack | Why it stays frozen |
| --- | --- | --- | --- | --- |
| `weighted-detour-7x3` | `weighted-detour` | `open-field` | starter micro-control | keeps the smallest weighted direct-vs-detour cost choice easy to audit |
| `weighted-gap-wall-9x9` | `weighted-chokepoint` | `gap-wall` | starter micro-control | keeps one forced expensive crossing and one weighted chokepoint witness |
| `weighted-terrain-bands-12x12` | `structured-terrain` | `open-field` | starter micro-control | pins small terrain-band behavior before the broader ridge case |
| `weighted-ridge-bands-24x24` | `weighted-ridge-bands` | `open-field` | primary terrain-like discriminator | covers the current broader terrain-like win slice |
| `weighted-warehouse-lanes-24x18` | `weighted-warehouse-lanes` | `warehouse-aisles` | primary structured discriminator | covers the warehouse toll-routing loss slice |
| `weighted-comb-trap-20x10` | `weighted-heuristic-traps` | `comb-teeth` | primary adversarial discriminator | covers the equal-`f` plateau stress slice |

Treat that split explicitly:

- the first three scenarios are retained as starter controls for benchmark-scale
  smoke correctness and small weighted regression checks
- the last three scenarios are the current reopen discriminators for
  terrain-like, structured, and adversarial weighted breadth
- `weighted-warehouse-lanes-24x18` is the currently selected structured
  human-like representative; `weighted-city-tolls` remains deferred until a
  later cycle proves the warehouse representative is no longer enough
- a future corpus reopen should first explain why a new weighted case cannot be
  classified inside one of those three primary discriminator families before
  widening the pack

## 6. Shared Fixture Classification

The six-scenario manifest is still the canonical weighted benchmark pack, but
it is no longer benchmark-only.

Treat the frozen manifest as:

- the canonical weighted benchmark pack for report capture and comparative
  runtime analysis
- a benchmark-scale smoke correctness pack for exact-cost and valid-path
  assertions across the current weighted algorithms
- non-canonical at the path-shape level, so correctness checks should assert
  optimal cost and valid movement instead of one exact route

Keep these boundaries explicit:

- toy weighted correctness fixtures still carry explicit no-path coverage and
  any future canonical-path weighted assertions
- manifest `slice` values such as `corpus` and `stress` describe corpus role
  inside the shared pack; they do not mean benchmark-only versus
  correctness-worthy
- future weighted scenarios should join this shared pack only when they are
  deterministic, reproducible, and stable under exact-cost smoke assertions
  without forcing a brittle witness path

## 7. Reopen Rule

Do not reopen weighted corpus breadth just because another weighted mechanism
packet reverts.

Reopen weighted corpus work only if one of these becomes true:

- the next weighted selection question cannot be bounded inside the current
  terrain-like, structured, and adversarial six-scenario mix
- a new unresolved weighted failure family falls outside the current
  `weighted-ridge-bands`, `weighted-warehouse-lanes`, and
  `weighted-heuristic-traps` coverage
- one more narrow provenance/corpus packet becomes the minimum remaining
  discriminator after the current warehouse/comb/ridge controls are exhausted

The starter controls `weighted-detour`, `weighted-chokepoint`, and
`structured-terrain` stay frozen as micro-controls inside the shared pack; they
are not, by themselves, the broad-family reopen targets.

If that last condition triggers, keep the packet narrow:

- refine lineage, family, or usage-class notes on the current frozen scenarios
- resolve whether a current scenario belongs in the shared
  benchmark/smoke-correctness pack or should remain benchmark-first with toy
  correctness support elsewhere
- do not mix that packet with new generators, broader packs, or external ingest

### Minimum Remaining Discriminator Ladder

When a future weighted cycle mentions "one more narrow provenance/corpus
packet", apply this ladder in order:

1. Stay parked when the active weighted question is still mechanism-local
   inside the current `weighted-ridge-bands`, `weighted-warehouse-lanes`, and
   `weighted-heuristic-traps` trio. `C050` and `C059` are the current reference
   cases: both defer corpus reopening because the existing trio still
   discriminates the live warehouse/comb/ridge questions.
2. Open one narrow provenance packet only when the trio still classifies the
   behavior, but corpus policy becomes the minimum remaining discriminator. That
   packet may:
   - tighten lineage or usage-class notes on a frozen scenario
   - decide whether a future weighted case is eligible for the shared
     benchmark-plus-smoke-correctness pack or should stay benchmark-first with
     toy correctness support elsewhere
   - explain why a deferred representative such as `weighted-city-tolls`
     remains dominated by the current `weighted-warehouse-lanes` structured
     representative
3. Reopen breadth only when the current trio no longer bounds the question.
   The trigger must be either:
   - a new weighted failure family that cannot be classified inside the current
     terrain-like, structured, or adversarial trio
   - a later weighted family that matters for benchmark comparison but is too
     unstable for the shared smoke-correctness pack

## 8. Deferred For Later

Still defer:

- raw topographical or city datasets
- external ingest and normalization pipelines
- licensing and refresh rules for third-party sources
- continuous polygonal scenes for TFS

Those all belong behind later foundation work rather than the next weighted
corpus packet.

## 9. Next Questions

The next bounded corpus-side questions are:

- whether future weighted selection exposes a genuinely out-of-corpus failure
  family rather than another warehouse/comb/ridge mechanism question
- whether a later provenance packet becomes the minimum remaining discriminator
  under the ladder above
- whether a future weighted family belongs directly in the shared
  benchmark/smoke-correctness pack or should first stay on a narrower
  benchmark-first or toy-correctness surface
- when a broader `fixture-manifest-v0` descendant is worth the metadata cost
