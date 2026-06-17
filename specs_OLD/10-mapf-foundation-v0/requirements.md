# Requirements -- mapf-foundation-v0

## Scope

This packet defines one bounded classical multi-agent pathfinding foundation for
Condor over shared grid-style assumptions and benchmark-compatible terminology.

## Requirements

R001. WHEN Condor exposes MAPF, THE SYSTEM SHALL define a public problem model
covering multiple agents, starts, goals, time-stepped plans, and conflict
semantics.

R002. WHEN MAPF plans are validated, THE SYSTEM SHALL support explicit conflict
checking and objective accounting over at least one standard objective such as
makespan or sum of costs.

R003. WHEN this packet lands, THE SYSTEM SHALL support repo-tracked starter MAPF
fixtures or benchmark imports compatible with the Moving AI MAPF benchmark style.

R004. WHEN this packet lands, THE SYSTEM SHALL provide one canonical starter
benchmark and report surface for future MAPF descendants.

R005. WHEN this packet lands, THE SYSTEM SHALL document the current MAPF
assumptions and non-goals so later descendants can remain benchmark-honest.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT yet implement CBS, ICBS,
or broader lifelong warehouse variants as direct descendants.
