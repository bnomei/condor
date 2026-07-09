# Story Grid Lab Pack v0

Corpus **S1** multi-query lab pack for candid grid algorithm stories.

## Pack

- Fixture: `fixtures/story_grid_lab_pack_v0.toml`
- Pack id: `story-grid-lab-pack-v0-alpha`
- Loader: `ScenarioPackKind::StoryGridLab` / `load_story_grid_lab_pack()`
- Capture: `cargo run --example capture_benchmark_report -- story-grid-lab astar`

## Families (24 queries each)

| Family | Layout | Primary comparison (candid) |
| --- | --- | --- |
| `story-open-field` | empty 96×96 | **A\* expands less than BFS** (JPS 4-way did not pass ≥15% vs A\* gate) |
| `story-rooms-doors` | rooms 84×60 | A\* cost identity with RSR; structure pressure |
| `story-warehouse` | aisles 96×64 | Long corridor expansion baseline |

Queries share `map_id` + generator params; rows vary start/goal and `difficulty_bucket`.

## CI

`ci_policy = lab` — included in default tests (`tests/story_grid_lab_pack_v0.rs`).

## Honesty

Condor lab story pack only. Not Moving AI parity. Wall-clock Criterion capture is optional; expansion gates use `visited_nodes`.
