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
