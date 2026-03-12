# C066 Visibility Graph Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C066`.

## Hypothesis

Once the continuous lane has both a widened six-scene evaluator and a
source-backed competitor slate, the highest-leverage next packet may be a
canonical exact visibility-graph baseline rather than direct TFS
implementation, navmesh work, or another research-only cycle.

## Validation

- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/exp-algo.md`
- inspect `fixtures/polygon_scene_pack_v0.toml`
- inspect `specs/topological-fracture-search-v0/requirements.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C065-continuous-competitor-portfolio-research-keep.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| implement `topological-fracture-search-v0` immediately | high | useful, but still lacks a canonical exact baseline for comparison | medium | deferred |
| emit `visibility-graph-v0` | high | establishes the first exact apples-to-apples polygonal baseline on the current substrate | low-to-medium | selected |
| jump directly to `continuous-shortest-path-map-v0` | medium | valuable later for repeated-query work, but heavier than needed for the first direct comparator | medium | deferred |
| jump to `polyanya-v0` or channel-search families | medium | useful later, but blocked on navmesh/triangulation substrate that does not exist yet | high | deferred |

Key evidence:

- the Tavily-backed portfolio now ranks visibility-graph search as the cleanest
  first exact comparator on the current polygon-scene contract
- the widened six-scene pack is now broad enough to judge a first comparator
  without still behaving like a three-scene toy substrate
- landing one canonical exact baseline before TFS makes the continuous lane
  more honest and easier to benchmark later

## Decision

- Keep the selection cycle.
- Emit `specs/visibility-graph-v0/` as the next bounded packet.
- Keep `topological-fracture-search-v0` emitted but deferred until the repo has
  a first canonical exact baseline on the same polygon-scene contract.
