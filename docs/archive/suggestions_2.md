# Practical Feature Suggestions for Condor (Round 2)

Focused on ergonomics, runtime practicality, and multi-agent scenarios that
real game/robotics developers need day-to-day.

## 1. Partial / Incomplete Paths

When a goal is unreachable (e.g. on a different island), return the path to
the *closest reachable point* instead of just "not found". Track the
best-so-far node during search (lowest `h` value) and reconstruct the path
to it on failure. Every RTS and action game ships this — units should walk
toward the goal even if they cannot reach it.

## 2. Time-Budgeted / Bounded Search

Allow callers to set a node-expansion budget or wall-clock timeout. When the
budget is exhausted, return the best partial result found so far. Essential
for real-time applications where a 60 fps frame budget cannot tolerate
unbounded search on large maps.

## 3. Theta* (Any-Angle Grid Pathfinding)

A variant of A* that allows parent pointers to skip ahead via line-of-sight
checks, producing paths ~8–13% shorter than grid-constrained A*. Fits
directly into the existing `Pathfinder` trait. Minimal implementation effort,
large visual and cost improvement on open maps.

## 4. Path Smoothing / String-Pulling (Funnel Algorithm)

Post-process raw stair-step grid or navmesh corridor paths into smooth
natural trajectories using the Simple Stupid Funnel Algorithm. This is a
utility function, not a new algorithm — it takes any path output and removes
unnecessary turns. Universally needed for any visual application.

## 5. Local Avoidance (RVO / ORCA)

Reciprocal Velocity Obstacles let multiple agents avoid each other in
real-time without re-planning paths. This is the standard complement to
pathfinding in any multi-agent scenario — pathfinding gives the global
route, ORCA handles the local steering. Agents get a preferred velocity from
their path and ORCA adjusts it to avoid collisions.

## 6. Multi-Agent Pathfinding (MAPF)

Cooperative path planning where N agents must each reach their own goal
without colliding. Conflict-Based Search (CBS) is the canonical optimal
solver. Even a bounded-suboptimal variant (ECBS) would make Condor useful
for warehouse robotics and crowd simulation scenarios.

## 7. Flow Fields

Compute a single cost-integration + vector field for a goal, then steer any
number of agents through it. The standard approach for RTS crowd movement
(used in Supreme Commander). Complements the existing grid infrastructure
and mirrors the "preprocess once, query many" pattern already present in
`ContinuousShortestPathMap`.

## 8. Reachability / Island Detection

Pre-compute connected components via flood-fill so that unreachable queries
can be rejected in O(1) instead of exhausting the entire search space. A
trivial addition that prevents the worst-case A* performance (exploring
every node before reporting failure).

## 9. Path Compression and Waypoint Extraction

Compress a full cell-by-cell path into only the turning points (waypoints).
`[(0,0), (0,1), (0,2), (0,3)]` becomes `[(0,0), (0,3)]`. Useful for
reducing memory, network bandwidth, and downstream processing. Pair with an
expand function to reconstruct the full path when needed.

## 10. Serialization of Core Types

Derive `Serialize`/`Deserialize` (via the `serde` dependency already
present) on `Grid`, `Navmesh`, `PolygonScene`, and search result types.
Table-stakes for any practical integration — lets users save/load maps,
cache preprocessed data, and transmit paths over the network.

## Recommended Priority

Start with **partial paths** + **reachability detection** (cheap, fixes the
worst user-facing pain points), then **path smoothing** + **Theta***
(immediate visual quality wins), then **local avoidance (ORCA)** for
multi-agent scenarios.
