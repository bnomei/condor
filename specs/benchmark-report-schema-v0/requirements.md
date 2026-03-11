# Requirements -- benchmark-report-schema-v0

## Scope

Implement the first stable benchmark report format for the manifest-backed
`v0` scenario pack and provide a repo-local capture command that materializes a
report artifact from existing Criterion output plus the public search API.

## Requirements

R001. WHEN the system captures a canonical benchmark wave, THE SYSTEM SHALL
serialize the result as a stable JSON report with a tracked `format_version`.

R002. WHEN the system writes the `v0` benchmark report, THE SYSTEM SHALL record
run metadata including the benchmark command, algorithm name, scenario-pack id,
and capture timestamp.

R003. WHEN the system writes a scenario entry, THE SYSTEM SHALL record stable
scenario metadata aligned with `docs/benchmark-harness-v0.md`, including
`scenario_id`, `family`, `slice`, `dimensions`, `movement_model`, and
`cost_model`.

R004. WHEN the system captures search results for a scenario, THE SYSTEM SHALL
compute them through the public pathfinding API and record `result_found`,
`path_cost`, and `visited_nodes`.

R005. WHEN the system captures timing results for a scenario, THE SYSTEM SHALL
load the matching Criterion estimate artifact and record at least the slope
point estimate, slope confidence interval, and median point estimate.

R006. IF a required Criterion estimate artifact or manifest entry is missing,
THEN THE SYSTEM SHALL fail with a clear error rather than silently producing a
partial canonical report.

R007. WHEN the first `v0` report schema lands, THE SYSTEM SHALL generate and
track the first repo-local BFS report artifact for the current
`scenario-pack-v0-alpha` benchmark wave.
