# condor

[![Crates.io Version](https://img.shields.io/crates/v/condor-for-games)](https://crates.io/crates/condor-for-games)
[![CI](https://img.shields.io/github/actions/workflow/status/bnomei/condor/ci.yml?branch=main)](https://github.com/bnomei/condor/actions/workflows/ci.yml)
[![Crates.io Downloads](https://img.shields.io/crates/d/condor-for-games)](https://crates.io/crates/condor-for-games)
[![License](https://img.shields.io/github/license/bnomei/condor)](https://github.com/bnomei/condor/blob/main/LICENSE)
[![Discord](https://flat.badgen.net/badge/discord/bnomei?color=7289da&icon=discord&label)](https://discordapp.com/users/bnomei)
[![Buymecoffee](https://flat.badgen.net/badge/icon/donate?icon=buymeacoffee&color=FF813F&label)](https://www.buymeacoffee.com/bnomei)

Condor is a Rust pathfinding library for comparing multiple algorithm families
across grid maps, weighted grids, exact polygonal scenes, and deterministic
navmeshes.

It currently exposes public APIs for:

- grid search through the `Pathfinder` trait
- static grid preprocessing through `PreprocessedGridBuilder`
- [repeated four-way trips with `TerrainSkeleton`](#reuse-a-terrain-skeleton) in this checkout
- [grid editor previews and player choices](#grid-editor-workflows-checkout-only) in this checkout
- exact polygonal search through the `PolygonPathfinder` trait
- exact navmesh search with `Polyanya` through the `NavmeshPathfinder` trait
- repeated-query polygonal preprocessing through `ContinuousShortestPathMap`

The published `condor-for-games` package is the curated consumer facade. Its
Rust library name is `condor` (same idea as `cargo add condor-for-games --rename condor`).
The `core`, `geometry`, `grid`, and `navmesh` workspace crates own the
implementations. Root examples intentionally use the facade exactly as
downstream callers do.

## Condor and `pathfinding`

On a game map, Condor's basic grid solvers ran **2.3× to 8.2× faster** than
[`pathfinding`](https://crates.io/crates/pathfinding), the most downloaded Rust
pathfinding crate.

| Algorithm, 910 routes | `pathfinding` 4.18.0 | Condor 0.7.0 | Speedup |
|:---|---:|---:|---:|
| BFS | 424 ms | 52 ms | 8.2× |
| Bidirectional BFS | 292 ms | 44 ms | 6.6× |
| A* | 441 ms | 129 ms | 3.4× |
| Dijkstra, terrain costs 1 to 4 | 862 ms | 378 ms | 2.3× |

Condor only searches grids, so it can index cells directly. `pathfinding`
searches any graph you can describe and looks nodes up in a hash map. Both
crates returned routes of equal cost for every query.

The map is the 281×209 *Dragon Age* `arena2` map from the
[Moving AI benchmarks](https://movingai.com/benchmarks/grids.html), with 4-way
moves. Each time is the median of three runs on one Xeon core (Linux x86-64,
optimized Rust 1.100.1), without map setup. Run `just bench-competitors` to
repeat it.

## Current Algorithms

### Grid (`Pathfinder`)

- `Bfs`: unweighted baseline
- `AStar`: heuristic grid search
- `BidirectionalBfs`: two-frontier unweighted search
- `Dijkstra`: weighted-grid baseline
- `JumpPointSearch`: 4-way jump-point search
- `RectangularSymmetryReduction`: 4-way room/corridor specialist

### Preprocessed Static Grid (`PreprocessedGridBuilder`)

- `StaticPreparedGridBuilder`: build-once/query-many contract proof that owns a
  grid snapshot and delegates queries to A*

### Repeated terrain queries (checkout only)

- [`TerrainSkeleton`](#reuse-a-terrain-skeleton): borrow a static grid and reuse
  runs of identical rows and columns across trips with different endpoints.

### Grid editor workflows (checkout only)

These `grid` APIs answer different questions. Choose `AStar` for an ordinary
trip. The workflows below are available in source, ahead of a release.

| Question | Use |
| --- | --- |
| How many walks tie at the cheapest price? | [`ShortestPathCount`](#count-and-play-cheapest-walks) without storing walks |
| Which of those walks can I play? | [`AllOptimalPaths`](#count-and-play-cheapest-walks) for a deterministic prefix |
| Which exact fares can I spend without revisiting a tile? | [`FareMenu`](#count-routes-by-exact-fare) for the minimum through eight credits more |
| Which routes could a patrol take, including more expensive ones? | [`YenKShortest`](#rank-patrols) for up to `k` loopless routes |
| Which cheapest choices remain after grouping corner swaps? | [`RouteClasses`](#browse-cheapest-route-classes) for many starts and one goal |
| Which bookings must pause while I edit a delivery route? | [`RouteEdit`](#pause-bookings-during-a-route-edit) for two fixed walks and changing bookings |
| Can I arrive exactly two turns later without repeating a tile? | [`TwoStepDetours`](#take-a-two-step-detour) for one unit-cost trip |
| How few direction changes can I afford? | [`TurnBudget`](#spend-fewer-turns) for one trip and many wallets |
| Which two routes should I print before a gate jams? | [`BackupRoutes`](#print-two-backup-routes) for a minimum combined fare with an optional ceiling per route |
| Which single gates or pairs would eliminate every cheapest route? | [`DoorCuts::find`](#plan-door-repairs) for one trip and a list of open gates |
| Which route will A* take if several gates change? | [`DoorAtlas`](#preview-one-trip-in-a-game-editor) for one trip and a fixed list of gates |
| Which tile will A* expand fifth? Will it finish within five visits? | [`DoorVisits`](#inspect-the-expansion-order-after-door-edits) for one trip with up to eight gates |
| What would this road or wall stroke cost? | [`EditBand`](#preview-one-trip-in-a-game-editor) for independent edits on one trip |
| Can the player still pass a tower on their chosen side at the best price? | [`RoutePins`](#keep-player-choices-or-check-a-toll) for one directed trip |
| Will a new price change anyone’s A* route to the depot? | [`TollWindows`](#keep-player-choices-or-check-a-toll) for all starts and one goal |
| Which exact A* walks lead to one depot? | [`CanonicalAStarField`](#route-many-orders-to-one-depot) for many starts on a static weighted map |
| Which walks should I issue after each batch of edits? | [`RepairableAStarField`](#route-many-orders-to-one-depot) for a fixed depot on a changing map |
| Can we spread deliveries without charging more? | [`LoadSplit`](#route-many-orders-to-one-depot) for a batch and a set of watched tiles |
| When can a courier spawn without moving anyone else? | [`DepartureWindows`](#choose-a-spawn-around-fixed-traffic) for earliest arrivals and playable paths |
| Who needs new orders after one tile closes? | [`reroute_after_closure`](#reroute-the-fewest-couriers) for a named plan and a deadline |
| Which interchangeable bay should each courier use? | [`MapfTargetAssignment`](#assign-interchangeable-bays) for a minimum hop count |
| Which bays need one extra tick? | [`BayDelays`](#reschedule-bay-deadlines) for a collision-free schedule at minimum movement |
| Which stops can I skip without adding a new bend? | [`shortcut_waypoints`](#skip-optional-waypoints-in-order) for an ordered route of grid vertices |

Try [grid previews](#try-grid-previews-in-path-lab),
[interchangeable bays](#try-interchangeable-bays-in-path-lab),
[a closure](#try-a-closure-in-path-lab) or
[waypoint shortcuts](#try-waypoint-shortcuts-in-path-lab) in Path Lab.

### Exact Polygonal Scenes (`PolygonPathfinder`)

- `VisibilityGraph`: exact sparse-scene baseline
- `TopologicalFractureSearch`: exact continuous polygonal competitor

### Repeated-Query Polygonal

- `ContinuousShortestPathMap`: preprocess once, then answer many goals from the
  same source

### Navmesh Routing (`NavmeshPathfinder` / `PreparedNavmeshBuilder`)

- `Polyanya`: native shortest-path search through the portals of a planar
  mesh of convex cells with non-overlapping interiors
- `PolyanyaBuilder`: reuse cell bounds, connected components and portal
  adjacency for exact searches on the same mesh
- `ChannelSearch`: static corridor-search navmesh competitor
- `TAStar`: tactical online navmesh route search
- `TRAStarBuilder`: prepare once for repeated queries on the same mesh. A
  shortest path within the chosen corridor need not be globally shortest.

### Dynamic Navmesh Availability

- `DynamicNavmeshState`: bounded cell and portal availability updates over an
  existing navmesh, with materialized static snapshots for raw query and
  prepared rebuild

## Using The Library

The public API is split by problem model. Grid, polygonal, and navmesh
algorithms do not share one universal trait.

### Add Condor

The Cargo package is `condor-for-games`; its Rust library is `condor`. Add it
with a rename so application code imports `condor::{...}`:

```bash
cargo add condor-for-games --rename condor
```

Or in `Cargo.toml` for a grid-only surface:

```toml
[dependencies]
condor = { package = "condor-for-games", version = "0.7.2", default-features = false, features = ["grid"] }
```

Then import the curated public API from `condor`:

```rust
use condor::{AStar, Grid, Pathfinder};
```

Omit the feature settings when you want the default complete public surface.
Application code should depend on the facade as `condor`, not directly on
implementation crates such as `condor-pathfinding-grid`.

### How the workspace is organized

`condor` is the public facade. Grid, continuous geometry, and navmesh runtime
implementations live in their owner crates behind that facade; their types are
re-exported without becoming separate consumer APIs. Private support packages
own correctness corpora (`condor-harness`), benchmark/capture evidence
(`condor-bench`), and the read-only developer catalog (`condor-lab`).

This keeps application imports stable while keeping fixtures and generated
evidence out of the published API. Contributor ownership, package-edge rules,
and validation routes are in [CONTRIBUTING.md](CONTRIBUTING.md).

### Search budgets

Online pathfinders accept an optional [`SearchBudget`](https://docs.rs/condor-for-games) on
each request/query (`SearchRequest`, `AnyAngleSearchRequest`, `PolygonSearchRequest`,
`NavmeshQuery`). Default is unlimited. When a budget is exhausted the solver returns a
domain `Err(…BudgetExhausted…)` — that is a hard stop, **not** a proof of unreachability
(`Ok(NoPath)`). Hosts that embed Condor on untrusted maps should still set map-size limits
outside the library; prepared any-angle preprocess budgets remain separate fail-closed
build caps (`PREPARED_ANY_ANGLE_*`).

```rust
use condor::{AStar, Grid, Pathfinder, Point, SearchBudget, SearchRequest};
use std::time::Duration;

let grid = Grid::new(32, 32).expect("grid dimensions are valid");
let request = SearchRequest::new(Point::new(0, 0), Point::new(31, 31))
    .with_budget(
        SearchBudget::max_expansions(64)
            .with_max_duration(Duration::from_millis(5)),
    );
let _ = AStar.search(&grid, request);
```

### Grid Example

```rust
use condor::{AStar, Cell, Grid, Pathfinder, Point, SearchRequest};

let mut grid = Grid::new(8, 8).expect("grid dimensions are valid");
for point in [Point::new(3, 2), Point::new(3, 3), Point::new(3, 4)] {
    grid.set_cell(point, Cell::Blocked)
        .expect("point is in bounds");
}

let pathfinder = AStar;
let result = pathfinder.search(
    &grid,
    SearchRequest::new(Point::new(0, 0), Point::new(7, 7)),
).expect("request endpoints are valid");

assert!(result.is_found());
println!("visited nodes: {}", result.stats().visited_nodes);
println!("path cost: {:?}", result.cost());
```

For compact literal maps, `grid!` delegates to the same validated row parser as
`Grid::try_from_rows`:

```rust
let grid = condor::grid![
    ".....",
    "..#..",
    ".3...",
].expect("grid literal is valid");
```

### Preprocessed Grid Example

This is a preprocess/query API for repeated static-grid requests. The starter
baseline records build metadata separately from query `SearchStats` and does
not claim acceleration. `HPAStarBuilder` is also exposed through the same
neutral contract as the first concrete prepared-grid consumer.

```rust
use condor::{
    Grid, Point, PreparedGridSearch, PreprocessedGridBuilder, SearchRequest,
    StaticPreparedGrid,
};

let grid = Grid::new(8, 8).expect("grid dimensions are valid");
let prepared = StaticPreparedGrid::builder()
    .preprocess(&grid)
    .expect("grid should preprocess");
let result = prepared
    .search(SearchRequest::new(Point::new(0, 0), Point::new(7, 7)))
    .expect("request endpoints are valid");

assert!(result.is_found());
assert_eq!(prepared.metadata().builder_name, "static-prepared-grid");
```

Run `cargo run -p condor-bench --example capture_preprocessed_grid_report` to emit
`target/condor/reports/static-prepared-grid-foundation-v0.json`. The
report labels the pass-through baseline and HPA* consumer lanes separately.

For weighted grids, use the same API and set traversal costs on open cells:

```rust
use condor::{Dijkstra, Grid, Pathfinder, Point, SearchRequest};

let mut grid = Grid::new(4, 4).expect("grid dimensions are valid");
grid
    .set_traversal_cost(Point::new(1, 0), 5)
    .expect("traversal cost is positive");
grid
    .set_traversal_cost(Point::new(1, 1), 5)
    .expect("traversal cost is positive");

let result = Dijkstra.search(
    &grid,
    SearchRequest::new(Point::new(0, 0), Point::new(3, 3)),
).expect("request endpoints are valid");

assert!(result.is_found());
```

### Reuse a terrain skeleton

Try `condor::TerrainSkeleton` when many trips cross the same rooms, lanes or
bands of equal tolls. Both endpoints can change. If every trip ends at one
depot, also consider [`CanonicalAStarField`](#route-many-orders-to-one-depot).
Both are available with `grid` in this checkout, ahead of a release.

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

**Keep A* for short gate detours, scattered tolls, budgets or visit counts.**
Even a distant toll can break a run. Terrain can fall back to A* after paying
for the scan. Include the first query in comparisons: on the same 910 `arena2`
trips, a fresh view per trip took 4% longer than A* on x86-64 Linux and 11%
longer on Apple Silicon. Reusing a view for up to eight trips took 23% and
19% less time respectively. These are paired medians from 24 and 18 optimized
runs, not a minimum batch size or an automatic selection rule.

Run the [example](examples/terrain_skeleton.rs) to compare exact walks with A*
and change a crossing toll. In Path Lab, press `S` to pick **Terrain Skeleton**
and `r` to run it. Each run shares one view across a level's agents. Terrain
omits visit counts. With `--budget`, the profile reports `budget_disclosure`
and the run is unbudgeted. Compare the two solver IDs headlessly:

```sh
cargo run --locked --no-default-features --features grid --example terrain_skeleton
for solver in grid-astar grid-terrain-skeleton; do
  cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk --run --solver "$solver" --level weighted-bands-48
done
```

### Count and play cheapest walks

In [the escape example](examples/count_escapes.rs), the bridge costs three
and the tunnel takes three unit steps before the exit. Both walks cost four.
Raising the bridge toll to four leaves one cheapest escape. Count individual
point sequences with `ShortestPathCount`, or ask `AllOptimalPaths` for walks
to play. These are explicit `grid` queries in this checkout. Neither changes
automatic solver selection.

```rust
use condor::{AllOptimalPaths, Point, SearchRequest, ShortestPathCount};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let map = condor::grid!["93.", "..."]?;
    let trip = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
    let total = ShortestPathCount.count(&map, trip)?;
    let preview = AllOptimalPaths { max_paths: 1 }.enumerate(&map, trip)?;
    assert_eq!(total.path().unwrap().paths, 2);
    assert_eq!(preview.path().unwrap()[0].cost(), 4);
    Ok(())
}
```

Both calls move in four directions and charge each entered tile, including
the goal but excluding the start. `usize::MAX` is a valid price. A blocked
or out-of-bounds endpoint is an error. A disconnected trip or one with only
overflowing prices gives `NoPath`. Rerun after editing the grid.

`count` returns `OptimalPathCount { cost, paths }` in the found outcome.
`paths` is exact below `u64::MAX`. At that value it means **at least** that
many: additions saturate, so a larger total looks like an exact maximum.
Corner swaps count separately. The [warehouse](#browse-cheapest-route-classes)
has 18 cheapest walks but only two `RouteClasses` choices.

`enumerate` walks backward depth first from the goal. It tries predecessors
in `+y`, `-y`, `+x`, `-x` order and returns each `Path` from start to goal.
Increasing `max_paths` preserves the prefix. A list shorter than the cap is
complete. At the cap, compare its length with `paths` on the same trip:
an equal exact count confirms completeness, and a larger count means more
walks remain. The [courier example](examples/courier_walks.rs) does this.
For one route use `Dijkstra`; to include pricier routes use `YenKShortest`.

After validation, `max_paths: 0` returns `NoPath` with zero visits even when
staying put. Otherwise a stationary trip costs zero and returns one walk
with one visit, ignoring budgets. Moving trips count cells settled by price
then row-major index through the goal or until the frontier empties. A goal
at the expansion limit succeeds. Any other cell at the limit stops the
search, including the first visit with a limit of zero or one.

Keep the cap small (default 64). Both calls need grid-sized storage, and
each returned walk owns its points. Output adds no visits but still checks
the request deadline. `SearchBudget` guarantees neither a memory ceiling nor
a hard return time. A failed reservation gives `GridSearchError::Capacity`;
budget exhaustion gives `GridSearchError::BudgetExhausted`. Neither returns
partial results.

[Try both queries in Path Lab](#try-grid-previews-in-path-lab). Condor Lab
lists both examples under **Consumer Surfaces**. Run them from the checkout:

```sh
cargo run --locked --no-default-features --features grid --example count_escapes
cargo run --locked --no-default-features --features grid --example courier_walks
```

### Count routes by exact fare

A courier must spend an eight-credit voucher exactly. In the
[fare example](examples/exact_fares.rs), travel from top left to bottom right
on `112 / 212 / 231`. Raise just the bottom-left toll from 2 to 3, giving
`112 / 212 / 331`. The first three counts stay the same, but the only
eight-credit route (down, down, right, right) now costs nine.

| Fare | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 1 | 3 | 1 | 1 | 1 | 2 | 1 | 0 | 0 |
| After | 1 | 3 | 1 | 0 | 2 | 1 | 1 | 1 | 0 |

```rust
use condor::{FareCount, FareLimits, FareMenu, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let grid = condor::grid!["112", "212", "231"]?;
    let limits = FareLimits { scratch_bytes: 1 << 20, work: 100_000 };
    let trip = FareMenu::count(&grid, Point::new(0, 0), Point::new(2, 2), 2, limits)?;
    let menu = trip.expect("the corners connect");
    assert_eq!(menu.cheapest, 5);
    assert_eq!(menu.routes[1], FareCount::AboveCap); // Three routes cost six.
    assert_eq!(menu.routes[3], FareCount::Exact(1)); // One costs eight.
    assert_eq!(menu.routes[5], FareCount::Exact(2)); // Equality stays exact.
    Ok(())
}
```

`FareMenu::count` counts ordered four-way routes. No tile can repeat. The
start is free and every entered tile costs its positive toll, including the
goal. `routes[i]` counts exactly `cheapest + i as u128` for `i` from 0 to 8.
Keep fares in `u128`: even the minimum can exceed `usize::MAX`. Each count
is exact through the inclusive `u128` cap. `AboveCap` means strictly more,
even at `u128::MAX`. With cap zero, every available fare reads `AboveCap`.
Only `Exact(0)` rules a fare out.

`Ok(None)` proves disconnection. `FareError::Endpoint` identifies a blocked
or out-of-bounds start or goal before either limit applies. Staying put gives
one zero-cost route for one work unit and no heap storage. For a moving trip:

- `scratch_bytes` limits live heap bytes requested by the query. It includes
  whole-grid tables and room for old and replacement rows during growth,
  even if growth could happen in place. It excludes the grid, stack and
  allocator overhead. Insufficient space or a failed reservation gives `Storage`.
- `work` charges one unit per reverse queue pop and per local route prefix
  explored, including single tiles. Exhaustion gives `Work`. Setup and table
  scans still cost time. Lowering the count cap does not reduce the search.

Run this `grid` query explicitly in an editor. Open boards can take too long
for a frame. On refusal show no fares. Retry from scratch with a larger
allowance if resources permit, and discard the menu after any edit. Prefer
`ShortestPathCount` for the cheapest count alone when `usize` prices and
saturating `u64` counts suffice. For playable routes use `YenKShortest`, or
`TwoStepDetours` for exactly two extra steps on a unit grid.

In Condor Lab, open **Consumer Surfaces → FareMenu** for the example and
comparison commands. In [Path Lab](#try-grid-previews-in-path-lab), use
`fares 0` to see which prices remain possible on your map.

```sh
cargo run --locked --no-default-features --features grid --example exact_fares
```

### Rank patrols

The [patrol example](examples/patrol_routes.rs) ranks two cheap streets and
a shorter, pricier crossing. `YenKShortest` needs only `grid` in this checkout
and is absent from `condor-for-games` 0.7.2. Trips move in four directions
and pay for each cell after the free start. Rerun after edits.

```rust
use condor::{Point, SearchRequest, YenKShortest};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let town = condor::grid!["...", ".5.", "..."]?;
    let (start, goal) = (Point::new(0, 1), Point::new(2, 1));
    let routes = YenKShortest { k: 3 }.k_shortest(&town, SearchRequest::new(start, goal))?;
    let paths = routes.path().unwrap();
    assert_eq!([paths[0].cost(), paths[1].cost(), paths[2].cost()], [4, 4, 6]);
    Ok(())
}
```

`YenKShortest` returns up to `k` distinct loopless paths (default 3) in
nondecreasing price order. They may overlap. The first matches unlimited
`Dijkstra` in steps and price. Ties are deterministic without a global
lexicographic order. Exactly `usize::MAX` fits; larger prices are skipped.
`NoPath` means no representable route, except that `k = 0` validates the
endpoints and returns `NoPath` with zero visits even on a connected map.
For positive `k`, staying put costs zero and counts one visit without a budget check.

Keep `k` small. One `SearchBudget` covers the whole search, counting reused
forks again. Only a goal that finishes the request wins at the cap. Invalid
endpoints or exhaustion return `GridSearchError` without partial paths.
`visited_nodes` stops growing at `usize::MAX`: that value means at least
that many visits. This does not stop an unlimited search, relax a deadline
or round a route price. An explicit expansion limit, even `usize::MAX`,
still applies. A moving trip counts one visit before checking a zero cap.
The budget does not bound memory or total call time.

```sh
cargo run --locked --no-default-features --features grid --example patrol_routes
```

A short list alone cannot tell you whether closing two gates eliminates
every cheapest route. Use `DoorCuts` for that question.

### Browse cheapest route classes

In the [warehouse](examples/route_classes.rs), a cart at `(0,1)` must reach
the dock at `(8,1)` around a row of shelves. It can leave the middle row in
three columns, pass above or below, and return in three columns. All 18 walks
cost 12. **Two choices** remain if the player only cares about corner swaps.

A swap replaces a two-step turn around a unit square with the other corner
when its middle tile is open and equally priced. A class groups cheapest
walks connected by any number of these swaps. Each representative has no
swappable clockwise turn (rows increase downward). Different classes can
share tiles or even the same physical aisle. Use `YenKShortest` instead to
keep individual walks and include pricier routes.

`RouteClasses::build(&grid, goal)?` borrows a four-way grid and prepares all
starts. Entry tolls exclude the start. `menu.count(start)?` gives a
`RouteClassCount { cost, classes }`. Starting at the goal gives one choice
at cost zero. Blocked or out-of-bounds endpoints return
`RouteClassError::Endpoint` with the original `GridSearchError`.
Both queries give `None` for disconnection or a price above `usize::MAX`.

`menu.select(start, rank)?` returns an owned `Path` or `None` outside the
reported count. Ranks start at zero in lexicographic `(x, y)` point order:
left, up, down, right. In the warehouse the lower route comes first. The
count saturates at `u64::MAX`, so that value is a lower bound and the last
possible rank is `u64::MAX - 1`. Rebuild after edits or a goal change.

The index needs labels for every cell and extra space for large counts.
If either the index or a selected path cannot fit, the operation returns
`RouteClassError::Capacity`. You can retry selection on the same index.
Endpoint checks come first. Counting and out-of-range ranks never allocate.

```sh
cargo run --locked --no-default-features --features grid --example route_classes
```

### Pause bookings during a route edit

In the [market](examples/route_clearance.rs), number the stalls by row:
`012 / 345 / 678`. A courier wants to change `DDRR` to `RRDD`. **Both walks
are clear, yet tickets 10, 20 and 30 must pause for four edits.** The first
edit alone sends the courier through the center at tick two.

| Ticket | What it forbids the courier to do | Action |
| --- | --- | --- |
| 10 | Leave 3 for 4 at tick 1 or 4 for 7 at tick 2 | Pause |
| 20 | Leave 1 for 4 at tick 1 or 4 for 5 at tick 2 | Pause |
| 30 | Occupy 4 at tick 2, booked twice | Pause once |
| 40 | Leave 4 for 3 at tick 1 or occupy 4 at tick 5 | Leave active |

`RouteEdit::prepare(&grid, &original, &replacement, limits)?` borrows two
nonempty slices of `Point` on a fixed positive-cost four-way grid. Neither
walk needs to be cheapest. Each edit swaps two consecutive perpendicular
steps. The opposite corner must be open, unused on the current walk and
priced like the corner it replaces. A walk cannot wait or revisit a cell.

Each `Booking { ticket, tick, block }` names an ID and a **walk index**,
starting at zero. `BookingBlock::Cell(p)` forbids occupancy at that tick.
`BookingBlock::Step(p, q)` forbids departure from `p` to `q` then. To block
a head-on swap, reverse the other actor's step. Book its cells separately.
The courier parks at the goal forever. To model another actor holding a
cell, book each tick from the hold through arrival under one ID, or just
the first held tick if it starts later.

Call `pair.clearance(&bookings)?` with a fresh complete batch. `original`
and `replacement` list all ticket IDs hit on each walk. An ID can appear
in both. `required` includes both sets and all unavoidable intermediate
hits. Each list is sorted and unique. Every script needs those pauses,
and they suffice for **every shortest script**. Longer scripts can hit
more tickets. Condor checks discrete walks, not animation or live traffic.

`edits` gives the minimum count. For playback, obtain `pair.script()?`
before pausing anything. Pause every record under each required ID. On a
copy of the original, replace the cell at each returned index with the
other common neighbor of its two flanks. One order is `2, 3, 1, 2`:
`DDRR → DRDR → DRRD → RDRD → RRDD`. Restore the tickets you paused except
those in `replacement`. Here you can restore all three. If bookings change,
query again. If either walk or the grid changes, prepare again.

`RouteEditLimits { ranks: 5, edits: 4, bookings: 8 }` fits this example
exactly. The inclusive limits count cells per walk including the start,
edits even without playback, and records per batch including duplicates.
They do not bound bytes or elapsed time. Preparation uses linear space in
walk length but can take quadratic time. Queries store hits before removing
duplicates. Playback needs linear scratch plus one `usize` per edit.

`RouteEditError::InvalidRoute` and `InvalidBooking` mean bad input. Only
`DifferentClass` proves that no edits can connect the walks, even without
bookings. `Limit` can precede validation or that proof. Prepare again with
larger limits if affordable. `DistanceOverflow` means the edit count bound
exceeds `usize::MAX`. `Capacity` means storage could not be reserved, even
for a script whose count fits. No error gives a partial answer. After a
failed query or playback, retry on the same pair when resources allow.

```sh
cargo run --locked --no-default-features --features grid --example route_clearance
```

### Take a two-step detour

The [ferry](examples/two_step_detours.rs) leaves on turn four. The shortest
crossing takes two moves, but each floe can be used only once. On a 3×2 ice
sheet from `(0,0)` to `(2,0)` the legal four-move crossings are `RDRU`,
`DRRU` and `DRUR`, in that order.

`TwoStepDetours::build(&grid, start, goal, cap)?` borrows one grid for one
trip. `DetourError` reports invalid endpoints first, then weighted grids or
index capacity failure. Every open cell must cost one. `Ok(None)` means
disconnected. A connected pair can have no detours, including coincident
endpoints. Each walk takes `index.optimum() + 2` moves without repeating a
tile. Ranks start at zero in **left, right, up, down** move order.

- `Some(k)` admits ranks below `k`. `index.count()` returns `DetourCount`
  with `value` limited to `k` or `u64::MAX` and `clipped` true only for
  strict excess. With `Some(0)`, `clipped` tells you whether any detour exists.
- `None` allows every `u64` rank. When the count exceeds `u64::MAX`, rank
  `u64::MAX` is selectable with `None` but excluded by `Some(u64::MAX)`.
- `index.select(rank)` gives `Ok(Some(path))` or `Ok(None)` for absent or
  excluded ranks. On `TryReserveError`, free space and retry on the same index.
- `index.rank(&points)` checks the entire walk including both endpoints.
  `DetourRank::At(rank)` identifies it. `OutsideCap` means valid but beyond
  the prefix or rank range. A malformed suffix still gives `Invalid`.

Both indexes use `grid` alone in this checkout. Neither limits search work
or memory by rank. Rebuild after edits and identify the walk again: a legal
walk can move to a different rank.

```sh
cargo run --locked --no-default-features --features grid --example two_step_detours
```

### Spend fewer turns

The [fruit cart](examples/turn_budget.rs) travels from `(0,0)` to `(3,0)`
on `1161/2112`. Each digit prices entry into that cell.
The start is free. A bend is a change of direction between four-way steps.
The driver wants the fewest bends within the wallet, then the lowest fare.

| Coins available | Drive | Fare | Bends |
| --- | --- | ---: | ---: |
| Below 6 | Wait | | |
| 6 | `RDRRU` | 6 | 3 |
| 7 | `DRRRU` | 7 | 2 |
| 8 or more | `RRR` | 8 | 0 |

A fixed fee per bend misses the middle choice. To match or beat the 6-coin
walk it needs a fee of at least 1, but to compete with the straight walk
it needs a fee of at most ½.

`TurnBudget::build(&grid, start, goal, label_limit)?` borrows the grid.
`menu.breakpoints()` yields `(fare, bends)` in increasing fare order.
`menu.route(wallet)?` selects the last affordable threshold and returns an
owned `Path`. Staying put gives `(0, 0)`. Exactly `usize::MAX` fits. A
disconnected or more expensive trip has an empty menu. `Ok(None)` means no
route fits this wallet. Ties on both criteria have no fixed step order.

Preparation scans straight runs for all wallets. It needs space for cells
and search labels. Even the retained winning routes can take quadratic
space. Reuse the menu when the wallet changes: selection takes logarithmic
time in the threshold count plus linear time to build the path. A miss needs
no allocation. Rebuild for a new trip or after editing walls or prices.

`TurnBudgetError::Endpoint` comes before the cap check. Count the seed and
each improved cell per straight-run count, including goals. Zero always
refuses a valid trip. `LabelLimit` stops preparation without a partial menu.
The cap bounds neither time nor bytes. `Capacity` reports a failed reservation;
if playback fails, free space and retry on the same menu.

```sh
cargo run --locked --no-default-features --features grid --example turn_budget -- 7
```

### Print two backup routes

In the [courier yard](examples/backup_routes.rs) `7A5/4A2`, each `A` is an
open gate priced at 1. From top left to bottom right, `RDR` costs 4 but
uses both gates. Fixing that route first leaves no backup. Print `DRR` for
7 and `RRD` for 8 instead. The **minimum combined fare is 15**. If the north
gate jams, play `DRR` without searching again.

`BackupRoutes::find(&grid, start, goal, &doors)?` returns two owned four-way
walks in `routes`, their matching `fares` and the `total`. Both fares and
the sum are `u128`. Each walk pays for every entry after its free start.
Only listed doors are exclusive. Shared floor is charged twice, and both
walks can be identical if they avoid the doors. Staying put costs zero twice.
`Ok(None)` proves that no pair works, even if a single route exists.

As with `DoorCuts`, pass a slice of distinct open points off both endpoints.
An empty list is fine. `BackupRoutesError::Endpoint` checks start then goal.
The first bad zero-based offset gives `InvalidDoor` (outside), `EndpointDoor`,
`UnavailableDoor` (blocked) or `DuplicateDoor`. `Capacity` reports a failed
reservation, including for the door marks before validating the list.

`YenKShortest` can return two routes sharing a gate. `DoorCuts` tells you
which closures raise the cheapest price. Neither plans the two cards together.
The pair has no promised order, tie choice, collision
avoidance or protection against two failures. Recompute for a changed map,
trip or door list. Both this query and `TurnBudget` need only `grid` in this
checkout and are absent from the 0.7.2 release.

If each ticket has its own wallet, use
`BackupRoutes::find_capped(&grid, start, goal, &doors, ceiling, node_limit)?`.
It minimizes the total among pairs where **both fares are at most `ceiling`**
(`u128`). Zero buys only a stationary trip. On the Ferry map `1866/8112/3591`,
travel from cell 0 to 11 with doors 4, 5, 6, 7, 8 and 10 (row-major from zero).
At 24, rejecting the uncapped pair misses a solution. Choosing the pair with
the lowest worst fare costs one coin extra.

| Ceiling per ticket | Fares | Minimum total |
| ---: | ---: | ---: |
| 22 | No pair | |
| 23 | 20 + 23 | 43 |
| 24 | 18 + 24 | 42 |
| 26 | 13 + 26 | 39 |

Set `node_limit` (`usize`) to bound the work. Each node runs up to two
shortest-path searches with different doors forbidden. The root counts even
when staying put. With `k` doors the search can take `2^k` nodes and uses
space linear in the grid size. After validation, zero nodes or exhaustion
before proof returns `BackupRoutesError::NodeLimit`, even if the search found
a playable pair. Retry from scratch with a larger allowance. Only `Ok(None)`
rules out an affordable pair. Use `find` when there is no ceiling.

```sh
cargo run --locked --no-default-features --features grid --example backup_routes -- south
cargo run --locked --no-default-features --features grid --example backup_routes -- ferry
```

### Plan door repairs

`DoorCuts` needs only `grid` in this checkout. It is absent from
`condor-for-games` 0.7.2. Trips move in four directions and pay for entering
each cell after the free start. Rerun after edits or endpoint changes. Keep
using `AStar` for an ordinary trip.

```rust
use condor::{DoorCuts, Point};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let town = condor::grid!["...", ".5.", "..."]?;
    let (start, goal) = (Point::new(0, 1), Point::new(2, 1));
    let doors = [Point::new(1, 2), Point::new(1, 0)];
    let cuts = DoorCuts::find(&town, start, goal, &doors, 1)?.unwrap();
    assert_eq!(cuts.price, 4);
    assert!(cuts.singles.is_empty());
    assert_eq!(cuts.pairs, [[0, 1]]);
    Ok(())
}
```

The courier can take either street for 4 coins.
Closing both gates forces a 6-coin crossing.
[Try Door Pairs in Path Lab](#try-grid-previews-in-path-lab).

For [door repairs](examples/door_cuts.rs), `DoorCuts::find` considers every
cheapest route. Each reported closure independently raises the original
`u128` price or disconnects the trip. It gives no replacement price.
`Ok(None)` means the original trip was disconnected. Empty lists in `Some`
mean the trip exists but no listed single or pair destroys that price.

Supply distinct open cells other than the endpoints. Keep their order:
`singles` lists zero-based offsets in increasing order. Each pair `[i, j]`
has `i < j` and neither member suffices alone. The pairs follow sweep order,
not sorted order. Recompute if the list changes. `DoorCutsError` distinguishes
bad endpoints, the first invalid or duplicate door offset, `PairLimit` and
`Capacity`. The last argument caps pair count only. Even zero allows singles,
but one excess pair refuses the entire answer. There is no time or memory cap.

```sh
cargo run --locked --no-default-features --features grid --example door_cuts
```

### Preview one trip in a game editor

**Checkout only:** the released `condor-for-games` 0.7.2 does not export
`DoorAtlas` or `EditBand`. Both take time and memory to prepare, so reuse
the same instance across proposals and include setup when comparing with
a fresh search.

Start with `AStar` for a single edit or frequent rebuilds. Try `DoorAtlas`
when testing many distinct combinations of gates or tolls. If the same few
combinations recur, caching their routes may be cheaper. Try `EditBand` for
repeated short edits such as painting a road. Long strokes and openings into
large disconnected areas can cost more than a fresh search.

Use `condor::{DoorAtlas, EditBand}` with the existing `grid` feature to ask
“what if?” without committing an edit. Both fix the start and goal, move in
four directions, and charge for entering each cell after the free start.
Each call stands alone. Neither accepts a budget nor reports visits.

| | `DoorAtlas` | `EditBand` |
| --- | --- | --- |
| Prepare | `DoorAtlas::new(&grid, start, goal, &doors)` owns a snapshot. Rebuild for other cells, endpoints or a different door list. | `EditBand::new(&grid, start, goal)` borrows the base. Drop it before changing the base. |
| Preview | `atlas.query(&states)` takes one state per door in the original order, even for initially blocked doors. | `band.preview(&writes)` takes absolute `(Point, state)` writes. Last write wins per cell. Omitted cells keep their base state. |
| Found | An owned `Path` with exactly the steps and `usize` cost of unlimited `AStar`, even on ties. | An `EditBandRoute`: `(u128, Vec<Point>)` with any cheapest route and its full price, even above `usize::MAX`. |
| `Ok(None)` | Disconnected or no route fits `usize`. | Disconnected only. |

A state is `None` to close or `Some(NonZeroUsize)` to open, reopen or reprice.
Both constructors check the start, then the goal, for bounds and walkability.
`DoorAtlasError` distinguishes invalid endpoints, the first out-of-bounds,
repeated or endpoint door, and a wrong state count. `EditBand::new` returns
`GridSearchError` for invalid endpoints. On preview, `EditBandError` reports
the first out-of-bounds write before checking for a final closure of the
start, then the goal. A rejected preview leaves the next one unaffected.

Try the [courtyard editor](examples/route_previews.rs) from this checkout:

```sh
cargo run --locked --no-default-features --features grid --example route_previews
```

### Inspect the expansion order after door edits

Use `condor::DoorVisits` from this checkout with `grid` when the **search
order** matters. Two gate settings can yield the same walk and fare, yet
only one reaches the goal within five expansions. For unlimited walks alone,
consider `DoorAtlas`. For short sessions or small caps, compare with fresh
`AStar` before paying for the index. Cache answers if only a few states recur.
The session retains the grid and an index that can hold several entries per
cell. Check peak memory during preparation as well as memory between edits.

`DoorVisits::new(grid, start, goal, &doors)?` takes ownership of the map.
Fix two open endpoints and one to eight distinct in-bounds doors away from
them. Doors can start closed. `session.edit(&states)?` sets every door in
the original order: `None` closes it and `Some(NonZeroUsize)` opens or
reprices it. `DoorVisitsError` distinguishes invalid endpoints, an invalid
door count or location, and a wrong edit length. A rejected edit changes
nothing. Rebuild for other cells, endpoints or a new door list.

`session.quote()` borrows the edited map. Handle both outcomes:

- `None`: the index cannot guarantee an answer at these prices. **Run A* on
  `session.grid()` with the same trip and cap.** A route can still exist.
- `Some(quote)`: `quote.cost()` gives the unlimited price or `None` for
  disconnection. `quote.visits()` counts live expansions, including the goal
  if reached. `quote.select(5)` gives the fifth `Point` expanded, which can
  be off the route. Rank zero and ranks beyond the count give `None`.

Use `quote.exhausted(5)` to check the cap without building a walk.
`quote.result(Some(5))` gives the exact capped A* walk and price, a miss,
or `GridSearchError::BudgetExhausted`. The goal wins at the limit. A
disconnected search that hits the limit exhausts its budget. A zero cap
still permits the first visit. An indexed grid can reject a disconnected
trip with zero visits. Use `result(None)` for unlimited search.

The [dispatch example](examples/door_visits.rs) runs a real capped fallback.
Expansion counts do not predict elapsed time.

### Keep player choices or check a toll

These **checkout-only** APIs use `condor` with `grid` alone. Each borrows the
map, moves in four directions and charges on entry after a free start. Rebuild
after every committed edit, including undo. Returned paths are yours to keep.
Neither accepts a budget or reports visits. Invalid trip endpoints return
`GridSearchError`, and a price of exactly `usize::MAX` is valid.

- [Player choices](examples/route_pins.rs): use `RoutePin::pick` on a correctly
  priced, simple displayed walk at a blocked `RoutePost`. A pin remembers how
  the walk passes the post, not its exact steps. The game owns map-local keys
  and must change the generation whenever a post moves or is replaced, even
  if it returns. `RoutePins::new(&grid, start, goal)?.query(&pins, live)`
  asks for a cheapest walk keeping every choice. Resolve each key to the
  current post, or `None` for a missing or ambiguous key. `RoutePinError`
  separates a different trip (including reversal), lost post, disconnection,
  price overflow, one unaffordable choice and two conflicting choices. The
  caller decides which choices to relax. No pin permits a premium detour. A
  pin is an in-memory choice, not a save format. If you cannot establish the
  post’s identity after loading, ask the player to pick again.
- [Toll changes](examples/toll_windows.rs): `TollWindows::new(&grid, goal)?`
  prepares all starts. Select an open cell with `slider(cell)` and try one
  absolute `NonZeroUsize` entry price at a time. Within `TollSlider::prices`,
  including both endpoints, `preview` preserves unlimited `AStar` steps or
  absence for every start. `TollPreview::price` and `query` use the new cost.
  `Ok(None)` means disconnected or too expensive for `usize`.
  Outside the window, `Err(start)` identifies one affected start. Search the
  proposed map for a replacement order. **Recheck saved choices even inside
  the window.** Two routes around a tower can both cost 4. Raising the south
  toll can leave every A* route unchanged while the player's southern choice
  now costs 5. Rebuild and recheck the player's choices after commit or undo.

Reuse the preparation across choices or proposals. For a small menu of known
alternatives, compare against checking those walks directly. If you only need
to reissue a few orders, search those trips instead of preparing all starts.
See [running the examples](examples/README.md#running-examples).

### Route many orders to one depot

These **checkout-only** APIs need just `grid`. They use four-way moves, charge
on entry after a free start and accept prices through `usize::MAX`. Use fresh
`AStar` for a single nearby trip, expansion counts or a search budget.

To keep [the exact walk A* would choose](examples/canonical_astar_field.rs),
build `CanonicalAStarField::new(&grid, goal)?` once. Each `field.query(start)?`
returns an owned path with the same steps and price as uncapped A*, including
ties. `None` means disconnected or too expensive for `usize`. A blocked or
out-of-bounds goal fails at construction; a bad start fails at query time.
The field owns its snapshot. Editing or dropping the original grid leaves it
unchanged. Rebuild this static field for a new map or goal.
`FlowFieldBuilder` instead offers directions on unit-cost maps with its own
tie order.

To [keep those walks current across edits](examples/repairable_astar_field.rs),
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

To [spread deliveries among cheapest routes](examples/load_split.rs), use
`LoadSplit::new(&grid, depot, &monitors)?`. It borrows the grid. Rebuild for
edits, another depot or a different watch list. Monitors and the depot must
be open. Duplicate monitors count once. A monitored start counts even though
it costs nothing to leave. The depot never counts toward load.

Pass `planner.dispatch(&orders)` a `BTreeMap<u64, Point>` keyed by order ID.
Give orders at the same start different IDs. Inserting an existing ID replaces
its start. `LoadSplitPlan::routes` lists one cheapest path per ID in ascending
order. Ties can differ from A*. There are no time slots or collision guarantees.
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

### Choose a spawn around fixed traffic

In the [van example](examples/departure_windows.rs), a van crosses the top row
of `.../.#./...` from left to right and parks. A courier needs to go from the
top middle to the top left by tick 8. Spawn at 0 and the courier must go the
long way around, arriving at 7. At 1 the van occupies the start. **Spawn at
2 and arrive at 3.** The courier is absent before spawn, so it can miss the
van entirely.

With `grid` in this checkout, call
`let book = DepartureWindows::prepare(&grid, &fixed, start, goal, horizon)?;`.
Pass other couriers' `MapfAgentPath` tracks, or `&[]` for a quiet map. Only
positions matter. Each track starts at tick zero and holds its last cell
from first arrival through the inclusive horizon, even if the track ends
early. A cardinal step or wait takes one tick regardless of toll. Following
is legal, sharing a cell or swapping across an edge is not. Nobody changes
destinations. Keep `MapfStarterPlanner` for planning named orders from zero.

- `book.ranges()` yields sorted, disjoint `DepartureRange` values. For each
  `t` in `first..=last`, the earliest arrival is `floor.max(t + moves)`.
  The example gives `0..=0` and `2..=7`. Empty ranges rule out all spawns.
- `book.arrival(t)?` gives the earliest absolute tick without allocating.
  `book.path(t)?` gives one owned `Vec<Point>` from spawn through first
  arrival, including waits. Play index `i` at tick `t + i`, then hold the
  goal through the horizon. Ties may differ from the starter. Both calls
  return `None` for a gap, including when the courier cannot stay parked.
- `DepartureError::Invalid` means unusable endpoints, an empty or illegal
  track, or conflicting traffic. `Horizon` rejects horizons over 1,048,576,
  tracks longer than `horizon + 1` and queries past the horizon. `Budget`
  limits cells including walls, tracks, runs of one cell and retained routes
  to 262,144 each, and explicit positions and search work to 8,388,608 each.
  Fragmented traffic can exhaust the budget even on a small map. `Allocation`
  means storage was refused. No error returns a partial answer. Free memory
  and retry preparation or ask the same snapshot for the path again.

**Rebuild after editing the grid, tracks, trip or horizon.** Even if every
arrival stays the same, an old path may now collide with a van.

```sh
cargo run --locked --no-default-features --features grid --example departure_windows
```

### Reroute the fewest couriers

Only Zoe uses tile 4 in the [dispatch example](examples/reroute_after_closure.rs),
but closing it before dispatch changes **all three orders**. Number two open
rows `0123` and `4567`. Each digit below is a position at tick 0, 1 or 2.

| Courier | Issued | Close 4 | Why the order changes |
| --- | --- | --- | --- |
| Zoe | `045` | `015` | The only detour that meets tick 2 uses tile 1. |
| Ari | `211` | `221` | Zoe needs 1 at tick 1, so Ari waits on 2. |
| Kai | `322` | `332` | Ari still occupies 2, so Kai waits on 3. |

With `grid` in this checkout, call
`condor::reroute_after_closure(&problem, &issued, horizon, closed)`.
Pass the **original** `MapfProblem` and `MapfPlan` for each independent
closure. The `Point` must be open and cannot be anyone's start or goal.
It stays closed from tick zero through `horizon`, inclusive.

- `Ok(Some(repair))` gives a `Reroute`. Notify `repair.changed_ids` in
  problem order. Each name counts once if any position differs, including
  implicit goal waits. The minimum ignores tolls, arrival times, the number
  of differing positions and `MapfObjective`. Ties can go either way.
- Play `repair.plan.agent_paths[i].positions[t]` for all couriers together.
  Rows follow problem order and include every tick through the deadline.
  Closing 7 instead returns the same moves with an empty notification list.
- `Ok(None)` proves no schedule meets this deadline. A solo trip `012` with
  tile 1 closed needs four ticks instead of two. A failed starter plan or
  an error from this call gives no such proof.

`RerouteError::Invalid` rejects a bad closure or issue, even for a tile
nobody uses. Give each agent a distinct ID and one track in any order, from
its start to its named goal in at most `horizon + 1` positions. Move one
open tile horizontally or vertically, or wait. Following is legal; sharing
and swapping are not. Stay parked from first arrival, even at tick zero.

Size checks come first: at most 64 agents, horizon 256 and 1,048,576
cell-time slots (all cells including walls times `horizon + 1`). Search can
grow exponentially. `Limit` covers size and search caps: 16,384 conflict
nodes removed from the queue, 64 constraints along a branch and 268,435,456
cumulative cell-time slots across individual route searches. These are not
time limits. `Allocation` means storage was refused. Neither returns partial
orders or alters the inputs. Freeing memory can help after `Allocation`.
Even two couriers on six cells can exhaust the search. Run this outside the
frame loop. If any valid plan will do, try `MapfStarterPlanner` on the edited
grid instead.

In Condor Lab, open **Consumer Surfaces → reroute_after_closure** for the
example and comparison commands. In [Path Lab](#try-a-closure-in-path-lab),
change the deadline to see the difference between a refusal and an impossible
repair.

```sh
cargo run --locked --no-default-features --features grid --example reroute_after_closure
```

### Assign interchangeable bays

If each courier has a **named destination**, keep that order and use
`MapfStarterPlanner` directly. In a [two-cell aisle](examples/mapf_target_assignment.rs)
two couriers cannot swap without a collision. If dispatch explicitly allows
either bay, both can stay put. The example builds a separate order and checks
the starter's plan against it.

With `grid` in this checkout, call `MapfTargetAssignment.assign(&grid, &starts, &goals)?`.
`TargetAssignment::goal_of[i]` indexes the goal for start `i`. Starts may
repeat, extra goals can go unused, and two entries at one cell are distinct
choices even though two couriers cannot park there together. `total_distance`
minimizes the sum of four-way hops, ignoring prices. This lower bound gives
no walks. Ties need not preserve the original pairing, minimize arrival times
or makespan, or let a planner succeed.

For example, on an open 3×2 grid, send `(0,0)` to `(0,1)` and `(2,0)` to
`(0,0)`. The named trips take one and two ticks. Swapping goals also costs
three hops, but now one courier needs all three ticks. If the shift ends at
tick two, the original order wins.

`TargetAssignmentError` reports too few goals before checking walkability
(starts first, then all goals). No starts gives an empty assignment after
validation. Otherwise, `Limit` rejects more than 16,777,216 grid cells or
start × goal pairs, or a minimum total above `usize::MAX`. `Infeasible`
means no complete reachable matching.

Set a smaller goal limit to fit your memory budget. The dense matrix alone
can take 128 MiB, and the search also reserves space per goal. On a two-cell
grid with one start and 16,777,216 goal entries, the call requested about
784 MiB on 64-bit Linux and 592 MiB on 32-bit Linux, excluding the inputs.

### Reschedule bay deadlines

Use `let shift = BayDelays::prepare(&grid, &starts, &bays, horizon)?;`
independently. It borrows the grid and both slices, and considers **all**
pairings at `shift.minimum_moves()`.
Call `shift.rescue(&due)?` with one inclusive deadline per bay in input order.
Only the final occupant must park by the date. Earlier visitors can leave.
A one-tick delay lets the occupant park on the next tick, never past the
horizon. Dates at or beyond the horizon, including `usize::MAX`, cost nothing.

`Some(BayRescue)` minimizes the number of delayed bays at that movement
bound. `delayed` lists zero-based bay indices in ascending order. `moves`
excludes waits. `plan.agent_paths` follows start order, labeled `"0"`, `"1"`,
and so on, with every tick from zero through the horizon. Tied plans and
delay sets may differ. `None` rules out a rescue under these restrictions
only. A longer route, later horizon or extra postponement is a different problem.

`BayDelayError::Invalid` covers unequal lengths, unusable cells, duplicates
within either set or a wrong date count. A start may also be a bay.
`Limit` declines more than 256 couriers or a `grid.cell_count() * (horizon + 1)`
above 131,072 (including walls and tick zero). `Unbalanced` means some connected component
has unequal counts. Retry on the same shift after any date edit or error;
prepare again if the grid, endpoints or horizon change.

In the [waiting example](examples/bay_delays.rs), three hops suffice but the
east bay cannot fill before tick two. With synthetic dates `[east, center]`
of `[1, 1]`, delay east. `[0, 1]` is impossible and `[2, 1]` needs no delay.

```sh
cargo run --locked --no-default-features --features grid --example mapf_target_assignment
cargo run --locked --no-default-features --features grid --example bay_delays
```

### Skip optional waypoints in order

In the [shortcut example](examples/shortcut_waypoints.rs), start at `(0,0)` on
a 3×3 grid with the center blocked. Move right, right, down, right, down, down.
Stop 4 at `(3,1)` is the farthest visible stop from the start. Going there
and then down costs √10 + 2 ≈ 5.162278. **Keep stop 3 at `(2,1)` instead**:
two equal legs cost 2√5 ≈ 4.472136. Open the center and the direct diagonal
costs √18 ≈ 4.242641. Undo the edit and the route goes through stop 3 again.

With `grid` in this checkout, call
`let result = condor::shortcut_waypoints(&grid, &stops)?;` with a slice of
`condor::Point2` grid vertices. Play `result.path().points()` and
use `result.kept_indices()` to match each point to its zero-based input stop.
The result keeps both endpoint occurrences, even if they coincide. One stop
stays one stop. It minimizes Euclidean length among legal subsequences, then
leg count, then the index sequence in travel order. Reversing can change
which tied bend wins. `path().cost()` is rounded for display. Use `Anya`
instead if the route may introduce new bends.

Every original waypoint and leg must be legal, even one you expect to skip.
Finite nonnegative coordinates within `1e-9` of an integer snap to it. Outer
edges and grid lines between blocked cells are legal. A slope can end at a
diagonal pinch but cannot pass through it. **Rerun after every edit** using
the original stops. A successful result can keep every stop.

- Fix `ShortcutError::Empty`, `InvalidWaypoint(i)` or `InvalidLeg(i)` before
  playback. The leg starts at `i`. An invalid waypoint takes precedence.
- `GridLimit` rejects sides over 262,143 cells or more than 2,147,483,647 cells
  in total, before validating stops. `WaypointLimit` rejects more than 4,096
  stops, including repeats, **after** validating the route.
- Keep the validated original on `WaypointLimit`, `Indeterminate` (too close
  to decide) or `VerificationFailed` (internal check failed). No error gives a
  partial shortcut. `AllocationFailed` can precede validation: free memory and
  retry, or check the original independently before playing it.

Storage grows linearly with stop count. The call can check quadratically many
pairs, and long sight lines and close comparisons add work. No search budget
applies. For long routes, run it after edits, outside the frame loop.

In Condor Lab, open **Consumer Surfaces → shortcut_waypoints** for the example
and comparison commands. In [Path Lab](#try-waypoint-shortcuts-in-path-lab),
repeat a stop to see which visit the shortcut keeps.

```sh
cargo run --locked --no-default-features --features grid --example shortcut_waypoints
```

### Exact Polygonal Example

```rust
use condor::{PolygonPathfinder, VisibilityGraph, polygonal::load_polygon_scene_pack};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = load_polygon_scene_pack()?;
    let fixture = &pack.scenes[0];

    let pathfinder = VisibilityGraph;
    let result = pathfinder.search(&fixture.scene, fixture.request)?;

    assert!(result.is_found());
    println!("polygon cost: {:?}", result.cost());
    Ok(())
}
```

### Repeated-Query Polygonal Example

This is a preprocess/query API, not another `PolygonPathfinder`.

```rust
use condor::{
    ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    polygonal::load_polygon_scene_pack,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pack = load_polygon_scene_pack()?;
    let fixture = &pack.scenes[0];

    let map = ContinuousShortestPathMap.preprocess(&fixture.scene, fixture.request.start)?;
    let result = map.query(fixture.request.goal)?;

    assert!(result.is_found());
    Ok(())
}
```

### Exact Navmesh Example

`Polyanya` is included in the default `full` feature. If you disable default
features, enable `polyanya`; it implies `navmesh`, not the other way around.

```rust
use condor::{
    Navmesh, NavmeshCell, NavmeshPathfinder, NavmeshPortal, NavmeshQuery, Point2, Polyanya,
    PolyanyaBuilder, PreparedNavmeshBuilder,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new("left", vec![
                Point2::new(0.0, 0.0), Point2::new(2.0, 0.0),
                Point2::new(2.0, 2.0), Point2::new(0.0, 2.0),
            ]),
            NavmeshCell::new("right", vec![
                Point2::new(2.0, 0.0), Point2::new(4.0, 0.0),
                Point2::new(4.0, 2.0), Point2::new(2.0, 2.0),
            ]),
        ],
        vec![NavmeshPortal {
            left_cell: 0, right_cell: 1,
            start: Point2::new(2.0, 0.0), end: Point2::new(2.0, 2.0),
        }],
    );
    navmesh.validate()?;
    let query = NavmeshQuery::new(Point2::new(0.5, 1.0), Point2::new(3.5, 1.0));

    let result = Polyanya.search(&navmesh, query)?;

    assert!(result.is_found());
    // For repeated searches, build once and keep the snapshot until the mesh changes.
    let prepared = PolyanyaBuilder.preprocess(&navmesh)?;
    assert_eq!(prepared.search(query)?, result);
    let back = NavmeshQuery::new(query.goal, query.start);
    assert!(prepared.search(back)?.is_found());
    println!("navmesh cost: {:?}", result.cost());
    Ok(())
}
```

### Dynamic Navmesh Update Example

Dynamic navmesh updates are availability changes over the current cells and
portals. They invalidate prepared data; rebuild from the materialized snapshot
before issuing a prepared query.

```rust
use condor::{
    DynamicNavmeshState, DynamicNavmeshUpdate, DynamicPreparedNavmeshQuery, Navmesh,
    NavmeshCell, NavmeshPortal, NavmeshQuery, Point2, StaticPreparedNavmeshBuilder,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new("left", vec![
                Point2::new(0.0, 0.0), Point2::new(2.0, 0.0),
                Point2::new(2.0, 2.0), Point2::new(0.0, 2.0),
            ]),
            NavmeshCell::new("right", vec![
                Point2::new(2.0, 0.0), Point2::new(4.0, 0.0),
                Point2::new(4.0, 2.0), Point2::new(2.0, 2.0),
            ]),
        ],
        vec![NavmeshPortal {
            left_cell: 0, right_cell: 1,
            start: Point2::new(2.0, 0.0), end: Point2::new(2.0, 2.0),
        }],
    );
    let mut state = DynamicNavmeshState::new(navmesh)?;

    let result = DynamicPreparedNavmeshQuery::run(
        &mut state,
        [DynamicNavmeshUpdate::set_portal_enabled("left", "right", false)],
        NavmeshQuery::new(Point2::new(0.5, 1.0), Point2::new(3.5, 1.0)),
        &StaticPreparedNavmeshBuilder,
    )?;

    assert!(result.metadata.prepared_stale_after_updates);
    assert!(!state.prepared_stale());
    Ok(())
}
```

The checked-in corpus and per-step capture route are developer tools: use
`condor_harness::navmesh` for fixture-backed conformance and
`cargo run -p condor-bench --example capture_dynamic_navmesh_report` for
update, invalidation, raw-query, rebuild-status, and rebuilt-prepared evidence.
This lane is rebuild-only for bounded cell and portal availability updates; it
does not claim incremental prepared repair, tactical routing, local steering,
or mesh generation.

## Public API Entry Points

The following curated map names the literal crate-root algorithm imports that
matter and the module-owned support surfaces around them. These groups are the
preferred external entrypoints for their stated problem models:

### Primary entrypoints by problem model
- **Grid and dynamic-grid pathfinding:** `Grid`, `Point`, `SearchRequest`, `Pathfinder`, `AStar`, `Dijkstra`, `Bfs`, `BidirectionalBfs`, `JumpPointSearch`, `RectangularSymmetryReduction`, `GridReplanner`, and `DStarLite`.
- **Preprocessed static grids:** `PreprocessedGridBuilder`, `PreparedGridSearch`, and `StaticPreparedGridBuilder`.
- [Varying starts and goals on one borrowed grid](#reuse-a-terrain-skeleton) (checkout only): `TerrainSkeleton`.
- **MAPF planning and validation:** `MapfProblem`, `MapfStarterPlanner`, `MapfPlan`, `MapfConflict` and `MapfPlanMetrics`.
- [Fixed traffic](#choose-a-spawn-around-fixed-traffic) (checkout only): `DepartureWindows`, `DepartureRange` and `DepartureError` at the root and in `condor::mapf`.
- [Rerouting named couriers](#reroute-the-fewest-couriers) (checkout only): `reroute_after_closure`, `Reroute` and `RerouteError` at the root and in `condor::mapf`.
- [Interchangeable bays](#assign-interchangeable-bays) (checkout only): `MapfTargetAssignment`, `TargetAssignment`, `TargetAssignmentError`, [`BayDelays`](#reschedule-bay-deadlines), `BayRescue` and `BayDelayError`.
- **Any-angle grid paths:** `AnyAnglePathfinder`, `ThetaStar`, `LazyThetaStar`, and `Anya`.
- [Ordered waypoint shortcuts](#skip-optional-waypoints-in-order) (checkout only): `shortcut_waypoints`, `WaypointShortcut` and `ShortcutError` at the root and in `condor::any_angle`.
- **Polygonal scenes:** `Point2`, `PolygonScene`, `PolygonSearchRequest`, `PolygonPathfinder`, `VisibilityGraph`, and `ContinuousShortestPathMap`.
- **Navmesh routing:** `Polyanya` for one exact path, `PolyanyaBuilder` for repeated exact searches, or `TRAStarBuilder` for corridor routing. Both builders use `PreparedNavmeshBuilder`.
- **Recommendation facade:** `SolverPortfolio`, `SolverUseCase`, `SolverPortfolioRecommendation`, `SolverSurface`, `SolverRecommendationStatus`, `SolverPortfolio::recommend`, and `SolverPortfolio::catalog`.

### Supporting recommendation, discovery, and capture surfaces
- [Cheapest walks](#count-and-play-cheapest-walks): `ShortestPathCount`, `OptimalPathCount`, `OptimalPathCountResult`, `AllOptimalPaths` and `AllOptimalPathsResult`.
- [Exact fares](#count-routes-by-exact-fare) (checkout only): `FareMenu`, `FareCount`, `FareLimits` and `FareError`.
- [Route menus](#browse-cheapest-route-classes): `RouteClasses`, `RouteClassCount`, `RouteClassError`, [`TwoStepDetours`](#take-a-two-step-detour), `DetourCount`, `DetourRank` and `DetourError`.
- [Route edit clearance](#pause-bookings-during-a-route-edit) (checkout only): `RouteEdit`, `RouteEditLimits`, `RouteEditError`, `Booking`, `BookingBlock` and `Clearance`.
- [Turn budgets](#spend-fewer-turns): `TurnBudget` and `TurnBudgetError`.
- [Backup routes](#print-two-backup-routes): `BackupRoutes` and `BackupRoutesError`.
- [Grid editor workflows](#grid-editor-workflows-checkout-only): `YenKShortest`, `KShortestPathsResult`, `DoorCuts`, `DoorAtlas`, `DoorVisits`, `DoorVisitQuote`, `DoorVisitsError`, `EditBand`, `RoutePins` and `TollWindows`.
- [Shared goals](#route-many-orders-to-one-depot): `CanonicalAStarField`, `RepairableAStarField`, `LoadSplit`, `LoadSplitPlan` and `LoadSplitError`.
- [`examples/solver_selection.rs`](examples/solver_selection.rs) shows how to choose a curated entrypoint.
- `condor_bench::consumer_surface_index::ConsumerSurfaceIndex::catalog` indexes the recommendations, guides, catalogs, exports and grid editor examples.
- `condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog::catalog` catalogs the current interpolated foundation and FieldDStar trace packs.
- `condor_bench::public_surface_audit::PublicSurfaceAudit::catalog` publishes the audit baseline that anchors this curation.

## Best Current Picks

- For static unweighted grids, use `AStar`.
- For weighted grids, use `Dijkstra`.
- For dynamic grid replanning, use `DStarLite`.
- For any-angle grid paths, use `Anya`.
- For exact polygonal scenes, use `VisibilityGraph`.
- For repeated polygonal queries from one fixed source, use
  `ContinuousShortestPathMap`.
- For exact navmesh routing, use `Polyanya` via `NavmeshPathfinder`.
- For dynamic navmesh availability changes, use `DynamicNavmeshState` and
  rebuild prepared data from its materialized snapshot after each update.
- For interpolated dynamic replanning, watch `FieldDStar`; that lane is active
  but still expanding.

`SolverPortfolio::recommend(...)` reads a static catalog. It names the same
solver regardless of enabled features; it does not run a search or select a
fallback. To call `Polyanya`, enable `polyanya` or keep the default features.

```rust
use condor::{SolverPortfolio, SolverUseCase};

let recommendation = SolverPortfolio::recommend(SolverUseCase::ExactNavmeshRouting);

assert_eq!(recommendation.solver(), "Polyanya");
assert_eq!(recommendation.integration_surface(), "NavmeshPathfinder");
```

The canonical recommendation-to-usage bridge is the runnable example
[`examples/solver_selection.rs`](examples/solver_selection.rs).
The developer-side `ConsumerSurfaceIndex` and
`InterpolatedReplanningCaptureCatalog` types provide discovery over the current
solver-portfolio, fixed-goal, moving-goal, partial-path, and fallback capture
surfaces.

The caller-owned examples live under
[`examples/`](examples/README.md): grid and weighted search, ranked patrols,
exact fares, route classes, route edit clearance, two-step detours, turn budgets,
backup routes, door cuts, route previews,
door visits, player choices, toll changes, shared-goal repairs, preprocessed and
any-angle grids, polygonal and fixed-source polygonal queries, exact navmesh
routing, dynamic navmesh updates, and solver selection.

For transparency about the current benchmark/report coverage, run
[`cargo run -p condor-bench --example capture_benchmark_scorecard`](dev/condor-bench/examples/capture_benchmark_scorecard.rs)
to emit `target/condor/catalogs/benchmark-scorecard-v0.json`.

### Story packs (S0–S3 lab corpus)

Condor-owned multi-query **story families** explain when algorithms look strong
or weak. They are lab evidence, not Moving AI publication parity.

| Wave | Pack / focus | Durable owner |
| --- | --- | --- |
| S0 | Story family contract + catalog | `condor_bench::story_family_catalog` |
| S1 | Grid multi-query lab (120 scenarios) | `dev/condor-harness/fixtures/grid/story/` |
| S2 | Weighted + any-angle lab | `dev/condor-harness/fixtures/grid/` |
| S3 | Continuous / TFS stress depth | `dev/condor-harness/fixtures/polygonal/` |

```sh
just test-story
cargo run -p condor-bench --example capture_story_family_catalog
cargo run -p condor-bench --example seed_story_reports
cargo run -p condor-bench --example capture_benchmark_report -- story-grid-lab astar
cargo run -p condor-bench --example capture_benchmark_report -- story-weighted-lab dijkstra
```

Seeded story reports use synthetic Criterion slopes for harness wiring; path
costs and expansion stats come from live solvers. `StoryFamilyCatalog` owns the
thesis, counter-algorithm, provenance, CI policy, and fail-if fields.

For a grouped progress view with stable row ids, evidence kinds, explicit gap
rows, and community-atlas provenance pointers, run
[`cargo run -p condor-bench --example capture_benchmark_progress_tracker`](dev/condor-bench/examples/capture_benchmark_progress_tracker.rs)
to emit `target/condor/catalogs/benchmark-progress-tracker-v0.json`. The tracker
artifact is a versioned JSON object with rows sorted by stable `row_id`,
structured `evidence` pointers. These generated outputs are local developer
evidence and are not part of crate package contents.

MAPF foundation fixtures
------------------------

The first multi-agent pathfinding surface is a foundation plus a bounded starter
baseline. It models agents, static 4-way grids, time-stepped plans, wait and
cardinal movement, vertex conflicts, edge-swap conflicts, makespan, and
sum-of-costs metrics. `MapfStarterPlanner` adds a deterministic fixed-order
reservation-table baseline with an explicit finite horizon; it is not complete,
optimal, benchmark-comparable MAPF solving, CBS/ICBS/ECBS, lifelong assignment,
or local avoidance. The Condor-owned fixtures live in
[`dev/condor-harness/fixtures/grid/mapf-conformance.toml`](dev/condor-harness/fixtures/grid/mapf-conformance.toml), and
the JSON capture example, which labels validation-only and planner-owned rows
separately:

```sh
cargo run -p condor-bench --example capture_mapf_report
```

For explicit readiness guidance, run
[`cargo run -p condor-bench --example capture_stability_matrix`](dev/condor-bench/examples/capture_stability_matrix.rs)
to export `target/condor/catalogs/stability-matrix-v0.json`. The matrix clarifies
which surfaces are stable defaults, which remain watch-only, and which serve
as supporting discovery assets.

Before declaring a release, follow [CONTRIBUTING.md](CONTRIBUTING.md) and run
[`cargo run -p condor-bench --example capture_release_readiness`](dev/condor-bench/examples/capture_release_readiness.rs)
to regenerate `target/condor/catalogs/release-readiness-v0.json`. That doc and
artifact keep the manual pre-release checklist explicit without claiming the
crate is already published.

Dependency and security update expectations also live in
[CONTRIBUTING.md](CONTRIBUTING.md). The repository keeps this gate
intentionally narrow around RustSec advisories.

If you need the full current recommendation matrix for tooling, docs, or other
consumer-facing surfaces, use `SolverPortfolio::catalog()`.

## Benchmarks And Reports

Criterion is split into independent binaries so one evidence lane does not
compile or execute every benchmark family. Select the narrowest owner:

| Lane | Scope | Command |
| --- | --- | --- |
| `grid_core` | uniform, weighted, atlas, community grids | `just bench-grid-core` |
| `grid_lab` | story-grid scenarios; stress is opt-in | `just bench-grid-lab` |
| `grid_lab` | ranked routes, critical doors, editor previews, player choices and shared goals | `just bench-grid-lab specialists` |
| `continuous_core` | ordinary polygonal routing | `just bench-continuous-core` |
| `continuous_stress` | polygonal stress scenarios | `just bench-continuous-stress` |
| `navmesh_direct` / `navmesh_prepared` | direct and prepared navmesh work | `just bench-navmesh-direct` / `just bench-navmesh-prepared` |
| `any_angle` / `any_angle_promotion` | standard and promotion-corpus any-angle runs | `just bench-any-angle` / `just bench-any-angle-promotion` |
| `competitors` | basic grid solvers beside the `pathfinding` crate | `just bench-competitors` |

For compile-only coverage, use `just bench-compile-one <lane>`; the full suite is
reserved for CI with `just bench-compile-all`.

Check the comparisons without measuring time with
`just bench-grid-lab specialists -- --test`. Yen compares one, two and three
ranked routes with the cost of one Dijkstra route. Door Pairs compares a full
report with repeated Edit Band previews, including a separate rejected call
and retry. `session` includes preparation and `reuse` starts prepared.
Door Atlas and Edit Band compare against fresh A* searches on edited copies.
`terrain-skeleton` compares a two-trip session, a reused view and fresh A*
on both sides of a wall. Try short and long detours with and without scattered
tolls. Each comparison checks the full ordered walks before timing.
Route Pins compares against rebuilding the same constrained trip for each
choice. Toll Windows compares against checking A* orders from every open start.
The `depot` cases send seven orders to one goal. The field must match all
seven A* walks. Load Split can change walks to reduce peak traffic, but must
keep each price. Both cases include setup in `session` and omit it in `reuse`.
`repairs` compares updating one field with rebuilding it and running fresh
searches. `door-visits` compares capped results with fresh and cached A*,
including real searches when a quote is unavailable. It times rank selection
separately because ordinary A* does not expose expansion order.
`shortcut-waypoints` checks retained indices, points and length against every
ordered deletion on tiny routes. The longer greedy route and an invalidated
leg are controls, excluded from the timed pairs.
`reroute` checks the fewest changed orders against every legal joint schedule
on tiny boards. In `tight` and `slack`, extending the deadline from tick 3
to 5 saves one of three orders. A fresh starter can change more names than
necessary, so it serves as a control only.
`exact-fares` checks all nine counts against a fresh A* minimum followed by
one search per price. On the ring only fares 2 and 10 work. Counting walks
that revisit the start would incorrectly allow fare 4.
`clearance` compares a prepared route pair with breadth-first search over
legal corner edits. `session` includes preparation; `reuse` starts with the
pair or a shortest chain. On the weighted stalls, checking just the old and
new walks misses ticket 40. Keeping it active blocks every chain.
`backup-routes/capped` checks the minimum total against all affordable pairs
of simple walks on tiny maps. It also checks that at least one card still
works after each listed door closes on its own.

The report capture tool at
[`dev/condor-bench/examples/capture_benchmark_report.rs`](dev/condor-bench/examples/capture_benchmark_report.rs)
currently supports:

- `uniform`
- `weighted`
- `community-derived`
- `continuous`
- `atlas`
- `navmesh`
- `any-angle`

Repeated fixed-source polygonal query evidence is captured separately through
[`dev/condor-bench/examples/capture_continuous_shortest_path_map_report.rs`](dev/condor-bench/examples/capture_continuous_shortest_path_map_report.rs).
That report records `ContinuousShortestPathMap` preprocessing and repeated query
results against the polygon scene pack without claiming Criterion-backed
benchmark coverage for that lane yet.

## Derived Community Atlas

Condor now also exposes a local derived community atlas for internal algorithm
improvement work. It stages Condor-owned benchmark families informed by Moving
AI and Iron Harvest, but it does not claim official benchmark parity with those
upstream suites.

Use:

- `condor_bench::community_benchmark_atlas::CommunityBenchmarkAtlas::families()`
- `condor_bench::community_benchmark_atlas::CommunityBenchmarkAtlas::scenario_index()`

The canonical machine-readable export can be regenerated with
[`dev/condor-bench/examples/capture_community_benchmark_atlas.rs`](dev/condor-bench/examples/capture_community_benchmark_atlas.rs).

## Condor Lab TUI

Condor includes a read-only terminal lab for repeated inspection of the current
solver picks, consumer surfaces, benchmark coverage, benchmark progress,
stability rows, and community atlas families and scenarios.
Open **Consumer Surfaces** for the grid editor examples and their limits.
They leave the recommendations in **Solver Picks** unchanged.
For example, select **RouteEdit** to find the command that plays the
[market edit](#pause-bookings-during-a-route-edit).

Run the full-screen TUI:

```sh
cargo run -p condor-lab --bin condor-lab
```

Run the deterministic noninteractive summary:

```sh
cargo run -p condor-lab --bin condor-lab -- --summary
```

Run help:

```sh
cargo run -p condor-lab --bin condor-lab -- --help
```

The TUI exposes section-specific details, including available documentation
paths, example commands, benchmark artifacts, capture targets, explicit
`covered`, `capture-only`, `gap`, `stable`, `watch-only`, and `supporting`
statuses, and atlas provenance notes. It does not execute benchmarks, mutate
artifacts, download datasets, claim upstream benchmark parity, or perform
graphical playback.

### Try grid previews in Path Lab

Run `just open-path-lab-corpus grid`. Press `L`, then `/`, type `tiny-atlas-1`
and press Enter twice. The trip runs from `(0,0)` to `(3,3)` around a blocked
post at `(1,1)`. Press `P`, type any proposal below and press Enter. Each one
uses the current map without writing to it. Coordinates start at the top left.

| Proposal | What to look for |
| --- | --- |
| `yen 10` | Eight patrols cost 6. The ninth and tenth cost 8. Use `<` and `>` to change rank and Space to play the selected route. |
| `count` | Eight walks tie at cost 6. Counting takes 15 visits and creates no playback. |
| `walks 3` | Play `EEESSS`, `EESESS` and `EESSES`. Try `walks 10` to see all eight without the two pricier patrols. |
| `fares 8` | Exactly eight routes cost 6, none cost 7 and more than eight cost 8. Use `<` and `>` to inspect each price. |
| `classes 0` | Those eight cheapest patrols form two groups. Play `SSSEEE`, then press `>` to try `EESSSE` at the same price. |
| `clearance SSSEEE SSEEES 9@3:1,2S` | Both walks are clear. Press `>` once: the courier now steps south from `(1,2)` at tick 3. Pause ticket 9 for the three edits. |
| `detours 9` | The last of ten simple eight-step walks is `SSSENESE`. Press `>` to wrap to rank zero. |
| `detours SSEENESS 6` | The walk has rank 5. Change the cap to 5 to see a valid walk outside the menu. Change its last step to `N` to see an invalid walk. |
| `turns 6` | Six coins buy a walk with one bend. Try `turns 5` to see the minimum fare without a playable route. |
| `backups 1,0 0,1` | Two routes cost 6 each and leave by different gates. Press `>` to switch routes and rewind. |
| `backups cap 6 4 1,0 0,1` | Both fares fit. Lower the fare ceiling to 5 to rule out a pair, or keep it at 6 and lower the node limit to 1 to see a refusal. |
| `cuts 4 1,0 0,1 2,0 0,2` | Four different pairs cut off the goal. Use `<` and `>` to inspect the marked cells. Try a limit of 3 to see the whole report refused. |
| `doors 1,0=x 0,1=3` | Close the east gate and charge 3 at the south gate. The trip costs 8. |
| `band 1,0=x 0,1=x 0,1=3` | Close both exits, then reopen the south exit in the same stroke. The last write wins. |
| `pins 1,1=SSSEEE` | Choose the south side with a walk from the Agent to its Goal. A route on that side costs 6. |
| `toll 0,1=2` | All A* orders stay valid. If you apply this price, the southern choice is no longer cheapest. |
| `toll 1,0=2` | The price lies outside the safe range. Replan from `(0,0)` instead of playing a stale route. |
| `visits 2 2,0=x 0,1=1` | A* expands `(1,0)` second. The `V` marker lies off the returned walk `SSEEES`. |

To try an expansion cap, enter `:set budget 7`, then press `P` and enter
`visits 4 2,0=x 0,1=1;2,0=x 0,1=x;2,0=1 0,1=1`. The final trip succeeds in
seven visits. Press `<` for a disconnected trip, then `<` again for a trip
that needs eight visits. The marker shows the requested **uncapped** rank,
even past the cap. Repeat the same one to eight gates in order in each batch.
If no quote is available, Path Lab runs A* with the same budget and no marker. Enter
`:set budget off` before trying other previews.

Path Lab accepts `yen 1` through `yen 16` on grids of at most 16,384 cells.
All ranks share 8,388,608 visits. Exhaustion refuses the entire preview;
try fewer paths. If fewer routes exist, you can play the ones found.
Changing rank pauses playback and rewinds to the start. Press Space on
the Canvas or Timeline to play or pause. These limits apply only to Path Lab.

For `count` and `walks`, select one Agent on a grid of at most 16,384 cells.
Ask for 1–16 walks. A full list may leave out ties. Run `count` on the same
trip to check. On `tiny-atlas-1`, `:set budget 14` stops either query without
a partial result. `:set budget 15` lets both finish. Reset with `:set budget off`.

On `weighted-detour-7x3`, `fares 4` shows `2 0 0 0 0 0 4 0 >4` for prices
8 through 16. Try `fares 10` to see all ten routes counted at 16. With
`fares 0`, `>0` means available and `0` means impossible. There is no playback.
Select one Agent with cell endpoints on a non-joint grid of at most 16,384
cells. Path Lab allows 4 MiB of scratch and 4,194,304 work units per call.
Large open maps can hit the [work limit](#count-routes-by-exact-fare) at
any cap. Rerun after editing or undoing a change.

Unlike Yen, `classes` and `detours` start at rank **zero**. Select one Agent
on a grid of at most 16,384 cells. `classes` groups equal-toll corner swaps.
`detours` requires unit costs. Its optional last number limits the menu to
that many choices. Use `<` and `>` to rebuild the next choice and Space to
play it. After an edit, check the walk again because its rank can change.

For `clearance OLD NEW [ID@T:X,Y[DIR] ...]`, write two simple `NESW` walks
from one Agent to its Goal (`-` for a stationary trip). Each ticket forbids
the cell at tick `T` or, with a direction, the step leaving it then. Use
unsigned decimal numbers. Press `<` or `>` to undo or apply one corner edit,
Space to play the current walk, and `,` or `.` to browse IDs on narrow screens.
Try `clearance SSSEEE EESSSE`: the blocked post separates the two classes.
Path Lab allows 16,384 cells, 256 moves per walk, 64 records including repeats,
1,024 edits and 8,192 input bytes. Turn off the expansion budget first.

On `weighted-detour-7x3`, try `turns 10`. The cart spends 8 coins and bends
twice. Press `>` to inspect the next threshold without changing the wallet.
Enter `turns 36` to play the straight route. An optional second number sets
the label limit (0–262,144, default 262,144). `turns 10 0` refuses to build
the menu, which differs from having too few coins.

For `backups`, mark up to 32 distinct open cells other than the endpoints.
Each mark shows which route uses it: `1`, `2` or `–` for neither. If one
marked door jams, play the route that avoids it. With no marks, the two
routes may be identical. Both `turns` and `backups` require one Agent on a
grid of at most 16,384 cells. Rerun after editing the map.

Use `backups cap CEILING NODES [x,y ...]` to limit each fare. Give the
search 0–256 nodes, including the root. Turn off `--budget` first. In the
`weighted-comb-trap-20x10` example below, 75 per route buys no pair. At 76
the two cards cost 74 and 76. Raising the ceiling to 81 **lowers the total
from 150 to 134** because fares of 53 and 81 now fit. An uncapped pair can
reach the same total with fares of 37 and 97, leaving one card over budget.

To see why losing a price differs from losing a route, switch to
`weighted-gap-wall-9x9` and try `cuts 0 1,4 4,4`. Closing `(1,4)` raises the
price from 16 to 18. Closing `(4,4)` disconnects the trip. The zero caps
pairs only. Path Lab uses Edit Band to price each closure independently.
For `cuts`, give a pair limit of 0–32 followed by 1–32 distinct open cells
other than the endpoints. Path Lab limits this preview to 16,384 grid cells.

Use `A` to select one Agent on a multi-trip grid. Give each pin a blocked
cell and a simple walk in `N`, `E`, `S`, `W` steps. Separate multiple picks
with spaces. After editing or undoing, use `:preview pins` to recheck them.
Replacing a post requires a new pick. `:preview clear` forgets the preview
and pins. Press `r` to run the ordinary solver.

For a shared destination, switch to `weighted-bands-48`. Press `A`, then `/`,
type `a2f6e758` and press Enter twice. Path Lab groups Agents in the current
case by goal **cell**, even if they reference different Goal entities.

1. Press `P`, type `field` and press Enter. Both A* walks enter `(47,0)`
   from `(46,0)`. Press `R` to see the individual prices, 89 and 136,
   then Esc to close the list.
2. Press `P`, type `split 46,0 47,1` and press Enter. One order now enters from
   each watched cell. Press `<` or `>` to inspect their loads. The peak
   falls from two to one without raising either price.
3. Try `repair 46,0=x;47,0=x;47,0=1;46,0=1`. Press `>` to wrap to the
   original, then `>` to close the approach. One price rises to 91. The
   other walk changes but still costs 136. Step forward to close the goal,
   reopen it and finally restore the approach.

Space plays the walks together. They are independent routes, not a schedule.
Each preview starts from the current map. The three shared-goal previews
accept up to 64 Agents on grids of at most 16,384 cells. For `split`,
supply 1–32 open cells. Duplicate watches
count once and the depot never counts. One failed order refuses the whole
split. `field` and `repair` report each Agent's result separately.

For JSON, pass the same proposal instead of `--solver`. Only `count`, `walks`
and `visits` accept `--budget`. For `repair` and `visits`, separate up to
16 batches with `;`.
`levels[].preview.rounds` starts with the original map and shows the result
after each cumulative batch. The last batch determines `--strict` success.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'toll 1,0=2'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'yen 10'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview count
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'walks 3' --budget 15
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --strict --level weighted-detour-7x3 --preview 'fares 4'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'classes 0'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --strict --level open-64-g0 --agent 06c5b7cf \
  --preview 'clearance NNEEEEE EENNEEE 10@1:27,33E 10@2:28,33N 20@1:28,34N 20@2:28,33E 30@2:28,33 30@2:28,33 40@1:28,33W 40@8:28,33'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'detours SSEENESS 6'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-detour-7x3 --preview 'turns 10'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --preview 'backups 1,0 0,1'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --strict --level weighted-comb-trap-20x10 --agent bbb6b96c \
  --preview 'backups cap 76 256 1,3 19,4 1,7 19,8 3,9 7,9 12,9 16,9'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-gap-wall-9x9 --preview 'cuts 0 1,4 4,4'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-bands-48 --agent a2f6e758,99dc8491 --preview field
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-bands-48 --agent a2f6e758,99dc8491 --preview 'split 46,0 47,1'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level weighted-bands-48 --agent a2f6e758,99dc8491 --preview 'repair 46,0=x;47,0=x;47,0=1;46,0=1'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/grid/world.ldtk \
  --run --level tiny-atlas-1 --budget 7 --preview 'visits 4 2,0=x 0,1=1;2,0=x 0,1=x;2,0=1 0,1=1'
```

Use `--agent <iid>` for one Agent or a comma-separated list for a shared
destination. Each run starts without saved choices.
Read `levels[].preview` for the decision and prices as decimal strings.
For `count`, read the decimal `count` with its `bound`: `exact` or `at_least`
at the `u64` maximum. For `walks`, `maybe_more` means the list filled its
`cap`. Each entry in `alternatives` has a one-based `rank`, `price` and `walk`.
Both previews report `visits`.
For `fares CAP`, pass an unsigned decimal up to `u128::MAX`. Each entry in
`fares` gives decimal strings `price` and `count` and a `bound` of `exact`
or `more_than`. The latter means the count exceeds `cap`. Both `refused`
and `no_path` omit the menu and fail `--strict`. Only `no_path` proves
disconnection.
For `classes` and `detours`, `count`, `rank` and any `cap` are decimal strings.
`bound` distinguishes `exact`, `at_least` (class count may have saturated)
and `more_than` (more detours exist). Only `selected` includes a rank and walk.
For `clearance`, the example above returns empty `original` and `replacement`
lists, `required` IDs `[10,20,30]`, `edits` of 4 and a shortest `script` of
zero-based corner indices. `invalid`, `impossible` and `refused` fail `--strict`
without a script. Only `impossible` proves that the walks cannot be connected.
For `turns`, check `wallet`, `label_limit`, `thresholds` and `result`.
Only `selected` includes a `fare`, `bends` and `walk`. `unaffordable` means
the wallet falls short. `no_path` means no representable route exists.
For `backups`, read the `total` and both `routes`. Each gives a `fare`,
`walk` and the listed doors it `uses`. `no_pair` means no two routes work.
`backups cap` also reports `ceiling` as decimal text and `node_limit` as a
number. `invalid` means a door needs correcting. Both `turns` and `backups`
can return `refused` with a reason and no partial answer. If the search ran
out of nodes, retry with more before ruling out a pair.
For `visits`, each round reports the actual `visits` and a `source`.
Only `quote` rounds include `total_visits`, `uncapped_price` and the selected
`cell` (null past the end). An `astar_fallback` round still honors the cap.
`field` and `split` return `goal` and `routes` on success. Load Split also
reports `monitors` with individual loads, `peak` and the supporting `cut`.
Yen returns `requested` and `alternatives` with one-based `rank`, `price`
and a `walk` from the Agent in `N`, `E`, `S`, `W` steps (`-` to stay put).
The single Agent's `steps` describes rank one. A refusal has no alternatives.
Door Pairs returns `singles` and `pairs` with cells and effects, without a
playable route.
Toll Windows reports the inclusive range and affected start when applicable.

### Try interchangeable bays in Path Lab

Run `just open-path-lab-corpus mapf`. Use `L` to pick a level. For the named
orders, press `S`, filter with `/grid-mapf-starter`, press Enter twice and
run with `r`. A* checks each trip separately and can miss a collision.
Press `P` to enter a preview. **`any` means every courier may use any Goal.**
Press `r` to rerun the named orders, which the preview leaves intact.

1. On `starter-edge-swap-conflict`, the named swap gives `Mixed`. Try `assign any`.
   Both couriers can stay put. Use `<` and `>` to inspect the assignments.
   This reports a hop bound of zero, with no walks to play.
2. On `starter-wait-required`, try `delays any 3 1,1`. The horizon is tick 3.
   Dates follow **ascending Goal iid**: here B0 is center and B1 is east,
   the reverse of the Rust example's input order. East needs one extra tick.
   Space plays both walks, including waits. Try `delays any 3 1,0` for an
   impossible request or `delays any 3 1,2` to finish without a delay.

Use one complete `JointMapf` case with cell endpoints, 2–64 Agents, at most
64 Goals and 16,384 cells. Omit `--agent` to include everyone. Scheduling
also requires one distinct bay per courier, distinct starts and at most
131,072 cell-ticks including tick zero. Each preview starts from the map.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-edge-swap-conflict --preview 'assign any'
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-wait-required --preview 'delays any 3 1,1'
```

Read `levels[].preview.bays` for Goal identifiers and positions. `bound_only`
reports assignments. `scheduled` adds a `walk` per bay (`.` means wait) and
lists zero-based bay indices in `delayed`. `no_rescue` rules out a schedule
at the minimum hop count with these dates and horizon.

### Try departure times in Path Lab

On `starter-wait-required`, press `A` and select `f62044a8`. Press `P` and
enter `depart 4 0` to spawn at tick 0 and play through tick 4. The starter
plans the other courier's trip first. Press Space to watch your courier
wait one tick, move north and park at tick 2. Use `<` and `>` to change
the spawn without rerouting the other courier. Starting at 1 still arrives
at 2, but now the courier is absent at tick 0. Starting at 4 is too late.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-wait-required --agent f62044a8 --preview 'depart 4 0'
```

`depart H T` keeps named Goals. Use one complete `JointMapf` case with
explicit Goal links, 2–64 Agents, at most 64 Goals, 16,384 cells and
131,072 cell-ticks including tick zero. Select one Agent and omit `--budget`.
In `levels[].preview`, `fixed` shows traffic from tick zero and `bands`
lists [inclusive departure ranges](#choose-a-spawn-around-fixed-traffic).
`arrived` includes the earliest arrival and a walk starting at `T`.
`miss` rules out that tick for this traffic. `fixed_failed` and `refused`
leave the answer unknown.

### Try a closure in Path Lab

Open `just open-path-lab-corpus mapf`, select `starter-vertex-conflict`,
press `P` and enter `reroute 4 1,1`. The starter issues `SS..` and `.EE.`
in ascending Agent iid order. Each dot is a wait. Both couriers use the
center, so both need new orders. One repair is `ESSW` and `NEES`. Use `<`
and `>` to compare couriers, Space to play and Timeline `h`/`l` to step.
Each request starts from the original map. `P` then `clear` drops the preview.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/mapf/world.ldtk \
  --run --level starter-vertex-conflict --preview 'reroute 4 1,1' --strict
```

In `levels[].preview`, compare `direct_hits` with `changed_ids`. Only
`repaired` includes `changed_ids`, empty for `reroute 4 0,0`. Try the same
center closure at three different deadlines:

| Request | Result | What you know |
| --- | --- | --- |
| `reroute 2 1,1` | `issue_failed` | The starter could not issue the original plan. |
| `reroute 3 1,1` | `impossible` | No repair meets tick 3. |
| `reroute 256 1,1` | `refused` | The search hits a work limit even though the four-tick detour still works. |

`reroute H X,Y` needs one complete `JointMapf` case with Cell endpoints,
explicit named Goal links, 2–64 Agents, at most 64 Goals and 16,384 cells.
Omit `--budget`. The [repair limits](#reroute-the-fewest-couriers) apply.

### Try waypoint shortcuts in Path Lab

Open `just open-path-lab-corpus any-angle` and select `aa-legal-corner-touch`.
Press `P` and enter `shortcut 3,2 3,2`. Path Lab adds the Agent and Goal as
stops 0 and 3. Press `<` or `>` to inspect each input: it keeps the first
visit to `(3,2)` and skips the second. Press Space to play the two legs.
Try `shortcut` alone to see why the direct leg fails on this map.

```sh
cargo run -q -p condor-path-lab -- tools/condor-path-lab/corpus/any-angle/world.ldtk \
  --run --level aa-legal-corner-touch --preview 'shortcut 3,2 3,2'
```

Select one independent Agent with `PlanarX/Y` on both endpoints. Use a
unit-cost `GridContinuous` level and omit `--budget`. `levels[].preview`
includes `original` in travel order. A `found` result adds `kept_indices`
(`[0,1,3]` here) and `length` (about 5.841619). A `refused` result gives a
reason. Recheck the original route after editing the map.

## Useful Commands

- Fast focused test: `just test-fast <target>`
- Broad `just test-all`, `just test-full`, and `just ci` entrypoints are
  intentionally disabled because workspace-wide capture/stress binaries can
  run for hours or days; use scoped package/target recipes at all times.
- Exact oracle differential (explicit, serial): `just test-oracle <test-name>`
- Story stress evidence (explicit, serial): `just test-story-stress`
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo audit --deny warnings`
- Filtered benchmark evidence: `just bench-any-angle-promotion -- <Criterion args>`
- Compile one benchmark lane only: `just bench-compile-one any_angle_promotion`
- `cargo run -p condor-bench --example capture_benchmark_report -- uniform bfs`
- `cargo run -p condor-bench --example capture_benchmark_report -- community-derived astar`
- `cargo run -p condor-bench --example capture_benchmark_report -- atlas astar`
- `cargo run -p condor-bench --example capture_continuous_shortest_path_map_report`
- `cargo run -p condor-bench --example capture_benchmark_progress_tracker`
- `cargo run -p condor-bench --example capture_community_benchmark_atlas`
- `cargo run -p condor-bench --example inspect_astar_rooms -- community-derived mai-rts-frontier-96x64`
- `cargo run -p condor-bench --example capture_benchmark_report -- navmesh polyanya`
- `cargo run -p condor-bench --example capture_dynamic_navmesh_report`
- `cargo run -p condor-bench --example capture_preprocessed_grid_report`
- `cargo run -p condor-lab --bin condor-lab`
- `cargo run -p condor-lab --bin condor-lab -- --summary`

## Roadmap

Condor's next wave is less about adding one more narrow variant and more about
making the library broader, easier to inspect, and stronger on shared
benchmarks.

- [ ] Broaden the benchmark atlas with further derived families informed by
      community datasets such as Moving AI and cross-representation sets like
      Iron Harvest.
- [x] Add `condor-lab`, a read-only terminal workspace for browsing solver
      picks, consumer surfaces, benchmark coverage, stability rows, and atlas
      metadata.
- [ ] Extend prepared static-grid solver evidence beyond the current neutral
      baseline and HPA* consumer to families such as subgoal and database-backed
      approaches.
- [x] Add starter multi-agent pathfinding planning on top of the MAPF
      validation foundation.
- [ ] Add dynamic and tactical navmesh routing, including update-aware mesh
      handling and replanning.
- [x] Add a public benchmark tracker that makes progress, gaps, and standings
      easier to inspect than raw artifacts alone.
