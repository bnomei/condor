# Replan Story Pack v0

Discriminating corpus for discrete grid **replanning** (D\* Lite / LPA\*-backed)
versus **restart A\*** after the same map updates.

## Families

| Family | Role | Scale (v0) | Intent |
| --- | --- | --- | --- |
| `replan-local-block` | Thesis | 64–128 open | **Off-path** single-cell update (path unchanged); LPA expands ~0 |
| `replan-local-onpath` | Thesis stress | 64–96 open | On-path single-cell; cost match; may expand more than A\* |
| `replan-corridor-door` | Thesis | 64×64 | Close one door; alternate gap remains |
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
- On `replan-local-block` (off-path) first repairs: D\* visited ≤50% of restart
  A\* on **≥50%** of those traces (expansion win for irrelevant updates).
- On-path open-field repairs may expand more than cold A\*; recorded, not gated.
- Anti-thesis families have no required expansion win.

See `docs/abc-corpus-v0.md`.
