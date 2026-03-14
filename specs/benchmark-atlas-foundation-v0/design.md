# Design -- benchmark-atlas-foundation-v0

## Summary

The repo's benchmark lane is still bounded to synthetic manifest-backed uniform
and weighted grid packs plus a polygon-scene pack. Tavily-backed research makes
it clear that the next leverage jump is external benchmark authority, but the
repo also has two local constraints:

- the current public grid contract is still `4-way`
- the benchmark/capture pipeline is hard-coded around three pack kinds and does
  not yet include navmesh

This packet should therefore open the atlas lane honestly instead of pretending
that raw Moving AI octile scenario truths already match Condor's current grid
contract.

## Research basis

- Moving AI benchmark overview:
  `https://www.movingai.com/benchmarks/grids.html`
- Moving AI map/scenario formats:
  `https://www.movingai.com/benchmarks/formats.html`
- Repo discovery:
  `src/benchmark_scenario_pack.rs`, `benches/baseline.rs`,
  `examples/capture_benchmark_report.rs`, and `README.md`

Planning implication:

- treat Moving AI maps and scenarios as source material first
- freeze Condor-owned subsets with explicit provenance and contract metadata
- widen the benchmark/report pipeline before treating the atlas as routine
  benchmark input

## Proposed shape

- Keep the current synthetic scenario-pack flow intact for existing
  `uniform` and `weighted` packs.
- Add a sibling atlas ingest/normalize path that preserves Moving AI
  provenance and records Condor's benchmark contract explicitly.
- Parameterize capture/report selection beyond the current closed pack enum so
  atlas-backed grid packs and a dedicated exact navmesh benchmark pack can plug
  into the same report-support flow.
- Keep navmesh benchmark data separate from the starter correctness-first
  navmesh fixture pack.

## Key design choices

Treat raw Moving AI scenarios as provenance, not immediate 4-way truth.

Why:

- the source scenarios assume octile movement and diagonal costs
- the current grid lane is still 4-way with integer path costs
- silently mixing those contracts would make the first atlas wave dishonest

Freeze small repo-owned subsets instead of vendoring whole corpora.

Why:

- the program still wants deterministic, reviewable in-repo artifacts
- the corpus policy already prefers normalized fixtures over large raw dumps
- smaller subsets are enough to unblock any-angle and hierarchical work

Separate navmesh benchmark packs from navmesh correctness packs.

Why:

- the starter navmesh fixture pack is correctness-first and too small for
  benchmark reasoning
- navmesh benchmark metadata needs `slice`, `family`, and `benchmark_reason`
- widening the correctness pack into a benchmark pack would blur two different
  evaluators

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

