# C044 Post-C043 Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C044`.

## Hypothesis

If `C043` rules out another comb-like plateau-trigger packet as the immediate
next weighted branch, then the next bounded packet should focus on extracting a
clean warehouse-like stale-pop/slack signature rather than widening the
evaluator again or jumping to another weighted family.

## Validation

- compare `C038` weighted loss diagnostics
- compare `C043` reverted plateau-run evidence bundle
- inspect the current widened weighted comparison artifacts and restored
  baseline state

## Results

Branch comparison:

| Branch | Evidence quality | Coverage of current uncertainty | Risk to current baseline | Decision |
| --- | --- | --- | --- | --- |
| warehouse-like slack/churn diagnostics packet | direct gap exposed by `C038` and `C043` | explains the remaining unresolved loss slice before another tuning packet | low | selected |
| evaluator/corpus expansion | indirect | could reveal more weighted failures, but does not explain the current warehouse loss | medium | deferred |
| another weighted family | low | bypasses the current `AStar` weakness instead of explaining it | high | deferred |

Key evidence:

- `C038` already shows that the weighted losses split into two different
  families: comb-like goal-cost plateau behavior and warehouse-like
  stale-pop/slack churn.
- `C043` rules out the comb-like branch as the immediate next packet: the
  narrow plateau gate preserved uniform control but still left both target loss
  slices unresolved and regressed every weighted scenario against the restored
  baseline.
- The restored weighted `AStar` baseline still leads the widened pack on `4/6`
  scenarios, so another weighted family does not outrank explaining the
  current warehouse-like failure.
- The repo does not yet have a clean warehouse-specific trigger. The missing
  information is not another benchmark scenario first; it is better live
  diagnostics around when stale pops and heuristic slack accumulate relative to
  first goal discovery.

## Decision

- Keep a warehouse-focused diagnostics packet as the next bounded branch.
- Emit `specs/weighted-astar-slack-churn-diagnostics-v0/` as the next packet.
- Defer evaluator or corpus expansion until the repo knows whether the current
  weighted loss is diagnosable from the existing six-scenario pack.
- Defer another weighted algorithm family because restored weighted `AStar`
  still owns `4/6` widened-pack scenarios and the current evidence gap is
  still inside `AStar` itself.
