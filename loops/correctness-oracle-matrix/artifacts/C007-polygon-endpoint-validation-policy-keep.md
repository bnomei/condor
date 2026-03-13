# C007 Polygon Endpoint Validation Policy Keep

Captured for `correctness-oracle-matrix/C007`.

## Hypothesis

Once the repo adds a source-rooted repeated-query polygon surface, the next
highest-leverage correctness move is to refine the shared invalid-query policy
for raw polygon APIs rather than emit another implementation packet, because
the remaining gap is policy drift between one-shot and source-rooted endpoint
validation behavior.

## Validation

- inspect `docs/correctness-oracle-v0.md`
- inspect `specs/continuous-shortest-path-map-v0/requirements.md`
- inspect `specs/continuous-shortest-path-map-v0/design.md`
- inspect `src/polygonal.rs`
- inspect `src/shortest_path_map.rs`
- inspect `tests/continuous_shortest_path_map_v0.rs`
- inspect `tests/continuous_polygonal_foundation_v0.rs`
- `scripts/loop_eval.sh --loop correctness-oracle-matrix`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`

## Results

Branch comparison:

| Branch | Information gain | Correctness leverage | Risk | Decision |
| --- | --- | --- | --- | --- |
| stay parked on the current multi-model baseline | low | leaves the raw-polygon invalid-query story underspecified now that source-rooted preprocessing exists | low | rejected |
| emit a new repeated-query invalid-goal implementation spec | medium | bounded, but it would prescribe a new result surface before the current public contract asks for it | medium | deferred |
| refine the shared raw-polygon endpoint-validation policy | high | makes future tests derivable from one policy source without inventing duplicate fixtures or result types | low | selected |

Key evidence:

- `continuous-shortest-path-map-v0` adds a public source-rooted polygon
  surface that validates the source during preprocessing and answers repeated
  goal queries on the same scene.
- `src/polygonal.rs` already exposes deterministic `validate_source` and
  `validate_goal` entry points, including sealed-boundary and obstacle-interior
  rejection tests.
- `src/shortest_path_map.rs` still treats `query(goal)` as a found-vs-no-path
  surface on already-valid goals rather than a distinct invalid-goal result
  channel.
- The remaining ambiguity was not missing executable support; it was how the
  shared correctness matrix should describe raw-polygon invalid-query behavior
  across one-shot and source-rooted APIs.

## Decision

- Keep the cycle.
- Extend `docs/correctness-oracle-v0.md` so raw-polygon invalid-query policy is
  API-surface-specific instead of sounding one-shot-only.
- Add a raw-polygon endpoint-validation fixture class to the shared taxonomy
  and matrix.
- Keep the loop in stable mode until another new problem model, fixture schema,
  or deeper oracle surface exceeds the updated multi-model baseline.
