# Replan Story Pack v0

Discriminating corpus for discrete grid **replanning** (D\* Lite) versus
**restart A\*** after the same map updates.

## Families

| Family | Role | Intent |
| --- | --- | --- |
| `replan-local-block` | Thesis | Mid-path local wall on 96–128 open maps |
| `replan-corridor-door` | Thesis | Close a door gap in a long wall |
| `replan-large-rewrite` | Anti-thesis | Large multi-batch rewrites |
| `replan-tiny` | Anti-thesis | 32×32 maps (restart is cheap) |

## Capture

```sh
cargo run --example capture_replan_story_report
```

Artifact: `artifacts/benchmark-reports/replan-story-pack-v0.json`.

**Gates (v0 honesty):**

- Pack has thesis (`replan-local-block`, `replan-corridor-door`) and anti-thesis
  (`replan-large-rewrite`, `replan-tiny`) families.
- Capture records **restart A\*** after each update batch (primary baseline).
- D\* Lite **cold** initialize is cost-checked only on ≤24×24 maps. Open lab maps
  currently thrash in LPA\* (`compute_shortest_path` hits an iteration cap); fixing
  incremental replan is a follow-on under `G-DYN-GRID`, not a blocker for the corpus.

See `docs/abc-corpus-v0.md`.
