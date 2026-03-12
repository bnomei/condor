# C053 Post-Goal Ordering Diagnostics Keep

Captured for `pathfinding-algorithm-bakeoff/C053`.

## Hypothesis

If the new goal-cost-band diagnostics show that warehouse’s post-goal tail is
mostly sub-incumbent work rather than goal-cost plateau work, then the next
weighted reopen should shift away from comparator-style speculation and toward
phase-local regrowth diagnostics.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C052-weighted-warehouse-lanes-24x18-ordering-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C052-weighted-comb-trap-20x10-ordering-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C052-weighted-ridge-bands-24x24-ordering-diagnostics.md`
- inspect `specs/weighted-astar-post-goal-ordering-diagnostics-v0/tasks.md`

## Results

Key evidence:

- Warehouse discovers the goal with only `26` queued frontier entries, but
  `25` of them are already below the discovered goal cost and only `1` is on
  the goal-cost plateau.
- Warehouse then spends `230` post-goal visits and all `65` post-goal stale
  pops below the discovered goal cost, with only the final goal pop itself on
  the goal-cost plateau.
- Comb and ridge stay near the opposite extreme: both keep all post-goal
  visited work on the goal-cost plateau, with `0` post-goal stale pops and
  only the goal pop after discovery.

Interpretation:

- A naive post-goal comparator packet is no longer the best next branch.
- The warehouse failure is not “too much equal-goal-cost plateau work”; it is
  a sub-incumbent post-goal expansion problem.
- The next missing discriminator is whether warehouse is mostly draining queued
  work or generating substantial new accepted work after first goal discovery.

## Decision

- Keep the ordering diagnostics packet as implemented and validated evidence.
- Emit `specs/weighted-astar-post-goal-regrowth-diagnostics-v0/` as the next
  bounded packet.
- Demote comparator-style weighted follow-ups until new evidence says
  otherwise.
