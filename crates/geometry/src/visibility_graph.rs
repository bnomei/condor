//! Exact polygonal pathfinder using a visibility graph over scene vertices.
//!
//! # Surface
//!
//! Online [`crate::continuous::PolygonPathfinder`] baseline for continuous free
//! space. Nothing is prepared or kept between queries. Each search:
//!
//! 1. checks endpoint walkability, then validates the scene and request;
//! 2. builds nodes = `{start, goal}` ∪ obstacle vertices;
//! 3. runs Dijkstra from start to goal. Each expanded node tests visibility, under
//!    the rule of [`PolygonScene::segment_is_walkable`], only to nodes whose route
//!    it could improve. No edge is stored.
//!
//! # Cost and behavior
//!
//! Optimal under Condor's `f64` / epsilon walkability predicates (same cost
//! contract as TFS). The number of visibility tests can still grow with the square
//! of the vertex count; prefer TFS on sparse pillar forests. For many goals from
//! one fixed source, use [`crate::shortest_path_map`] instead of re-running this
//! online.
//!
//! # Examples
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

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::continuous::{PolygonPath, PolygonPathfinder, PolygonSearchResult};
#[cfg(test)]
use crate::polygonal::point_is_traversable;
use crate::polygonal::{
    LocalWedge, Point2, PolygonScene, PolygonSearchRequest, TautCone,
    collect_scene_visibility_nodes,
};
use crate::spatial::BoundsTree;

const EPSILON: f64 = 1e-9;

/// Online exact continuous pathfinder: visibility graph + Dijkstra.
///
/// **Cost model**: Euclidean polyline length of free-space segments.
/// **Exactness**: optimal under Condor's `f64` / epsilon walkability predicates
/// (same contract as topological fracture search).
///
/// Endpoints that fail [`PolygonScene::is_walkable`] produce typed errors.
/// A subsequent failure of [`PolygonScene::validate`], including a sealed
/// endpoint, yields `NoPath`. Valid endpoints within geometry epsilon of
/// each other yield a one-point, zero-cost path.
#[derive(Debug, Clone, Copy, Default)]
pub struct VisibilityGraph;

impl PolygonPathfinder for VisibilityGraph {
    fn name(&self) -> &'static str {
        "visibility-graph"
    }

    /// Exact free-space path via per-query visibility graph + Dijkstra.
    ///
    /// See the type-level contract for cost, exactness, and endpoint errors.
    fn search(&self, scene: &PolygonScene, request: PolygonSearchRequest) -> PolygonSearchResult {
        if !scene.is_walkable(request.start) {
            return Err(crate::continuous::PolygonSearchError::InvalidStart {
                point: request.start,
            });
        }
        if !scene.is_walkable(request.goal) {
            return Err(crate::continuous::PolygonSearchError::InvalidGoal {
                point: request.goal,
            });
        }
        let Ok((index, obstacle_bounds)) = scene.validate_static_and_index() else {
            return crate::continuous::not_found(0);
        };
        if !scene.point_is_traversable_with(request.start, index.as_ref())
            || !scene.point_is_traversable_with(request.goal, index.as_ref())
        {
            return crate::continuous::not_found(0);
        }

        if points_equal(request.start, request.goal) {
            return crate::continuous::found(
                PolygonPath::from_points(vec![request.start])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        let (nodes, traversable, wedges) =
            collect_scene_visibility_nodes(scene, &[request.start, request.goal]);
        let (cost, predecessors, visited_nodes) = match shortest_path_lazy(
            scene,
            &nodes,
            &traversable,
            &wedges,
            index.as_ref(),
            obstacle_bounds.as_deref(),
            0,
            1,
            request.budget,
        ) {
            Ok(outcome) => outcome,
            Err(reason) => return Err(crate::continuous::budget_error(reason)),
        };

        match cost {
            Some(goal_cost) => {
                let points = reconstruct_path(&nodes, &predecessors, 1);
                crate::continuous::found(
                    PolygonPath::from_points_with_cost(points, goal_cost)
                        .expect("polygon path contains at least one point"),
                    visited_nodes,
                )
            }
            None => crate::continuous::not_found(visited_nodes),
        }
    }
}

#[cfg(test)]
fn collect_nodes(scene: &PolygonScene, request: PolygonSearchRequest) -> Vec<Point2> {
    collect_scene_visibility_nodes(scene, &[request.start, request.goal]).0
}

/// Full adjacency under the merged interval walk, as the reference for the lazy
/// search. Neighbors are listed in index order. Sealed vertices keep their indices
/// but have no edges.
#[cfg(test)]
pub(crate) fn build_visibility_edges(
    scene: &PolygonScene,
    nodes: &[Point2],
    index: Option<&BoundsTree>,
) -> Vec<Vec<(usize, f64)>> {
    let mut adjacency = vec![Vec::new(); nodes.len()];
    let mut traversable = Vec::<usize>::with_capacity(nodes.len());
    let mut parameters = Vec::new();

    for (right_index, &end) in nodes.iter().enumerate() {
        if !point_is_traversable(scene, end) {
            continue;
        }
        for &left_index in &traversable {
            let start = nodes[left_index];
            if scene.segment_interior_is_walkable(start, end, &mut parameters, index) {
                let cost = start.distance_to(end);
                adjacency[left_index].push((right_index, cost));
                adjacency[right_index].push((left_index, cost));
            }
        }
        traversable.push(right_index);
    }

    adjacency
}

type ShortestPathOutcome = (Option<f64>, Vec<Option<usize>>, usize);

/// Dijkstra that tests an edge only when a node is expanded. Neighbors relax in
/// index order, so near ties resolve as in a search over the full adjacency.
#[allow(clippy::too_many_arguments)]
fn shortest_path_lazy(
    scene: &PolygonScene,
    nodes: &[Point2],
    traversable: &[bool],
    wedges: &[LocalWedge],
    index: Option<&BoundsTree>,
    obstacle_bounds: Option<&[crate::polygonal::WorldBounds]>,
    start_index: usize,
    goal_index: usize,
    budget: condor_core::SearchBudget,
) -> Result<ShortestPathOutcome, condor_core::BudgetExhausted> {
    let node_count = nodes.len();
    let mut distances = vec![f64::INFINITY; node_count];
    let mut predecessors = vec![None; node_count];
    let mut closed = vec![false; node_count];
    let mut parameters = Vec::new();
    let mut frontier = BinaryHeap::new();
    let mut visited_nodes = 0usize;
    let watch = condor_core::BudgetWatch::start(budget);

    distances[start_index] = 0.0;
    frontier.push(HeapEntry {
        node_index: start_index,
        cost: 0.0,
    });

    while let Some(entry) = frontier.pop() {
        let u = entry.node_index;
        if closed[u] {
            continue;
        }

        closed[u] = true;
        visited_nodes += 1;

        if u == goal_index {
            return Ok((Some(entry.cost), predecessors, visited_nodes));
        }

        watch.check(visited_nodes)?;

        let u_pt = nodes[u];
        let u_wedge = wedges[u];
        let taut_cone = match predecessors[u] {
            Some(pred) => u_wedge.taut_cone(u_pt, nodes[pred]),
            None => TautCone::Full,
        };
        let mut last_blocker = None;
        for neighbor_index in 0..node_count {
            if closed[neighbor_index] || !traversable[neighbor_index] {
                continue;
            }

            let v_pt = nodes[neighbor_index];
            let out_dx = v_pt.x - u_pt.x;
            let out_dy = v_pt.y - u_pt.y;
            let d2 = out_dx * out_dx + out_dy * out_dy;
            if !taut_cone.allows(out_dx, out_dy, d2) {
                continue;
            }

            // Squared form of the two cost tests below. The slack in both limits leaves
            // borderline rays to those tests.
            let goal_dist = distances[goal_index];
            let mut cap = distances[neighbor_index];
            if neighbor_index != goal_index && goal_dist.is_finite() {
                let goal_cap = goal_dist + 3.0 * EPSILON;
                if goal_cap < cap {
                    cap = goal_cap;
                }
            }
            if cap.is_finite() {
                let rem = cap - entry.cost;
                if rem <= 0.0 || d2 > rem * rem * (1.0 + 1e-11) {
                    continue;
                }
            }
            if u_wedge.blocks_ray(u_pt, v_pt) || wedges[neighbor_index].blocks_ray(v_pt, u_pt) {
                continue;
            }

            let edge_cost = d2.sqrt();
            let next_cost = entry.cost + edge_cost;
            if next_cost + EPSILON >= distances[neighbor_index] {
                continue;
            }

            // A node that costs more than the goal estimate never pops before the goal,
            // so its edge needs no test. The `2 * EPSILON` slack keeps estimates that
            // would win a near tie against a later route to the same node.
            if neighbor_index != goal_index
                && goal_dist.is_finite()
                && next_cost > goal_dist + 2.0 * EPSILON
                && next_cost - EPSILON > goal_dist + EPSILON
            {
                continue;
            }

            // Test from the lower index. A reversed segment can round differently, and
            // visibility must not depend on which end expands first.
            let (lo_pt, hi_pt) = if u < neighbor_index {
                (u_pt, v_pt)
            } else {
                (v_pt, u_pt)
            };
            if !scene.segment_interior_is_walkable_cached(
                lo_pt,
                hi_pt,
                &mut parameters,
                index,
                obstacle_bounds,
                &mut last_blocker,
            ) {
                continue;
            }

            distances[neighbor_index] = next_cost;
            predecessors[neighbor_index] = Some(u);
            frontier.push(HeapEntry {
                node_index: neighbor_index,
                cost: next_cost,
            });
        }
    }

    Ok((None, predecessors, visited_nodes))
}

fn reconstruct_path(
    nodes: &[Point2],
    predecessors: &[Option<usize>],
    goal_index: usize,
) -> Vec<Point2> {
    let mut reversed = Vec::new();
    let mut current = Some(goal_index);

    while let Some(index) = current {
        reversed.push(nodes[index]);
        current = predecessors[index];
    }

    reversed.reverse();
    reversed
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct HeapEntry {
    node_index: usize,
    cost: f64,
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    // Lowest cost pops first, then lowest index, so the goal wins ties with vertices.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.node_index.cmp(&self.node_index))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::VisibilityGraph;
    use crate::continuous::PolygonPathfinder;
    use crate::polygonal::{Point2, Polygon, PolygonScene, PolygonSearchRequest, WorldBounds};

    #[test]
    fn visibility_graph_finds_direct_path_in_open_space() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: Vec::new(),
        };
        let request = PolygonSearchRequest::new(Point2::new(1.0, 1.0), Point2::new(9.0, 1.0));

        let result = VisibilityGraph.search(&scene, request);

        assert!(result.as_ref().expect("valid search request").is_found());
        let path = result
            .as_ref()
            .expect("valid search request")
            .path()
            .expect("path should be present");
        assert_eq!(path.points(), &[request.start, request.goal]);
        assert!((path.cost() - 8.0).abs() <= 1e-9);
    }

    #[test]
    fn visibility_graph_reports_no_path_for_separator() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        };
        let request = PolygonSearchRequest::new(Point2::new(2.0, 5.0), Point2::new(8.0, 5.0));

        let result = VisibilityGraph.search(&scene, request);

        assert!(!result.as_ref().expect("valid search request").is_found());
        assert!(
            result
                .as_ref()
                .expect("valid search request")
                .path()
                .is_none()
        );
        assert_eq!(result.as_ref().expect("valid search request").cost(), None);
    }

    #[test]
    fn visibility_graph_lazy_matches_eager_adjacency_on_pillars() {
        let mut obstacles = Vec::new();
        for r in 0..3 {
            for c in 0..3 {
                let x0 = 2.0 + f64::from(c) * 4.0;
                let y0 = 2.0 + f64::from(r) * 4.0;
                obstacles.push(Polygon::new(vec![
                    Point2::new(x0, y0),
                    Point2::new(x0 + 2.0, y0),
                    Point2::new(x0 + 2.0, y0 + 2.0),
                    Point2::new(x0, y0 + 2.0),
                ]));
            }
        }
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(16.0, 16.0)),
            obstacles,
        };
        let request = PolygonSearchRequest::new(Point2::new(0.5, 0.5), Point2::new(15.5, 15.5));
        let nodes = super::collect_nodes(&scene, request);
        let index = scene.obstacle_index();
        let adjacency = super::build_visibility_edges(&scene, &nodes, index.as_ref());

        // Reference eager Dijkstra over full adjacency.
        let mut dist = vec![f64::INFINITY; adjacency.len()];
        let mut pred = vec![None; adjacency.len()];
        let mut closed = vec![false; adjacency.len()];
        let mut heap = std::collections::BinaryHeap::new();
        let mut eager_visited = 0usize;
        dist[0] = 0.0;
        heap.push(super::HeapEntry {
            node_index: 0,
            cost: 0.0,
        });
        let mut eager_cost = None;
        while let Some(e) = heap.pop() {
            if closed[e.node_index] {
                continue;
            }
            closed[e.node_index] = true;
            eager_visited += 1;
            if e.node_index == 1 {
                eager_cost = Some(e.cost);
                break;
            }
            for &(v, w) in &adjacency[e.node_index] {
                if closed[v] {
                    continue;
                }
                let nc = e.cost + w;
                if nc + super::EPSILON < dist[v] {
                    dist[v] = nc;
                    pred[v] = Some(e.node_index);
                    heap.push(super::HeapEntry {
                        node_index: v,
                        cost: nc,
                    });
                }
            }
        }

        let lazy = VisibilityGraph
            .search(&scene, request)
            .expect("valid request");
        assert_eq!(lazy.cost().map(f64::to_bits), eager_cost.map(f64::to_bits));
        assert_eq!(lazy.stats().visited_nodes, eager_visited);
        assert_eq!(
            lazy.path().expect("path").points(),
            super::reconstruct_path(&nodes, &pred, 1).as_slice()
        );
    }
}
