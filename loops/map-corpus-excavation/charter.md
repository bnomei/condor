# Charter -- map-corpus-excavation

Meta:
- Loop: map-corpus-excavation -- map corpus excavation
- Kind: explore
- Status: ready
- Depends on: none
- Mutable surfaces:
  - `docs/`
  - `loops/map-corpus-excavation/`
  - `fixtures/`
  - `data/`
  - `scripts/`
- Fixed surfaces:
  - `src/`
  - performance claims
- Resource locks:
  - none

## Objective
- Define which map families this project should care about, how they are sourced or generated, and which ones belong in correctness fixtures versus benchmark fixtures versus broad exploration corpora.

## Success metric
- Primary metric: a stable `v0` corpus taxonomy with provenance and deterministic reproduction rules
- Secondary metrics:
  - source diversity
  - fixture usefulness
  - benchmark relevance

## Baseline
- Source: the current overview doc only names map size and obstacle density
- Value: no corpus taxonomy yet
- Comparison rule: keep changes that sharpen corpus tiers, provenance rules, or fixture selection criteria

## Evaluator
- Command(s):
  - `rg -n "map|maze|terrain|city|benchmark" docs loops`
- Expected artifacts:
  - documented corpus tiers
  - first shortlist of map families and sources
  - explicit provenance and determinism notes
- Time budget: one source family, taxonomy refinement, or fixture-tier decision per cycle

## Keep / Revert Rule
- Keep if:
  - the cycle reduces ambiguity about which map families matter and how they should be used
- Revert if:
  - the cycle broadens the search space without improving selection or provenance discipline

## Promotion Gate
- Emit a spec once a generator, parser, sourcing pipeline, or fixture-pack format becomes bounded enough to implement directly.

## Stop Conditions
- corpus candidates lack clear provenance or licensing
- the loop starts making algorithm-specific claims that belong elsewhere
- there is no stable distinction between correctness fixtures and benchmark fixtures

## Emit spec if
- a synthetic generator pack is chosen for implementation
- an external-source ingest path is clear and bounded
- a fixture manifest format becomes stable
