# Requirements -- jump-point-search-v0

## Scope

Implement a Jump Point Search baseline for the current uniform-cost 4-way grid
model and wire it into the existing correctness and benchmark flow.

## Requirements

R001. WHEN `JumpPointSearch` searches the current uniform-cost 4-way grid
model, THE SYSTEM SHALL return a correct shortest path or a correct no-path
result under the existing public `SearchResult` contract.

R002. WHEN `JumpPointSearch` explores the current baseline grid model, THE
SYSTEM SHALL use jump-point style successor pruning specialized for the current
uniform-cost grid semantics while preserving shortest-path optimality.

R003. WHEN `JumpPointSearch` receives an invalid start or goal, a blocked start
or goal, or `start == goal`, THE SYSTEM SHALL match the baseline semantics
already used by `Bfs`, `AStar`, and `BidirectionalBfs`.

R004. WHEN `JumpPointSearch` returns a result, THE SYSTEM SHALL reconstruct the
full step-by-step cardinal path and report `path_cost` plus a deterministic
`visited_nodes` count through the existing `SearchStats` surface.

R005. WHEN the crate exposes baseline algorithms, THE SYSTEM SHALL export
`JumpPointSearch` through the public library surface alongside `Bfs`, `AStar`,
and `BidirectionalBfs`.

R006. WHEN the baseline benchmark and report-capture flow enumerates supported
algorithms, THE SYSTEM SHALL support `jump-point-search` without changing the
frozen scenario-pack format.

R007. WHEN `jump-point-search-v0` lands, THE SYSTEM SHALL validate the
algorithm against the shared correctness fixture pack before using benchmark
results for keep/revert decisions.
