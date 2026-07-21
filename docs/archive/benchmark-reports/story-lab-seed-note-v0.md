# Story lab report note

Packs:
- `story-grid-lab-pack-v0-alpha` (152 scenarios: 120 lab + 32 stress open-field-128)
- `story-weighted-lab-pack-v0-alpha` (32 scenarios)

**Authority:** A* story-grid JSON is wall-clock Criterion
(`CONDOR_STORY_STRESS=1 CONDOR_BENCH_PACKS=story-grid cargo bench --bench baseline`
then `capture_benchmark_report story-grid-lab astar`).

Weighted Dijkstra report may still be from an earlier wall-clock capture; re-run
`CONDOR_BENCH_PACKS=story-weighted` if fixture changes.

`seed_story_lab_reports` is recovery-only when Criterion is unavailable.
