# Loop Ledger -- benchmark-harness-foundation

Meta:
- Loop: benchmark-harness-foundation -- benchmark harness foundation
- Kind: explore
- Status: parked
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
- `C010` rechecks the live reporting baseline and keeps the lane parked in `loops/benchmark-harness-foundation/artifacts/C010-reporting-bottleneck-reopen-check-keep.md` because no new reporting or capture bottleneck is documented beyond the already-landed pairwise, portfolio, and candidate-wave surfaces

## Best known result
- `C010`: the harness still has no new implementation-ready gap because the live repo does not document a reporting or capture question beyond the already-landed pairwise, portfolio, and candidate-wave surfaces

## Active hypothesis
- With the smoke-run exact-match fix already landed, the harness should remain parked until a later reporting consumer or candidate wave exposes one concrete bottleneck that current pairwise, portfolio, and candidate-wave surfaces cannot express cleanly.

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
- Parked. Reopen only if candidate-wave use reveals another real reporting bottleneck, a new pack kind requires a different comparison surface, or a later reporting consumer needs data the current capture/report flow cannot represent.

## Spec candidates
- `benchmark-portfolio-summary-v0`
  - Status: implemented
  - Location: `specs/benchmark-portfolio-summary-v0/`
  - Reason: the harness already had three canonical uniform reports on one frozen pack, so a durable portfolio summary artifact was the cleanest way to answer family-winner questions without changing the report schema
- `benchmark-candidate-wave-reporting-v0`
  - Status: implemented
  - Location: `specs/benchmark-candidate-wave-reporting-v0/`
  - Reason: the harness already preserved same-algorithm candidate reports from weighted tuning waves, so a narrow incumbent-versus-candidate reporting surface was the next reusable gap after pairwise and portfolio summaries landed
