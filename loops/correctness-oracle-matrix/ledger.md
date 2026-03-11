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

## Best known result
- `C002`: shared integration-test helpers now centralize valid-path, exact-cost, and no-path assertions without weakening the starter fixture pack

## Active hypothesis
- With the `v0` taxonomy frozen and shared helper support now landed, the next leverage is manifest-aware correctness expansion or a weighted-fixture packet once weighted semantics become real.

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
- Choose whether `C003` should map correctness fixture classes onto manifest-aware smoke fixtures now or wait until weighted semantics justify a broader correctness packet.

## Spec candidates
- (none)
