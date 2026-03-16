# C003 post-cost-aware selection blocked

Date: 2026-03-16
Loop: `post-cost-aware-selection`
Cycle: `C003`
Status: `blocked`
Spec emitted: none

## Decision

Emit no new practical-navmesh descendant.

## Why the branch is still not bounded

- `tra-star-waypoint-database-cost-aware-eviction-v0` already landed the
  obvious reuse-first combination of one fixed cost-aware eviction formula and
  one fixed segmented probation/protected cache shape.
- The remaining branch is now explicit about its next decision surface:
  admission/retention policy on top of that landed cache shape.
- The repo still does not document one concrete admission/retention descendant
  name, threshold, or invariant boundary strongly enough to emit without
  guessing.
- Alternate scoring formulas and broader multi-tier structure remain co-equal
  family-level alternatives, so emitting a spec here would still invent a
  packet boundary.

## Exact next move

- Keep the practical-navmesh lane parked until one concrete post-cost-aware
  admission/retention policy slice is documented strongly enough to emit.
