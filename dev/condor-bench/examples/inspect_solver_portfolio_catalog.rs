//! Maintainer-side inspection of the complete solver-selection catalog.

use condor::SolverPortfolio;

fn main() {
    for recommendation in SolverPortfolio::catalog() {
        println!(
            "{}|{}|{}|{}",
            recommendation.use_case().slug(),
            recommendation.solver(),
            recommendation.integration_surface(),
            recommendation.status().slug(),
        );
    }
}
