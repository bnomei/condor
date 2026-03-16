# Loop Ledger -- correctness-oracle-matrix

Meta:
- Loop: correctness-oracle-matrix -- correctness and oracle matrix
- Kind: explore
- Status: parked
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
- `C009` rechecks the post-`FieldDStar` and post-pragmatic-navmesh baseline and keeps the lane parked in `loops/correctness-oracle-matrix/artifacts/C010-interpolated-pragmatic-navmesh-gap-recheck-keep.md` because the newer interpolated and navmesh descendants still fit the already-documented multi-model oracle policy

## Best known result
- `C009`: the newer interpolated replanning and pragmatic or exact navmesh descendants still do not expose a new shared oracle class or repeated executable witness-helper gap, so the correctness lane remains parked on the existing multi-model baseline

## Active hypothesis
- With interpolated replanning semantics already explicit and newer navmesh descendants still preserving existing portal-validity and path-quality rules, the correctness lane should remain parked until a genuinely new problem model, fixture schema, or repeated executable helper gap becomes real.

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
- Parked. Reopen only if a new problem model, fixture schema, or repeated executable witness-helper gap becomes real beyond the current interpolated and navmesh oracle policy.

## Spec candidates
- `uniform-benchmark-correctness-fixture-pack-v0`
  - Status: implemented
  - Location: `specs/uniform-benchmark-correctness-fixture-pack-v0/`
  - Reason: the weighted lane already proved the value of manifest-backed smoke correctness, and the frozen uniform pack plus canonical uniform report artifacts made the equivalent uniform packet the next evaluator-quality gap to close
- `weighted-correctness-fixture-pack-v0`
  - Status: implemented
  - Location: `specs/weighted-correctness-fixture-pack-v0/`
  - Reason: weighted semantics are now part of the public contract, so the repo can extend weighted correctness beyond tiny toy fixtures without inventing a broader manifest schema first
