# Weighted + Any-Angle Story Lab v0

Corpus **S2**. Leaves toy-only weighted/any-angle fixtures behind for ranking language.

Shared discrimination helper: `tests/support/story_gate.rs`
(`MIN_FRACTION = 0.5`, `MIN_RELATIVE = 0.15`) where ranking is claimed.

## Weighted story pack

- Fixture: `fixtures/story_weighted_lab_pack_v0.toml`
- Pack id: `story-weighted-lab-pack-v0-alpha`
- Loader: `ScenarioPackKind::StoryWeightedLab`
- Capture: `cargo run --example capture_benchmark_report -- story-weighted-lab dijkstra`

| Family | Layout | Queries | Gated thesis |
| --- | --- | ---: | --- |
| `story-weighted-bands` | 48×48 cost bands | 16 | Dijkstra/A* cost identity; cost exceeds hop-distance by ≥15% on ≥50% of samples |
| `story-weighted-traps` | 32×20 expensive strip | 16 | Weighted cost > hop-distance on ≥50% of samples (detour/expensive corridor pressure) |

## Any-angle story lab (same any-angle pack)

- Fixture: `fixtures/any_angle_benchmark_pack_v0.toml` (still includes 10×10 smoke)
- Families: `story-any-angle-open` (16×64²), `story-any-angle-walls` (8×64²)

| Family | Gated thesis |
| --- | --- |
| Open | Anya ≤ hop-count always; Anya ≈ Theta*; Anya ≥15% shorter than hops on ≥50% |
| Walls | Blocked structure; Anya/Theta* found; Anya ≥15% shorter than hops on ≥50% |

Primary algos gated: **Anya, Theta\*** (Lazy Theta\* not claimed on story walls until gated).

## Honesty

Lab-scale Condor packs only. Do not claim literature-scale any-angle percentages from these alone.

Timing artifacts:

```sh
cargo run --example seed_story_lab_reports
cargo run --example seed_any_angle_lab_reports
```

Checked-in reports are **wall-clock Criterion**:

- Any-angle: Anya + Theta\* (scorecard primary Anya)
- Weighted story: Dijkstra (scorecard primary)

```sh
CONDOR_BENCH_PACKS=story-weighted cargo bench --bench baseline -- \
  --sample-size 12 --warm-up-time 0.15 --measurement-time 0.4
cargo run --example capture_benchmark_report -- story-weighted-lab dijkstra
CONDOR_BENCH_PACKS=any-angle cargo bench --bench baseline -- \
  --sample-size 20 --warm-up-time 0.3 --measurement-time 0.8
cargo run --example capture_benchmark_report -- any-angle anya
```

Seed helpers remain for fixture growth only.
