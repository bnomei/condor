# C054 Post-Goal Regrowth Diagnostics Keep

Captured for `pathfinding-algorithm-bakeoff/C054`.

## Hypothesis

If warehouse keeps generating accepted work after first goal discovery while
comb and ridge remain near-zero regrowth controls, then the next weighted
mechanism must target phase-local sub-incumbent regrowth rather than
goal-cost-plateau ordering.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C054-weighted-warehouse-lanes-24x18-regrowth-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C054-weighted-comb-trap-20x10-regrowth-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C054-weighted-ridge-bands-24x24-regrowth-diagnostics.md`
- inspect `specs/weighted-astar-post-goal-regrowth-diagnostics-v0/tasks.md`

## Results

Key evidence:

- Warehouse shows heavy post-goal regrowth: `773` relaxation attempts and
  `303` accepted relaxations after first goal discovery, for a regrowth ratio
  of `11.65x` versus the `26` frontier entries present at discovery.
- Comb stays effectively regrowth-free after discovery with `1` post-goal
  attempt and `0` accepted post-goal relaxations.
- Ridge remains a low-regrowth control with `3` post-goal attempts and only
  `1` accepted post-goal relaxation, a regrowth ratio of `0.01x` versus the
  `99` queued frontier entries at discovery.
- Together with `C053`, this shows the warehouse tail is both sub-incumbent
  and strongly regenerative; it is not explained by goal-cost plateau order
  alone or by draining the queued frontier present at first goal discovery.

## Decision

- Keep the regrowth diagnostics packet as implemented and validated evidence.
- Keep weighted work in selection mode.
- Re-rank the remaining warehouse-focused branches:
  1. phase-local sub-incumbent regrowth work
  2. stale-entry/frontier work
  3. comparator-style work only if new evidence revives it
  4. plateau-only and incumbent-bound repeats remain demoted
- Do not emit another weighted mechanism packet until a bounded regrowth-aware
  hypothesis explains why it should help warehouse without reopening the four
  current weighted regressions.
