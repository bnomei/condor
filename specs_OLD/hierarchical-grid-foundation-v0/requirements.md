# Requirements -- hierarchical-grid-foundation-v0

## Scope

Open the hierarchical grid lane with a preprocess/query contract, single-level
`HPAStar` implementation, and atlas-backed large-map evaluation. This packet
must keep the returned query result compatible with the current cardinal-grid
path surface and must not yet implement multi-level hierarchy work, HAA*,
multi-size agents, or dynamic cluster updates.

## Requirements

R001. WHEN `hierarchical-grid-foundation-v0` lands, THE SYSTEM SHALL add a
preprocess/query public contract for hierarchical grid search instead of
forcing hierarchy construction through the current one-shot `Pathfinder`
surface.

R002. WHEN `HPAStar` runs on the new contract, THE SYSTEM SHALL build a
single-level cluster/entrance abstraction and refine query results back into
cardinal grid paths on the current 4-way grid model.

R003. WHEN this packet validates, THE SYSTEM SHALL benchmark hierarchical query
work on larger atlas-backed maps and report preprocessing cost, query cost, and
path suboptimality against an exact baseline.

R004. WHEN the hierarchical lane reuses current validators, THE SYSTEM SHALL
materialize refined cardinal paths instead of exposing only abstract
cluster/portal routes.

R005. THIS PACK SHALL not implement multi-level hierarchy search, HAA*,
multi-size agents, multi-terrain abstractions, or dynamic cluster-update
maintenance.

