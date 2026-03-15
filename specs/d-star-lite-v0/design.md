# Design -- d-star-lite-v0

## Summary

The dynamic replanning lane already has the substrate that a descendant packet
needs:

- a public `GridReplanner` contract
- deterministic update-trace fixtures
- `LifelongPlanningAStar` as the first bounded baseline
- a canonical starter trace artifact for cold-start and repair runs

The next honest packet is therefore not another contract change. It is the
first descendant on that contract: `DStarLite`.

This packet should stay tight:

- reuse the current integer 4-way grid model
- keep the existing trace fixture format
- generalize the current report capture surface instead of inventing a new one
- defer `FieldDStar` and movement-model widening

## Research basis

- D* Lite:
  `https://aaai.org/papers/00476-aaai02-072-d-lite/`
- Lifelong Planning A*:
  `https://www.semanticscholar.org/paper/Lifelong-Planning-A-Koenig-Likhachev/e4481d5f8a3a06caafa1a8eebb4cfacb66ad6004`
- Local discovery:
  `src/replanning.rs`, `src/algorithms/lifelong_planning_astar.rs`,
  `examples/capture_replan_report.rs`, `tests/dynamic_replanning_v0.rs`, and
  `artifacts/benchmark-reports/lpa-star-replan-trace-pack-v0-alpha.json`

Planning implication:

- treat `DStarLite` as a descendant on the existing dynamic replanning lane
- preserve the current fixed-goal trace semantics for the first packet
- reuse the existing capture/report shape by making algorithm selection
  explicit instead of adding a second replanning artifact format

## Proposed shape

- Add `DStarLite` as a second concrete `GridReplanner` implementation in
  `src/`.
- Reuse the existing update-trace pack and exact expected outcomes for starter
  validation.
- Extend deterministic test coverage so both `LifelongPlanningAStar` and
  `DStarLite` run on the same traces.
- Generalize `examples/capture_replan_report.rs` so it can capture a canonical
  artifact for either replanner without changing the trace-report schema.
- Add the first canonical `DStarLite` trace artifact and minimal docs that keep
  `FieldDStar` and movement-model widening deferred.

## Key design choices

Reuse the existing `GridReplanner` contract.

Why:

- `dynamic-replanning-foundation-v0` explicitly prepared the lane for
  descendants such as `DStarLite`
- the current contract already models initialize/update/replan cleanly
- a second replanning API would raise invalidation risk for the next descendant

Keep the first `DStarLite` packet on fixed-goal integer traces.

Why:

- the current fixtures and validators already judge this surface honestly
- the goal of this packet is reverse-search incremental behavior, not richer
  movement semantics
- moving-goal or interpolated descendants belong to later packets

Generalize the current capture path instead of inventing a new schema.

Why:

- the existing report shape already captures the cold-start versus repair split
- the current hard-coded `LifelongPlanningAStar` capture path is the smallest
  bottleneck to remove
- keeping one trace artifact shape lowers comparison friction for later
  replanning packets

## Verification

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
