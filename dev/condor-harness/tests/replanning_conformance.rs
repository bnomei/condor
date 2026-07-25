//! Replanning **conformance**: discrete traces, interpolated families, story packs.
//!
//! Corpus-backed checks for lifelong/D* Lite dynamic replanning and Field D*
//! found / partial / fallback / moving-goal families. Executes harness fixtures
//! only; capture catalogs and Criterion reports live under `condor-bench`.

#[path = "replanning_conformance/dynamic_replanning.rs"]
mod dynamic_replanning;
#[path = "replanning_conformance/fallback.rs"]
mod fallback;
#[path = "replanning_conformance/field_d_star_fallback.rs"]
mod field_d_star_fallback;
#[path = "replanning_conformance/field_d_star_moving_goal.rs"]
mod field_d_star_moving_goal;
#[path = "replanning_conformance/field_d_star_partial_path.rs"]
mod field_d_star_partial_path;
#[path = "replanning_conformance/field_d_star_trace.rs"]
mod field_d_star_trace;
#[path = "replanning_conformance/interpolated.rs"]
mod interpolated;
#[path = "replanning_conformance/moving_goal.rs"]
mod moving_goal;
#[path = "replanning_conformance/partial_path.rs"]
mod partial_path;
#[path = "replanning_conformance/replan_story_pack.rs"]
mod replan_story_pack;
