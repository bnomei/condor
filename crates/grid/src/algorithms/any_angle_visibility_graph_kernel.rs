//! Shared visibility-graph storage and deterministic Dijkstra for any-angle oracles.
//!
//! CSR adjacency ([`VisibilityGraphCsr`]), all-pairs build helpers, collinear elision,
//! and overlay-capable Dijkstra used by the one-shot corner oracle and
//! [`crate::PreparedAnyAngleGrid`]. Not a public consumer entrypoint.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::{
    Grid,
    any_angle::AnyAngleSearchRequest,
    any_angle::geometry::{
        VisibilityColumns, approximately_equal, segment_is_legal, vertex_segment_is_legal,
    },
};
use condor_core::{BudgetExhausted, BudgetWatch, Point2};

/// Compact CSR adjacency for a static visibility graph.
///
/// `offsets[i]..offsets[i+1]` indexes directed edges of node `i` into
/// `neighbors` / `weights` (Euclidean segment lengths).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct VisibilityGraphCsr {
    /// Prefix offsets into `neighbors`/`weights` (`len == node_count + 1`).
    pub offsets: Vec<u32>,
    /// Directed neighbor node indices.
    pub neighbors: Vec<u32>,
    /// Euclidean weight of each directed edge.
    pub weights: Vec<f64>,
}

impl VisibilityGraphCsr {
    /// Number of directed adjacency entries in CSR storage.
    #[must_use]
    pub fn directed_edge_count(&self) -> usize {
        self.neighbors.len()
    }

    /// Approximate retained heap bytes for offsets, neighbors, and weights.
    #[must_use]
    pub fn retained_bytes(&self) -> usize {
        self.offsets.len() * size_of::<u32>()
            + self.neighbors.len() * size_of::<u32>()
            + self.weights.len() * size_of::<f64>()
    }

    /// Directed neighbors of `node` as `(neighbor_index, edge_weight)` pairs.
    ///
    /// # Panics
    ///
    /// Panics if `node` is outside `0..node_count` for this CSR.
    pub fn neighbors_of(&self, node: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        let start = self.offsets[node] as usize;
        let end = self.offsets[node + 1] as usize;
        (start..end).map(move |index| (self.neighbors[index] as usize, self.weights[index]))
    }
}

/// Counters recorded while building a visibility graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct VisibilityGraphBuildStats {
    /// Pairwise LOS tests attempted (including rejected pairs).
    pub visibility_checks: usize,
    /// Undirected edges accepted after a legal segment check.
    pub accepted_undirected_edges: usize,
}

/// Counters recorded during one Dijkstra run on the visibility graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DijkstraSearchStats {
    /// Nodes marked settled (first pop with best cost).
    pub settled_nodes: usize,
    /// Successful distance decreases.
    pub relaxations: usize,
    /// Binary-heap pushes (including re-pushes after decrease).
    pub pushes: usize,
    /// Heap pops discarded as stale or dominated.
    pub stale_pops: usize,
    /// Peak open-set size during the run.
    pub frontier_peak: usize,
}

/// Without obstacle boundaries every vertex pair is visible. The outer sides
/// of blocked cells on the grid border also count as boundaries.
pub(crate) fn build_corner_adjacency(
    grid: &Grid,
    nodes: &[Point2],
    boundary_edges: usize,
    stats: &mut VisibilityGraphBuildStats,
) -> Vec<Vec<(usize, f64)>> {
    if boundary_edges != 0 {
        let Some(masks) = visibility_masks(grid, nodes.len(), stats) else {
            return build_visibility_adjacency(grid, nodes, vertex_segment_is_legal, stats);
        };
        return masks
            .chunks_exact(nodes.len().div_ceil(64))
            .enumerate()
            .map(|(i, row)| {
                let degree = row.iter().map(|word| word.count_ones() as usize).sum();
                let mut edges = Vec::with_capacity(degree);
                edges.extend(visible_row(nodes, i, row));
                edges
            })
            .collect();
    }

    // Each row is complete. Fill it sequentially rather than growing every
    // other row as we encounter the reverse edge of each pair.
    let mut adjacency = Vec::with_capacity(nodes.len());
    for i in 0..nodes.len() {
        let mut edges = Vec::with_capacity(nodes.len() - 1);
        edges.extend(complete_row(nodes, i));
        stats.visibility_checks += i;
        stats.accepted_undirected_edges += i;
        adjacency.push(edges);
    }
    adjacency
}

/// Stage only one bit per directed pair. The same rows feed exact-sized
/// adjacency lists or stream straight into CSR in ascending neighbor order.
fn visibility_masks(
    grid: &Grid,
    node_count: usize,
    stats: &mut VisibilityGraphBuildStats,
) -> Option<Vec<u64>> {
    let columns = VisibilityColumns::new(grid)?;
    let height = grid.height();
    let stride = height + 1;
    let words = node_count.div_ceil(64);
    let mut masks = vec![0; node_count * words];
    stats.visibility_checks += node_count * (node_count - 1) / 2;
    let mut connect = |a: usize, b: usize| {
        masks[a * words + b / 64] |= 1 << (b % 64);
        masks[b * words + a / 64] |= 1 << (a % 64);
        stats.accepted_undirected_edges += 1;
    };
    for left in 0..=grid.width() {
        let a = left * stride;
        for y in 0..stride {
            for other in y + 1..stride {
                connect(a + y, a + other);
            }
        }
        for right in left + 1..=grid.width() {
            let b = right * stride;
            for y in 0..stride {
                connect(a + y, b + y);
            }
            for dy in 1..=height {
                let (down, up) = columns.obstructions(left, right, dy);
                let starts = u64::MAX >> (64 - (stride - dy));
                for y in set_bits(starts & !down) {
                    connect(a + y, b + y + dy);
                }
                for y in set_bits(starts & !up) {
                    connect(a + y + dy, b + y);
                }
            }
        }
    }
    Some(masks)
}

fn set_bits(mut word: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        if word == 0 {
            return None;
        }
        let bit = word.trailing_zeros() as usize;
        word &= word - 1;
        Some(bit)
    })
}

fn visible_row<'a>(
    nodes: &'a [Point2],
    i: usize,
    row: &'a [u64],
) -> impl Iterator<Item = (usize, f64)> + 'a {
    let from = nodes[i];
    row.iter().enumerate().flat_map(move |(index, &word)| {
        set_bits(word).map(move |bit| {
            let j = index * 64 + bit;
            (j, from.distance_to(nodes[j]))
        })
    })
}

fn complete_row(nodes: &[Point2], i: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
    let from = nodes[i];
    nodes
        .iter()
        .enumerate()
        .filter(move |&(j, _)| i != j)
        .map(move |(j, &to)| (j, from.distance_to(to)))
}

/// Builds an adjacency list and counts visibility tests for the given node set.
pub(crate) fn build_visibility_adjacency(
    grid: &Grid,
    nodes: &[Point2],
    segment_legal: impl Fn(&Grid, Point2, Point2) -> bool,
    stats: &mut VisibilityGraphBuildStats,
) -> Vec<Vec<(usize, f64)>> {
    let node_count = nodes.len();
    let mut adjacency = vec![Vec::new(); node_count];
    for left in 0..node_count {
        for right in left + 1..node_count {
            stats.visibility_checks += 1;
            if !segment_legal(grid, nodes[left], nodes[right]) {
                continue;
            }
            let weight = nodes[left].distance_to(nodes[right]);
            adjacency[left].push((right, weight));
            adjacency[right].push((left, weight));
            stats.accepted_undirected_edges += 1;
        }
    }
    adjacency
}

/// Build a preflighted graph without materializing a second copy of a complete graph.
pub(crate) fn build_corner_csr(
    grid: &Grid,
    nodes: &[Point2],
    boundary_edges: usize,
    stats: &mut VisibilityGraphBuildStats,
) -> VisibilityGraphCsr {
    if boundary_edges == 0 {
        let edge_count = nodes.len() * (nodes.len() - 1);
        stats.visibility_checks += edge_count / 2;
        stats.accepted_undirected_edges += edge_count / 2;
        // Each row omits only itself. Fill the two contiguous runs in
        // each array without a self-edge check or a push per neighbor.
        let mut neighbors = Vec::with_capacity(edge_count);
        let mut weights = Vec::with_capacity(edge_count);
        for (i, &from) in nodes.iter().enumerate() {
            neighbors.extend(0..i as u32);
            neighbors.extend(i as u32 + 1..nodes.len() as u32);
            weights.extend(nodes[..i].iter().map(|&to| from.distance_to(to)));
            weights.extend(nodes[i + 1..].iter().map(|&to| from.distance_to(to)));
        }
        return VisibilityGraphCsr {
            offsets: (0..=nodes.len())
                .map(|i| (i * (nodes.len() - 1)) as u32)
                .collect(),
            neighbors,
            weights,
        };
    }

    if let Some(masks) = visibility_masks(grid, nodes.len(), stats) {
        let rows = masks
            .chunks_exact(nodes.len().div_ceil(64))
            .enumerate()
            .map(|(i, row)| visible_row(nodes, i, row));
        return pack_csr(rows, 2 * stats.accepted_undirected_edges);
    }
    let adjacency = build_visibility_adjacency(grid, nodes, vertex_segment_is_legal, stats);
    let edge_count = adjacency.iter().map(Vec::len).sum();
    pack_csr(adjacency.into_iter(), edge_count)
}

fn pack_csr(
    rows: impl ExactSizeIterator<Item = impl IntoIterator<Item = (usize, f64)>>,
    edge_count: usize,
) -> VisibilityGraphCsr {
    let mut offsets = Vec::with_capacity(rows.len() + 1);
    let mut neighbors = Vec::with_capacity(edge_count);
    let mut weights = Vec::with_capacity(edge_count);
    offsets.push(0);

    for edges in rows {
        for (neighbor, weight) in edges {
            neighbors.push(neighbor as u32);
            weights.push(weight);
        }
        offsets.push(neighbors.len() as u32);
    }

    VisibilityGraphCsr {
        offsets,
        neighbors,
        weights,
    }
}

/// Runs Dijkstra on a prepared CSR plus sparse per-node overlay edges.
///
/// Overlay edges supplement CSR adjacency for prepared nodes and provide the
/// sole adjacency for query-local nodes appended beyond `prepared_count`.
pub(crate) fn run_dijkstra_csr_with_overlay(
    csr: &VisibilityGraphCsr,
    prepared_count: usize,
    overlay_edges: &[Vec<(usize, f64)>],
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
) -> Result<Option<Vec<Option<usize>>>, BudgetExhausted> {
    let node_count = overlay_edges.len();
    debug_assert!(prepared_count <= node_count);

    let mut dist = vec![f64::INFINITY; node_count];
    let mut predecessors = vec![None; node_count];
    let mut settled = vec![false; node_count];
    dist[start_index] = 0.0;

    let mut frontier = BinaryHeap::new();
    frontier.push(QueueEntry {
        node: start_index,
        cost: 0.0,
    });
    stats.pushes += 1;
    stats.frontier_peak = stats.frontier_peak.max(frontier.len());

    while let Some(current) = frontier.pop() {
        if settled[current.node] {
            stats.stale_pops += 1;
            continue;
        }
        if current.cost > dist[current.node] + 1e-15 {
            stats.stale_pops += 1;
            continue;
        }

        settled[current.node] = true;
        stats.settled_nodes += 1;
        if current.node == goal_index {
            return Ok(Some(predecessors));
        }

        watch.check(stats.settled_nodes)?;

        relax_neighbors(
            current.node,
            csr,
            prepared_count,
            overlay_edges,
            &mut dist,
            &mut predecessors,
            &mut settled,
            &mut frontier,
            stats,
        );
    }

    Ok(None)
}

/// Runs Dijkstra on a dense adjacency list (one-shot oracle path).
///
/// Returns predecessor indices when the goal settles, `Ok(None)` when no path
/// exists, or [`BudgetExhausted`] when `watch` stops expansion. Costs are
/// Euclidean edge weights; ties prefer the lower predecessor index.
pub(crate) fn run_dijkstra(
    adjacency: &[Vec<(usize, f64)>],
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
) -> Result<Option<Vec<Option<usize>>>, BudgetExhausted> {
    let node_count = adjacency.len();
    let mut dist = vec![f64::INFINITY; node_count];
    let mut predecessors = vec![None; node_count];
    let mut settled = vec![false; node_count];
    dist[start_index] = 0.0;

    let mut frontier = BinaryHeap::new();
    frontier.push(QueueEntry {
        node: start_index,
        cost: 0.0,
    });
    stats.pushes += 1;
    stats.frontier_peak = stats.frontier_peak.max(frontier.len());

    while let Some(current) = frontier.pop() {
        if settled[current.node] {
            stats.stale_pops += 1;
            continue;
        }
        if current.cost > dist[current.node] + 1e-15 {
            stats.stale_pops += 1;
            continue;
        }

        settled[current.node] = true;
        stats.settled_nodes += 1;
        if current.node == goal_index {
            return Ok(Some(predecessors));
        }

        watch.check(stats.settled_nodes)?;

        for &(neighbor, weight) in &adjacency[current.node] {
            relax_edge(
                current.node,
                neighbor,
                weight,
                &mut dist,
                &mut predecessors,
                &settled,
                &mut frontier,
                stats,
            );
        }
    }

    Ok(None)
}

#[allow(clippy::too_many_arguments)]
fn relax_neighbors(
    node: usize,
    csr: &VisibilityGraphCsr,
    prepared_count: usize,
    overlay_edges: &[Vec<(usize, f64)>],
    dist: &mut [f64],
    predecessors: &mut [Option<usize>],
    settled: &mut [bool],
    frontier: &mut BinaryHeap<QueueEntry>,
    stats: &mut DijkstraSearchStats,
) {
    if node < prepared_count {
        for (neighbor, weight) in csr.neighbors_of(node) {
            relax_edge(
                node,
                neighbor,
                weight,
                dist,
                predecessors,
                settled,
                frontier,
                stats,
            );
        }
    }

    for &(neighbor, weight) in &overlay_edges[node] {
        relax_edge(
            node,
            neighbor,
            weight,
            dist,
            predecessors,
            settled,
            frontier,
            stats,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn relax_edge(
    node: usize,
    neighbor: usize,
    weight: f64,
    dist: &mut [f64],
    predecessors: &mut [Option<usize>],
    settled: &[bool],
    frontier: &mut BinaryHeap<QueueEntry>,
    stats: &mut DijkstraSearchStats,
) {
    if settled[neighbor] {
        return;
    }
    let candidate = dist[node] + weight;
    let better = candidate < dist[neighbor]
        || (approximately_equal(candidate, dist[neighbor])
            && better_predecessor(node, predecessors[neighbor]));
    if better {
        dist[neighbor] = candidate;
        predecessors[neighbor] = Some(node);
        stats.relaxations += 1;
        frontier.push(QueueEntry {
            node: neighbor,
            cost: candidate,
        });
        stats.pushes += 1;
        stats.frontier_peak = stats.frontier_peak.max(frontier.len());
    }
}

/// Walks `predecessors` from `goal_index` back to the start and returns the vertex path.
pub(crate) fn reconstruct_path(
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

/// Drops intermediate collinear vertices when every simplified segment stays legal.
///
/// Applies only when the simplified polyline still passes `segment_legal` on each
/// consecutive pair; otherwise the original points are retained.
pub(crate) fn elide_collinear_with_predicate(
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

/// Collinear elision under the authority [`segment_is_legal`] predicate.
pub(crate) fn elide_collinear_points(grid: &Grid, points: &mut Vec<Point2>) {
    elide_collinear_with_predicate(grid, points, segment_is_legal);
}

/// Approximate equality of two continuous vertices (shared any-angle tolerance).
#[must_use]
pub(crate) fn points_equal(left: Point2, right: Point2) -> bool {
    approximately_equal(left.x, right.x) && approximately_equal(left.y, right.y)
}

/// Index of `point` in `nodes` under [`points_equal`], if present.
pub(crate) fn node_index(nodes: &[Point2], point: Point2) -> Option<usize> {
    nodes.iter().position(|node| points_equal(*node, point))
}

/// Whether a built any-angle path still starts and ends at the request endpoints.
pub(crate) fn path_endpoints_match_request(
    path: &crate::any_angle::AnyAnglePath,
    request: AnyAngleSearchRequest,
) -> bool {
    path.points().first() == Some(&request.start) && path.points().last() == Some(&request.goal)
}

/// Inserts a bidirectional edge once; no-ops when `left == right` or the edge exists.
pub(crate) fn add_undirected_edge(
    adjacency: &mut [Vec<(usize, f64)>],
    left: usize,
    right: usize,
    weight: f64,
) {
    if left == right {
        return;
    }
    if !adjacency[left]
        .iter()
        .any(|(neighbor, _)| *neighbor == right)
    {
        adjacency[left].push((right, weight));
    }
    if !adjacency[right]
        .iter()
        .any(|(neighbor, _)| *neighbor == left)
    {
        adjacency[right].push((left, weight));
    }
}

fn are_collinear(a: Point2, b: Point2, c: Point2) -> bool {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let bcx = c.x - b.x;
    let bcy = c.y - b.y;
    (abx * bcy - aby * bcx).abs() <= 1e-12
}

fn better_predecessor(candidate: usize, current: Option<usize>) -> bool {
    match current {
        None => true,
        Some(existing) => candidate < existing,
    }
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
