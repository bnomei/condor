# Requirements -- benchmark-portfolio-summary-v0

## Scope

Extend the current benchmark-report tooling so two or more canonical benchmark
reports from the same frozen pack can be summarized in one markdown artifact
that answers which algorithm wins on which scenario family.

This packet stays inside the reporting/tooling lane. It does not change the
JSON report schema, the benchmark scenario pack, or the public library API.

## Requirements

R001. WHEN the summary tool runs with two or more canonical benchmark reports
from the same frozen pack, THE SYSTEM SHALL produce one markdown portfolio
summary artifact.

R002. WHEN the summary artifact is generated, THE SYSTEM SHALL identify the
fastest algorithm for each scenario while preserving the scenario id, family,
and slice.

R003. WHEN multiple scenarios share a family, THE SYSTEM SHALL aggregate
family-level win counts by algorithm inside the summary artifact.

R004. IF supplied reports differ in format version, benchmark command, manifest
path, pack id, or scenario metadata, THEN THE SYSTEM SHALL fail clearly rather
than emit a partial portfolio summary.

R005. IF supplied reports disagree on `result_found` or `path_cost` for any
scenario, THEN THE SYSTEM SHALL fail clearly rather than hide a correctness
mismatch behind timing-only output.

R006. WHEN `benchmark-portfolio-summary-v0` lands, THE SYSTEM SHALL track the
first canonical three-algorithm portfolio summary artifact for `bfs`, `astar`,
and `bidirectional-bfs` on the frozen `v0` pack.
