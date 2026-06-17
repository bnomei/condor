# Design -- field-d-star-moving-goal-v0

## Summary

The replanning branch now has the missing substrate that blocked a direct
moving-goal descendant:

- `field-d-star-v0` landed the first descendant on the fixed-goal
  interpolated replanning lane
- `moving-goal-replanning-foundation-v0` landed the explicit mutable-goal
  contract plus deterministic moving-goal trace/report support
- the post-cost-aware practical-navmesh branch remains parked at family-level
  policy buckets rather than one concrete descendant

That makes the next honest bounded packet a direct descendant rather than
another surface packet: moving-goal `FieldDStar`.

This packet should stay tight:

- reuse the landed `InterpolatedMovingGoalReplanner` surface
- preserve the fixed-goal `FieldDStar` path unchanged beside the new variant
- reuse the deterministic moving-goal trace pack and report shape
- defer mutable-start policy, partial-path/fallback behavior, and broader
  replanning rebundling

## Repo-grounded basis

- `docs/grand-plan-v1.md`
- `specs/field-d-star-v0/`
- `specs/moving-goal-replanning-foundation-v0/`
- `src/algorithms/field_d_star.rs`
- `src/replanning.rs`
- `examples/capture_replan_report.rs`
- `tests/moving_goal_replanning_foundation_v0.rs`
- `loops/post-cost-aware-selection/`

Planning implication:

- the remaining replanning alternatives are no longer tied at family level
- moving-goal `FieldDStar` reuses a landed public surface and outranks the
  still-parked practical-navmesh branch
- partial-path/fallback still needs a broader return-surface decision, so it
  remains deferred

## Proposed shape

- Extend `FieldDStar` so it implements the landed mutable-goal interpolated
  contract in addition to the fixed-goal interpolated contract.
- Reuse the moving-goal interpolated trace pack for deterministic descendant
  validation.
- Extend the moving-goal capture/report surface so it can emit a canonical
  moving-goal `FieldDStar` artifact beside the foundation moving-goal report.
- Keep docs explicit that mutable-start policy, partial-path/fallback work,
  broader replanning rebundling, and broader practical-navmesh policy
  families remain deferred.

## Key design choices

Reuse the landed mutable-goal interpolated contract.

Why:

- the control-plane blocker was the missing goal-update surface, and that
  blocker is now resolved
- another contract packet would blur the line between foundation and
  descendant work
- the packet should prove descendant reuse on the new surface, not reopen it

Preserve fixed-goal and moving-goal `FieldDStar` coexistence explicitly.

Why:

- the foundation packet required coexistence rather than replacement
- the current fixed-goal descendant is already landed and should remain
  directly usable
- keeping both surfaces explicit avoids implicit request-motion broadening

Reuse the moving-goal trace/report shape instead of inventing another one.

Why:

- the foundation packet already froze the first moving-goal trace semantics
- the first descendant should preserve comparison continuity on that lane
- another trace redesign would immediately reopen the same control-plane gap

## Deferred work

The following items remain explicitly deferred after this packet:

- mutable-start or full request-motion policy
- partial-path or fallback return-surface work
- broad replanning-family rebundling
- broader post-cost-aware practical-navmesh policy families

## Verification

- `cargo test --test field_d_star_moving_goal_v0`
- `cargo run --example capture_replan_report -- field-d-star-moving-goal`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
