# Requirements -- weighted-astar-post-goal-regrowth-diagnostics-v0

## Scope

Implement a diagnostics-only weighted-`AStar` follow-up packet for `condor` so
the repo can measure whether the warehouse-like post-goal tail is mostly queue
drain or phase-local frontier regrowth after the first goal has already been
discovered.

## Requirements

R001. WHEN weighted `AStar` continues after first goal discovery, THE SYSTEM
SHALL count relaxation attempts and accepted relaxations that occur strictly
after that point.

R002. WHEN the weighted inspector renders a scenario with a discovered goal,
THE SYSTEM SHALL expose post-goal regrowth metrics that compare accepted
post-goal work against both post-goal visited nodes and the frontier width at
first goal discovery.

R003. WHEN this packet lands, THE SYSTEM SHALL preserve exact path-cost parity
against `Dijkstra` and preserve current found-versus-no-path behavior on the
widened weighted benchmark pack.

R004. WHEN this packet lands, THE SYSTEM SHALL keep warehouse, comb, and ridge
directly comparable through widened weighted-pack assertions and refreshed
inspection artifacts.

R005. WHEN this packet lands, THE SYSTEM SHALL avoid changing frontier
ordering, pruning rules, benchmark manifests, or the current public search
result contract.
