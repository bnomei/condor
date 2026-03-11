# C029 Post JPS Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C029`.

## Hypothesis

After `C028`, the highest-leverage next branch is the one that improves the
trustworthiness of future comparison waves the most, not the next small
specialist optimization packet.

## Validation

- Reviewed the current bakeoff ledger and handoff state
- Reconciled the post-`C028` option set against the existing ready residual
  packet `rectangular-symmetry-reduction-materialization-v0`
- Emitted one bounded implementation packet for the selected branch

## Results

Selected branch: benchmark-harness reliability hardening.

Reasons:

- `C025` already recorded a real harness failure mode: the first full-suite
  recapture left BFS without the expected Criterion directories, and the
  canonical BFS report had to be recovered from an isolated BFS rerun.
- `C027` and `C028` reduce the value of more immediate broad JPS tuning. The
  remaining JPS work now needs theorem-backed narrowness, not more speculative
  stop-rule churn.
- The residual `rectangular-symmetry-reduction-materialization-v0` packet is
  still valid, but it is a specialist optimization branch. Harness reliability
  affects every future portfolio wave and every future algorithm family.

Emitted spec:

- `benchmark-capture-reliability-v0`

## Decision

- Keep the selection cycle.
- Emit `benchmark-capture-reliability-v0` as the next bounded packet.
- Deprioritize broad JPS rule experiments.
- Leave `rectangular-symmetry-reduction-materialization-v0` open as a secondary
  residual branch rather than the immediate next packet.
