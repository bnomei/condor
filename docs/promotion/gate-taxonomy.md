# Gate Taxonomy

Use stable gate IDs in lane docs and machine status files.

## Gate classes

- `correctness/*`: exactness, legality, invalid/no-path behavior
- `contract/*`: API/semantic compatibility with current public contract
- `performance/*`: measured runtime distributions
- `resource/*`: retained memory, workspace, preprocessing budget
- `determinism/*`: repeatability under fixed inputs/seeds

## Naming

- Format: `{class}/{short-name}`
- Example: `correctness/exact-cost-parity`
- Keep thresholds in lane files, not in global taxonomy.
