# C080 post-adapter rerank blocked

## Objective

Advance exactly one fresh selection cycle from the already-landed post-adapter
baseline without replaying `navmesh-exact-mesh-adapter-v0` or any already-landed
post-adapter descendant.

## Evidence reviewed

- `loops/pathfinding-algorithm-bakeoff/ledger.md`
- `loops/pathfinding-algorithm-bakeoff/state.json`
- `loops/pathfinding-algorithm-bakeoff/results.jsonl`
- `loops/_handoff.md`
- `docs/pathfinding-program.md`
- `docs/grand-plan-v1.md`

## Decision

Blocked. No new spec is emitted in this cycle.

## Why no spec was emitted

- `navmesh-exact-mesh-adapter-v0` is already implemented on the live repo
  state, so replaying it would be dishonest.
- The emitted post-adapter program wave is also already landed, including the
  practical-navmesh descendants and the later `field-d-star-v0` packet.
- The surviving post-`FieldDStar` replanning branch is still narrowed only to
  moving-goal, partial-path, and broader rebundling families.
- The surviving post-cost-aware practical-navmesh branch is still narrowed only
  to broader scored/cost-aware and broader multi-tier families.
- The weighted warehouse branch remains selection-shaped rather than one fresh
  bounded implementation packet on the current repo evidence.

## Exact next move

Keep `pathfinding-algorithm-bakeoff` parked until one concrete next bounded
packet becomes repo-grounded from the live post-adapter baseline. Do not replay
`navmesh-exact-mesh-adapter-v0` or any already-landed post-adapter spec.
