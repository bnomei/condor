# Loop Ledger -- benchmark-harness-foundation

Meta:
- Loop: benchmark-harness-foundation -- benchmark harness foundation
- Kind: explore
- Status: ready
- Mutable surfaces:
  - `Cargo.toml`
  - `benches/`
  - `docs/`
  - `loops/benchmark-harness-foundation/`
  - `scripts/`
- Resource locks:
  - none

## Current baseline
- `C001` defined the `v0` benchmark policy in `docs/benchmark-harness-v0.md`
- `benchmark-report-schema-v0` now materializes the canonical BFS report at `artifacts/benchmark-reports/bfs-scenario-pack-v0-alpha.json`
- `algorithm-comparison-benchmark-v0` now materializes the paired BFS/A* reports on the same frozen `v0` pack
- `C004` keeps and closes `benchmark-portfolio-summary-v0` through `loops/benchmark-harness-foundation/artifacts/C004-benchmark-portfolio-summary-keep.md`
- `C005` keeps the canonical weighted portfolio summary artifact through `loops/benchmark-harness-foundation/artifacts/C005-weighted-portfolio-summary-keep.md`
- `C006` keeps and closes `benchmark-candidate-wave-reporting-v0` through `loops/benchmark-harness-foundation/artifacts/C006-benchmark-candidate-wave-reporting-keep.md`

## Best known result
- `C006`: the harness now has canonical pairwise, portfolio, and same-algorithm candidate-wave reporting surfaces without changing the benchmark-report schema

## Active hypothesis
- With candidate-wave reporting now canonical, the harness can stay idle until a later tuning wave proves that another reporting or capture bottleneck is real.

## In Flight
- none
  - Owner: unassigned
  - Target: none
  - Validation:
    - `cargo check --benches`
  - Started_at: pending

## Blocked
- (none)

## Next cycle
- Stay idle until candidate-wave use reveals another real reporting bottleneck or a later portfolio generalization is actually needed.

## Spec candidates
- `benchmark-portfolio-summary-v0`
  - Status: implemented
  - Location: `specs/benchmark-portfolio-summary-v0/`
  - Reason: the harness already had three canonical uniform reports on one frozen pack, so a durable portfolio summary artifact was the cleanest way to answer family-winner questions without changing the report schema
- `benchmark-candidate-wave-reporting-v0`
  - Status: implemented
  - Location: `specs/benchmark-candidate-wave-reporting-v0/`
  - Reason: the harness already preserved same-algorithm candidate reports from weighted tuning waves, so a narrow incumbent-versus-candidate reporting surface was the next reusable gap after pairwise and portfolio summaries landed
