//! Workspace tooling for capturing and comparing Condor benchmarks.
//!
//! [`capture_benchmark_report`] runs searches on embedded scenarios and pairs
//! their results with Criterion estimates from disk. [`benchmark_report_support`]
//! reads the resulting JSON for comparison. The untimed any-angle oracle supplies
//! reference results rather than performance measurements.
//!
//! Condor Lab and release tooling use catalogs such as [`benchmark_scorecard`]
//! and [`stability_matrix`] without loading reports. Logical evidence IDs name
//! outputs; [`output`] resolves local paths but does not check that files exist.

pub mod any_angle_packs;
pub mod any_angle_report;
pub mod benchmark_progress_tracker;
pub mod benchmark_report_support;
pub mod benchmark_scorecard;
pub mod capture;
pub mod capture_benchmark_report;
pub mod community_benchmark_atlas;
pub mod consumer_surface_index;
pub mod grid_preprocessing_pack;
pub mod navmesh;
pub mod output;
pub mod public_surface_audit;
pub mod release_readiness;
pub mod replanning_capture_catalog;
pub mod solver_portfolio;
pub mod stability_matrix;
pub mod story_family_catalog;
