# Requirements -- scenario-pack-manifest-v0

## Scope

Implement the first repo-tracked benchmark scenario pack manifest and connect
the baseline benchmark harness to it without changing library semantics.

## Requirements

R001. WHEN the system defines the `v0` benchmark scenario pack, THE SYSTEM
SHALL store it in a repo-tracked manifest file with a stable pack id and
version.

R002. WHEN the system loads the `v0` benchmark scenario pack, THE SYSTEM SHALL
define deterministic benchmark scenarios that cover at least:

- one density-driven Tier 1 synthetic case
- one structural Tier 1 synthetic case
- one Tier 2 structured synthetic case
- one chokepoint-heavy case
- one Tier 4 adversarial case

R003. WHEN the benchmark harness reads a scenario entry, THE SYSTEM SHALL
capture enough metadata to align with `docs/benchmark-harness-v0.md`,
including scenario id, family, dimensions, movement model, cost model, start,
goal, and benchmark reason.

R004. WHEN the benchmark harness runs the baseline benchmark, THE SYSTEM SHALL
construct each scenario deterministically from tracked manifest data and
benchmark it through the public pathfinding API.

R005. IF a scenario is part of the `v0` pack, THEN THE SYSTEM SHALL encode
reproducible generator or construction parameters in the manifest rather than
relying on undocumented hardcoded shapes.

R006. WHEN the first scenario pack manifest lands, THE SYSTEM SHALL keep the
bootstrap `bfs/128x128-gap-wall` benchmark represented as one named scenario
rather than discarding it.
