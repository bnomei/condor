# Requirements -- weighted-astar-first-touch-regrowth-slack-diagnostics-v0

## Scope

Implement a diagnostics-only weighted-`AStar` follow-up packet for `condor` so
the repo can measure the heuristic-slack shape of first-touch accepted
post-goal regrowth.

## Requirements

R001. WHEN weighted `AStar` accepts a first-touch relaxation after first goal
discovery, THE SYSTEM SHALL classify that acceptance by heuristic-slack band.

R002. WHEN the weighted inspector renders a discovered-goal scenario, THE
SYSTEM SHALL expose first-touch post-goal slack composition and derived shares.

R003. WHEN this packet lands, THE SYSTEM SHALL preserve exact path-cost parity
against `Dijkstra` and preserve current found-versus-no-path behavior on the
widened weighted benchmark pack.

R004. WHEN this packet lands, THE SYSTEM SHALL keep warehouse, comb, and ridge
directly comparable through widened weighted-pack assertions and refreshed
inspection artifacts.

R005. WHEN this packet lands, THE SYSTEM SHALL avoid changing frontier
ordering, pruning rules, benchmark manifests, or the current public search
result contract.
