# Compare routes for one trip

[All guides](README.md) · [Preview edits](edits.md) · [Try routes in Path Lab](labs.md#try-grid-previews-in-path-lab)

For one cheapest walk, [start with A* or Dijkstra](solvers.md#choose-a-grid-solver).
For a menu, decide which alternatives count. A patrol may accept a pricier
street, while a player choosing a side of a tower may only care about the
cheapest routes. These examples need `grid` from [the checkout](README.md#grid-workflows).
They aren't in 0.7.2. Run commands from the repository root.

- [Count or list cheapest walks](#count-and-play-cheapest-walks), [group corner swaps](#browse-cheapest-route-classes) or [rank patrols by price](#rank-patrols).
- [Spend an exact fare](#count-routes-by-exact-fare), [take two extra steps](#take-a-two-step-detour) or [minimize bends](#spend-fewer-turns).
- [Skip optional waypoints](#skip-optional-waypoints-in-order) on an existing route.

## Count and play cheapest walks

In [the escape example](../examples/count_escapes.rs), the bridge costs three
and the tunnel takes three unit steps before the exit. Both walks cost four.
Raising the bridge toll to four leaves one cheapest escape. Count individual
point sequences with `ShortestPathCount`, or ask `AllOptimalPaths` for walks
to play.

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

`count` returns `OptimalPathCountResult`. A found outcome contains
`OptimalPathCount { cost, paths }`.
`paths` is exact below `u64::MAX`. At that value it means **at least** that
many: additions saturate, so a larger total looks like an exact maximum.
Corner swaps count separately. The [warehouse](#browse-cheapest-route-classes)
has 18 cheapest walks but only two `RouteClasses` choices.

`enumerate` returns `AllOptimalPathsResult`. It walks backward depth first
from the goal, trying predecessors
in `+y`, `-y`, `+x`, `-x` order and returns each `Path` from start to goal.
Increasing `max_paths` preserves the prefix. A list shorter than the cap is
complete. At the cap, compare its length with `paths` on the same trip:
an equal exact count confirms completeness, and a larger count means more
walks remain. The [courier example](../examples/courier_walks.rs) does this.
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

[Try both queries in Path Lab](labs.md#try-grid-previews-in-path-lab). Condor Lab
lists both examples under **Consumer Surfaces**. Run them from the checkout:

```sh
cargo run --locked --no-default-features --features grid --example count_escapes
cargo run --locked --no-default-features --features grid --example courier_walks
```

## Count routes by exact fare

A courier must spend an eight-credit voucher exactly. In the
[fare example](../examples/exact_fares.rs), travel from top left to bottom right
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
comparison commands. In [Path Lab](labs.md#try-grid-previews-in-path-lab), use
`fares 0` to see which prices remain possible on your map.

```sh
cargo run --locked --no-default-features --features grid --example exact_fares
```

## Rank patrols

The [patrol example](../examples/patrol_routes.rs) ranks two cheap streets and
a shorter, pricier crossing. Trips move in four directions and pay for each
cell after the free start. Rerun after edits.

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

`YenKShortest::k_shortest` returns `KShortestPathsResult`. A found outcome
contains up to `k` distinct loopless paths (default 3) in nondecreasing
price order. They may overlap. The first matches unlimited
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
every cheapest route. Use [`DoorCuts`](edits.md#plan-door-repairs) for that question.

## Browse cheapest route classes

In the [warehouse](../examples/route_classes.rs), a cart at `(0,1)` must reach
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

## Take a two-step detour

The [ferry](../examples/two_step_detours.rs) leaves on turn four. The shortest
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

Neither `TwoStepDetours` nor `RouteClasses` limits search work or memory by
rank. Rebuild after edits and identify the walk again: a legal walk can move
to a different rank.

```sh
cargo run --locked --no-default-features --features grid --example two_step_detours
```

## Spend fewer turns

The [fruit cart](../examples/turn_budget.rs) travels from `(0,0)` to `(3,0)`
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

## Skip optional waypoints in order

In the [shortcut example](../examples/shortcut_waypoints.rs), start at `(0,0)` on
a 3×3 grid with the center blocked. Move right, right, down, right, down, down.
Stop 4 at `(3,1)` is the farthest visible stop from the start. Going there
and then down costs √10 + 2 ≈ 5.162278. **Keep stop 3 at `(2,1)` instead**:
two equal legs cost 2√5 ≈ 4.472136. Open the center and the direct diagonal
costs √18 ≈ 4.242641. Undo the edit and the route goes through stop 3 again.

Call `let result = condor::shortcut_waypoints(&grid, &stops)?;` with a slice
of `condor::Point2` grid vertices. The result is a `WaypointShortcut`.
Play `result.path().points()` and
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
and comparison commands. In [Path Lab](labs.md#try-waypoint-shortcuts-in-path-lab),
repeat a stop to see which visit the shortcut keeps.

```sh
cargo run --locked --no-default-features --features grid --example shortcut_waypoints
```
