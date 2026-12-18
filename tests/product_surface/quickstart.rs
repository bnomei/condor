use std::error::Error;

use condor::{
    AStar, Cell, ContinuousShortestPathMap, Grid, Navmesh, NavmeshCell, NavmeshPathfinder,
    NavmeshPortal, NavmeshQuery, Pathfinder, Point, Point2, Polyanya, Polygon, PolygonPathfinder,
    PolygonScene, PolygonSearchRequest, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    PreparedNavmeshBuilder, SearchRequest, SolverPortfolio, SolverUseCase, TRAStarBuilder,
    VisibilityGraph,
};

#[test]
fn quickstart_suite_smoke() -> Result<(), Box<dyn Error>> {
    let recommendation = SolverPortfolio::recommend(SolverUseCase::StaticUnweightedGrid);
    assert_eq!(recommendation.solver_surface().public_entrypoint(), "AStar");

    let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
    grid.set_cell(Point::new(2, 2), Cell::Blocked)?;
    let grid_result = AStar.search(
        &grid,
        SearchRequest::new(Point::new(0, 0), Point::new(4, 4)),
    )?;
    assert!(grid_result.is_found());

    let scene = build_polygon_scene();
    scene.validate(PolygonSearchRequest::new(
        Point2::new(0.5, 0.5),
        Point2::new(4.5, 4.5),
    ))?;
    let poly_result = VisibilityGraph.search(
        &scene,
        PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(4.5, 4.5)),
    )?;
    assert!(poly_result.is_found());

    let map = ContinuousShortestPathMap.preprocess(&scene, Point2::new(0.5, 0.5))?;
    let map_result = map.query(Point2::new(4.5, 2.5))?;
    assert!(map_result.is_found());

    let (navmesh, query) = quickstart_navmesh();
    navmesh.validate()?;
    assert!(Polyanya.search(&navmesh, query)?.is_found());

    let prepared = TRAStarBuilder.preprocess(&navmesh)?;
    assert!(prepared.search(query)?.is_found());

    Ok(())
}

fn quickstart_navmesh() -> (Navmesh, NavmeshQuery) {
    let navmesh = Navmesh::new(
        vec![
            NavmeshCell::new(
                "left",
                vec![
                    Point2::new(0.0, 0.0),
                    Point2::new(2.0, 0.0),
                    Point2::new(2.0, 2.0),
                    Point2::new(0.0, 2.0),
                ],
            ),
            NavmeshCell::new(
                "right",
                vec![
                    Point2::new(2.0, 0.0),
                    Point2::new(4.0, 0.0),
                    Point2::new(4.0, 2.0),
                    Point2::new(2.0, 2.0),
                ],
            ),
        ],
        vec![NavmeshPortal {
            left_cell: 0,
            right_cell: 1,
            start: Point2::new(2.0, 0.0),
            end: Point2::new(2.0, 2.0),
        }],
    );
    (
        navmesh,
        NavmeshQuery::new(Point2::new(0.5, 1.0), Point2::new(3.5, 1.0)),
    )
}

fn build_polygon_scene() -> PolygonScene {
    let bounds = condor::polygonal::WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(6.0, 6.0));
    let blocker = Polygon::new(vec![
        Point2::new(2.0, 1.0),
        Point2::new(3.0, 1.0),
        Point2::new(3.0, 3.0),
        Point2::new(2.0, 3.0),
    ]);
    PolygonScene {
        world_bounds: bounds,
        obstacles: vec![blocker],
    }
}
