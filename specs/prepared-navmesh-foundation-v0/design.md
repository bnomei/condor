# Design — prepared-navmesh-foundation-v0

## Why this packet exists

The repo now has bounded one-shot pragmatic-navmesh descendants:

- `channel-search-v0` for single-shot corridor search
- `ta-star-v0` for query-local repeated refinement

Those descendants still run directly on the current one-shot navmesh substrate:

- `src/navmesh/mod.rs` owns validation, endpoint location, connectivity, and
  walkability checks on raw `Navmesh`
- `src/navmesh/corridor.rs` materializes a corridor from a chosen cell chain
- `src/navmesh/adapter.rs` already proves the repo can extract reusable
  navmesh-derived infrastructure when a later lane needs it
- `examples/capture_benchmark_report.rs` still treats pragmatic navmesh
  descendants as direct one-shot algorithms on the same pack

That is enough for `Channel Search` and query-local `TA*`, but it is not an
honest substrate for any later descendant that depends on reusable prepared
state across queries. The repo already encodes that distinction elsewhere:
`src/hierarchical.rs` separates preprocess-aware work into a builder plus a
prepared artifact instead of stretching a one-shot algorithm contract.

This packet applies the same control-plane move to the pragmatic navmesh lane:
introduce the reusable builder/prepared substrate first, and defer the choice
of any heavier descendant policy to a later spec.

## Normative cut

This packet includes:

- one reusable prepared-navmesh builder interface
- one reusable prepared-navmesh artifact interface
- deterministic build-error semantics
- reuse of the existing navmesh query, corridor, and geometry substrate
- deterministic tests that prove prepared helpers agree with the current raw
  navmesh substrate on bounded starter fixtures

This packet explicitly excludes:

- direct `TRA*`
- any descendant-specific preprocessing-heavy acceleration policy
- approximation-policy decisions
- cross-family rebundling of `Channel Search`, `TA*`, and `TRA*`
- benchmark leaderboard expansion beyond what is needed to validate the
  substrate

## Proposed control surface

Introduce a navmesh-local builder/prepared split analogous to the existing
hierarchical-grid pattern:

1. Add a `PreparedNavmeshBuilder` trait that accepts a static `Navmesh` and
   produces a prepared artifact or build error.
2. Add a `PreparedNavmesh` trait for repeated-query substrate access.
3. Land one bounded default implementation for the current static navmesh
   contract. Its job is to centralize reusable prepared-state plumbing, not to
   choose a descendant algorithm.

The prepared artifact should own or snapshot only reusable substrate state that
is already implied by the current raw navmesh contract, such as:

- validated cell and portal topology derived from the source `Navmesh`
- stable portal or neighbor lookup needed repeatedly by later descendants
- endpoint resolution and connectivity helpers that preserve current semantics
- corridor materialization hooks that keep using `src/navmesh/corridor.rs`

The prepared artifact must not silently decide later descendant policy. If a
later implementation needs heuristic tables, refinement schedules, offline
portal annotations, corridor databases, or any other materially algorithm-
private preprocessing choice, that later implementation must stop and emit its
own descendant packet instead of widening this foundation.

## Repo-grounded implementation shape

The lightest honest implementation is:

1. Keep `Navmesh` as the source-of-truth geometry contract.
2. Add a prepared module under `src/navmesh/` that builds immutable repeated-
   query helpers from an existing `Navmesh`.
3. Reuse current query semantics from `src/navmesh/mod.rs` so the prepared
   artifact returns the same invalid-start, invalid-goal, connected, and
   no-path outcomes.
4. Reuse `NavmeshCorridor::from_cells` in `src/navmesh/corridor.rs` rather
   than forking corridor materialization logic.
5. Export the prepared surface through the public crate boundary so later
   descendants can depend on the substrate instead of reaching into private
   ad hoc helpers.

This packet should stay below report-capture or benchmark-family rewiring
unless the worker proves that deterministic substrate validation cannot be
expressed with targeted tests alone.

## Deferred work

The following items remain explicitly deferred after this packet:

- direct `TRA*`
- descendant-specific preprocessing-heavy algorithm policy
- prepared-state choices that are only justified by one specific descendant
- family rebundling across `Channel Search`, `TA*`, and `TRA*`
- broader navmesh benchmark/report rollout for multiple prepared descendants at
  once

## Verification plan

- add deterministic tests for the prepared build path and error cases
- verify prepared endpoint resolution and query semantics match the existing
  raw navmesh substrate on starter fixtures
- verify prepared corridor seeding or materialization reuses the current
  corridor helper rather than duplicating geometry logic
- run `cargo fmt --all`
- run `cargo clippy --all-targets --all-features -- -D warnings`
