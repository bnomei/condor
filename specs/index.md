# Specs

Bounded implementation work belongs here after loops emit concrete change
packets.

Current state:

- completed specs:
  - `correctness-fixture-pack-v0`: starter integration-style correctness fixture pack implemented against the current public pathfinding API
  - `scenario-pack-manifest-v0`: first repo-tracked benchmark scenario pack manifest implemented and wired into the baseline bench
  - `benchmark-report-schema-v0`: first canonical JSON benchmark capture path implemented with a repo-tracked BFS report artifact
  - `astar-v0`: first alternate shortest-path algorithm implemented and validated against the starter correctness pack
  - `algorithm-comparison-benchmark-v0`: BFS and A* now benchmark and report under the same frozen scenario-pack flow
  - `bidirectional-bfs-v0`: bidirectional BFS now joins BFS and A* in the shared correctness and benchmark/report flow
  - `path-validation-helpers-v0`: reusable integration-test helpers now centralize valid-path, exact-cost, and no-path assertions
  - `rectangular-symmetry-reduction-v0`: first 4-connected symmetry-reduction baseline implemented, benchmarked, and kept as a measured portfolio algorithm
- ready specs:
  - `rectangular-symmetry-reduction-materialization-v0`: materialize the reduced room graph so RSR stops paying most of its cost in repeated decomposition and perimeter-target recovery
  - `jump-point-search-v0`: higher-risk uniform-cost grid-pruning packet now deferred behind the 4-connected symmetry-reduction path
- likely next specs:
  - (none committed yet)
