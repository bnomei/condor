# C074 Navmesh Foundation Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C074`.

## Hypothesis

Once the repo has direct exact polygonal competition plus a repeated-query
exact lane on the raw obstacle substrate, the next higher-leverage bounded
packet should establish a deterministic navmesh substrate before `polyanya-v0`
or other navmesh-specific families are emitted.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C073-continuous-shortest-path-map-first-wave-keep.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- inspect `specs/index.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| emit `navmesh-foundation-v0` | high | opens the shared substrate required by `polyanya-v0` and later channel-search families | medium | selected |
| jump directly to `polyanya-v0` | medium | valuable exact navmesh family, but blocked on missing navmesh contract | high | deferred |
| jump to `channel-search-family-v0` | medium | useful later, but depends on the same substrate and is lower priority than exact navmesh work | high | deferred |
| emit automatic triangulation work first | medium | may be useful later, but mixes substrate definition with geometry-generation policy before the navmesh contract is frozen | high | deferred |
| reopen another raw polygon continuous family | low | the raw polygon lane already has one-shot exact, benchmark, and repeated-query exact coverage | medium | deferred |

Key evidence:

- the raw polygon continuous lane now has both direct exact comparison and
  repeated-query exact reuse on one contract
- both `polyanya-v0` and channel-search families still depend on a navmesh
  substrate that the repo does not yet have
- a shared substrate packet has higher reuse than committing immediately to one
  navmesh algorithm family
- the lower-risk first packet is a deterministic manual navmesh contract, not
  automatic triangulation from arbitrary polygon scenes

## Decision

- Keep the selection cycle.
- Emit `navmesh-foundation-v0` as the next ready bounded packet.
- Keep `polyanya-v0` and `channel-search-family-v0` deferred until the
  navmesh contract exists.
