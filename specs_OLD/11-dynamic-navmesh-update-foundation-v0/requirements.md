# Requirements -- dynamic-navmesh-update-foundation-v0

## Scope

This packet defines one bounded mutable-navmesh update and requery substrate for
future dynamic and tactical navmesh routing in Condor.

## Requirements

R001. WHEN Condor exposes dynamic navmesh updates, THE SYSTEM SHALL define a
public update model for applying bounded environment changes to the current
navmesh routing substrate.

R002. WHEN updates are applied, THE SYSTEM SHALL define explicit invalidation,
repair, or rebuild semantics for prepared navmesh data before requery.

R003. WHEN this packet lands, THE SYSTEM SHALL support deterministic update plus
requery fixtures and capture surfaces for the dynamic navmesh lane.

R004. WHEN this packet lands, THE SYSTEM SHALL document how the dynamic lane
extends current exact and practical navmesh routing without replacing them.

R005. WHEN this packet lands, THE SYSTEM SHALL leave room for future tactical or
cost-aware routing descendants without hard-coding one tactical model now.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT yet implement threat
fields, local steering, or a full tactical scoring family.
