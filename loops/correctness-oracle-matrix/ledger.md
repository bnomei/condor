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

## Best known result
- `C001`: three oracle levels, five starter fixture classes, and explicit tie/no-path policy

## Active hypothesis
- With the `v0` correctness taxonomy frozen and the starter correctness fixture pack implemented, the next leverage comes from shared path-validation helpers or manifest-aware correctness expansion instead of widening correctness policy further.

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
- Choose whether `C002` should emit `path-validation-helpers-v0` or stay exploratory long enough to map fixture classes directly onto manifest fields.

## Spec candidates
- `path-validation-helpers-v0`: shared helpers for valid-path, exact-cost, and no-path assertions
