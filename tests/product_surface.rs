// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "public_invalid_input_boundaries_v0.rs"]
mod public_invalid_input_boundaries_v0;
#[path = "quickstart_suite_v0.rs"]
mod quickstart_suite_v0;
#[path = "solver_portfolio_api_v0.rs"]
mod solver_portfolio_api_v0;
#[path = "solver_portfolio_catalog_export_v0.rs"]
mod solver_portfolio_catalog_export_v0;
#[path = "solver_portfolio_catalog_v0.rs"]
mod solver_portfolio_catalog_v0;
