# Flow Field Foundation v0

Same-goal **integration + direction field** for many independent agents on a
static uniform-cost grid. This is **not** MAPF: agents do not resolve collisions
with each other.

## Surface

- `FlowFieldBuilder::preprocess(grid, goal) -> PreparedFlowField`
- `PreparedFlowField::direction_at`, `integration_at`, `sample_path` (greedy)

Build is a reverse BFS from the goal (unit cost). Each walkable cell stores the
cardinal step toward a strictly lower integration value.

## Honesty

- Under uniform 4-way unit cost, greedy `sample_path` length equals distance-to-goal
  (matches A\*). Weighted grids are rejected at preprocess.
- Amortization compares **one build + N samples** to **N online A\***.
- N=1 is anti-thesis; N=10 often still loses; warehouse/rooms at N=32 may win.
  Capture records path-cost match and timings without automatic acceleration claims.

## Corpus and capture

See `docs/abc-corpus-v0.md`.

```sh
cargo run --example capture_flow_field_report
```

Artifact: `artifacts/benchmark-reports/flow-field-story-v0.json`.
