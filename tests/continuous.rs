// Legacy test modules intentionally retain private helper includes after being
// grouped into one resource-bounded integration target.
#![allow(clippy::duplicate_mod)]

#[path = "continuous_benchmark_capture_v0.rs"]
mod continuous_benchmark_capture_v0;
#[path = "continuous_benchmark_comparison_v0.rs"]
mod continuous_benchmark_comparison_v0;
#[path = "continuous_polygonal_foundation_v0.rs"]
mod continuous_polygonal_foundation_v0;
#[path = "continuous_shortest_path_map_v0.rs"]
mod continuous_shortest_path_map_v0;
#[path = "polygon_scene_stress_pack_v0.rs"]
mod polygon_scene_stress_pack_v0;
#[path = "topological_fracture_search_v0.rs"]
mod topological_fracture_search_v0;
#[path = "visibility_graph_v0.rs"]
mod visibility_graph_v0;
