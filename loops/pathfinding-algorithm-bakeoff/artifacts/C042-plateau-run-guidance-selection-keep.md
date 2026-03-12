# C042 Plateau-Run Guidance Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C042`.

## Hypothesis

If `C041` proved that weighted-only guidance is still too broad, then the next
bounded weighted `AStar` packet should target only the clean comb-like plateau
signature instead of trying to solve both weighted loss modes in one change.

## Validation

- compare `C038` weighted loss diagnostics
- compare `C041` reverted weighted-guidance wave against the restored weighted
  `AStar` baseline
- inspect the current `AStar` implementation and weighted diagnostics surface

## Results

Branch comparison:

| Branch | Evidence quality | Coverage of current losses | Risk to current weighted leader | Decision |
| --- | --- | --- | --- | --- |
| plateau-run gated guidance | direct evidence from `C038` plus the failed `C041` wave | targets comb-like plateau loss only | low to medium | selected |
| broader conditional guidance | partial evidence only | might touch both comb and warehouse, but no validated trigger yet | medium to high | deferred |
| another weighted family or wider evaluator work | no new positive algorithm evidence | avoids the current `AStar` tuning question rather than learning from it | medium | deferred |

Key evidence:

- `C038` cleanly separates the two weighted losses:
  - `weighted-warehouse-lanes-24x18`: stale-pop rate `17.76%`, mean slack
    `11.39`, longest same-`f` run `198`
  - `weighted-comb-trap-20x10`: stale-pop rate `0.00%`, goal-cost plateau
    share `86.71%`, longest same-`f` run `124`
- The weighted ridge control stays healthy even with some plateau-like shape:
  goal-cost plateau share `40.24%`, longest same-`f` run `66`, stale-pop rate
  `0.00%`.
- `C041` shows that the rejected all-weighted-grid gate flips only the comb
  slice fully, improves warehouse without winning it, and regresses four
  weighted slices relative to the restored baseline.
- The current restored weighted comparison still leaves `AStar` ahead on `4/6`
  scenarios, so another weighted family does not outrank one more narrow
  `AStar` branch yet.

## Decision

- Keep plateau-run-gated guidance as the strongest next bounded branch.
- Emit `specs/weighted-astar-plateau-run-guidance-v0/` as the next bounded
  packet.
- Defer broader conditional-guidance work until the repo has evidence for a
  trigger that can address the warehouse-like stale-pop/slack failure without
  reopening the broad regressions from `C041`.
- Defer another weighted family because the restored weighted `AStar` baseline
  is still the weighted portfolio leader and the narrowest supported tuning
  branch is not exhausted yet.
