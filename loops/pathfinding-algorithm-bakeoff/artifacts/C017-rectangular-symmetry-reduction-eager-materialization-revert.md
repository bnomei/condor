# C017 Rectangular Symmetry Reduction Eager Materialization Revert

Captured for `pathfinding-algorithm-bakeoff/C017`.

## Hypothesis

If `RectangularSymmetryReduction` materializes the full reduced-room adjacency
once per query, then it should beat the remaining expansion-time geometry work
and improve on the kept `C016` hot-path baseline.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`

## Results

| Scenario | C016 kept RSR (us) | Eager materialization candidate (us) | Delta (us) | Result |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `288.42` | `672.87` | `+384.45` | `regressed` |
| `corpus-rooms-84x60` | `224.95` | `1077.90` | `+852.95` | `regressed` |
| `corpus-warehouse-96x64` | `605.17` | `2975.70` | `+2370.53` | `regressed` |
| `corpus-gap-wall-128` | `261.77` | `2703.30` | `+2441.53` | `regressed` |
| `stress-comb-80x48` | `27.12` | `1392.80` | `+1365.68` | `regressed` |

## Observations

- The eager full-graph materialization candidate regressed on every scenario in
  the frozen pack.
- The worst failures are the cases where the kept `C016` state was strongest:
  chokepoint and comb both overpay massively when untouched room structure is
  precomputed eagerly.
- This is strong evidence that "materialize everything up front" is the wrong
  shape for the current contract.
- The next viable direction is selective or lazy room-level reuse, not a
  wholesale reduced-graph prebuild.

## Decision

- Revert the eager materialization candidate.
- Keep the `C016` hot-path baseline as the current RSR state.
- Narrow `rectangular-symmetry-reduction-materialization-v0` so the next
  implementation attempt avoids eager full-graph precompute.
