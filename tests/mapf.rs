// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "mapf_foundation_v0.rs"]
mod mapf_foundation_v0;
#[path = "mapf_starter_planner_v0.rs"]
mod mapf_starter_planner_v0;
