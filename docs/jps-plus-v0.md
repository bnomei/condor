# JPS+ v0 (4-way)

Precomputed cardinal jump stops on the existing Condor **4-way** JPS model.

## Surface

- `JpsPlusBuilder` implements `PreprocessedGridBuilder`
- `PreparedJpsPlus` answers point-to-point queries with table-backed jumps

Online `JumpPointSearch` remains the unprepared baseline.

## Honesty

- Path costs match A\* and online JPS on story open / warehouse / maze groups
  (primary gate).
- Open-field rows are **cost-match** evidence, not a long-jump thesis: 4-way
  branch classification often yields jump length 1, so expansions may equal A\*.
  Maze is the structural anti-thesis.
- Artifact: `artifacts/benchmark-reports/jps-plus-story-v0.json`

```sh
cargo run --example capture_jps_plus_report
```

Corpus contract: `docs/abc-corpus-v0.md`.
