# C026 — post-solver-portfolio grand-plan rerank — emit-spec

## Outcome

- Recommendation: `emit-spec`
- Emitted spec: `solver-portfolio-integration-guide-v0`

## Why this packet is honest now

- `solver-portfolio-api-v0` already answers which current solver surface to
  use.
- The README explicitly states that Condor's public API is split by problem
  model rather than one universal trait.
- That makes a canonical integration guide the narrowest honest next
  productization packet: it bridges recommendation to usage without inventing a
  new abstraction layer.

## Why other branches stay deferred

- Practical-navmesh still narrows only to broader post-policy-profile family
  buckets.
- Replanning still narrows only to broader post-helper family buckets.
- Broader productization families beyond this one guide packet remain under-
  narrowed.

## Smallest honest next move

- Reserve `solver-portfolio-integration-guide-v0/T001`.
