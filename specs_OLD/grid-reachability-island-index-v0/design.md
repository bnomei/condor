# Design -- grid-reachability-island-index-v0

## Summary

The current grid lane still treats unreachable queries as ordinary failed
searches. That keeps the public contract simple, but it means the repo has no
reusable connected-component surface yet even though disconnected fixtures are
already part of correctness policy.

This packet should add the smallest honest shared precompute:

- a reusable connected-component index for the current 4-way `Grid`
- optional no-path short-circuiting for one-shot grid pathfinders
- deterministic correctness coverage for disconnected fixtures

## Research basis

- Connected-component reachability guidance:
  `https://arongranberg.com/astar/documentation/stable/usingnodes.html`
- Local discovery:
  `src/grid.rs`, `src/search.rs`, `tests/correctness_fixture_pack_v0.rs`, and
  `tests/support/mod.rs`

Planning implication:

- keep the current result contract
- expose the reachability index as a reusable building block
- let later preprocess/query or dynamic lanes decide how to maintain it

## Proposed shape

- Add a public grid reachability index type that flood-fills the current
  walkable cell graph and stores component ids.
- Let current pathfinders use the index as an optional no-path precheck rather
  than forcing the logic into every algorithm module independently.
- Preserve current reachable-path semantics and all existing path validation.

## Key design choices

Keep the public search result binary.

Why:

- the repo deliberately still models grid search as `found` vs `not_found`
- partial-path behavior is a separate product decision
- the reachability packet is valuable even without any API widening

Expose the index as reusable infrastructure instead of algorithm-private logic.

Why:

- later hierarchical or dynamic lanes can reuse the same component surface
- correctness tests can assert disconnected semantics directly
- it avoids duplicated flood-fill code across algorithms

Avoid benchmark-pack changes in the first packet.

Why:

- the current benchmark packs are reachable-only by construction
- the cheapest honest value is correctness and query-time optimization first
- later benchmark work can decide whether no-path performance deserves a
  dedicated pack

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

