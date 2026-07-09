# When Which Grid Algo — Condor Lab Story (v0)

Corpus **S1** one-pager. Condor-owned multi-query lab pack only — **not**
Moving AI publication parity.

Pack: `fixtures/story_grid_lab_pack_v0.toml` (`story-grid-lab-pack-v0-alpha`).

## Short answers

| Family | What the lab supports | What it does **not** claim |
| --- | --- | --- |
| **Open field** | **A\* expands less than BFS** on ≥50% of 24 queries (≥15% nodes) | JPS 4-way dominates A\* (it did **not** pass the gate here) |
| **Rooms / doors** | RSR remains **cost-correct** vs A\*; structure is real | Automatic expansion win for RSR without further gates |
| **Warehouse aisles** | Blocked shelf structure; A\* and BFS agree on path cost | Prep/HPA amortization (that is S4) |
| **Comb traps** | Dead-end teeth multi-query expansion pressure | Universal A\* failure |
| **Choke** | Single gap bottleneck multi-query | Multi-gap city layouts |
| **Maze (tight doors)** | Long forced paths via dense partitions | Octile/8-way literature mazes |

## Practical guidance (lab-scale)

1. **Always keep A\*** as the honest uniform-grid baseline.
2. **Use BFS** as unweighted reference / hop-count baseline, not as “best.”
3. **JPS (4-way Condor)** — evaluate per family; do not assume open-field speedups equal 8-way paper results.
4. **RSR** — prefer room/corridor structure; verify cost identity with A\*.
5. **BiBFS** — optional portfolio baseline; not the default story winner.

## How to re-run

```sh
cargo test --test story_grid_lab_pack_v0
cargo run --example capture_benchmark_report -- story-grid-lab astar
cargo run --example capture_story_family_catalog
```

## Provenance

Synthetic generators + reachable multi-query samples. See
`docs/story-family-contract.md` and `docs/story-grid-lab-v0.md`.
