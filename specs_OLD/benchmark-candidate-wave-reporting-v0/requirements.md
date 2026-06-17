# Requirements -- benchmark-candidate-wave-reporting-v0

## Scope

Add a small benchmark-reporting surface for incumbent-versus-candidate waves
where both reports come from the same algorithm on the same frozen pack.

This packet stays inside the reporting/tooling lane. It does not change the
JSON benchmark-report schema, the benchmark scenario packs, or the public
library API.

## Requirements

R001. WHEN the candidate-wave comparison tool runs with two benchmark reports
from the same frozen pack and the same algorithm identity, THE SYSTEM SHALL
produce one markdown candidate-wave artifact.

R002. WHEN the candidate-wave artifact is generated, THE SYSTEM SHALL preserve
the scenario id, family, and slice while reporting baseline slope, candidate
slope, delta, and visited-node counts per scenario.

R003. WHEN both reports share the same algorithm identity, THE SYSTEM SHALL
render caller-supplied baseline and candidate labels so the two waves remain
distinguishable in the markdown output.

R004. IF the supplied reports differ in format version, benchmark command, pack
id, manifest path, scenario metadata, `result_found`, or `path_cost`, THEN THE
SYSTEM SHALL fail clearly rather than emit a partial candidate-wave artifact.

R005. IF the supplied reports do not share the same algorithm identity, THEN
THE SYSTEM SHALL fail clearly and direct the caller to the existing pairwise
algorithm comparison flow instead.

R006. WHEN `benchmark-candidate-wave-reporting-v0` lands, THE SYSTEM SHALL
track the first canonical same-algorithm candidate-wave artifact comparing the
restored weighted `AStar` alpha report against the preserved `C039`
cost-first candidate report.
