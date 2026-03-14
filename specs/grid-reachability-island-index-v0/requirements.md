# Requirements -- grid-reachability-island-index-v0

## Scope

Add a reusable grid reachability / island index for the current 4-way grid
contract and use it to short-circuit disconnected no-path queries without
changing the existing binary `found` / `not_found` result surface. This packet
must not add partial paths, per-agent traversal tags, or dynamic incremental
component maintenance.

## Requirements

R001. WHEN `grid-reachability-island-index-v0` lands, THE SYSTEM SHALL compute
connected components for the current `Grid` walkability contract and expose a
reusable query surface for component lookup and same-island checks.

R002. WHEN a 4-way grid query has valid endpoints on different islands, THE
SYSTEM SHALL allow current grid pathfinders to return `not_found` without
exhausting the whole disconnected search space.

R003. WHEN the new reachability index is used by future grid work, THE SYSTEM
SHALL keep it separate from the current stateless `Pathfinder` trait so later
preprocess/query or stateful lanes can reuse it without another redesign.

R004. WHEN this packet validates, THE SYSTEM SHALL preserve existing reachable
query behavior and add deterministic no-path coverage on disconnected starter
fixtures.

R005. THIS PACK SHALL not add partial-path return values, benchmark-pack
widening, tag-aware reachability, or dynamic graph-update maintenance.

