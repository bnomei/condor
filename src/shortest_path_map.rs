//! Source-rooted shortest-path maps for repeated polygonal goal queries.
//!
//! Preprocess once from a fixed [`PolygonScene`] source, then answer many goal
//! queries by stitching precomputed distances with a final visibility segment.

use std::{cmp::Ordering, collections::BinaryHeap, error::Error, fmt};

use crate::continuous::{PolygonPath, PolygonSearchResult};
use crate::polygonal::{Point2, PolygonScene};

const EPSILON: f64 = 1e-9;

/// Prepared map that answers shortest-path queries from a fixed source.
pub trait PolygonShortestPathMap {
    fn name(&self) -> &'static str;

    fn source(&self) -> Point2;

    fn query(&self, goal: Point2) -> PolygonSearchResult;
}

/// Preprocesses a polygon scene into a source-rooted shortest-path map.
pub trait PolygonShortestPathMapBuilder {
    type Map: PolygonShortestPathMap;

    fn name(&self) -> &'static str;

    fn preprocess(
        &self,
        scene: &PolygonScene,
        source: Point2,
    ) -> Result<Self::Map, PolygonShortestPathMapBuildError>;
}

/// Error returned when shortest-path map preprocessing fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolygonShortestPathMapBuildError {
    message: String,
}

impl PolygonShortestPathMapBuildError {
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PolygonShortestPathMapBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl Error for PolygonShortestPathMapBuildError {}

impl From<Box<dyn Error>> for PolygonShortestPathMapBuildError {
    fn from(error: Box<dyn Error>) -> Self {
        Self::new(error.to_string())
    }
}

/// Visibility-graph builder for source-rooted continuous shortest-path maps.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContinuousShortestPathMap;

/// Precomputed visibility-graph distances from one fixed source.
#[derive(Debug, Clone)]
pub struct PreparedContinuousShortestPathMap {
    scene: PolygonScene,
    source: Point2,
    nodes: Vec<Point2>,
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
        scene.validate_source(source)?;

        let nodes = collect_nodes(scene, source);
        let adjacency = build_visibility_edges(scene, &nodes);
        let (distances, predecessors) = shortest_paths_from_source(&adjacency, 0);

        Ok(PreparedContinuousShortestPathMap {
            scene: scene.clone(),
            source,
            nodes,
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
            return PolygonSearchResult::found(
                PolygonPath::from_points(vec![self.source])
                    .expect("polygon path contains at least one point"),
                1,
            );
        }

        if self.scene.validate_goal(goal).is_err() {
            return PolygonSearchResult::not_found(0);
        }

        let mut visited_nodes = 0usize;
        let mut best_terminal = None;
        let mut best_cost = f64::INFINITY;

        for (node_index, &node) in self.nodes.iter().enumerate() {
            visited_nodes += 1;

            if !self.distances[node_index].is_finite()
                || !self.scene.segment_is_walkable(node, goal)
            {
                continue;
            }

            let candidate_cost = self.distances[node_index] + node.distance_to(goal);
            if candidate_cost + EPSILON < best_cost {
                best_cost = candidate_cost;
                best_terminal = Some(node_index);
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

                PolygonSearchResult::found(
                    PolygonPath::from_points_with_cost(points, best_cost)
                        .expect("polygon path contains at least one point"),
                    visited_nodes,
                )
            }
            None => PolygonSearchResult::not_found(visited_nodes),
        }
    }
}

fn collect_nodes(scene: &PolygonScene, source: Point2) -> Vec<Point2> {
    let mut nodes = vec![source];
    for obstacle in &scene.obstacles {
        for &vertex in obstacle.vertices() {
            if !nodes.iter().any(|point| points_equal(*point, vertex)) {
                nodes.push(vertex);
            }
        }
    }
    nodes
}

fn build_visibility_edges(scene: &PolygonScene, nodes: &[Point2]) -> Vec<Vec<(usize, f64)>> {
    let mut adjacency = vec![Vec::new(); nodes.len()];

    for left_index in 0..nodes.len() {
        for right_index in (left_index + 1)..nodes.len() {
            let start = nodes[left_index];
            let end = nodes[right_index];
            if scene.segment_is_walkable(start, end) {
                let cost = start.distance_to(end);
                adjacency[left_index].push((right_index, cost));
                adjacency[right_index].push((left_index, cost));
            }
        }
    }

    adjacency
}

fn shortest_paths_from_source(
    adjacency: &[Vec<(usize, f64)>],
    source_index: usize,
) -> (Vec<f64>, Vec<Option<usize>>) {
    let mut distances = vec![f64::INFINITY; adjacency.len()];
    let mut predecessors = vec![None; adjacency.len()];
    let mut closed = vec![false; adjacency.len()];
    let mut frontier = BinaryHeap::new();

    distances[source_index] = 0.0;
    frontier.push(HeapEntry {
        node_index: source_index,
        cost: 0.0,
    });

    while let Some(entry) = frontier.pop() {
        if closed[entry.node_index] {
            continue;
        }

        closed[entry.node_index] = true;

        for &(neighbor_index, edge_cost) in &adjacency[entry.node_index] {
            if closed[neighbor_index] {
                continue;
            }

            let next_cost = entry.cost + edge_cost;
            if next_cost + EPSILON < distances[neighbor_index] {
                distances[neighbor_index] = next_cost;
                predecessors[neighbor_index] = Some(entry.node_index);
                frontier.push(HeapEntry {
                    node_index: neighbor_index,
                    cost: next_cost,
                });
            }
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
    use super::{
        ContinuousShortestPathMap, PolygonShortestPathMap, PolygonShortestPathMapBuildError,
        PolygonShortestPathMapBuilder,
    };
    use crate::polygonal::{Point2, Polygon, PolygonScene, WorldBounds};

    #[test]
    fn build_error_exposes_message() {
        let error = PolygonShortestPathMapBuildError::new("invalid source-rooted scene");

        assert_eq!(error.message(), "invalid source-rooted scene");
        assert_eq!(error.to_string(), "invalid source-rooted scene");
    }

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

        assert!(
            error
                .to_string()
                .contains("source must lie in traversable free space"),
            "unexpected error: {error}"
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

        assert!(first.is_found());
        assert!(second.is_found());
        assert_eq!(
            first.path.expect("path should be present").points(),
            &[Point2::new(1.0, 1.0), Point2::new(5.0, 1.0)]
        );
        assert_eq!(
            second.path.expect("path should be present").points(),
            &[Point2::new(1.0, 1.0), Point2::new(7.0, 4.0)]
        );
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

        assert!(!result.is_found());
        assert!(result.path.is_none());
        assert_eq!(result.stats.path_cost, None);
    }
}
