# Requirements -- bidirectional-bfs-v0

## Scope

Implement a bidirectional shortest-path baseline for the current uniform-cost
4-way grid model and wire it into the existing correctness and benchmark flow.

## Requirements

R001. WHEN `BidirectionalBfs` searches the current uniform-cost 4-way grid
model, THE SYSTEM SHALL return a correct shortest path or a correct no-path
result under the existing public `SearchResult` contract.

R002. WHEN `BidirectionalBfs` receives an invalid start or goal, a blocked
start or goal, or `start == goal`, THE SYSTEM SHALL match the baseline
semantics already used by `Bfs` and `AStar`.

R003. WHEN `BidirectionalBfs` explores a valid query, THE SYSTEM SHALL expand
from both ends and reconstruct a shortest path when the two search waves meet.

R004. WHEN `BidirectionalBfs` reports stats, THE SYSTEM SHALL expose
`path_cost` and a deterministic `visited_nodes` count through the existing
`SearchStats` surface.

R005. WHEN the crate exposes baseline algorithms, THE SYSTEM SHALL export
`BidirectionalBfs` through the public library surface alongside `Bfs` and
`AStar`.

R006. WHEN the baseline benchmark and report-capture flow enumerates supported
algorithms, THE SYSTEM SHALL support `bidirectional-bfs` without changing the
frozen scenario-pack format.

R007. WHEN `bidirectional-bfs-v0` lands, THE SYSTEM SHALL validate the
algorithm against the shared correctness fixture pack before using benchmark
results for keep/revert decisions.
