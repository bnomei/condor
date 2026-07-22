// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "benchmark_candidate_wave_reporting.rs"]
mod benchmark_candidate_wave_reporting;
#[path = "benchmark_capture_reliability.rs"]
mod benchmark_capture_reliability;
#[path = "benchmark_progress_tracker_integration_v0.rs"]
mod benchmark_progress_tracker_integration_v0;
#[path = "benchmark_progress_tracker_v0.rs"]
mod benchmark_progress_tracker_v0;
#[path = "benchmark_scorecard_v0.rs"]
mod benchmark_scorecard_v0;
#[path = "community_benchmark_atlas_v0.rs"]
mod community_benchmark_atlas_v0;
#[path = "interpolated_replanning_capture_catalog_v0.rs"]
mod interpolated_replanning_capture_catalog_v0;
#[path = "story_family_catalog_v0.rs"]
mod story_family_catalog_v0;
#[path = "solver_portfolio_catalog_export_v0.rs"]
mod solver_portfolio_catalog_export_v0;
#[path = "weighted_benchmark_capture.rs"]
mod weighted_benchmark_capture;
