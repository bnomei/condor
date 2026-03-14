# Loop Ledger -- grand-plan-integration

Meta:
- Loop: grand-plan-integration -- Tavily-backed roadmap integration for the
  next six single-agent expansion lanes
- Kind: explore
- Status: paused
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/grand-plan-integration/`
- Resource locks:
  - none

## Current baseline

- `docs/pathfinding-program.md` is the governing program document
- `specs/navmesh-exact-mesh-adapter-v0/` is the current ready bounded packet
  from the paused algorithm bakeoff loop
- benchmark/report capture is canonical for `uniform`, `weighted`, and
  `continuous`, but not yet for navmesh or atlas-backed packs

## Best known result

- `C001` keeps the roadmap-integration packet after grounding the next wave in
  Tavily research plus repo discovery, recording `docs/grand-plan-v0.md`, and
  emitting six ready specs

## Active hypothesis

- If the repo strengthens benchmark authority and reusable preprocess/stateful
  contracts before broadening into more algorithm families, then the next wave
  can open any-angle, practical navmesh, replanning, and hierarchical lanes
  without breaking the current correctness-first control plane

## In Flight

- (none)

## Blocked

- (none)

## Next cycle

- Keep this loop paused while the repo decides whether to land
  `navmesh-exact-mesh-adapter-v0` immediately and then start
  `benchmark-atlas-foundation-v0`
- Reopen only if the user changes the ordering, if the first emitted specs land
  and need reprioritization, or if deferred categories must be reconsidered

## Spec candidates

- `benchmark-atlas-foundation-v0`
  - Status: ready
  - Location: `specs/benchmark-atlas-foundation-v0/`
  - Reason: benchmark authority and pack/report widening carry the highest
    leverage for every later lane
- `grid-reachability-island-index-v0`
  - Status: ready
  - Location: `specs/grid-reachability-island-index-v0/`
  - Reason: cheap no-path acceleration on the current 4-way contract with no
    API redesign
- `any-angle-grid-foundation-v0`
  - Status: ready
  - Location: `specs/any-angle-grid-foundation-v0/`
  - Reason: the grid lane still lacks an honest any-angle contract and
    `ThetaStar` starting point
- `practical-navmesh-foundation-v0`
  - Status: ready
  - Location: `specs/practical-navmesh-foundation-v0/`
  - Reason: practical navmesh work should begin with corridor/funnel substrate
    after the reusable exact adapter lands
- `dynamic-replanning-foundation-v0`
  - Status: ready
  - Location: `specs/dynamic-replanning-foundation-v0/`
  - Reason: replanning needs its own stateful contract and trace evaluators,
    not another stateless algorithm entry
- `hierarchical-grid-foundation-v0`
  - Status: ready
  - Location: `specs/hierarchical-grid-foundation-v0/`
  - Reason: HPA* needs a preprocess/query contract and atlas-backed larger
    corpora before it can be judged honestly

