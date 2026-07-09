# Weighted + Any-Angle Story Lab v0

Corpus **S2**. Leaves toy-only weighted/any-angle fixtures behind for ranking language.

## Weighted story pack

- Fixture: `fixtures/story_weighted_lab_pack_v0.toml`
- Pack id: `story-weighted-lab-pack-v0-alpha`
- Loader: `ScenarioPackKind::StoryWeightedLab`
- Capture: `cargo run --example capture_benchmark_report -- story-weighted-lab dijkstra`

| Family | Layout | Queries | Thesis |
| --- | --- | ---: | --- |
| `story-weighted-bands` | 48×48 cost bands | 16 | Dijkstra/A* cost-aware; not hop-count |
| `story-weighted-traps` | 32×20 expensive strip | 16 | Cost can exceed manhattan hops |

Gates: Dijkstra and A* path costs match; traps force cost > hops on several queries.

## Any-angle story lab (same any-angle pack)

- Fixture: `fixtures/any_angle_benchmark_pack_v0.toml` (still includes 10×10 smoke)
- Families: `story-any-angle-open` (16×64²), `story-any-angle-walls` (8×64²)

Gate: on open lab, Anya Euclidean cost is often strictly below 4-way A* hop-count.

## Honesty

Lab-scale Condor packs only. Do not claim literature-scale any-angle percentages from these alone.

Timing artifacts:

```sh
cargo run --example seed_story_lab_reports
cargo run --example seed_any_angle_lab_reports
```

Seeded slopes are synthetic; path costs come from live solvers. Scorecard status for any-angle remains **capture-only** until wall-clock Criterion.
