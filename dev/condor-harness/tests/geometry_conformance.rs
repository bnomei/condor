//! Compare visibility graph and topological fracture search costs and reachability
//! with the starter and stress polygon fixtures. Shortest path map checks use
//! only the starter scenes.

#[path = "geometry_conformance/polygon_scenes.rs"]
mod polygon_scenes;
#[path = "geometry_conformance/polygon_stress.rs"]
mod polygon_stress;
#[path = "geometry_conformance/shortest_path_map.rs"]
mod shortest_path_map;
#[path = "geometry_conformance/support.rs"]
mod support;
#[path = "geometry_conformance/topological_fracture.rs"]
mod topological_fracture;
#[path = "geometry_conformance/visibility_graph.rs"]
mod visibility_graph;
