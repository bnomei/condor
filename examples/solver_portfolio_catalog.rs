//! Demo: print the full endorsed solver catalog with status and surfaces.

use condor::SolverPortfolio;

fn main() {
    for recommendation in SolverPortfolio::catalog() {
        println!(
            "{:?}|{}|{}|{:?}|{}|{}",
            recommendation.use_case(),
            recommendation.solver_surface().public_entrypoint(),
            recommendation.solver_surface().integration_surface(),
            recommendation.status(),
            recommendation.rationale(),
            recommendation.next_step()
        );
    }
}
