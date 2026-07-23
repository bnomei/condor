// Private modules keep the bench product surface in one bounded target.
#![allow(clippy::duplicate_mod)]

#[path = "product_surface/consumer_surface_index.rs"]
mod consumer_surface_index;
#[path = "product_surface/public_api.rs"]
mod public_api;
#[path = "product_surface/evidence_output_round_trip.rs"]
mod evidence_output_round_trip;
#[path = "product_surface/public_surface_audit.rs"]
mod public_surface_audit;
#[path = "product_surface/release_readiness.rs"]
mod release_readiness;
#[path = "product_surface/solver_portfolio_catalog_export.rs"]
mod solver_portfolio_catalog_export;
#[path = "product_surface/stability_matrix.rs"]
mod stability_matrix;
