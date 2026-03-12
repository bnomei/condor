# C050 Post-C049 Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C050`.

## Hypothesis

Once same-algorithm candidate-wave reporting is canonical, the next weighted
selection cycle should either identify a genuinely bounded selective mechanism
packet or explicitly keep weighted algorithm work in selection mode rather than
forcing another revert-prone implementation branch.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C049-candidate-wave-reporting-selection-keep.md`
- inspect `artifacts/benchmark-reports/astar-weighted-benchmark-pack-v0-alpha-vs-c039-candidate.md`
- inspect `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C038-weighted-astar-loss-diagnostics-keep.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C044-weighted-warehouse-lanes-24x18-diagnostics.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md`
- inspect `loops/map-corpus-excavation/ledger.md`
- inspect `loops/correctness-oracle-matrix/ledger.md`

## Results

Branch comparison:

| Branch | Evidence quality | Leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| narrow warehouse-focused weighted packet | medium | still directly relevant to the dominant unresolved slice | medium/high | deferred |
| narrow comb-focused packet | low/medium | addresses a real loss slice, but not the dominant one | medium | deferred |
| reopen evaluator breadth | low | current weighted corpus and correctness surfaces are already discriminative enough | medium | deferred |
| stay in weighted selection mode | high | preserves rigor while waiting for a truly bounded positive mechanism hypothesis | low | selected |

Key evidence:

- The new incumbent-versus-candidate artifact makes the `C039` signal clearer,
  not broader: the preserved cost-first candidate is faster than the restored
  `alpha` baseline on only `2/6` weighted scenarios and slower on `4/6`.
- The warehouse slice remains well diagnosed but still lacks a keepable
  mechanism. `C044` shows that almost all warehouse work occurs after first
  goal discovery with `65` stale pops, while `C046` proves that the obvious
  incumbent-bound follow-up barely engages and still loses the target slice.
- The corpus and correctness lanes both still say the weighted six-scenario
  evaluator is broad enough for current selection work, so reopening evaluator
  breadth would be premature.

## Decision

- Keep the selection cycle.
- Do not emit a new weighted packet yet.
- Tighten the reopen rule: only emit another weighted packet when the
  candidate-wave surface or fresh diagnostics produce a positive mechanism
  hypothesis that separates the warehouse win condition from the four current
  weighted regressions.
