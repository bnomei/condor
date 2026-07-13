// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "story_continuous_depth_v0.rs"]
mod story_continuous_depth_v0;
#[path = "story_family_catalog_v0.rs"]
mod story_family_catalog_v0;
#[path = "story_grid_lab_pack_v0.rs"]
mod story_grid_lab_pack_v0;
#[path = "story_weighted_lab_pack_v0.rs"]
mod story_weighted_lab_pack_v0;
