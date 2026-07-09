# Design: 011-story-grid-lab-v0

## Status

**Shipped (lab bar).** See `docs/story-grid-lab-v0.md` and
`docs/story-when-which-grid-algo-v0.md`.

## Surfaces

| Surface | Path |
| --- | --- |
| Fixture | `fixtures/story_grid_lab_pack_v0.toml` |
| Loader | `src/benchmark_scenario_pack.rs` (`StoryGridLab`) |
| Gates | `tests/support/story_gate.rs`, `tests/story_grid_lab_pack_v0.rs` |
| Catalog | `src/story_family_catalog.rs` (`grid-story-*-lab`, stress row) |
| Capture | `capture_benchmark_report story-grid-lab`, `seed_story_lab_reports` |

## Gate constants

`MIN_FRACTION = 0.5`, `MIN_RELATIVE = 0.15` (story family contract).

## Non-goals

S4 prep scale, 8-way JPS literature parity, hosted leaderboards.
