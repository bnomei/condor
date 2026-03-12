# Requirements -- continuous-algorithm-comparison-benchmark-v0

## Scope

Benchmark and report the first exact continuous comparison wave for the
polygon-scene lane using `VisibilityGraph` and `TopologicalFractureSearch`
against the repo-tracked polygon scene pack, without changing the existing
grid benchmark packs or grid pathfinding contract.

## Requirements

R001. WHEN the system benchmarks the first continuous comparison pair, THE
SYSTEM SHALL benchmark `VisibilityGraph` and `TopologicalFractureSearch`
against the repo-tracked polygon scene pack through a deterministic continuous
benchmark entry point.

R002. WHEN the system captures a continuous benchmark report, THE SYSTEM SHALL
record per-scene duration, exact path cost, and visited-node metrics for each
continuous algorithm on the polygon-scene pack.

R003. WHEN the system compares the first continuous benchmark wave, THE SYSTEM
SHALL produce a canonical pairwise comparison artifact for
`VisibilityGraph` versus `TopologicalFractureSearch` on the same polygon-scene
pack.

R004. WHEN the first continuous benchmark packet lands, THE SYSTEM SHALL keep
the existing uniform and weighted grid benchmark packs, report schema, and
grid bench entry points stable.

R005. WHEN the packet validates, THE SYSTEM SHALL provide at least one
repo-tracked continuous benchmark artifact that can be reused by later
continuous families.
