# Condor guides

For your first trip, [run A* on a two-row map](../README.md#find-a-path-around-a-wall).
For a game you already have, start with its map and the question you need to answer.

| Task | Guide |
| --- | --- |
| Choose an algorithm, enable a Cargo feature or limit a search | [Solvers and search limits](solvers.md) |
| Route around obstacles or across a mesh of convex cells | [Polygons and navmeshes](geometry.md) |
| Prepare a grid once for several trips | [Map reuse](reuse.md) |
| Inspect a solver or try a proposal on an LDtk level | [Condor Lab and Path Lab](labs.md) |
| Compare setup, query cost and search results | [Benchmarks and reports](benchmarks.md) |

## Grid workflows

These 24 public APIs require the `grid` feature **from this repository**.
The [0.7.2 release](https://docs.rs/condor-for-games/0.7.2/condor/) doesn't
include them. Run the [examples](../examples/README.md#running-examples) from
the repository root. To use them in a neighboring game project, point Cargo
at your local clone instead of crates.io:

```toml
[dependencies]
condor = { package = "condor-for-games", path = "../condor", default-features = false, features = ["grid"] }
```

### Reuse a map

| What changes between trips? | Use |
| --- | --- |
| Both endpoints, on terrain with repeated rows or columns | [`TerrainSkeleton`](reuse.md#reuse-a-terrain-skeleton) |
| The start, with one fixed depot and the exact walk A* would choose | [`CanonicalAStarField`](reuse.md#route-many-orders-to-one-depot) |
| Walls and prices, with one fixed depot | [`RepairableAStarField`](reuse.md#repair-routes-after-an-edit) |
| The orders to spread across crossings without raising fares | [`LoadSplit`](reuse.md#spread-orders-across-crossings) |

### Compare routes

| What do you want to show the player? | Use |
| --- | --- |
| The number of cheapest walks | [`ShortestPathCount`](routes.md#count-and-play-cheapest-walks) |
| A playable list of those walks | [`AllOptimalPaths`](routes.md#count-and-play-cheapest-walks) |
| Which exact fares are possible without revisiting a tile | [`FareMenu`](routes.md#count-routes-by-exact-fare) |
| The first few loopless routes in price order, including pricier ones | [`YenKShortest`](routes.md#rank-patrols) |
| One cheapest walk per group of interchangeable corner turns | [`RouteClasses`](routes.md#browse-cheapest-route-classes) |
| A walk that takes exactly two extra steps | [`TwoStepDetours`](routes.md#take-a-two-step-detour) |
| The fewest bends within a wallet | [`TurnBudget`](routes.md#spend-fewer-turns) |
| Which optional stops to skip without adding a bend | [`shortcut_waypoints`](routes.md#skip-optional-waypoints-in-order) |

### Test an edit or closure

| What do you need to know? | Use |
| --- | --- |
| Which bookings must pause while a route changes? | [`RouteEdit`](edits.md#pause-bookings-during-a-route-edit) |
| Which pair of routes covers any one listed gate failure? | [`BackupRoutes`](edits.md#print-two-backup-routes) |
| Which gates or pairs would eliminate every cheapest route? | [`DoorCuts`](edits.md#plan-door-repairs) |
| Which walk will A* choose after several gates change? | [`DoorAtlas`](edits.md#preview-one-trip-in-a-game-editor) |
| What will a road or wall stroke cost? | [`EditBand`](edits.md#preview-one-trip-in-a-game-editor) |
| Which tile does A* expand fifth? Will five visits suffice? | [`DoorVisits`](edits.md#inspect-the-expansion-order-after-door-edits) |
| Can a player keep their chosen side of a tower at the best price? | [`RoutePins`](edits.md#keep-player-choices-or-check-a-toll) |
| Will a new toll change anyone's A* walk to a depot? | [`TollWindows`](edits.md#keep-player-choices-or-check-a-toll) |

### Schedule couriers

| What can change? | Use |
| --- | --- |
| One courier's spawn time around fixed traffic | [`DepartureWindows`](dispatch.md#choose-a-spawn-around-fixed-traffic) |
| As few issued orders as possible after one tile closes | [`reroute_after_closure`](dispatch.md#reroute-the-fewest-couriers) |
| Which courier gets which bay, without scheduling the walks | [`MapfTargetAssignment`](dispatch.md#assign-interchangeable-bays) |
| Bay deadlines by one tick, with collision-free walks | [`BayDelays`](dispatch.md#reschedule-bay-deadlines) |

For the full list of imports in this checkout, see the [crate root](../src/lib.rs)
or run `cargo doc --all-features --no-deps --open` from the repository root.
