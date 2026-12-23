//! Source-rooted shortest-path maps for repeated polygonal goal queries.
//!
//! # Lifecycle
//!
//! This is the prepared surface for continuous free space with a **fixed
//! source** (not the online pair-search [`crate::continuous::PolygonPathfinder`]
//! trait):
//!
//! 1. [`PolygonShortestPathMapBuilder::preprocess`] applies the checks of
//!    [`PolygonScene::validate_source`](crate::polygonal::PolygonScene::validate_source)
//!    and builds a prepared map (visibility-graph distances from that source).
//! 2. [`PolygonShortestPathMap::query`] answers many goals without rebuilding
//!    the source-rooted structure, stitching the best terminal vertex to the
//!    goal with a final walkable segment.
//!
//! Cost and exactness match the online visibility-graph solver under the same
//! free-space predicates. Arbitrary changing start–goal pairs still use online
//! pathfinders; this API is many goals / one source only.

use std::{cmp::Ordering, collections::BinaryHeap};

use crate::continuous::{PolygonPath, PolygonSearchResult};
use crate::polygonal::{
    LocalWedge, Point2, PolygonEndpoint, PolygonScene, PolygonValidationError, TautCone,
    collect_scene_visibility_nodes,
};
use crate::spatial::BoundsTree;

const EPSILON: f64 = 1e-9;

/// Prepared map that answers shortest-path queries from a fixed source.
///
/// Built once via [`PolygonShortestPathMapBuilder`]; subsequent `query` calls
/// must use goals in the same scene geometry the map was prepared from.
pub trait PolygonShortestPathMap {
    /// Stable algorithm / builder identity for reports and portfolios.
    fn name(&self) -> &'static str;

    /// Scene-space source the map was rooted at during preprocess.
    fn source(&self) -> Point2;

    /// Shortest free-space path from [`Self::source`] to `goal`.
    ///
    /// A goal within geometry epsilon of the source yields the source alone.
    /// Otherwise a non-traversable goal, including one on a sealed edge, returns
    /// [`PolygonSearchError::InvalidGoal`](crate::continuous::PolygonSearchError::InvalidGoal).
    /// A valid but unreachable goal returns `NoPath`.
    fn query(&self, goal: Point2) -> PolygonSearchResult;
}

/// Preprocesses a polygon scene into a source-rooted shortest-path map.
///
/// Implementations own the expensive visibility / distance work so that
/// [`PolygonShortestPathMap::query`] stays cheap relative to online pair search.
pub trait PolygonShortestPathMapBuilder {
    /// Prepared map type produced by this builder.
    type Map: PolygonShortestPathMap;

    /// Stable builder identity (usually matches the prepared map name).
    fn name(&self) -> &'static str;

    /// Build a map rooted at `source` for repeated goal queries on `scene`.
    ///
    /// # Errors
    ///
    /// Returns [`PolygonShortestPathMapBuildError`] when static scene geometry
    /// or the source endpoint fails validation (including sealed-boundary sources).
    fn preprocess(
        &self,
        scene: &PolygonScene,
        source: Point2,
    ) -> Result<Self::Map, PolygonShortestPathMapBuildError>;
}

/// Preprocess failed before a prepared map could be produced.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PolygonShortestPathMapBuildError {
    /// Scene or source fails the checks of [`PolygonScene::validate_source`].
    #[error("invalid source-rooted polygon scene: {source}")]
    InvalidScene {
        #[from]
        source: PolygonValidationError,
    },
}

/// Visibility-graph builder for source-rooted continuous shortest-path maps.
///
/// Preprocess: nodes = `{source}` ∪ obstacle vertices; Dijkstra from the source to
/// every node over walkable Euclidean edges. An edge is tested only when it could
/// improve a distance.
/// Query: minimize `dist[node] + dist(node, goal)` over nodes visible to the goal.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContinuousShortestPathMap;

/// Precomputed visibility-graph distances from one fixed source.
///
/// The map keeps a copy of the validated [`PolygonScene`], the distance and
/// predecessor of every node, and the obstacle index when available to check
/// visibility to new goals. It stores no graph edges. Concurrent queries use
/// separate scratch space. A terminal scan counts every node in `visited_nodes`,
/// even when its cost or corner angle rules out a visibility test.
#[derive(Debug, Clone)]
pub struct PreparedContinuousShortestPathMap {
    scene: PolygonScene,
    index: Option<BoundsTree>,
    obstacle_bounds: Option<Vec<crate::polygonal::WorldBounds>>,
    source: Point2,
    nodes: Vec<Point2>,
    wedges: Vec<LocalWedge>,
    // Cone after each node's final predecessor leg. It rejects terminals whose last
    // bend a shorter route avoids.
    taut_cones: Vec<TautCone>,
    distances: Vec<f64>,
    predecessors: Vec<Option<usize>>,
}

impl PolygonShortestPathMapBuilder for ContinuousShortestPathMap {
    type Map = PreparedContinuousShortestPathMap;

    fn name(&self) -> &'static str {
        "continuous-shortest-path-map"
    }

    fn preprocess(
        &self,
        scene: &PolygonScene,
        source: Point2,
    ) -> Result<Self::Map, PolygonShortestPathMapBuildError> {
        let (index, obstacle_bounds) = scene.validate_static_and_index()?;
        if !scene.point_is_traversable_with(source, index.as_ref()) {
            return Err(PolygonValidationError::EndpointNotTraversable {
                endpoint: PolygonEndpoint::Source,
                point: source,
            }
            .into());
        }

        let (nodes, traversable, wedges) = collect_scene_visibility_nodes(scene, &[source]);
        let (distances, predecessors) = if nodes.len() == 1 {
            (vec![0.0], vec![None])
        } else {
            shortest_paths_from_source_lazy(
                scene,
                &nodes,
                &traversable,
                &wedges,
                index.as_ref(),
                obstacle_bounds.as_deref(),
                0,
            )
        };
        let taut_cones = nodes
            .iter()
            .enumerate()
            .map(|(i, &pt)| match predecessors[i] {
                Some(pred) => wedges[i].taut_cone(pt, nodes[pred]),
                None => TautCone::Full,
            })
            .collect();

        Ok(PreparedContinuousShortestPathMap {
            scene: scene.clone(),
            index,
            obstacle_bounds,
            source,
            nodes,
            wedges,
            taut_cones,
            distances,
            predecessors,
        })
    }
}

impl PolygonShortestPathMap for PreparedContinuousShortestPathMap {
    fn name(&self) -> &'static str {
        "continuous-shortest-path-map"
    }

    fn source(&self) -> Point2 {
        self.source
    }

    fn query(&self, goal: Point2) -> PolygonSearchResult {
        if points_equal(self.source, goal) {
            return crate::continuous::found(
                PolygonPath::from_points(vec![self.source])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        // Only the goal is new to the validated scene snapshot.
        if !self
            .scene
            .point_is_traversable_with(goal, self.index.as_ref())
        {
            return Err(crate::continuous::PolygonSearchError::InvalidGoal { point: goal });
        }

        let visited_nodes = self.nodes.len();
        let mut best_terminal = None;
        let mut best_cost = f64::INFINITY;
        let mut parameters = Vec::new();

        let mut last_blocker = None;
        // Test the source first. If it sees the goal, the triangle inequality leaves no
        // cheaper terminal beyond rounding.
        let source_cost = self.distances[0] + self.nodes[0].distance_to(goal);
        if source_cost + EPSILON < best_cost
            && !self.wedges[0].blocks_ray(self.nodes[0], goal)
            && self.scene.segment_interior_is_walkable_cached(
                self.nodes[0],
                goal,
                &mut parameters,
                self.index.as_ref(),
                self.obstacle_bounds.as_deref(),
                &mut last_blocker,
            )
        {
            best_cost = source_cost;
            best_terminal = Some(0);
        }

        let mut candidates = Vec::with_capacity(self.nodes.len());
        for (node_index, &node) in self.nodes.iter().enumerate().skip(1) {
            let base = self.distances[node_index];
            if !base.is_finite() {
                continue;
            }
            let dx = goal.x - node.x;
            let dy = goal.y - node.y;
            let d2 = dx * dx + dy * dy;
            if !self.taut_cones[node_index].allows(dx, dy, d2) {
                continue;
            }
            if self.wedges[node_index].blocks_ray(node, goal) {
                continue;
            }
            if best_cost.is_finite() {
                let rem = best_cost - base;
                if rem <= 0.0 || d2 > rem * rem * (1.0 + 1e-11) {
                    continue;
                }
            }
            let candidate_cost = base + d2.sqrt();
            if candidate_cost + EPSILON < best_cost {
                candidates.push((candidate_cost, node_index));
            }
        }

        // The answer must equal a scan in index order that replaces its best only for a
        // gain above `EPSILON`. Testing by cost finds the cheapest visible terminal with
        // few visibility tests; the near-tie check below restores index order.
        if !candidates.is_empty() {
            let cmp_cand = |a: &(f64, usize), b: &(f64, usize)| {
                a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1))
            };
            const TOP_K: usize = 16;
            let mut winner = None;
            let mut sorted_full = false;
            if candidates.len() > TOP_K {
                let (head, pivot, _) = candidates.select_nth_unstable_by(TOP_K, cmp_cand);
                let pivot_cost = pivot.0;
                head.sort_unstable_by(cmp_cand);
                for (pos, &(candidate_cost, node_index)) in head.iter().enumerate() {
                    if self.scene.segment_interior_is_walkable_cached(
                        self.nodes[node_index],
                        goal,
                        &mut parameters,
                        self.index.as_ref(),
                        self.obstacle_bounds.as_deref(),
                        &mut last_blocker,
                    ) {
                        // Unsorted candidates cost at least `pivot_cost`. A winner this far
                        // below it has no near tie among them.
                        if candidate_cost + EPSILON < pivot_cost {
                            winner = Some((pos, candidate_cost, node_index));
                        } else {
                            candidates.sort_unstable_by(cmp_cand);
                            sorted_full = true;
                            let full_pos = candidates
                                .iter()
                                .position(|&(_, idx)| idx == node_index)
                                .expect("winning candidate is present");
                            winner = Some((full_pos, candidate_cost, node_index));
                        }
                        break;
                    }
                }
                if winner.is_none() {
                    let tail = &mut candidates[TOP_K..];
                    tail.sort_unstable_by(cmp_cand);
                    sorted_full = true;
                    for (offset, &(candidate_cost, node_index)) in tail.iter().enumerate() {
                        if self.scene.segment_interior_is_walkable_cached(
                            self.nodes[node_index],
                            goal,
                            &mut parameters,
                            self.index.as_ref(),
                            self.obstacle_bounds.as_deref(),
                            &mut last_blocker,
                        ) {
                            winner = Some((TOP_K + offset, candidate_cost, node_index));
                            break;
                        }
                    }
                }
            } else {
                candidates.sort_unstable_by(cmp_cand);
                sorted_full = true;
                for (pos, &(candidate_cost, node_index)) in candidates.iter().enumerate() {
                    if self.scene.segment_interior_is_walkable_cached(
                        self.nodes[node_index],
                        goal,
                        &mut parameters,
                        self.index.as_ref(),
                        self.obstacle_bounds.as_deref(),
                        &mut last_blocker,
                    ) {
                        winner = Some((pos, candidate_cost, node_index));
                        break;
                    }
                }
            }
            if let Some((pos, c_star, idx_star)) = winner {
                // Candidates before `pos` failed the visibility test. Only a later one within
                // `EPSILON` and with a smaller index could win the index-order scan. Replay
                // the scan then, up to `idx_star`: no higher index gains more than `EPSILON`
                // on the cheapest cost.
                let slice_end = if sorted_full { candidates.len() } else { TOP_K };
                let has_earlier_near_tie = candidates[pos + 1..slice_end]
                    .iter()
                    .take_while(|&&(cost, _)| cost <= c_star + EPSILON)
                    .any(|&(_, idx)| idx < idx_star);
                if has_earlier_near_tie {
                    for (node_index, &node) in self.nodes[..=idx_star].iter().enumerate().skip(1) {
                        let candidate_cost = self.distances[node_index] + node.distance_to(goal);
                        if candidate_cost + EPSILON < best_cost
                            && !self.wedges[node_index].blocks_ray(node, goal)
                            && self.scene.segment_interior_is_walkable(
                                node,
                                goal,
                                &mut parameters,
                                self.index.as_ref(),
                            )
                        {
                            best_cost = candidate_cost;
                            best_terminal = Some(node_index);
                        }
                    }
                } else {
                    best_cost = c_star;
                    best_terminal = Some(idx_star);
                }
            }
        }

        match best_terminal {
            Some(node_index) => {
                let mut points = reconstruct_path(&self.nodes, &self.predecessors, node_index);
                if !points_equal(
                    *points.last().expect("source-rooted path must be non-empty"),
                    goal,
                ) {
                    points.push(goal);
                }

                crate::continuous::found(
                    PolygonPath::from_points_with_cost(points, best_cost)
                        .expect("polygon path contains at least one point"),
                    visited_nodes,
                )
            }
            None => crate::continuous::not_found(visited_nodes),
        }
    }
}

/// Same lazy relaxation as the online visibility graph, without a goal bound,
/// because every node needs its final distance. Unreachable and sealed nodes keep an
/// infinite distance.
fn shortest_paths_from_source_lazy(
    scene: &PolygonScene,
    nodes: &[Point2],
    traversable: &[bool],
    wedges: &[LocalWedge],
    index: Option<&BoundsTree>,
    obstacle_bounds: Option<&[crate::polygonal::WorldBounds]>,
    source_index: usize,
) -> (Vec<f64>, Vec<Option<usize>>) {
    let node_count = nodes.len();
    let mut distances = vec![f64::INFINITY; node_count];
    let mut predecessors = vec![None; node_count];
    let mut closed = vec![false; node_count];
    let mut parameters = Vec::new();
    let mut frontier = BinaryHeap::new();

    distances[source_index] = 0.0;
    frontier.push(HeapEntry {
        node_index: source_index,
        cost: 0.0,
    });

    while let Some(entry) = frontier.pop() {
        let u = entry.node_index;
        if closed[u] {
            continue;
        }

        closed[u] = true;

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

            let best_dist = distances[neighbor_index];
            if best_dist.is_finite() {
                let rem = best_dist - entry.cost;
                if rem <= 0.0 || d2 > rem * rem * (1.0 + 1e-11) {
                    continue;
                }
            }
            if u_wedge.blocks_ray(u_pt, v_pt) || wedges[neighbor_index].blocks_ray(v_pt, u_pt) {
                continue;
            }

            let next_cost = entry.cost + d2.sqrt();
            if next_cost + EPSILON >= best_dist {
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

    (distances, predecessors)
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
    // Lowest cost pops first, then lowest index, so predecessors are deterministic.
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
    use super::{ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuilder};
    use crate::{
        continuous::PolygonPathfinder,
        polygonal::{Point2, Polygon, PolygonScene, PolygonSearchRequest, WorldBounds},
        visibility_graph::VisibilityGraph,
    };

    #[test]
    fn build_error_wraps_scene_validation_failures() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        };
        let builder = ContinuousShortestPathMap;

        let error = builder
            .preprocess(&scene, Point2::new(5.0, 0.0))
            .expect_err("sealed-boundary source should fail");

        assert_eq!(
            error,
            crate::shortest_path_map::PolygonShortestPathMapBuildError::InvalidScene {
                source: crate::polygonal::PolygonValidationError::EndpointNotTraversable {
                    endpoint: crate::polygonal::PolygonEndpoint::Source,
                    point: Point2::new(5.0, 0.0),
                },
            }
        );
    }

    #[test]
    fn source_rooted_map_surface_supports_repeated_goal_queries() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: Vec::new(),
        };
        let builder = ContinuousShortestPathMap;
        let map = builder
            .preprocess(&scene, Point2::new(1.0, 1.0))
            .expect("shortest-path map should preprocess");

        assert_eq!(builder.name(), "continuous-shortest-path-map");
        assert_eq!(map.name(), "continuous-shortest-path-map");
        assert_eq!(map.source(), Point2::new(1.0, 1.0));

        let first = map.query(Point2::new(5.0, 1.0));
        let second = map.query(Point2::new(7.0, 4.0));

        assert!(first.as_ref().expect("valid search request").is_found());
        assert!(second.as_ref().expect("valid search request").is_found());
        assert_eq!(
            first
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should be present")
                .points(),
            &[Point2::new(1.0, 1.0), Point2::new(5.0, 1.0)]
        );
        assert_eq!(
            second
                .as_ref()
                .expect("valid search request")
                .path()
                .expect("path should be present")
                .points(),
            &[Point2::new(1.0, 1.0), Point2::new(7.0, 4.0)]
        );
    }

    #[test]
    fn large_coordinates_do_not_hide_a_shorter_walkable_detour() {
        // Rounding hides the edge from the triangle's top corner to its left one.
        // Pruning must not then drop the detour around the block above it.
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(21000.0, 21000.0)),
            obstacles: vec![
                Polygon::new(vec![
                    Point2::new(11000.0, 11000.0),
                    Point2::new(12634.7, 11000.0),
                    Point2::new(12405.4, 13915.6),
                ]),
                Polygon::new(vec![
                    Point2::new(11000.0, 16000.0),
                    Point2::new(13089.4, 16000.0),
                    Point2::new(13089.4, 17965.6),
                    Point2::new(11000.0, 17965.6),
                ]),
            ],
        };
        let source = Point2::new(15710.3, 17600.0);
        let corner = Point2::new(13089.4, 16000.0);
        let goal = Point2::new(11000.0, 11000.0);
        assert!(scene.segment_is_walkable(source, corner));
        assert!(scene.segment_is_walkable(corner, goal));
        let detour = source.distance_to(corner) + corner.distance_to(goal);

        let map = ContinuousShortestPathMap
            .preprocess(&scene, source)
            .expect("valid scene");
        let mapped = map.query(goal).expect("valid goal");
        let searched = VisibilityGraph
            .search(&scene, PolygonSearchRequest::new(source, goal))
            .expect("valid request");
        for cost in [mapped.cost(), searched.cost()] {
            assert!(cost.expect("route exists") <= detour + 1e-9);
        }
    }

    #[test]
    fn continuous_shortest_path_map_reuses_preprocessed_source_for_multiple_goals() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(12.0, 12.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 4.0),
                Point2::new(6.0, 4.0),
                Point2::new(6.0, 8.0),
                Point2::new(4.0, 8.0),
            ])],
        };
        let source = Point2::new(1.0, 1.0);
        let map = ContinuousShortestPathMap
            .preprocess(&scene, source)
            .expect("reusable shortest-path map should preprocess");
        let baseline = VisibilityGraph;

        for (goal, fixture_name) in [
            (Point2::new(10.0, 5.0), "multi-goal-bottom-detour"),
            (Point2::new(10.0, 10.0), "multi-goal-top-detour"),
        ] {
            let request = PolygonSearchRequest::new(source, goal);
            let result = map.query(goal).expect("test request should be valid");
            let baseline_result = baseline
                .search(&scene, request)
                .expect("test request should be valid");
            let path = result.path().expect("prepared map path should be found");
            let baseline_path = baseline_result
                .path()
                .expect("baseline path should be found");

            assert_eq!(path.points().first(), Some(&source), "{fixture_name}");
            assert_eq!(path.points().last(), Some(&goal), "{fixture_name}");
            assert!(
                path.points()
                    .windows(2)
                    .all(|pair| scene.segment_is_walkable(pair[0], pair[1])),
                "prepared map path should remain walkable for {fixture_name}"
            );
            assert!(
                (path.cost() - baseline_path.cost()).abs() <= 1e-9,
                "{} should match {} cost for the {} fixture",
                map.name(),
                baseline.name(),
                fixture_name
            );
        }
    }

    #[test]
    fn source_rooted_map_reports_no_path_for_separator_goal() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        };
        let map = ContinuousShortestPathMap
            .preprocess(&scene, Point2::new(2.0, 5.0))
            .expect("source should preprocess");

        let result = map.query(Point2::new(8.0, 5.0));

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
}
