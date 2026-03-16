# Condor

Condor is a Rust pathfinding library for comparing multiple algorithm families
across grid maps, weighted grids, exact polygonal scenes, and deterministic
navmesh fixtures.

It currently exposes public APIs for:

- grid search through the `Pathfinder` trait
- exact polygonal search through the `PolygonPathfinder` trait
- exact navmesh search through the `NavmeshPathfinder` trait
- repeated-query polygonal preprocessing through `ContinuousShortestPathMap`

## Current Algorithms

### Grid (`Pathfinder`)

- `Bfs`: unweighted baseline
- `AStar`: heuristic grid search
- `BidirectionalBfs`: two-frontier unweighted search
- `Dijkstra`: weighted-grid baseline
- `JumpPointSearch`: 4-way jump-point search
- `RectangularSymmetryReduction`: 4-way room/corridor specialist

### Exact Polygonal Scenes (`PolygonPathfinder`)

- `VisibilityGraph`: exact sparse-scene baseline
- `TopologicalFractureSearch`: exact continuous polygonal competitor

### Repeated-Query Polygonal

- `ContinuousShortestPathMap`: preprocess once, then answer many goals from the
  same source

### Exact Navmesh (`NavmeshPathfinder`)

- `Polyanya`: first exact navmesh algorithm on the current deterministic
  navmesh substrate

## Using The Library

The public API is split by problem model. Grid, polygonal, and navmesh
algorithms do not share one universal trait.

### Grid Example

```rust
use condor::{AStar, Cell, Grid, Pathfinder, Point, SearchRequest};

let mut grid = Grid::new(8, 8);
grid.set_cell(Point::new(3, 2), Cell::Blocked);
grid.set_cell(Point::new(3, 3), Cell::Blocked);
grid.set_cell(Point::new(3, 4), Cell::Blocked);

let pathfinder = AStar;
let result = pathfinder.search(
    &grid,
    SearchRequest::new(Point::new(0, 0), Point::new(7, 7)),
);

assert!(result.is_found());
println!("visited nodes: {}", result.stats.visited_nodes);
println!("path cost: {:?}", result.stats.path_cost);
```

For weighted grids, use the same API and set traversal costs on open cells:

```rust
use condor::{Dijkstra, Grid, Pathfinder, Point, SearchRequest};

let mut grid = Grid::new(4, 4);
grid.set_traversal_cost(Point::new(1, 0), 5);
grid.set_traversal_cost(Point::new(1, 1), 5);

let result = Dijkstra.search(
    &grid,
    SearchRequest::new(Point::new(0, 0), Point::new(3, 3)),
);

assert!(result.is_found());
```

### Exact Polygonal Example

```rust
use condor::{PolygonPathfinder, VisibilityGraph, load_polygon_scene_pack};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = load_polygon_scene_pack()?;
    let fixture = &pack.scenes[0];

    let pathfinder = VisibilityGraph;
    let result = pathfinder.search(&fixture.scene, fixture.request);

    assert!(result.is_found());
    println!("polygon cost: {:?}", result.stats.path_cost);
    Ok(())
}
```

### Repeated-Query Polygonal Example

This is a preprocess/query API, not another `PolygonPathfinder`.

```rust
use condor::{
    ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    load_polygon_scene_pack,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = load_polygon_scene_pack()?;
    let fixture = &pack.scenes[0];

    let map = ContinuousShortestPathMap.preprocess(&fixture.scene, fixture.request.start)?;
    let result = map.query(fixture.request.goal);

    assert!(result.is_found());
    Ok(())
}
```

### Exact Navmesh Example

```rust
use condor::{NavmeshFixtureOracle, NavmeshPathfinder, Polyanya, load_navmesh_fixture_pack};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = load_navmesh_fixture_pack()?;
    let fixture = &pack.fixtures[0];

    let pathfinder = Polyanya;
    let result = pathfinder.search(&fixture.navmesh, fixture.query);

    match &fixture.oracle {
        NavmeshFixtureOracle::ExactPath { .. } => assert!(result.is_found()),
        NavmeshFixtureOracle::NoPath => assert!(!result.is_found()),
    }

    println!("navmesh cost: {:?}", result.stats.path_cost);
    Ok(())
}
```

## Public API Entry Points

Most consumers will import from the crate root in [`src/lib.rs`](src/lib.rs):

- grid: `Grid`, `Point`, `SearchRequest`, `Pathfinder`
- polygonal: `Point2`, `PolygonScene`, `PolygonSearchRequest`, `PolygonPathfinder`
- navmesh: `Navmesh`, `NavmeshQuery`, `NavmeshPathfinder`
- recommendation facade: `SolverPortfolio`, `SolverUseCase`,
  `SolverPortfolioRecommendation`, `SolverSurface`
- algorithms: `Bfs`, `AStar`, `BidirectionalBfs`, `Dijkstra`,
  `JumpPointSearch`, `RectangularSymmetryReduction`, `VisibilityGraph`,
  `TopologicalFractureSearch`, `Polyanya`

## Best Current Picks

- For static unweighted grids, use `AStar`.
- For weighted grids, use `Dijkstra`.
- For dynamic grid replanning, use `DStarLite`.
- For any-angle grid paths, use `Anya`.
- For exact polygonal scenes, use `VisibilityGraph`.
- For repeated polygonal queries from one fixed source, use
  `ContinuousShortestPathMap`.
- For exact navmesh routing, use `TRAStarBuilder`.
- For interpolated dynamic replanning, watch `FieldDStar`; that lane is active
  but still expanding.

If you want one bounded API for these current picks instead of hand-maintaining
the mapping in your application, use `SolverPortfolio::recommend(...)`.

```rust
use condor::{SolverPortfolio, SolverUseCase};

let recommendation = SolverPortfolio::recommend(SolverUseCase::ExactNavmeshRouting);

assert_eq!(
    recommendation.solver_surface().public_entrypoint(),
    "TRAStarBuilder"
);
assert_eq!(
    recommendation.solver_surface().integration_surface(),
    "PreparedNavmeshBuilder"
);
```

For the canonical recommendation-to-usage bridge, see
[`docs/solver-portfolio-integration-guide-v0.md`](docs/solver-portfolio-integration-guide-v0.md)

For the current fixed-goal / moving-goal / partial-path / fallback interpolated
capture matrix, see
[`docs/interpolated-replanning-capture-catalog-v0.md`](docs/interpolated-replanning-capture-catalog-v0.md).

For one discovery surface over the current solver-portfolio and replanning
consumer packets, see
[`docs/consumer-surface-index-v0.md`](docs/consumer-surface-index-v0.md).
and the runnable example
[`examples/solver_portfolio_integration_guide.rs`](examples/solver_portfolio_integration_guide.rs).

If you need the full current recommendation matrix for tooling, docs, or other
consumer-facing surfaces, use `SolverPortfolio::catalog()`.

## Benchmarks And Reports

The Criterion benchmark target at [`benches/baseline.rs`](benches/baseline.rs)
currently covers:

- uniform grid benchmarks
- weighted grid benchmarks
- exact polygonal benchmarks

The report capture tool at
[`examples/capture_benchmark_report.rs`](examples/capture_benchmark_report.rs)
currently supports:

- `uniform`
- `weighted`
- `continuous`

Navmesh benchmarking exists as implemented API surface today, but it is not yet
wired into the benchmark/report pipeline.

## Useful Commands

- `cargo test`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo bench --bench baseline`
- `cargo run --example capture_benchmark_report -- uniform bfs`
- `cargo run --example capture_benchmark_report -- atlas astar`
- `cargo run --example capture_benchmark_report -- navmesh polyanya`
