# Design — tra-star-v0

## Bounded descendant

`tra-star-v0` is the first preprocessing-aware pragmatic navmesh descendant after `prepared-navmesh-foundation-v0`. The packet is intentionally narrower than the deferred family umbrella and narrower than generic prepared-navmesh policy work.

Normative cut:
- `TRA*` only
- static navmesh
- repeated-query prepared builder/artifact
- reuse the landed `PreparedNavmeshBuilder` / `PreparedNavmesh` substrate
- reuse existing corridor materialization and funnel or string-pulling helpers
- bounded benchmark/report capture for this descendant only
- no rebundled `Channel Search` / `TA*` / `TRA*` rollout
- no alternative offline portal-annotation or mesh-preprocessing families
- no unrelated preprocessing-heavy policy choices beyond one prepared `TRA*` strategy

## Repo-grounded basis

The repo now has the specific surfaces this packet can stand on:

- `src/navmesh/prepared.rs` already defines `PreparedNavmeshBuilder`, `PreparedNavmesh`, `StaticPreparedNavmeshBuilder`, prepared neighbor lookup, portal lookup, connectivity checks, and corridor materialization hooks.
- `src/navmesh/corridor.rs` and `src/navmesh/funnel.rs` already own corridor materialization and path tautening geometry that later descendants should reuse.
- `ta-star-v0` already narrowed the family to query-local repeated refinement without offline prepared state.
- `benches/baseline.rs` already contains a preprocess-plus-query benchmark shape for `HPA*`, so a prepared `TRA*` descendant can follow an existing measurement pattern instead of inventing a new benchmark contract.
- `examples/capture_benchmark_report.rs` already enumerates navmesh descendants on the current benchmark pack, which gives this packet a bounded capture surface to extend.

Those facts make `TRA*` the next honest bounded descendant only if it is expressed as one prepared algorithm packet on top of the new substrate. If implementation reveals multiple incompatible preparation policies, the packet is mis-scoped and must stop for a new control-plane decision instead of widening silently.

## Approach

1. Add one descendant-specific `TRA*` builder/prepared artifact that composes `StaticPreparedNavmeshBuilder` rather than reworking the foundation.
2. Keep the source-of-truth geometry and invalid-query semantics in `Navmesh` / `PreparedNavmesh`; descendant logic may cache only the additional repeated-query state needed for one bounded `TRA*` strategy.
3. On query, reuse prepared endpoint resolution and connectivity checks, then derive a deterministic seed corridor or waypoint chain from the prepared substrate and existing corridor helpers.
4. Apply the chosen `TRA*` search or refinement logic against that prepared state while preserving walkability and deterministic no-path behavior.
5. Materialize the final route through the existing corridor and funnel or string-pulling helpers so endpoint and walkability semantics stay aligned with earlier descendants.
6. Extend the bounded benchmark/report surfaces only enough to measure `TRA*` preprocess and query work on the current navmesh pack.

Implementation latitude is intentionally narrow. The worker may choose the lightest prepared `TRA*` policy that fits these constraints, but it must not silently introduce side families such as alternative portal databases, mesh repartitioning, or family-wide approximation knobs. If honest implementation requires choosing among those broader policies, the worker must escalate instead of widening the packet.

## Reuse targets

- `src/navmesh/prepared.rs`
- `src/navmesh/corridor.rs`
- `src/navmesh/funnel.rs`
- `src/algorithms/channel_search.rs`
- `src/algorithms/ta_star.rs`
- `src/hierarchical.rs`
- `examples/capture_benchmark_report.rs`
- `benches/baseline.rs`
- `tests/channel_search_v0.rs`
- `tests/ta_star_v0.rs`

## Deferred work

The following remain explicitly deferred after this packet:
- rebundling `Channel Search`, `TA*`, and `TRA*` into one family packet
- alternative offline portal-annotation, waypoint-database, or mesh-repartitioning strategies
- broader repeated-query cache families not required for one bounded `TRA*` implementation
- dynamic-navmesh or update-handling work
- family-wide benchmark leaderboards or report schema expansions beyond this descendant

## Verification plan

- add deterministic correctness coverage for the prepared descendant
- verify `TRA*` preserves invalid-start, invalid-goal, and no-path semantics from `PreparedNavmesh`
- verify returned `TRA*` paths remain walkable and endpoint-stable on the starter navmesh pack
- add bounded preprocess/query benchmark or capture coverage on the existing navmesh pack only
- run `cargo fmt --all`
- run `cargo clippy --all-targets --all-features -- -D warnings`
