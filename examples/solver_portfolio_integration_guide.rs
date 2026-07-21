//! Demo: integration guide walkthrough of portfolio recommendations.

use condor::SolverPortfolio;

fn main() {
    for recommendation in SolverPortfolio::catalog() {
        println!(
            "{:?}: {} via {} ({:?}) -- {}",
            recommendation.use_case(),
            recommendation.solver_surface().public_entrypoint(),
            recommendation.solver_surface().integration_surface(),
            recommendation.status(),
            recommendation.next_step()
        );
    }
}
