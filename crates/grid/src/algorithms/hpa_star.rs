//! Prepared hierarchical grid: HPA* cluster abstraction with local BFS refinement.
//!
//! [`HPAStarBuilder`] builds a durable abstract graph; each query adds temporary
//! endpoints, refines abstract hops, and returns the standard invalid/found/no-path
//! outcome. It implements both [`HierarchicalGridBuilder`] and
//! [`PreprocessedGridBuilder`]. Costs are unit hop
//! counts and preprocessing rejects non-uniform grids. Prefer [`super::jps_plus::JpsPlusBuilder`]
//! for prepared cardinal search without hierarchical abstraction.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::num::NonZeroUsize;

use super::UNSEEN;
use crate::{
    Grid, Path, Point,
    hierarchical::{HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid},
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Hierarchical / preprocessed builder for HPA* on uniform-cost grids.
///
/// Implements [`HierarchicalGridBuilder`] and [`PreprocessedGridBuilder`].
/// Preprocess rejects
/// non-unit `traversal_cost`. Prefer for multi-query uniform maps with natural
/// cluster structure; not a weighted-grid solver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HPAStarBuilder {
    cluster_size: usize,
}

impl HPAStarBuilder {
    /// Builds with the given cluster side length in cells (`cluster_size >= 1`).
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
            abstract_graph.add_edge(from, to, 1, None);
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

        let entrances_by_cluster =
            index_entrances_by_cluster(ids, &abstract_graph.points, self.cluster_size);
        let mut scratch = ClusterSearch::default();
        for (&(cx, cy), entrances) in &entrances_by_cluster {
            if entrances.len() < 2 {
                continue;
            }
            let x = cx * self.cluster_size;
            let y = cy * self.cluster_size;
            let open = (y..(y + self.cluster_size).min(height)).all(|row| {
                (x..(x + self.cluster_size).min(width))
                    .all(|col| grid.is_walkable(Point::new(col, row)))
            });
            if open {
                for &id in entrances {
                    abstract_graph.edges[id].reserve_exact(entrances.len() - 1);
                }
            }
            for (i, &from) in entrances.iter().enumerate() {
                if open {
                    let start = abstract_graph.points[from];
                    for &to in &entrances[i + 1..] {
                        let goal = abstract_graph.points[to];
                        let cost = start.x.abs_diff(goal.x) + start.y.abs_diff(goal.y);
                        abstract_graph.add_edge(from, to, cost, None);
                    }
                    continue;
                }
                abstract_graph.connect_cluster(
                    grid,
                    self.cluster_size,
                    from,
                    &entrances[i + 1..],
                    &mut scratch,
                );
            }
        }

        Ok(PreparedHPAStar {
            grid: grid.clone(),
            cluster_size: self.cluster_size,
            abstract_graph,
            entrances_by_cluster,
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

/// Prepared HPA* map implementing hierarchical and preprocessed search contracts.
///
/// Abstract entrance graph plus owned uniform-cost grid. Queries attach start/goal via
/// temporary intra-cluster edges without mutating durable preprocess state. Path cost is
/// hop count under unit `traversal_cost` only.
pub struct PreparedHPAStar {
    grid: Grid,
    cluster_size: usize,
    abstract_graph: AbstractGraph,
    /// Cluster key `(cx, cy)` → entrance IDs sorted by point.
    entrances_by_cluster: BTreeMap<(usize, usize), Vec<usize>>,
    metadata: PreprocessedGridMetadata,
}

impl PreparedHierarchicalGrid for PreparedHPAStar {
    fn name(&self) -> &'static str {
        "hpa-star"
    }

    fn search(&self, request: SearchRequest) -> SearchResult {
        crate::search::validate_request(&self.grid, request)?;
        if !self.grid.is_walkable(request.start) || !self.grid.is_walkable(request.goal) {
            return crate::search::not_found(0);
        }

        if request.start == request.goal {
            return crate::search::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        // Only the endpoints may lack permanent IDs. Assign the first two
        // local slots to them and join the other entrances directly by ID.
        let n = self.abstract_graph.points.len();
        let clusters = [request.start, request.goal]
            .map(|p| (p.x / self.cluster_size, p.y / self.cluster_size));
        let mut global = vec![n, n + 1];
        let mut local = vec![UNSEEN; n + 2];
        let mut temp_edges = AbstractGraph::new();
        let mut scratch = ClusterSearch::default();
        let mut targets = Vec::new();
        let start = temp_edges.add_node(request.start);
        let goal = temp_edges.add_node(request.goal);

        for id in [start, goal] {
            if let Some(entrances) = self.entrances_by_cluster.get(&clusters[id]) {
                targets.clear();
                targets.extend(entrances.iter().map(|&e| {
                    if local[e] == UNSEEN {
                        let point = self.abstract_graph.points[e];
                        local[e] = if point == request.start {
                            global[start] = e;
                            start
                        } else if point == request.goal {
                            global[goal] = e;
                            goal
                        } else {
                            global.push(e);
                            temp_edges.add_node(point)
                        };
                    }
                    local[e]
                }));
                temp_edges.connect_cluster(
                    &self.grid,
                    self.cluster_size,
                    id,
                    &targets,
                    &mut scratch,
                );
            }
            local[global[id]] = id;
        }

        if clusters[start] == clusters[goal] {
            temp_edges.connect_cluster(&self.grid, self.cluster_size, start, &[goal], &mut scratch);
        }

        abstract_search(&self.abstract_graph, &temp_edges, request, &local, &global)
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
    edges: Vec<Vec<AbstractEdge>>,
    steps: Vec<Point>,
}

struct AbstractEdge {
    to: usize,
    cost: usize,
    // Exclusive end of a BFS path. Omit steps for a clear bend at the larger x.
    path_end: Option<NonZeroUsize>,
}

#[derive(Default)]
struct ClusterSearch {
    frontier: VecDeque<Point>,
    parents: Vec<Option<Point>>,
}

impl AbstractGraph {
    fn new() -> Self {
        Self {
            points: Vec::new(),
            edges: Vec::new(),
            steps: Vec::new(),
        }
    }

    fn add_node(&mut self, point: Point) -> usize {
        self.points.push(point);
        self.edges.push(Vec::new());
        self.edges.len() - 1
    }

    fn add_edge(&mut self, from: usize, to: usize, cost: usize, path_end: Option<NonZeroUsize>) {
        self.edges[from].push(AbstractEdge { to, cost, path_end });
        self.edges[to].push(AbstractEdge {
            to: from,
            cost,
            path_end,
        });
    }

    fn stored_path(&self, from: usize, to: usize) -> Option<&[Point]> {
        let edge = self.edges.get(from)?.iter().find(|e| e.to == to)?;
        let end = edge.path_end?.get();
        Some(&self.steps[end - edge.cost - 1..end])
    }

    fn connect_cluster(
        &mut self,
        grid: &Grid,
        cluster_size: usize,
        from: usize,
        goals: &[usize],
        scratch: &mut ClusterSearch,
    ) {
        if goals.is_empty() {
            return;
        }
        let start = self.points[from];
        let x = start.x - start.x % cluster_size;
        let y = start.y - start.y % cluster_size;
        let width = cluster_size.min(grid.width() - x);
        let height = cluster_size.min(grid.height() - y);
        let local = |p: Point| (p.y - y) * width + (p.x - x);
        let ClusterSearch { frontier, parents } = scratch;
        parents.clear();

        // Insert in entrance order to retain the abstract heap's tie breaks.
        for &to in goals {
            if from == to {
                continue;
            }
            let goal = self.points[to];
            // A clear horizontal-first path wins BFS ties even in a partially
            // blocked cluster. Temporary edges can start on the right instead.
            if start.x <= goal.x
                && (start.x + 1..=goal.x).all(|x| grid.is_walkable(Point::new(x, start.y)))
                && (start.y.min(goal.y) + 1..start.y.max(goal.y))
                    .all(|y| grid.is_walkable(Point::new(goal.x, y)))
            {
                self.add_edge(from, to, goal.x - start.x + start.y.abs_diff(goal.y), None);
                continue;
            }
            // Build the shared tree only when a destination needs it.
            if parents.is_empty() {
                frontier.clear();
                frontier.push_back(start);
                parents.resize(width * height, None);
                parents[local(start)] = Some(start);
                while let Some(curr) = frontier.pop_front() {
                    if goals.len() == 1 && curr == goal {
                        break;
                    }
                    grid.for_each_neighbor4(curr, |next, _| {
                        if (x..x + width).contains(&next.x)
                            && (y..y + height).contains(&next.y)
                            && parents[local(next)].is_none()
                        {
                            parents[local(next)] = Some(curr);
                            frontier.push_back(next);
                        }
                    });
                }
                parents[local(start)] = None;
            }
            if parents[local(goal)].is_none() {
                continue;
            }
            let offset = self.steps.len();
            self.steps
                .extend(std::iter::successors(Some(goal), |&current| {
                    parents[local(current)]
                }));
            let end = self.steps.len();
            self.add_edge(from, to, end - offset - 1, NonZeroUsize::new(end));
        }
    }
}

fn index_entrances_by_cluster(
    ids: Vec<usize>,
    points: &[Point],
    cluster_size: usize,
) -> BTreeMap<(usize, usize), Vec<usize>> {
    let mut by_cluster: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for id in ids.into_iter().filter(|&id| id != UNSEEN) {
        let p = points[id];
        by_cluster
            .entry((p.x / cluster_size, p.y / cluster_size))
            .or_default()
            .push(id);
    }
    by_cluster
}

fn abstract_search(
    graph: &AbstractGraph,
    temp: &AbstractGraph,
    request: SearchRequest,
    local: &[usize],
    global: &[usize],
) -> SearchResult {
    let n = graph.edges.len();
    let start = global[0];
    let goal = global[1];

    let watch = crate::search::BudgetWatch::start(request.budget);
    let mut distances = vec![UNSEEN; n + 2];
    let mut parents = vec![UNSEEN; n + 2];
    let mut frontier = BinaryHeap::from([AbstractHeapEntry {
        index: start,
        cost: 0,
    }]);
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
        watch
            .check(expansions)
            .map_err(crate::search::budget_error)?;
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
        if let Some(edges) = graph.edges.get(entry.index) {
            for edge in edges {
                relax(edge.to, edge.cost);
            }
        }
        if let Some(edges) = temp.edges.get(local[entry.index]) {
            for edge in edges {
                relax(global[edge.to], edge.cost);
            }
        }
    }

    if distances[goal] == UNSEEN {
        return crate::search::not_found(visited_nodes);
    }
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
        } else if let Some(path) = temp
            .stored_path(local[prev], local[curr])
            .or_else(|| graph.stored_path(prev, curr))
        {
            if steps.last() == path.first() {
                steps.extend_from_slice(&path[1..]);
            } else {
                steps.extend(path.iter().rev().skip(1));
            }
        } else {
            // Entrances are sorted by x, then y. BFS from the lesser one
            // moves horizontally first, so the bend is at the larger x in
            // either direction.
            let a = *steps.last().expect("refinement starts at the goal");
            steps.extend((a.x + 1..=b.x).map(|x| Point::new(x, a.y)));
            let x = a.x.max(b.x);
            if a.y < b.y {
                steps.extend((a.y + 1..=b.y).map(|y| Point::new(x, y)));
            } else {
                steps.extend((b.y..a.y).rev().map(|y| Point::new(x, y)));
            }
            steps.extend((b.x..a.x).rev().map(|x| Point::new(x, b.y)));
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
