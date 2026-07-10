# Story lab report note

Packs:
- `story-grid-lab-pack-v0-alpha` (128 scenarios: 120 lab + 8 stress open-field-128)
- `story-weighted-lab-pack-v0-alpha` (32 scenarios)

**Authority:** checked-in JSON reports are wall-clock Criterion captures
(`CONDOR_STORY_STRESS=1 CONDOR_BENCH_PACKS=story-grid,story-weighted cargo bench --bench baseline`
then `capture_benchmark_report`).

Scorecard primaries:
- A* for story-grid-lab
- Dijkstra for story-weighted-lab

`seed_story_lab_reports` remains a recovery tool only if Criterion is unavailable.
