# Loop Ledger -- grand-plan-integration

Meta:
- Loop: grand-plan-integration -- repo-grounded rerank for the next
  post-practical-navmesh packet
- Kind: explore
- Status: parked
- Mutable surfaces:
  - `docs/`
  - `specs/`
  - `loops/grand-plan-integration/`
- Resource locks:
  - none

## Current baseline

- `moving-goal-replanning-foundation-v0` is landed.
- `field-d-star-v0` remains landed as the fixed-goal descendant on the
  interpolated replanning lane.
- `field-d-star-moving-goal-v0` is landed as the first direct descendant on
  the mutable-goal interpolated replanning lane.
- `partial-path-replanning-foundation-v0` is landed as the shared
  partial-path result/helper substrate on the interpolated replanning lane.
- `field-d-star-partial-path-v0` is landed as the first direct partial-path
  descendant on the interpolated replanning lane.
- `fallback-replanning-foundation-v0` is landed as the shared degenerate
  fallback result/helper substrate on the interpolated replanning lane.
- `field-d-star-fallback-v0` is landed as the first direct fallback
  descendant on the interpolated replanning lane.
- `tra-star-waypoint-database-fixed-admission-threshold-v0` is landed as the
  next concrete post-cost-aware practical-navmesh descendant.
- `tra-star-waypoint-database-fixed-promotion-rule-v0` is landed as the next
  concrete post-threshold practical-navmesh descendant.
- `tra-star-waypoint-database-fixed-demotion-rule-v0` is landed as the next
  concrete post-promotion practical-navmesh descendant.
- `tra-star-waypoint-database-policy-profile-v1` is landed as the stable `V1`
  waypoint-cache policy surface on the same prepared practical-navmesh lane.
- `solver-portfolio-api-v0` is landed as the thin recommendation facade over
  the repo’s current best-current picks.

## Best known result

- `C026` completed with `emit-spec` and emitted one next packet.

## Latest cycle result

- `C026` completed with `emit-spec`.
- Emitted spec: `solver-portfolio-integration-guide-v0`.
- Smallest honest next move after this control-plane step: reserve
  `solver-portfolio-integration-guide-v0/T001`.

## Active hypothesis

- After `solver-portfolio-api-v0` lands, the highest-leverage next honest move
  may be a bounded productization follow-on if the repo already documents the
  current picks strongly enough to support one canonical integration packet.

## In Flight

- None.

## Blocked

- The replanning lane has no further bounded direct descendant ready; the
  remaining work is broader rebundling rather than one concrete packet.
- The remaining practical-navmesh and broader productization follow-ons beyond
  the emitted guide packet still collapse to family-level buckets rather than
  one concrete packet.

## Next cycle

- No immediate loop cycle is required.
- Hand off to `specs/solver-portfolio-integration-guide-v0/` `T001`.

## Spec candidates

- Ready:
  - `solver-portfolio-integration-guide-v0`
- Pending narrowing:
  - one post-policy-profile practical-navmesh descendant beyond
    `tra-star-waypoint-database-policy-profile-v1`
  - one narrower replanning rebundling slice if the repo documents one
  - one narrower productization follow-on beyond `solver-portfolio-api-v0`

## 2026-03-16 — C024 blocked

- `C024` completed with `blocked` and emitted no spec.
- Comparison outcome after `tra-star-waypoint-database-policy-profile-v1`
  landing:
  - the practical-navmesh branch advanced by one stable user-facing
    consolidation packet, but the remaining follow-ons still collapse to
    broader post-policy-profile family buckets rather than one concrete packet
  - the remaining replanning work is still broader post-helper rebundling
    rather than one bounded follow-on packet
- Smallest honest next move: keep `grand-plan-integration` parked until one of
  those branches narrows to one concrete bounded packet.

## 2026-03-16 — C025 blocked

- `C025` completed with `blocked` and emitted no spec.
- Comparison outcome after `solver-portfolio-api-v0` landing:
  - the productization pivot advanced by one concrete user-facing
    recommendation packet, but no next productization follow-on is documented
    below family level
  - practical-navmesh still remains narrowed only to broader post-policy-
    profile family buckets
  - replanning still remains narrowed only to broader post-helper rebundling
    families
- Smallest honest next move: keep `grand-plan-integration` parked until one of
  those branches narrows to one concrete bounded packet.

## 2026-03-16 — C026 emit-spec

- `C026` completed with `emit-spec`.
- Comparison outcome from the latest baseline:
  - `solver-portfolio-api-v0` already productizes the current picks, and the
    README still makes the split public API boundary explicit
  - that makes a canonical integration guide the narrowest honest
    productization follow-on
  - practical-navmesh and replanning remain family-level buckets
- Emitted spec: `solver-portfolio-integration-guide-v0`.
- Smallest honest next move: reserve
  `solver-portfolio-integration-guide-v0/T001`.

## 2026-03-16 — C022 blocked

- `C022` completed with `blocked` and emitted no spec.
- Comparison outcome after
  `tra-star-waypoint-database-fixed-demotion-rule-v0` landing:
  - the practical-navmesh branch has advanced by one concrete descendant, but
    the remaining follow-ons still collapse to broader post-demotion family
    buckets rather than one concrete packet
  - the remaining replanning work is still broader rebundling rather than one
    bounded follow-on packet
- Smallest honest next move: keep `grand-plan-integration` parked until one of
  those branches narrows to one concrete bounded packet.

## Notes

## 2026-03-16 — C020 blocked

- `C020` completed with `blocked` and emitted no spec.
- Comparison outcome after
  `tra-star-waypoint-database-fixed-admission-threshold-v0` landing:
  - the practical-navmesh branch has advanced by one concrete descendant, but
    the remaining follow-ons still collapse to broader post-threshold family
    buckets rather than one concrete packet
  - the remaining replanning work is still broader rebundling rather than one
    bounded follow-on packet
- Smallest honest next move: keep `grand-plan-integration` parked until one of
  those branches narrows to one concrete bounded packet.

- `C005` blocker was partially resolved by follow-on narrowing loops that
  emitted `tra-star-portal-transition-cache-v0` and
  `tra-star-waypoint-database-static-v0`.
- `C006` keeps broad practical-navmesh family rebundling and ad hoc successor
  guessing deferred.

## 2026-03-15 — C007 blocked

- `C007` completed with `blocked` and emitted no spec.
- Comparison outcome after `tra-star-waypoint-database-lazy-query-v0` landing:
  - `field-d-star-v0` remains deferred because no bounded float/interpolated replanning-surface widening packet is implementation-ready.
  - practical-navmesh remains the leading lane, but the next concrete post-lazy-query descendant is not yet selected.
- Single unresolved control-plane gap: one concrete reuse-first post-lazy-query practical-navmesh descendant remains unselected.
- Smallest honest next move: run `loops/post-lazy-waypoint-selection/` `C001` to select exactly one concrete descendant.

## 2026-03-15 — C008 blocked

- `C008` completed with `blocked` and emitted no spec.
- Comparison outcome after `tra-star-waypoint-database-adaptive-lru-v0`
  landing:
  - `field-d-star-v0` remains deferred because no bounded float/interpolated
    replanning-surface widening packet is implementation-ready.
  - practical-navmesh remains the leading immediate lane, but the next
    concrete post-adaptive-LRU descendant is not yet selected.
- Single unresolved control-plane gap: one concrete reuse-first post-adaptive-
  LRU practical-navmesh descendant remains unselected.
- Smallest honest next move: run one short post-adaptive-LRU practical-navmesh
  narrowing cycle that selects exactly one concrete descendant.

## 2026-03-15 — C009 blocked

- `C009` completed with `blocked` and emitted no spec.
- Comparison outcome after `tra-star-waypoint-database-two-tier-lru-v0`
  landing:
  - `field-d-star-v0` remains deferred because no bounded float/interpolated
    replanning-surface widening packet is implementation-ready.
  - practical-navmesh remains the leading immediate lane, but the next
    concrete post-two-tier-LRU descendant is not yet selected.
- Single unresolved control-plane gap: one concrete reuse-first post-two-tier-
  LRU practical-navmesh descendant remains unselected.
- Smallest honest next move: run one short post-two-tier-LRU practical-navmesh
  narrowing cycle that selects exactly one concrete descendant.

## 2026-03-15 — C010 blocked

- `C010` completed with `blocked` and emitted no spec.
- Comparison outcome after `tra-star-waypoint-database-cost-aware-eviction-v0`
  landing:
  - `field-d-star-v0` remains deferred because no bounded float/interpolated
    replanning-surface widening packet is implementation-ready.
  - practical-navmesh remains the leading immediate lane, but the remaining
    post-cost-aware candidates are still family-level buckets rather than one
    concrete descendant.
- Single unresolved control-plane gap: one concrete reuse-first post-cost-aware
  practical-navmesh descendant remains unselected.
- Smallest honest next move: run one short post-cost-aware practical-navmesh
  narrowing cycle; if the repo evidence still cannot narrow beyond family-level
  buckets, keep the lane blocked rather than inventing a packet.

## 2026-03-15 — C011 emit-spec

- `C011` completed with `emit-spec`.
- Comparison outcome after `interpolated-replanning-foundation-v0` landing:
  - `field-d-star-v0` is now implementation-ready as the next bounded
    descendant because the explicit interpolated-surface blocker is resolved.
  - practical-navmesh stays parked because the remaining post-cost-aware
    options are still family-level buckets rather than one concrete
    descendant.
- Emitted spec: `field-d-star-v0`.
- Smallest honest next move: implement `field-d-star-v0`.

## 2026-03-16 — C012 blocked

- `C012` completed with `blocked` and emitted no spec.
- Comparison outcome after `field-d-star-v0` landing:
  - the replanning lane remains active, but the remaining post-`FieldDStar`
    options are still moving-goal, partial-path, and rebundling family
    buckets rather than one concrete descendant
  - the practical-navmesh lane remains parked because the remaining
    post-cost-aware options are still broader scored/cost-aware versus
    broader multi-tier family buckets rather than one concrete descendant
- Smallest honest next move: keep both branches parked until one concrete
  descendant is documented strongly enough to emit without inventing a packet.

## 2026-03-16 — C013 emit-spec

- `C013` completed with `emit-spec`.
- Comparison outcome after `moving-goal-replanning-foundation-v0` landing:
  - `field-d-star-moving-goal-v0` is now implementation-ready because the
    mutable-goal contract and deterministic moving-goal trace/report substrate
    are already landed on the interpolated replanning lane
  - the post-cost-aware practical-navmesh lane remains parked because the
    remaining options are still broader scored/cost-aware versus broader
    multi-tier family buckets rather than one concrete descendant
- Emitted spec: `field-d-star-moving-goal-v0`.
- Smallest honest next move: reserve `T001` in
  `specs/field-d-star-moving-goal-v0/tasks.md`.

## 2026-03-16 — C014 blocked

- `C014` completed with `blocked` and emitted no spec.
- Comparison outcome after `field-d-star-moving-goal-v0` landing:
  - the replanning lane remains the most plausible next branch, but the
    remaining partial-path or fallback work still needs a broader
    return-surface decision before one bounded descendant can be emitted
    honestly
  - the practical-navmesh lane remains parked because the remaining
    post-cost-aware options are still broader scored/cost-aware versus
    broader multi-tier family buckets rather than one concrete descendant
- Smallest honest next move: keep both branches parked until one concrete
  bounded descendant is repo-grounded strongly enough to emit without
  inventing a packet.

## 2026-03-16 — C015 blocked

- `C015` completed with `blocked` and emitted no spec.
- Forced comparison outcome between the only two allowed candidates:
  - partial-path or fallback replanning remains first, but still fails
    boundedness because the repo only documents a broader return-surface
    decision rather than one concrete packet
  - post-cost-aware practical-navmesh remains second and still fails
    boundedness because the repo only documents broader scored/cost-aware
    versus broader multi-tier families rather than one concrete descendant
- Smallest honest next move: keep `grand-plan-integration` parked until one
  of those two branches narrows to one concrete bounded packet.

## 2026-03-16 — C016 emit-spec

- `C016` completed with `emit-spec`.
- Comparison outcome after `partial-path-replanning-foundation-v0` landing:
  - `field-d-star-partial-path-v0` is now implementation-ready because the
    shared partial-path result/helper/trace substrate is already landed on the
    interpolated replanning lane
  - the practical-navmesh lane remains parked because the remaining
    post-cost-aware options are still broader scored/cost-aware versus
    broader multi-tier family buckets rather than one concrete descendant
  - fallback return-surface work remains deferred because it is broader and
    more ambiguous than one direct partial-path descendant
- Emitted spec: `field-d-star-partial-path-v0`.
- Smallest honest next move: reserve `T001` in
  `specs/field-d-star-partial-path-v0/tasks.md`.

## 2026-03-16 — C017 blocked

- `C017` completed with `blocked` and emitted no spec.
- Comparison outcome after `field-d-star-partial-path-v0` landing:
  - fallback now leads the replanning branch, but still fails boundedness
    because it needs a broader return-surface decision than one concrete
    packet
  - the practical-navmesh branch remains parked because the remaining
    post-cost-aware options are still broader scored/cost-aware versus
    broader multi-tier family buckets rather than one concrete descendant
- Smallest honest next move: keep the loop parked until one of those two
  branches narrows to one concrete bounded packet.

## 2026-03-16 — C018 emit-spec

- `C018` completed with `emit-spec`.
- Comparison outcome after `fallback-replanning-foundation-v0` landing:
  - `field-d-star-fallback-v0` is now implementation-ready because the shared
    fallback result/helper/trace substrate is already landed on the
    interpolated replanning lane
  - the practical-navmesh branch remains parked because the remaining
    post-cost-aware options are still broader scored/cost-aware versus
    broader multi-tier family buckets rather than one concrete descendant
- Emitted spec: `field-d-star-fallback-v0`.
- Smallest honest next move: reserve `T001` in
  `specs/field-d-star-fallback-v0/tasks.md`.

## 2026-03-16 — C019 blocked

- `C019` completed with `blocked` and emitted no spec.
- Comparison outcome after `field-d-star-fallback-v0` landing:
  - the practical-navmesh branch now leads, but still fails boundedness
    because the remaining options are broader scored/cost-aware versus broader
    multi-tier families rather than one concrete descendant
  - the remaining replanning work is still broader rebundling rather than one
    bounded follow-on packet
- Smallest honest next move: keep the loop parked until one concrete
  post-cost-aware practical-navmesh descendant is documented strongly enough
  to emit without guessing.

## 2026-03-16 — C023 blocked

- `C023` completed with `blocked`.
- Baseline landed packet:
  - `interpolated-replanning-shared-result-surface-v0`
- Why the rerank remains blocked:
  - practical-navmesh still remains narrowed only to broader post-demotion
    family buckets rather than one concrete descendant
  - replanning advanced by one shared-result-surface rebundling packet, but the
    remaining replanning follow-ons still collapse to broader post-helper
    family buckets rather than one concrete descendant
- Smallest honest next move:
  - keep `grand-plan-integration` parked until either one practical-navmesh
    post-demotion descendant or one replanning post-helper descendant is
    narrowed to one concrete bounded packet.
