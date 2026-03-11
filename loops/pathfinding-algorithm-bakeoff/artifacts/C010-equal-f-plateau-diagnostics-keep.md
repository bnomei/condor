# C010 Equal-f Plateau Diagnostics Keep

Captured for `pathfinding-algorithm-bakeoff/C010`.

## Hypothesis

If the remaining rooms regression is driven mainly by equal-`f` plateau breadth,
then rooms should show much broader same-`f` expansion behavior than a winning
structured control before the next A* policy change.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo run --example inspect_astar_rooms -- corpus-rooms-84x60 loops/pathfinding-algorithm-bakeoff/artifacts/C010-astar-corpus-rooms-84x60-diagnostics.md`
- `cargo run --example inspect_astar_rooms -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/C010-astar-corpus-warehouse-96x64-diagnostics.md`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | Distinct popped `f` levels | Longest same-`f` pop run | Goal-cost plateau pops | Goal-cost plateau share |
| --- | ---: | ---: | ---: | ---: |
| `corpus-rooms-84x60` | `130` | `822` | `64` | `1.60%` |
| `corpus-warehouse-96x64` | `1` | `159` | `159` | `100.00%` |

## Observations

- Rooms does have broader equal-`f` behavior than the warehouse control: its
  longest same-`f` run is `822` pops and the search walks across `130` distinct
  popped `f` levels.
- Equal-`f` plateaus alone do not explain the regression. The warehouse control
  is entirely one goal-cost plateau and still stays extremely fast because its
  total breadth is tiny (`159` visited nodes) and the heuristic stays aligned
  with the aisle layout.
- Rooms combines two pathologies:
  - duplicate-frontier churn from `C008`
  - wide same-`f` bands spread across many `f` levels rather than one clean
    optimal plateau

## Decision

- Keep the extra plateau diagnostics.
- Do not spend the next cycle on frontier storage or on "equal-`f` exists"
  as a standalone explanation.
- Run `C011` by instrumenting heuristic slack bands on rooms and the warehouse
  control so the next A* change targets heuristic misalignment rather than raw
  plateau presence.
