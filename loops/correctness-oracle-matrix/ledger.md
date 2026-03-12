# Loop Ledger -- correctness-oracle-matrix

Meta:
- Loop: correctness-oracle-matrix -- correctness and oracle matrix
- Kind: explore
- Status: ready
- Mutable surfaces:
  - `docs/`
  - `loops/correctness-oracle-matrix/`
  - `tests/`
  - `fixtures/`
- Resource locks:
  - none

## Current baseline
- `C001` defined the `v0` correctness taxonomy in `docs/correctness-oracle-v0.md`
- `C002` kept reusable path-validation helpers and closed `path-validation-helpers-v0` through `loops/correctness-oracle-matrix/artifacts/C002-path-validation-helpers-keep.md`
- `C003` keeps and closes `weighted-correctness-fixture-pack-v0` through `loops/correctness-oracle-matrix/artifacts/C003-weighted-correctness-fixture-selection-keep.md`
- `C004` keeps and closes `uniform-benchmark-correctness-fixture-pack-v0` through `loops/correctness-oracle-matrix/artifacts/C004-uniform-benchmark-correctness-selection-keep.md`

## Best known result
- `C004`: the repo now has manifest-backed benchmark smoke correctness on both frozen packs while preserving the toy no-path surfaces for uniform and weighted semantics

## Active hypothesis
- With both frozen packs now covered by manifest-backed smoke correctness, the next leverage is no longer benchmark-pack smoke coverage. The correctness lane can stay stable until a new problem model, fixture schema, or deeper oracle surface becomes real.

## In Flight
- none
  - Owner: unassigned
  - Target: none
  - Validation:
    - `cargo test`
  - Started_at: pending

## Blocked
- (none)

## Next cycle
- Stay idle until a new problem model, fixture schema, or deeper oracle surface makes another correctness packet meaningfully higher-leverage than the current stable baseline.

## Spec candidates
- `uniform-benchmark-correctness-fixture-pack-v0`
  - Status: implemented
  - Location: `specs/uniform-benchmark-correctness-fixture-pack-v0/`
  - Reason: the weighted lane already proved the value of manifest-backed smoke correctness, and the frozen uniform pack plus canonical uniform report artifacts made the equivalent uniform packet the next evaluator-quality gap to close
- `weighted-correctness-fixture-pack-v0`
  - Status: implemented
  - Location: `specs/weighted-correctness-fixture-pack-v0/`
  - Reason: weighted semantics are now part of the public contract, so the repo can extend weighted correctness beyond tiny toy fixtures without inventing a broader manifest schema first
