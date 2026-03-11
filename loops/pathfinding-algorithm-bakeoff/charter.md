# Charter -- pathfinding-algorithm-bakeoff

Meta:
- Loop: pathfinding-algorithm-bakeoff -- pathfinding algorithm bake-off
- Kind: explore
- Status: ready
- Depends on: `map-corpus-excavation`, `correctness-oracle-matrix`, `benchmark-harness-foundation`
- Mutable surfaces:
  - `Cargo.toml`
  - `README.md`
  - `benches/`
  - `src/`
  - `docs/`
  - `loops/pathfinding-algorithm-bakeoff/`
- Fixed surfaces:
  - external services
  - repository history
- Resource locks:
  - none

## Objective
- Compare candidate algorithms and search-state variants on a stable scenario pack without mixing corpus discovery, correctness policy, and benchmark-evaluator design into the same loop.

## Success metric
- Primary metric: median runtime on fixed benchmark maps
- Secondary metrics:
  - visited nodes
  - path cost correctness
  - benchmark reproducibility

## Baseline
- Source: `Bfs` against the first frozen `v0` benchmark scenario pack
- Value: pending first measurement cycle
- Comparison rule: keep only changes that preserve correctness and improve a fixed metric or produce a clearer comparison harness

## Evaluator
- Command(s):
  - `cargo test`
  - `cargo check --benches`
  - `cargo bench --bench baseline`
- Expected artifacts:
  - passing unit tests
  - compiling benchmark target
  - reproducible benchmark output captured in loop artifacts when a cycle is run
- Time budget: one bounded algorithm or harness change per cycle

## Keep / Revert Rule
- Keep if:
  - correctness stays intact and the change improves benchmark signal, performance, or comparison quality
- Revert if:
  - correctness regresses
  - benchmark variance or harness quality gets worse without compensating value

## Promotion Gate
- Emit a spec once a candidate algorithm or search-state/storage change becomes bounded enough to implement as a discrete feature.

## Stop Conditions
- benchmark results are too noisy to compare fairly
- the benchmark or correctness lanes have not yet frozen a usable `v0` pack
- algorithm work requires a new public API contract not yet agreed
- fixture generation or tooling becomes the dominant task

## Emit spec if
- weighted terrain support becomes necessary
- A* heuristics or alternate storage layouts need a clear implementation packet
- CLI, TUI, or visualization work is requested
