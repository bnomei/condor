// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "alternate_endpoint_contracts_v0.rs"]
mod alternate_endpoint_contracts_v0;
#[path = "any_angle_baseline_harness_v0.rs"]
mod any_angle_baseline_harness_v0;
#[path = "any_angle_benchmark_capture_v0.rs"]
mod any_angle_benchmark_capture_v0;
#[path = "any_angle_benchmark_capture_v1.rs"]
mod any_angle_benchmark_capture_v1;
#[path = "any_angle_benchmark_capture_v2.rs"]
mod any_angle_benchmark_capture_v2;
#[path = "any_angle_exact_oracle_v0.rs"]
mod any_angle_exact_oracle_v0;
#[path = "anya_v0.rs"]
mod anya_v0;
#[path = "lazy_theta_star_v0.rs"]
mod lazy_theta_star_v0;
#[path = "prepared_any_angle_v0.rs"]
mod prepared_any_angle_v0;
#[path = "story_any_angle_lab_v0.rs"]
mod story_any_angle_lab_v0;
