# C079 Post-Polyanya Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C079`.

## Hypothesis

Once `polyanya-v0` lands cleanly, the next higher-leverage bounded packet
should extract the exact navmesh mesh-adapter surface the first wave proved
necessary, rather than immediately jumping to a pragmatic navmesh algorithm or
another unrelated branch.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C078-polyanya-first-wave-keep.md`
- inspect `specs/polyanya-v0/requirements.md`
- inspect `specs/polyanya-v0/design.md`
- inspect `src/polyanya.rs`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| emit `navmesh-exact-mesh-adapter-v0` | high | extracts reusable exact geometry semantics for later navmesh families | medium | selected |
| emit `channel-search-family-v0` | medium | opens the pragmatic navmesh lane, but would hide the same adapter semantics inside another algorithm | medium-high | deferred |
| reopen weighted warehouse work | medium | still valuable later, but honestly parked behind narrower mechanism evidence | medium | deferred |
| emit navmesh benchmark/report widening | low-medium | useful after a second navmesh family exists, but premature with one algorithm | medium | deferred |

Key evidence:

- the first `Polyanya` wave needed a non-trivial mesh-adapter bridge to
  preserve portal-subsegment corner semantics truthfully
- that bridge is reusable across later exact navmesh families and should not
  remain hidden inside one algorithm module
- the staged continuous portfolio still keeps pragmatic navmesh families after
  the first exact navmesh lane, not before it

## Decision

- Keep the selection cycle.
- Emit `navmesh-exact-mesh-adapter-v0` as the next ready bounded packet.
- Keep `channel-search-family-v0` as the later pragmatic navmesh branch once
  the reusable exact adapter surface is no longer implicit inside `Polyanya`.
