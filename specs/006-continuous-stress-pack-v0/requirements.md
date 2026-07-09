# Requirements: 006-continuous-stress-pack-v0

Roadmap group: `G-CONT-STRESS` (`docs/ROADMAP.md`).

R001: WHEN Condor loads continuous stress fixtures THE SYSTEM SHALL expose `fixtures/polygon_scene_stress_pack_v0.toml` through a public `load_polygon_scene_stress_pack` entrypoint that reuses the existing polygon-scene pack shape.

R002: WHEN the stress pack is loaded THE SYSTEM SHALL include Condor-owned families `macro-boulder-open`, `u-trap-arena`, `pillar-forest`, and `repeated-query-static`.

R003: WHEN stress scenes claim exact cost THE SYSTEM SHALL carry oracle/witness fields compatible with the existing polygon-scene pack contract.

R004: WHEN the pack is productized THE SYSTEM SHALL document provenance as Condor-owned stress families (not third-party redistribution) and prove load + basic family coverage with focused tests.

R005: THE SYSTEM SHALL NOT mix navmesh and raw polygons in this pack, redistribute third-party maps, or declare TFS/VG wins from this packet alone.
