# Requirements: 003-mapf-foundation

R001: WHEN Condor exposes MAPF foundation types THE SYSTEM SHALL model multiple agents, starts, goals, static grid maps, time-stepped plans, and objectives.

R002: WHEN a MAPF plan is validated THE SYSTEM SHALL allow wait actions and 4-way cardinal moves while rejecting bounds, blocked-cell, and illegal-transition errors.

R003: WHEN conflicts are checked THE SYSTEM SHALL report vertex conflicts and direct edge-swap conflicts with involved agents and timestep.

R004: WHEN objective metrics are requested THE SYSTEM SHALL report makespan and sum of costs using the packet's fixed arrival/wait semantics.

R005: WHEN this foundation lands THE SYSTEM SHALL include starter fixtures, docs, and a capture/report example.

R006: WHEN starter MAPF planning is requested THE SYSTEM SHALL provide a deterministic fixed-order reservation-table baseline with explicit finite limits and failure reporting.

R007: WHEN a starter planner returns a plan THE SYSTEM SHALL validate the output through the foundation validator before reporting it as valid.

R008: WHEN MAPF evidence is published THE SYSTEM SHALL distinguish validation-only fixtures from starter-planner fixtures and avoid claims of optimal or complete MAPF solving.

R009: THE SYSTEM SHALL NOT implement CBS, ICBS, ECBS, optimal MAPF planning, lifelong task assignment, local avoidance, or third-party MAPF import in this packet.
