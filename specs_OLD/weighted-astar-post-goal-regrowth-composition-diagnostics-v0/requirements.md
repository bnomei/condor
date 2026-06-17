# Requirements -- weighted-astar-post-goal-regrowth-composition-diagnostics-v0

## Scope

Implement a diagnostics-only weighted-`AStar` follow-up packet for `condor` so
the repo can measure whether warehouse’s post-goal regrowth is primarily
first-touch exploration or improvement churn on already-seen nodes.

## Requirements

R001. WHEN weighted `AStar` accepts a relaxation after first goal discovery,
THE SYSTEM SHALL classify that acceptance as either a first-touch discovery or
an improvement to an already-seen node.

R002. WHEN the weighted inspector renders a discovered-goal scenario, THE
SYSTEM SHALL expose the composition of accepted post-goal relaxations and
derived shares for first-touch versus improvement churn.

R003. WHEN this packet lands, THE SYSTEM SHALL preserve exact path-cost parity
against `Dijkstra` and preserve current found-versus-no-path behavior on the
widened weighted benchmark pack.

R004. WHEN this packet lands, THE SYSTEM SHALL keep warehouse, comb, and ridge
directly comparable through widened weighted-pack assertions and refreshed
inspection artifacts.

R005. WHEN this packet lands, THE SYSTEM SHALL avoid changing frontier
ordering, pruning rules, benchmark manifests, or the current public search
result contract.
