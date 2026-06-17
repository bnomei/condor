# Requirements -- algorithm-comparison-benchmark-v0

## Scope

Extend the current benchmark and canonical report flow so `Bfs` and `AStar`
can compete on the same manifest-backed `v0` scenario pack without changing
the existing report schema.

## Requirements

R001. WHEN the baseline benchmark runs, THE SYSTEM SHALL benchmark both `Bfs`
and `AStar` against every scenario in `fixtures/benchmark_scenario_pack_v0.toml`.

R002. WHEN the system records benchmark results, THE SYSTEM SHALL keep
benchmark ids namespaced by algorithm while preserving the current scenario
metadata and report-field schema.

R003. WHEN the canonical report capture tool runs, THE SYSTEM SHALL accept an
algorithm selector and produce the same stable JSON report shape for that
algorithm's Criterion results.

R004. IF the caller requests an unsupported algorithm or the matching Criterion
estimate artifacts do not exist, THEN THE SYSTEM SHALL fail clearly rather than
silently producing a partial comparison artifact.

R005. WHEN `algorithm-comparison-benchmark-v0` lands, THE SYSTEM SHALL generate
and track the first canonical `AStar` benchmark report artifact alongside the
existing BFS report.
