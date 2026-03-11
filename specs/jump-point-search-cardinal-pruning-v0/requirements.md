# Requirements -- jump-point-search-cardinal-pruning-v0

## Scope

Implement a narrowed `JumpPointSearch` packet for the current uniform-cost
4-way grid model and wire it into the existing correctness and benchmark flow.
This packet is intentionally smaller than the older broad `jump-point-search-v0`
spec: it focuses on cardinal pruning and corridor skipping that preserve the
current public request/result contract.

## Requirements

R001. WHEN `JumpPointSearch` searches the current uniform-cost 4-way grid
model, THE SYSTEM SHALL return a correct shortest path or a correct no-path
result under the existing public `SearchResult` contract.

R002. WHEN `JumpPointSearch` explores the current baseline grid model, THE
SYSTEM SHALL use a bounded 4-way jump-point style pruning strategy that skips
through straight corridors and only stops at the goal, a dead end, or a
cardinal forced-turn condition needed to preserve optimality.

R003. WHEN `JumpPointSearch` receives an invalid start or goal, a blocked start
or goal, or `start == goal`, THE SYSTEM SHALL match the baseline semantics
already used by `Bfs`, `AStar`, `BidirectionalBfs`, and
`RectangularSymmetryReduction`.

R004. WHEN `JumpPointSearch` returns a result, THE SYSTEM SHALL reconstruct the
full step-by-step cardinal path and report `path_cost` plus deterministic
`visited_nodes` values through the existing `SearchStats` surface.

R005. WHEN the crate exposes baseline algorithms, THE SYSTEM SHALL export
`JumpPointSearch` through the public library surface alongside `Bfs`, `AStar`,
`BidirectionalBfs`, and `RectangularSymmetryReduction`.

R006. WHEN the baseline benchmark and report-capture flow enumerates supported
algorithms, THE SYSTEM SHALL support `jump-point-search` without changing the
frozen scenario-pack format or the canonical report schema.

R007. WHEN `jump-point-search-cardinal-pruning-v0` lands, THE SYSTEM SHALL
validate the algorithm against the shared correctness fixture pack before using
benchmark results for keep/revert decisions.
