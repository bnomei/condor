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
  - `jump-point-search-cardinal-pruning-v0`: first bounded 4-way JPS descendant implemented, benchmarked, and kept as a measured portfolio baseline
  - `benchmark-capture-reliability-v0`: Criterion artifact coverage validation and rerun guidance implemented, with deterministic failure-mode tests and shared capture-path validation
- ready specs:
  - `rectangular-symmetry-reduction-materialization-v0`: any remaining room-structure reuse must now be smaller than the failed touched-room cache attempts and build on the kept query-local inserted-endpoint adapter baseline
- superseded specs:
  - `jump-point-search-v0`: broader ancestor spec that remains superseded for the current 4-way contract by the implemented `jump-point-search-cardinal-pruning-v0` packet
- likely next specs:
  - (none committed yet)
