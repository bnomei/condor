# C045 Post-C044 Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C045`.

## Hypothesis

If `weighted-astar-slack-churn-diagnostics-v0` proves that the warehouse loss
is dominated by post-goal-discovery work instead of another comb-like plateau
shape, then the next bounded weighted packet should test a goal-cost
incumbent-bound pruning path before widening the evaluator again or jumping to
another weighted family.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-warehouse-lanes-24x18-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-comb-trap-20x10-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-ridge-bands-24x24-diagnostics.md`
- inspect `specs/weighted-astar-slack-churn-diagnostics-v0/tasks.md`

## Results

Branch comparison:

| Branch | Evidence quality | Coverage of current uncertainty | Risk to current baseline | Decision |
| --- | --- | --- | --- | --- |
| weighted goal-bound pruning packet | direct | targets the newly proven warehouse-specific post-goal tail with a bounded weighted-only change | low-to-medium | selected |
| weighted heuristic-upgrade packet | indirect | could address slack, but needs a broader lower-bound design before it is bounded | medium-to-high | deferred |
| evaluator expansion or another weighted family | low | adds breadth without first exploiting the now-identified warehouse seam | medium | deferred |

Key evidence:

- `weighted-warehouse-lanes-24x18` now shows a concrete phase split: first
  goal discovery after `70` visited nodes, then `231` more visited nodes and
  all `65` stale pops after that point.
- `weighted-comb-trap-20x10` and `weighted-ridge-bands-24x24` stay near the
  opposite extreme, with only `1` visited node after goal discovery and `0`
  stale pops.
- The new diagnostics make the warehouse problem narrow enough to justify a
  bounded post-goal packet instead of another broad weighted-guidance or
  heuristic-selection wave.
- Restored weighted `AStar` still leads the widened weighted pack on `4/6`
  scenarios, so another weighted family still does not outrank exploiting the
  warehouse-specific seam inside `AStar` first.

## Decision

- Keep the diagnostics packet as implemented and validated evidence.
- Emit `specs/weighted-astar-goal-bound-pruning-v0/` as the next bounded
  weighted branch.
- Defer weighted heuristic redesign until a narrower lower-bound candidate is
  justified by the result of this post-goal packet.
- Defer evaluator expansion and other weighted families while restored weighted
  `AStar` remains the portfolio leader on the widened pack.
