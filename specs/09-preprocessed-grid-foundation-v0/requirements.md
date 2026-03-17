# Requirements -- preprocessed-grid-foundation-v0

## Scope

This packet defines one bounded preprocess-once, query-many foundation for
future static-grid acceleration families in Condor.

## Requirements

R001. WHEN Condor exposes preprocessed grid search, THE SYSTEM SHALL provide a
public contract for build-once, query-many static-grid accelerators that
coexists with the current `Pathfinder` lane.

R002. WHEN the preprocessing contract is used, THE SYSTEM SHALL distinguish
build-time metadata and query-time search statistics from the current online
`Pathfinder` results.

R003. WHEN this packet lands, THE SYSTEM SHALL provide one canonical starter
benchmark and correctness surface for future preprocessed static-grid
descendants.

R004. WHEN this packet lands, THE SYSTEM SHALL document that candidate future
descendants include subgoal, hierarchical, and path-database-backed solvers
without choosing one concrete descendant yet.

R005. WHEN this packet lands, THE SYSTEM SHALL expose one bounded starter
baseline or reference implementation shape that later descendants reuse.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT yet implement compressed
path databases, subgoal graphs, or hierarchical search as direct descendants.
