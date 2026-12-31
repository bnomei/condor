//! Story tests compare path costs and node visits across grid scenario families.
//! Polygon scenes compare solver costs on reachable fixtures.

#[path = "story/any_angle_lab.rs"]
mod any_angle_lab;
#[path = "story/continuous_depth.rs"]
mod continuous_depth;
#[path = "story/grid_lab.rs"]
mod grid_lab;
#[path = "story/weighted_lab.rs"]
mod weighted_lab;
