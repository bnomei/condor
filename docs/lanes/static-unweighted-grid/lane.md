# Static Unweighted Grid (`AStar`) Lane

## Canonical state

- Canonical recommendation remains `AStar` for static unweighted grid queries.
- Contract remains four-way movement, exact shortest path (or `NoPath`), and
  deterministic behavior where fixtures require it.

## Retained research direction

From the retired SOL plan, the ranked future variants remain:

1. bounded A* with broad-frontier escape
2. monotone-bucket A* for uniform-cost workloads
3. bit-parallel bidirectional wavefront

These remain candidate ideas, not current canonical behavior.

## Retained failed-attempt records

- **General indexed decrease-key frontier as default**: reduced stale pops in
  rooms-like scenarios but regressed multiple fast-lane scenarios; retained as a
  non-default result.
- **Relaxed cardinal JPS branch skipping**: produced invalid cost behavior in
  prior experiment (`472` vs expected `400` on cited scenario), so this branch is
  retained as failed and not retried without a new correctness proof strategy.

## Evidence references

- Existing benchmark/capture assets under `artifacts/benchmark-reports/`
- Scenario packs in `fixtures/` used by static/uniform benchmark suites
