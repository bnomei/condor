# C019 Rectangular Symmetry Reduction Row-Run Cache Revert

Captured for `pathfinding-algorithm-bakeoff/C019`.

## Hypothesis

If a large share of the remaining `RectangularSymmetryReduction` overhead comes
from repeated walkable-width scans during room decomposition, then precomputing
row-local walkable run lengths and reusing them inside `best_room_from` should
improve density and warehouse without disturbing the kept `C018` specialist
wins.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`

## Results

Candidate isolated RSR wave before revert:

| Scenario | C018 kept RSR (us) | Row-run cache candidate (us) | Delta (us) | Result |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `323.58` | `1022.00` | `+698.42` | `regressed` |
| `corpus-rooms-84x60` | `214.19` | `398.35` | `+184.16` | `regressed` |
| `corpus-warehouse-96x64` | `577.80` | `1034.10` | `+456.30` | `regressed` |
| `corpus-gap-wall-128` | `263.42` | `292.87` | `+29.45` | `regressed` |
| `stress-comb-80x48` | `27.66` | `38.79` | `+11.13` | `regressed` |

Restored isolated RSR wave after revert:

| Scenario | Restored RSR (us) |
| --- | ---: |
| `corpus-density-96` | `257.64` |
| `corpus-rooms-84x60` | `233.96` |
| `corpus-warehouse-96x64` | `576.48` |
| `corpus-gap-wall-128` | `251.39` |
| `stress-comb-80x48` | `25.98` |

## Observations

- The row-run cache candidate regressed every isolated RSR slice.
- The failure shape suggests the extra preprocessing and memory traffic
  overpaid for the current decomposition flow instead of shrinking it.
- The restore confirms the repo is back on the kept `C018` family of numbers,
  not left on the failed candidate.
- This is evidence against broad decomposition-side precompute as the next
  optimization move.

## Decision

- Revert the row-run cache candidate.
- Keep the repo on the `C018` baseline.
- Continue to narrow the next packet toward lazy or room-local reuse in the
  search path, not broader upfront decomposition precompute.
