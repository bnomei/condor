# Design

## Summary

Keep the new weighted problem model separate from the frozen uniform benchmark
lane:

- add a dedicated weighted benchmark scenario-pack manifest
- extend shared scenario-pack loading to understand weighted traversal costs
- make the benchmark and report-capture flow pack-aware
- benchmark and capture `Dijkstra` on the weighted pack first

This packet is about evaluator readiness, not about adding the next weighted
algorithm.

## Proposed shape

- Introduce a new weighted benchmark manifest under `fixtures/` rather than
  widening the existing uniform manifest in place.
- Refactor the shared benchmark scenario-pack loader so it can load either the
  existing uniform pack or the new weighted pack through one consistent path.
- Represent weighted benchmark scenarios as deterministic grids plus explicit
  traversal-cost assignments derived from manifest-backed generator parameters.
- Extend the benchmark bench and report-capture entry points so they can select
  a pack and only enumerate algorithms valid for that pack.
- Seed one canonical weighted `Dijkstra` benchmark artifact so future weighted
  algorithms have a comparison target.

## Boundaries

- Do not change the current uniform benchmark manifest or its benchmark ids.
- Do not retrofit `Bfs`, `AStar`, `BidirectionalBfs`, `JumpPointSearch`, or
  `RectangularSymmetryReduction` to weighted semantics in this packet.
- Do not merge uniform and weighted scenarios into one pack.
- Do not reopen continuous-polygonal planning or TFS in this packet.

## Verification

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
