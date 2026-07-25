//! Benchmark **metadata** catalogs: scorecard, progress tracker, atlas, story families.
//!
//! Static productization contracts for coverage labels, community-derived atlas
//! rows, replanning capture catalogs, and capture reliability — no Criterion
//! measurement. Condor Lab browses the same catalogs; writers emit evidence under
//! `target/condor/`.

#![allow(clippy::duplicate_mod)]

#[path = "benchmark_metadata/atlas_scenarios.rs"]
mod atlas_scenarios;
#[path = "benchmark_metadata/candidate_wave_reporting.rs"]
mod candidate_wave_reporting;
#[path = "benchmark_metadata/capture_reliability.rs"]
mod capture_reliability;
#[path = "benchmark_metadata/community_atlas.rs"]
mod community_atlas;
#[path = "benchmark_metadata/community_capture.rs"]
mod community_capture;
#[path = "benchmark_metadata/progress_tracker.rs"]
mod progress_tracker;
#[path = "benchmark_metadata/progress_tracker_integration.rs"]
mod progress_tracker_integration;
#[path = "benchmark_metadata/replanning_capture_catalog.rs"]
mod replanning_capture_catalog;
#[path = "benchmark_metadata/scorecard.rs"]
mod scorecard;
#[path = "benchmark_metadata/story_family_catalog.rs"]
mod story_family_catalog;
#[path = "benchmark_metadata/weighted_capture.rs"]
mod weighted_capture;
