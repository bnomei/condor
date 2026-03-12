# Requirements -- weighted-astar-goal-bound-pruning-v0

## Scope

Implement a bounded weighted-`AStar` follow-up packet for `condor` so the repo
can test whether a goal-cost incumbent bound can cut the warehouse-like
post-goal search tail revealed by `weighted-astar-slack-churn-diagnostics-v0`
without reopening the broader regressions from earlier weighted guidance
branches.

## Requirements

R001. WHEN weighted `AStar` has first discovered a goal path, THE SYSTEM SHALL
be able to treat that path cost as an incumbent upper bound for subsequent
weighted-only pruning decisions without changing the current uniform search
path.

R002. WHEN the incumbent bound engages, THE SYSTEM SHALL preserve
found-versus-no-path behavior and path-cost parity against `Dijkstra` on the
current weighted fixtures and widened weighted benchmark pack.

R003. WHEN the packet is evaluated on the widened weighted pack, THE SYSTEM
SHALL make the warehouse-like post-goal tail inspectable enough to tell whether
the bound materially reduces post-goal visited nodes and stale-pop churn.

R004. WHEN the packet lands, THE SYSTEM SHALL preserve the current frozen
uniform and weighted manifests and SHALL refresh only the candidate weighted
artifacts needed for a keep-or-revert decision.

R005. WHEN this packet lands, THE SYSTEM SHALL avoid introducing a new weighted
algorithm family, a new movement model, or a broad weighted heuristic rewrite.
