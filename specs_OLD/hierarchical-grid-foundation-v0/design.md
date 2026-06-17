# Design -- hierarchical-grid-foundation-v0

## Summary

Hierarchical pathfinding belongs on a preprocess/query lane, not on the
current one-shot grid trait. The repo already has a local pattern for that in
the repeated-query polygonal lane, and Tavily-backed research plus repo
discovery both point to the same constraint: the current frozen synthetic packs
are too small to judge `HPAStar` honestly.

This packet should therefore:

- add a preprocess/query grid hierarchy contract
- land single-level `HPAStar`
- evaluate it on larger atlas-backed maps with explicit preprocessing and
  suboptimality reporting

## Research basis

- HPA*:
  `https://www.semanticscholar.org/paper/Near-Optimal-Hierarchical-Path-Finding-Botea-M%C3%BCller/b0f0432ba69e4d730b93a75e3d19c8e9d811efac`
- HPA* implementation guidance:
  `https://skatgame.net/mburo/ps/hpaenh.pdf`
- Local discovery:
  `src/search.rs`, `src/shortest_path_map.rs`, `docs/map-corpus-v0.md`, and
  `tests/support/mod.rs`

Planning implication:

- use a builder/query contract similar to the repeated-query polygonal lane
- keep the first packet single-level and cardinal-path-materializing
- depend on atlas-backed larger maps for honest evaluation

## Proposed shape

- Add a hierarchical grid builder and prepared-query type.
- Implement single-level `HPAStar` with fixed clusters, entrances, and
  refinement back to the concrete grid.
- Add evaluation that records preprocessing time, query time, and path
  suboptimality versus an exact baseline on larger atlas-backed maps.

## Key design choices

Keep the first packet single-level.

Why:

- it is the smallest honest contract test
- multi-level hierarchy adds more tuning than the first packet needs
- the literature and practical notes both treat single-level HPA* as the
  simplest useful starting point

Refine back to cardinal paths.

Why:

- current grid validators already know how to judge cardinal paths
- returning only abstract routes would force new validators immediately
- the first hierarchy packet should test scale and suboptimality, not a new
  result surface

Depend on atlas-backed larger maps.

Why:

- the current tiny frozen synthetic pack is too small to justify hierarchy
- large-map pressure is the whole point of this lane
- the benchmark-atlas packet is the right place to freeze those corpora

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

