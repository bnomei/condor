# Requirements -- continuous-shortest-path-map-v0

## Scope

Implement the first repeated-query exact polygonal pathfinding packet on the
repo's current raw polygon-scene contract by adding a bounded source-rooted
continuous shortest-path-map family, without introducing a navmesh substrate
or changing the existing grid pathfinding contract.

## Requirements

R001. WHEN `continuous-shortest-path-map-v0` lands after the first canonical
continuous benchmark wave, THE SYSTEM SHALL reuse the existing continuous
polygon-scene contract instead of modifying the current grid `Pathfinder`
trait or grid `SearchResult` types.

R002. WHEN the system preprocesses a static polygon scene for repeated
queries, THE SYSTEM SHALL expose a source-rooted exact shortest-path-map
surface that can answer multiple goal queries on the same scene and source
without rebuilding the full search state for each goal.

R003. WHEN the shortest-path-map surface solves a reachable scene on the
current polygon-scene contract, THE SYSTEM SHALL return an exact Euclidean
path cost and a valid witness polyline whose endpoints match the source/goal
query and whose segments stay inside free space or valid boundary contact.

R004. WHEN the shortest-path-map surface is asked about a blocked
boundary-separator goal, THE SYSTEM SHALL return explicit no-path instead of a
bogus witness polyline.

R005. WHEN the first shortest-path-map packet lands, THE SYSTEM SHALL validate
it through deterministic repeated-query integration coverage using the current
polygon-scene substrate plus at least one multi-goal reuse case.

R006. THIS PACK SHALL not introduce triangulation/navmesh work, dynamic
obstacle updates, agent-radius inflation, or a new benchmark/corpus packet in
the first implementation wave.
