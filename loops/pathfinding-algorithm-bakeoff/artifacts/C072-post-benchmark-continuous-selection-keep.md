# C072 Post-Benchmark Continuous Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C072`.

## Hypothesis

Once the repo has a canonical continuous benchmark wave for
`VisibilityGraph` versus `TopologicalFractureSearch`, the next
higher-leverage bounded packet should be `continuous-shortest-path-map-v0`
rather than another raw polygon competitor family or navmesh work.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C071-continuous-benchmark-first-wave-keep.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `specs/index.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| emit `continuous-shortest-path-map-v0` | high | opens the repeated-query exact lane on the current raw polygon substrate | medium | selected |
| reopen TFS tuning/optimization | medium | might improve a slower exact competitor, but teaches less than opening a new exact lane | medium | deferred |
| jump to `polyanya-v0` or navmesh substrate work | medium | important later, but still blocked on triangulation/navmesh contract work | high | deferred |
| reopen polygon-scene pack expansion | low | the current six-scene evaluator was already sufficient to rank the first exact pair | low | deferred |

Key evidence:

- the first continuous benchmark/report wave now exists and is canonical
- `VisibilityGraph` currently dominates the six-scene exact polygon pack while
  TFS remains exact but slower, so another raw polygon competitor is not the
  highest-leverage next refill
- both the program doc and the continuous portfolio already rank
  `continuous-shortest-path-map-v0` as the next staged family after the first
  direct benchmark wave
- repeated-query exact work can reuse the current raw polygon-scene substrate,
  unlike navmesh families

## Decision

- Keep the selection cycle.
- Emit `continuous-shortest-path-map-v0` as the next ready bounded packet.
- Keep navmesh families deferred until the repo has a triangulation/navmesh
  contract.
