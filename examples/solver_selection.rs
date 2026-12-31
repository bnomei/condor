//! Look up a solver and its calling interface by problem model without running a search.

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
