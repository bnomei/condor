# Route through polygons and navmeshes

[All guides](README.md) · [Cargo features](solvers.md#enable-only-the-features-you-need) · [Runnable examples](../examples/README.md)

Use a `PolygonScene` if you have obstacle outlines. Use a `Navmesh` if you
already know the walkable cells and the portals between them. Both take
`Point2` world coordinates and measure length in world units. If you have
only tiles, try [any-angle grid routing](../examples/any_angle_pathfinding.rs).

## Route around polygonal obstacles

Enable `polygonal` or keep the default features. Start with `VisibilityGraph`
for one exact path. If many queries share a start, build a
`ContinuousShortestPathMap` once and query each goal. Rebuild when the source
or scene changes. The two approaches should agree on the length even when
several routes tie.

```rust
use condor::{
    ContinuousShortestPathMap, Point2, Polygon, PolygonPathfinder, PolygonScene,
    PolygonSearchRequest, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    VisibilityGraph, WorldBounds,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PolygonScene {
        world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(6.0, 6.0)),
        obstacles: vec![Polygon::new(vec![
            Point2::new(2.0, 1.0), Point2::new(3.0, 1.0),
            Point2::new(3.0, 3.0), Point2::new(2.0, 3.0),
        ])],
    };
    let start = Point2::new(0.5, 0.5);
    let goal = Point2::new(4.5, 2.5);
    let trip = PolygonSearchRequest::new(start, goal);
    scene.validate(trip)?;
    let direct = VisibilityGraph.search(&scene, trip)?;
    let map = ContinuousShortestPathMap.preprocess(&scene, start)?;
    let repeated = map.query(goal)?;
    assert!(direct.is_found());
    assert!((direct.cost().unwrap() - repeated.cost().unwrap()).abs() < 1e-9);
    Ok(())
}
```

`TopologicalFractureSearch` is another exact solver with the same
`PolygonPathfinder` interface. See the [single-trip](../examples/polygonal_pathfinding.rs)
and [fixed-source](../examples/fixed_source_polygonal.rs) programs for each
call pattern. Both build the scene in code. For sample scenes, the
[`polygonal` module](../src/polygonal.rs) also provides `load_polygon_scene_pack`.

## Cross a navmesh

`Polyanya` is included in the default `full` feature. If you disable default
features, enable `polyanya`; it implies `navmesh`, not the other way around.

Use convex cells with non-overlapping interiors on one plane. A portal joins
two cells at their shared edge. In the [two-room example](../examples/navmesh_pathfinding.rs),
the direct route crosses the portal and has length 3. `PolyanyaBuilder`
reuses cell bounds, connectivity and portal data for later searches.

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

For a globally shortest path across corridors, use `Polyanya`. For a path
within a selected corridor, compare `ChannelSearch`, tactical `TAStar` and
the prepared `TRAStarBuilder`. A shortest path in the chosen corridor can
still be longer than one through a different corridor.

## Close a portal and rebuild

Use `DynamicNavmeshState` to enable or disable existing cells and portals.
An update invalidates prepared data. `DynamicPreparedNavmeshQuery::run`
applies the updates, builds a fresh snapshot and checks connectivity before
and after preprocessing. Closing the only portal here separates the rooms.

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

Run `cargo run --example dynamic_navmesh_updates` from the repository root.
The [example](../examples/dynamic_navmesh_updates.rs) prints `updates=1 stale=false`
because the rebuild finished. The flag describes freshness, not reachability.
Availability updates don't generate mesh geometry, repair a prepared index
incrementally or steer an agent. See [reports](benchmarks.md#capture-reports)
to inspect the rebuild steps.
