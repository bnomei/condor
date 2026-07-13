// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "atlas_benchmark_scenario_pack_v0.rs"]
mod atlas_benchmark_scenario_pack_v0;
#[path = "benchmark_candidate_wave_reporting_v0.rs"]
mod benchmark_candidate_wave_reporting_v0;
#[path = "benchmark_capture_reliability_v0.rs"]
mod benchmark_capture_reliability_v0;
#[path = "benchmark_progress_tracker_integration_v0.rs"]
mod benchmark_progress_tracker_integration_v0;
#[path = "benchmark_progress_tracker_v0.rs"]
mod benchmark_progress_tracker_v0;
#[path = "benchmark_scorecard_v0.rs"]
mod benchmark_scorecard_v0;
#[path = "community_benchmark_atlas_v0.rs"]
mod community_benchmark_atlas_v0;
#[path = "community_derived_benchmark_capture_v0.rs"]
mod community_derived_benchmark_capture_v0;
#[path = "community_derived_benchmark_correctness_v0.rs"]
mod community_derived_benchmark_correctness_v0;
#[path = "weighted_benchmark_capture_v0.rs"]
mod weighted_benchmark_capture_v0;
