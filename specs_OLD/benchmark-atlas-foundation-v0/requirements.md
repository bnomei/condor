# Requirements -- benchmark-atlas-foundation-v0

## Scope

Add an external benchmark-atlas foundation that ingests Moving AI grid source
material into repo-tracked provenance data, freezes Condor-owned canonical
subsets, and widens the benchmark/report flow to handle atlas-backed grid packs
plus the first exact navmesh benchmark pack. This packet must stay honest about
the current movement-model gap: raw Moving AI octile scenario truths must not
be silently treated as current 4-way benchmark truth. It must not build a
leaderboard UI, MAPF ingestion, or dynamic replanning trace reports.

## Requirements

R001. WHEN atlas ingestion lands, THE SYSTEM SHALL load Moving AI map/scenario
source material into repo-tracked normalized metadata with explicit provenance
instead of hiding the source relationship inside ad hoc scripts or notes.

R002. WHEN current grid algorithms consume atlas-backed benchmark packs, THE
SYSTEM SHALL freeze Condor-owned canonical subset manifests that record both
the original source movement model and the Condor benchmark movement/cost model
instead of reusing raw octile optimal-length claims as 4-way truth.

R003. WHEN benchmark capture/reporting runs on atlas-backed or navmesh packs,
THE SYSTEM SHALL support pack-specific loaders and algorithms beyond the
current closed `uniform` / `weighted` / `continuous` trio while preserving
comparable report metadata and result validation.

R004. WHEN the first navmesh benchmark wave lands, THE SYSTEM SHALL define a
dedicated exact navmesh benchmark pack with benchmark ids, families, slices,
and benchmark reasons instead of overloading the starter correctness-first
navmesh fixture pack.

R005. WHEN atlas-backed and navmesh benchmark packs are tracked in-repo, THE
SYSTEM SHALL keep the subsets intentionally small and documented so later
any-angle and hierarchical work can reuse them without reopening corpus policy.

R006. THIS PACK SHALL not implement a public leaderboard/viewer, MAPF
benchmark ingestion, 8-way grid algorithm work, or dynamic replanning trace
reports.

