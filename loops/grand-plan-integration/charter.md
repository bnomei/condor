# Charter -- grand-plan-integration

Meta:
- Loop: grand-plan-integration -- repo-grounded rerank for the next
  post-practical-navmesh packet
- Kind: explore
- Status: ready
- Depends on: `pathfinding-algorithm-bakeoff`
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/grand-plan-integration/`
- Fixed surfaces:
  - `src/`
  - `benches/`
  - external services
  - repository history
- Resource locks:
  - none

## Objective

- Rerank the first post-practical-navmesh bounded packet from the updated
  any-angle, replanning, practical-navmesh, hierarchy, and exact-continuous
  baseline, then emit exactly one next implementation-ready spec only if repo
  evidence clearly outranks the alternatives.

## Success metric

- Primary metric: one repo-tracked roadmap update plus one emitted ready spec
  that records explicit defers and a delegation-ready first task
- Secondary metrics:
  - one durable loop result for the reopened rerank
  - explicit ranking against the nearest alternatives
  - no broad family rebundling

## Baseline

- Source: `docs/grand-plan-v1.md`, `specs/index.md`, `specs/_handoff.md`, and
  `loops/_handoff.md`
- Value: the earlier rerank is now stale because `d-star-lite-v0`,
  `lazy-theta-star-v0`, `channel-search-v0`, `ta-star-v0`,
  `prepared-navmesh-foundation-v0`, and `tra-star-v0` are all landed
- Comparison rule: keep only a rerank packet that names one next spec and
  explains why the nearest alternatives remain deferred

## Evaluator

- Command(s):
  - repo search and control-plane consistency checks
- Expected artifacts:
  - one reranked roadmap doc under `docs/`
  - one loop record under `loops/grand-plan-integration/`
  - at most one emitted ready spec under `specs/`
- Time budget: one bounded planning cycle

## Keep / Revert Rule

- Keep if:
  - the rerank emits exactly one bounded next packet
  - the rerank stays consistent with the current handoff state
  - the emitted packet leaves broader family bundles and surface widens
    explicitly deferred
- Revert if:
  - the rerank cannot distinguish a single next packet from the nearest
    alternatives
  - the proposed packet needs another public contract change before it is
    implementation-ready
  - the packet reopens a broad family branch instead of choosing one bounded
    descendant

## Promotion Gate

- Emit a spec only when one candidate clearly reuses the current public
  surface with bounded write scope, explicit defers, and a delegation-ready
  `T001`.

## Stop Conditions

- the repo evidence cannot rank `Anya`, `FieldDStar`, and the next
  pragmatic-navmesh follow-on cleanly
- the strongest candidate still requires movement-model or contract widening
- reopening exact-continuous or benchmark refill work becomes necessary before
  any bounded next packet can be justified

## Emit spec if

- `Anya` or another single descendant clearly reuses the current public
  surface without another contract change
