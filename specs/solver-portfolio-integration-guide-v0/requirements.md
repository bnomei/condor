# Requirements -- solver-portfolio-integration-guide-v0

## Scope

This packet defines one bounded follow-on to `solver-portfolio-api-v0`: a
canonical user-facing integration guide that shows how to apply
`SolverPortfolio` recommendations to the repo's existing model-specific public
surfaces without introducing a new universal solver abstraction.

## Requirements

- R001: WHEN a user receives a `SolverPortfolio` recommendation THE SYSTEM
  SHALL provide one canonical guide for translating that recommendation into
  the existing public solver entrypoints and model-specific traits.
- R002: WHEN the guide covers the current supported use cases THE SYSTEM SHALL
  align with the current README best-current picks and the landed
  `solver-portfolio-api-v0` mapping.
- R003: WHEN the guide explains integration THE SYSTEM SHALL preserve the
  current split public API shape across `Pathfinder`, `AnyAnglePathfinder`,
  `PolygonPathfinder`, preprocess/query polygonal maps, `PreparedNavmeshBuilder`,
  `GridReplanner`, and `InterpolatedGridReplanner`.
- R004: WHEN the guide addresses interpolated dynamic replanning THE SYSTEM
  SHALL preserve the current `Watch` stance for `FieldDStar` rather than
  presenting that lane as fully settled.
- R005: WHEN the packet adds examples or docs THE SYSTEM SHALL keep the packet
  bounded to productization and integration surfaces and SHALL NOT add runtime
  auto-dispatch, a new generic abstraction layer, or solver implementation
  changes.
- R006: WHEN validation runs THE SYSTEM SHALL verify that the user-facing guide
  and any example surfaces remain synchronized with the current
  `SolverPortfolio` recommendation mapping.
- R007: WHILE implementing this packet THE SYSTEM SHALL explicitly defer new
  algorithm descendants, family-level practical-navmesh narrowing, family-level
  replanning rebundling, and broader productization families beyond this one
  guide packet.
