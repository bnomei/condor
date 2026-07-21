# Any-Angle Grid Lane

## Canonical state

- Public recommendation remains `Anya` for any-angle grid paths.
- Current public behavior is oracle-supervised; standalone interval exactness is
  still an active proof target.

## Active candidates

- `C000-corner-oracle`: independent exact corner-visibility oracle + corpus.
- `C001-row-interval-search`: true row-interval/root search with differential
  exactness proof.
- `C002-prepared-corner-graph`: exact repeated-query prepared variant for static
  grids.

## Core gates

- `correctness/oracle-differential-zero`: zero mismatches against lane oracle.
- `contract/public-search-parity`: public request/result semantics preserved.
- `performance/same-corpus-reproducible`: same-corpus measurements with frozen
  metadata.

## Retained failed-attempt records

- **Interval prototype without full successor completeness**: retained as
  deferred; known discriminator (`000001101` on 3x3) shows longer-than-optimal
  path when unsupervised.
- **Local clipping/rounding patches as promotion path**: retained as rejected;
  promotion requires successor-kernel completeness plus full differential suite.

## Evidence references

- `fixtures/any_angle_correctness_pack_v0.toml`
- `fixtures/any_angle_baseline_corpus_v2.toml`
- any-angle report artifacts under `artifacts/benchmark-reports/`
