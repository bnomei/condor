//! End-to-end quickstart across grid, polygonal, and navmesh surfaces.

use std::error::Error;

use condor::{
    AStar, Cell, ContinuousShortestPathMap, Grid, Navmesh, NavmeshCell, NavmeshPortal,
    NavmeshQuery, Pathfinder, Point, Point2, Polygon, PolygonPathfinder, PolygonScene,
    PolygonSearchRequest, PolygonShortestPathMap, PolygonShortestPathMapBuilder,
    PreparedNavmeshBuilder, SearchRequest, SolverPortfolio, SolverUseCase, TRAStarBuilder,
    VisibilityGraph,
};

fn main() -> Result<(), Box<dyn Error>> {
    print_solver_portfolio();
    run_grid_search()?;

    let scene = build_polygon_scene();
    run_polygon_search(&scene)?;
    run_repeated_polygon_map(&scene)?;

    run_navmesh_query()?;

    println!(
        "FieldDStar remains a watch-level lane from the solver portfolio; treat it as guidance rather than a quickstart default."
    );

    Ok(())
}

fn print_solver_portfolio() {
    println!("quickstart: solver portfolio recommendations (use-now lanes)");
    for use_case in [
        SolverUseCase::StaticUnweightedGrid,
        SolverUseCase::ExactNavmeshRouting,
        SolverUseCase::InterpolatedDynamicReplanning,
    ] {
        let recommendation = SolverPortfolio::recommend(use_case);
        println!(
            "  {use_case:?}: {} via {} ({:?})",
            recommendation.solver_surface().public_entrypoint(),
            recommendation.solver_surface().integration_surface(),
            recommendation.status()
        );
    }
    println!();
}

fn run_grid_search() -> Result<(), Box<dyn Error>> {
    println!("quickstart: grid search with AStar");
    let mut grid = Grid::new(5, 5).expect("grid dimensions are valid");
    grid.set_cell(Point::new(2, 2), Cell::Blocked)?;
    let request = SearchRequest::new(Point::new(0, 0), Point::new(4, 4));
    let result = AStar.search(&grid, request)?;
    println!(
        "  path found: {} with {} visited nodes",
        result.is_found(),
        result.visited_nodes()
    );
    println!();
    Ok(())
}

fn run_polygon_search(scene: &PolygonScene) -> Result<(), Box<dyn Error>> {
    println!("quickstart: polygon search with VisibilityGraph");
    let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(4.5, 4.5));
    scene.validate(request)?;
    let result = VisibilityGraph.search(scene, request)?;
    println!(
        "  path found: {} path cost: {:?}",
        result.is_found(),
        result.cost()
    );
    println!();
    Ok(())
}

fn run_repeated_polygon_map(scene: &PolygonScene) -> Result<(), Box<dyn Error>> {
    println!("quickstart: repeated polygon query via ContinuousShortestPathMap");
    let source = Point2::new(0.5, 0.5);
    let goal = Point2::new(4.5, 2.5);
    let map = ContinuousShortestPathMap.preprocess(scene, source)?;
    let result = map.query(goal)?;
    println!(
        "  source={} goal={} cost={:?}",
        formatted_point2(source),
        formatted_point2(goal),
        result.cost()
    );
    println!();
    Ok(())
}

fn run_navmesh_query() -> Result<(), Box<dyn Error>> {
    println!("quickstart: navmesh query with TRAStarBuilder");
    let (navmesh, query) = quickstart_navmesh();
    let prepared = TRAStarBuilder.preprocess(&navmesh)?;
    let result = prepared.search(query)?;
    println!("  two-cell route found={}", result.is_found(),);
    println!();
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

fn formatted_point2(point: Point2) -> String {
    format!("({:.1}, {:.1})", point.x, point.y)
}
