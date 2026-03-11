# C027 Jump Point Search Stop Rule Revert

Captured for `pathfinding-algorithm-bakeoff/C027`.

## Hypothesis

If the current bounded `JumpPointSearch` stop rule is too conservative, then a
less conservative forced-turn-oriented rule should recover real jump segments
on branch-heavy maps without breaking the frozen shortest-path contract.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo run --example inspect_jump_point_search_rooms -- corpus-rooms-84x60 loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-rooms-84x60-diagnostics.md`
- `cargo run --example inspect_jump_point_search_rooms -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-warehouse-96x64-diagnostics.md`
- `cargo run --example inspect_jump_point_search_rooms -- corpus-gap-wall-128 loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-gap-wall-128-diagnostics.md`

## Results

The candidate did recover real jump length and slash search work:

- rooms candidate: path cost `472`, visited nodes `46`, mean jump length `20.58`,
  max jump length `59`, stale pops skipped `6`
- warehouse candidate: visited nodes `18`, mean jump length `6.18`
- gap-wall candidate: visited nodes `8`, mean jump length `63.44`

But the rooms path cost regressed from the frozen expected `400` to `472`.
That alone is disqualifying.

## Observations

- The less conservative rule clearly unlocked large segments on the easy
  controls, so the `C026` diagnosis was directionally correct: the conservative
  rule is suppressing jump length.
- The failure mode is correctness, not just weak performance. The rooms case
  produced the wrong shortest path under the frozen contract, so the recovered
  speed is not usable.
- That means the next clean move is not another blind relaxation of the same
  rule. The loop needs one more topology-focused proof cycle that explains why
  rooms cannot safely skip the same cells that warehouse and gap-wall can.

## Decision

- Revert the candidate and keep the `C026` implementation as the code baseline.
- Treat broad forced-turn-oriented stop-rule relaxation as unsafe until a
  narrower correctness-preserving proof exists.
- Point the next cycle at shortest-path topology diagnostics instead of another
  direct stop-rule code change.
