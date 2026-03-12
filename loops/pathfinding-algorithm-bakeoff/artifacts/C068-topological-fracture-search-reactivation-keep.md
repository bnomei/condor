# C068 Topological Fracture Search Reactivation Keep

Captured for `pathfinding-algorithm-bakeoff/C068`.

## Hypothesis

Once the repo has a validated `VisibilityGraph` baseline on the same exact
polygon-scene contract, the highest-leverage next bounded packet should be to
reactivate `topological-fracture-search-v0` on that contract rather than keep
it deferred behind already-completed gating work.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C067-visibility-graph-first-wave-keep.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `docs/exp-algo.md`
- inspect `specs/topological-fracture-search-v0/requirements.md`
- inspect `specs/topological-fracture-search-v0/design.md`
- inspect `specs/topological-fracture-search-v0/tasks.md`
- inspect `docs/pathfinding-program.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| reactivate `topological-fracture-search-v0` on the existing continuous contract | high | first direct TFS-versus-visibility comparison on the current polygon pack | medium | selected |
| jump to `continuous-shortest-path-map-v0` | medium | useful repeated-query lane, but not the next direct TFS comparator | medium | deferred |
| jump to `polyanya-v0` or channel-search families | medium | useful later, but still blocked on navmesh/triangulation substrate | high | deferred |
| reopen more continuous evaluator/foundation work | low | current six-scene evaluator already distinguishes exact detours and explicit separators | low | deferred |

Key evidence:

- `visibility-graph-v0` is now implemented, so the original TFS defer gate is
  satisfied
- the TFS packet can now narrow to algorithm-and-tests work instead of
  re-adding the already-implemented continuous contract
- repeated-query and navmesh families remain valuable, but they are no longer
  the highest-leverage next packet for the current continuous lane

## Decision

- Keep the selection cycle.
- Reactivate `topological-fracture-search-v0` as the next ready bounded packet.
- Keep repeated-query exact families and navmesh families deferred behind TFS
  or a future substrate-specific selection cycle.
