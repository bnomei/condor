// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "condor_lab_tui_v0.rs"]
mod condor_lab_tui_v0;
#[path = "consumer_surface_index_v0.rs"]
mod consumer_surface_index_v0;
#[path = "public_api_curation_v0.rs"]
mod public_api_curation_v0;
#[path = "public_evidence_artifact_freshness_v0.rs"]
mod public_evidence_artifact_freshness_v0;
#[path = "public_invalid_input_boundaries_v0.rs"]
mod public_invalid_input_boundaries_v0;
#[path = "public_surface_audit_v0.rs"]
mod public_surface_audit_v0;
#[path = "quickstart_suite_v0.rs"]
mod quickstart_suite_v0;
#[path = "release_readiness_v0.rs"]
mod release_readiness_v0;
#[path = "solver_portfolio_api_v0.rs"]
mod solver_portfolio_api_v0;
#[path = "solver_portfolio_catalog_export_v0.rs"]
mod solver_portfolio_catalog_export_v0;
#[path = "solver_portfolio_catalog_v0.rs"]
mod solver_portfolio_catalog_v0;
#[path = "stability_matrix_v0.rs"]
mod stability_matrix_v0;
