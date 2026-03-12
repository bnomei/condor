# C040 Weighted-Only Guidance Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C040`.

## Hypothesis

If `C038` and `C039` already isolate the current weighted `AStar` weaknesses,
then the next bounded packet should be a weighted-only `AStar` tuning branch,
not another weighted algorithm family and not another ungated global
comparator experiment.

## Validation

- compare `C038` weighted loss diagnostics
- compare `C039` weighted candidate and uniform control evidence
- inspect the current `AStar` implementation and weighted diagnostics surface

## Results

Branch comparison:

| Branch | Evidence quality | Coverage of current losses | Risk to uniform baseline | Decision |
| --- | --- | --- | --- | --- |
| weighted-guidance tuning | direct positive evidence from `C039` | fixes warehouse-like churn and also flips comb-like slice | low if gated to weighted mode | selected |
| weighted-plateau discrimination | diagnostic evidence only | addresses comb-like plateau, but not warehouse-like churn | low | deferred |
| another weighted algorithm family | no new positive evidence | avoids the current `AStar` weaknesses instead of learning from them | medium/high scope | deferred |

Key evidence:

- `C038` shows that the warehouse-like loss is the larger structural failure:
  stale pops `65`, mean slack `11.39`, longest same-`f` run `198`.
- `C038` shows that the comb-like loss is real but smaller and cleaner:
  stale pops `0`, goal-cost plateau share `86.71%`, longest same-`f` run `124`.
- `C039` shows that a simple cost-first equal-`f` policy flips both weighted
  loss slices into wins, so there is already concrete evidence for a guidance
  branch.
- `C039` also shows the constraint: the same comparator cannot be global,
  because the uniform `AStar` search surface collapses on four of five frozen
  uniform scenarios.

## Decision

- Keep weighted-only guidance tuning as the winning branch.
- Emit `specs/weighted-astar-guidance-v0/` as the next bounded packet.
- Defer weighted plateau discrimination until after the repo sees whether a
  weighted-gated guidance packet preserves the weighted wins from `C039`
  without reopening the uniform regressions.
- Defer another weighted algorithm family because the current weighted leader
  still wins `4/6` on the widened pack and the repo has not exhausted the most
  directly evidenced `AStar` tuning branch yet.
