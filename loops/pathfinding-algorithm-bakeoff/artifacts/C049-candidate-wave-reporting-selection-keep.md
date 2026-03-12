# C049 Candidate-Wave Reporting Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C049`.

## Hypothesis

If weighted algorithm work is still in selection mode and both frozen packs now
have canonical portfolio summaries, then the highest-leverage next refill is a
small harness packet for same-algorithm candidate-wave reporting rather than
another immediate weighted algorithm packet or more evaluator expansion.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C048-post-oracle-selection-keep.md`
- inspect `loops/benchmark-harness-foundation/ledger.md`
- inspect `loops/benchmark-harness-foundation/artifacts/C005-weighted-portfolio-summary-keep.md`
- inspect `artifacts/benchmark-reports/astar-vs-dijkstra-weighted-benchmark-pack-v0-alpha.md`
- inspect `artifacts/benchmark-reports/portfolio-summary-weighted-benchmark-pack-v0-alpha.md`
- inspect `examples/compare_benchmark_reports.rs`
- inspect `examples/support/benchmark_report_support.rs`
- inspect `docs/pathfinding-program.md`

## Results

Branch comparison:

| Branch | Evidence quality | Leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| candidate-wave reporting harness packet | high | reusable for future keep/revert tuning waves without changing the report schema or benchmark packs | low | selected |
| keep weighted algorithm work idle | medium | safe, but gives less leverage than closing the now-concrete harness gap | low | deferred |
| reopen corpus expansion | low | the weighted six-scenario evaluator is already wide enough for current selection work | medium | deferred |
| emit a new weighted algorithm packet | low | no bounded positive warehouse-focused mechanism is justified after `C046` | medium | deferred |

Key evidence:

- The weighted bakeoff still lacks a bounded positive warehouse-focused
  mechanism hypothesis, so another immediate weighted descendant would repeat
  the speculative pattern that already reverted in `C041`, `C043`, and `C046`.
- The harness lane now explicitly names candidate-wave reporting as its next
  likely leverage after both uniform and weighted portfolio summaries landed.
- The current report helpers validate comparable report metadata and
  correctness, but portfolio comparison still keys on distinct algorithm names,
  leaving same-algorithm incumbent-versus-candidate waves without a clean,
  canonical reporting path.

## Decision

- Keep the selection cycle.
- Emit `specs/benchmark-candidate-wave-reporting-v0/` as the next bounded
  harness packet.
- Leave weighted algorithm work in selection mode until the harness packet is
  landed and a narrower mechanism hypothesis exists.
