# C018 post-fallback-foundation rerank emit-spec

Date: 2026-03-16
Loop: `grand-plan-integration`
Cycle: `C018`
Status: `emit-spec`
Spec emitted: `field-d-star-fallback-v0`

## Ranked candidates

1. direct fallback `FieldDStar` descendant
2. concrete post-cost-aware practical-navmesh descendant

## Decision

Emit `field-d-star-fallback-v0`.

## Why this branch won

- `fallback-replanning-foundation-v0` is now landed, so the shared fallback
  result/helper/trace surface already exists on the interpolated replanning
  lane.
- That makes direct fallback `FieldDStar` reuse-first and low ambiguity.
- The practical-navmesh branch is still unchanged from its parked family-level
  narrowing and still does not expose one concrete descendant.

## Exact next move

- Reserve `T001` in `specs/field-d-star-fallback-v0/tasks.md`.
