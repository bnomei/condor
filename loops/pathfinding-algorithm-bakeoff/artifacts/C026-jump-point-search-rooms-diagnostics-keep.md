# C026 Jump Point Search Rooms Diagnostics Keep

Captured for `pathfinding-algorithm-bakeoff/C026`.

## Hypothesis

If `JumpPointSearch` is still slow on `corpus-rooms-84x60`, the dominant cause
is not simply "rooms are hard." The more specific question is whether the
current bounded 4-way stop rule destroys actual jump length on branch-heavy
maps and leaves the algorithm behaving like an A*-style search that only skips
true straight corridors.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo run --example inspect_jump_point_search_rooms -- corpus-rooms-84x60 loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-rooms-84x60-diagnostics.md`
- `cargo run --example inspect_jump_point_search_rooms -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-warehouse-96x64-diagnostics.md`
- `cargo run --example inspect_jump_point_search_rooms -- corpus-gap-wall-128 loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-gap-wall-128-diagnostics.md`

## Results

Rooms diagnostics:

- `4000` visited nodes
- `1854` stale pops skipped
- peak frontier `722`
- mean jump length `1.00`
- max jump length `1`
- one-step stop share `100.00%`
- branch-stop share `99.70%`
- walkable branch-cell share `99.40%`

Warehouse control:

- `144` visited nodes
- `0` stale pops skipped
- peak frontier `142`
- mean jump length `1.07`
- max jump length `2`
- one-step stop share `92.97%`
- branch-stop share `99.06%`
- walkable branch-cell share `97.66%`

Gap-wall control:

- `254` visited nodes
- `0` stale pops skipped
- peak frontier `315`
- mean jump length `1.00`
- max jump length `2`
- one-step stop share `99.76%`
- branch-stop share `99.51%`
- walkable branch-cell share `99.94%`

Artifacts:

- `loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-rooms-84x60-diagnostics.md`
- `loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-warehouse-96x64-diagnostics.md`
- `loops/pathfinding-algorithm-bakeoff/artifacts/jump-point-search-corpus-gap-wall-128-diagnostics.md`

## Observations

- The current bounded JPS packet is barely "jumping" on the frozen pack's
  branch-heavy maps. On rooms, warehouse, and gap-wall, nearly every successful
  scan stops after a single step on a branch cell.
- That means the current implementation behaves like an A*-style branch-to-
  branch search with exact path reconstruction, not like a long-segment jumper,
  except on rare pure straight corridors.
- Rooms is still the worst case because once the jump length collapses, the
  heuristic has to search a wide high-branch surface. Warehouse and gap-wall
  stay fast because the heuristic and global geometry still constrain the search
  region even though jump length is also near `1`.
- This lines up with the earlier A* diagnostics lane: rooms remains a
  heuristic-misalignment problem after corridor skipping collapses.

## Decision

- Keep the JPS diagnostics tooling.
- Keep the `C025` portfolio result unchanged.
- Point the next cycle at a stop-rule experiment, not another broad family
  change: test whether a less conservative forced-turn-oriented rule can recover
  real jump length on rooms-heavy maps without breaking the current correctness
  contract.
