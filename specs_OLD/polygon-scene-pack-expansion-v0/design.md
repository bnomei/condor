# Design -- polygon-scene-pack-expansion-v0

## Summary

`continuous-polygonal-foundation-v0` created the bounded-world polygon-scene
substrate, but the continuous evaluator is still only three toy scenes wide.
Before emitting a direct TFS implementation packet, widen the deterministic
continuous fixture surface so future continuous algorithms are judged on more
than one exact detour and one separator.

## Proposed shape

- Extend `fixtures/polygon_scene_pack_v0.toml` in place rather than creating a
  second pack.
- Add at least three new fixtures chosen for exact reasonability, such as:
  - a multi-obstacle slalom or staggered-detour family
  - a boundary-hugging or corridor-like exact detour family
  - a second blocked family that is not just the current vertical separator
- Keep every new fixture small enough that exact witness paths or explicit
  no-path proofs remain deterministic and human-auditable.
- Reuse the existing continuous integration pack in
  `tests/continuous_polygonal_foundation_v0.rs` and shared helpers in
  `tests/support/mod.rs` rather than inventing a second validation surface.

## Why this outranks direct TFS

- The current pack is wide enough to prove the substrate, not wide enough to
  discriminate continuous algorithm behavior.
- `docs/exp-algo.md` claims TFS should excel on macro-obstacle open-space
  routing and degrade on dense fracture counts; that claim needs a wider
  evaluator before implementation work is bounded honestly.
- Continuous benchmark/report work is still premature until there is at least
  one continuous algorithm to capture.

## Boundaries

- Do not implement TFS, visibility graphs, or any other continuous pathfinder.
- Do not widen the benchmark harness in this packet.
- Do not modify uniform or weighted grid fixtures.

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
