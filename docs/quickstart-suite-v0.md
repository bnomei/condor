# Quickstart Suite v0

The curated entrypoint map in [`docs/public-api-curation-v0.md`](docs/public-api-curation-v0.md) is the source
of truth for Condor's stable external imports. This quickstart suite walks a
new user through the endorsed entrypoints in order so you can move from solver
selection to an exact navmesh query without chasing scattered snippets.

## 1. Pick a solver via `SolverPortfolio`
- Run [`cargo run --example solver_portfolio_api`](examples/solver_portfolio_api.rs) to see the current
  `UseNow` recommendations for each problem shape. Each row advertises the
  curated crate-root entrypoints plus whether a lane is watch-only.
- Watch-only lanes like `FieldDStar` stay in the `watch` status (see the solver
  portfolio doc) and are not presented as the canonical quickstart entrypoint.

## 2. Run a grid search with `AStar`
- Use the quickstart example [`examples/quickstart_suite.rs`](examples/quickstart_suite.rs)
  to build a small 5×5 grid, block a cell, and run `AStar` from corner to corner.
- The output prints the total path steps so you can confirm the search succeeded.

## 3. Solve a polygonal scene with `VisibilityGraph`
- The same example constructs a simple polygon scene, validates it, and executes
  `VisibilityGraph` over that scene. The quickstart output reports whether the
  path was found and the cost.
- Supporting docs: [`docs/solver-portfolio-integration-guide-v0.md`](docs/solver-portfolio-integration-guide-v0.md)
  explains how to bridge recommendations into these problem-model-specific
  entrypoints.

## 4. Preprocess and query a repeated polygonal map
- A quickstart step builds a `ContinuousShortestPathMap`, preprocesses the scene
  from one source, and queries a second goal multiple times. The example prints
  the path cost for the first query to prove the preprocessed map works.
- Supporting discovery surface: [`docs/consumer-surface-index-v0.md`](docs/consumer-surface-index-v0.md).

## 5. Run an exact navmesh query with `TRAStarBuilder`
- The quickstart example loads the canonical navmesh fixture pack, preprocesses
  it with `TRAStarBuilder`, and reports whether the oracle expectation matches
  the computed path.
- The curated map keeps `TRAStarBuilder` and the prepared navmesh builders as
  the endorsed navmesh entrypoints, and the quickstart demonstrates that
  prepared query path without opening new preprocessing families.

## Watch-only lanes
- `FieldDStar` (interpolated dynamic replanning) is still an active, watch-only
  lane. The quickstart suite mentions that lane separately so you can avoid
  presenting it as the settled default.

## Running the suite
```
cargo run --example quickstart_suite
```

Read the quickstart output first, then follow the catalog, capture, and stability
packets in the public-readiness chain for deeper next steps.

For candidate or promotion-lifecycle detail, use the lane specs in
[`docs/lanes/README.md`](docs/lanes/README.md) and shared policy in
[`docs/promotion/README.md`](docs/promotion/README.md).
