# Charter -- grand-plan-integration

Meta:
- Loop: grand-plan-integration -- Tavily-backed roadmap integration for the
  next six single-agent expansion lanes
- Kind: explore
- Status: paused
- Depends on: `map-corpus-excavation`, `correctness-oracle-matrix`,
  `benchmark-harness-foundation`, `pathfinding-algorithm-bakeoff`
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

- Turn the current roadmap discussion into a durable program packet that
  records ordering, research basis, explicit defers, and implementation-ready
  specs for the next six planned lanes.

## Success metric

- Primary metric: one repo-tracked roadmap document plus six emitted
  implementation-ready specs that agree on sequencing and dependencies
- Secondary metrics:
  - explicit defer list
  - Tavily-backed source traceability
  - alignment with the current `navmesh-exact-mesh-adapter-v0` checkpoint

## Baseline

- Source: `docs/pathfinding-program.md` plus the paused
  `pathfinding-algorithm-bakeoff` checkpoint at `navmesh-exact-mesh-adapter-v0`
- Value: program direction exists, but the next-wave sequencing is not yet
  encoded as a durable loop/spec packet
- Comparison rule: keep only a roadmap packet that is more actionable than the
  suggestion docs and more coherent than a loose backlog

## Evaluator

- Command(s):
  - repo search and artifact consistency checks
- Expected artifacts:
  - one roadmap doc under `docs/`
  - one loop record under `loops/grand-plan-integration/`
  - six ready specs under `specs/`
- Time budget: one bounded planning cycle

## Keep / Revert Rule

- Keep if:
  - the new packet records a coherent order, preserves the current adapter
    checkpoint, and emits bounded specs instead of wishlist prose
- Revert if:
  - the packet contradicts current handoff state
  - the packet forces deferred categories back into scope
  - the packet emits specs that still hide major contract questions

## Promotion Gate

- Emit specs once the research-backed roadmap can name concrete write scopes,
  dependencies, and validation paths for each of the six items.

## Stop Conditions

- the repo still lacks enough local evidence to choose between contract shapes
- the current paused navmesh adapter checkpoint would be invalidated by the
  roadmap packet
- the research basis remains too broad to distill into bounded specs

## Emit spec if

- benchmark atlas ingestion and pack/report widening become bounded
- current 4-way grid reachability can land without API redesign
- any-angle, practical navmesh, replanning, or hierarchical work can be
  expressed as explicit contract packets

