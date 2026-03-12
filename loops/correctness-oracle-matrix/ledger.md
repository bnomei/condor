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

## Best known result
- `C003`: the weighted lane now has manifest-backed exact-cost plus valid-path correctness coverage across the frozen six-scenario weighted pack while preserving toy no-path coverage

## Active hypothesis
- With weighted semantics now real and the first weighted correctness packet landed, the next leverage is deciding whether uniform benchmark-scale smoke fixtures need the same treatment or whether correctness can stay stable until a new problem model or fixture schema is introduced.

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
- Choose whether to map the same manifest-aware smoke-fixture idea onto selected uniform benchmark scenarios or leave the correctness lane stable until a later fixture-schema or problem-model packet is ready.

## Spec candidates
- `weighted-correctness-fixture-pack-v0`
  - Status: implemented
  - Location: `specs/weighted-correctness-fixture-pack-v0/`
  - Reason: weighted semantics are now part of the public contract, so the repo can extend weighted correctness beyond tiny toy fixtures without inventing a broader manifest schema first
