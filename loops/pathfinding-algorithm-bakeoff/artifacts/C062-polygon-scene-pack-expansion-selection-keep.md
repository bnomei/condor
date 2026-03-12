# C062 Polygon Scene Pack Expansion Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C062`.

## Hypothesis

Once the continuous polygonal foundation is implemented, the highest-leverage
next packet may be evaluator breadth rather than direct TFS implementation or
premature continuous benchmark/report work.

## Validation

- inspect `docs/pathfinding-program.md`
- inspect `docs/exp-algo.md`
- inspect `specs/continuous-polygonal-foundation-v0/requirements.md`
- inspect `specs/continuous-polygonal-foundation-v0/design.md`
- inspect `fixtures/polygon_scene_pack_v0.toml`
- inspect `tests/continuous_polygonal_foundation_v0.rs`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Evaluator/program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| immediate `topological-fracture-search-v0` | high | promising, but still judged by only three toy scenes | high | deferred |
| continuous benchmark/report packet | medium | useful later, but premature without a first continuous algorithm baseline | medium | deferred |
| leave the continuous lane at the starter foundation only | low | preserves cleanliness but leaves the continuous evaluator too narrow | low | rejected |
| `polygon-scene-pack-expansion-v0` | high | broadens the continuous oracle/corpus surface before TFS and stays aligned with the project’s evaluator-first rule | low-to-medium | selected |

Key evidence:

- the current polygon pack has only three starter scenes, enough to prove the
  substrate but too narrow to discriminate continuous algorithm behavior
- `docs/exp-algo.md` explicitly frames TFS as strong on macro-obstacle open
  spaces and weak on checkerboard-like fracture density, so the evaluator needs
  more than a straight-line, one-obstacle detour, and one separator
- the program doc already prefers corpus and evaluator investment before
  algorithm proliferation when the evaluator is still changing

## Decision

- Keep the selection cycle.
- Emit `specs/polygon-scene-pack-expansion-v0/` as the next bounded continuous
  packet.
- Keep direct `topological-fracture-search-v0` implementation deferred behind
  that broader continuous evaluator surface.
