# Requirements: 004-dynamic-navmesh-update-foundation

R001: WHEN dynamic navmesh updates are applied THE SYSTEM SHALL support bounded cell and portal availability changes over the current navmesh substrate.

R002: WHEN an update changes navmesh availability THE SYSTEM SHALL define prepared navmesh data as stale until rebuilt from the current materialized navmesh.

R003: WHEN dynamic traces are loaded THE SYSTEM SHALL provide deterministic update-plus-requery fixtures with expected raw and rebuilt-prepared query outcomes.

R004: WHEN the capture example runs THE SYSTEM SHALL emit per-step update, invalidation, query result, and rebuild status data.

R005: THE SYSTEM SHALL document how the dynamic lane extends current exact/practical navmesh routing without replacing it.

R006: WHEN dynamic prepared queries are requested THE SYSTEM SHALL provide a rebuild-backed helper that applies updates, materializes the current navmesh, rebuilds prepared data, and returns raw/prepared outcomes from the same state.

R007: WHEN dynamic navmesh evidence is published THE SYSTEM SHALL distinguish rebuild-only dynamic behavior from incremental repair, tactical routing, or mesh-generation claims.

R008: THE SYSTEM SHALL NOT implement tactical scoring, threat fields, local steering, arbitrary mesh carving, triangulation, or in-place prepared repair in this packet.
