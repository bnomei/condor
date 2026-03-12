# C058 First-Touch Regrowth Slack Keep

Captured for `pathfinding-algorithm-bakeoff/C058`.

## Hypothesis

If warehouse's accepted first-touch post-goal regrowth is concentrated in
medium/high heuristic-slack bands while comb and ridge remain near-zero or
zero-slack controls, then weighted work should stay in selection mode and
future reopen cycles should prioritize high-slack first-touch branches over
generic stale-entry, comparator, or plateau repeats.

## Validation

- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-weighted-warehouse-lanes-24x18-first-touch-regrowth-slack-diagnostics.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-weighted-comb-trap-20x10-first-touch-regrowth-slack-diagnostics.md`
- inspect
  `loops/pathfinding-algorithm-bakeoff/artifacts/C058-weighted-ridge-bands-24x24-first-touch-regrowth-slack-diagnostics.md`
- inspect
  `specs/weighted-astar-first-touch-regrowth-slack-diagnostics-v0/tasks.md`

## Results

Key evidence:

- Warehouse records `238` accepted first-touch post-goal discoveries, split as
  `0` slack-zero, `0` slack-`1..=4`, `202` slack-`5..=16`, and `36`
  slack-`17+`. That is `84.87%` in `5..=16` and `15.13%` in `17+`, with mean
  slack `11.54` and max slack `20`.
- Comb remains a hard near-zero control with `0` accepted post-goal first-touch
  discoveries in every slack band.
- Ridge remains a tiny exact-heuristic control with `1` accepted post-goal
  first-touch discovery, all in slack-zero.
- Warehouse therefore is not suffering from low-slack late cleanup. Its late
  first-touch regrowth is overwhelmingly positive-slack work.

## Decision

- Keep the first-touch slack diagnostics packet as implemented and validated
  evidence.
- Keep weighted work in selection mode.
- Tighten the weighted reopen rule again:
  1. high-slack first-touch warehouse follow-ups
  2. provenance-style diagnostics if the next discriminator is still missing
  3. stale-entry/frontier work only if new evidence revives it
  4. comparator-style, plateau-only, and incumbent-bound repeats remain
     deferred
- Do not emit another mechanism packet until a bounded high-slack first-touch
  warehouse hypothesis explains why it should help without reopening the four
  current weighted regressions.
