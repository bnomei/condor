# Evidence Schema (v0)

Each candidate decision should reference evidence with:

- revision and dirty-state provenance
- target lane + candidate ID
- corpus/fixture identifiers
- correctness summary (mismatch count, invalid path count)
- timing summary (cold/warm/preprocess as applicable)
- resource summary (retained bytes/scratch where applicable)
- gate outcomes (pass/fail per gate)

## Required behavior

1. Baseline and candidate runs compared in the same evidence wave.
2. Missing timing is allowed only for correctness-only gates.
3. Lane docs must link evidence artifacts or state why unavailable.
