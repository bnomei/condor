# Examples

User-facing example programs demonstrating CONDOR pathfinding capabilities.

## Examples in This Directory

Each example is a complete, caller-owned demonstration of one public surface:

- **grid_pathfinding.rs** and **weighted_grid_pathfinding.rs** — basic grid search
- **preprocessed_grid.rs** — build-once/query-many static grid workflow
- [terrain_skeleton.rs](terrain_skeleton.rs): reuse one weighted map across trips, compare the exact walks with A* and rebuild after a toll change
- [count_escapes.rs](count_escapes.rs): count cheapest escapes before and after a bridge toll increase
- [courier_walks.rs](courier_walks.rs): preview two cheapest deliveries and check whether more walks tie
- [exact_fares.rs](exact_fares.rs): see which vouchers a courier can spend exactly before and after one toll changes
- [patrol_routes.rs](patrol_routes.rs): rank loopless patrols with `YenKShortest` and rerank after a toll change
- [route_classes.rs](route_classes.rs): reduce 18 cheapest warehouse walks to two choices and rebuild after a closure
- [route_clearance.rs](route_clearance.rs): pause three tickets for four market edits even though both walks are clear
- [two_step_detours.rs](two_step_detours.rs): play a four-turn ferry crossing and identify a player's walk by rank
- [turn_budget.rs](turn_budget.rs): set the fruit cart's wallet to choose the fewest affordable bends
- [backup_routes.rs](backup_routes.rs): pick a card after a gate jams or compare four per-ticket ceilings on the Ferry trip
- [door_cuts.rs](door_cuts.rs): use `DoorCuts` to spot gate repairs that raise the fare or block a trip
- **[route_previews.rs](route_previews.rs)** — compare a courier's gate settings and proposed map edits with `DoorAtlas` and `EditBand`
- [door_visits.rs](door_visits.rs): inspect A* expansion ranks, cap a trip and fall back to fresh search on the edited grid
- [route_pins.rs](route_pins.rs): keep player choices around two towers or explain why they conflict
- [toll_windows.rs](toll_windows.rs): reprice a ferry and find a courier who needs new orders
- [canonical_astar_field.rs](canonical_astar_field.rs): match A* walks to a shared goal before and after a toll change
- [repairable_astar_field.rs](repairable_astar_field.rs): repair a patrol's walk after a gate discount changes the route at equal cost
- [load_split.rs](load_split.rs): spread seven orders over three crossings without increasing any fare
- [departure_windows.rs](departure_windows.rs): play two trips past a van and see why a later spawn arrives sooner
- [reroute_after_closure.rs](reroute_after_closure.rs): replay three changed orders after just one courier loses a tile
- [mapf_target_assignment.rs](mapf_target_assignment.rs): compare a named swap with a separately validated order when either bay will do
- [bay_delays.rs](bay_delays.rs): find a one-tick postponement and retry changed deadlines on the same shift
- **any_angle_pathfinding.rs** — any-angle grid search
- [shortcut_waypoints.rs](shortcut_waypoints.rs): skip optional stops, compare the farthest visible stop and replay a map edit and undo
- **polygonal_pathfinding.rs** and **fixed_source_polygonal.rs** — exact and repeated polygonal queries
- **navmesh_pathfinding.rs** — exact online and prepared navmesh routing with Polyanya
- **dynamic_navmesh_updates.rs** — rebuild prepared data after navmesh availability changes
- **solver_selection.rs** — choose a current public entrypoint

## Developer Tools

Development and infrastructure tools (capture, seed, analysis, evaluation) have been moved to:

- **dev/condor-bench/examples/** — Governance, measurement, and analysis tools for CONDOR maintainers

## Running Examples

Each example can be run independently. Refer to the repository's main README for build and execution instructions.

These examples use exports from this checkout that are absent from the
0.7.2 release. They need only `grid`:

```sh
cargo run --locked --no-default-features --features grid --example terrain_skeleton
cargo run --locked --no-default-features --features grid --example count_escapes
cargo run --locked --no-default-features --features grid --example courier_walks
cargo run --locked --no-default-features --features grid --example exact_fares
cargo run --locked --no-default-features --features grid --example patrol_routes
cargo run --locked --no-default-features --features grid --example route_classes
cargo run --locked --no-default-features --features grid --example route_clearance
cargo run --locked --no-default-features --features grid --example two_step_detours
cargo run --locked --no-default-features --features grid --example turn_budget -- 7
cargo run --locked --no-default-features --features grid --example backup_routes -- south
cargo run --locked --no-default-features --features grid --example backup_routes -- ferry
cargo run --locked --no-default-features --features grid --example door_cuts
cargo run --locked --no-default-features --features grid --example route_previews
cargo run --locked --no-default-features --features grid --example door_visits
cargo run --locked --no-default-features --features grid --example route_pins
cargo run --locked --no-default-features --features grid --example toll_windows
cargo run --locked --no-default-features --features grid --example canonical_astar_field
cargo run --locked --no-default-features --features grid --example repairable_astar_field
cargo run --locked --no-default-features --features grid --example load_split
cargo run --locked --no-default-features --features grid --example departure_windows
cargo run --locked --no-default-features --features grid --example reroute_after_closure
cargo run --locked --no-default-features --features grid --example mapf_target_assignment
cargo run --locked --no-default-features --features grid --example bay_delays
cargo run --locked --no-default-features --features grid --example shortcut_waypoints
```

## Contributing Examples

To add a new user example:

1. Create a new `.rs` file in this directory following the naming convention
2. Ensure it compiles and runs successfully
3. Document its purpose in this README
4. Submit a PR with the new example
