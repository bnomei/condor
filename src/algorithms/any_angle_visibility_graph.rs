//! Crate-private exact corner-visibility oracle for the any-angle grid lane.
//!
//! This is the independent correctness authority for v0 Euclidean optimality on
//! integer-grid vertices. It does not replace public [`crate::Anya`] (which still
//! delegates to Theta*).

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::{
    Grid,
    any_angle::{
        AnyAngleSearchError, AnyAngleSearchRequest, AnyAngleSearchResult, AnyAngleSearchStats,
    },
    any_angle_geometry::{
        approximately_equal, canonicalize_grid_vertex, extract_boundary_edges, is_endpoint_valid,
        retained_visibility_vertices, sampling_segment_is_legal, segment_is_legal,
        validated_any_angle_path,
    },
    polygonal::Point2,
    search::SearchOutcome,
};

/// Instrumentation counters for oracle build and query phases.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AnyAngleOracleDiagnostics {
    pub boundary_edges: usize,
    pub retained_corners: usize,
    pub visibility_checks: usize,
    pub accepted_edges: usize,
    pub settled_nodes: usize,
    pub relaxations: usize,
    pub pushes: usize,
    pub stale_pops: usize,
    pub frontier_peak: usize,
    pub path_point_count: usize,
}

/// Exact corner-visibility oracle (all-pairs graph, deterministic Dijkstra).
#[derive(Debug, Clone, Copy, Default)]
pub struct AnyAngleVisibilityGraphOracle;

impl AnyAngleVisibilityGraphOracle {
    /// Runs one exact oracle search and returns diagnostics alongside the result.
    pub fn search_with_diagnostics(
        &self,
        grid: &Grid,
        request: AnyAngleSearchRequest,
    ) -> (AnyAngleSearchResult, AnyAngleOracleDiagnostics) {
        let Some(start) = canonicalize_grid_vertex(request.start) else {
            return (
                Err(AnyAngleSearchError::InvalidStart {
                    point: request.start,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        };
        let Some(goal) = canonicalize_grid_vertex(request.goal) else {
            return (
                Err(AnyAngleSearchError::InvalidGoal {
                    point: request.goal,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        };
        if !is_endpoint_valid(grid, start) {
            return (
                Err(AnyAngleSearchError::InvalidStart {
                    point: request.start,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        }
        if !is_endpoint_valid(grid, goal) {
            return (
                Err(AnyAngleSearchError::InvalidGoal {
                    point: request.goal,
                }),
                AnyAngleOracleDiagnostics::default(),
            );
        }
        let request = AnyAngleSearchRequest::new(start, goal);

        if approximately_equal(request.start.x, request.goal.x)
            && approximately_equal(request.start.y, request.goal.y)
        {
            let path = validated_any_angle_path(grid, vec![request.start, request.goal])
                .expect("start equals goal path is non-empty");
            return (
                Ok(SearchOutcome::found(
                    path,
                    AnyAngleSearchStats { visited_nodes: 1 },
                )),
                AnyAngleOracleDiagnostics {
                    path_point_count: 2,
                    ..AnyAngleOracleDiagnostics::default()
                },
            );
        }

        let boundary_edges = extract_boundary_edges(grid).len();
        let mut nodes = retained_visibility_vertices(grid);
        let mut diagnostics = AnyAngleOracleDiagnostics {
            boundary_edges,
            retained_corners: nodes.len(),
            ..AnyAngleOracleDiagnostics::default()
        };
        nodes.push(request.start);
        nodes.push(request.goal);
        dedup_points(&mut nodes);

        let node_count = nodes.len();
        let mut adjacency = vec![Vec::new(); node_count];
        for left in 0..node_count {
            for right in left + 1..node_count {
                diagnostics.visibility_checks += 1;
                if !segment_is_legal(grid, nodes[left], nodes[right]) {
                    continue;
                }
                let weight = nodes[left].distance_to(nodes[right]);
                adjacency[left].push((right, weight));
                adjacency[right].push((left, weight));
                diagnostics.accepted_edges += 1;
            }
        }

        let start_index = nodes
            .iter()
            .position(|point| points_equal(*point, request.start))
            .expect("start node should exist");
        let goal_index = nodes
            .iter()
            .position(|point| points_equal(*point, request.goal))
            .expect("goal node should exist");

        let search = run_dijkstra(
            &nodes,
            &adjacency,
            start_index,
            goal_index,
            &mut diagnostics,
        );

        let Some((_, predecessors)) = search else {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                })),
                diagnostics,
            );
        };

        let mut path_points = reconstruct_path(&nodes, &predecessors, goal_index);
        elide_collinear_points(grid, &mut path_points);
        diagnostics.path_point_count = path_points.len();

        let Ok(path) = validated_any_angle_path(grid, path_points) else {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                })),
                diagnostics,
            );
        };
        if !path_endpoints_match_request(&path, request) {
            return (
                Ok(SearchOutcome::no_path(AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                })),
                diagnostics,
            );
        };
        (
            Ok(SearchOutcome::found(
                path,
                AnyAngleSearchStats {
                    visited_nodes: diagnostics.settled_nodes,
                },
            )),
            diagnostics,
        )
    }

    /// Runs one exact oracle search.
    pub fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        self.search_with_diagnostics(grid, request).0
    }
}

/// All-grid-vertex reference oracle using the independent sampling legality predicate.
#[derive(Debug, Clone, Copy, Default)]
pub struct AnyAngleSamplingReferenceOracle;

impl AnyAngleSamplingReferenceOracle {
    pub fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult {
        run_vertex_graph_oracle(
            grid,
            request,
            sampling_segment_is_legal,
            validated_sampling_any_angle_path,
            elide_collinear_sampling_points,
        )
    }
}

fn run_vertex_graph_oracle(
    grid: &Grid,
    request: AnyAngleSearchRequest,
    segment_legal: fn(&Grid, Point2, Point2) -> bool,
    build_path: fn(&Grid, Vec<Point2>) -> Result<crate::any_angle::AnyAnglePath, ()>,
    elide_collinear: fn(&Grid, &mut Vec<Point2>),
) -> AnyAngleSearchResult {
    let Some(start) = canonicalize_grid_vertex(request.start) else {
        return Err(AnyAngleSearchError::InvalidStart {
            point: request.start,
        });
    };
    let Some(goal) = canonicalize_grid_vertex(request.goal) else {
        return Err(AnyAngleSearchError::InvalidGoal {
            point: request.goal,
        });
    };
    if !is_endpoint_valid(grid, start) {
        return Err(AnyAngleSearchError::InvalidStart {
            point: request.start,
        });
    }
    if !is_endpoint_valid(grid, goal) {
        return Err(AnyAngleSearchError::InvalidGoal {
            point: request.goal,
        });
    }
    let request = AnyAngleSearchRequest::new(start, goal);

    if approximately_equal(request.start.x, request.goal.x)
        && approximately_equal(request.start.y, request.goal.y)
    {
        let path = build_path(grid, vec![request.start, request.goal])
            .expect("start equals goal path is non-empty");
        return Ok(SearchOutcome::found(
            path,
            AnyAngleSearchStats { visited_nodes: 1 },
        ));
    }

    let mut nodes = Vec::new();
    for vy in 0..=grid.height() {
        for vx in 0..=grid.width() {
            let point = Point2::new(vx as f64, vy as f64);
            if is_endpoint_valid(grid, point) {
                nodes.push(point);
            }
        }
    }

    let node_count = nodes.len();
    let mut adjacency = vec![Vec::new(); node_count];
    for left in 0..node_count {
        for right in left + 1..node_count {
            if !segment_legal(grid, nodes[left], nodes[right]) {
                continue;
            }
            let weight = nodes[left].distance_to(nodes[right]);
            adjacency[left].push((right, weight));
            adjacency[right].push((left, weight));
        }
    }

    let start_index = nodes
        .iter()
        .position(|point| points_equal(*point, request.start))
        .expect("start node should exist");
    let goal_index = nodes
        .iter()
        .position(|point| points_equal(*point, request.goal))
        .expect("goal node should exist");

    let mut diagnostics = AnyAngleOracleDiagnostics::default();
    let search = run_dijkstra(
        &nodes,
        &adjacency,
        start_index,
        goal_index,
        &mut diagnostics,
    );

    let Some((_, predecessors)) = search else {
        return Ok(SearchOutcome::no_path(AnyAngleSearchStats {
            visited_nodes: diagnostics.settled_nodes,
        }));
    };

    let mut path_points = reconstruct_path(&nodes, &predecessors, goal_index);
    elide_collinear(grid, &mut path_points);
    let Ok(path) = build_path(grid, path_points) else {
        return Ok(SearchOutcome::no_path(AnyAngleSearchStats {
            visited_nodes: diagnostics.settled_nodes,
        }));
    };
    if !path_endpoints_match_request(&path, request) {
        return Ok(SearchOutcome::no_path(AnyAngleSearchStats {
            visited_nodes: diagnostics.settled_nodes,
        }));
    }

    Ok(SearchOutcome::found(
        path,
        AnyAngleSearchStats {
            visited_nodes: diagnostics.settled_nodes,
        },
    ))
}

fn validated_sampling_any_angle_path(
    grid: &Grid,
    points: Vec<Point2>,
) -> Result<crate::any_angle::AnyAnglePath, ()> {
    if points.is_empty() {
        return Err(());
    }
    if !crate::any_angle_geometry::validate_sampling_path(grid, &points) {
        return Err(());
    }
    crate::any_angle::AnyAnglePath::from_points(points).map_err(|_| ())
}

fn elide_collinear_sampling_points(grid: &Grid, points: &mut Vec<Point2>) {
    elide_collinear_with_predicate(grid, points, sampling_segment_is_legal);
}

fn elide_collinear_with_predicate(
    grid: &Grid,
    points: &mut Vec<Point2>,
    segment_legal: fn(&Grid, Point2, Point2) -> bool,
) {
    if points.len() < 3 {
        return;
    }
    let mut simplified = Vec::with_capacity(points.len());
    simplified.push(points[0]);
    for index in 1..points.len() - 1 {
        let prev = simplified[simplified.len() - 1];
        let current = points[index];
        let next = points[index + 1];
        if !are_collinear(prev, current, next) {
            simplified.push(current);
        }
    }
    simplified.push(*points.last().expect("non-empty path"));
    if simplified
        .windows(2)
        .all(|pair| segment_legal(grid, pair[0], pair[1]))
    {
        *points = simplified;
    }
}

fn run_dijkstra(
    nodes: &[Point2],
    adjacency: &[Vec<(usize, f64)>],
    start_index: usize,
    goal_index: usize,
    diagnostics: &mut AnyAngleOracleDiagnostics,
) -> Option<(f64, Vec<Option<usize>>)> {
    let node_count = nodes.len();
    let mut dist = vec![f64::INFINITY; node_count];
    let mut predecessors = vec![None; node_count];
    let mut settled = vec![false; node_count];
    dist[start_index] = 0.0;

    let mut frontier = BinaryHeap::new();
    frontier.push(QueueEntry {
        node: start_index,
        cost: 0.0,
    });
    diagnostics.pushes += 1;
    diagnostics.frontier_peak = diagnostics.frontier_peak.max(frontier.len());

    while let Some(current) = frontier.pop() {
        if settled[current.node] {
            diagnostics.stale_pops += 1;
            continue;
        }
        if current.cost > dist[current.node] + 1e-15 {
            diagnostics.stale_pops += 1;
            continue;
        }

        settled[current.node] = true;
        diagnostics.settled_nodes += 1;
        if current.node == goal_index {
            return Some((dist[goal_index], predecessors));
        }

        for &(neighbor, weight) in &adjacency[current.node] {
            if settled[neighbor] {
                continue;
            }
            let candidate = dist[current.node] + weight;
            let better = candidate < dist[neighbor]
                || (approximately_equal(candidate, dist[neighbor])
                    && better_predecessor(current.node, predecessors[neighbor]));
            if better {
                dist[neighbor] = candidate;
                predecessors[neighbor] = Some(current.node);
                diagnostics.relaxations += 1;
                frontier.push(QueueEntry {
                    node: neighbor,
                    cost: candidate,
                });
                diagnostics.pushes += 1;
                diagnostics.frontier_peak = diagnostics.frontier_peak.max(frontier.len());
            }
        }
    }

    None
}

fn better_predecessor(candidate: usize, current: Option<usize>) -> bool {
    match current {
        None => true,
        Some(existing) => candidate < existing,
    }
}

fn reconstruct_path(
    nodes: &[Point2],
    predecessors: &[Option<usize>],
    goal_index: usize,
) -> Vec<Point2> {
    let mut path = vec![nodes[goal_index]];
    let mut current = goal_index;
    while let Some(previous) = predecessors[current] {
        path.push(nodes[previous]);
        if previous == current {
            break;
        }
        current = previous;
    }
    path.reverse();
    path
}

fn elide_collinear_points(grid: &Grid, points: &mut Vec<Point2>) {
    elide_collinear_with_predicate(grid, points, segment_is_legal);
}

fn are_collinear(a: Point2, b: Point2, c: Point2) -> bool {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let bcx = c.x - b.x;
    let bcy = c.y - b.y;
    (abx * bcy - aby * bcx).abs() <= 1e-12
}

fn dedup_points(points: &mut Vec<Point2>) {
    points.sort_by(|left, right| {
        left.x
            .partial_cmp(&right.x)
            .unwrap_or(Ordering::Equal)
            .then_with(|| left.y.partial_cmp(&right.y).unwrap_or(Ordering::Equal))
    });
    points.dedup_by(|left, right| points_equal(*left, *right));
}

fn points_equal(left: Point2, right: Point2) -> bool {
    approximately_equal(left.x, right.x) && approximately_equal(left.y, right.y)
}

fn path_endpoints_match_request(
    path: &crate::any_angle::AnyAnglePath,
    request: AnyAngleSearchRequest,
) -> bool {
    path.points().first() == Some(&request.start) && path.points().last() == Some(&request.goal)
}

#[derive(Debug, PartialEq)]
struct QueueEntry {
    node: usize,
    cost: f64,
}

impl Eq for QueueEntry {}

impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.node.cmp(&other.node))
    }
}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Grid;

    #[test]
    fn wall_detour_endpoints_are_preserved() {
        let mut grid = Grid::new(10, 10).expect("grid");
        for x in 0..8 {
            grid.set_cell(crate::Point::new(x, 5), crate::grid::Cell::Blocked)
                .expect("block");
        }
        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(0.0, 9.0));
        let (result, _) = AnyAngleVisibilityGraphOracle.search_with_diagnostics(&grid, request);
        let result = result.expect("valid request");
        assert!(
            result.is_found(),
            "wall detour should be reachable: {result:?}"
        );
        let path = result.path().expect("path");
        assert_eq!(path.points().first(), Some(&request.start));
        assert_eq!(path.points().last(), Some(&request.goal));
    }

    #[test]
    fn finite_2x2_vertex_pairs_are_oracle_connected() {
        let oracle = AnyAngleVisibilityGraphOracle;
        for mask in 0u16..(1 << 4) {
            let mut grid = Grid::new(2, 2).expect("grid");
            for y in 0..2 {
                for x in 0..2 {
                    if mask & (1 << (y * 2 + x)) != 0 {
                        grid.set_cell(crate::Point::new(x, y), crate::grid::Cell::Blocked)
                            .expect("block");
                    }
                }
            }
            for sy in 0..=2 {
                for sx in 0..=2 {
                    for gy in 0..=2 {
                        for gx in 0..=2 {
                            if sx == gx && sy == gy {
                                continue;
                            }
                            let request = AnyAngleSearchRequest::new(
                                Point2::new(sx as f64, sy as f64),
                                Point2::new(gx as f64, gy as f64),
                            );
                            let (result, _) = oracle.search_with_diagnostics(&grid, request);
                            let result = result.expect("valid request");
                            assert!(
                                result.is_found(),
                                "mask={mask:04b} ({sx},{sy})->({gx},{gy}) should be reachable"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn open_field_corner_oracle_finds_diagonal() {
        let grid = Grid::new(10, 10).expect("grid");
        let request = AnyAngleSearchRequest::new(Point2::new(0.0, 0.0), Point2::new(9.0, 9.0));
        let (result, _) = AnyAngleVisibilityGraphOracle.search_with_diagnostics(&grid, request);
        let result = result.expect("valid request");
        assert!(result.is_found(), "open field should be reachable");
        assert!(approximately_equal(
            result.path().expect("path").cost(),
            9.0 * 2.0_f64.sqrt(),
        ));
    }
}
