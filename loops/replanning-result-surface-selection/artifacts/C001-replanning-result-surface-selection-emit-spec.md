# C001 — replanning-result-surface-selection — emit-spec

## Outcome

- Recommendation: `emit-spec`
- Emitted spec: `interpolated-replanning-shared-result-surface-v0`

## Why this packet is now honest

- The program-level decision fixes the remaining replanning ambiguity to one
  shared interpolated result-surface/helper slice.
- The repo already lands the exact three path-bearing interpolated outcomes on
  both fixed-goal and moving-goal lanes.
- Current result consumers duplicate the same path/partial/fallback folding,
  so one shared helper is concrete, bounded, and reuse-first.

## Immediate next task

- Reserve `T001` in
  `specs/interpolated-replanning-shared-result-surface-v0/tasks.md`.
