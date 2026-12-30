use condor::{SolverPortfolio, SolverRecommendationStatus, SolverSurface, SolverUseCase};

#[test]
fn solver_portfolio_maps_each_supported_use_case_to_one_current_pick() {
    let cases = [
        (
            SolverUseCase::StaticUnweightedGrid,
            SolverSurface::AStar,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::WeightedGrid,
            SolverSurface::Dijkstra,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::RoadRouting,
            SolverSurface::RoadDijkstra,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::DynamicGridReplanning,
            SolverSurface::DStarLite,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::AnyAngleGrid,
            SolverSurface::Anya,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::ExactPolygonalScene,
            SolverSurface::VisibilityGraph,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::RepeatedPolygonalFixedSource,
            SolverSurface::ContinuousShortestPathMap,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::ExactNavmeshRouting,
            SolverSurface::Polyanya,
            SolverRecommendationStatus::UseNow,
        ),
        (
            SolverUseCase::InterpolatedDynamicReplanning,
            SolverSurface::FieldDStar,
            SolverRecommendationStatus::Watch,
        ),
    ];

    for (use_case, expected_surface, expected_status) in cases {
        let recommendation = SolverPortfolio::recommend(use_case);
        assert_eq!(recommendation.use_case(), use_case);
        assert_eq!(recommendation.solver_surface(), expected_surface);
        assert_eq!(recommendation.status(), expected_status);
        assert!(
            !recommendation.rationale().is_empty(),
            "recommendation should explain why the pick is current"
        );
    }
}

#[test]
fn solver_portfolio_exposes_public_entrypoints_and_integration_surfaces() {
    assert_eq!(SolverSurface::AStar.public_entrypoint(), "AStar");
    assert_eq!(SolverSurface::AStar.integration_surface(), "Pathfinder");

    assert_eq!(
        SolverSurface::ContinuousShortestPathMap.public_entrypoint(),
        "ContinuousShortestPathMap"
    );
    assert_eq!(
        SolverSurface::ContinuousShortestPathMap.integration_surface(),
        "preprocess/query map"
    );

    assert_eq!(SolverSurface::Polyanya.public_entrypoint(), "Polyanya");
    assert_eq!(
        SolverSurface::Polyanya.integration_surface(),
        "NavmeshPathfinder"
    );

    assert_eq!(
        SolverSurface::TRAStarBuilder.public_entrypoint(),
        "TRAStarBuilder"
    );
    assert_eq!(
        SolverSurface::TRAStarBuilder.integration_surface(),
        "PreparedNavmeshBuilder"
    );

    assert_eq!(SolverSurface::FieldDStar.public_entrypoint(), "FieldDStar");
    assert_eq!(
        SolverSurface::FieldDStar.integration_surface(),
        "InterpolatedGridReplanner"
    );
}

#[test]
fn solver_portfolio_marks_interpolated_replanning_as_watch_not_use_now() {
    let recommendation = SolverPortfolio::recommend(SolverUseCase::InterpolatedDynamicReplanning);

    assert_eq!(recommendation.solver_surface(), SolverSurface::FieldDStar);
    assert_eq!(recommendation.status(), SolverRecommendationStatus::Watch);
    assert!(
        recommendation.rationale().contains("watch"),
        "interpolated replanning rationale should preserve the README watch guidance"
    );
}
