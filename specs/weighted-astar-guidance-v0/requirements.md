# Requirements -- weighted-astar-guidance-v0

## Scope

Implement a weighted-only `AStar` guidance packet for `condor` so the repo can
test the strongest `C039` lesson, a cost-aware equal-`f` preference, without
changing the current uniform `AStar` baseline.

## Requirements

R001. WHEN `AStar` searches a grid that contains weighted traversal costs, THE
SYSTEM SHALL apply a weighted-only frontier-guidance policy that can differ
from the current uniform tie-break behavior while preserving optimal weighted
path cost under the existing `SearchResult` contract.

R002. WHEN `AStar` searches a default-cost grid, THE SYSTEM SHALL preserve the
current uniform frontier ordering and current uniform benchmark ids unchanged.

R003. WHEN weighted-only guidance lands, THE SYSTEM SHALL preserve weighted
path-result and `path_cost` consistency against `Dijkstra` on the current
weighted toy fixtures and the widened weighted benchmark pack.

R004. WHEN the weighted guidance packet is evaluated, THE SYSTEM SHALL refresh
the canonical weighted `AStar` report artifact, the weighted comparison
artifact, and temporary uniform-control evidence sufficient for the loop to
keep or revert the packet without disturbing the canonical uniform artifact.

R005. WHEN this packet lands, THE SYSTEM SHALL preserve the current frozen
weighted manifest contents, the current frozen uniform pack contract, and the
current 4-way public movement model.
