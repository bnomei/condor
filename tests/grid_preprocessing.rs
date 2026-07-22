// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "hierarchical_benchmark_capture_v0.rs"]
mod hierarchical_benchmark_capture_v0;
#[path = "hierarchical_grid_v0.rs"]
mod hierarchical_grid_v0;
#[path = "preprocessed_grid_hpastar_adapter_v0.rs"]
mod preprocessed_grid_hpastar_adapter_v0;
#[path = "preprocessed_grid_multi_query_v0.rs"]
mod preprocessed_grid_multi_query_v0;
#[path = "preprocessed_grid_foundation_v0.rs"]
mod preprocessed_grid_foundation_v0;
