# Requirements -- interpolated-replanning-shared-result-surface-v0

## Scope

This packet defines one bounded replanning rebundling descendant: a shared
interpolated replanning result surface/helper that unifies already-landed path,
partial-path, and fallback outcome handling across fixed-goal and moving-goal
lanes without changing search semantics.

## Requirements

- R001: WHEN callers consume interpolated replanning outputs THE SYSTEM SHALL
  expose one shared result surface for path-bearing outcomes spanning found,
  partial-path, and fallback variants.
- R002: WHEN the shared surface is used THE SYSTEM SHALL preserve the landed
  search semantics, status classification, and stats values of
  `InterpolatedSearchResult`.
- R003: WHEN a result contains a path-bearing outcome THE SYSTEM SHALL expose
  deterministic access to the path, expected-kind classification, witness-point
  count, and derived path-cost computation without requiring per-call-site
  variant matching.
- R004: WHEN a result is `NoPath`, `InvalidStart`, or `InvalidGoal` THE SYSTEM
  SHALL preserve existing non-path semantics and SHALL NOT fabricate a shared
  path outcome.
- R005: WHEN fixed-goal and moving-goal interpolated replanning lanes emit
  results THE SYSTEM SHALL support the same shared helper surface across both
  lanes without widening public algorithm semantics.
- R006: WHEN report capture is enabled THE SYSTEM SHALL let the existing
  replanning report/example surfaces reuse the shared helper instead of
  duplicating variant-folding logic.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer search
  heuristic changes, queue-policy changes, mutable-start policy changes,
  practical-navmesh policy work, and broader replanning-family rebundling.
