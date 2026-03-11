# C022 Rectangular Symmetry Reduction Touched Room Materialization Revert

Captured for `pathfinding-algorithm-bakeoff/C022`.

## Hypothesis

If the remaining `RectangularSymmetryReduction` overhead is still dominated by
repeated room-local macro-target recovery, then a query-local materialized view
with lazy touched-room side caches plus inserted-endpoint adapters should
improve the isolated RSR wave without retrying eager whole-graph
materialization.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`

## Results

Candidate isolated RSR wave:

| Scenario | C018 kept RSR (us) | Touched-room materialization candidate (us) | Delta (us) | Result |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `323.58` | `633.48` | `+309.90` | `regressed` |
| `corpus-rooms-84x60` | `214.19` | `427.09` | `+212.90` | `regressed` |
| `corpus-warehouse-96x64` | `577.80` | `1196.40` | `+618.60` | `regressed` |
| `corpus-gap-wall-128` | `263.42` | `556.12` | `+292.70` | `regressed` |
| `stress-comb-80x48` | `27.66` | `39.29` | `+11.63` | `regressed` |

Post-revert isolated confirmation run:

| Scenario | Restored RSR (us) |
| --- | ---: |
| `corpus-density-96` | `267.46` |
| `corpus-rooms-84x60` | `213.06` |
| `corpus-warehouse-96x64` | `602.38` |
| `corpus-gap-wall-128` | `267.23` |
| `stress-comb-80x48` | `27.40` |

## Observations

- Lazy touched-room side caches were still too expensive. The candidate
  regressed every isolated RSR slice.
- This is stronger evidence against broad room-local materialization than the
  earlier emitter-only reversions because the candidate included a real
  query-local structure and still lost everywhere.
- The restore confirms the repo returned to the kept `C018` family before the
  next narrower packet started.

## Decision

- Revert the touched-room materialization candidate.
- Keep the repo on the restored `C018` baseline.
- Narrow the next packet to query-local inserted-endpoint adapters only.
