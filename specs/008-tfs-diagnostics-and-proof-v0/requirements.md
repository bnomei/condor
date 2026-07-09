# Requirements: 008-tfs-diagnostics-and-proof-v0

Roadmap group: `G-CONT-ORIG` (`docs/ROADMAP.md`). Evidence packs from `G-CONT-STRESS` (`006`).

R001: WHEN TFS is inspected for engineering THE SYSTEM SHALL expose a public `TfsDiagnostics` surface and `inspect()` (or equivalent) that records keep/revert knobs such as fractures, anchors, nodes, and a memory proxy without changing the `PolygonPathfinder` trait home.

R002: WHEN diagnostics run on stress packs THE SYSTEM SHALL report cost match vs VisibilityGraph where exactness is claimed, plus nodes/time/memory-proxy fields usable for keep/revert decisions.

R003: WHEN this packet lands THE SYSTEM SHALL complete at most one bounded TFS engineering keep/revert cycle driven by stress-pack evidence, with the decision logged.

R004: THE SYSTEM SHALL NOT introduce SDA*/BIHR, a new pathfinder trait, or unlogged TFS “improvements” without stress-family evidence.
