# C028 Jump Point Search Shortest Path Surface Keep

Captured for `pathfinding-algorithm-bakeoff/C028`.

## Hypothesis

If the failed `C027` relaxation broke correctness on rooms, then the cause is
not merely that the current JPS rule stops too early. The stronger possibility
is that the frozen shortest paths themselves run almost entirely through
branch-like cells, so broad branch-skipping is structurally unsafe on this
contract.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo run --example inspect_shortest_path_surface -- corpus-rooms-84x60 loops/pathfinding-algorithm-bakeoff/artifacts/shortest-path-surface-corpus-rooms-84x60.md`
- `cargo run --example inspect_shortest_path_surface -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/shortest-path-surface-corpus-warehouse-96x64.md`
- `cargo run --example inspect_shortest_path_surface -- corpus-gap-wall-128 loops/pathfinding-algorithm-bakeoff/artifacts/shortest-path-surface-corpus-gap-wall-128.md`

## Results

Rooms:

- optimal path cost `400`
- shortest-path surface `3622 / 4698` walkable cells (`77.10%`)
- surface branch-cell share `99.89%`
- surface straight-corridor share `0.00%`
- one concrete BFS shortest path branch-step share `99.25%`
- `JumpPointSearch` visited `4000` nodes

Warehouse control:

- optimal path cost `158`
- shortest-path surface `5304 / 5304` walkable cells (`100.00%`)
- surface branch-cell share `97.66%`
- one concrete BFS shortest path branch-step share `88.68%`
- `JumpPointSearch` visited `144` nodes

Gap-wall control:

- optimal path cost `254`
- shortest-path surface `8192 / 16257` walkable cells (`50.39%`)
- surface branch-cell share `99.94%`
- one concrete BFS shortest path branch-step share `98.43%`
- `JumpPointSearch` visited `254` nodes

Artifacts:

- `loops/pathfinding-algorithm-bakeoff/artifacts/shortest-path-surface-corpus-rooms-84x60.md`
- `loops/pathfinding-algorithm-bakeoff/artifacts/shortest-path-surface-corpus-warehouse-96x64.md`
- `loops/pathfinding-algorithm-bakeoff/artifacts/shortest-path-surface-corpus-gap-wall-128.md`

## Observations

- The rooms shortest-path surface is not corridor-dominated at all. Under the
  frozen 4-way contract, almost every cell on some optimal rooms path is a
  branch cell.
- The same is directionally true on warehouse and gap-wall. The difference is
  not that those maps expose more safe corridor cells to jump through. The
  difference is that their global geometry still constrains the heuristic search
  region, while rooms leaves a much broader optimal branch-heavy surface.
- That makes the `C027` failure easier to explain: a broad rule that skips past
  branch cells is attacking cells that are actually part of the optimal surface,
  not just incidental local clutter.
- The new diagnostics tooling is therefore worth keeping, but broad stop-rule
  relaxation should no longer be treated as the default next move.

## Decision

- Keep the shortest-path surface diagnostics tooling.
- Keep `C025` as the current best portfolio result and keep `C026` as the JPS
  code baseline.
- Retire broad JPS stop-rule relaxation as the immediate next branch.
- Point the next cycle at a post-JPS selection decision: either a much narrower
  theorem-backed JPS rule or a pivot back to other high-leverage packets such as
  harness hardening or residual RSR work.
