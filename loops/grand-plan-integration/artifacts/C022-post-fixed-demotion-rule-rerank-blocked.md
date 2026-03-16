# C022 -- grand-plan rerank after fixed-demotion-rule landing (blocked)

## Outcome

- Status: `blocked`
- Emitted packet: none

## Comparison outcome

- `tra-star-waypoint-database-fixed-demotion-rule-v0` is now landed as the
  next concrete post-promotion practical-navmesh descendant.
- The remaining practical-navmesh follow-ons still collapse to broader
  post-demotion family buckets rather than one concrete bounded packet.
- The replanning lane still narrows only to broader rebundling rather than one
  bounded follow-on packet.

## Honest stopping point

- No additional spec can be emitted without inventing a family boundary.
- Smallest honest next move: keep `grand-plan-integration` parked until one
  post-demotion practical-navmesh descendant or one narrower replanning
  rebundling slice becomes concrete enough to emit honestly.
