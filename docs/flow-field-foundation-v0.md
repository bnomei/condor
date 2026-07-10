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

- Greedy `sample_path` length matches A\* on open fields without obstacles that
  force ties; it is **not** a general optimality claim.
- Amortization evidence compares **one build + N samples** to **N online A\***
  queries with the same starts and goal.
- N=1 is an **anti-thesis** row (do not claim speedups for a single agent).

## Corpus and capture

See `docs/abc-corpus-v0.md`.

```sh
cargo run --example capture_flow_field_report
```

Artifact: `artifacts/benchmark-reports/flow-field-story-v0.json`.
