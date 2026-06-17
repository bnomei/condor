# Requirements -- public-surface-audit-v0

## Scope

This packet defines one bounded public-readiness inventory surface over
Condor's current external-facing crate-root exports, README entrypoints,
examples, and productized catalog/discovery surfaces.

## Requirements

R001. WHEN consumers access the public-surface audit, THE SYSTEM SHALL expose
one canonical row for each current external-facing surface that Condor
explicitly presents through `src/lib.rs`, `README.md`, `SolverPortfolio`,
`ConsumerSurfaceIndex`, or `InterpolatedReplanningCaptureCatalog`.

R002. WHEN the audit exposes a row, THE SYSTEM SHALL record the public surface
name, category, problem-model or support domain, source path, primary doc path,
and any current example command or artifact path that helps external users
locate that surface.

R003. WHEN the audit classifies a row, THE SYSTEM SHALL distinguish direct
solver entrypoints from supporting recommendation, discovery, quick-reference,
or capture/report surfaces so later public-readiness packets do not treat all
rows as the same kind of API commitment.

R004. WHEN the packet lands, THE SYSTEM SHALL provide one canonical export path
for the audit at `artifacts/catalogs/public-surface-audit-v0.json`.

R005. WHEN the packet lands, THE SYSTEM SHALL document the audit as the
baseline input for `public-api-curation-v0`, `quickstart-suite-v0`,
`benchmark-scorecard-v0`, `stability-matrix-v0`, and `release-readiness-v0`.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT change algorithm
semantics, invent new solver recommendations, or widen into release automation
or family-level roadmap work.
