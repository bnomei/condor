# Requirements -- solver-portfolio-catalog-v0

## Scope

This packet defines one bounded ecosystem/productization consolidation: a
stable user-facing catalog surface for the landed `SolverPortfolio`
recommendation matrix and its immediate integration guidance, so docs/examples
and downstream tooling can reuse one source of truth without introducing a new
universal solver abstraction.

## Requirements

- R001: WHEN a caller wants the current portfolio matrix THE SYSTEM SHALL
  expose one stable catalog surface for all current `SolverPortfolio`
  recommendations.
- R002: WHEN the catalog is queried THE SYSTEM SHALL include the current use
  case, recommended solver surface, recommendation status, and immediate manual
  next-step guidance for each row.
- R003: WHEN the catalog is exposed THE SYSTEM SHALL reuse the landed
  `SolverPortfolio` recommendation API and SHALL NOT rewrite solver
  implementations or add runtime auto-dispatch.
- R004: WHEN docs and examples use the catalog THE SYSTEM SHALL stop
  duplicating the portfolio matrix by hand where the catalog can serve as the
  shared source of truth.
- R005: WHEN the catalog covers interpolated dynamic replanning THE SYSTEM
  SHALL preserve the current `Watch` stance for `FieldDStar`.
- R006: WHEN tests validate the packet THE SYSTEM SHALL verify catalog
  completeness and consistency against `SolverPortfolio::recommend(...)`.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer new
  abstraction layers, runtime execution orchestration, algorithm changes, and
  broader ecosystem/productization families beyond this one catalog packet.
