//! Private **bench** crate: Criterion capture, report artifacts, scorecards, and catalog surfaces.
//!
//! Workspace-only owner of Condor's evidence lanes. Loads corpora through `condor_harness`,
//! resolves Criterion `estimates.json` coverage, writes shared benchmark-report JSON, and
//! exposes static catalogs (scorecard, progress tracker, stability matrix, story families,
//! solver portfolio, community atlas, public-surface audit, release readiness) for Condor Lab
//! and release tooling.
//!
//! # What lives here
//!
//! | Module | Role |
//! |--------|------|
//! | [`capture`] | Criterion `estimates.json` resolver |
//! | [`capture_benchmark_report`] | Capture CLI + pack/algorithm report writer |
//! | [`any_angle_report`] | Any-angle v2 scenario metadata / diagnostics shapes |
//! | [`output`] | `CONDOR_EVIDENCE_OUTPUT_ROOT` path boundary |
//! | [`benchmark_scorecard`] / [`benchmark_progress_tracker`] | Coverage catalogs |
//! | [`stability_matrix`] / [`release_readiness`] | Readiness classification |
//! | [`story_family_catalog`] / [`solver_portfolio`] | Productization catalogs |
//! | [`community_benchmark_atlas`] | Derived community-informed families |
//! | [`public_surface_audit`] / [`consumer_surface_index`] | External surface inventories |
//!
//! Does **not** own runtime algorithms or published consumer APIs. Never depends upward into
//! the facade for normal deps (dev-deps only). Do not put fixture materialization parsers here
//! when harness already owns them — re-export or pass `include_str!` bytes instead.

/// Any-angle Criterion pack ids and scenario selection helpers.
pub mod any_angle_packs;
/// Any-angle v2 scenario metadata and diagnostics report shapes.
pub mod any_angle_report;
/// Benchmark progress-tracker catalog for Condor Lab and release tooling.
pub mod benchmark_progress_tracker;
/// Shared helpers for writing capture report JSON.
pub mod benchmark_report_support;
/// Benchmark scorecard coverage catalog.
pub mod benchmark_scorecard;
/// Criterion `estimates.json` path resolver.
pub mod capture;
/// Capture CLI + pack/algorithm report writer.
pub mod capture_benchmark_report;
/// Community-informed benchmark family atlas.
pub mod community_benchmark_atlas;
/// External consumer-surface inventory for product audits.
pub mod consumer_surface_index;
/// Grid preprocessing Criterion pack definitions.
pub mod grid_preprocessing_pack;
/// Navmesh capture helpers and pack ids.
pub mod navmesh;
/// `CONDOR_EVIDENCE_OUTPUT_ROOT` path boundary for generated evidence.
pub mod output;
/// Public surface audit inventory (facade-facing types and features).
pub mod public_surface_audit;
/// Release-readiness classification over scorecard/progress evidence.
pub mod release_readiness;
/// Replanning capture catalog entries.
pub mod replanning_capture_catalog;
/// Solver-portfolio productization catalog (bench-owned copy for reports).
pub mod solver_portfolio;
/// Stability-matrix classification of solver/pack combinations.
pub mod stability_matrix;
/// Story-family catalog for multi-query discrimination evidence.
pub mod story_family_catalog;
