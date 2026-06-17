# Design -- interpolated-replanning-foundation-v0

## Summary

The current dynamic replanning lane is reusable but still integer-only:

- `src/replanning.rs` reuses `SearchRequest`, `SearchResult`, and `Point`
- `examples/capture_replan_report.rs` records integer path costs
- `tests/dynamic_replanning_v0.rs` judges integer expected costs on the starter
  update-trace pack

That is enough for `LifelongPlanningAStar` and `DStarLite`, but not for
`FieldDStar`. The blocker is now concrete: the repo lacks a sibling
float/interpolated replanning surface.

This packet should therefore open that surface first, without bundling the
`FieldDStar` algorithm into the same packet.

## Why this packet now

- `dynamic-replanning-foundation-v0` explicitly deferred `FieldDStar` until a
  richer float/interpolated movement surface exists.
- `d-star-lite-v0` proved the current integer replanning contract is stable
  enough for descendants, so the next honest change is no longer another
  integer-grid algorithm.
- `any-angle-grid-foundation-v0` already proves the repo can host a sibling
  float-cost grid lane instead of mutating the current 4-way/integer surface
  in place.
- `docs/correctness-oracle-v0.md` now records lane-specific movement models and
  float-cost correctness rules, so a dedicated interpolated lane can be judged
  honestly.

## Proposed shape

- Add a dedicated interpolated replanning module with public request/result/
  path types for continuous-valued endpoints and float-cost outcomes.
- Reuse the existing grid walkability and traversal-cost substrate, but widen
  evaluation to one deterministic interpolated cost model for the new lane.
- Add a distinct interpolated replanning trace pack with float-valued expected
  costs and explicit no-path cases on tiny hand-auditable fixtures.
- Add interpolated replanning capture/report support that records the new lane
  without mutating the current integer trace contract.
- Defer `FieldDStar` itself to a later descendant packet on top of this
  surface.

## Key design choices

Use a sibling contract instead of mutating `GridReplanner`.

Why:

- the current integer replanning lane is already stable and shared by two
  descendants
- `FieldDStar` would otherwise widen both contract and evaluator semantics in
  one packet
- the repo already has precedent for separate float-cost lanes

Keep this packet below direct algorithm work.

Why:

- the real blocker is the missing surface, not the lack of another algorithm
- foundation-first keeps `field-d-star-v0` bounded and delegation-ready later
- combining surface and algorithm would hide the actual control-plane gap

Use a distinct interpolated trace surface.

Why:

- the current trace pack stores integer expected costs
- interpolated results need float-cost expectations and explicit lane tagging
- keeping the integer lane untouched preserves current replanning comparisons

## Repo-grounded touchpoints

- `src/replanning.rs`
- `examples/capture_replan_report.rs`
- `tests/dynamic_replanning_v0.rs`
- `fixtures/replan_trace_pack_v0.toml`
- `src/any_angle.rs`
- `src/polygonal.rs`
- `docs/correctness-oracle-v0.md`

## Deferred work

The following items remain explicitly deferred after this packet:

- direct `field-d-star-v0`
- moving-goal replanning variants
- partial-path or fallback policy variants
- broad replanning family rebundling

## Verification plan

- add deterministic interpolated fixtures and lane-specific legality/cost
  checks on tiny grids
- verify the interpolated lane coexists with the current integer replanning
  lane without mutating its public contract or trace pack
- verify capture/reporting distinguishes integer and interpolated replanning
  surfaces explicitly
