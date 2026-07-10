//! Hierarchical Pathfinding A* with cluster abstraction and intra-cluster BFS.
//!
//! Preprocess partitions the grid into clusters, discovers inter-cluster entrances, and
//! materializes intra-cluster edges via constrained BFS. Cost model: uniform traversal
//! cost 1 only—preprocess rejects any cell with `traversal_cost != 1`. Abstract edge
//! weights are hop counts from intra-cluster search.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

use crate::{
    Grid, Path, Point,
    hierarchical::{HierarchicalGridBuildError, HierarchicalGridBuilder, PreparedHierarchicalGrid},
    preprocessed_grid::{
        PreparedGridSearch, PreprocessedGridBuildError, PreprocessedGridBuilder,
        PreprocessedGridMetadata, metadata_for_grid,
    },
    search::{SearchRequest, SearchResult},
};

/// Builder that preprocesses a uniform-cost grid into an HPA* abstract graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HPAStarBuilder {
    cluster_size: usize,
}

impl HPAStarBuilder {
    pub fn new(cluster_size: usize) -> Result<Self, HierarchicalGridBuildError> {
        if cluster_size == 0 {
            return Err(HierarchicalGridBuildError::new(
                "HPA* cluster size must be greater than zero",
            ));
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

        // 1. Create clusters and entrances
        for y in (0..height).step_by(self.cluster_size) {
            for x in (0..width).step_by(self.cluster_size) {
                // Vertical entrances (to the right)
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

                // Horizontal entrances (to the bottom)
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

        // 2. Intra-cluster edges
        for cy in 0..=((height - 1) / self.cluster_size) {
            for cx in 0..=((width - 1) / self.cluster_size) {
                let cluster_entrances: Vec<Point> = abstract_graph
                    .nodes
                    .keys()
                    .filter(|p| p.x / self.cluster_size == cx && p.y / self.cluster_size == cy)
                    .copied()
                    .collect();

                for i in 0..cluster_entrances.len() {
                    for j in (i + 1)..cluster_entrances.len() {
                        let start = cluster_entrances[i];
                        let end = cluster_entrances[j];
                        if let Some(path) =
                            intra_cluster_search(grid, start, end, self.cluster_size)
                        {
                            abstract_graph.add_edge(start, end, path.cost(), path.steps().to_vec());
                        }
                    }
                }
            }
        }

        let entrances_by_cluster = index_entrances_by_cluster(&abstract_graph, self.cluster_size);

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
            .map_err(|error| PreprocessedGridBuildError::new(error.to_string()))
    }
}

fn ensure_uniform_traversal_costs(grid: &Grid) -> Result<(), HierarchicalGridBuildError> {
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let point = Point::new(x, y);
            if let Some(cost) = grid.traversal_cost(point)
                && cost != 1
            {
                return Err(HierarchicalGridBuildError::new(format!(
                    "HPA* supports only uniform-cost grids; cell ({x},{y}) has traversal cost {cost}"
                )));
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

    // Entrance sampling along a contiguous opening (classic HPA*-style).
    // Sparse ends-only placement on long aisle openings caused multi-hop
    // suboptimality vs grid A* on warehouse/rooms story maps; denser
    // intermediate entrances keep abstract routes closer to optimal.
    let points = entrance_sample_indices(run);

    for r in points {
        let (p1, p2) = if vertical {
            (Point::new(coord1, r), Point::new(coord2, r))
        } else {
            (Point::new(r, coord1), Point::new(r, coord2))
        };
        graph.add_edge(p1, p2, 1, vec![p1, p2]);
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

/// Preprocessed HPA* map; queries stitch intra-cluster concrete paths from abstract hops.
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
        if !self.grid.is_walkable(request.start) || !self.grid.is_walkable(request.goal) {
            return SearchResult::not_found(0);
        }

        if request.start == request.goal {
            return SearchResult::found(
                Path::from_steps(vec![request.start]).expect("path contains at least one point"),
                1,
            );
        }

        // Attach start/goal via temporary edges only — never clone the abstract graph.
        // Full-run entrances make the prepared graph large; multi-query clone cost dominated
        // online A* before this change.
        let mut temp_edges: BTreeMap<Point, Vec<AbstractEdge>> = BTreeMap::new();

        for &p in &[request.start, request.goal] {
            let cx = p.x / self.cluster_size;
            let cy = p.y / self.cluster_size;
            let cluster_entrances = self
                .entrances_by_cluster
                .get(&(cx, cy))
                .map(Vec::as_slice)
                .unwrap_or(&[]);

            for &entrance in cluster_entrances {
                if let Some(path) = intra_cluster_search(&self.grid, p, entrance, self.cluster_size)
                {
                    add_temp_edge(
                        &mut temp_edges,
                        p,
                        entrance,
                        path.cost(),
                        path.steps().to_vec(),
                    );
                }
            }
        }

        // Start and goal might be in the same cluster
        if request.start.x / self.cluster_size == request.goal.x / self.cluster_size
            && request.start.y / self.cluster_size == request.goal.y / self.cluster_size
            && let Some(path) =
                intra_cluster_search(&self.grid, request.start, request.goal, self.cluster_size)
        {
            add_temp_edge(
                &mut temp_edges,
                request.start,
                request.goal,
                path.cost(),
                path.steps().to_vec(),
            );
        }

        // 2. Search abstract graph + temporary start/goal attachments
        let (dist, parent_map) = abstract_search(
            &self.abstract_graph,
            &temp_edges,
            request.start,
            request.goal,
        );

        if dist == f64::INFINITY {
            return SearchResult::not_found(parent_map.len());
        }

        let visited_nodes = parent_map.len();

        // 3. Reconstruct path
        let mut abstract_path = Vec::new();
        let mut curr = request.goal;
        while curr != request.start {
            let prev = parent_map[&curr];
            abstract_path.push((prev, curr));
            curr = prev;
        }
        abstract_path.reverse();

        let mut concrete_steps = Vec::new();
        concrete_steps.push(request.start);
        for (u, v) in abstract_path {
            let edge_path = temp_edge_path(&temp_edges, u, v)
                .or_else(|| self.abstract_graph.get_edge_path(u, v))
                .expect("abstract parent edge must exist in base or temp edges");
            // edge_path includes both u and v. Skip u if it's already there.
            let skip = if concrete_steps.last() == Some(&edge_path[0]) {
                1
            } else {
                0
            };
            concrete_steps.extend(edge_path.iter().skip(skip));
        }

        SearchResult::found(
            Path::from_steps(concrete_steps).expect("path contains at least one point"),
            visited_nodes,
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

#[derive(Clone)]
struct AbstractGraph {
    nodes: BTreeMap<Point, Vec<AbstractEdge>>,
}

#[derive(Clone)]
struct AbstractEdge {
    to: Point,
    cost: usize,
    path: Vec<Point>,
}

impl AbstractGraph {
    fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
        }
    }

    fn add_edge(&mut self, from: Point, to: Point, cost: usize, path: Vec<Point>) {
        self.nodes.entry(from).or_default().push(AbstractEdge {
            to,
            cost,
            path: path.clone(),
        });
        let mut rev_path = path;
        rev_path.reverse();
        self.nodes.entry(to).or_default().push(AbstractEdge {
            to: from,
            cost,
            path: rev_path,
        });
    }

    fn get_edge_path(&self, from: Point, to: Point) -> Option<&[Point]> {
        self.nodes
            .get(&from)?
            .iter()
            .find(|e| e.to == to)
            .map(|e| e.path.as_slice())
    }
}

fn intra_cluster_search(
    grid: &Grid,
    start: Point,
    goal: Point,
    cluster_size: usize,
) -> Option<Path> {
    // Simple BFS/A* constrained to cluster
    let cx = start.x / cluster_size;
    let cy = start.y / cluster_size;

    let mut frontier = VecDeque::from([start]);
    let mut parents = BTreeMap::from([(start, None)]);

    while let Some(curr) = frontier.pop_front() {
        if curr == goal {
            let mut steps = Vec::new();
            let mut c = Some(curr);
            while let Some(p) = c {
                steps.push(p);
                c = parents[&p];
            }
            steps.reverse();
            return Some(Path::from_steps(steps).expect("path contains at least one point"));
        }

        for next in grid.neighbors4(curr) {
            if next.x / cluster_size == cx
                && next.y / cluster_size == cy
                && let std::collections::btree_map::Entry::Vacant(e) = parents.entry(next)
            {
                e.insert(Some(curr));
                frontier.push_back(next);
            }
        }
    }
    None
}

fn index_entrances_by_cluster(
    graph: &AbstractGraph,
    cluster_size: usize,
) -> BTreeMap<(usize, usize), Vec<Point>> {
    let mut by_cluster: BTreeMap<(usize, usize), Vec<Point>> = BTreeMap::new();
    for &p in graph.nodes.keys() {
        by_cluster
            .entry((p.x / cluster_size, p.y / cluster_size))
            .or_default()
            .push(p);
    }
    by_cluster
}

fn add_temp_edge(
    temp_edges: &mut BTreeMap<Point, Vec<AbstractEdge>>,
    from: Point,
    to: Point,
    cost: usize,
    path: Vec<Point>,
) {
    temp_edges.entry(from).or_default().push(AbstractEdge {
        to,
        cost,
        path: path.clone(),
    });
    let mut rev_path = path;
    rev_path.reverse();
    temp_edges.entry(to).or_default().push(AbstractEdge {
        to: from,
        cost,
        path: rev_path,
    });
}

fn temp_edge_path(
    temp_edges: &BTreeMap<Point, Vec<AbstractEdge>>,
    from: Point,
    to: Point,
) -> Option<&[Point]> {
    temp_edges
        .get(&from)?
        .iter()
        .find(|e| e.to == to)
        .map(|e| e.path.as_slice())
}

fn abstract_search(
    graph: &AbstractGraph,
    temp_edges: &BTreeMap<Point, Vec<AbstractEdge>>,
    start: Point,
    goal: Point,
) -> (f64, BTreeMap<Point, Point>) {
    let mut distances = BTreeMap::new();
    let mut parents = BTreeMap::new();
    let mut frontier = BinaryHeap::new();

    distances.insert(start, 0.0);
    frontier.push(AbstractHeapEntry {
        point: start,
        cost: 0.0,
    });

    while let Some(entry) = frontier.pop() {
        if entry.point == goal {
            return (entry.cost, parents);
        }

        if entry.cost > *distances.get(&entry.point).unwrap_or(&f64::INFINITY) {
            continue;
        }

        let base = graph
            .nodes
            .get(&entry.point)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let temp = temp_edges
            .get(&entry.point)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        for edge in base.iter().chain(temp.iter()) {
            let next_dist = entry.cost + edge.cost as f64;
            if next_dist < *distances.get(&edge.to).unwrap_or(&f64::INFINITY) {
                distances.insert(edge.to, next_dist);
                parents.insert(edge.to, entry.point);
                frontier.push(AbstractHeapEntry {
                    point: edge.to,
                    cost: next_dist,
                });
            }
        }
    }

    (f64::INFINITY, parents)
}

#[derive(PartialEq)]
struct AbstractHeapEntry {
    point: Point,
    cost: f64,
}

impl Eq for AbstractHeapEntry {}

impl Ord for AbstractHeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for AbstractHeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
