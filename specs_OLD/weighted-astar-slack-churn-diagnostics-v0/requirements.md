# Requirements -- weighted-astar-slack-churn-diagnostics-v0

## Scope

Implement a bounded weighted-`AStar` diagnostics packet for `condor` so the
repo can inspect the warehouse-like stale-pop and heuristic-slack failure mode
with enough structure to select a narrower follow-up guidance packet.

## Requirements

R001. WHEN `AStar.inspect` runs on weighted searches, THE SYSTEM SHALL expose
phase-aware diagnostics that distinguish search work before first goal
discovery from search work after first goal discovery.

R002. WHEN weighted diagnostics are captured on the current widened weighted
pack, THE SYSTEM SHALL make the warehouse-like stale-pop/slack behavior
inspectable without changing path-result, `path_cost`, or the current 4-way
movement contract.

R003. WHEN the packet lands, THE SYSTEM SHALL preserve the current frozen
uniform and weighted manifest contents and THE SYSTEM SHALL preserve weighted
path-cost consistency against `Dijkstra` on the current weighted fixtures and
benchmark pack.

R004. WHEN the packet is evaluated, THE SYSTEM SHALL refresh the warehouse,
comb, and ridge diagnostic artifacts needed for the next weighted selection
cycle without altering the canonical weighted comparison artifacts.

R005. WHEN this packet lands, THE SYSTEM SHALL avoid introducing a new weighted
algorithm family or a new comparator policy change inside `AStar`.
