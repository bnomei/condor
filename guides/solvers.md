# Choose a solver and set search limits

[All guides](README.md) · [First grid search](../README.md#find-a-path-around-a-wall) · [API reference](https://docs.rs/condor-for-games)

Choose the map representation first. A tile search returns cells. An
any-angle search can cut across open space on that grid. Polygon and navmesh
searches use world coordinates and return a polyline.

## Enable only the features you need

The default `full` feature enables every family. For a grid-only game on
Rust 1.93 or newer, use this dependency in `Cargo.toml`:

```toml
[dependencies]
condor = { package = "condor-for-games", version = "0.7.2", default-features = false, features = ["grid"] }
```

| Feature | Enables | Includes |
| --- | --- | --- |
| `grid` | Tile maps, any-angle paths, replanning and multi-agent planning | No geometry features |
| `polygonal` | [Polygon obstacles and fixed-source queries](geometry.md#route-around-polygonal-obstacles) | No grid features |
| `navmesh` | Cells, portals, corridor routing and availability updates | `polygonal` |
| `polyanya` | [Exact online and prepared navmesh searches](geometry.md#cross-a-navmesh) | `navmesh`, `polygonal` |

Import from `condor` regardless of which features you enable. If a type is
missing, check the [manifest](../Cargo.toml) and [public exports](../src/lib.rs).
Enabling `navmesh` alone won't import `Polyanya`. Enabling `full` on 0.7.2
won't add the [checkout-only workflows](README.md#grid-workflows).

## Choose a grid solver

| Task | Start with | Alternatives |
| --- | --- | --- |
| Find a four-way route | `AStar` with `Pathfinder` | `Bfs` or `BidirectionalBfs` for hop counts. Compare `JumpPointSearch` in corridors and `RectangularSymmetryReduction` in rooms. |
| Minimize tile entry costs | `Dijkstra` with `Pathfinder` | `AStar` also handles weights and uses Manhattan distance to guide the search. |
| Replan after walls or prices change | `DStarLite` with `GridReplanner` | For a fixed depot and many starts, see [shared goals](reuse.md#route-many-orders-to-one-depot). |
| Move along straight lines between visible points | `Anya` with `AnyAnglePathfinder` | Compare `ThetaStar` and `LazyThetaStar` on the same [any-angle request](../examples/any_angle_pathfinding.rs). |
| Keep agents from colliding | `MapfStarterPlanner` with a `MapfProblem` | See [dispatch](dispatch.md) for schedules and closures. |

### Price a detour

For `Grid::try_from_rows` and `condor::grid!`, `#` blocks a tile, `.` costs
one and digits `1` to `9` set entry costs. The rows must have the same
nonzero width. The start is free. Here the four-step detour costs less than
the two steps through the middle tile:

```rust
use condor::{Dijkstra, Pathfinder, Point, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = condor::grid![".5.", "..."]?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
    assert_eq!(Dijkstra.search(&grid, trip)?.cost(), Some(4));
    Ok(())
}
```

For larger prices, use [`Grid::set_traversal_cost`](../examples/weighted_grid_pathfinding.rs).
Use `Grid::new` and `set_cell` when you already have tile data rather than text.

### Replan after closing a tile

Initialize `DStarLite` once. Send the replanner each change with `update_cell`
or `update_cost`, then call `replan`. Closing the middle tile here changes
the cheapest walk from two steps to four.

```rust
use condor::{Cell, DStarLite, Grid, GridReplanner, Point, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = Grid::new(3, 2)?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
    let mut planner = DStarLite::new();
    assert_eq!(planner.initialize(&grid, trip)?.cost(), Some(2));
    planner.update_cell(Point::new(1, 0), Cell::Blocked);
    assert_eq!(planner.replan()?.cost(), Some(4));
    Ok(())
}
```

## Limit a search

Online searches have no budget by default. Set `SearchBudget` on a
`SearchRequest`, `AnyAngleSearchRequest`, `PolygonSearchRequest` or
`NavmeshQuery` to limit expansions, elapsed time or both. Four expansions
cannot reach the opposite corner here. Treat the result as **unknown**.

```rust
use condor::{AStar, Grid, GridSearchError, Pathfinder, Point, SearchBudget, SearchRequest};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = Grid::new(20, 20)?;
    let limit = SearchBudget::max_expansions(4).with_max_duration(Duration::from_millis(5));
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(19, 19)).with_budget(limit);
    assert!(matches!(AStar.search(&grid, trip), Err(GridSearchError::BudgetExhausted(_))));
    Ok(())
}
```

| A* result | What to do |
| --- | --- |
| `Ok(result)` with `Some(path)` from `result.path()` | Use the path and its cost. |
| `Ok(result)` with `None` | The search completed without a route whose cost fits `usize`. Check connectivity and tile costs. |
| `InvalidStart` or `InvalidGoal` | Check bounds and walkability before retrying. |
| `BudgetExhausted` | Retry with more time or expansions if you need a definitive answer. |

Both completed `SearchOutcome` variants carry stats.
A visit can mean a cell or a jump stop, so compare visits within a solver.
Limit map dimensions yourself before allocation. A search budget doesn't
bound memory or replace the `PREPARED_ANY_ANGLE_*` build limits.

## Look up a recommendation in code

[`SolverPortfolio`](../src/solver_portfolio.rs) is a static catalog. It
doesn't inspect your map, enable features, run a solver or choose a fallback.
The [selection example](../examples/solver_selection.rs) shows how to use it.

```rust
use condor::{SolverPortfolio, SolverUseCase};

fn main() {
    let pick = SolverPortfolio::recommend(SolverUseCase::ExactNavmeshRouting);
    assert_eq!(pick.solver(), "Polyanya");
    assert_eq!(pick.integration_surface(), "NavmeshPathfinder");
}
```

`SolverPortfolio::catalog()` lists every `SolverPortfolioRecommendation`,
including its `SolverSurface` and `SolverRecommendationStatus`. `Watch`
marks `FieldDStar` for interpolated replanning as still evolving. For
integer tile changes, use `DStarLite`.
