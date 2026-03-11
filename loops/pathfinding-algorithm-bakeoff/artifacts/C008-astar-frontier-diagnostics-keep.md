# C008 A* Frontier Diagnostics Keep

Captured for `pathfinding-algorithm-bakeoff/C008`.

## Hypothesis

Measuring A* frontier churn directly on the rooms regression would reveal
whether stale pops and frontier growth are material enough to justify a
frontier-structure experiment before another heuristic or tie-break change.

## Validation

- `cargo test`
- `cargo check --benches`
- `cargo run --example inspect_astar_rooms -- corpus-rooms-84x60`
- `cargo run --example inspect_astar_rooms -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/C008-astar-corpus-warehouse-96x64-diagnostics.md`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | A* visited | BFS visited | Stale pops skipped | Peak frontier len | Peak frontier share |
| --- | ---: | ---: | ---: | ---: | ---: |
| `corpus-rooms-84x60` | `4000` | `4698` | `1854` | `722` | `15.37%` |
| `corpus-warehouse-96x64` | `159` | `5304` | `0` | `142` | `2.68%` |

## Observations

- The rooms case has real duplicate-entry churn: `31.67%` of frontier pops are stale and the live frontier peaks at `722` entries.
- The warehouse control does not have that shape at all: stale pops stay at `0` even though the scenario is also structured and uses the same heuristic and neighbor-order policy.
- Rooms is still not explained by frontier churn alone. Even before another experiment, the diagnostics show that A* is already visiting `698` fewer nodes than BFS there, so the remaining loss is a mix of duplicate-heap churn and heuristic misalignment with the room partition layout.

## Decision

- Keep the diagnostics tooling and the `inspect_astar_rooms` example.
- Use the rooms trace to justify one bounded frontier-structure experiment next.
- Run `C009` by replacing duplicate frontier inserts with a decrease-key style candidate and measuring whether removing stale pops is enough to recover the rooms loss without sacrificing the existing A* wins.
