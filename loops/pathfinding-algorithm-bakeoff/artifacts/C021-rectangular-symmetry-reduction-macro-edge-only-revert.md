# C021 Rectangular Symmetry Reduction Macro Edge Only Revert

Captured for `pathfinding-algorithm-bakeoff/C021`.

## Hypothesis

If the `C020` regression came from widening the rewrite beyond the true hot
path, then limiting direct index-and-cost emission to room macro edges only
should keep the density and rooms wins while avoiding the connection-point and
special-back-edge regressions.

## Validation

- `cargo fmt --all`
- `cargo test`
- `cargo check --benches`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline 'rectangular-symmetry-reduction/'`

## Results

| Scenario | C018 kept RSR (us) | Macro-edge-only candidate (us) | Delta (us) | Result |
| --- | ---: | ---: | ---: | --- |
| `corpus-density-96` | `323.58` | `294.37` | `-29.21` | `improved` |
| `corpus-rooms-84x60` | `214.19` | `190.50` | `-23.69` | `improved` |
| `corpus-warehouse-96x64` | `577.80` | `1122.90` | `+545.10` | `regressed` |
| `corpus-gap-wall-128` | `263.42` | `473.18` | `+209.76` | `regressed` |
| `stress-comb-80x48` | `27.66` | `42.22` | `+14.56` | `regressed` |

Post-revert confirmation run on the restored code path:

| Scenario | Restored RSR (us) |
| --- | ---: |
| `corpus-density-96` | `514.91` |
| `corpus-rooms-84x60` | `217.67` |
| `corpus-warehouse-96x64` | `882.83` |
| `corpus-gap-wall-128` | `286.65` |
| `stress-comb-80x48` | `30.25` |

## Observations

- The macro-edge-only cut improved density and rooms, but it regressed
  warehouse, gap-wall, and comb too heavily to keep.
- `C020` and `C021` together are evidence that emitter-level direct-index
  rewrites are not the remaining leverage by themselves.
- The post-revert confirmation run was noisier than the earlier captured `C018`
  medians, so the durable keep/revert reference remains the `C018` artifact and
  the recorded four-algorithm capture wave, not this single local restore run.
- The next clean move is a different packet shape inside
  `rectangular-symmetry-reduction-materialization-v0`: query-local touched-room
  reuse or inserted-endpoint adapter reuse, not another edge-emission-only
  micro-optimization.

## Decision

- Revert the macro-edge-only candidate.
- Keep the repo on the `C018` code path.
- Redirect the open materialization packet away from emitter-only rewrites and
  toward query-local structure reuse.
