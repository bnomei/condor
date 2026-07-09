# Story lab seed note

Packs:
- `story-grid-lab-pack-v0-alpha` (120)
- `story-weighted-lab-pack-v0-alpha` (32)

Seed command: `cargo run --example seed_story_lab_reports`
Manifests: `fixtures/story_grid_lab_pack_v0.toml`, `fixtures/story_weighted_lab_pack_v0.toml`

**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders for harness wiring.
Path costs, visited nodes, and scenario identity come from live solvers and are suitable for correctness / expansion portfolio checks.
Do **not** use seeded slopes for keep/revert latency claims until replaced by wall-clock
`cargo bench --bench baseline` + `cargo run --example capture_benchmark_report -- story-grid-lab astar`
(and story-weighted-lab dijkstra).

Reports:
- `artifacts/benchmark-reports/astar-story-grid-lab-pack-v0-alpha.json`
- `artifacts/benchmark-reports/dijkstra-story-weighted-lab-pack-v0-alpha.json`
