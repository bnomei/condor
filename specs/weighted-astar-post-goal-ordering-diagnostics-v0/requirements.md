# Requirements -- weighted-astar-post-goal-ordering-diagnostics-v0

## Scope

Implement a diagnostics-only weighted-`AStar` follow-up packet for `condor` so
the repo can measure how much post-goal work sits below, at, or above the
first discovered goal cost, and how much of that work is already queued when
the goal is first found.

## Requirements

R001. WHEN weighted `AStar` first discovers a goal path, THE SYSTEM SHALL make
the queued frontier composition inspectable relative to that first discovered
goal cost.

R002. WHEN weighted `AStar` continues after first goal discovery, THE SYSTEM
SHALL classify post-goal visited nodes and stale pops by estimated total cost
relative to that first discovered goal cost.

R003. WHEN this packet lands, THE SYSTEM SHALL preserve found-versus-no-path
behavior and exact path-cost parity against `Dijkstra` on the current weighted
fixtures and widened weighted benchmark pack.

R004. WHEN this packet lands, THE SYSTEM SHALL expose the new diagnostics
through the weighted inspector and the widened weighted-pack assertions so the
warehouse, comb, and ridge slices remain directly comparable.

R005. WHEN this packet lands, THE SYSTEM SHALL avoid changing frontier ordering,
heuristic logic, the benchmark manifests, or the current public search result
contract.
