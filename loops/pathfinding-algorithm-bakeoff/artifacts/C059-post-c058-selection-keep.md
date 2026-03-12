# C059 Post-C058 Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C059`.

## Hypothesis

If `C058` proves that warehouse late first-touch post-goal discoveries are
overwhelmingly positive-slack work, then the next honest bakeoff move may be to
keep weighted work in selection mode rather than emitting another speculative
packet before a bounded high-slack warehouse mechanism is explicit.

## Validation

- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-first-touch-regrowth-slack-diagnostics-keep.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-weighted-warehouse-lanes-24x18-first-touch-regrowth-slack-diagnostics.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-weighted-comb-trap-20x10-first-touch-regrowth-slack-diagnostics.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-weighted-ridge-bands-24x24-first-touch-regrowth-slack-diagnostics.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-astar-cost-first-equal-f-revert.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C041-weighted-astar-guidance-revert.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-astar-plateau-run-guidance-revert.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md`

## Results

Branch comparison:

| Branch | Evidence quality | Coverage of current uncertainty | Risk to baseline | Decision |
| --- | --- | --- | --- | --- |
| selection-only keep | high | records that the current evidence still does not bound a keepable weighted packet | low | selected |
| high-slack warehouse mechanism packet | medium | the failure shape is sharper, but no selective rule is explicit enough yet | medium/high | deferred |
| lineage/provenance diagnostics packet | medium | still plausible, but `C058` already answers the main next discriminator | low | deferred |
| evaluator/corpus reopening | low-to-medium | current warehouse/comb/ridge controls remain discriminative | low | deferred |

Key evidence:

- `C058` proves that warehouse's late first-touch discoveries are overwhelmingly
  positive-slack rather than low-slack cleanup.
- The prior revert set still rules out broad comparator, weighted-only
  guidance, plateau-only, and incumbent-bound repeats as honest next packets.
- The repo still does not have a bounded selective mechanism that explains why
  it should improve warehouse without reopening the current weighted
  regressions.

## Decision

- Keep the selection cycle.
- Do not emit a new weighted packet in `C059`.
- Keep weighted work in selection mode until one of two conditions becomes
  true:
  1. a bounded high-slack first-touch warehouse mechanism is explicit
  2. a later cycle can justify one more narrow provenance packet as the minimum
     remaining discriminator
