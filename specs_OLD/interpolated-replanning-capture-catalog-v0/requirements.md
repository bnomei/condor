# Requirements -- interpolated-replanning-capture-catalog-v0

## Scope

Expose one stable catalog for the landed interpolated replanning capture
surfaces so docs, tooling, and examples can consume the fixed-goal,
moving-goal, partial-path, and fallback capture matrix without scraping
scattered docs or manually maintaining target names.

## Requirements

R001. WHEN callers access the interpolated replanning capture catalog, THE
SYSTEM SHALL expose one row for each landed fixed-goal, moving-goal,
partial-path, and fallback capture surface at both the foundation and direct
`FieldDStar` stages.

R002. WHEN the catalog exposes a row, THE SYSTEM SHALL provide the family,
stage, capture target, canonical artifact path, pack id, and a short rationale
derived from the currently landed replanning surfaces.

R003. WHEN the packet lands, THE SYSTEM SHALL provide one canonical export
example that writes the current catalog as pretty JSON to
`artifacts/replanning/interpolated-replanning-capture-catalog-v0.json`.

R004. WHEN the packet lands, THE SYSTEM SHALL document the catalog surface and
how it relates to `examples/capture_replan_report.rs`.

R005. WHEN the packet is validated, THE SYSTEM SHALL prove that the catalog
covers the current eight landed interpolated capture surfaces and that the
exported JSON parses cleanly.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT change replanning
algorithm semantics, trace-pack semantics, or cross into practical-navmesh or
ecosystem work.
