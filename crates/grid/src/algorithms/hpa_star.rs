//! HPA* for repeated four-way searches on a static unit-cost grid.
//!
//! Keeping every walkable cluster crossing and exact distances within each
//! cluster preserves shortest hop counts. Queries run Dijkstra on the entrance
//! graph and refine only the chosen hops into individual grid steps.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::num::NonZeroUsize;

use super::{
    UNSEEN,
    bfs::check_first_expansion,
    dijkstra::first_budget_check,
    jps_cardinal::{Direction, manhattan_distance},
};
use crate::{
    Cell, Grid, Path, Point,
    hierarchical::{HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid},
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Partitions a grid into square clusters, clipping the last row and column to fit.
///
/// [`HierarchicalGridBuilder`] and [`PreprocessedGridBuilder`] build the same
/// snapshot. Both reject any walkable cell whose traversal cost is not one.
/// The default cluster side length is 10 cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HPAStarBuilder {
    cluster_size: usize,
}

impl HPAStarBuilder {
    /// Builds with the given cluster side length in cells (`cluster_size >= 1`).
    ///
    /// # Errors
    ///
    /// Returns [`HierarchicalGridBuildError::InvalidClusterSize`] when `cluster_size == 0`.
    pub fn new(cluster_size: usize) -> Result<Self, HierarchicalGridBuildError> {
        if cluster_size == 0 {
            return Err(HierarchicalGridBuildError::InvalidClusterSize);
        }
        Ok(Self { cluster_size })
    }
}

impl Default for HPAStarBuilder {
    fn default() -> Self {
        Self { cluster_size: 10 }
    }
}

impl HierarchicalGridBuilder for HPAStarBuilder {
    type Map = PreparedHPAStar;

    fn name(&self) -> &'static str {
        "hpa-star"
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, HierarchicalGridBuildError> {
        ensure_uniform_traversal_costs(grid)?;

        let mut abstract_graph = AbstractGraph::new();
        let width = grid.width();
        let height = grid.height();
        let mut ids = Vec::new();
        let mut add_crossing = |a, b| {
            if !grid.is_walkable(a) || !grid.is_walkable(b) {
                return;
            }
            if ids.is_empty() {
                ids.resize(grid.cell_count(), UNSEEN);
            }
            let [from, to] = [a, b].map(|p| {
                // Column-major traversal below preserves Point's (x, y) tie order.
                let id = &mut ids[p.x * height + p.y];
                if *id == UNSEEN {
                    *id = abstract_graph.add_node(p);
                }
                *id
            });
            for (source, target) in [(from, to), (to, from)] {
                let slot = abstract_graph.crossings[source]
                    .iter_mut()
                    .find(|id| **id == UNSEEN)
                    .expect("at most four cardinal crossings");
                *slot = target;
            }
        };

        // Keep every walkable crossing. Sampling long openings loses shortest
        // paths through warehouse aisles and across open fields.
        for y in (0..height).step_by(self.cluster_size) {
            for x in (0..width).step_by(self.cluster_size) {
                let right = (x + self.cluster_size).min(width);
                let bottom = (y + self.cluster_size).min(height);
                if right < width {
                    for row in y..bottom {
                        let a = Point::new(right - 1, row);
                        let b = Point::new(right, row);
                        add_crossing(a, b);
                    }
                }
                if bottom < height {
                    for col in x..right {
                        let a = Point::new(col, bottom - 1);
                        let b = Point::new(col, bottom);
                        add_crossing(a, b);
                    }
                }
            }
        }

        let rows = height.div_ceil(self.cluster_size);
        let mut cluster_offsets = Vec::new();
        if !ids.is_empty() {
            cluster_offsets.reserve_exact(width.div_ceil(self.cluster_size) * rows + 1);
            abstract_graph
                .entrances
                .reserve_exact(abstract_graph.points.len());
            for x in (0..width).step_by(self.cluster_size) {
                for y in (0..height).step_by(self.cluster_size) {
                    cluster_offsets.push(abstract_graph.entrances.len());
                    let bottom = (y + self.cluster_size).min(height);
                    for col in x..(x + self.cluster_size).min(width) {
                        let range = col * height + y..col * height + bottom;
                        abstract_graph
                            .entrances
                            .extend(ids[range].iter().copied().filter(|&id| id != UNSEEN));
                    }
                }
            }
            cluster_offsets.push(abstract_graph.entrances.len());
        }
        drop(ids);
        let mut scratch = ClusterSearch::default();
        let mut reachable = Vec::new();
        let mut full_perimeter = None;
        let mut open_clusters = Vec::new();
        let mut cost_count = 0;
        for (cluster, bounds) in cluster_offsets.windows(2).enumerate() {
            let entrances = &abstract_graph.entrances[bounds[0]..bounds[1]];
            if entrances.len() < 2 {
                continue;
            }
            let x = (cluster / rows) * self.cluster_size;
            let y = (cluster % rows) * self.cluster_size;
            let open = (y..(y + self.cluster_size).min(height)).all(|row| {
                (x..(x + self.cluster_size).min(width))
                    .all(|col| grid.is_walkable(Point::new(col, row)))
            });
            if open {
                // A full square perimeter always has the same (x, y) order.
                // Its Manhattan costs are independent of the cluster origin.
                let count = entrances.len();
                let mut row = cost_count;
                if count == 4 * (self.cluster_size - 1) {
                    row = *full_perimeter.get_or_insert(row);
                }
                if row == cost_count {
                    open_clusters.push(entrances);
                    cost_count += count * count;
                }
                for &id in entrances {
                    abstract_graph.edges[id] = LocalEdges::Open {
                        first: bounds[0],
                        costs: row..row + count,
                    };
                    row += count;
                }
                continue;
            }
            for (i, &from) in entrances.iter().enumerate() {
                let points = &abstract_graph.points;
                let mut edges = std::mem::take(abstract_graph.edges[from].stored_mut());
                let earlier = edges.len();
                // The first member already found this whole component. Its
                // list omits itself, so skip the prefix through `from`.
                let mut later = &entrances[i + 1..];
                if let Some(first) = edges.first()
                    && let LocalEdges::Stored(group) = &abstract_graph.edges[first.to]
                    && group.len() < entrances.len() - 1
                {
                    reachable.clear();
                    reachable.extend(group[earlier..].iter().map(|edge| edge.to));
                    later = &reachable;
                }
                scratch.connect_cluster(
                    grid,
                    self.cluster_size,
                    false,
                    points[from],
                    later.iter().map(|&id| (id, points[id])),
                    |edge| edges.push(edge),
                );
                // Reachable entrances form a clique. Its first completed list
                // gives the exact degree even when walls split the cluster.
                for edge in &edges[earlier..] {
                    let reverse = abstract_graph.edges[edge.to].stored_mut();
                    if reverse.is_empty() {
                        reverse.reserve_exact(edges.len());
                    }
                    reverse.push(AbstractEdge { to: from, ..*edge });
                }
                abstract_graph.edges[from] = LocalEdges::Stored(edges);
            }
        }
        abstract_graph.open_costs.reserve_exact(cost_count);
        for entrances in open_clusters {
            for &id in entrances {
                let a = abstract_graph.points[id];
                abstract_graph.open_costs.extend(
                    entrances
                        .iter()
                        .map(|&to| manhattan_distance(a, abstract_graph.points[to])),
                );
            }
        }
        abstract_graph.steps = scratch.steps;

        Ok(PreparedHPAStar {
            grid: grid.clone(),
            cluster_size: self.cluster_size,
            abstract_graph,
            cluster_offsets,
            metadata: metadata_for_grid(
                grid,
                <Self as HierarchicalGridBuilder>::name(self),
                <Self as HierarchicalGridBuilder>::name(self),
            ),
        })
    }
}

impl PreprocessedGridBuilder for HPAStarBuilder {
    type Map = PreparedHPAStar;

    fn name(&self) -> &'static str {
        <Self as HierarchicalGridBuilder>::name(self)
    }

    fn preprocess(&self, grid: &Grid) -> Result<Self::Map, PreprocessedGridBuildError> {
        <Self as HierarchicalGridBuilder>::preprocess(self, grid)
            .map_err(PreprocessedGridBuildError::from)
    }
}

fn ensure_uniform_traversal_costs(grid: &Grid) -> Result<(), HierarchicalGridBuildError> {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if let Some(cost) = grid.traversal_cost(point)
                && cost != 1
            {
                return Err(HierarchicalGridBuildError::NonUniformCost { point, cost });
            }
        }
    }

    Ok(())
}

/// Immutable HPA* entrance graph and its grid snapshot.
///
/// Endpoints on entrances reuse their node IDs. Other endpoints and their local
/// connections exist only for the query. Rebuild after editing the source grid.
///
/// For distinct endpoints, `visited_nodes` counts abstract nodes first reached
/// from the start, excluding the start itself. Expansion limits apply to
/// non-goal abstract expansions, not local BFS work or refined grid steps.
pub struct PreparedHPAStar {
    grid: Grid,
    cluster_size: usize,
    abstract_graph: AbstractGraph,
    /// Column-major cluster boundaries in the sorted entrance lists.
    cluster_offsets: Vec<usize>,
    metadata: PreprocessedGridMetadata,
}

impl PreparedHierarchicalGrid for PreparedHPAStar {
    fn name(&self) -> &'static str {
        "hpa-star"
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(&self.grid, request)?;
        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        check_first_expansion(request.budget)?;
        let graph = &self.abstract_graph;
        let n = graph.points.len();
        let rows = self.grid.height().div_ceil(self.cluster_size);
        let clusters = [request.start, request.goal]
            .map(|p| p.x / self.cluster_size * rows + p.y / self.cluster_size);
        let entrances = clusters.map(|c| {
            if n == 0 {
                &[][..]
            } else {
                &graph.entrances[self.cluster_offsets[c]..self.cluster_offsets[c + 1]]
            }
        });
        // Preprocessing marks every entrance of an open cluster together.
        let open = entrances.map(|ids| {
            ids.first()
                .is_some_and(|&id| matches!(graph.edges[id], LocalEdges::Open { .. }))
        });
        let mut scratch = ClusterSearch::default();
        // No edge back to the start can improve its zero cost, and
        // the search stops before expanding the goal. Keep only two lists.
        let mut attach = |point, i: usize| {
            let mut endpoint = n + i;
            let mut edges = Vec::with_capacity(entrances[i].len());
            scratch.connect_cluster(
                &self.grid,
                self.cluster_size,
                open[i],
                point,
                entrances[i].iter().map(|&id| {
                    let p = graph.points[id];
                    if p == point {
                        endpoint = id;
                    }
                    (id, p)
                }),
                |edge| edges.push(edge),
            );
            (endpoint, edges)
        };
        let (start, mut outgoing) = attach(request.start, 0);
        let (goal, incoming) = attach(request.goal, 1);
        // An endpoint on an entrance already appears in the other list.
        if clusters[0] == clusters[1] && start == n && goal == n + 1 {
            scratch.connect_cluster(
                &self.grid,
                self.cluster_size,
                open[0],
                request.start,
                std::iter::once((goal, request.goal)),
                |edge| outgoing.push(edge),
            );
        }

        abstract_search(
            graph,
            request,
            start,
            goal,
            &outgoing,
            &incoming,
            &scratch.steps,
        )
    }
}

impl PreparedGridSearch for PreparedHPAStar {
    fn name(&self) -> &'static str {
        <Self as PreparedHierarchicalGrid>::name(self)
    }

    fn grid(&self) -> &Grid {
        &self.grid
    }

    fn metadata(&self) -> &PreprocessedGridMetadata {
        &self.metadata
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        <Self as PreparedHierarchicalGrid>::search(self, request)
    }
}

struct AbstractGraph {
    points: Vec<Point>,
    entrances: Vec<usize>,
    edges: Vec<LocalEdges>,
    open_costs: Vec<usize>,
    // Unit-cost neighbors in insertion order, padded with UNSEEN.
    crossings: Vec<[usize; 4]>,
    steps: Vec<Direction>,
}

enum LocalEdges {
    // All rows share the same ordered destinations, including a zero-cost diagonal.
    Open {
        first: usize,
        costs: std::ops::Range<usize>,
    },
    Stored(Vec<AbstractEdge>),
}

impl LocalEdges {
    fn stored_mut(&mut self) -> &mut Vec<AbstractEdge> {
        let Self::Stored(edges) = self else {
            unreachable!("open clusters store only costs");
        };
        edges
    }
}

struct AbstractEdge {
    to: usize,
    cost: usize,
    // Exclusive end of a BFS path. Omit steps for a clear horizontal-first bend.
    path_end: Option<NonZeroUsize>,
}

impl AbstractEdge {
    fn clear(to: usize, cost: usize) -> Self {
        Self {
            to,
            cost,
            path_end: None,
        }
    }

    fn stored_path<'a>(&self, steps: &'a [Direction]) -> Option<&'a [Direction]> {
        let end = self.path_end?.get();
        Some(&steps[end - self.cost..end])
    }
}

/// Reuses frontier and parent buffers across local searches. Unlike those
/// buffers, `steps` is append-only: existing edges still index its earlier
/// paths. Preprocessing and each query own separate step storage.
#[derive(Default)]
struct ClusterSearch {
    frontier: VecDeque<usize>,
    parents: Vec<usize>,
    steps: Vec<Direction>,
}

impl AbstractGraph {
    fn new() -> Self {
        Self {
            points: Vec::new(),
            entrances: Vec::new(),
            edges: Vec::new(),
            open_costs: Vec::new(),
            crossings: Vec::new(),
            steps: Vec::new(),
        }
    }

    fn add_node(&mut self, point: Point) -> usize {
        self.points.push(point);
        self.edges.push(LocalEdges::Stored(Vec::new()));
        self.crossings.push([UNSEEN; 4]);
        self.edges.len() - 1
    }
}

impl ClusterSearch {
    fn connect_cluster(
        &mut self,
        grid: &Grid,
        cluster_size: usize,
        open: bool,
        start: Point,
        goals: impl ExactSizeIterator<Item = (usize, Point)>,
        mut connect: impl FnMut(AbstractEdge),
    ) {
        if goals.len() == 0 {
            return;
        }
        if open {
            for (to, goal) in goals {
                if start != goal {
                    connect(AbstractEdge::clear(to, manhattan_distance(start, goal)));
                }
            }
            return;
        }
        let single = goals.len() == 1;
        let x = start.x - start.x % cluster_size;
        let y = start.y - start.y % cluster_size;
        let width = cluster_size.min(grid.width() - x);
        let height = cluster_size.min(grid.height() - y);
        let stride = width + 2;
        let local = |p: Point| (p.y - y + 1) * stride + (p.x - x + 1);
        let ClusterSearch {
            frontier,
            parents,
            steps,
        } = self;
        parents.clear();

        // All horizontal-first paths share their first row. Check each open
        // cell on it once, extending only as far as the destinations require.
        let mut left = start.x;
        let mut right = start.x;
        // Insert in entrance order to retain the abstract heap's tie breaks.
        for (to, goal) in goals {
            if start == goal {
                continue;
            }
            // Both horizontal directions precede vertical moves in BFS.
            while left > goal.x && grid.is_walkable(Point::new(left - 1, start.y)) {
                left -= 1;
            }
            while right < goal.x && grid.is_walkable(Point::new(right + 1, start.y)) {
                right += 1;
            }
            if (left..=right).contains(&goal.x)
                && (start.y.min(goal.y) + 1..start.y.max(goal.y))
                    .all(|y| grid.is_walkable(Point::new(goal.x, y)))
            {
                connect(AbstractEdge::clear(to, manhattan_distance(start, goal)));
                continue;
            }
            // Build the shared tree only when a destination needs it.
            if parents.is_empty() {
                // A blocked border keeps every neighbor in the scratch array.
                // Zero is outside the interior and terminates the parent's chain.
                parents.resize(stride * (height + 2), 0);
                for row in y..y + height {
                    let first = local(Point::new(x, row));
                    for (parent, &cell) in parents[first..first + width]
                        .iter_mut()
                        .zip(&grid.row(row)[x..x + width])
                    {
                        if cell == Cell::Open {
                            *parent = UNSEEN;
                        }
                    }
                }
                frontier.clear();
                frontier.push_back(local(start));
                parents[local(start)] = 0;
                while let Some(curr) = frontier.pop_front() {
                    if single && curr == local(goal) {
                        break;
                    }
                    for next in [curr - 1, curr + 1, curr - stride, curr + stride] {
                        if parents[next] == UNSEEN {
                            parents[next] = curr;
                            frontier.push_back(next);
                        }
                    }
                }
            }
            let mut current = local(goal);
            if parents[current] == UNSEEN {
                continue;
            }
            let offset = steps.len();
            while parents[current] != 0 {
                let parent = parents[current];
                steps.push(match (parent.abs_diff(current) == 1, parent < current) {
                    (true, true) => Direction::Left,
                    (true, false) => Direction::Right,
                    (false, true) => Direction::Up,
                    (false, false) => Direction::Down,
                });
                current = parent;
            }
            let end = steps.len();
            connect(AbstractEdge {
                to,
                cost: end - offset,
                path_end: NonZeroUsize::new(end),
            });
        }
    }
}

fn abstract_search(
    graph: &AbstractGraph,
    request: SearchRequest,
    start: usize,
    goal: usize,
    outgoing: &[AbstractEdge],
    incoming: &[AbstractEdge],
    temp_steps: &[Direction],
) -> SearchResult {
    let n = graph.edges.len();
    let mut to_goal = vec![None; n + 2];
    for edge in incoming {
        to_goal[edge.to] = Some(edge);
    }

    let watch = crate::search::BudgetWatch::start(request.budget);
    let check_at = first_budget_check(request.budget);
    let mut distances = vec![UNSEEN; n + 2];
    let mut parents = vec![UNSEEN; n + 2];
    let mut frontier = BinaryHeap::with_capacity(outgoing.len().max(1));
    frontier.push(AbstractHeapEntry {
        index: start,
        cost: 0,
    });
    let mut expansions = 0usize;
    let mut visited_nodes = 0;
    distances[start] = 0;

    while let Some(entry) = frontier.pop() {
        if entry.index == goal {
            break;
        }
        if entry.cost > distances[entry.index] {
            continue;
        }

        expansions += 1;
        if expansions >= check_at {
            watch
                .check(expansions)
                .map_err(crate::search::budget_error)?;
        }
        let parent = parents[entry.index];
        let mut relax = |to: usize, cost: usize| {
            let next = entry.cost + cost;
            if next < distances[to] {
                visited_nodes += usize::from(distances[to] == UNSEEN);
                distances[to] = next;
                parents[to] = entry.index;
                frontier.push(AbstractHeapEntry {
                    index: to,
                    cost: next,
                });
            }
        };
        if let Some(crossings) = graph.crossings.get(entry.index) {
            let mut include_local = parent == UNSEEN;
            for &to in crossings {
                if to == UNSEEN {
                    break;
                }
                include_local |= to == parent;
                relax(to, 1);
            }
            // A parent inside this cluster already relaxed every reachable
            // entrance at exact distance. Only a crossing can improve a cost.
            if include_local {
                match &graph.edges[entry.index] {
                    LocalEdges::Open { first, costs } => {
                        let costs = &graph.open_costs[costs.clone()];
                        for (&to, &cost) in graph.entrances[*first..].iter().zip(costs) {
                            relax(to, cost);
                        }
                    }
                    LocalEdges::Stored(edges) => {
                        for edge in edges {
                            relax(edge.to, edge.cost);
                        }
                    }
                }
            }
        }
        if entry.index == start {
            for edge in outgoing {
                relax(edge.to, edge.cost);
            }
        }
        if let Some(edge) = to_goal[entry.index] {
            relax(goal, edge.cost);
        }
    }

    if distances[goal] == UNSEEN {
        return crate::search::not_found(visited_nodes);
    }
    let connection = |from: usize, to, a: Point, b: Point| {
        // Prefer the start's connection on a direct hop. Local paths are
        // oriented from the endpoint, so choosing the goal's connection
        // instead can change the bend even when both costs are equal.
        if from == start
            && let Some(edge) = outgoing.iter().find(|e| e.to == to)
        {
            return (edge.stored_path(temp_steps), a);
        }
        if to == goal
            && let Some(edge) = to_goal[from]
        {
            return (edge.stored_path(temp_steps), b);
        }
        // Permanent edges run from the lesser entrance in (x, y) order.
        let LocalEdges::Stored(edges) = &graph.edges[from] else {
            return (None, a.max(b));
        };
        let edge = edges
            .iter()
            .find(|e| e.to == to)
            .expect("parent is connected");
        (edge.stored_path(&graph.steps), a.max(b))
    };
    let mut steps = Vec::with_capacity(distances[goal] + 1);
    steps.push(request.goal);
    let mut curr = goal;
    while curr != start {
        let prev = parents[curr];
        let b = if prev == start {
            request.start
        } else {
            graph.points[prev]
        };
        if distances[curr] - distances[prev] == 1 {
            // A crossing has only one possible witness, regardless of the graph.
            steps.push(b);
            curr = prev;
            continue;
        }
        let a = *steps.last().expect("refinement starts at the goal");
        let (path, destination) = connection(prev, curr, a, b);
        if let Some(path) = path {
            // Each stored path walks back from the local BFS destination.
            let first = steps.len() - 1;
            let mut point = destination;
            steps[first] = point;
            for direction in path {
                match direction {
                    Direction::Left => point.x -= 1,
                    Direction::Right => point.x += 1,
                    Direction::Up => point.y -= 1,
                    Direction::Down => point.y += 1,
                }
                steps.push(point);
            }
            if destination == b {
                steps[first..].reverse();
            }
        } else {
            let x = destination.x;
            let horizontal = |steps: &mut Vec<Point>, y| {
                if a.x < b.x {
                    steps.extend((a.x + 1..=b.x).map(|x| Point::new(x, y)));
                } else {
                    steps.extend((b.x..a.x).rev().map(|x| Point::new(x, y)));
                }
            };
            if a.x != x {
                horizontal(&mut steps, a.y);
            }
            if a.y < b.y {
                steps.extend((a.y + 1..=b.y).map(|y| Point::new(x, y)));
            } else {
                steps.extend((b.y..a.y).rev().map(|y| Point::new(x, y)));
            }
            if b.x != x {
                horizontal(&mut steps, b.y);
            }
        }
        curr = prev;
    }
    steps.reverse();
    crate::search::found(
        Path::from_steps(steps).expect("non-empty path"),
        visited_nodes,
    )
}

#[derive(PartialEq, Eq)]
struct AbstractHeapEntry {
    index: usize,
    cost: usize,
}

impl Ord for AbstractHeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for AbstractHeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AStar, Cell, Pathfinder, PreparedGridSearch, PreprocessedGridBuilder};

    #[test]
    fn open_clusters_with_missing_entrances_keep_their_own_distances() {
        let mut grid = Grid::new(14, 10).unwrap();
        // Two open clusters lose opposite entrances. The row below has
        // complete perimeters, followed by a clipped cluster at the edge.
        for x in [2, 12] {
            grid.set_cell(Point::new(x, 4), Cell::Blocked).unwrap();
        }
        let map =
            PreprocessedGridBuilder::preprocess(&HPAStarBuilder::new(3).unwrap(), &grid).unwrap();
        for (y, cost) in [(4, 15), (7, 13)] {
            let request = SearchRequest::new(Point::new(0, y), Point::new(13, y));
            let result = PreparedGridSearch::search(&map, request).unwrap();
            assert_eq!(result.cost(), Some(cost));
            assert!(grid.path_is_walkable(result.path().unwrap().steps()));
        }
    }

    #[test]
    fn direct_hop_uses_the_first_endpoint_connection() {
        let grid = Grid::new(4, 4).unwrap();
        let prepared =
            PreprocessedGridBuilder::preprocess(&HPAStarBuilder::new(3).unwrap(), &grid).unwrap();
        let start = Point::new(2, 0);
        let search =
            |goal| PreparedGridSearch::search(&prepared, SearchRequest::new(start, goal)).unwrap();
        // Both endpoints are entrances. The start's leftward connection wins
        // over the permanent path and the reverse connection via (2, 2).
        assert_eq!(
            search(Point::new(0, 2)).path().unwrap().steps(),
            [(2, 0), (1, 0), (0, 0), (0, 1), (0, 2)].map(Point::from)
        );
        // Only the start is an entrance, so the goal supplies the connection.
        assert_eq!(
            search(Point::new(0, 1)).path().unwrap().steps(),
            [(2, 0), (2, 1), (1, 1), (0, 1)].map(Point::from)
        );
    }

    #[test]
    fn first_expansion_limit_applies_after_validation_and_trivial_paths() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows(["..#"]).unwrap();
        let map = PreprocessedGridBuilder::preprocess(&HPAStarBuilder::default(), &grid).unwrap();
        let search = |goal| {
            let request = SearchRequest::new(Point::new(0, 0), Point::new(goal, 0))
                .with_budget(SearchBudget::max_expansions(1));
            PreparedGridSearch::search(&map, request)
        };
        assert_eq!(search(0).unwrap().cost(), Some(0));
        assert!(matches!(
            search(2),
            Err(GridSearchError::InvalidGoal { .. })
        ));
        assert_eq!(
            search(1).unwrap_err(),
            GridSearchError::BudgetExhausted(BudgetExhausted::Expansions {
                limit: 1,
                expansions: 1,
            })
        );
    }

    #[test]
    fn endpoints_on_entrances_share_visits_and_refine_in_both_directions() {
        use crate::{BudgetExhausted, GridSearchError, SearchBudget};

        let grid = Grid::try_from_rows(["..#....", "..#...#", "......#"]).unwrap();
        let prepared =
            PreprocessedGridBuilder::preprocess(&HPAStarBuilder::new(3).unwrap(), &grid).unwrap();
        // The open middle cluster breaks shortest-path ties horizontally first.
        let mut steps = [(2, 2), (3, 2), (4, 2), (5, 2), (5, 1), (5, 0), (6, 0)].map(Point::from);
        for _ in 0..2 {
            let request = SearchRequest::new(steps[0], steps[6]);
            let search = |limit| {
                PreparedGridSearch::search(
                    &prepared,
                    request.with_budget(SearchBudget::max_expansions(limit)),
                )
            };
            assert_eq!(
                search(3),
                Err(GridSearchError::BudgetExhausted(
                    BudgetExhausted::Expansions {
                        limit: 3,
                        expansions: 3
                    },
                ))
            );
            let result = search(4).unwrap();
            assert_eq!(result.stats().visited_nodes, 3);
            assert_eq!(result.path().unwrap().steps(), steps);
            steps.reverse();
        }
    }

    #[test]
    fn neutral_adapter_preprocesses_through_the_preprocessed_contract() {
        let mut grid = Grid::new(6, 4).expect("grid dimensions are valid");
        grid.set_cell(Point::new(1, 1), Cell::Blocked)
            .expect("point is in bounds");
        grid.set_cell(Point::new(4, 2), Cell::Blocked)
            .expect("point is in bounds");

        let builder = HPAStarBuilder::new(3).expect("cluster size is positive");
        let prepared = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid)
            .expect("HPA* should preprocess through neutral contract");

        assert_eq!(
            <HPAStarBuilder as PreprocessedGridBuilder>::name(&builder),
            "hpa-star"
        );
        assert_eq!(PreparedGridSearch::name(&prepared), "hpa-star");
        let metadata = *prepared.metadata();
        assert_eq!(metadata.builder_name, "hpa-star");
        assert_eq!(metadata.query_algorithm, "hpa-star");
        assert_eq!(metadata.width, 6);
        assert_eq!(metadata.height, 4);
        assert_eq!(metadata.cell_count, 24);
        assert_eq!(metadata.walkable_cell_count, 22);
        assert_eq!(metadata.blocked_cell_count, 2);
        assert_eq!(metadata.movement_model, "4-way");
        assert_eq!(metadata.cost_model, "uniform");

        let request = SearchRequest::new(Point::new(0, 0), Point::new(5, 3));
        let result = PreparedGridSearch::search(&prepared, request).expect("valid request");
        assert!(result.is_found());
        assert_eq!(*prepared.metadata(), metadata);
        assert!(result.stats().visited_nodes > 0);
        let path = result.path().expect("path should exist");
        assert_eq!(path.start(), request.start);
        assert_eq!(path.goal(), request.goal);
        assert!(prepared.grid().path_is_walkable(path.steps()));
    }

    #[test]
    fn neutral_adapter_matches_the_hierarchical_entrypoint() {
        let grid = Grid::new(7, 3).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 1), Point::new(6, 1));
        let builder = HPAStarBuilder::new(2).expect("cluster size is positive");

        let neutral = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid)
            .expect("HPA* should preprocess through neutral contract");
        let hierarchical = <HPAStarBuilder as HierarchicalGridBuilder>::preprocess(&builder, &grid)
            .expect("HPA* should preprocess through hierarchical contract");

        assert_eq!(
            PreparedGridSearch::search(&neutral, request),
            PreparedHierarchicalGrid::search(&hierarchical, request)
        );
    }

    #[test]
    fn neutral_adapter_rejects_weighted_grids_before_reporting_unit_cost_paths() {
        let mut grid = Grid::new(3, 1).expect("grid dimensions are valid");
        grid.set_traversal_cost(Point::new(1, 0), 5)
            .expect("walkable weighted cell should accept positive cost");
        let builder = HPAStarBuilder::new(1).expect("cluster size is positive");

        let neutral_error =
            match <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid) {
                Ok(_) => panic!("neutral HPA* adapter should reject weighted grids"),
                Err(error) => error,
            };
        assert_eq!(
            neutral_error,
            PreprocessedGridBuildError::Hierarchical(HierarchicalGridBuildError::NonUniformCost {
                point: Point::new(1, 0),
                cost: 5,
            })
        );

        let hierarchical_error =
            match <HPAStarBuilder as HierarchicalGridBuilder>::preprocess(&builder, &grid) {
                Ok(_) => panic!("hierarchical HPA* builder should reject weighted grids"),
                Err(error) => error,
            };
        assert_eq!(
            hierarchical_error,
            HierarchicalGridBuildError::NonUniformCost {
                point: Point::new(1, 0),
                cost: 5,
            }
        );
    }

    #[test]
    fn neutral_adapter_returns_normal_not_found_result() {
        let mut grid = Grid::new(5, 1).expect("grid dimensions are valid");
        grid.set_cell(Point::new(2, 0), Cell::Blocked)
            .expect("point is in bounds");

        let builder = HPAStarBuilder::new(2).expect("cluster size is positive");
        let prepared = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(&builder, &grid)
            .expect("HPA* should preprocess through neutral contract");
        let result = PreparedGridSearch::search(
            &prepared,
            SearchRequest::new(Point::new(0, 0), Point::new(4, 0)),
        )
        .expect("valid request");

        assert!(!result.is_found());
        assert!(result.path().is_none());
        assert_eq!(result.path().map(|path| path.cost()), None);
    }

    #[test]
    fn neutral_adapter_preserves_the_online_pathfinder_surface() {
        let grid = Grid::new(3, 1).expect("grid dimensions are valid");
        let request = SearchRequest::new(Point::new(0, 0), Point::new(2, 0));
        let online = AStar.search(&grid, request).expect("valid request");
        let prepared = <HPAStarBuilder as PreprocessedGridBuilder>::preprocess(
            &HPAStarBuilder::new(1).expect("cluster size is positive"),
            &grid,
        )
        .expect("HPA* should preprocess through neutral contract");
        let prepared_result =
            PreparedGridSearch::search(&prepared, request).expect("valid request");

        assert!(online.is_found());
        assert!(prepared_result.is_found());
        assert_eq!(
            online.path().map(|path| path.cost()),
            prepared_result.path().map(|path| path.cost())
        );
    }
}
