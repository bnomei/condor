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
- `C034` keeps the weighted benchmark-pack selection cycle and emits `weighted-benchmark-pack-v0` after choosing harness comparability over narrower weighted-fixture expansion or premature weighted `AStar` work in `loops/pathfinding-algorithm-bakeoff/artifacts/C034-weighted-benchmark-pack-selection-keep.md`
- `C035` keeps the reopened weighted selection cycle and emits `weighted-astar-v0` after the weighted benchmark lane lands a canonical `Dijkstra` artifact in `loops/pathfinding-algorithm-bakeoff/artifacts/C035-weighted-next-algorithm-selection-keep.md`
- `C036` keeps the first weighted `AStar` benchmark wave after the canonical weighted comparison shows that `AStar` beats `Dijkstra` on `3/3` frozen weighted scenarios with exact path-cost parity in `loops/pathfinding-algorithm-bakeoff/artifacts/C036-weighted-astar-first-wave-keep.md`
- `C037` keeps the weighted pack expansion wave after the widened weighted comparison shows that `AStar` still leads overall on `4/6` scenarios, but `Dijkstra` now owns two weighted slices on the broader evaluator in `loops/pathfinding-algorithm-bakeoff/artifacts/C037-weighted-pack-expansion-keep.md`
- `C038` keeps the weighted loss-diagnostics wave after focused scenario-level inspection shows that `weighted-warehouse-lanes-24x18` is a weak-heuristic plus stale-pop case while `weighted-comb-trap-20x10` is a same-`f` plateau case in `loops/pathfinding-algorithm-bakeoff/artifacts/C038-weighted-astar-loss-diagnostics-keep.md`
- `C039` reverts the equal-`f` cost-first ordering candidate after it flipped the two weighted loss slices into wins but catastrophically expanded the uniform `AStar` search surface in `loops/pathfinding-algorithm-bakeoff/artifacts/C039-weighted-astar-cost-first-equal-f-revert.md`
- `C040` keeps the weighted-only tuning selection cycle and emits `weighted-astar-guidance-v0` after choosing weighted-guidance work over plateau-only tuning or another weighted family in `loops/pathfinding-algorithm-bakeoff/artifacts/C040-weighted-only-guidance-selection-keep.md`
- `C041` reverts the `weighted-astar-guidance-v0` implementation after the first weighted-only gate flips the comb slice and narrows the warehouse loss, but drops the widened weighted standing from `4/6` wins to `3/6` and adds measurable uniform runtime overhead despite identical uniform control semantics in `loops/pathfinding-algorithm-bakeoff/artifacts/C041-weighted-astar-guidance-revert.md`
- `C042` keeps the reopened weighted selection cycle and emits `weighted-astar-plateau-run-guidance-v0` after choosing a comb-like plateau-run trigger over another broad conditional-guidance packet, another weighted family, or wider evaluator work in `loops/pathfinding-algorithm-bakeoff/artifacts/C042-plateau-run-guidance-selection-keep.md`
- `C043` reverts `weighted-astar-plateau-run-guidance-v0` after the narrow goal-cost plateau gate preserves uniform control but still loses on both target weighted slices and regresses every weighted scenario against the restored baseline in `loops/pathfinding-algorithm-bakeoff/artifacts/C043-weighted-astar-plateau-run-guidance-revert.md`
- `C044` keeps the post-`C043` selection cycle and emits `weighted-astar-slack-churn-diagnostics-v0` after choosing warehouse-like stale-pop/slack diagnostics over evaluator expansion or another weighted family in `loops/pathfinding-algorithm-bakeoff/artifacts/C044-post-c043-selection-keep.md`
- `C045` keeps the post-`C044` selection cycle and emits `weighted-astar-goal-bound-pruning-v0` after the new diagnostics prove that the warehouse loss is dominated by post-goal work and stale-pop churn in `loops/pathfinding-algorithm-bakeoff/artifacts/C045-post-c044-selection-keep.md`
- `C046` reverts `weighted-astar-goal-bound-pruning-v0` after the incumbent-bound packet reduces weighted visited nodes by only one node per slice, leaves the weighted standing at `4/6`, and regresses runtime on every weighted benchmark in `loops/pathfinding-algorithm-bakeoff/artifacts/C046-weighted-astar-goal-bound-pruning-revert.md`
- `C047` keeps the weighted follow-up focus shift after the repo chooses weighted correctness expansion over another immediate local `AStar` packet, weighted corpus widening, or another weighted family in `loops/pathfinding-algorithm-bakeoff/artifacts/C047-weighted-focus-shift-to-oracle-keep.md`
- `C048` keeps the post-oracle selection cycle after the repo rules out another immediate bounded warehouse packet and chooses to close `benchmark-portfolio-summary-v0` before reopening weighted algorithm work in `loops/pathfinding-algorithm-bakeoff/artifacts/C048-post-oracle-selection-keep.md`
- `C049` keeps the next selection cycle after the repo chooses and lands `benchmark-candidate-wave-reporting-v0`, closing the same-algorithm incumbent-versus-candidate reporting gap before any further weighted algorithm packet in `loops/pathfinding-algorithm-bakeoff/artifacts/C049-candidate-wave-reporting-selection-keep.md`
- `C050` keeps the post-`C049` selection cycle after the new candidate-wave artifact confirms that the preserved `C039` signal is still too broad to bound another weighted packet, so the loop stays in selection mode rather than forcing another revert-prone branch in `loops/pathfinding-algorithm-bakeoff/artifacts/C050-post-c049-selection-keep.md`

## Best known result
- `C050`: the repo now knows that even with canonical incumbent-versus-candidate evidence, the current weighted signal is still too broad to justify another local packet; the next weighted branch must explain why it helps warehouse without repeating the four current regressions

## Active hypothesis
- `C050` confirms that candidate-wave reporting closed a real harness gap, but it did not create a keepable weighted mechanism by itself. The repo still needs a positive, selective warehouse-focused hypothesis that explains why a candidate should help warehouse without regressing detour, terrain, ridge, and other current weighted wins. TFS remains gated behind a future continuous-foundation packet.

## In Flight
- (none)

## Blocked
- (none)

## Next cycle
- Reopen weighted selection only when the candidate-wave surface or fresh diagnostics expose a narrower warehouse-focused mechanism hypothesis that separates the warehouse win condition from the four current weighted regressions, or when a new evaluator gap clearly outranks it. Keep TFS deferred until a later selection cycle chooses whether to emit a `continuous-polygonal-foundation-v0` packet.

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
- `benchmark-candidate-wave-reporting-v0`
  - Status: implemented
  - Location: `specs/benchmark-candidate-wave-reporting-v0/`
  - Reason: `C049` shows that same-algorithm incumbent-versus-candidate reporting was the missing reusable harness surface once pairwise and portfolio views were already canonical
- `weighted-grid-and-dijkstra-v0`
  - Status: implemented
  - Location: `specs/weighted-grid-and-dijkstra-v0/`
  - Reason: `C032` widens the core contract to weighted traversal costs, lands `Dijkstra` as the first weighted algorithm, and creates the weighted toy fixture foothold needed before any weighted benchmark wave
- `weighted-benchmark-pack-v0`
  - Status: implemented
  - Location: `specs/weighted-benchmark-pack-v0/`
  - Reason: `C034` showed that the harness was still uniform-only, and the packet is now implemented with a canonical weighted `Dijkstra` artifact
- `weighted-astar-v0`
  - Status: implemented
  - Location: `specs/weighted-astar-v0/`
  - Reason: `C035` emitted the packet, and `C036` now proves that weighted `AStar` beats the canonical weighted `Dijkstra` baseline on all frozen weighted scenarios without path-cost regressions
- `weighted-benchmark-pack-expansion-v0`
  - Status: implemented
  - Location: `specs/weighted-benchmark-pack-expansion-v0/`
  - Reason: `C003` emitted the packet, and `C037` now proves that the wider weighted evaluator changes the weighted standing from a `3/3` sweep into a more informative `4/6` portfolio result
- `weighted-astar-guidance-v0`
  - Status: evaluated/reverted
  - Location: `specs/weighted-astar-guidance-v0/`
  - Reason: `C040` emitted the packet, and `C041` then rejected the first weighted-only gate after it preserved uniform control but reduced the widened weighted standing from `4/6` wins to `3/6`
- `weighted-astar-plateau-run-guidance-v0`
  - Status: evaluated/reverted
  - Location: `specs/weighted-astar-plateau-run-guidance-v0/`
  - Reason: `C042` emitted the packet, and `C043` then rejected it after the goal-cost plateau gate preserved uniform control but failed to improve either target weighted loss slice
- `weighted-astar-slack-churn-diagnostics-v0`
  - Status: implemented
  - Location: `specs/weighted-astar-slack-churn-diagnostics-v0/`
  - Reason: `C044` emitted the packet after `C043` showed that the next evidence gap is warehouse-like stale-pop/slack phase structure rather than another comb-like plateau trigger, and the packet is now implemented and validated with refreshed warehouse/comb/ridge diagnostics
- `weighted-astar-goal-bound-pruning-v0`
  - Status: evaluated/reverted
  - Location: `specs/weighted-astar-goal-bound-pruning-v0/`
  - Reason: `C045` emitted the packet after the completed diagnostics wave proved that the warehouse weighted loss is dominated by post-goal work and all stale pops occur after first goal discovery, and `C046` then rejected it after the candidate regressed every weighted benchmark while barely reducing search work
- `weighted-correctness-fixture-pack-v0`
  - Status: implemented
  - Location: `specs/weighted-correctness-fixture-pack-v0/`
  - Reason: `C047` shifts weighted follow-up from immediate local `AStar` tuning into evaluator quality, and `correctness-oracle-matrix/C003` now lands the manifest-backed weighted correctness pack across the frozen six-scenario weighted corpus
- `continuous-polygonal-foundation-v0`
  - Status: not emitted
  - Location: `(not created yet)`
  - Reason: `C033` shows that TFS and any similar exact continuous planner need a polygon-scene API, Euclidean correctness oracles, continuous-scene corpus rules, and benchmark semantics before an algorithm implementation packet is bounded
- `topological-fracture-search-v0`
  - Status: deferred
  - Location: `docs/exp-algo.md`
  - Reason: the user-authored TFS design is promising, but `C033` concludes it should sit behind a foundation packet instead of being emitted directly into the current grid-first bakeoff
