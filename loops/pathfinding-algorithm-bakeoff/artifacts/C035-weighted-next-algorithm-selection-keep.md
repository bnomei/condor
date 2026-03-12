# C035 Weighted Next Algorithm Selection -- Keep

Date: 2026-03-12
Loop: `pathfinding-algorithm-bakeoff`
Cycle: `C035`
Recommendation: `keep`

## Question

Now that the weighted benchmark lane has a canonical `Dijkstra` artifact, what
is the highest-leverage next bounded weighted packet?

## Branches reviewed

1. Weighted `AStar` support
2. Broader weighted benchmark-pack/corpus expansion
3. Continuous-polygonal foundation/TFS follow-up

## Repo-local evidence

- `artifacts/benchmark-reports/dijkstra-weighted-benchmark-pack-v0-alpha.json`
  now freezes the first canonical weighted benchmark baseline.
- `tests/weighted_benchmark_capture_v0.rs` proves the weighted capture path is
  deterministic under the current schema.
- `src/algorithms/astar.rs` already supplies the closest reusable informed
  search shape, while `src/algorithms/dijkstra.rs` anchors exact weighted cost
  semantics.
- `fixtures/weighted_benchmark_scenario_pack_v0.toml` already covers three
  distinct weighted-search behaviors, so the weighted lane is comparable enough
  to measure a second algorithm.
- `docs/exp-algo.md` and `C033` still show that TFS belongs behind a future
  continuous-polygonal foundation, not as a direct follow-up to the weighted
  grid lane.

## Decision

Keep the weighted `AStar` branch and emit `weighted-astar-v0`.

Why this branch wins:

- highest portfolio leverage: it adds the first informed weighted competitor to
  the frozen weighted lane
- bounded scope: weighted heuristic search can reuse the current A* and
  weighted-grid foundations without reopening the benchmark manifest
- best comparison value: it creates the first real weighted head-to-head with
  `Dijkstra`, which is the next missing signal for algorithm selection

Why the others were deferred:

- Broader weighted corpus expansion is lower leverage now because the weighted
  lane already has enough deterministic variety to compare a second algorithm.
- Continuous-polygonal/TFS follow-up still crosses the current contract
  boundary and remains gated behind a later foundation packet.

## Emitted spec

- `specs/weighted-astar-v0/`

## Next move

Implement `weighted-astar-v0`, then recapture the weighted benchmark lane to
compare `WeightedAStar` directly against the canonical `Dijkstra` baseline.
