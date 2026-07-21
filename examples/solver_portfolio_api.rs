//! Demo: recommend solvers via [`condor::SolverPortfolio`] for each use case.

use condor::{SolverPortfolio, SolverUseCase};

fn main() {
    let use_cases = [
        SolverUseCase::StaticUnweightedGrid,
        SolverUseCase::ExactNavmeshRouting,
        SolverUseCase::InterpolatedDynamicReplanning,
    ];

    for use_case in use_cases {
        let recommendation = SolverPortfolio::recommend(use_case);
        println!(
            "{use_case:?}: {} via {} ({:?}) -- {}",
            recommendation.solver_surface().public_entrypoint(),
            recommendation.solver_surface().integration_surface(),
            recommendation.status(),
            recommendation.rationale()
        );
    }
}
