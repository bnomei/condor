# TFS Engineering Baseline Keep v0

**Decision:** keep the current `TopologicalFractureSearch` algorithm unchanged after
Wave A stress packs and Wave B diagnostics.

## Evidence (inspect on stress pack)

| Scene | visited | fractures | children_generated | children_admitted | peak_frontier | memory_proxy |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| macro-boulder-detour | 2 | 1 | 8 | 2 | 2 | 5 |
| macro-two-boulder-corridor | 5 | 4 | 12 | 4 | 2 | 7 |
| u-trap-escape-south | 2 | 1 | 16 | 2 | 2 | 5 |
| u-trap-escape-east | 2 | 1 | 16 | 3 | 3 | 7 |
| pillar-forest-sparse | 1 | 0 | 0 | 0 | 1 | 2 |
| pillar-forest-dense | 2 | 1 | 8 | 3 | 3 | 7 |
| repeated-static-goal-mid | 2 | 1 | 8 | 2 | 2 | 5 |
| repeated-static-goal-north | 2 | 1 | 12 | 2 | 2 | 5 |
| stress-vertical-wall | 1 | 1 | 0 | 0 | 1 | 2 |
| stress-horizontal-wall | 1 | 1 | 0 | 0 | 1 | 2 |

## Why no engineering packet

- Path costs already match VisibilityGraph on starter and stress packs.
- Expansion counters stay small on Condor-owned stress scenes; no exploding
  frontier failure mode appears on this pack size.
- Seeded Criterion slopes must not drive latency keep/revert (Wave A honesty).
- Branching reductions would need larger/harder families before risking exactness.

## Next reopen condition

Reopen TFS engineering when either:

1. wall-clock Criterion stress capture is covered and shows a latency gap worth fixing, or
2. a larger stress family (dense forests, hundreds of vertices) shows
   `children_generated` / `memory_proxy` blow-ups in `inspect`.

No SDA*/BIHR until that reopen.
