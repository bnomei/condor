use condor::{
    AnyAnglePathfinder, ContinuousShortestPathMap, FieldDStar, FlowFieldBuilder, Grid,
    GridReplanner, InterpolatedGridReplanner, JpsPlusBuilder, Navmesh, NavmeshPathfinder,
    NavmeshQuery, Pathfinder, Point, Point2, PolygonPathfinder, PolygonScene, PreparedJpsPlus,
    SearchRequest, SolverPortfolio, SolverRecommendationStatus, SolverSurface, SolverUseCase,
    TRAStarBuilder, VisibilityGraph,
};
use condor_bench::consumer_surface_index::ConsumerSurfaceIndex;
use condor_bench::public_surface_audit::PublicSurfaceAudit;
use condor_bench::replanning_capture_catalog::InterpolatedReplanningCaptureCatalog;

#[test]
fn public_api_curation_v0_compile_check() {
    let _ = std::any::type_name::<Grid>();
    let _ = std::any::type_name::<Point>();
    let _ = std::any::type_name::<SearchRequest>();
    let _ = std::any::type_name::<dyn Pathfinder>();
    let _ = std::any::type_name::<PolygonScene>();
    let _ = std::any::type_name::<Point2>();
    let _ = std::any::type_name::<dyn PolygonPathfinder>();
    let _ = std::any::type_name::<Navmesh>();
    let _ = std::any::type_name::<NavmeshQuery>();
    let _ = std::any::type_name::<dyn NavmeshPathfinder>();
    let _ = std::any::type_name::<TRAStarBuilder>();
    let recommendation = SolverPortfolio::recommend(SolverUseCase::StaticUnweightedGrid);
    assert_eq!(recommendation.solver_surface(), SolverSurface::AStar);
    assert_eq!(recommendation.status(), SolverRecommendationStatus::UseNow);
    assert!(!SolverPortfolio::catalog().is_empty());
    assert!(!ConsumerSurfaceIndex::catalog().is_empty());
    assert!(!InterpolatedReplanningCaptureCatalog::catalog().is_empty());
    assert!(!PublicSurfaceAudit::catalog().is_empty());
    let _ = std::any::type_name::<dyn GridReplanner>();
    let _ = std::any::type_name::<dyn InterpolatedGridReplanner>();
    let _ = std::any::type_name::<FieldDStar>();
    let _ = std::any::type_name::<VisibilityGraph>();
    let _ = std::any::type_name::<ContinuousShortestPathMap>();
    let _ = std::any::type_name::<dyn AnyAnglePathfinder>();
    let _ = std::any::type_name::<FlowFieldBuilder>();
    let _ = std::any::type_name::<JpsPlusBuilder>();
    let _ = std::any::type_name::<PreparedJpsPlus>();
}
