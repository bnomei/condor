# C056 Post-Goal Regrowth Composition Keep

Captured for `pathfinding-algorithm-bakeoff/C056`.

## Hypothesis

If warehouse’s accepted post-goal regrowth is dominated by first-touch
discoveries instead of improvement churn, then stale-entry/frontier work should
be demoted again and weighted work should remain in selection mode rather than
shipping a stale-entry packet.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C056-weighted-warehouse-lanes-24x18-regrowth-composition-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C056-weighted-comb-trap-20x10-regrowth-composition-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C056-weighted-ridge-bands-24x24-regrowth-composition-diagnostics.md`
- inspect `specs/weighted-astar-post-goal-regrowth-composition-diagnostics-v0/tasks.md`

## Results

Key evidence:

- Warehouse accepts `303` post-goal relaxations, split as `238` first-touch
  discoveries and `65` improvement-churn accepts. That is `78.55%`
  first-touch and `21.45%` improvement churn.
- Comb remains fully inactive after discovery with `0` accepted post-goal
  relaxations of either kind.
- Ridge remains a tiny first-touch control with `1` accepted post-goal
  relaxation and `0` improvement churn.
- The warehouse improvement count matching its `65` stale pops confirms that
  churn exists, but it is not the dominant regrowth mode.

## Decision

- Keep the composition diagnostics packet as implemented and validated
  evidence.
- Keep weighted work in selection mode.
- Re-rank the remaining warehouse-focused branches:
  1. first-touch sub-incumbent regrowth work
  2. stale-entry/frontier work
  3. comparator-style work only if new evidence revives it
  4. plateau-only and incumbent-bound repeats remain demoted
- Do not emit another mechanism packet until a bounded first-touch
  regrowth-aware hypothesis explains why it should help warehouse without
  reopening the four current weighted regressions.
