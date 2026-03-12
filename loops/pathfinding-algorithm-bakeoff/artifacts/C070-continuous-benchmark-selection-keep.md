# C070 Continuous Benchmark Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C070`.

## Hypothesis

Once the repo has both `VisibilityGraph` and `TopologicalFractureSearch` on
the same six-scene polygon pack, the highest-leverage next bounded packet
should be benchmark/reporting for that pair rather than a third continuous
algorithm family.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C069-topological-fracture-search-first-wave-keep.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `specs/index.md`
- inspect `specs/visibility-graph-v0/tasks.md`
- inspect `specs/topological-fracture-search-v0/tasks.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| emit `continuous-algorithm-comparison-benchmark-v0` | high | lets the first continuous pair compete under the same evidence model as the grid lane | low-to-medium | selected |
| jump to `continuous-shortest-path-map-v0` | medium | valuable repeated-query family, but adds a third continuous algorithm before the first pair can be benchmarked | medium | deferred |
| jump to navmesh substrate work | medium | useful later for Polyanya/channel families, but blocked on a different substrate | high | deferred |
| reopen polygon-scene foundation or corpus work | low | the current six-scene evaluator is already enough for the first pairwise continuous wave | low | deferred |

Key evidence:

- the repo now has a direct exact continuous comparison pair on one contract
- the user’s north-star goal is algorithm competition under benchmarks, and
  the continuous lane cannot do that honestly yet
- another algorithm family would broaden the lane faster than the evaluator
  can compare it

## Decision

- Keep the selection cycle.
- Emit `continuous-algorithm-comparison-benchmark-v0` as the next ready
  bounded packet.
- Keep repeated-query and navmesh families deferred until the continuous lane
  has its first benchmark/report wave.
