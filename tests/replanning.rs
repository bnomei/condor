// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "fallback_replanning_foundation_v0.rs"]
mod fallback_replanning_foundation_v0;
#[path = "field_d_star_fallback_v0.rs"]
mod field_d_star_fallback_v0;
#[path = "field_d_star_moving_goal_v0.rs"]
mod field_d_star_moving_goal_v0;
#[path = "field_d_star_partial_path_v0.rs"]
mod field_d_star_partial_path_v0;
