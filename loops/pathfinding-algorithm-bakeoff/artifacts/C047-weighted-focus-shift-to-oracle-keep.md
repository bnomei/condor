# C047 Weighted Focus Shift To Oracle Keep

Captured for `pathfinding-algorithm-bakeoff/C047`.

## Hypothesis

If the weighted lane already has enough benchmark breadth to isolate its two
loss slices, and the last three local weighted `AStar` follow-ups have all
reverted, then the highest-leverage next packet should shift from another local
search-policy experiment to a weighted correctness expansion packet.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C038-weighted-astar-loss-diagnostics-keep.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-warehouse-lanes-24x18-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md`
- inspect `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- inspect `docs/weighted-corpus-v0.md`
- inspect `docs/correctness-oracle-v0.md`
- inspect `loops/correctness-oracle-matrix/ledger.md`
- inspect `docs/pathfinding-program.md`

## Results

Branch comparison:

| Branch | Evidence quality | Leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| narrower warehouse-focused heuristic packet | medium | still algorithm-local and targeted, but no clean bounded candidate is ready after three reverted weighted `AStar` follow-ups | medium | deferred |
| weighted correctness fixture packet | high | upgrades the weighted lane from toy-only correctness plus benchmark-only evidence into a stronger oracle-backed lane | low | selected |
| weighted corpus expansion | medium | helpful later, but the current six-scenario pack already isolates the warehouse and comb losses cleanly | low-to-medium | deferred |
| another weighted family | low | adds implementation surface before the repo closes the current weighted oracle gap | medium | deferred |

Key evidence:

- The widened weighted pack already distinguishes terrain wins from the two
  remaining loss slices, so the current weighted evaluator is broad enough to
  guide a non-algorithm packet.
- `C041`, `C043`, and `C046` each reverted a bounded local weighted `AStar`
  follow-up, so another immediate local packet would be lower-confidence than
  strengthening the weighted evaluator.
- `docs/correctness-oracle-v0.md` explicitly deferred executable weighted
  correctness only until weighted semantics existed; that condition is now
  satisfied.
- The correctness loop is already waiting on exactly this question, which makes
  a weighted correctness packet cleaner than reopening corpus or harness work.

## Decision

- Keep the focus shift out of immediate weighted `AStar` tuning as the primary
  lane.
- Hand the next bounded packet to `correctness-oracle-matrix/C003`.
- Defer another warehouse-local heuristic packet until the weighted correctness
  surface is stronger.
- Keep TFS deferred behind a future continuous-foundation packet.
