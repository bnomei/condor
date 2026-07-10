# Story Grid Lab Pack v0

Corpus **S1** multi-query lab pack for candid grid algorithm stories.

## Pack

- Fixture: `fixtures/story_grid_lab_pack_v0.toml`
- Pack id: `story-grid-lab-pack-v0-alpha`
- Loader: `ScenarioPackKind::StoryGridLab` / `load_story_grid_lab_pack()`
- Capture: `cargo run --example capture_benchmark_report -- story-grid-lab astar`

## Families

| Family | Queries | Layout | Primary comparison (candid, gated) |
| --- | ---: | --- | --- |
| `story-open-field` | 24 | empty 96×96 | **A\* expands less than BFS** (≥50%/≥15%) |
| `story-rooms-doors` | 24 | rooms 84×60 | RSR cost identity + **RSR expands less than A\*** |
| `story-warehouse` | 24 | aisles 96×64 | Structure + **A\* expands less than BFS** |
| `story-comb-traps` | 16 | comb 80×48 | Median A\* visits > open-field + A\* vs BFS |
| `story-choke` | 16 | gap wall 96×96 | Majority cross-gap + A\* vs BFS |
| `story-maze` | 16 | tight-door rooms 96×64 | Longer paths than open-field; cost ≫ manhattan |

Total **152** scenarios: **120** lab + **32** stress-nightly (`story-open-field-stress` on `open-field-128`).
Queries share `map_id` + generator params; rows vary start/goal and `difficulty_bucket`.

See also `docs/story-when-which-grid-algo-v0.md`.

## CI

`ci_policy = lab` for the six lab families — included in default tests
(`tests/story_grid_lab_pack_v0.rs`).

Stress open-field (`ci_policy = stress-nightly`):

```sh
CONDOR_STORY_STRESS=1 cargo test --test story_grid_lab_pack_v0 -- --ignored
```

Both the env var **and** `--ignored` are required. Default Criterion baseline also
skips `story-open-field-stress` unless `CONDOR_STORY_STRESS=1`.

## Honesty

Condor lab story pack only. Not Moving AI parity. Expansion gates use `visited_nodes`.

Checked-in A\* story-grid report is **wall-clock Criterion** (128 scenarios including stress). Recapture:

```sh
CONDOR_STORY_STRESS=1 CONDOR_BENCH_PACKS=story-grid cargo bench --bench baseline -- \
  --sample-size 12 --warm-up-time 0.15 --measurement-time 0.4
cargo run --example capture_benchmark_report -- story-grid-lab astar
```

`seed_story_lab_reports` is recovery-only if Criterion is unavailable.
