# C008 Continuous/Navmesh Level B Witness Policy Keep

Captured for `correctness-oracle-matrix/C008`.

## Hypothesis

If the repeated-query polygon and exact navmesh lanes now both promise a
valid witness polyline without requiring every algorithm to replay the fixture
manifest witness exactly, then the next highest-leverage correctness move is
to refine shared Level B witness semantics rather than emit another
implementation packet, because future fixture design now risks confusing proof
witnesses with canonical path-shape requirements.

## Validation

- inspect `docs/correctness-oracle-v0.md`
- inspect `specs/continuous-shortest-path-map-v0/requirements.md`
- inspect `specs/navmesh-exact-search-contract-v0/requirements.md`
- inspect `specs/navmesh-exact-mesh-adapter-v0/requirements.md`
- inspect `src/shortest_path_map.rs`
- inspect `src/navmesh.rs`
- inspect `tests/support/mod.rs`
- inspect `tests/continuous_shortest_path_map_v0.rs`
- inspect `tests/navmesh_exact_search_contract_v0.rs`
- inspect `tests/polyanya_v0.rs`
- `scripts/loop_eval.sh --loop correctness-oracle-matrix`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Correctness leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| stay parked on the current multi-model baseline | low | leaves future continuous fixture authors to infer witness semantics from scattered tests and specs | low | rejected |
| emit a new witness-helper or fixture packet | medium | bounded, but it would add executable surface before the shared policy says what Level B witness variation is allowed | medium | deferred |
| refine the shared Level B continuous/navmesh witness policy | high | makes future polygon and navmesh tests derivable from one policy source without inventing a new result type or helper surface | low | selected |

Key evidence:

- `continuous-shortest-path-map-v0` requires exact Euclidean cost plus a valid
  witness polyline, and `tests/continuous_shortest_path_map_v0.rs` asserts
  validity plus cost rather than witness equality.
- `navmesh-exact-search-contract-v0` and `polyanya-v0` require the same
  exact-cost plus valid-polyline contract, and the current navmesh tests reuse
  `path_is_walkable` plus exact-cost checks instead of replaying fixture
  witnesses exactly.
- `navmesh-exact-mesh-adapter-v0` turns portal-subsegment corner behavior into
  an explicit reusable contract, so the shared correctness baseline now needs
  to say when such witness events are Level A canon and when they remain Level
  B variation.
- The remaining ambiguity was policy drift, not missing executable support.

## Decision

- Keep the cycle.
- Extend `docs/correctness-oracle-v0.md` with shared Level B witness semantics
  for raw polygon and navmesh fixtures.
- Treat continuous and navmesh fixture manifest witnesses as proof witnesses by
  default unless a fixture explicitly freezes a canonical obstacle-contact or
  portal-turn event.
- Keep the loop in stable mode until another new fixture schema or executable
  witness-helper gap becomes real.
