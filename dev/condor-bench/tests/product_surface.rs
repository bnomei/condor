#![allow(clippy::duplicate_mod)]

//! Checks the public API inventory, stability labels, and release readiness metadata.
//!
//! The consumer index and solver portfolio tests run Cargo examples to write
//! temporary JSON exports. Catalog rows keep logical evidence IDs, not output paths.

#[path = "product_surface/consumer_surface_index.rs"]
mod consumer_surface_index;
#[path = "product_surface/evidence_output_round_trip.rs"]
mod evidence_output_round_trip;
#[path = "product_surface/public_api.rs"]
mod public_api;
#[path = "product_surface/public_surface_audit.rs"]
mod public_surface_audit;
#[path = "product_surface/release_readiness.rs"]
mod release_readiness;
#[path = "product_surface/solver_portfolio_catalog_export.rs"]
mod solver_portfolio_catalog_export;
#[path = "product_surface/stability_matrix.rs"]
mod stability_matrix;
