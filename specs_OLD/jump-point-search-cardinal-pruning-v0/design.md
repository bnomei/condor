# Design -- jump-point-search-cardinal-pruning-v0

## Summary

Add `JumpPointSearch` as the next specialized uniform-cost grid algorithm for
the current 4-way contract, but narrow the first packet to cardinal pruning and
corridor skipping instead of forcing a broad direct translation of the older
JPS spec.

This spec stays within:

- `src/`
- `tests/`
- `benches/`
- `examples/`
- `artifacts/benchmark-reports/`

It does not change the frozen scenario pack, diagonal movement, weighted
terrain semantics, preprocessing APIs, or the existing `SearchResult` contract.

## Discovery Findings

- `C013` originally emitted `jump-point-search-v0` because grid-specialized
  pruning added more new signal than a bidirectional heuristic recombination.
- `C014` then deferred direct JPS implementation because the current 4-way
  contract made a broad formulation too risky relative to the rooms-focused RSR
  opportunity that existed at the time.
- `C023` now changes the decision economics:
  - `AStar` still wins `4/5` shared-wave slices as the fastest default
  - `RectangularSymmetryReduction` still supplies the specialist rooms /
    chokepoint / comb signal
  - further RSR materialization work is much narrower after `C022` failed
- Primary-source review still supports JPS as the strongest non-preprocessing
  next family:
  - Harabor and Grastien (AAAI 2011) position JPS as online graph pruning for
    uniform-cost grid maps
  - Harabor and Grastien (ICAPS 2014) show that the family can be improved
    further without adding preprocessing or extra memory
  - by contrast, portal-based heuristics rely on region partitioning and stored
    portal distances, which is a worse fit for the current one-shot benchmark
    contract
- The older `jump-point-search-v0` spec already anticipated this narrowing:
  its escalation note explicitly allowed splitting into a corridor-skipping
  packet if the full 4-way translation proved too brittle.

Primary sources reviewed:

- https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-aaai11.pdf
- https://users.cecs.anu.edu.au/~dharabor/data/papers/harabor-grastien-icaps14.pdf
- https://webdocs.cs.ualberta.ca/~jonathan/publications/ai_publications/portals.pdf

## Proposed Shape

- Add `src/algorithms/jump_point_search.rs`.
- Implement `JumpPointSearch` as a 4-way bounded JPS descendant that:
  - uses an A*-style frontier with the current Manhattan heuristic
  - scans along cardinal directions instead of expanding every intermediate
    cell
  - stops scans only at the goal, a dead end, or a forced-turn condition needed
    to preserve shortest-path correctness
  - reconstructs a full cardinal path by expanding each accepted jump segment
    into per-step positions
- Reuse the current frontier, parent-chain, and request/result wiring patterns
  from `AStar` and `RectangularSymmetryReduction` where possible.
- Export `JumpPointSearch` from `src/algorithms/mod.rs` and `src/lib.rs`.
- Extend `tests/correctness_fixture_pack_v0.rs` so the shared cases run against
  `JumpPointSearch`.
- Extend `benches/baseline.rs` and
  `examples/capture_benchmark_report.rs` to accept `jump-point-search`.
- Keep the packet online and query-local:
  - no preprocessing phase
  - no stored map abstractions
  - no new public preprocessing API

## Verification Plan

- `cargo test`
- `cargo check --benches`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- jump-point-search artifacts/benchmark-reports/jump-point-search-scenario-pack-v0-alpha.json`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Escalation Notes

- If the bounded cardinal-pruning packet still cannot preserve correctness
  cleanly, stop and return to the loop instead of widening the public contract
  or silently weakening path reconstruction guarantees.
- If the implementation wants preprocessing or stored jump tables to be
  worthwhile, stop and open a later preprocessing-oriented lane instead.
