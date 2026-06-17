# Requirements -- public-api-curation-v0

## Scope

This packet defines one bounded curation pass over Condor's external entrypoint
map so the crate root, README, and public-readiness docs present one deliberate
set of preferred imports and productization surfaces.

## Requirements

R001. WHEN `public-api-curation-v0` lands, THE SYSTEM SHALL define one curated
external entrypoint map derived from `public-surface-audit-v0` rather than
leaving public imports and productization surfaces implied across scattered
docs.

R002. WHEN the packet curates entrypoints, THE SYSTEM SHALL align crate-root
exports, README guidance, and supporting docs around the current endorsed
problem-model surfaces without changing underlying algorithm semantics.

R003. WHEN the packet names curated entrypoints, THE SYSTEM SHALL preserve the
repo's split public API shape and SHALL NOT invent a universal cross-model
trait or runtime auto-dispatch layer.

R004. WHEN the packet lands, THE SYSTEM SHALL clearly separate primary user
entrypoints from supporting recommendation, discovery, benchmark, or capture
surfaces so later quickstarts and release-readiness work can build on the same
map.

R005. WHEN the packet is validated, THE SYSTEM SHALL prove that the curated
entrypoint imports compile for the endorsed public models and that README/doc
guidance matches the curated map.

R006. IF the audit shows unresolved public-surface ambiguity, THEN THE SYSTEM
SHALL keep the ambiguity documented and bounded inside this packet rather than
widening into unrelated algorithm-roadmap changes.
