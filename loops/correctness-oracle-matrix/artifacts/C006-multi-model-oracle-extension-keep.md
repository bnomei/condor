# C006 Multi-Model Oracle Extension Keep

Captured for `correctness-oracle-matrix/C006`.

## Hypothesis

Once the repo has real raw-polygon and navmesh correctness surfaces, the
highest-leverage correctness move is to extend the shared oracle baseline
rather than emitting another implementation packet or leaving the loop parked
on grid-only assumptions.

## Validation

- inspect `docs/correctness-oracle-v0.md`
- inspect `specs/continuous-polygonal-foundation-v0/requirements.md`
- inspect `specs/navmesh-foundation-v0/requirements.md`
- inspect `specs/navmesh-exact-search-contract-v0/requirements.md`
- inspect `specs/polyanya-v0/requirements.md`
- inspect `tests/continuous_polygonal_foundation_v0.rs`
- inspect `tests/navmesh_foundation_v0.rs`
- inspect `tests/navmesh_exact_search_contract_v0.rs`
- inspect `tests/polyanya_v0.rs`
- inspect `tests/support/mod.rs`
- `scripts/loop_eval.sh --loop correctness-oracle-matrix`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Correctness leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| stay parked on the current grid-heavy baseline | low | leaves the shared correctness policy behind the repo's actual continuous and navmesh contracts | low | rejected |
| emit a new continuous-only correctness implementation spec | medium | the reusable fixtures and helpers already exist, so another implementation packet would mostly duplicate current surfaces | medium | deferred |
| extend the shared correctness baseline to cover all active problem models | high | removes movement-model ambiguity and keeps future tests derivable from one policy source | low | selected |

Key evidence:

- `continuous-polygonal-foundation-v0` already introduced exact Euclidean
  reachable and explicit no-path polygon fixtures plus reusable polygon
  validity helpers.
- `navmesh-foundation-v0` already introduced explicit `InvalidStart`,
  `InvalidGoal`, connected, and no-path substrate outcomes.
- `navmesh-exact-search-contract-v0` and `polyanya-v0` already rely on exact
  navmesh witness-path and exact-cost assertions, so the correctness baseline
  should stop pretending that `v0` only means 4-way grid movement.
- The remaining gap was policy clarity in `docs/correctness-oracle-v0.md`,
  not another missing reusable helper or fixture pack.

## Decision

- Keep the cycle.
- Extend `docs/correctness-oracle-v0.md` to define lane-specific movement
  contracts for uniform grid, weighted grid, raw polygon, and navmesh work.
- Record invalid-query semantics as distinct from no-path whenever the public
  substrate exposes both.
- Return the correctness loop to stable mode until another new problem model or
  oracle surface becomes real.
