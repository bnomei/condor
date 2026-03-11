# Loop Ledger -- pathfinding-algorithm-bakeoff

Meta:
- Loop: pathfinding-algorithm-bakeoff -- pathfinding algorithm bake-off
- Kind: explore
- Status: ready
- Mutable surfaces:
  - `Cargo.toml`
  - `README.md`
  - `benches/`
  - `src/`
  - `docs/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Resource locks:
  - none

## Current baseline
- `C002` captured the first manifest-backed BFS baseline across the `v0` scenario pack in `loops/pathfinding-algorithm-bakeoff/artifacts/C002-bfs-baseline-v0.md`
- `C004` now adds the first direct BFS-vs-A* comparison artifact in `loops/pathfinding-algorithm-bakeoff/artifacts/C004-bfs-vs-astar-v0.md`
- `C005` keeps the first A* tie-break tuning change in `loops/pathfinding-algorithm-bakeoff/artifacts/C005-astar-tiebreak-keep.md`
- `C006` keeps the goal-directed neighbor-order change in `loops/pathfinding-algorithm-bakeoff/artifacts/C006-astar-neighbor-order-keep.md`
- `C007` reverts the alternate equal-`f` tie-break experiment in `loops/pathfinding-algorithm-bakeoff/artifacts/C007-astar-tiebreak-revert.md`
- `C008` keeps the A* diagnostics tooling after confirming that the rooms case has heavy stale-pop churn in `loops/pathfinding-algorithm-bakeoff/artifacts/C008-astar-frontier-diagnostics-keep.md`
- `C009` reverts the indexed-frontier candidate after it reduced stale pops but regressed the broader benchmark wave in `loops/pathfinding-algorithm-bakeoff/artifacts/C009-indexed-frontier-revert.md`
- `C010` keeps the equal-`f` plateau diagnostics after showing that warehouse is a winning one-band plateau while rooms spreads work across many `f` levels in `loops/pathfinding-algorithm-bakeoff/artifacts/C010-equal-f-plateau-diagnostics-keep.md`
- `C011` keeps the heuristic-slack diagnostics after showing that the warehouse control stays exact-heuristic while rooms is overwhelmingly high-slack in `loops/pathfinding-algorithm-bakeoff/artifacts/C011-heuristic-slack-bands-keep.md`
- `C012` keeps `BidirectionalBfs` as a measured portfolio baseline after the first three-algorithm wave showed that it improves on `Bfs` in several slices but does not displace the kept `AStar` default in the frozen pack in `loops/pathfinding-algorithm-bakeoff/artifacts/C012-bidirectional-bfs-first-wave-keep.md`
- `C013` keeps the next-candidate selection cycle and emits `jump-point-search-v0` after comparing Jump Point Search against bidirectional A* as the next specialized uniform-cost grid packet in `loops/pathfinding-algorithm-bakeoff/artifacts/C013-next-grid-candidate-selection-keep.md`
- `C014` keeps the 4-connected feasibility refinement and emits `rectangular-symmetry-reduction-v0` as the preferred next bounded packet for the current rooms-heavy 4-way contract in `loops/pathfinding-algorithm-bakeoff/artifacts/C014-4-connected-symmetry-reduction-spec-keep.md`
- `C015` keeps `RectangularSymmetryReduction` as a measured baseline after the first benchmark wave preserved correctness, exposed a capture-schema gap, and showed a search-shape win with runtime dominated by implementation overhead in `loops/pathfinding-algorithm-bakeoff/artifacts/C015-rectangular-symmetry-reduction-first-wave-keep.md`
- `C016` keeps the first `RectangularSymmetryReduction` hot-path refactor after parent-only reconstruction and lighter successor materialization turned RSR into the fastest algorithm on the frozen rooms slice in `loops/pathfinding-algorithm-bakeoff/artifacts/C016-rectangular-symmetry-reduction-hotpath-keep.md`
- `C017` reverts the eager full-graph materialization candidate after it regressed every benchmark slice in `loops/pathfinding-algorithm-bakeoff/artifacts/C017-rectangular-symmetry-reduction-eager-materialization-revert.md`
- `C018` keeps the manual cardinal-successor path and focused inserted-endpoint regression coverage after the fresh four-algorithm wave preserved RSR's specialist wins without reopening the eager materialization failure in `loops/pathfinding-algorithm-bakeoff/artifacts/C018-rectangular-symmetry-reduction-manual-cardinal-keep.md`
- `C019` reverts the decomposition row-run cache candidate after it regressed every isolated RSR slice and confirmed that broader upfront decomposition precompute is the wrong next direction in `loops/pathfinding-algorithm-bakeoff/artifacts/C019-rectangular-symmetry-reduction-row-run-cache-revert.md`
- `C020` reverts the wider direct edge-emission candidate after it improved some isolated slices but regressed the rooms slice too sharply to displace the kept `C018` baseline in `loops/pathfinding-algorithm-bakeoff/artifacts/C020-rectangular-symmetry-reduction-direct-edge-emission-revert.md`
- `C021` reverts the stricter macro-edge-only direct-index candidate after it improved density and rooms but regressed warehouse, gap-wall, and comb too heavily in `loops/pathfinding-algorithm-bakeoff/artifacts/C021-rectangular-symmetry-reduction-macro-edge-only-revert.md`
- `C022` reverts a query-local touched-room materialization candidate after even the lazy side-cache form regressed every isolated RSR slice in `loops/pathfinding-algorithm-bakeoff/artifacts/C022-rectangular-symmetry-reduction-touched-room-materialization-revert.md`
- `C023` keeps query-local inserted-endpoint adapters after the isolated RSR wave improved `4/5` slices, held density within noise, and the refreshed shared wave preserved the current specialist portfolio shape in `loops/pathfinding-algorithm-bakeoff/artifacts/C023-rectangular-symmetry-reduction-endpoint-adapters-keep.md`
- `C024` keeps the next-family selection cycle and emits `jump-point-search-cardinal-pruning-v0` as the preferred next bounded packet for the current 4-way contract in `loops/pathfinding-algorithm-bakeoff/artifacts/C024-next-algorithm-family-selection-keep.md`
- `C025` keeps `JumpPointSearch` as a measured portfolio baseline after the first shared wave preserved path-cost consistency on `5/5` scenarios and beat every existing canonical baseline on `4/5` slices, with `corpus-rooms-84x60` left as the dominant weakness in `loops/pathfinding-algorithm-bakeoff/artifacts/C025-jump-point-search-first-wave-keep.md`
- `C026` keeps the JPS diagnostics tooling after confirming that the current bounded stop rule collapses jump length to roughly one step on rooms, warehouse, and gap-wall alike, leaving rooms slow because heuristic search still spreads over a large branch-heavy surface in `loops/pathfinding-algorithm-bakeoff/artifacts/C026-jump-point-search-rooms-diagnostics-keep.md`
- `C027` reverts the first less conservative JPS stop-rule candidate after it recovered large jump segments and slashed visited-node counts, but broke the frozen rooms shortest-path contract by returning path cost `472` instead of `400` in `loops/pathfinding-algorithm-bakeoff/artifacts/C027-jump-point-search-stop-rule-revert.md`
- `C028` keeps the new shortest-path surface diagnostics after proving that the frozen rooms shortest-path surface is itself almost entirely branch cells, so broad branch-skipping is structurally unsafe under the current 4-way contract in `loops/pathfinding-algorithm-bakeoff/artifacts/C028-jump-point-search-shortest-path-surface-keep.md`
- `C029` keeps the post-JPS selection cycle and emits `benchmark-capture-reliability-v0` as the next bounded packet because harness reliability now has higher portfolio leverage than more speculative JPS rule work or the residual RSR materialization branch in `loops/pathfinding-algorithm-bakeoff/artifacts/C029-post-jps-selection-keep.md`
- `C030` keeps the post-harness selection cycle and re-promotes `rectangular-symmetry-reduction-materialization-v0` as the best ready bounded implementation branch now that the harness packet is implemented and validated in `loops/pathfinding-algorithm-bakeoff/artifacts/C030-post-harness-selection-keep.md`
- `C031` keeps the materialized RSR packet after the refreshed canonical report improved `4/5` frozen-pack slices versus the prior RSR baseline while preserving exact path-cost and visited-node semantics, and it closes `rectangular-symmetry-reduction-materialization-v0` in `loops/pathfinding-algorithm-bakeoff/artifacts/C031-rectangular-symmetry-reduction-materialization-keep.md`
- `C032` keeps the weighted foundation plus `Dijkstra` packet after widening the core contract to explicit path cost and weighted traversal costs, landing the first weighted algorithm, and adding deterministic weighted toy fixtures without forcing the canonical benchmark pack to change yet in `loops/pathfinding-algorithm-bakeoff/artifacts/C032-weighted-grid-and-dijkstra-keep.md`
- `C033` keeps the Topological Fracture Search research intake as a deferred continuous-polygonal branch after reviewing `docs/exp-algo.md` and concluding that polygon-scene corpus, exact Euclidean oracles, and a new public contract must land before any TFS implementation packet in `loops/pathfinding-algorithm-bakeoff/artifacts/C033-topological-fracture-search-intake-keep.md`

## Best known result
- `C025`: `JumpPointSearch` now joins the portfolio as a kept online-pruning baseline after winning `4/5` slices against each current canonical competitor, but rooms remains too weak to justify any default-promotion claim yet

## Active hypothesis
- The uniform-cost 4-way pocket now has enough kept baselines and infrastructure. `C033` adds a promising continuous-polygonal branch, but it is gated on new foundations rather than immediate implementation. The next highest-leverage branch is still to make the weighted problem model comparable: `C032` landed weighted semantics plus `Dijkstra`, so the next step should select the first weighted fixture and benchmark packet while keeping TFS queued behind a future continuous-foundation packet.

## In Flight
- (none)

## Blocked
- (none)

## Next cycle
- Run a weighted-model selection cycle to choose the first bounded packet that makes `Dijkstra` comparable under the new weighted semantics: likely weighted correctness/corpus fixtures, weighted benchmark-pack expansion, or weighted A* support. Keep TFS deferred until a later selection cycle chooses whether to emit a `continuous-polygonal-foundation-v0` packet.

## Spec candidates
- (none committed yet)
- `rectangular-symmetry-reduction-v0`
  - Status: implemented
  - Location: `specs/rectangular-symmetry-reduction-v0/`
  - Reason: primary-source review showed a cleaner fit with the current 4-connected rooms/corridors contract than direct Jump Point Search implementation, and `C016` now proves it can win a real corpus slice once hot-path overhead is reduced
- `rectangular-symmetry-reduction-materialization-v0`
  - Status: implemented
  - Location: `specs/rectangular-symmetry-reduction-materialization-v0/`
  - Reason: `C031` kept the query-local room-side materialization packet after it improved `4/5` frozen-pack slices versus the prior canonical RSR baseline while preserving exact path-cost and visited-node semantics
- `jump-point-search-cardinal-pruning-v0`
  - Status: implemented
  - Location: `specs/jump-point-search-cardinal-pruning-v0/`
  - Reason: `C024` narrowed the JPS family to a bounded packet that fits the current 4-way contract, and `C025` then kept the first implementation wave after it preserved path-cost consistency and won `4/5` slices against every current canonical baseline
- `jump-point-search-v0`
  - Status: superseded
  - Location: `specs/jump-point-search-v0/`
  - Reason: it remains the broader ancestor spec, but `C024` supersedes it with a narrower descendant that better fits the current 4-way contract
- `benchmark-capture-reliability-v0`
  - Status: implemented
  - Location: `specs/benchmark-capture-reliability-v0/`
  - Reason: `C029` emitted the packet and it is now implemented, so benchmark capture fails loudly on missing Criterion coverage with explicit rerun guidance instead of silently producing partial progress
- `weighted-grid-and-dijkstra-v0`
  - Status: implemented
  - Location: `specs/weighted-grid-and-dijkstra-v0/`
  - Reason: `C032` widens the core contract to weighted traversal costs, lands `Dijkstra` as the first weighted algorithm, and creates the weighted toy fixture foothold needed before any weighted benchmark wave
- `continuous-polygonal-foundation-v0`
  - Status: not emitted
  - Location: `(not created yet)`
  - Reason: `C033` shows that TFS and any similar exact continuous planner need a polygon-scene API, Euclidean correctness oracles, continuous-scene corpus rules, and benchmark semantics before an algorithm implementation packet is bounded
- `topological-fracture-search-v0`
  - Status: deferred
  - Location: `docs/exp-algo.md`
  - Reason: the user-authored TFS design is promising, but `C033` concludes it should sit behind a foundation packet instead of being emitted directly into the current grid-first bakeoff
