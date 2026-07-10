# TFS Engineering Baseline Keep v0

**Decision:** keep current `TopologicalFractureSearch` **unchanged**. Do not open a
TFS micro-engineering packet or SDA*/BIHR from this evidence alone.

**Updated:** 2026-07-10 after wall-clock Criterion on
`polygon-scene-stress-pack-v0-alpha` (17 scenes; `CONDOR_BENCH_PACKS=continuous-stress`).

## Evidence

### Correctness

Path costs match VisibilityGraph on every exact stress scene (and starter pack).
See `tests/story_continuous_depth_v0.rs` and continuous stress capture reports.

### Wall-clock portfolio (slope point estimates, ~1 s measurement)

| Family | Scenes | Wall-clock winner (5% margin) | Median TFS/VG slope ratio (approx) |
| --- | ---: | --- | ---: |
| `macro-boulder-open` | 3 | **VG all** | ~3–9× (TFS slower) |
| `u-trap-arena` | 3 | **VG all** | ~5–7× |
| `poly-slalom` | 1 | **VG** | ~10× |
| `repeated-query-static` | 4 | **VG all** | ~5–7× |
| `stress-no-path` | 2 | **VG all** | ~2× |
| `pillar-forest` | 4 | **TFS all** | ~0.02–0.8× (TFS faster) |

Overall (5% margin): **VG 13 / TFS 4 / ties 0**.

Pairwise artifact:
`artifacts/benchmark-reports/visibility-graph-vs-topological-fracture-search-polygon-scene-stress-pack-v0-alpha.md`.

### Inspect / expansion (prior)

On this pack size, TFS fracture visit counts stay small; no frontier blow-up.
Expansion-only thesis is **not** the same as wall-clock ranking.

## Interpretation (candid)

1. **Default exact continuous solver remains VisibilityGraph** for Condor lab
   stress scenes: faster on macro, U-trap, slalom, repeated-query, and no-path.
2. **TFS is not a macro wall-clock win** on these sizes. The rubber-band /
   fracture story can still hold on *visited nodes*; latency is dominated by
   other work and VG wins most families.
3. **TFS latency niche: pillar-forest (dense small obstacles).** All four forest
   scenes favor TFS wall-clock. That is the opposite of “anti-TFS always loses”
   for *time* — the anti-thesis remains about graph density / construction
   pressure for VG, where TFS can avoid building a heavy visibility graph.
4. Seeded Criterion slopes must not be used for keep/revert (historical Wave A
   honesty). **Current checked-in stress reports are wall-clock.**

## Why no engineering packet

- Exactness is fine; no cost regressions to fix.
- Macro/U-trap latency gap is large but likely structural (full VG vs TFS
  search path) and needs a **new discriminating scale pack** or a bounded
  profiling packet before micro-optimizing TFS.
- Pillar-forest already favors TFS; optimizing TFS for macro without a
  measured target risks exactness for little portfolio gain.

## Portfolio guidance

| Use case (lab) | Prefer |
| --- | --- |
| Sparse / few large obstacles / short exact queries | VisibilityGraph |
| Dense small-obstacle forests | TFS (latency niche) |
| Default recommendation / portfolio catalog | VisibilityGraph |

## Next reopen condition

Reopen TFS engineering when either:

1. a **larger** stress/scale pack shows TFS latency competitive on macro families
   with a clear profile hotspot, or
2. inspect metrics show `children_generated` / `memory_proxy` blow-ups that
   threaten correctness or usability.

No SDA*/BIHR until that reopen.

## Recapture

```sh
CONDOR_BENCH_PACKS=continuous-stress cargo bench --bench baseline -- \
  --sample-size 25 --warm-up-time 0.3 --measurement-time 1.0
cargo run --example capture_benchmark_report -- continuous-stress visibility-graph
cargo run --example capture_benchmark_report -- continuous-stress topological-fracture-search
cargo run --example compare_benchmark_reports -- \
  artifacts/benchmark-reports/visibility-graph-polygon-scene-stress-pack-v0-alpha.json \
  artifacts/benchmark-reports/topological-fracture-search-polygon-scene-stress-pack-v0-alpha.json \
  artifacts/benchmark-reports/visibility-graph-vs-topological-fracture-search-polygon-scene-stress-pack-v0-alpha.md
```
