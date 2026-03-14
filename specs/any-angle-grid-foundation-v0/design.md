# Design -- any-angle-grid-foundation-v0

## Summary

Any-angle search is the largest remaining grid capability gap, but it does not
fit the current 4-way contract cleanly. Grid paths are currently integer cell
sequences with integer cost, while any-angle results need float costs and
non-cardinal segments.

This packet should therefore open a parallel lane:

- dedicated any-angle grid contract
- `ThetaStar` as the first implementation
- toy exact fixtures plus benchmark/report support for a distinct any-angle
  pack

## Research basis

- Theta*:
  `http://idm-lab.org/bib/abstracts/papers/aaai07a.pdf`
- Lazy Theta*:
  `http://idm-lab.org/bib/abstracts/papers/socs10a.pdf`
- Anya:
  `https://harabor.net/data/papers/hgoa-oaapip-16.pdf`
- Local discovery:
  `src/path.rs`, `src/search.rs`, `src/continuous.rs`,
  `tests/support/mod.rs`, and `src/benchmark_scenario_pack.rs`

Planning implication:

- do not mutate the 4-way grid contract in place
- reuse the repo's existing precedent for float-cost path/results from the
  polygonal lane
- keep `ThetaStar` first and treat `LazyThetaStar` / `Anya` as descendants on
  the same contract

## Proposed shape

- Add a dedicated any-angle grid module with public request/result/path types.
- Reuse `Point2`-style float geometry and float path-cost reporting rather than
  forcing integer cell-path semantics.
- Add line-of-sight helpers that encode the chosen no-corner-cut movement rule.
- Implement `ThetaStar` first.
- Add a distinct any-angle fixture/benchmark pack instead of overloading the
  current 4-way benchmark manifest.

## Key design choices

Use a sibling contract instead of mutating `Pathfinder`.

Why:

- the current grid lane is still intentionally 4-way and integer-cost
- existing validators assume cardinal adjacency for every step
- the repo already knows how to host a separate float-cost search lane

Start with `ThetaStar`, not `Anya`.

Why:

- `ThetaStar` is the simplest honest first packet
- it forces the contract decisions the lane actually needs
- `Anya` is still desirable, but it should reuse a stabilized any-angle surface

Keep exact toy fixtures alongside atlas-backed benchmark reuse.

Why:

- any-angle correctness still needs small hand-auditable exact witnesses
- later atlas-backed evaluation should reuse benchmark-atlas outputs instead of
  inventing another corpus policy
- correctness and benchmark packs should stay distinct

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

