# C013 -- post-moving-goal rerank emit-spec

## Outcome

- `C013` completed with `emit-spec`.
- Emitted packet: `field-d-star-moving-goal-v0`.

## Comparison result

1. `field-d-star-moving-goal-v0`
2. partial-path or fallback `FieldDStar` follow-on
3. post-cost-aware practical-navmesh follow-on
4. broader replanning rebundling

## Why this packet is now honest

- `moving-goal-replanning-foundation-v0` is now landed, so the goal-update
  contract and deterministic moving-goal trace/report substrate already exist
  on the interpolated replanning lane.
- direct moving-goal `FieldDStar` now reuses a landed public surface instead
  of requiring another contract packet.
- partial-path or fallback `FieldDStar` work still needs a broader
  request/result-surface decision than one bounded descendant packet.
- the post-cost-aware practical-navmesh lane remains parked because its
  remaining repo-grounded options are still broader scored/cost-aware versus
  broader multi-tier policy families, not one concrete descendant.
- broad replanning rebundling remains a family packet rather than one
  implementation-ready slice.

## Deferred after this rerank

- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broader replanning rebundling
- broader post-cost-aware practical-navmesh policy families

## Exact next move

- reserve `specs/field-d-star-moving-goal-v0/tasks.md` `T001`
