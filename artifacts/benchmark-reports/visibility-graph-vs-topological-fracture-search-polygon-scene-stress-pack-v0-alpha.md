# Continuous stress seed note

Pack: `polygon-scene-stress-pack-v0-alpha`
Left: `visibility-graph`
Right: `topological-fracture-search`
Seed command: `cargo run --example seed_continuous_stress_reports`
Manifest: `fixtures/polygon_scene_stress_pack_v0.toml`

**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders for harness wiring.
Path costs and scenario identity come from live solvers and are suitable for correctness portfolio checks.
Do **not** use seeded slopes for keep/revert latency claims until replaced by wall-clock `cargo bench --bench baseline` + `capture_benchmark_report continuous-stress`.

Reports:
- `artifacts/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json`
- `artifacts/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json`
