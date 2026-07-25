//! Cross-family **story** corpus gates (lab multi-query discrimination).
//!
//! Thesis/anti-thesis story packs for grid, weighted, any-angle, and continuous
//! depth lanes. Pass/fail uses harness `story_gate` thresholds; capture reports
//! and scorecard rows stay bench-owned under `target/condor/`.

#[path = "story/any_angle_lab.rs"]
mod any_angle_lab;
#[path = "story/continuous_depth.rs"]
mod continuous_depth;
#[path = "story/grid_lab.rs"]
mod grid_lab;
#[path = "story/weighted_lab.rs"]
mod weighted_lab;
