# Design -- dynamic-replanning-foundation-v0

## Summary

Dynamic replanning does not fit the current grid API. The existing grid lane is
stateless and one-shot, while incremental heuristic search needs explicit state
reuse across update traces.

This packet should therefore open a sibling lane:

- stateful replanning contract
- deterministic update-trace fixtures
- `LifelongPlanningAStar` first

`DStarLite` should follow on the same contract. `FieldDStar` stays deferred
until the repo has a richer float/interpolated movement surface.

## Research basis

- Lifelong Planning A*:
  `https://www.semanticscholar.org/paper/Lifelong-Planning-A-Koenig-Likhachev/e4481d5f8a3a06caafa1a8eebb4cfacb66ad6004`
- D* Lite:
  `https://aaai.org/papers/00476-aaai02-072-d-lite/`
- Field D*:
  `http://robots.stanford.edu/isrr-papers/final/final-23.pdf`
- Local discovery:
  `src/search.rs`, `src/shortest_path_map.rs`,
  `examples/capture_benchmark_report.rs`, and
  `examples/support/benchmark_report_support.rs`

Planning implication:

- use `ContinuousShortestPathMap` as the local contract precedent
- start on the current integer grid model with `LifelongPlanningAStar`
- treat update traces and cold-vs-repair measurements as a new evaluator shape

## Proposed shape

- Add a stateful replanning module with explicit initialize / update / replan
  semantics.
- Define a trace fixture format for initial query + update sequence + expected
  outcomes.
- Implement `LifelongPlanningAStar` first.
- Add report capture for update traces rather than stuffing replans into the
  one-request benchmark schema.

## Key design choices

Use `LifelongPlanningAStar` first, not `DStarLite`.

Why:

- `DStarLite` is best understood as a descendant on the same incremental
  heuristic substrate
- `LifelongPlanningAStar` is the cleaner first contract test
- it opens the lane without committing to reverse-search specifics yet

Keep the first packet on the current integer grid model.

Why:

- the repo already supports exact integer grid correctness and weighted costs
- `FieldDStar` would widen both movement and evaluation semantics
- the first replanning packet should isolate state reuse, not interpolation

Treat trace reports as a new benchmark shape.

Why:

- current reports assume one request/result per scenario
- replanning needs cold-start vs repair timing and update counts
- forcing traces into the old schema would make amortization claims unclear

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

