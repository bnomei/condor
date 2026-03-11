# C011 Heuristic Slack Bands Keep

Captured for `pathfinding-algorithm-bakeoff/C011`.

## Hypothesis

If the remaining rooms regression is mainly heuristic misalignment rather than
frontier mechanics, then rooms should show materially larger gaps between the
Manhattan heuristic and the true remaining distance to goal than a winning
structured control.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo run --example inspect_astar_rooms -- corpus-rooms-84x60 loops/pathfinding-algorithm-bakeoff/artifacts/C011-astar-corpus-rooms-84x60-diagnostics.md`
- `cargo run --example inspect_astar_rooms -- corpus-warehouse-96x64 loops/pathfinding-algorithm-bakeoff/artifacts/C011-astar-corpus-warehouse-96x64-diagnostics.md`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

| Scenario | Mean slack | Max slack | Slack `0` | Slack `1..=4` | Slack `5..=16` | Slack `17+` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `corpus-rooms-84x60` | `154.66` | `274` | `64` | `22` | `66` | `3848` |
| `corpus-warehouse-96x64` | `0.00` | `0` | `159` | `0` | `0` | `0` |

## Observations

- The warehouse control is exact-heuristic all the way through: every popped
  node has slack `0`.
- Rooms is overwhelmingly high-slack: `96.20%` of visited nodes land in the
  `17+` band, with a mean slack of `154.66` and a max slack of `274`.
- This isolates the remaining rooms loss more clearly than `C010` did:
  the problem is not just plateau shape, but that Manhattan distance is badly
  misaligned with the partitioned room layout.

## Decision

- Keep the heuristic-slack diagnostics.
- Stop spending cycles on frontier containers or raw plateau counters as the
  main explanation.
- Emit `bidirectional-bfs-v0` as the next bounded packet, because the current
  frozen benchmark pack now shows one slice where heuristic search is likely
  the wrong family rather than merely the wrong tie-break.
