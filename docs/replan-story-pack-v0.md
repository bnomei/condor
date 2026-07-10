# Replan Story Pack v0

Discriminating corpus for discrete grid **replanning** (D\* Lite / LPA\*-backed)
versus **restart A\*** after the same map updates.

## Families

| Family | Role | Scale (v0) | Intent |
| --- | --- | --- | --- |
| `replan-local-block` | Thesis | 96×96 + 128×128 open | Mid-path local wall; path remains |
| `replan-corridor-door` | Thesis | 64×64 | Close one door; **alternate gap remains** |
| `replan-large-rewrite` | Anti-thesis | 48×48, ≥15% cells | Large multi-batch rewrite |
| `replan-tiny` | Anti-thesis | 32×32 | Restart is cheap |

Generator field is documentary (`open-field`); walls are listed as cells.

## Capture

```sh
cargo run --example capture_replan_story_report
```

Artifact: `artifacts/benchmark-reports/replan-story-pack-v0.json`.

For each step: D\* Lite `initialize` (cold) or `update_cell` + `replan` (repair),
plus restart A\* on the same grid.

## Gates

- Every step: D\* path found/cost matches restart A\* (hard).
- Expansion ratios are **recorded** (`first_repair_replan_wins`); open-field
  local blocks often expand **more** than cold A\* after thrash fix — no
  automatic acceleration claim until a measured win appears.
- Anti-thesis families (large rewrite, tiny) document structure only.

See `docs/abc-corpus-v0.md`.
