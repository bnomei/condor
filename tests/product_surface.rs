#![allow(clippy::duplicate_mod)]

//! Consumer contracts for `condor` search outcomes and public import paths.
//! Type checks ensure re-exports use the owning crates' types, not wrappers.

#[path = "product_surface/invalid_input_boundaries.rs"]
mod invalid_input_boundaries;
#[path = "product_surface/quickstart.rs"]
mod quickstart;
#[path = "product_surface/solver_portfolio_api.rs"]
mod solver_portfolio_api;
#[path = "product_surface/solver_portfolio_catalog.rs"]
mod solver_portfolio_catalog;

fn expect_valid<T, E: std::fmt::Debug>(result: Result<T, E>) -> T {
    result.expect("test outcome should be valid")
}

#[test]
fn search_outcome_methods_cover_all_public_result_families() {
    use condor::{
        AnyAnglePath, AnyAngleSearchResult, AnyAngleSearchStats, NavmeshPath, NavmeshSearchResult,
        NavmeshSearchStats, Path, Point, Point2, PolygonPath, PolygonSearchResult,
        PolygonSearchStats, SearchOutcome, SearchResult, SearchStats,
    };

    let grid: SearchResult = Ok(SearchOutcome::found(
        Path::from_steps(vec![Point::new(0, 0), Point::new(1, 0)]).expect("non-empty grid path"),
        SearchStats { visited_nodes: 2 },
    ));
    let grid = expect_valid(grid);
    let grid_cost: Option<usize> = grid.cost();
    let grid_visits: usize = grid.visited_nodes();
    assert_eq!(grid_cost, Some(1));
    assert_eq!(grid_visits, 2);

    let any_angle: AnyAngleSearchResult = Ok(SearchOutcome::found(
        AnyAnglePath::from_points(vec![Point2::new(0.0, 0.0), Point2::new(3.0, 4.0)])
            .expect("non-empty any-angle path"),
        AnyAngleSearchStats { visited_nodes: 3 },
    ));
    let any_angle = expect_valid(any_angle);
    let any_angle_cost: Option<f64> = any_angle.cost();
    let any_angle_visits: usize = any_angle.visited_nodes();
    assert_eq!(any_angle_cost, Some(5.0));
    assert_eq!(any_angle_visits, 3);

    let polygonal: PolygonSearchResult = Ok(SearchOutcome::found(
        PolygonPath::from_points(vec![Point2::new(0.0, 0.0), Point2::new(0.0, 2.0)])
            .expect("non-empty polygonal path"),
        PolygonSearchStats { visited_nodes: 4 },
    ));
    let polygonal = expect_valid(polygonal);
    let polygonal_cost: Option<f64> = polygonal.cost();
    let polygonal_visits: usize = polygonal.visited_nodes();
    assert_eq!(polygonal_cost, Some(2.0));
    assert_eq!(polygonal_visits, 4);

    let navmesh_path: NavmeshPath =
        PolygonPath::from_points(vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)])
            .expect("non-empty navmesh path");
    let navmesh: NavmeshSearchResult = Ok(SearchOutcome::found(
        navmesh_path,
        NavmeshSearchStats { visited_nodes: 5 },
    ));
    let navmesh = expect_valid(navmesh);
    let navmesh_cost: Option<f64> = navmesh.cost();
    let navmesh_visits: usize = navmesh.visited_nodes();
    assert_eq!(navmesh_cost, Some(1.0));
    assert_eq!(navmesh_visits, 5);
}

#[test]
fn polygonal_point2_reexport_is_the_core_type() {
    let facade_point = condor::polygonal::Point2::new(1.0, 2.0);
    let core_point: condor_core::Point2 = facade_point;

    assert_eq!(core_point, condor::Point2::new(1.0, 2.0));
}

#[test]
fn geometry_facade_reexports_are_owner_types() {
    let module_polygon_path: condor_geometry::continuous::PolygonPath =
        condor::continuous::PolygonPath::from_points(vec![condor_geometry::Point2::new(1.0, 2.0)])
            .expect("one point is a valid polygon path");
    let top_level_polygon_path: condor_geometry::continuous::PolygonPath =
        condor::PolygonPath::from_points(vec![condor_geometry::Point2::new(3.0, 4.0)])
            .expect("one point is a valid polygon path");

    let module_shortest_path_map: condor_geometry::shortest_path_map::ContinuousShortestPathMap =
        condor::shortest_path_map::ContinuousShortestPathMap;
    let top_level_shortest_path_map: condor_geometry::shortest_path_map::ContinuousShortestPathMap =
        condor::ContinuousShortestPathMap;

    let module_topological_fracture_search:
        condor_geometry::topological_fracture_search::TopologicalFractureSearch =
        condor::topological_fracture_search::TopologicalFractureSearch;
    let top_level_topological_fracture_search:
        condor_geometry::topological_fracture_search::TopologicalFractureSearch =
        condor::TopologicalFractureSearch;

    let module_visibility_graph: condor_geometry::visibility_graph::VisibilityGraph =
        condor::visibility_graph::VisibilityGraph;
    let top_level_visibility_graph: condor_geometry::visibility_graph::VisibilityGraph =
        condor::VisibilityGraph;

    let _ = (
        module_polygon_path,
        top_level_polygon_path,
        module_shortest_path_map,
        top_level_shortest_path_map,
        module_topological_fracture_search,
        top_level_topological_fracture_search,
        module_visibility_graph,
        top_level_visibility_graph,
    );
}

#[test]
fn grid_facade_reexports_are_owner_types_and_macro() {
    let module_point: condor_grid::point::Point = condor::point::Point::new(1, 2);
    let top_level_point: condor_grid::Point = condor::Point::new(3, 4);

    let module_path: condor_grid::path::Path =
        condor::path::Path::from_steps(vec![module_point]).expect("non-empty grid path");
    let top_level_path: condor_grid::Path =
        condor::Path::from_steps(vec![top_level_point]).expect("non-empty grid path");

    let module_grid: condor_grid::grid::Grid =
        condor::grid::Grid::new(2, 2).expect("grid dimensions are valid");
    let top_level_grid: condor_grid::Grid =
        condor::Grid::new(2, 2).expect("grid dimensions are valid");
    let macro_grid: condor_grid::Grid = condor::grid!["..", ".#"].expect("rows are valid");

    let module_request: condor_grid::search::SearchRequest =
        condor::search::SearchRequest::new(module_point, top_level_point);
    let top_level_request: condor_grid::SearchRequest =
        condor::SearchRequest::new(top_level_point, module_point);
    let module_outcome: condor_grid::search::SearchOutcome<
        condor_grid::Path,
        condor_grid::SearchStats,
    > = condor::search::SearchOutcome::found(module_path, condor::SearchStats { visited_nodes: 1 });
    let top_level_outcome: condor_grid::SearchOutcome<condor_grid::Path, condor_grid::SearchStats> =
        condor::SearchOutcome::found(top_level_path, condor::SearchStats { visited_nodes: 2 });

    let _ = (
        module_grid,
        top_level_grid,
        macro_grid,
        module_request,
        top_level_request,
        module_outcome,
        top_level_outcome,
    );
}

#[test]
fn runtime_grid_facade_paths_are_owner_types() {
    use std::any::TypeId;

    let any_angle_request: condor_grid::any_angle::AnyAngleSearchRequest =
        condor::any_angle::AnyAngleSearchRequest::new(
            condor_grid::Point2::new(0.0, 0.0),
            condor_grid::Point2::new(1.0, 1.0),
        );
    let replanning_request: condor_grid::replanning::InterpolatedSearchRequest =
        condor::replanning::InterpolatedSearchRequest::new(
            condor_grid::Point2::new(0.5, 0.5),
            condor_grid::Point2::new(1.5, 1.5),
        );
    let flow_field_builder: condor_grid::flow_field::FlowFieldBuilder =
        condor::flow_field::FlowFieldBuilder::new();
    let mapf_objective: condor_grid::mapf::MapfObjective = condor::mapf::MapfObjective::Makespan;

    assert_eq!(
        TypeId::of::<condor::AnyAnglePath>(),
        TypeId::of::<condor_grid::AnyAnglePath>(),
    );
    assert_eq!(
        TypeId::of::<condor::algorithms::d_star_lite::DStarLite>(),
        TypeId::of::<condor_grid::algorithms::d_star_lite::DStarLite>(),
    );
    assert_eq!(
        TypeId::of::<condor::DStarLite>(),
        TypeId::of::<condor_grid::algorithms::d_star_lite::DStarLite>(),
    );
    assert_eq!(
        TypeId::of::<condor::FieldDStar>(),
        TypeId::of::<condor_grid::algorithms::field_d_star::FieldDStar>(),
    );
    assert_eq!(
        TypeId::of::<condor::FlowFieldBuilder>(),
        TypeId::of::<condor_grid::flow_field::FlowFieldBuilder>(),
    );
    assert_eq!(
        TypeId::of::<condor::MapfProblem>(),
        TypeId::of::<condor_grid::MapfProblem>(),
    );

    let _ = (
        any_angle_request,
        replanning_request,
        flow_field_builder,
        mapf_objective,
    );
}

#[test]
fn static_grid_facade_compatibility_paths_are_owner_types() {
    use std::any::TypeId;

    let _: condor_grid::algorithms::astar::AStar = condor::algorithms::astar::AStar;
    let _: condor_grid::algorithms::bfs::Bfs = condor::algorithms::bfs::Bfs;
    let _: condor_grid::algorithms::bidirectional_bfs::BidirectionalBfs =
        condor::algorithms::bidirectional_bfs::BidirectionalBfs;
    let _: condor_grid::algorithms::dijkstra::Dijkstra = condor::algorithms::dijkstra::Dijkstra;
    let _: condor_grid::algorithms::hpa_star::HPAStarBuilder =
        condor::algorithms::hpastar::HPAStarBuilder::default();
    let _: condor_grid::algorithms::jps_plus::JpsPlusBuilder =
        condor::algorithms::jps_plus::JpsPlusBuilder;
    let _: condor_grid::algorithms::jump_point_search::JumpPointSearch =
        condor::algorithms::jump_point_search::JumpPointSearch;
    let _: condor_grid::algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction =
        condor::algorithms::rectangular_symmetry_reduction::RectangularSymmetryReduction;
    let _: condor_grid::algorithms::subgoal_graph::SubgoalGraphBuilder =
        condor::algorithms::subgoal_graph::SubgoalGraphBuilder;

    assert_eq!(
        TypeId::of::<condor::AStar>(),
        TypeId::of::<condor_grid::AStar>()
    );
    assert_eq!(
        TypeId::of::<condor::Bfs>(),
        TypeId::of::<condor_grid::Bfs>()
    );
    assert_eq!(
        TypeId::of::<condor::BidirectionalBfs>(),
        TypeId::of::<condor_grid::BidirectionalBfs>(),
    );
    assert_eq!(
        TypeId::of::<condor::Dijkstra>(),
        TypeId::of::<condor_grid::Dijkstra>(),
    );
    assert_eq!(
        TypeId::of::<condor::HPAStarBuilder>(),
        TypeId::of::<condor_grid::HPAStarBuilder>(),
    );
    assert_eq!(
        TypeId::of::<condor::PreparedHPAStar>(),
        TypeId::of::<condor_grid::PreparedHPAStar>(),
    );
    assert_eq!(
        TypeId::of::<condor::JpsPlusBuilder>(),
        TypeId::of::<condor_grid::JpsPlusBuilder>(),
    );
    assert_eq!(
        TypeId::of::<condor::PreparedJpsPlus>(),
        TypeId::of::<condor_grid::PreparedJpsPlus>(),
    );
    assert_eq!(
        TypeId::of::<condor::JumpPointSearch>(),
        TypeId::of::<condor_grid::JumpPointSearch>(),
    );
    assert_eq!(
        TypeId::of::<condor::RectangularSymmetryReduction>(),
        TypeId::of::<condor_grid::RectangularSymmetryReduction>(),
    );
    assert_eq!(
        TypeId::of::<condor::PreparedSubgoalGraph>(),
        TypeId::of::<condor_grid::PreparedSubgoalGraph>(),
    );
    assert_eq!(
        TypeId::of::<condor::SubgoalGraphBuilder>(),
        TypeId::of::<condor_grid::SubgoalGraphBuilder>(),
    );
    assert_eq!(
        TypeId::of::<condor::HierarchicalGridBuildError>(),
        TypeId::of::<condor_grid::HierarchicalGridBuildError>(),
    );
    assert_eq!(
        TypeId::of::<condor::PreprocessedGridBuildError>(),
        TypeId::of::<condor_grid::PreprocessedGridBuildError>(),
    );
    assert_eq!(
        TypeId::of::<condor::PreprocessedGridMetadata>(),
        TypeId::of::<condor_grid::PreprocessedGridMetadata>(),
    );
    assert_eq!(
        TypeId::of::<condor::StaticPreparedGrid>(),
        TypeId::of::<condor_grid::StaticPreparedGrid>(),
    );
    assert_eq!(
        TypeId::of::<condor::StaticPreparedGridBuilder>(),
        TypeId::of::<condor_grid::StaticPreparedGridBuilder>(),
    );

    fn assert_hierarchical_builder<T: condor_grid::HierarchicalGridBuilder>() {}
    fn assert_prepared_hierarchical<T: condor_grid::PreparedHierarchicalGrid>() {}
    fn assert_preprocessed_builder<T: condor_grid::PreprocessedGridBuilder>() {}
    fn assert_prepared_grid<T: condor_grid::PreparedGridSearch>() {}

    assert_hierarchical_builder::<condor::HPAStarBuilder>();
    assert_prepared_hierarchical::<condor::PreparedHPAStar>();
    assert_preprocessed_builder::<condor::HPAStarBuilder>();
    assert_preprocessed_builder::<condor::JpsPlusBuilder>();
    assert_preprocessed_builder::<condor::StaticPreparedGridBuilder>();
    assert_prepared_grid::<condor::PreparedHPAStar>();
    assert_prepared_grid::<condor::PreparedJpsPlus>();
    assert_prepared_grid::<condor::PreparedSubgoalGraph>();
    assert_prepared_grid::<condor::StaticPreparedGrid>();
}

#[test]
fn navmesh_facade_reexports_are_owner_types() {
    use std::any::TypeId;

    assert_eq!(
        TypeId::of::<condor::navmesh::Navmesh>(),
        TypeId::of::<condor_navmesh::navmesh::Navmesh>(),
    );
    assert_eq!(
        TypeId::of::<condor::Navmesh>(),
        TypeId::of::<condor_navmesh::Navmesh>(),
    );
    assert_eq!(
        TypeId::of::<condor::algorithms::channel_search::ChannelSearch>(),
        TypeId::of::<condor_navmesh::algorithms::channel_search::ChannelSearch>(),
    );
    assert_eq!(
        TypeId::of::<condor::ChannelSearch>(),
        TypeId::of::<condor_navmesh::ChannelSearch>(),
    );
    assert_eq!(
        TypeId::of::<condor::TAStar>(),
        TypeId::of::<condor_navmesh::TAStar>(),
    );
    assert_eq!(
        TypeId::of::<condor::TRAStarBuilder>(),
        TypeId::of::<condor_navmesh::TRAStarBuilder>(),
    );
    assert_eq!(
        TypeId::of::<condor::Polyanya>(),
        TypeId::of::<condor_navmesh::Polyanya>(),
    );
    assert_eq!(
        TypeId::of::<condor::PreparedPolyanya>(),
        TypeId::of::<condor_navmesh::PreparedPolyanya>(),
    );

    fn assert_navmesh_pathfinder<T: condor_navmesh::NavmeshPathfinder>() {}
    fn assert_prepared_builder<T: condor_navmesh::PreparedNavmeshBuilder>() {}

    assert_navmesh_pathfinder::<condor::ChannelSearch>();
    assert_navmesh_pathfinder::<condor::Polyanya>();
    assert_navmesh_pathfinder::<condor::TAStar>();
    assert_prepared_builder::<condor::PolyanyaBuilder>();
    assert_prepared_builder::<condor::TRAStarBuilder>();
}
