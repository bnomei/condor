// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "dynamic_replanning_v0.rs"]
mod dynamic_replanning_v0;
#[path = "fallback_replanning_foundation_v0.rs"]
mod fallback_replanning_foundation_v0;
#[path = "field_d_star_fallback_v0.rs"]
mod field_d_star_fallback_v0;
#[path = "field_d_star_moving_goal_v0.rs"]
mod field_d_star_moving_goal_v0;
#[path = "field_d_star_partial_path_v0.rs"]
mod field_d_star_partial_path_v0;
#[path = "field_d_star_v0.rs"]
mod field_d_star_v0;
#[path = "interpolated_replanning_capture_catalog_v0.rs"]
mod interpolated_replanning_capture_catalog_v0;
#[path = "interpolated_replanning_foundation_v0.rs"]
mod interpolated_replanning_foundation_v0;
#[path = "interpolated_replanning_shared_result_surface_v0.rs"]
mod interpolated_replanning_shared_result_surface_v0;
#[path = "moving_goal_replanning_foundation_v0.rs"]
mod moving_goal_replanning_foundation_v0;
#[path = "partial_path_replanning_foundation_v0.rs"]
mod partial_path_replanning_foundation_v0;
#[path = "replan_story_pack_v0.rs"]
mod replan_story_pack_v0;
