# Reuse a grid across trips

[All guides](README.md) · [Choose a solver](solvers.md) · [Preview edits](edits.md)

For a single trip, use `AStar`. When trips share a map, choose what to
prepare based on what stays fixed. Include the cost of building and replacing
the data when you [compare performance](benchmarks.md).

| What stays fixed? | Prepare | Who owns the map? |
| --- | --- | --- |
| Static grid, any endpoints | [Static prepared grid](#prepare-a-static-snapshot) | The solver owns a snapshot. |
| Repeated rows or columns, any endpoints | [Terrain skeleton](#reuse-a-terrain-skeleton) | The view borrows your grid. |
| One depot on a fixed grid | [A* field](#route-many-orders-to-one-depot) | The field owns a snapshot. |
| One depot while the map changes | [Repairable field](#repair-routes-after-an-edit) | The field owns a snapshot you update. |
| One depot and a list of busy crossings | [Load split](#spread-orders-across-crossings) | The planner borrows your grid. |

All of these use `grid`. The static snapshot works on 0.7.2. The remaining
four need [the repository version](README.md#grid-workflows).

## Prepare a static snapshot

`StaticPreparedGridBuilder` copies the grid and delegates each query to A*.
Use it to separate build metadata from query `SearchStats` without assuming
a speedup. Compare `HPAStarBuilder` through the same `PreprocessedGridBuilder`
and `PreparedGridSearch` traits.

```rust
use condor::{
    Grid, Point, PreparedGridSearch, PreprocessedGridBuilder, SearchRequest,
    StaticPreparedGrid,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = Grid::new(8, 8)?;
    let prepared = StaticPreparedGrid::builder().preprocess(&grid)?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(7, 7));
    assert_eq!(prepared.search(trip)?.cost(), Some(14));
    assert_eq!(prepared.metadata().builder_name, "static-prepared-grid");
    Ok(())
}
```

Run the [snapshot example](../examples/preprocessed_grid.rs) with
`cargo run --example preprocessed_grid`. Expect `found=true builder=static-prepared-grid`.

## Reuse a terrain skeleton

Try `condor::TerrainSkeleton` when many trips cross the same rooms, lanes or
bands of equal tolls. Both endpoints can change. If every trip ends at one
depot, also consider [`CanonicalAStarField`](#route-many-orders-to-one-depot).

```rust
use condor::{Point, TerrainSkeleton};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let map = condor::grid![".........", "999999999", "........."]?;
    let terrain = TerrainSkeleton::new(&map);
    let start = Point::new(0, 0);
    assert_eq!(terrain.query(start, Point::new(8, 2))?.unwrap().cost(), 18);
    assert_eq!(terrain.query(start, Point::new(8, 0))?.unwrap().cost(), 8);
    Ok(())
}
```

The view borrows the grid and indexes changes in walls and prices on demand.
Finish using it before editing the map, then create a new view. Each query
returns the same owned `Path` as unlimited four-way `AStar`, including tied
steps and the cost of every cell entered after the start. `Ok(None)` means
no route fits `usize`, including disconnection. Blocked or out-of-bounds
endpoints give `GridSearchError`, start first.

**Keep `AStar` for short gate detours, scattered tolls, budgets or visit counts.**
Even a distant toll can break a run. Terrain can fall back to A* after paying
for the scan. Include the first query in comparisons: on the same 910 `arena2`
trips, a fresh view per trip took 4% longer than A* on x86-64 Linux and 11%
longer on Apple Silicon. Reusing a view for up to eight trips took 23% and
19% less time respectively. These are paired medians from 24 and 18 optimized
runs, not a minimum batch size or an automatic selection rule.

Run the [example](../examples/terrain_skeleton.rs) to compare exact walks with A*
and change a crossing toll. In [Path Lab](labs.md#try-grid-previews-in-path-lab),
press `S` to pick **Terrain Skeleton**
and `r` to run it. Each run shares one view across a level's agents. Terrain
omits visit counts. With `--budget`, the profile reports `budget_disclosure`
and the run is unbudgeted. Compare the two solver IDs headlessly:

```sh
cargo run --locked --no-default-features --features grid --example terrain_skeleton
for solver in grid-astar grid-terrain-skeleton; do
  cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk --run --solver "$solver" --level weighted-bands-48
done
```

## Route many orders to one depot

The shared-goal planners use four-way moves, charge on entry after a free
start and accept prices through `usize::MAX`. Use fresh `AStar` for a single
nearby trip, expansion counts or a search budget.

To keep [the exact walk A* would choose](../examples/canonical_astar_field.rs),
build `CanonicalAStarField::new(&grid, goal)?` once. Each `field.query(start)?`
returns an owned path with the same steps and price as uncapped A*, including
ties. `None` means disconnected or too expensive for `usize`. A blocked or
out-of-bounds goal fails at construction; a bad start fails at query time.
The field owns its snapshot. Editing or dropping the original grid leaves it
unchanged. Rebuild this static field for a new map or goal.
`FlowFieldBuilder` instead offers directions on unit-cost maps with its own
tie order.

## Repair routes after an edit

To [keep those walks current across edits](../examples/repairable_astar_field.rs),
build `RepairableAStarField::new(&grid, goal)?`. It owns a separate snapshot.
Pass each batch to `field.apply(&edits)?` as `(Point, Option<NonZeroUsize>)`
writes. `None` closes a cell, a positive toll opens or reprices it, and the
last write wins. One out-of-bounds point rejects the entire batch. Repairs
finish before `apply` returns and can rebuild the whole field. Compare with
rebuilding the static field when each edit redirects many routes.

The goal must stay in bounds but may start closed, close or reopen. Move it
by building a new field. `field.query(start)?` has the same steps, prices and
misses as fresh unlimited A*. It rejects a bad start before reporting a closed
goal. In the example, dropping a gate toll from 4 to 3 changes the patrol's
first step from right to left even though the fare stays at 8.

## Spread orders across crossings

To [spread deliveries among cheapest routes](../examples/load_split.rs), use
`LoadSplit::new(&grid, depot, &monitors)?`. It borrows the grid. Rebuild for
edits, another depot or a different watch list. Monitors and the depot must
be open. Duplicate monitors count once. A monitored start counts even though
it costs nothing to leave. The depot never counts toward load.

Pass `planner.dispatch(&orders)` a `BTreeMap<u64, Point>` keyed by order ID.
Give orders at the same start different IDs. Inserting an existing ID replaces
its start. `LoadSplitPlan::routes` lists one cheapest path per ID in ascending
order. Ties can differ from A*. For collision-free schedules, use [dispatch](dispatch.md).
An invalid start, a disconnected trip or a fare above `usize::MAX` rejects the
entire batch. `LoadSplitError` names the first failing ID in ascending order.
Fix the orders and retry on the same planner.

The example sends seven parcels across three watched crossings. Following A*
sends all seven through the middle. Load Split lowers `peak` to three while
keeping every fare at four. The `cut` contains the three crossings: every
cheapest walk uses at least one, and two per crossing would serve only six.
For any positive peak, more than `(peak - 1) * cut.len()` orders must touch
the cut on every cheapest walk. A zero peak has an empty cut, including for
an empty batch.
