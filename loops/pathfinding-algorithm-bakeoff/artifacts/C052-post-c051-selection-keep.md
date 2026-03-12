# C052 Post-C051 Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C052`.

## Hypothesis

If `C051` is right that post-goal comparator-style work is the highest-ranked
remaining warehouse branch, then the next bounded packet should make the
warehouse post-goal tail explicit enough to tell whether that tail actually
lives on the discovered goal-cost plateau or below it.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-warehouse-lanes-24x18-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C051-weighted-mechanism-surface-ranking-keep.md`

## Results

Branch comparison:

| Branch | Evidence quality | Coverage of current uncertainty | Risk to baseline | Decision |
| --- | --- | --- | --- | --- |
| post-goal ordering diagnostics packet | direct | tells whether warehouse is a plateau-ordering problem or a sub-incumbent queue problem | low | selected |
| another immediate comparator packet | indirect | still guesses at the mechanism before the post-goal surface is explicit | medium | deferred |
| stale-entry/frontier packet | medium | relevant, but still behind one missing discriminant about the warehouse tail | medium | deferred |
| evaluator reopening | low | current weighted corpus already isolates the warehouse slice cleanly | low-to-medium | deferred |

Key evidence:

- `C044` already proves that warehouse is overwhelmingly post-goal, with `231`
  visited nodes and all `65` stale pops after first goal discovery.
- `C046` proves that incumbent-bound pruning does not materially cut that tail.
- `C051` ranks post-goal comparator-style work highest, but the repo still
  lacks one key discriminator: whether the warehouse tail is actually
  goal-cost plateau work or something lower-cost and structurally different.

## Decision

- Keep the selection cycle.
- Emit `specs/weighted-astar-post-goal-ordering-diagnostics-v0/` as the next
  bounded packet.
- Defer another weighted mechanism packet until the goal-cost-band evidence is
  explicit.
