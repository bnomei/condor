# Design -- navmesh-foundation-v0

## Summary

The repo now has a mature raw-polygon continuous lane: exact one-shot search,
pairwise benchmarking, and a repeated-query exact surface. The next blocked
frontier is not another raw-polygon family but the shared navmesh substrate
required by `polyanya-v0` and later channel-search families. This packet keeps
that step bounded by defining a deterministic manual navmesh contract first,
without coupling it to automatic triangulation from arbitrary polygon scenes.

## Proposed shape

- Add a dedicated navmesh module and public types under `src/`.
- Represent a starter navmesh as convex cells plus portal-based adjacency.
- Load deterministic fixtures from `fixtures/` so the substrate is testable
  before any geometry-generation pipeline exists.
- Add explicit point-location helpers for placing queries onto the navmesh.
- Keep navmesh validation and query semantics independent from the raw polygon
  one-shot contract.

## Packet boundary

This packet should:

- define a reusable navmesh data model
- validate convexity, portal symmetry, and connectivity
- support deterministic point placement and disconnected-region no-path checks
- add starter fixtures and integration tests

This packet does not need:

- Polyanya
- channel search / TA* / TRA*
- automatic triangulation from general polygon scenes
- benchmark/report updates for navmesh workloads

## Key design choice

Freeze the navmesh contract with manual deterministic fixtures before solving
triangulation generation.

Why:

- `polyanya-v0` needs a stable substrate more than it needs automatic mesh
  generation right away
- manual fixtures keep validation and oracle semantics bounded
- separating substrate definition from generation policy reduces rework if the
  later triangulation approach changes

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
