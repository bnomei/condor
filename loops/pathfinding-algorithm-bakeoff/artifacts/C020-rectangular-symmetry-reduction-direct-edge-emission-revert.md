# C020 Rectangular Symmetry Reduction Direct Edge Emission Revert

Captured for `pathfinding-algorithm-bakeoff/C020`.

## Hypothesis

If a meaningful share of the remaining
`RectangularSymmetryReduction` overhead comes from repeated `Point` creation and
`grid.index_of` lookups during room-edge emission, then switching connection
points, macro targets, and special back-edges to direct index-and-cost emission
should improve the isolated RSR wave without changing decomposition or the
public API.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`

## Results

| Scenario | C018 kept RSR (us) | Direct edge-emission candidate (us) | Delta (us) | Result |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `323.58` | `441.87` | `+118.29` | `regressed` |
| `corpus-rooms-84x60` | `214.19` | `369.09` | `+154.90` | `regressed` |
| `corpus-warehouse-96x64` | `577.80` | `537.12` | `-40.68` | `improved` |
| `corpus-gap-wall-128` | `263.42` | `214.03` | `-49.39` | `improved` |
| `stress-comb-80x48` | `27.66` | `27.46` | `-0.20` | `improved` |

## Observations

- The candidate improved `3/5` isolated slices, but it regressed the rooms
  slice sharply.
- The rooms regression is disqualifying for the current RSR role because rooms
  is still the specialist slice where the kept `C018` baseline has to stay
  competitive.
- Broadening the rewrite to include inserted-endpoint connection points and
  special back-edges did not produce a clear keep, even though some other
  slices improved.
- This narrowed the next cycle to a stricter hot-path cut instead of keeping
  the wider direct-index emission variant.

## Decision

- Revert the direct edge-emission candidate.
- Keep the repo on the `C018` code path.
- Try a narrower macro-edge-only emission experiment before changing the open
  materialization packet.
