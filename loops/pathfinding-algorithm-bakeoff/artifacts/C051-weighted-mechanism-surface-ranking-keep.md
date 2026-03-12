# C051 Weighted Mechanism Surface Ranking Keep

Captured for `pathfinding-algorithm-bakeoff/C051`.

## Hypothesis

If `C050` is correct that the repo still lacks a bounded keepable weighted
packet, then the next useful mayor step is to rank the remaining
warehouse-focused mechanism surfaces so future reopen cycles only revisit the
most plausible branch.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C050-post-c049-selection-keep.md`
- inspect `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-warehouse-lanes-24x18-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-astar-cost-first-equal-f-revert.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C041-weighted-astar-guidance-revert.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-astar-plateau-run-guidance-revert.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md`

## Results

Branch comparison:

| Branch | Evidence quality | Expected leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| post-goal comparator-style packet | medium | directly targets the dominant warehouse-specific tail after first goal discovery | medium | ranked first |
| stale-entry/frontier-focused packet | medium | could reduce the visible warehouse churn, but has weaker evidence than a post-goal ordering lens | medium | ranked second |
| incumbent-bound repeat | low | already tested once and barely engaged the warehouse tail | low-to-medium | demoted |
| plateau-only repeat | low | current evidence says it is a comb-like branch, not the dominant warehouse branch | medium | demoted |

Key evidence:

- The same-algorithm candidate-wave artifact makes the preserved `C039` signal
  more precise, not more convincing: the broader cost-first candidate is
  faster than the restored `alpha` baseline on only `2/6` weighted scenarios
  and slower on `4/6`.
- `C044` proves that the dominant warehouse slice is overwhelmingly
  post-goal-discovery work, with `231` visited nodes and all `65` stale pops
  occurring after first goal discovery.
- `C046` proves that the obvious incumbent-bound descendant is not enough: it
  reduces weighted visited nodes by only one node per slice while regressing
  runtime on every weighted scenario.
- Plateau-only guidance is already disfavored by `C043`, which preserved
  uniform control but still failed on both target weighted loss slices.

## Decision

- Keep the ranking cycle.
- Prioritize future weighted reopen work in this order:
  1. post-goal comparator-style work
  2. stale-entry/frontier-focused work
  3. incumbent-bound repeats only if new evidence changes their ceiling
  4. plateau-only repeats only if new evidence changes their relevance
- Do not emit a new weighted packet yet; the next reopen still needs a bounded
  positive mechanism hypothesis rather than another broad candidate rewrite.
