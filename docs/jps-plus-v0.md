# JPS+ v0 (4-way)

Precomputed cardinal jump stops on the existing Condor **4-way** JPS model.

## Surface

- `JpsPlusBuilder` implements `PreprocessedGridBuilder`
- `PreparedJpsPlus` answers point-to-point queries with table-backed jumps

Online `JumpPointSearch` remains the unprepared baseline.

## Honesty

- Path costs match A\* and online JPS on story open / warehouse / maze groups.
- On open fields, Condor 4-way JPS often treats interior cells as branches, so
  jump length is frequently 1 — **do not claim large open-field speedups**
  without evidence. Maze rows are the anti-thesis (short jumps).
- Artifact: `artifacts/benchmark-reports/jps-plus-story-v0.json`

```sh
cargo run --example capture_jps_plus_report
```

Corpus contract: `docs/abc-corpus-v0.md`.
