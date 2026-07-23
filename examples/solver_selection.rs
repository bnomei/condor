//! Choose a current public solver surface without importing maintainer catalogs.

use condor::{SolverPortfolio, SolverUseCase};

fn main() {
    for use_case in [
        SolverUseCase::StaticUnweightedGrid,
        SolverUseCase::AnyAngleGrid,
        SolverUseCase::ExactNavmeshRouting,
    ] {
        let recommendation = SolverPortfolio::recommend(use_case);
        println!(
            "{}: {} via {} ({})",
            use_case.slug(),
            recommendation.solver(),
            recommendation.integration_surface(),
            recommendation.status().slug(),
        );
    }
}
