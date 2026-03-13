# C077 Polyanya Selection Keep

Captured for `pathfinding-algorithm-bakeoff/C077`.

## Hypothesis

If `navmesh-exact-search-contract-v0` lands cleanly, then the next
higher-leverage bounded packet should be `polyanya-v0` as the first exact
navmesh algorithm on the reusable evaluator surface, rather than another
substate packet or a later pragmatic navmesh family.

## Validation

- inspect `loops/pathfinding-algorithm-bakeoff/artifacts/C076-navmesh-exact-search-contract-selection-keep.md`
- inspect `specs/navmesh-exact-search-contract-v0/requirements.md`
- inspect `specs/navmesh-exact-search-contract-v0/design.md`
- inspect `specs/navmesh-exact-search-contract-v0/tasks.md`
- inspect `docs/pathfinding-program.md`
- inspect `docs/continuous-competitor-portfolio-v0.md`
- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Program leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| emit `polyanya-v0` | high | opens the first exact navmesh algorithm lane on the reusable evaluator | medium | selected |
| emit another navmesh contract packet | low | the reusable exact navmesh search/evaluator surface now exists | medium | deferred |
| emit `channel-search-family-v0` | medium | useful later, but intentionally sequenced after one exact navmesh lane exists | high | deferred |
| reopen weighted warehouse work | medium | still valuable later, but honestly parked behind narrower mechanism evidence | medium | deferred |

Key evidence:

- the deterministic manual navmesh substrate is implemented
- the exact navmesh contract and starter exact oracles are now implemented
- the staged portfolio already treats `Polyanya` as the leading first exact
  navmesh family once the reusable substrate/evaluator gates are closed

## Decision

- Keep the selection cycle.
- Emit `polyanya-v0` as the next ready bounded packet.
- Keep pragmatic navmesh families deferred until the first exact navmesh lane
  exists.
