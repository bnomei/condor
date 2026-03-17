# Requirements -- benchmark-scorecard-v0

## Scope

This packet defines one public-facing benchmark and report coverage scorecard
for Condor's curated public surface set.

## Requirements

R001. WHEN consumers access the benchmark scorecard, THE SYSTEM SHALL expose
one row for each curated public problem-model or supporting surface whose
benchmark or report coverage matters for public adoption.

R002. WHEN the scorecard exposes a row, THE SYSTEM SHALL record the current
benchmark pack, capture target, canonical artifact path, or explicit gap note
that applies to that row.

R003. WHEN a surface has a known public benchmarking gap, THE SYSTEM SHALL mark
that gap explicitly rather than implying benchmark coverage that the repo does
not yet provide.

R004. WHEN the packet lands, THE SYSTEM SHALL provide one canonical export path
for the scorecard at `artifacts/catalogs/benchmark-scorecard-v0.json`.

R005. WHEN the packet lands, THE SYSTEM SHALL document the scorecard as a
public transparency surface about coverage, not as a new benchmark executor or
performance-ranking engine.

R006. IF this packet lands, THEN THE SYSTEM SHALL NOT change benchmark
semantics, add new benchmark families, or widen into release automation beyond
the bounded scorecard scope.
