# Weighted Grid (`Dijkstra`) Lane

## Canonical state

- Canonical recommendation remains `Dijkstra` for exact weighted-grid search.
- Contract preserves destination-cell traversal costs, checked accumulation
  behavior, and exact-cost path parity.

## Retained research direction

Retained candidate sequence from SOL migration:

1. index-native adaptive integer Dijkstra core
2. bidirectional radix Dijkstra
3. reverse distance field for fixed-goal repeated queries
4. exact separator/portal prepared hierarchy

## Retained failed-attempt records

- **Assuming one queue policy fits all weighted workloads**: retained as rejected
  simplification; lane evidence shows different scenario families can favor
  different frontier tradeoffs.

## Evidence references

- `fixtures/weighted_benchmark_scenario_pack_v0.toml`
- weighted benchmark reports under `artifacts/benchmark-reports/`
