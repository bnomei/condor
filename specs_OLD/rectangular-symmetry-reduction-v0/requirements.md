# Requirements -- rectangular-symmetry-reduction-v0

## Scope

Implement a 4-connected symmetry-reduction baseline for the current
uniform-cost grid model and wire it into the existing correctness and benchmark
flow.

## Requirements

R001. WHEN `RectangularSymmetryReduction` searches the current uniform-cost
4-way grid model, THE SYSTEM SHALL return a correct shortest path or a correct
no-path result under the existing public `SearchResult` contract.

R002. WHEN `RectangularSymmetryReduction` receives an invalid start or goal, a
blocked start or goal, or `start == goal`, THE SYSTEM SHALL match the baseline
semantics already used by `Bfs`, `AStar`, and `BidirectionalBfs`.

R003. WHEN `RectangularSymmetryReduction` processes a valid query, THE SYSTEM
SHALL reduce 4-connected path symmetry through rectangle- or room-style
macro-expansion specialized for the current static uniform-cost grid model.

R004. WHEN `RectangularSymmetryReduction` traverses macro edges or reduced
states, THE SYSTEM SHALL reconstruct an exact cardinal step sequence so the
current correctness fixtures remain valid under the same path-shape rules.

R005. WHEN `RectangularSymmetryReduction` reports stats, THE SYSTEM SHALL
expose deterministic `path_cost` and `visited_nodes` values through the
existing `SearchStats` surface.

R006. WHEN the crate exposes baseline algorithms, THE SYSTEM SHALL export
`RectangularSymmetryReduction` through the public library surface alongside
`Bfs`, `AStar`, and `BidirectionalBfs`.

R007. WHEN `rectangular-symmetry-reduction-v0` lands, THE SYSTEM SHALL validate
the algorithm against the shared correctness fixture pack before using
benchmark results for keep/revert decisions.

R008. WHEN the baseline benchmark and report-capture flow enumerates supported
algorithms, THE SYSTEM SHALL support `rectangular-symmetry-reduction` without
changing the frozen scenario-pack format.
