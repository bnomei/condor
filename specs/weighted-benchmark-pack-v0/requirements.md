# Requirements -- weighted-benchmark-pack-v0

## Scope

Implement the first manifest-backed weighted benchmark packet for `condor` so
the repo can benchmark and capture canonical weighted-path results for
`Dijkstra` without changing the frozen uniform benchmark pack.

## Requirements

R001. WHEN the repo loads the first weighted benchmark pack, THE SYSTEM SHALL
support a separate manifest-backed scenario pack with deterministic weighted
4-way scenarios instead of mixing weighted scenarios into the current uniform
`scenario-pack-v0-alpha`.

R002. WHEN the weighted benchmark pack is constructed, THE SYSTEM SHALL include
at least three deterministic reachable scenarios that exercise different
weighted-search behaviors, including a cheaper-detour case, a forced-expensive
chokepoint case, and a broader structured-terrain case.

R003. WHEN benchmark scenario loading processes the weighted pack, THE SYSTEM
SHALL support `cost_model = "weighted"` and apply explicit traversal costs to
walkable cells while preserving the existing blocked-cell semantics.

R004. WHEN the benchmark harness executes the weighted pack, THE SYSTEM SHALL
benchmark `Dijkstra` on that pack without regressing the current uniform-pack
benchmark flow.

R005. WHEN canonical benchmark report capture runs for the weighted pack, THE
SYSTEM SHALL support generating a machine-readable weighted report for
`Dijkstra` using the existing report shape or an additive-compatible extension.

R006. WHEN this packet lands, THE SYSTEM SHALL preserve the current frozen
uniform benchmark pack, its benchmark ids, and its capture flow unchanged.

R007. WHEN the weighted pack is introduced, THE SYSTEM SHALL add deterministic
verification for weighted-scenario loading and capture-path correctness before
the resulting benchmark artifacts are used as a portfolio baseline.

R008. WHEN `weighted-benchmark-pack-v0` lands, THE SYSTEM SHALL not require
`AStar` or any other existing uniform-cost algorithm to become weighted-aware
in the same packet.
