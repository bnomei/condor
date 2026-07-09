# Story Grid Lab Pack v0

Corpus **S1** multi-query lab pack for candid grid algorithm stories.

## Pack

- Fixture: `fixtures/story_grid_lab_pack_v0.toml`
- Pack id: `story-grid-lab-pack-v0-alpha`
- Loader: `ScenarioPackKind::StoryGridLab` / `load_story_grid_lab_pack()`
- Capture: `cargo run --example capture_benchmark_report -- story-grid-lab astar`

## Families

| Family | Queries | Layout | Primary comparison (candid) |
| --- | ---: | --- | --- |
| `story-open-field` | 24 | empty 96×96 | **A\* expands less than BFS** |
| `story-rooms-doors` | 24 | rooms 84×60 | RSR cost identity with A\* |
| `story-warehouse` | 24 | aisles 96×64 | Structured corridors (not open) |
| `story-comb-traps` | 16 | comb 80×48 | Dead-end expansion pressure |
| `story-choke` | 16 | gap wall 96×96 | Bottleneck |
| `story-maze` | 16 | tight-door rooms 96×64 | Long forced paths |

Total **120** scenarios. Queries share `map_id` + generator params; rows vary start/goal and `difficulty_bucket`.

See also `docs/story-when-which-grid-algo-v0.md`.

## CI

`ci_policy = lab` — included in default tests (`tests/story_grid_lab_pack_v0.rs`).

## Honesty

Condor lab story pack only. Not Moving AI parity. Wall-clock Criterion capture is optional; expansion gates use `visited_nodes`.
