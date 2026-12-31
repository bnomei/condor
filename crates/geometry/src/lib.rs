//! Continuous pathfinding among polygonal obstacles in a bounded world.
//!
//! [`PolygonScene`] defines point and segment traversability. Solvers measure
//! Euclidean polyline length in scene coordinates and return a
//! [`condor_core::SearchOutcome`] with solver-specific visit counts.
//!
//! For independent start–goal pairs, [`visibility_graph::VisibilityGraph`] and
//! [`topological_fracture_search::TopologicalFractureSearch`] implement
//! [`continuous::PolygonPathfinder`]. For many goals from one source,
//! [`shortest_path_map`] reuses distances computed on a scene snapshot.
//!
//! # Example
//!
//! ```
//! use condor_geometry::{
//!     continuous::PolygonPathfinder,
//!     polygonal::{Point2, PolygonScene, PolygonSearchRequest, WorldBounds},
//!     visibility_graph::VisibilityGraph,
//! };
//!
//! let scene = PolygonScene {
//!     world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(3.0, 3.0)),
//!     obstacles: Vec::new(),
//! };
//! let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(2.5, 2.5));
//! let result = VisibilityGraph.search(&scene, request).expect("request is valid");
//! assert!(result.is_found());
//! ```

#![forbid(unsafe_code)]

pub mod continuous;
pub mod polygonal;
pub mod shortest_path_map;
#[doc(hidden)]
pub mod spatial;
pub mod topological_fracture_search;
pub mod visibility_graph;

// Private candidates are exercised by unit tests, not the public solvers.
#[allow(dead_code)]
mod continuous_map_prepared_geometry_kernel;
#[allow(dead_code)]
mod continuous_map_terminal_lower_bound_hierarchy;
#[allow(dead_code)]
mod reversing_gates;
#[allow(dead_code)]
mod topological_fracture_search_incumbent_exact_proof;
#[allow(dead_code)]
mod visibility_graph_lazy_indexed;
#[allow(dead_code)]
mod visibility_graph_prepared_tangent_overlay;
#[allow(dead_code)]
mod visibility_graph_taut_reflex_streaming;

pub use polygonal::{
    Point2, Polygon, PolygonEndpoint, PolygonScene, PolygonSearchRequest, PolygonValidationError,
    WorldBounds,
};

#[cfg(test)]
mod tests {
    use super::continuous::PolygonPathfinder;
    use super::visibility_graph::VisibilityGraph;
    use super::visibility_graph_prepared_tangent_overlay::VisibilityGraphPreparedTangentOverlayBuilder;
    use super::visibility_graph_taut_reflex_streaming::VisibilityGraphTautReflexStreaming;
    use super::{Point2, Polygon, PolygonScene, PolygonSearchRequest, WorldBounds};

    fn check_candidates(scene: &PolygonScene, a: Point2, b: Point2) {
        let prepared = VisibilityGraphPreparedTangentOverlayBuilder
            .prepare(scene)
            .expect("valid scene");
        let streaming = VisibilityGraphTautReflexStreaming;
        for (start, goal) in [(a, b), (b, a)] {
            let request = PolygonSearchRequest::new(start, goal);
            let baseline = VisibilityGraph
                .search(scene, request)
                .expect("valid request");
            let cost = baseline.cost().expect("reachable goal");
            for (name, result) in [
                (prepared.name(), prepared.query(start, goal)),
                (streaming.name(), streaming.search(scene, request)),
            ] {
                let result = result.expect("valid request");
                let path = result.path().expect("reachable goal");
                assert_eq!((path.start(), path.goal()), (start, goal), "{name}");
                for leg in path.points().windows(2) {
                    assert!(scene.segment_is_walkable(leg[0], leg[1]), "{name}: {leg:?}");
                }
                assert!(
                    (path.cost() - cost).abs() <= 1e-9,
                    "{name}: {path:?} vs {cost}"
                );
            }
        }
    }

    #[test]
    fn private_visibility_graphs_check_legs_in_travel_order() {
        let p = Point2::new;
        let r = 16_384.0;
        let d = 2_f64.powi(-42);
        let vertex = p(r, r);
        let start = p(r + 1.0, r);
        let goal = p(1.0, 1.0 + 2.0 * d);
        let mut scene = PolygonScene {
            world_bounds: WorldBounds::new(p(-1.0, -1.0), p(r + 2.0, r + 2.0)),
            obstacles: vec![Polygon::new(vec![p(0.0, d), vertex, p(r + 1.0, d)])],
        };

        // From the vertex, the t=1 sample rounds to (1, 1), inside the triangle.
        assert!(!scene.segment_is_walkable(start, goal));
        assert!(scene.segment_is_walkable(start, vertex));
        assert!(!scene.segment_is_walkable(vertex, goal));
        assert!(scene.segment_is_walkable(goal, vertex));
        check_candidates(&scene, start, goal);

        // Make the same one-way leg internal, with either obstacle indexed first.
        scene
            .obstacles
            .push(Polygon::new(vec![goal, p(1.0, 4.0), p(0.0, 4.0)]));
        check_candidates(&scene, start, p(0.0, 1.0));
        scene.obstacles.reverse();
        check_candidates(&scene, start, p(0.0, 1.0));
    }
}
