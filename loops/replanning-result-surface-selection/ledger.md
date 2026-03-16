# Ledger -- replanning-result-surface-selection

## 2026-03-16 — C001 emit-spec

- `C001` completed with `emit-spec`.
- Selected descendant:
  - `interpolated-replanning-shared-result-surface-v0`
- Why this boundary is honest now:
  - the current decision boundary explicitly fixes the remaining replanning
    ambiguity to one shared interpolated result/helper slice instead of
    reopening the broader rebundling family
  - the landed partial-path, fallback, fixed-goal, and moving-goal interpolated
    surfaces already expose the same path-bearing `Found`, `PartialPath`, and
    `Fallback` outcomes, so one helper-level rebundle is now concrete and reuse-
    first
  - current report capture and downstream consumers already duplicate the same
    path-bearing outcome folding, which makes one shared helper surface a
    bounded implementation packet rather than a speculative family bundle
- Smallest honest next move: implement
  `specs/interpolated-replanning-shared-result-surface-v0/` `T001`.
