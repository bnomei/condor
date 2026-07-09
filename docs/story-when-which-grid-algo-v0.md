# When Which Grid Algo — Condor Lab Story (v0)

Corpus **S1** one-pager. Condor-owned multi-query lab pack only — **not**
Moving AI publication parity.

Pack: `fixtures/story_grid_lab_pack_v0.toml` (`story-grid-lab-pack-v0-alpha`).

Discrimination helper: `tests/support/story_gate.rs` (`MIN_FRACTION = 0.5`,
`MIN_RELATIVE = 0.15`).

## Short answers

| Family | What the lab supports (gated) | What it does **not** claim |
| --- | --- | --- |
| **Open field** | **A\* expands less than BFS** on ≥50% of 24 queries (≥15% nodes) | JPS 4-way dominates A\* (it did **not** pass the gate here) |
| **Rooms / doors** | RSR **cost-correct** vs A\*; **RSR expands less than A\*** on ≥50% (≥15% nodes); structure real | Universal RSR win on every layout class |
| **Warehouse aisles** | Blocked shelf structure; **A\* expands less than BFS** on ≥50% (≥15% nodes) | Prep/HPA amortization (that is S4) |
| **Comb traps** | Dead-end teeth; **median A\* visits ≥15% above open-field**; A\* vs BFS expansion gate | Universal A\* failure |
| **Choke** | Majority cross-gap; path cost ≥ manhattan; **A\* expands less than BFS** | Multi-gap city layouts |
| **Maze (tight doors)** | Median path cost ≥15% above open-field; path cost > manhattan×1.15 on ≥50% | Octile/8-way literature mazes |

## Practical guidance (lab-scale)

1. **Always keep A\*** as the honest uniform-grid baseline.
2. **Use BFS** as unweighted reference / hop-count baseline, not as “best.”
3. **JPS (4-way Condor)** — evaluate per family; do not assume open-field speedups equal 8-way paper results.
4. **RSR** — prefer room/corridor structure; verify cost identity with A\*; expansion wins are lab-gated, not universal.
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
