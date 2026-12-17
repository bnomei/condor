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

        for y in (0..height).step_by(self.cluster_size) {
            for x in (0..width).step_by(self.cluster_size) {
                if x + self.cluster_size < width {
                    let x_left = x + self.cluster_size - 1;
                    let x_right = x + self.cluster_size;
                    let y_max = (y + self.cluster_size).min(height);

                    let mut current_run = Vec::new();
                    for yi in y..y_max {
                        let p_left = Point::new(x_left, yi);
                        let p_right = Point::new(x_right, yi);
                        if grid.is_walkable(p_left) && grid.is_walkable(p_right) {
                            current_run.push(yi);
                        } else if !current_run.is_empty() {
                            add_entrances(&mut abstract_graph, x_left, x_right, &current_run, true);
                            current_run.clear();
                        }
                    }
                    if !current_run.is_empty() {
                        add_entrances(&mut abstract_graph, x_left, x_right, &current_run, true);
                    }
                }

                if y + self.cluster_size < height {
                    let y_top = y + self.cluster_size - 1;
                    let y_bottom = y + self.cluster_size;
                    let x_max = (x + self.cluster_size).min(width);

                    let mut current_run = Vec::new();
                    for xi in x..x_max {
                        let p_top = Point::new(xi, y_top);
                        let p_bottom = Point::new(xi, y_bottom);
                        if grid.is_walkable(p_top) && grid.is_walkable(p_bottom) {
                            current_run.push(xi);
                        } else if !current_run.is_empty() {
                            add_entrances(
                                &mut abstract_graph,
                                y_top,
                                y_bottom,
                                &current_run,
                                false,
                            );
                            current_run.clear();
                        }
                    }
                    if !current_run.is_empty() {
                        add_entrances(&mut abstract_graph, y_top, y_bottom, &current_run, false);
                    }
                }
            }
        }

        let entrances_by_cluster = index_entrances_by_cluster(&abstract_graph, self.cluster_size);
        for entrances in entrances_by_cluster.values() {
            for (i, &start) in entrances.iter().enumerate() {
                abstract_graph.connect_cluster(grid, self.cluster_size, start, &entrances[i + 1..]);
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

fn add_entrances(
    graph: &mut AbstractGraph,
    coord1: usize,
    coord2: usize,
    run: &[usize],
    vertical: bool,
) {
    if run.is_empty() {
        return;
    }

    let points = entrance_sample_indices(run);

    for r in points {
        let (p1, p2) = if vertical {
            (Point::new(coord1, r), Point::new(coord2, r))
        } else {
            (Point::new(r, coord1), Point::new(r, coord2))
        };
        graph.add_edge([p1, p2]);
    }
}

/// Sample entrance positions along an opening run (values already sorted).
///
/// Condor's unit-cost 4-way HPA\* v0 materializes **all** border cells of each
/// contiguous opening. Sparse sampling (ends-only / every-k) caused multi-hop
/// suboptimality on warehouse aisles and open-field-128 story maps.
fn entrance_sample_indices(run: &[usize]) -> Vec<usize> {
    run.to_vec()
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
    /// Cluster key `(cx, cy)` → entrance nodes in that cluster (query attach points).
    entrances_by_cluster: BTreeMap<(usize, usize), Vec<Point>>,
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

        // Query attaches start/goal with per-request edges only (no abstract-graph clone).
        let mut temp_edges = AbstractGraph::new();

        for &p in &[request.start, request.goal] {
            let cx = p.x / self.cluster_size;
            let cy = p.y / self.cluster_size;
            let cluster_entrances = self
                .entrances_by_cluster
                .get(&(cx, cy))
                .map(Vec::as_slice)
                .unwrap_or(&[]);

            temp_edges.connect_cluster(&self.grid, self.cluster_size, p, cluster_entrances);
        }

        if request.start.x / self.cluster_size == request.goal.x / self.cluster_size
            && request.start.y / self.cluster_size == request.goal.y / self.cluster_size
        {
            temp_edges.connect_cluster(
                &self.grid,
                self.cluster_size,
                request.start,
                &[request.goal],
            );
        }

        abstract_search(&self.abstract_graph, &temp_edges, request)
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
    ids: BTreeMap<Point, usize>,
    edges: Vec<Vec<AbstractEdge>>,
    steps: Vec<Point>,
}

struct AbstractEdge {
    to: usize,
    cost: usize,
    offset: usize,
}

impl AbstractGraph {
    fn new() -> Self {
        Self {
            ids: BTreeMap::new(),
            edges: Vec::new(),
            steps: Vec::new(),
        }
    }

    fn node(&mut self, point: Point) -> usize {
        *self.ids.entry(point).or_insert_with(|| {
            self.edges.push(Vec::new());
            self.edges.len() - 1
        })
    }

    fn add_edge(&mut self, path: impl IntoIterator<Item = Point>) {
        let offset = self.steps.len();
        self.steps.extend(path);
        let cost = self.steps.len() - offset - 1;
        let from = self.node(self.steps[offset]);
        let to = self.node(self.steps[offset + cost]);
        self.edges[from].push(AbstractEdge { to, cost, offset });
        self.edges[to].push(AbstractEdge {
            to: from,
            cost,
            offset,
        });
    }

    fn get_edge_path(&self, from: usize, to: usize) -> Option<&[Point]> {
        self.edges
            .get(from)?
            .iter()
            .find(|e| e.to == to)
            .map(|e| &self.steps[e.offset..=e.offset + e.cost])
    }

    fn connect_cluster(&mut self, grid: &Grid, cluster_size: usize, start: Point, goals: &[Point]) {
        if goals.is_empty() {
            return;
        }
        let x = start.x - start.x % cluster_size;
        let y = start.y - start.y % cluster_size;
        let width = cluster_size.min(grid.width() - x);
        let height = cluster_size.min(grid.height() - y);
        let local = |p: Point| (p.y - y) * width + (p.x - x);
        let start_index = grid.index_of(start).expect("in-bounds entrance");
        let mut frontier = VecDeque::from([(start, start_index)]);
        let mut parents = vec![UNSEEN; width * height];
        parents[local(start)] = start_index;

        while let Some((curr, index)) = frontier.pop_front() {
            if goals == [curr] {
                break;
            }

            grid.for_each_neighbor4(curr, |next, next_index| {
                if (x..x + width).contains(&next.x)
                    && (y..y + height).contains(&next.y)
                    && parents[local(next)] == UNSEEN
                {
                    parents[local(next)] = index;
                    frontier.push_back((next, next_index));
                }
            });
        }
        // Every destination shares the same BFS tree. Insert in entrance order,
        // not discovery order, to retain the abstract heap's tie breaks.
        for &goal in goals {
            if parents[local(goal)] == UNSEEN {
                continue;
            }
            self.add_edge(std::iter::successors(Some(goal), |&current| {
                (current != start).then(|| grid.point_from_index(parents[local(current)]))
            }));
        }
    }
}

fn index_entrances_by_cluster(
    graph: &AbstractGraph,
    cluster_size: usize,
) -> BTreeMap<(usize, usize), Vec<Point>> {
    let mut by_cluster: BTreeMap<(usize, usize), Vec<Point>> = BTreeMap::new();
    for &p in graph.ids.keys() {
        by_cluster
            .entry((p.x / cluster_size, p.y / cluster_size))
            .or_default()
            .push(p);
    }
    by_cluster
}

fn abstract_search(
    graph: &AbstractGraph,
    temp: &AbstractGraph,
    request: SearchRequest,
) -> SearchResult {
    // Only the endpoints may lack permanent IDs. Join the small query graph
    // once so relaxations need no point lookups or grid-sized scratch space.
    let n = graph.edges.len();
    let start = graph.ids.get(&request.start).copied().unwrap_or(n);
    let goal = graph.ids.get(&request.goal).copied().unwrap_or(n + 1);
    let mut local = vec![UNSEEN; n + 2];
    let mut global = vec![UNSEEN; temp.edges.len()];
    for (&point, &id) in &temp.ids {
        let index = if point == request.start {
            start
        } else if point == request.goal {
            goal
        } else {
            graph.ids[&point]
        };
        local[index] = id;
        global[id] = index;
    }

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
        let path = temp
            .get_edge_path(local[prev], local[curr])
            .or_else(|| graph.get_edge_path(prev, curr))
            .expect("abstract parent edge must exist in base or temp edges");
        if steps.last() == path.first() {
            steps.extend_from_slice(&path[1..]);
        } else {
            steps.extend(path.iter().rev().skip(1));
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

        let grid = Grid::new(7, 1).unwrap();
        let prepared =
            PreprocessedGridBuilder::preprocess(&HPAStarBuilder::new(3).unwrap(), &grid).unwrap();
        // Cross 2–3, traverse the middle cluster (3–5), then cross 5–6.
        let mut steps: Vec<_> = (2..=6).map(|x| Point::new(x, 0)).collect();
        for _ in 0..2 {
            let request = SearchRequest::new(steps[0], steps[4]);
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
