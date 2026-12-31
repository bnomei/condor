//! Catalog coverage and agreement with lookup by `SolverUseCase`.

use condor::{SolverPortfolio, SolverRecommendationStatus, SolverUseCase};

#[test]
fn solver_portfolio_catalog_covers_every_current_use_case_once() {
    let catalog = SolverPortfolio::catalog();

    assert_eq!(catalog.len(), 8);

    let use_cases = [
        SolverUseCase::StaticUnweightedGrid,
        SolverUseCase::WeightedGrid,
        SolverUseCase::DynamicGridReplanning,
        SolverUseCase::AnyAngleGrid,
        SolverUseCase::ExactPolygonalScene,
        SolverUseCase::RepeatedPolygonalFixedSource,
        SolverUseCase::ExactNavmeshRouting,
        SolverUseCase::InterpolatedDynamicReplanning,
    ];

    for use_case in use_cases {
        let matches = catalog
            .iter()
            .filter(|recommendation| recommendation.use_case() == use_case)
            .count();
        assert_eq!(
            matches, 1,
            "catalog should contain exactly one row for {use_case:?}"
        );
    }
}

#[test]
fn solver_portfolio_catalog_matches_point_lookup_api() {
    for recommendation in SolverPortfolio::catalog() {
        assert_eq!(
            *recommendation,
            SolverPortfolio::recommend(recommendation.use_case()),
            "catalog row should match point lookup for {:?}",
            recommendation.use_case()
        );
        assert!(
            !recommendation.next_step().is_empty(),
            "catalog row should include a manual next step"
        );
    }
}

#[test]
fn solver_portfolio_catalog_preserves_watch_status_for_interpolated_lane() {
    let interpolated = SolverPortfolio::catalog()
        .iter()
        .find(|recommendation| {
            recommendation.use_case() == SolverUseCase::InterpolatedDynamicReplanning
        })
        .expect("catalog should include interpolated dynamic replanning");

    assert_eq!(interpolated.status(), SolverRecommendationStatus::Watch);
    assert!(
        interpolated.next_step().contains("watch"),
        "interpolated lane next step should preserve watch-only wording"
    );
}
