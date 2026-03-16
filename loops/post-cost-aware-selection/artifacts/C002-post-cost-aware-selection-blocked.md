# C002 post-cost-aware selection blocked

Date: 2026-03-16
Loop: `post-cost-aware-selection`
Cycle: `C002`
Status: `blocked`
Spec emitted: none

## Decision

Emit no new practical-navmesh descendant.

## Why the branch is still not bounded

- `tra-star-waypoint-database-cost-aware-eviction-v0` already landed the
  obvious reuse-first combination of one fixed cost-aware eviction formula and
  one fixed segmented probation/protected cache shape.
- That means the remaining repo-grounded options are still broader policy
  families, not one concrete descendant:
  - alternate scored/cost-aware formulas
  - alternate admission or retention policy
  - broader multi-tier structure beyond the landed fixed shape
- Emitting a new packet from the current evidence would invent a descendant
  name rather than reuse a documented control-plane boundary.

## Exact next move

- Keep the practical-navmesh lane parked until one concrete post-cost-aware
  policy slice is documented strongly enough to emit without guessing.
