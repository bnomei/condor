# Requirements -- solver-portfolio-api-v0

## Scope

This packet defines one bounded user-facing productization surface: a thin API
that maps problem shape and family intent to the current recommended landed
solver surfaces already documented in the repo, without changing algorithm
implementations or introducing a new generic solver abstraction layer.

## Requirements

- R001: WHEN a caller needs a current solver recommendation THE SYSTEM SHALL
  expose one bounded public API that maps supported problem-shape and
  family-intent cases to the current recommended landed solver surfaces.
- R002: WHEN the API returns a recommendation THE SYSTEM SHALL reuse existing
  public solver surfaces and SHALL NOT rewrite underlying algorithm
  implementations.
- R003: WHEN the API covers static grid, weighted grid, dynamic grid
  replanning, any-angle grid, exact polygonal, repeated polygonal, and exact
  navmesh cases THE SYSTEM SHALL return one current recommended landed pick for
  each case.
- R004: WHEN the API covers interpolated dynamic replanning THE SYSTEM SHALL
  preserve the repo’s current “watch `FieldDStar`” guidance rather than
  overstating that lane as fully settled.
- R005: WHEN examples and docs describe the API THE SYSTEM SHALL align with the
  current README “Best Current Picks” guidance and public crate entry points.
- R006: WHEN tests exercise the API THE SYSTEM SHALL verify the stable mapping,
  the exposed public entrypoint names, and the watch-versus-use-now status.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer new
  generic abstraction layers, new algorithm implementations, solver
  auto-execution orchestration, cross-family tuning knobs, and unrelated
  family-level roadmap narrowing.
