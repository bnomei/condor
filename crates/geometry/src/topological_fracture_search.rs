//! Exact polygonal pathfinder using topological fracture search (TFS).
//!
//! # Surface
//!
//! Online [`crate::continuous::PolygonPathfinder`] alternative to the visibility
//! graph: no all-pairs edge materialization. A **taut** candidate can still
//! cross obstacles. The best-first search resolves collisions on demand:
//!
//! 1. Start with the straight segment from start to goal.
//! 2. **Fracture** the first blocked segment around an obstacle. Try both
//!    directions along its boundary and shortcut each chain where visible.
//! 3. Queue each distinct taut path once, cheapest first. Stop when a fully
//!    walkable path is dequeued.
//!
//! # Cost and behavior
//!
//! **Cost model**: Euclidean length of the taut polyline. **Exactness**: same
//! free-space contract as [`crate::visibility_graph::VisibilityGraph`]. Often
//! cheaper on sparse pillar forests; denser all-pairs visibility graphs can
//! still win on many pack scenes.
//!
//! Use [`TopologicalFractureSearch::inspect`] for expansion counters
//! (keep/revert); plain [`PolygonPathfinder::search`] stays lean.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::continuous::{PolygonPath, PolygonPathfinder, PolygonSearchResult};
use crate::polygonal::{
    Point2, Polygon, PolygonScene, PolygonSearchRequest, interpolate_segment, segment_parameters,
};

const EPSILON: f64 = 1e-9;

/// Online exact continuous pathfinder via topological fracture search.
///
/// Each query owns its frontier and shortcut visibility cache. Endpoints that
/// fail [`PolygonScene::is_walkable`] produce typed errors. A subsequent failure
/// of [`PolygonScene::validate`], including a sealed endpoint, yields `NoPath`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TopologicalFractureSearch;

/// Expansion counters collected only by [`TopologicalFractureSearch::inspect`].
///
/// Compare search work on the same scene, not elapsed time or heap bytes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TfsDiagnostics {
    /// Nodes dequeued from the best-first frontier (including the solution node).
    pub visited_nodes: usize,
    /// Times an obstructed taut path was fractured against an obstacle.
    pub fractures: usize,
    /// Child candidates produced by fracture (before visited-set filtering).
    pub children_generated: usize,
    /// Children inserted into the frontier (new taut path keys only).
    pub children_admitted: usize,
    /// Largest anchor count before tautening among candidates admitted to the frontier.
    pub max_anchors: usize,
    /// Peak taut polyline vertex count observed on any node.
    pub max_taut_len: usize,
    /// Peak binary-heap size during search.
    pub peak_frontier_len: usize,
    /// Peak frontier size plus visited path keys, excluding the shortcut cache
    /// and scratch space. Stays zero if the search exhausts its budget.
    pub memory_proxy: usize,
}

/// Instrumented TFS outcome: pathfinder result plus expansion diagnostics.
#[derive(Debug, Clone, PartialEq)]
pub struct TfsInspection {
    /// Same found / no-path / invalid-endpoint shape as [`PolygonPathfinder::search`].
    pub result: PolygonSearchResult,
    /// Counters for the run; zeroed on early invalid-endpoint returns.
    pub diagnostics: TfsDiagnostics,
}

impl TopologicalFractureSearch {
    /// Search with instrumentation for stress-pack keep/revert analysis.
    ///
    /// Invalid endpoints are reported through [`TfsInspection::result`] with the
    /// same errors as [`PolygonPathfinder::search`]. Diagnostics remain default
    /// when search aborts before expansion.
    #[must_use]
    pub fn inspect(&self, scene: &PolygonScene, request: PolygonSearchRequest) -> TfsInspection {
        if !scene.is_walkable(request.start) {
            return TfsInspection {
                result: Err(crate::continuous::PolygonSearchError::InvalidStart {
                    point: request.start,
                }),
                diagnostics: TfsDiagnostics::default(),
            };
        }
        if !scene.is_walkable(request.goal) {
            return TfsInspection {
                result: Err(crate::continuous::PolygonSearchError::InvalidGoal {
                    point: request.goal,
                }),
                diagnostics: TfsDiagnostics::default(),
            };
        }
        let execution = search_impl::<true>(scene, request);
        TfsInspection {
            result: execution.result,
            diagnostics: execution.diagnostics,
        }
    }
}

impl PolygonPathfinder for TopologicalFractureSearch {
    fn name(&self) -> &'static str {
        "topological-fracture-search"
    }

    /// Exact free-space path via taut-path fracture expansion (no diagnostics).
    ///
    /// Prefer [`Self::inspect`] when expansion counters are needed for keep/revert.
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
        search_impl::<false>(scene, request).result
    }
}

struct SearchExecution {
    result: PolygonSearchResult,
    diagnostics: TfsDiagnostics,
}

fn search_impl<const TRACK: bool>(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
) -> SearchExecution {
    let mut diagnostics = TfsDiagnostics::default();

    if scene.validate(request).is_err() {
        return SearchExecution {
            result: crate::continuous::not_found(0),
            diagnostics,
        };
    }

    if points_equal(request.start, request.goal) {
        let result = crate::continuous::found(
            PolygonPath::from_points(vec![request.start])
                .expect("polygon path contains at least one point"),
            1,
        );
        if TRACK {
            diagnostics.visited_nodes = 1;
            diagnostics.max_anchors = 1;
            diagnostics.max_taut_len = 1;
            diagnostics.peak_frontier_len = 1;
            diagnostics.memory_proxy = 1;
        }
        return SearchExecution {
            result,
            diagnostics,
        };
    }

    let root = FractureNode::new(2, vec![request.start, request.goal]);
    let mut frontier = BinaryHeap::from([root]);
    let mut visited = HashSet::from([path_key(frontier.peek().expect("root node").taut_path())]);
    let mut visibility = HashMap::new();
    let mut parameters = Vec::new();
    let mut visited_nodes = 0usize;
    let watch = condor_core::BudgetWatch::start(request.budget);

    if TRACK {
        diagnostics.peak_frontier_len = frontier.len();
        diagnostics.max_anchors = frontier.peek().map(|node| node.anchor_count).unwrap_or(0);
        diagnostics.max_taut_len = frontier
            .peek()
            .map(|node| node.taut_path.len())
            .unwrap_or(0);
    }

    while let Some(node) = frontier.pop() {
        visited_nodes += 1;
        if TRACK {
            diagnostics.visited_nodes = visited_nodes;
            diagnostics.max_anchors = diagnostics.max_anchors.max(node.anchor_count);
            diagnostics.max_taut_len = diagnostics.max_taut_len.max(node.taut_path.len());
        }

        let Some((segment_index, obstacle_index)) =
            first_collision(scene, node.taut_path(), &visibility, &mut parameters)
        else {
            if TRACK {
                diagnostics.memory_proxy = diagnostics.peak_frontier_len + visited.len();
            }
            return SearchExecution {
                result: crate::continuous::found(
                    PolygonPath::from_points_with_cost(node.taut_path, node.cost)
                        .expect("polygon path contains at least one point"),
                    visited_nodes,
                ),
                diagnostics,
            };
        };

        if let Err(reason) = watch.check(visited_nodes) {
            return SearchExecution {
                result: Err(crate::continuous::budget_error(reason)),
                diagnostics,
            };
        }

        if TRACK {
            diagnostics.fractures += 1;
        }

        fracture_node(
            scene,
            &node,
            segment_index,
            obstacle_index,
            &mut visibility,
            &mut parameters,
            |anchor_count, taut_path| {
                if TRACK {
                    diagnostics.children_generated += 1;
                }
                // Siblings reuse the anchor buffer. Copy its taut points only
                // when the frontier needs to retain a new path.
                if visited.insert(path_key(taut_path)) {
                    if TRACK {
                        diagnostics.children_admitted += 1;
                        diagnostics.max_anchors = diagnostics.max_anchors.max(anchor_count);
                        diagnostics.max_taut_len = diagnostics.max_taut_len.max(taut_path.len());
                    }
                    frontier.push(FractureNode::new(anchor_count, taut_path.to_vec()));
                }
            },
        );
        if TRACK {
            diagnostics.peak_frontier_len = diagnostics.peak_frontier_len.max(frontier.len());
        }
    }

    if TRACK {
        diagnostics.visited_nodes = visited_nodes;
        diagnostics.memory_proxy = diagnostics.peak_frontier_len + visited.len();
    }

    SearchExecution {
        result: crate::continuous::not_found(visited_nodes),
        diagnostics,
    }
}

#[derive(Debug, Clone, PartialEq)]
struct FractureNode {
    // Equal costs favor fewer anchors before tautening, not fewer points after it.
    anchor_count: usize,
    taut_path: Vec<Point2>,
    cost: f64,
}

impl FractureNode {
    fn new(anchor_count: usize, taut_path: Vec<Point2>) -> Self {
        let cost = polyline_length(&taut_path);
        Self {
            anchor_count,
            taut_path,
            cost,
        }
    }

    fn taut_path(&self) -> &[Point2] {
        &self.taut_path
    }
}

impl Eq for FractureNode {}

impl Ord for FractureNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.anchor_count.cmp(&self.anchor_count))
    }
}

impl PartialOrd for FractureNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn fracture_node(
    scene: &PolygonScene,
    node: &FractureNode,
    segment_index: usize,
    obstacle_index: usize,
    visibility: &mut HashMap<[u64; 4], bool>,
    parameters: &mut Vec<f64>,
    mut emit: impl FnMut(usize, &[Point2]),
) {
    let start = node.taut_path()[segment_index];
    let goal = node.taut_path()[segment_index + 1];
    let parent_end = *node
        .taut_path()
        .last()
        .expect("a fractured path has a segment");
    let obstacle = &scene.obstacles[obstacle_index];
    let vertices = obstacle.vertices();

    // Keep small shortcut sets across fractures, without accumulating every
    // segment in the search. Never evict while siblings share the same chain.
    if visibility.len() > 32 {
        visibility.clear();
    }

    // All entries share the same exits. Test only the fractured obstacle here:
    // a collision with another obstacle can be resolved by a later fracture.
    let mut exits = None;
    let mut anchors = Vec::new();
    for (start_vertex_index, &branch_start) in vertices.iter().enumerate() {
        if segment_collides_obstacle(scene, start, branch_start, obstacle, parameters) {
            continue;
        }

        let exits = exits.get_or_insert_with(|| {
            (0..vertices.len())
                .filter(|&i| {
                    !segment_collides_obstacle(scene, vertices[i], goal, obstacle, parameters)
                })
                .collect::<Vec<_>>()
        });
        for &goal_vertex_index in exits.iter() {
            for forward in [true, false] {
                anchors.clear();
                anchors.reserve(node.taut_path.len() + vertices.len());
                anchors.extend_from_slice(&node.taut_path()[..=segment_index]);
                append_chain(
                    &mut anchors,
                    vertices,
                    start_vertex_index,
                    goal_vertex_index,
                    forward,
                );
                for &point in &node.taut_path()[(segment_index + 1)..] {
                    push_unique_point(&mut anchors, point);
                }

                let anchor_count = anchors.len();
                tauten_path(&mut anchors, parent_end, &mut |a, b| {
                    *visibility
                        .entry(segment_key(a, b))
                        .or_insert_with(|| scene.segment_is_walkable_with_scratch(a, b, parameters))
                });
                emit(anchor_count, &anchors);
            }
        }
    }
}

fn tauten_path(
    anchors: &mut Vec<Point2>,
    parent_end: Point2,
    visible: &mut impl FnMut(Point2, Point2) -> bool,
) {
    anchors.dedup_by(|a, b| points_equal(*a, *b));
    if anchors.len() <= 2 {
        return;
    }

    let mut index = 0usize;
    let mut kept = 1;

    // The parent rejected the direct segment, either on collision or when
    // tautened. The start is unchanged, but dedup can replace the last point.
    let end = anchors[anchors.len() - 1];
    let same_end =
        end.x.to_bits() == parent_end.x.to_bits() && end.y.to_bits() == parent_end.y.to_bits();
    let mut next = anchors.len() - 1 - usize::from(same_end);
    while index < anchors.len() - 1 {
        while next > index + 1 && !visible(anchors[index], anchors[next]) {
            next -= 1;
        }

        // The output prefix never overtakes the next unread anchor.
        anchors[kept] = anchors[next];
        kept += 1;
        index = next;
        next = anchors.len() - 1;
    }

    anchors.truncate(kept);
}

// Reversing a segment can round its intersection samples differently.
fn segment_key(a: Point2, b: Point2) -> [u64; 4] {
    [a.x.to_bits(), a.y.to_bits(), b.x.to_bits(), b.y.to_bits()]
}

fn first_collision(
    scene: &PolygonScene,
    path: &[Point2],
    visibility: &HashMap<[u64; 4], bool>,
    parameters: &mut Vec<f64>,
) -> Option<(usize, usize)> {
    for (segment_index, pair) in path.windows(2).enumerate() {
        if visibility
            .get(&segment_key(pair[0], pair[1]))
            .copied()
            .unwrap_or_else(|| scene.segment_is_walkable_with_scratch(pair[0], pair[1], parameters))
        {
            continue;
        }

        for (obstacle_index, obstacle) in scene.obstacles.iter().enumerate() {
            if segment_collides_obstacle(scene, pair[0], pair[1], obstacle, parameters) {
                return Some((segment_index, obstacle_index));
            }
        }
    }

    None
}

fn append_chain(
    anchors: &mut Vec<Point2>,
    vertices: &[Point2],
    start_vertex_index: usize,
    goal_vertex_index: usize,
    forward: bool,
) {
    let mut index = start_vertex_index;
    push_unique_point(anchors, vertices[index]);

    while index != goal_vertex_index {
        index = if forward {
            (index + 1) % vertices.len()
        } else if index == 0 {
            vertices.len() - 1
        } else {
            index - 1
        };
        push_unique_point(anchors, vertices[index]);
    }
}

fn segment_collides_obstacle(
    scene: &PolygonScene,
    start: Point2,
    end: Point2,
    obstacle: &Polygon,
    scratch: &mut Vec<f64>,
) -> bool {
    let parameters = segment_parameters(start, end, std::slice::from_ref(obstacle), scratch);

    for interval in parameters.windows(2) {
        if interval[1] - interval[0] <= EPSILON {
            continue;
        }

        let midpoint = interpolate_segment(start, end, (interval[0] + interval[1]) / 2.0);
        if obstacle.blocks_point(midpoint, Some(scene.world_bounds)) {
            return true;
        }
    }

    for parameter in parameters {
        let point = interpolate_segment(start, end, *parameter);
        if obstacle.blocks_point(point, Some(scene.world_bounds)) {
            return true;
        }
    }

    false
}

fn polyline_length(path: &[Point2]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}

fn push_unique_point(points: &mut Vec<Point2>, point: Point2) {
    if points.last().is_none_or(|last| !points_equal(*last, point)) {
        points.push(point);
    }
}

fn path_key(path: &[Point2]) -> Vec<(u64, u64)> {
    path.iter()
        .map(|point| (point.x.to_bits(), point.y.to_bits()))
        .collect()
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

#[cfg(test)]
mod tests {
    use super::TopologicalFractureSearch;
    use crate::continuous::PolygonPathfinder;
    use crate::polygonal::{Point2, Polygon, PolygonScene, PolygonSearchRequest, WorldBounds};

    #[test]
    fn tfs_finds_direct_path_in_open_space() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: Vec::new(),
        };
        let request = PolygonSearchRequest::new(Point2::new(1.0, 1.0), Point2::new(9.0, 1.0));

        let result = TopologicalFractureSearch.search(&scene, request);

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
    fn tfs_reports_no_path_for_separator() {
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

        let result = TopologicalFractureSearch.search(&scene, request);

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
    fn inspect_reports_zero_fractures_on_open_space() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: Vec::new(),
        };
        let request = PolygonSearchRequest::new(Point2::new(1.0, 1.0), Point2::new(9.0, 1.0));
        let inspection = TopologicalFractureSearch.inspect(&scene, request);
        assert!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .is_found()
        );
        assert_eq!(inspection.diagnostics.fractures, 0);
        assert_eq!(inspection.diagnostics.children_generated, 0);
        assert_eq!(inspection.diagnostics.visited_nodes, 1);
    }

    #[test]
    fn inspect_rechecks_the_shortcut_when_a_corner_replaces_the_goal() {
        let corner = Point2::new(8.0, 4.0);
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(2.0, 1.0),
                Point2::new(8.0, 1.0),
                corner,
                Point2::new(2.0, 4.0),
            ])],
        };
        let start = Point2::new(1.0, 4.0);
        let goal = Point2::new(corner.x - 0.3e-9, corner.y - 0.97e-9);
        assert!(!scene.segment_is_walkable(start, goal));
        assert!(scene.segment_is_walkable(start, corner));

        let inspection =
            TopologicalFractureSearch.inspect(&scene, PolygonSearchRequest::new(start, goal));
        // Chains ending at the visible corner shorten to the same direct path.
        assert_eq!(inspection.diagnostics.children_admitted, 3);
    }

    #[test]
    fn inspect_reports_fractures_on_blocked_rectangle() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 3.0),
                Point2::new(6.0, 3.0),
                Point2::new(6.0, 7.0),
                Point2::new(4.0, 7.0),
            ])],
        };
        let request = PolygonSearchRequest::new(Point2::new(1.0, 5.0), Point2::new(9.0, 5.0));
        let inspection = TopologicalFractureSearch.inspect(&scene, request);
        assert!(
            inspection
                .result
                .as_ref()
                .expect("valid search request")
                .is_found()
        );
        assert!(inspection.diagnostics.fractures > 0);
        assert!(inspection.diagnostics.children_generated > 0);
        assert!(inspection.diagnostics.children_admitted > 0);
        assert!(inspection.diagnostics.memory_proxy > 0);
    }
}
