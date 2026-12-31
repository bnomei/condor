# Condor

[![Crates.io Version](https://img.shields.io/crates/v/condor-for-games)](https://crates.io/crates/condor-for-games)
[![CI](https://img.shields.io/github/actions/workflow/status/bnomei/condor/ci.yml?branch=main)](https://github.com/bnomei/condor/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/bnomei/condor)](LICENSE)

Condor is a Rust pathfinding library for games. Find a route on a tile map,
around polygonal obstacles or across a navmesh. When the map changes,
you can replan a trip or check which agents need new orders.

[API reference](https://docs.rs/condor-for-games) · [Guides](guides/README.md) · [Runnable examples](examples/README.md)

![Path Lab showing A* routes through narrow doorways, with one agent’s steps and the playback timeline](guides/path-lab.png)

[Replay these 24 routes in Path Lab](guides/labs.md#replay-the-readme-map).

## Find a path around a wall

In a project using Rust 1.93 or newer, add the package under its library
name, `condor`:

```sh
cargo add condor-for-games --rename condor
```

Put this in `src/main.rs`. The start and goal are on the top row. Each `.`
costs one step to enter, and `#` blocks the direct route.

```rust
use condor::{AStar, Grid, Pathfinder, Point, SearchRequest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = Grid::try_from_rows(["..#..", "....."])?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(4, 0));
    let result = AStar.search(&grid, trip)?;

    match result.path() {
        Some(path) => println!("Cost: {}", path.cost()),
        None => println!("No path"),
    }
    Ok(())
}
```

Run `cargo run`. You should see `Cost: 6`: four steps right, one down and
one up. Replace `#` with `.` and run again. The cost drops to `4`.

## Choose a solver

| What does your game need? | Start with |
| --- | --- |
| Find a path on a grid | [`AStar`](examples/grid_pathfinding.rs) |
| Pay different costs to enter tiles | [`Dijkstra`](examples/weighted_grid_pathfinding.rs) |
| Replan as tiles change | [`DStarLite`](guides/solvers.md#replan-after-closing-a-tile) |
| Move at any angle across a grid | [`Anya`](examples/any_angle_pathfinding.rs) |
| Navigate around polygons | [`VisibilityGraph`](guides/geometry.md#route-around-polygonal-obstacles) |
| Find a shortest path across a navmesh | [`Polyanya`](guides/geometry.md#cross-a-navmesh) |

See [features and search limits](guides/solvers.md) for smaller builds,
search budgets and how to distinguish an interrupted search from a dead end.

## Explore the repository

The [grid workflow index](guides/README.md#grid-workflows) covers 24 APIs in
this checkout that aren't in the **0.7.2 release**. Use it to [reuse a map](guides/reuse.md),
[compare routes](guides/routes.md), [preview edits](guides/edits.md) or
[schedule couriers](guides/dispatch.md).

Try a map in [Path Lab](guides/labs.md#try-grid-previews-in-path-lab), [compare benchmarks](guides/benchmarks.md)
or read the [contributor guide](CONTRIBUTING.md) and [changelog](CHANGELOG.md).

[Discord](https://discordapp.com/users/bnomei) · [Support Condor](https://www.buymeacoffee.com/bnomei)
