# C001: Incremental Stencil Repair

## Hypothesis

Maintaining incremental interpolation labels and repair frontier across updates
can substantially reduce recomputation while preserving declared stencil
contract semantics.

## Promotion obligations

- parity with cold solver for the same declared recurrence contract
- preserved partial/fallback/no-path distinctions
- reproducible update-locality improvement evidence
