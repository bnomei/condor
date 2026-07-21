# Any-angle lab seed note

Pack: `any-angle-benchmark-pack-v0-alpha` (26 scenarios)
Seed command: `cargo run --example seed_any_angle_lab_reports`
Manifest: `fixtures/any_angle_benchmark_pack_v0.toml`

**Honesty:** timing slopes in the sibling JSON reports are synthetic placeholders.
Path costs and scenario identity come from live Anya/Theta* solvers.
Scorecard status remains **capture-only** until wall-clock
`cargo bench --bench baseline` + `capture_benchmark_report any-angle anya|theta-star`.

Reports:
- `artifacts/benchmark-reports/anya-any-angle-benchmark-pack-v0-alpha.json`
- `artifacts/benchmark-reports/theta-star-any-angle-benchmark-pack-v0-alpha.json`
