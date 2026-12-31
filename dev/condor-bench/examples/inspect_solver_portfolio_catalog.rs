//! Print one `use_case|solver|integration_surface|status` line per solver recommendation.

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
