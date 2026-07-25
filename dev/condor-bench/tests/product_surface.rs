//! **Product surface** contracts: portfolio export, stability, release readiness.
//!
//! Bench-owned productization gates for public-surface audit, consumer-surface
//! index, solver-portfolio catalog export, stability matrix, and evidence-output
//! round-trips. Complements root `product_surface` consumer-facade tests; does
//! not run domain solvers as a correctness corpus.

#![allow(clippy::duplicate_mod)]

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
