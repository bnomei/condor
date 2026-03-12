# Requirements -- weighted-astar-plateau-run-guidance-v0

## Scope

Implement a plateau-run-gated weighted `AStar` guidance packet for `condor`
so the repo can test whether the positive `C039` equal-`f` cost-first signal
should only activate inside sustained low-churn weighted plateaus instead of
on every weighted grid.

## Requirements

R001. WHEN weighted `AStar` enters a sustained equal-`f` plateau with low
stale-frontier churn, THE SYSTEM SHALL apply a narrower plateau-run guidance
policy that can differ from the current weighted comparator behavior while
preserving optimal weighted path cost under the existing `SearchResult`
contract.

R002. WHEN a weighted search does not satisfy the plateau-run trigger, THE
SYSTEM SHALL preserve the current weighted comparator path, and THE SYSTEM
SHALL preserve the current uniform comparator path on default-cost grids.

R003. WHEN plateau-run guidance lands, THE SYSTEM SHALL preserve weighted
path-result and `path_cost` consistency against `Dijkstra` on the current
weighted toy fixtures and the widened weighted benchmark pack.

R004. WHEN the plateau-run packet is evaluated, THE SYSTEM SHALL refresh the
canonical weighted `AStar` report artifact, the weighted comparison artifact,
and temporary uniform-control evidence sufficient for the loop to keep or
revert the packet without disturbing the canonical uniform artifact.

R005. WHEN this packet lands, THE SYSTEM SHALL preserve the current frozen
weighted manifest contents, the current frozen uniform pack contract, and the
current 4-way public movement model.
