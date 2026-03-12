# C064 Topological Fracture Search Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C064`.

## Hypothesis

Once the continuous foundation and widened polygon scene pack are both in
place, the highest-leverage next packet may be a bounded first TFS
implementation rather than further evaluator widening or premature continuous
benchmark/report work.

## Validation

- inspect `docs/exp-algo.md`
- inspect `docs/pathfinding-program.md`
- inspect `fixtures/polygon_scene_pack_v0.toml`
- inspect `specs/continuous-polygonal-foundation-v0/requirements.md`
- inspect `specs/polygon-scene-pack-expansion-v0/requirements.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C061-continuous-polygonal-foundation-keep.md`
- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C063-polygon-scene-pack-expansion-keep.md`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| widen the continuous evaluator again immediately | medium | useful later, but the current six-scene pack is already diverse enough for a first bounded algorithm packet | medium | deferred |
| continuous benchmark/report packet before any continuous algorithm | low-to-medium | premature without a first algorithm artifact to capture | medium | deferred |
| leave the continuous lane idle after evaluator widening | low | preserves cleanliness but does not test the user-authored research intake | low | rejected |
| `topological-fracture-search-v0` | high | directly exercises the deferred continuous lane behind the now-stable polygon scene API and widened starter corpus | medium | selected |

Key evidence:

- the continuous lane now has both a validated environment contract and a
  widened six-scene evaluator covering open, macro-obstacle, slalom, and
  blocked families
- `docs/exp-algo.md` already provides the intended first exact continuous
  algorithm family and the repo’s next leverage is testing that intake behind a
  bounded contract
- continuous benchmark/report work can follow once the repo has at least one
  continuous algorithm to capture

## Decision

- Keep the selection cycle.
- Emit `specs/topological-fracture-search-v0/` as the next bounded packet.
- Keep the initial scope narrower than the full paper: static point-agent
  polygon scenes, exact mode only, and no dynamic updates or anytime search in
  the first packet.
