#![allow(dead_code)]

//! Independent portal-corner visibility oracle for exact navmesh routing validation.
//!
//! This module deliberately does not delegate segment legality to
//! [`condor::Navmesh::segment_is_walkable`] control flow. Public walkability is used
//! only as a post-search safety assertion on reconstructed paths.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use condor::{Navmesh, NavmeshPortal, NavmeshQuery, Point2};

pub const ABS_EPSILON: f64 = 1e-9;
/// Maximum mesh cell count for exhaustive corridor plus funnel enumeration.
pub const MAX_CORRIDOR_ORACLE_CELLS: usize = 8;
/// Safety cap when simple-path count explodes on degenerate meshes.
const MAX_SIMPLE_CELL_PATHS: usize = 256;
/// Safety cap for portal alternatives across one simple cell corridor.
const MAX_PORTAL_ASSIGNMENTS: usize = 256;
/// Total corridor/funnel work permitted for one oracle query.
const MAX_CORRIDOR_EVALUATIONS: usize = 256;

/// Scale-aware cost comparison for oracle differentials.
#[must_use]
pub fn cost_equal(left: f64, right: f64) -> bool {
    let scale = 1e-10 * left.abs().max(right.abs()).max(1.0);
    (left - right).abs() <= scale.max(ABS_EPSILON)
}

/// Instrumentation for corner-visibility oracle build and query.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NavmeshOracleDiagnostics {
    pub nodes: usize,
    pub visibility_checks: usize,
    pub accepted_edges: usize,
    pub settled_nodes: usize,
    pub relaxations: usize,
    pub pushes: usize,
    pub stale_pops: usize,
    pub frontier_peak: usize,
    pub path_point_count: usize,
}

/// Outcome of an exact navmesh oracle query.
#[derive(Debug, Clone, PartialEq)]
pub enum NavmeshOracleOutcome {
    Found { path: Vec<Point2>, cost: f64 },
    NoPath,
    InvalidStart,
    InvalidGoal,
}

/// Primary exact reference: all cell vertices and portal endpoints visibility graph.
#[derive(Debug, Clone, Copy, Default)]
pub struct NavmeshCornerVisibilityOracle;

impl NavmeshCornerVisibilityOracle {
    pub fn search(&self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshOracleOutcome {
        self.search_with_diagnostics(navmesh, query).0
    }

    pub fn search_with_diagnostics(
        &self,
        navmesh: &Navmesh,
        query: NavmeshQuery,
    ) -> (NavmeshOracleOutcome, NavmeshOracleDiagnostics) {
        if navmesh.locate_cells(query.start).is_empty() {
            return (
                NavmeshOracleOutcome::InvalidStart,
                NavmeshOracleDiagnostics::default(),
            );
        }
        if navmesh.locate_cells(query.goal).is_empty() {
            return (
                NavmeshOracleOutcome::InvalidGoal,
                NavmeshOracleDiagnostics::default(),
            );
        }

        if points_equal(query.start, query.goal) {
            return (
                NavmeshOracleOutcome::Found {
                    path: vec![query.start],
                    cost: 0.0,
                },
                NavmeshOracleDiagnostics {
                    nodes: 1,
                    path_point_count: 1,
                    ..NavmeshOracleDiagnostics::default()
                },
            );
        }

        let nodes = collect_corner_nodes(navmesh, query);
        let node_count = nodes.len();
        let mut diagnostics = NavmeshOracleDiagnostics {
            nodes: node_count,
            ..NavmeshOracleDiagnostics::default()
        };

        let mut adjacency = vec![Vec::new(); node_count];
        for left in 0..node_count {
            for right in left + 1..node_count {
                diagnostics.visibility_checks += 1;
                if !oracle_segment_is_walkable(navmesh, nodes[left], nodes[right]) {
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
            .position(|point| points_equal(*point, query.start))
            .expect("start node should exist after collection");
        let goal_index = nodes
            .iter()
            .position(|point| points_equal(*point, query.goal))
            .expect("goal node should exist after collection");

        let Some(predecessors) = run_dijkstra(
            &nodes,
            &adjacency,
            start_index,
            goal_index,
            &mut diagnostics,
        ) else {
            return (NavmeshOracleOutcome::NoPath, diagnostics);
        };

        let path = reconstruct_path(&nodes, &predecessors, start_index, goal_index);
        debug_assert!(
            navmesh.path_is_walkable(&path),
            "oracle path must satisfy public walkability contract"
        );
        let cost = polyline_length(&path);
        diagnostics.path_point_count = path.len();

        (NavmeshOracleOutcome::Found { path, cost }, diagnostics)
    }
}

/// Second independent authority: exhaustive simple-corridor enumeration with a
/// deterministic canonical ordered-portal funnel per fixed corridor.
///
/// For each fixed portal chain, the Detour-style simple stupid funnel emits the
/// taut corner chain through oriented portal bounds. Global optimality on tiny
/// meshes is the minimum across deduplicated simple corridors and portal
/// assignments, compared against the conservative corner-visibility graph.
#[derive(Debug, Clone, Copy, Default)]
pub struct NavmeshOrderedPortalFunnelOracle;

impl NavmeshOrderedPortalFunnelOracle {
    pub fn search(&self, navmesh: &Navmesh, query: NavmeshQuery) -> NavmeshOracleOutcome {
        if navmesh.cells().len() > MAX_CORRIDOR_ORACLE_CELLS {
            panic!(
                "ordered-portal funnel oracle is limited to {MAX_CORRIDOR_ORACLE_CELLS} cells, found {}",
                navmesh.cells().len()
            );
        }

        if navmesh.locate_cells(query.start).is_empty() {
            return NavmeshOracleOutcome::InvalidStart;
        }
        if navmesh.locate_cells(query.goal).is_empty() {
            return NavmeshOracleOutcome::InvalidGoal;
        }

        if points_equal(query.start, query.goal) {
            return NavmeshOracleOutcome::Found {
                path: vec![query.start],
                cost: 0.0,
            };
        }

        let start_cells = navmesh.locate_cells(query.start);
        let goal_cells = navmesh.locate_cells(query.goal);
        let cell_pairs = connected_cell_pairs(navmesh, &start_cells, &goal_cells);
        if cell_pairs.is_empty() {
            return NavmeshOracleOutcome::NoPath;
        }

        let mut best: Option<(Vec<Point2>, f64)> = None;
        let mut seen_corridors = BTreeSet::new();

        if oracle_segment_is_walkable(navmesh, query.start, query.goal) {
            let path = vec![query.start, query.goal];
            update_best_candidate(&mut best, path, polyline_length(&[query.start, query.goal]));
        }

        for (start_cell, goal_cell) in cell_pairs {
            for cell_path in enumerate_cell_paths(navmesh, start_cell, goal_cell) {
                if cell_path.len() < 2 {
                    continue;
                }
                for portal_assignments in portal_assignments_for_path(navmesh, &cell_path) {
                    let corridor_key = corridor_key(&cell_path, &portal_assignments);
                    if seen_corridors.contains(&corridor_key) {
                        continue;
                    }
                    if seen_corridors.len() >= MAX_CORRIDOR_EVALUATIONS {
                        panic!("corridor evaluation exceeded {MAX_CORRIDOR_EVALUATIONS}");
                    }
                    seen_corridors.insert(corridor_key);
                    if let Some((path, cost)) = funnel_path_for_corridor(
                        navmesh,
                        query.start,
                        query.goal,
                        &cell_path,
                        &portal_assignments,
                    ) {
                        update_best_candidate(&mut best, path, cost);
                    }
                }
            }
        }

        best.map_or(NavmeshOracleOutcome::NoPath, |(path, cost)| {
            debug_assert!(
                navmesh.path_is_walkable(&path),
                "funnel oracle path must satisfy public walkability contract"
            );
            NavmeshOracleOutcome::Found { path, cost }
        })
    }

    /// Funnel cost for one fixed simple corridor; used by mutation differentials.
    pub fn funnel_cost_for_fixed_corridor(
        navmesh: &Navmesh,
        query: NavmeshQuery,
        cell_path: &[usize],
        portals: &[NavmeshPortal],
    ) -> Option<f64> {
        funnel_path_for_corridor(navmesh, query.start, query.goal, cell_path, portals)
            .map(|(_, cost)| cost)
    }
}

fn funnel_path_for_corridor(
    navmesh: &Navmesh,
    start: Point2,
    goal: Point2,
    cell_path: &[usize],
    portals: &[NavmeshPortal],
) -> Option<(Vec<Point2>, f64)> {
    if portals.len() + 1 != cell_path.len() {
        return None;
    }

    let oriented = orient_portals_for_path(navmesh, cell_path, portals);
    let mut path = ordered_portal_funnel(start, goal, &oriented);
    dedup_consecutive_points(&mut path);
    if path.len() < 2 {
        return None;
    }
    if !path_segments_walkable(navmesh, &path) {
        return None;
    }
    let cost = polyline_length(&path);
    Some((path, cost))
}

fn corridor_key(cell_path: &[usize], portals: &[NavmeshPortal]) -> Vec<u64> {
    let mut key = Vec::with_capacity(cell_path.len() + portals.len() * 4);
    for &cell in cell_path {
        key.push(cell as u64);
    }
    key.push(u64::MAX);
    for portal in portals {
        key.push(portal.left_cell as u64);
        key.push(portal.right_cell as u64);
        key.push(portal.start.x.to_bits());
        key.push(portal.end.x.to_bits());
        key.push(portal.start.y.to_bits());
        key.push(portal.end.y.to_bits());
    }
    key
}

fn orient_portals_for_path(
    navmesh: &Navmesh,
    cell_path: &[usize],
    portals: &[NavmeshPortal],
) -> Vec<(Point2, Point2)> {
    cell_path
        .windows(2)
        .zip(portals.iter())
        .map(|(cells, portal)| orient_portal(navmesh, cells[0], cells[1], *portal))
        .collect()
}

fn orient_portal(
    navmesh: &Navmesh,
    from_cell: usize,
    to_cell: usize,
    portal: NavmeshPortal,
) -> (Point2, Point2) {
    let from_center = cell_centroid(navmesh, from_cell);
    let to_center = cell_centroid(navmesh, to_cell);
    let forward_x = to_center.x - from_center.x;
    let forward_y = to_center.y - from_center.y;
    let start_side = cross(
        forward_x,
        forward_y,
        portal.start.x - from_center.x,
        portal.start.y - from_center.y,
    );
    let end_side = cross(
        forward_x,
        forward_y,
        portal.end.x - from_center.x,
        portal.end.y - from_center.y,
    );
    if start_side + ABS_EPSILON >= end_side {
        (portal.start, portal.end)
    } else {
        (portal.end, portal.start)
    }
}

fn cell_centroid(navmesh: &Navmesh, cell_index: usize) -> Point2 {
    let vertices = navmesh.cells()[cell_index].vertices();
    let count = vertices.len() as f64;
    let x = vertices.iter().map(|point| point.x).sum::<f64>() / count;
    let y = vertices.iter().map(|point| point.y).sum::<f64>() / count;
    Point2::new(x, y)
}

/// Detour-style simple stupid funnel with corridor-relative portal orientation.
///
/// Corner restarts resume at `bound_index + 1` so degenerate portal chains cannot
/// spin on the apex portal.
fn ordered_portal_funnel(start: Point2, goal: Point2, portals: &[(Point2, Point2)]) -> Vec<Point2> {
    let mut chain = Vec::with_capacity(portals.len() + 2);
    chain.push((start, start));
    chain.extend_from_slice(portals);
    chain.push((goal, goal));

    let mut path = vec![start];
    let mut apex = start;
    let mut portal_left = start;
    let mut portal_right = start;
    let mut left_index = 0usize;
    let mut right_index = 0usize;

    let mut index = 1usize;
    let mut steps = 0usize;
    let step_limit = chain.len().saturating_mul(chain.len()).max(1);
    while index < chain.len() {
        steps += 1;
        assert!(
            steps <= step_limit,
            "ordered-portal funnel did not converge within {step_limit} steps"
        );
        let (new_left, new_right) = chain[index];

        if funnel_triarea2(apex, portal_right, new_right) <= 0.0 {
            if points_equal(apex, portal_right)
                || funnel_triarea2(apex, portal_left, new_right) > 0.0
            {
                portal_right = new_right;
                right_index = index;
            } else {
                let corner = portal_left;
                push_corner(&mut path, corner);
                apex = corner;
                portal_left = corner;
                portal_right = corner;
                right_index = left_index;
                index = left_index.saturating_add(1);
                continue;
            }
        }

        if funnel_triarea2(apex, portal_left, new_left) >= 0.0 {
            if points_equal(apex, portal_left)
                || funnel_triarea2(apex, portal_right, new_left) < 0.0
            {
                portal_left = new_left;
                left_index = index;
            } else {
                let corner = portal_right;
                push_corner(&mut path, corner);
                apex = corner;
                portal_left = corner;
                portal_right = corner;
                left_index = right_index;
                index = right_index.saturating_add(1);
                continue;
            }
        }

        index += 1;
    }

    push_corner(&mut path, goal);
    path
}

fn push_corner(points: &mut Vec<Point2>, point: Point2) {
    if points.last().is_none_or(|last| !points_equal(*last, point)) {
        points.push(point);
    }
}

/// Detour `triarea2(apex, b, c) = (c - apex) x (b - apex)`.
fn funnel_triarea2(apex: Point2, left: Point2, right: Point2) -> f64 {
    let ax = left.x - apex.x;
    let ay = left.y - apex.y;
    let bx = right.x - apex.x;
    let by = right.y - apex.y;
    (bx * ay) - (ax * by)
}

fn path_segments_walkable(navmesh: &Navmesh, path: &[Point2]) -> bool {
    path.windows(2)
        .all(|segment| oracle_segment_is_walkable(navmesh, segment[0], segment[1]))
}

fn update_best_candidate(best: &mut Option<(Vec<Point2>, f64)>, path: Vec<Point2>, cost: f64) {
    match best {
        None => *best = Some((path, cost)),
        Some((best_path, best_cost)) => {
            if cost + ABS_EPSILON < *best_cost
                || (cost_equal(cost, *best_cost) && path_lexicographically_less(&path, best_path))
            {
                *best = Some((path, cost));
            }
        }
    }
}

fn path_lexicographically_less(left: &[Point2], right: &[Point2]) -> bool {
    for (left_point, right_point) in left.iter().zip(right.iter()) {
        if points_equal(*left_point, *right_point) {
            continue;
        }
        match (
            left_point.x.total_cmp(&right_point.x),
            left_point.y.total_cmp(&right_point.y),
        ) {
            (Ordering::Less, _) | (Ordering::Equal, Ordering::Less) => return true,
            (Ordering::Greater, _) | (Ordering::Equal, Ordering::Greater) => return false,
            (Ordering::Equal, Ordering::Equal) => {}
        }
    }
    left.len() < right.len()
}

fn dedup_consecutive_points(path: &mut Vec<Point2>) {
    let mut deduped = Vec::with_capacity(path.len());
    for point in path.drain(..) {
        if deduped
            .last()
            .is_none_or(|last| !points_equal(*last, point))
        {
            deduped.push(point);
        }
    }
    *path = deduped;
}

/// Returns whether the independent and public segment predicates agree.
#[must_use]
pub fn segment_predicates_agree(navmesh: &Navmesh, start: Point2, end: Point2) -> bool {
    oracle_segment_is_walkable(navmesh, start, end) == navmesh.segment_is_walkable(start, end)
}

/// Independent portal-aware segment validator (does not call public walkability).
#[must_use]
pub fn oracle_segment_is_walkable(navmesh: &Navmesh, start: Point2, end: Point2) -> bool {
    if navmesh.locate_cells(start).is_empty() || navmesh.locate_cells(end).is_empty() {
        return false;
    }

    let mut parameters = vec![0.0, 1.0];
    for cell in navmesh.cells() {
        for (edge_start, edge_end) in polygon_edges(cell.vertices()) {
            parameters.extend(segment_intersection_parameters(
                start, end, edge_start, edge_end,
            ));
        }
    }
    sort_and_dedup_parameters(&mut parameters);

    for parameter in &parameters {
        let point = interpolate_segment(start, end, *parameter);
        if navmesh.locate_cells(point).is_empty() {
            return false;
        }
    }

    let mut interval_cells = Vec::new();
    for interval in parameters.windows(2) {
        let start_parameter = interval[0];
        let end_parameter = interval[1];
        if end_parameter - start_parameter <= ABS_EPSILON {
            continue;
        }

        let midpoint = interpolate_segment(start, end, (start_parameter + end_parameter) / 2.0);
        let cells = navmesh.locate_cells(midpoint);
        if cells.is_empty() {
            return false;
        }
        interval_cells.push(cells);
    }

    for (index, boundary_parameter) in parameters
        .iter()
        .copied()
        .enumerate()
        .skip(1)
        .take(interval_cells.len().saturating_sub(1))
    {
        let left_cells = &interval_cells[index - 1];
        let right_cells = &interval_cells[index];
        if shares_any_cell(left_cells, right_cells) {
            continue;
        }

        let boundary_point = interpolate_segment(start, end, boundary_parameter);
        if !oracle_portal_transition_allowed(navmesh, left_cells, right_cells, boundary_point) {
            return false;
        }
    }

    true
}

fn collect_corner_nodes(navmesh: &Navmesh, query: NavmeshQuery) -> Vec<Point2> {
    let mut nodes = vec![query.start, query.goal];
    for cell in navmesh.cells() {
        for &vertex in cell.vertices() {
            if is_legal_turn_node(navmesh, vertex) {
                nodes.push(vertex);
            }
        }
    }
    for portal in navmesh.portals() {
        nodes.push(portal.start);
        nodes.push(portal.end);
    }
    dedup_points(&mut nodes);
    nodes
}

fn is_legal_turn_node(navmesh: &Navmesh, point: Point2) -> bool {
    if navmesh
        .portals()
        .iter()
        .any(|portal| points_equal(point, portal.start) || points_equal(point, portal.end))
    {
        return true;
    }

    let cells = navmesh.locate_cells(point);
    if cells.is_empty() {
        return false;
    }
    if cells.len() == 1 {
        return true;
    }

    cells.windows(2).all(|pair| {
        portal_exists_between(navmesh, pair[0], pair[1])
            && navmesh.portals().iter().any(|portal| {
                let connects = (portal.left_cell == pair[0] && portal.right_cell == pair[1])
                    || (portal.left_cell == pair[1] && portal.right_cell == pair[0]);
                connects && point_on_segment(point, portal.start, portal.end)
            })
    })
}

fn portal_exists_between(navmesh: &Navmesh, left: usize, right: usize) -> bool {
    navmesh.portals().iter().any(|portal| {
        (portal.left_cell == left && portal.right_cell == right)
            || (portal.left_cell == right && portal.right_cell == left)
    })
}

fn dedup_points(points: &mut Vec<Point2>) {
    let mut deduped = Vec::with_capacity(points.len());
    'outer: for point in points.drain(..) {
        for existing in &deduped {
            if points_equal(*existing, point) {
                continue 'outer;
            }
        }
        deduped.push(point);
    }
    *points = deduped;
}

fn run_dijkstra(
    nodes: &[Point2],
    adjacency: &[Vec<(usize, f64)>],
    start_index: usize,
    goal_index: usize,
    diagnostics: &mut NavmeshOracleDiagnostics,
) -> Option<Vec<Option<usize>>> {
    let node_count = nodes.len();
    let mut labels = vec![f64::INFINITY; node_count];
    let mut predecessors = vec![None; node_count];
    let mut settled = vec![false; node_count];
    labels[start_index] = 0.0;

    let mut heap = BinaryHeap::new();
    heap.push(QueueState {
        total: 0.0,
        tie: start_index,
        node: start_index,
    });
    diagnostics.pushes += 1;
    diagnostics.frontier_peak = diagnostics.frontier_peak.max(heap.len());

    while let Some(state) = heap.pop() {
        if settled[state.node] {
            diagnostics.stale_pops += 1;
            continue;
        }
        settled[state.node] = true;
        diagnostics.settled_nodes += 1;

        if state.node == goal_index {
            return Some(predecessors);
        }

        for &(neighbor, weight) in &adjacency[state.node] {
            if settled[neighbor] {
                continue;
            }
            let candidate = labels[state.node] + weight;
            if candidate + ABS_EPSILON < labels[neighbor] {
                labels[neighbor] = candidate;
                predecessors[neighbor] = Some(state.node);
                diagnostics.relaxations += 1;
                heap.push(QueueState {
                    total: candidate,
                    tie: neighbor,
                    node: neighbor,
                });
                diagnostics.pushes += 1;
                diagnostics.frontier_peak = diagnostics.frontier_peak.max(heap.len());
            }
        }
    }

    None
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct QueueState {
    total: f64,
    tie: usize,
    node: usize,
}

impl Eq for QueueState {}

impl PartialOrd for QueueState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueueState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .total
            .total_cmp(&self.total)
            .then_with(|| other.tie.cmp(&self.tie))
    }
}

fn reconstruct_path(
    nodes: &[Point2],
    predecessors: &[Option<usize>],
    start_index: usize,
    goal_index: usize,
) -> Vec<Point2> {
    let mut path = vec![nodes[goal_index]];
    let mut current = goal_index;
    while current != start_index {
        let parent = predecessors[current].expect("connected path should have predecessors");
        path.push(nodes[parent]);
        current = parent;
    }
    path.reverse();
    path
}

fn oracle_portal_transition_allowed(
    navmesh: &Navmesh,
    left_cells: &[usize],
    right_cells: &[usize],
    boundary_point: Point2,
) -> bool {
    navmesh.portals().iter().any(|portal| {
        let connects_left_to_right =
            left_cells.contains(&portal.left_cell) && right_cells.contains(&portal.right_cell);
        let connects_right_to_left =
            left_cells.contains(&portal.right_cell) && right_cells.contains(&portal.left_cell);

        (connects_left_to_right || connects_right_to_left)
            && point_on_segment(boundary_point, portal.start, portal.end)
    })
}

fn connected_cell_pairs(
    navmesh: &Navmesh,
    start_cells: &[usize],
    goal_cells: &[usize],
) -> Vec<(usize, usize)> {
    let mut pairs = BTreeSet::new();
    for &start_cell in start_cells {
        for &goal_cell in goal_cells {
            if start_cell == goal_cell || cells_connected(navmesh, start_cell, goal_cell) {
                pairs.insert((start_cell, goal_cell));
            }
        }
    }
    pairs.into_iter().collect()
}

fn cells_connected(navmesh: &Navmesh, start_cell: usize, goal_cell: usize) -> bool {
    use std::collections::VecDeque;

    if start_cell >= navmesh.cells().len() || goal_cell >= navmesh.cells().len() {
        return false;
    }

    let mut seen = vec![false; navmesh.cells().len()];
    let mut frontier = VecDeque::from([start_cell]);
    seen[start_cell] = true;

    while let Some(cell_index) = frontier.pop_front() {
        if cell_index == goal_cell {
            return true;
        }
        for neighbor in unique_neighbors(navmesh, cell_index) {
            if neighbor >= seen.len() || seen[neighbor] {
                continue;
            }
            seen[neighbor] = true;
            frontier.push_back(neighbor);
        }
    }

    false
}

fn enumerate_cell_paths(navmesh: &Navmesh, start_cell: usize, goal_cell: usize) -> Vec<Vec<usize>> {
    let mut paths = Vec::new();
    let mut current_path = vec![start_cell];
    let mut on_path = vec![false; navmesh.cells().len()];
    on_path[start_cell] = true;
    enumerate_cell_paths_dfs(
        navmesh,
        start_cell,
        goal_cell,
        &mut current_path,
        &mut on_path,
        &mut paths,
    );
    paths
}

fn enumerate_cell_paths_dfs(
    navmesh: &Navmesh,
    cell_index: usize,
    goal_cell: usize,
    current_path: &mut Vec<usize>,
    on_path: &mut [bool],
    paths: &mut Vec<Vec<usize>>,
) {
    if cell_index == goal_cell {
        if paths.len() >= MAX_SIMPLE_CELL_PATHS {
            panic!("simple cell path enumeration exceeded {MAX_SIMPLE_CELL_PATHS}");
        }
        paths.push(current_path.clone());
        return;
    }

    for neighbor in unique_neighbors(navmesh, cell_index) {
        if neighbor >= on_path.len() || on_path[neighbor] {
            continue;
        }
        on_path[neighbor] = true;
        current_path.push(neighbor);
        enumerate_cell_paths_dfs(navmesh, neighbor, goal_cell, current_path, on_path, paths);
        current_path.pop();
        on_path[neighbor] = false;
    }
}

fn portal_assignments_for_path(navmesh: &Navmesh, cell_path: &[usize]) -> Vec<Vec<NavmeshPortal>> {
    if cell_path.len() < 2 {
        return vec![Vec::new()];
    }

    let mut results = vec![Vec::new()];
    for window in cell_path.windows(2) {
        let left = window[0];
        let right = window[1];
        let matching = unique_portals_between(navmesh, left, right);

        if matching.is_empty() {
            return Vec::new();
        }

        let mut next = Vec::new();
        for existing in results {
            for portal in &matching {
                if next.len() >= MAX_PORTAL_ASSIGNMENTS {
                    panic!("portal assignment enumeration exceeded {MAX_PORTAL_ASSIGNMENTS}");
                }
                let mut extended = existing.clone();
                extended.push(*portal);
                next.push(extended);
            }
        }
        results = next;
    }
    results
}

fn unique_neighbors(navmesh: &Navmesh, cell_index: usize) -> Vec<usize> {
    let mut neighbors = BTreeSet::new();
    for portal in navmesh.portals() {
        let neighbor = if portal.left_cell == cell_index {
            Some(portal.right_cell)
        } else if portal.right_cell == cell_index {
            Some(portal.left_cell)
        } else {
            None
        };
        if let Some(neighbor) = neighbor {
            neighbors.insert(neighbor);
        }
    }
    neighbors.into_iter().collect()
}

fn unique_portals_between(navmesh: &Navmesh, left: usize, right: usize) -> Vec<NavmeshPortal> {
    let mut portals = BTreeMap::new();
    for &portal in navmesh.portals() {
        if !((portal.left_cell == left && portal.right_cell == right)
            || (portal.left_cell == right && portal.right_cell == left))
        {
            continue;
        }
        let key = canonical_portal_key(portal);
        if !portals.contains_key(&key) && portals.len() >= MAX_PORTAL_ASSIGNMENTS {
            panic!("portal alternative enumeration exceeded {MAX_PORTAL_ASSIGNMENTS}");
        }
        portals.entry(key).or_insert(portal);
    }
    portals.into_values().collect()
}

fn canonical_portal_key(portal: NavmeshPortal) -> (usize, usize, (u64, u64), (u64, u64)) {
    let cells = if portal.left_cell <= portal.right_cell {
        (portal.left_cell, portal.right_cell)
    } else {
        (portal.right_cell, portal.left_cell)
    };
    let start = (portal.start.x.to_bits(), portal.start.y.to_bits());
    let end = (portal.end.x.to_bits(), portal.end.y.to_bits());
    let endpoints = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    (cells.0, cells.1, endpoints.0, endpoints.1)
}

fn polyline_length(path: &[Point2]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}

fn polygon_edges(vertices: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    vertices
        .iter()
        .copied()
        .zip(vertices.iter().copied().cycle().skip(1))
        .take(vertices.len())
}

fn sort_and_dedup_parameters(parameters: &mut Vec<f64>) {
    parameters.sort_by(f64::total_cmp);
    parameters.dedup_by(|left, right| (*left - *right).abs() <= ABS_EPSILON);
}

fn interpolate_segment(start: Point2, end: Point2, parameter: f64) -> Point2 {
    Point2::new(
        start.x + ((end.x - start.x) * parameter),
        start.y + ((end.y - start.y) * parameter),
    )
}

fn segment_intersection_parameters(
    a_start: Point2,
    a_end: Point2,
    b_start: Point2,
    b_end: Point2,
) -> Vec<f64> {
    let mut parameters = Vec::new();
    if points_equal(a_start, a_end) || points_equal(b_start, b_end) {
        return parameters;
    }

    if point_on_segment(a_start, b_start, b_end) {
        parameters.push(0.0);
    }
    if point_on_segment(a_end, b_start, b_end) {
        parameters.push(1.0);
    }

    let a_dx = a_end.x - a_start.x;
    let a_dy = a_end.y - a_start.y;
    let b_dx = b_end.x - b_start.x;
    let b_dy = b_end.y - b_start.y;
    let denominator = cross(a_dx, a_dy, b_dx, b_dy);

    if denominator.abs() <= ABS_EPSILON {
        sort_and_dedup_parameters(&mut parameters);
        return parameters;
    }

    let offset_x = b_start.x - a_start.x;
    let offset_y = b_start.y - a_start.y;
    let t = cross(offset_x, offset_y, b_dx, b_dy) / denominator;
    let u = cross(offset_x, offset_y, a_dx, a_dy) / denominator;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        parameters.push(t);
    }

    sort_and_dedup_parameters(&mut parameters);
    parameters
}

fn point_on_segment(point: Point2, start: Point2, end: Point2) -> bool {
    orientation(start, end, point).abs() <= ABS_EPSILON
        && point.x >= start.x.min(end.x) - ABS_EPSILON
        && point.x <= start.x.max(end.x) + ABS_EPSILON
        && point.y >= start.y.min(end.y) - ABS_EPSILON
        && point.y <= start.y.max(end.y) + ABS_EPSILON
}

fn orientation(start: Point2, end: Point2, point: Point2) -> f64 {
    ((end.x - start.x) * (point.y - start.y)) - ((end.y - start.y) * (point.x - start.x))
}

fn cross(left_x: f64, left_y: f64, right_x: f64, right_y: f64) -> f64 {
    (left_x * right_y) - (left_y * right_x)
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= ABS_EPSILON && (left.y - right.y).abs() <= ABS_EPSILON
}

fn shares_any_cell(left: &[usize], right: &[usize]) -> bool {
    left.iter().any(|cell| right.contains(cell))
}

/// Reproducible convex-cell ladder for opt-in scale tests.
pub fn generate_convex_ladder(cell_count: usize, seed: u64) -> (Navmesh, NavmeshQuery) {
    assert!(cell_count >= 2, "ladder needs at least two cells");
    let width = 4.0;
    let height = 2.0;
    let mut cells = Vec::with_capacity(cell_count);
    for index in 0..cell_count {
        let x0 = index as f64 * width;
        cells.push(condor::NavmeshCell::new(
            format!("ladder-{index}"),
            vec![
                Point2::new(x0, 0.0),
                Point2::new(x0 + width, 0.0),
                Point2::new(x0 + width, height),
                Point2::new(x0, height),
            ],
        ));
    }

    let mut portals = Vec::with_capacity(cell_count.saturating_sub(1));
    for index in 0..cell_count.saturating_sub(1) {
        let x = (index as f64 + 1.0) * width;
        portals.push(NavmeshPortal {
            left_cell: index,
            right_cell: index + 1,
            start: Point2::new(x, 0.5),
            end: Point2::new(x, 1.5),
        });
    }

    let navmesh = Navmesh::new(cells, portals);
    navmesh
        .validate()
        .expect("generated ladder should validate");

    let start_x = 0.5 + (seed % 3) as f64 * 0.25;
    let goal_x = (cell_count as f64 - 0.5) * width - (seed % 5) as f64 * 0.1;
    let query = NavmeshQuery::new(Point2::new(start_x, 1.0), Point2::new(goal_x, 1.0));
    (navmesh, query)
}

/// Reproducible traffic trace queries over a small ladder mesh.
pub fn generate_traffic_trace(seed: u64, query_count: usize) -> (Navmesh, Vec<NavmeshQuery>) {
    let (navmesh, _) = generate_convex_ladder(8, seed);
    let mut queries = Vec::with_capacity(query_count);
    for index in 0..query_count {
        let mixed = seed.wrapping_add(index as u64 * 1_049);
        let start_x = 0.5 + (mixed % 7) as f64 * 0.35;
        let goal_x = 28.0 - (mixed % 11) as f64 * 0.4;
        queries.push(NavmeshQuery::new(
            Point2::new(start_x, 1.0),
            Point2::new(goal_x, 1.0),
        ));
    }
    (navmesh, queries)
}
