# C009 Stability Recheck Keep

Captured for `correctness-oracle-matrix/C009`.

## Hypothesis

If no new problem model, fixture schema, or executable witness-helper gap has
become real after `C008`, then the next highest-leverage correctness move is
an explicit keep/stability cycle rather than another policy or helper packet,
because forcing new work would restate already-captured ambiguity without new
evidence.

## Validation

- inspect `docs/correctness-oracle-v0.md`
- inspect `loops/correctness-oracle-matrix/artifacts/C008-continuous-navmesh-level-b-witness-policy-keep.md`
- inspect `loops/correctness-oracle-matrix/state.json`
- inspect `fixtures/navmesh_pack_v0.toml`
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
| keep the lane parked on the current multi-model baseline | medium | preserves an honest baseline until a genuinely new correctness gap exists | low | selected |
| emit a navmesh Level A helper packet now | low | the helper gap is still plausible, but the evidence is the same pre-`C008` gap already parked in loop state | medium | deferred |
| refine the shared witness policy again | low | would repeat `C008` without a new contract change or fixture surface | low | rejected |

Key evidence:

- `C008` already closed the shared Level B continuous/navmesh witness-policy
  wording and explicitly parked the lane until a new fixture schema or
  executable witness-helper gap becomes real.
- The relevant executable surfaces for repeated-query polygon and exact
  navmesh correctness (`tests/continuous_shortest_path_map_v0.rs`,
  `tests/navmesh_exact_search_contract_v0.rs`, `tests/polyanya_v0.rs`,
  `tests/support/mod.rs`, `src/shortest_path_map.rs`, `src/navmesh.rs`, and
  `fixtures/navmesh_pack_v0.toml`) all predate this recheck and do not create
  a new post-`C008` correctness contract on their own.
- The only credible next refinement is still the bounded navmesh Level A
  portal-turn helper surface already named in `state.json`, but `C009` did not
  uncover a new fixture, API, or algorithm contract that makes that packet
  higher-leverage than staying stable.

## Decision

- Keep the cycle.
- Do not change `docs/`, `tests/`, or `fixtures/` for `C009`.
- Refresh the baseline with an explicit stability recheck so the loop can stay
  idle honestly until another correctness packet becomes genuinely real.
