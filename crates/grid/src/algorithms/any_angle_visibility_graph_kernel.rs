//! Deterministic Dijkstra over Euclidean visibility rows.
//!
//! Vertex indices decide ties: equal costs pop the larger index first, and tied
//! predecessors keep the smaller one. The one-shot and prepared graphs must
//! therefore agree on vertex numbering, neighbors and weights to the last bit.
//!
//! A search that collects no diagnostics may skip work that changes neither the
//! route nor the number of settled vertices. Its other counters are incomplete.

use crate::{
    Grid,
    any_angle::AnyAngleSearchRequest,
    any_angle::geometry::{
        BitWord, RELATIVE_EPSILON, ShadowCone, ShadowcastColumns, ShadowcastGrid,
        approximately_equal, quadrant_mask_from_cols, segment_is_legal, vertex_segment_is_legal,
    },
};
use condor_core::{BudgetExhausted, BudgetWatch, Point2};

/// Distances between grid vertices, looked up by column offset and row.
///
/// Each stored row runs from `dy = height` down to 0 and back up, so
/// `mirrored_row(dx, ay)[by]` is the distance from row `ay` to every row `by`.
/// Entries must match [`Point2::distance_to`] bit for bit. `f64::hypot` can
/// round differently.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GridDistanceTable {
    height: usize,
    stride: usize,
    mirror_len: usize,
    table: Vec<f64>,
}

impl GridDistanceTable {
    pub(crate) fn new(width: usize, height: usize) -> Self {
        let stride = height + 1;
        let mirror_len = 2 * height + 1;
        let mut table = Vec::with_capacity((width + 1) * mirror_len);
        for dx in 0..=width {
            let dx_sq = (dx as f64) * (dx as f64);
            for dy in (1..=height).rev() {
                let dy_f = dy as f64;
                table.push((dx_sq + dy_f * dy_f).sqrt());
            }
            for dy in 0..=height {
                let dy_f = dy as f64;
                table.push((dx_sq + dy_f * dy_f).sqrt());
            }
        }
        Self {
            height,
            stride,
            mirror_len,
            table,
        }
    }

    #[inline(always)]
    pub(crate) fn mirrored_row(&self, dx: usize, ay: usize) -> &[f64] {
        let start = dx * self.mirror_len + (self.height - ay);
        &self.table[start..start + self.stride]
    }

    #[inline]
    pub(crate) fn retained_bytes(&self) -> usize {
        self.table.len() * size_of::<f64>()
    }
}

/// Immutable adjacency of a prepared visibility graph.
///
/// Full vertex lattices within the limits of [`ShadowcastGrid::new`] use bit
/// masks: bit `by` of `masks[node * (width + 1) + bx]` marks vertex `(bx, by)`
/// as visible from `node`, and `dist_table` holds the lengths. Other vertex
/// sets use compressed sparse rows (CSR).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum VisibilityGraphCsr {
    /// Grids below 64 rows. `blocked_fwd` holds the blocked cells and
    /// `non_open_cols` the vertices that touch one, both packed by column.
    BitCols64 {
        width: usize,
        height: usize,
        directed_edges: usize,
        masks: Vec<u64>,
        blocked_fwd: Vec<u64>,
        non_open_cols: Vec<u64>,
        dist_table: GridDistanceTable,
    },
    /// The same layout for 64 to 127 rows.
    BitCols128 {
        width: usize,
        height: usize,
        directed_edges: usize,
        masks: Vec<u128>,
        blocked_fwd: Vec<u128>,
        non_open_cols: Vec<u128>,
        dist_table: GridDistanceTable,
    },
    /// Row `i` spans `offsets[i]..offsets[i + 1]` of `neighbors` and `weights`,
    /// in ascending vertex index order.
    Explicit {
        offsets: Vec<u32>,
        neighbors: Vec<u32>,
        weights: Vec<f64>,
    },
}

impl VisibilityGraphCsr {
    /// Directed edges, two per visible vertex pair.
    #[must_use]
    pub fn directed_edge_count(&self) -> usize {
        match self {
            Self::BitCols64 { directed_edges, .. } | Self::BitCols128 { directed_edges, .. } => {
                *directed_edges
            }
            Self::Explicit { neighbors, .. } => neighbors.len(),
        }
    }

    /// Approximate retained heap bytes. Leaves out `blocked_fwd` and
    /// `non_open_cols`, which hold only about one word per grid column each.
    #[must_use]
    pub fn retained_bytes(&self) -> usize {
        match self {
            Self::BitCols64 {
                masks, dist_table, ..
            } => masks.len() * size_of::<u64>() + dist_table.retained_bytes(),
            Self::BitCols128 {
                masks, dist_table, ..
            } => masks.len() * size_of::<u128>() + dist_table.retained_bytes(),
            Self::Explicit {
                offsets,
                neighbors,
                weights,
            } => {
                offsets.len() * size_of::<u32>()
                    + neighbors.len() * size_of::<u32>()
                    + weights.len() * size_of::<f64>()
            }
        }
    }

    /// Directed neighbors of `node` as `(neighbor_index, edge_weight)` pairs.
    ///
    /// # Panics
    ///
    /// Panics if `node` is outside `0..node_count` for this graph.
    #[cfg(test)]
    pub fn neighbors_of(&self, node: usize) -> std::vec::IntoIter<(usize, f64)> {
        match self {
            Self::BitCols64 {
                width,
                height,
                masks,
                dist_table,
                ..
            } => collect_bit_col_neighbors(*width, *height, masks, dist_table, node).into_iter(),
            Self::BitCols128 {
                width,
                height,
                masks,
                dist_table,
                ..
            } => collect_bit_col_neighbors(*width, *height, masks, dist_table, node).into_iter(),
            Self::Explicit {
                offsets,
                neighbors,
                weights,
            } => {
                let start = offsets[node] as usize;
                let end = offsets[node + 1] as usize;
                neighbors[start..end]
                    .iter()
                    .zip(&weights[start..end])
                    .map(|(&neighbor, &weight)| (neighbor as usize, weight))
                    .collect::<Vec<_>>()
                    .into_iter()
            }
        }
    }
}

#[cfg(test)]
fn collect_bit_col_neighbors<W: BitWord>(
    width: usize,
    height: usize,
    masks: &[W],
    dist_table: &GridDistanceTable,
    node: usize,
) -> Vec<(usize, f64)> {
    let stride = height + 1;
    let cols = width + 1;
    let ax = node / stride;
    let ay = node % stride;
    let row = &masks[node * cols..(node + 1) * cols];
    let mut out = Vec::new();
    for (bx, &word) in row.iter().enumerate() {
        let mut bits = word;
        if bits == W::ZERO {
            continue;
        }
        let dist_row = dist_table.mirrored_row(ax.abs_diff(bx), ay);
        let col_base = bx * stride;
        while bits != W::ZERO {
            let by = bits.trailing_zeros();
            bits = bits.clear_lowest_bit();
            out.push((col_base + by, dist_row[by]));
        }
    }
    out
}

/// Counters recorded while building a visibility graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct VisibilityGraphBuildStats {
    /// Unordered vertex pairs considered, not the number of ray traversals.
    pub visibility_checks: usize,
    /// Visible vertex pairs. Stays zero in a shadowcast search that does not
    /// collect build diagnostics.
    pub accepted_undirected_edges: usize,
}

/// Counters recorded during one Dijkstra run on the visibility graph.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DijkstraSearchStats {
    /// Vertices popped, including the goal.
    pub settled_nodes: usize,
    /// Accepted distance updates, including predecessor changes on ties.
    pub relaxations: usize,
    /// Queue insertions and updates: one for the start and one per relaxation.
    pub pushes: usize,
    /// Superseded entries that a heap with duplicates would have popped before
    /// the search ended. Zero without `track_stale`.
    pub stale_pops: usize,
    /// Most vertices queued at once, without superseded entries.
    pub frontier_peak: usize,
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

fn build_bit_cols_open<W: BitWord>(width: usize, height: usize) -> Vec<W> {
    let stride = height + 1;
    let cols = width + 1;
    let node_count = cols * stride;
    let all_y = W::low_mask(stride);
    let mut masks = vec![all_y; node_count * cols];
    for x in 0..=width {
        for y in 0..stride {
            let u = x * stride + y;
            masks[u * cols + x] = all_y ^ (W::ONE << y);
        }
    }
    masks
}

fn build_bit_cols_shadowcast<W: BitWord>(
    shadow: &ShadowcastColumns<W>,
    width: usize,
    height: usize,
) -> (Vec<W>, usize) {
    let stride = height + 1;
    let cols = width + 1;
    let node_count = cols * stride;
    let mut masks = vec![W::ZERO; node_count * cols];
    let mut stack = Vec::with_capacity(64);
    let mut directed_edges = 0usize;
    for x in 0..=width {
        for y in 0..stride {
            let u = x * stride + y;
            let row = &mut masks[u * cols..(u + 1) * cols];
            shadow.fill_visibility_row(x, y, 0, width, height, &mut stack, row);
            for &word in row.iter() {
                directed_edges += word.count_ones();
            }
        }
    }
    (masks, directed_edges)
}

/// Builds bit masks within the limits of [`ShadowcastGrid::new`], or explicit
/// CSR for larger grids and vertex sets that are not a full lattice.
///
/// The caller must supply the full `(x, y)` vertex set and check that both
/// vertex indices and directed edge offsets fit in `u32`. `boundary_edges` must
/// belong to `grid`: zero skips every visibility test.
pub(crate) fn build_corner_csr(
    grid: &Grid,
    nodes: &[Point2],
    boundary_edges: usize,
    stats: &mut VisibilityGraphBuildStats,
) -> VisibilityGraphCsr {
    let width = grid.width();
    let height = grid.height();
    let stride = height + 1;
    let exact_lattice = nodes.len() == (width + 1) * stride;

    if boundary_edges == 0 {
        let n = nodes.len();
        let edge_count = n * (n - 1);
        stats.visibility_checks += edge_count / 2;
        stats.accepted_undirected_edges += edge_count / 2;
        if exact_lattice && width <= 1_000_000 {
            if height < u64::BITS as usize {
                return VisibilityGraphCsr::BitCols64 {
                    width,
                    height,
                    directed_edges: edge_count,
                    masks: build_bit_cols_open::<u64>(width, height),
                    blocked_fwd: vec![0u64; width],
                    non_open_cols: vec![0u64; width + 1],
                    dist_table: GridDistanceTable::new(width, height),
                };
            }
            if height < u128::BITS as usize {
                return VisibilityGraphCsr::BitCols128 {
                    width,
                    height,
                    directed_edges: edge_count,
                    masks: build_bit_cols_open::<u128>(width, height),
                    blocked_fwd: vec![0u128; width],
                    non_open_cols: vec![0u128; width + 1],
                    dist_table: GridDistanceTable::new(width, height),
                };
            }
        }
        let mut neighbors = Vec::with_capacity(edge_count);
        let mut weights = Vec::with_capacity(edge_count);
        let all_nodes: Vec<u32> = (0..n as u32).collect();
        if exact_lattice {
            let dist_table = GridDistanceTable::new(width, height);
            for x1 in 0..=width {
                for y1 in 0..stride {
                    let i = x1 * stride + y1;
                    neighbors.extend_from_slice(&all_nodes[..i]);
                    neighbors.extend_from_slice(&all_nodes[i + 1..]);
                    for x2 in 0..x1 {
                        weights.extend_from_slice(dist_table.mirrored_row(x1 - x2, y1));
                    }
                    let same_col = dist_table.mirrored_row(0, y1);
                    weights.extend_from_slice(&same_col[..y1]);
                    weights.extend_from_slice(&same_col[y1 + 1..]);
                    for x2 in x1 + 1..=width {
                        weights.extend_from_slice(dist_table.mirrored_row(x2 - x1, y1));
                    }
                }
            }
        } else {
            for (i, &from) in nodes.iter().enumerate() {
                neighbors.extend_from_slice(&all_nodes[..i]);
                neighbors.extend_from_slice(&all_nodes[i + 1..]);
                weights.extend(nodes[..i].iter().map(|&to| from.distance_to(to)));
                weights.extend(nodes[i + 1..].iter().map(|&to| from.distance_to(to)));
            }
        }
        return VisibilityGraphCsr::Explicit {
            offsets: (0..=n).map(|i| (i * (n - 1)) as u32).collect(),
            neighbors,
            weights,
        };
    }

    if exact_lattice && let Some(shadow) = ShadowcastGrid::new(grid) {
        let n = nodes.len();
        stats.visibility_checks += n * (n - 1) / 2;
        let dist_table = GridDistanceTable::new(width, height);
        return match shadow {
            ShadowcastGrid::U64(cols) => {
                let (masks, directed_edges) = build_bit_cols_shadowcast(&cols, width, height);
                stats.accepted_undirected_edges += directed_edges / 2;
                VisibilityGraphCsr::BitCols64 {
                    width,
                    height,
                    directed_edges,
                    masks,
                    blocked_fwd: cols.blocked_fwd().to_vec(),
                    non_open_cols: cols.non_open_cols(),
                    dist_table,
                }
            }
            ShadowcastGrid::U128(cols) => {
                let (masks, directed_edges) = build_bit_cols_shadowcast(&cols, width, height);
                stats.accepted_undirected_edges += directed_edges / 2;
                VisibilityGraphCsr::BitCols128 {
                    width,
                    height,
                    directed_edges,
                    masks,
                    blocked_fwd: cols.blocked_fwd().to_vec(),
                    non_open_cols: cols.non_open_cols(),
                    dist_table,
                }
            }
        };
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

    VisibilityGraphCsr::Explicit {
        offsets,
        neighbors,
        weights,
    }
}

// No valid node index is this large. An unset predecessor loses every tie.
const NO_PREDECESSOR: usize = usize::MAX;
const NO_PREDECESSOR_U32: u32 = u32::MAX;
const NOT_IN_HEAP: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct HeapItem {
    key: u64,
    node: u32,
}

#[inline(always)]
fn item_precedes(a: HeapItem, b: HeapItem) -> bool {
    a.key < b.key || (a.key == b.key && a.node > b.node)
}

/// 4-ary min-heap with decrease-key that holds each vertex at most once.
///
/// Pops the smallest cost first and the largest vertex index among equal costs.
/// Keys are `f64::to_bits` of non-negative costs, which sort like the costs.
struct IndexedDijkstraHeap {
    heap: Vec<HeapItem>,
    /// Slot of each vertex in `heap`, or [`NOT_IN_HEAP`].
    pos: Vec<u32>,
    /// Superseded `(key, node)` entries, recorded only with `track_stale` to
    /// count the stale pops of a heap that keeps duplicates.
    stale: Vec<(u64, u32)>,
    track_stale: bool,
}

impl IndexedDijkstraHeap {
    fn new(node_count: usize, track_stale: bool) -> Self {
        Self {
            heap: Vec::with_capacity(node_count.min(4096)),
            pos: vec![NOT_IN_HEAP; node_count],
            stale: Vec::new(),
            track_stale,
        }
    }

    /// Queues `node` or lowers its key. A predecessor tie can raise the stored
    /// distance slightly while the smaller key stays, so callers must read the
    /// cost of a popped vertex from `dists`, not from its key.
    #[inline(always)]
    fn push_or_decrease(&mut self, node: usize, key: u64, stats: &mut DijkstraSearchStats) {
        let node_u32 = node as u32;
        stats.pushes += 1;
        let cur_pos = self.pos[node];
        if cur_pos == NOT_IN_HEAP {
            let idx = self.heap.len();
            self.heap.push(HeapItem {
                key,
                node: node_u32,
            });
            self.pos[node] = idx as u32;
            self.sift_up(idx);
            stats.frontier_peak = stats.frontier_peak.max(self.heap.len());
        } else {
            let idx = cur_pos as usize;
            let old_key = self.heap[idx].key;
            if key < old_key {
                if self.track_stale {
                    self.stale.push((old_key, node_u32));
                }
                self.heap[idx].key = key;
                self.sift_up(idx);
            } else if self.track_stale {
                // On a tie the existing smaller or equal key still pops first.
                self.stale.push((key, node_u32));
            }
        }
    }

    #[inline(always)]
    fn pop(&mut self) -> Option<HeapItem> {
        let top = *self.heap.first()?;
        self.pos[top.node as usize] = NOT_IN_HEAP;
        let last = self.heap.pop().expect("non-empty heap");
        if !self.heap.is_empty() {
            self.heap[0] = last;
            self.pos[last.node as usize] = 0;
            self.sift_down(0);
        }
        Some(top)
    }

    #[inline(always)]
    fn sift_up(&mut self, mut idx: usize) {
        let item = self.heap[idx];
        while idx > 0 {
            let parent = (idx - 1) >> 2;
            let parent_item = self.heap[parent];
            if !item_precedes(item, parent_item) {
                break;
            }
            self.heap[idx] = parent_item;
            self.pos[parent_item.node as usize] = idx as u32;
            idx = parent;
        }
        self.heap[idx] = item;
        self.pos[item.node as usize] = idx as u32;
    }

    #[inline(always)]
    fn sift_down(&mut self, mut idx: usize) {
        let len = self.heap.len();
        let item = self.heap[idx];
        loop {
            let first_child = (idx << 2) + 1;
            if first_child >= len {
                break;
            }
            let end = (first_child + 4).min(len);
            let mut best = first_child;
            let mut best_item = self.heap[first_child];
            let mut c = first_child + 1;
            while c < end {
                let cand = self.heap[c];
                if item_precedes(cand, best_item) {
                    best = c;
                    best_item = cand;
                }
                c += 1;
            }
            if !item_precedes(best_item, item) {
                break;
            }
            self.heap[idx] = best_item;
            self.pos[best_item.node as usize] = idx as u32;
            idx = best;
        }
        self.heap[idx] = item;
        self.pos[item.node as usize] = idx as u32;
    }

    /// Superseded entries that sort before `stop`. A heap with duplicates would
    /// already have popped them when `stop` ends the search.
    #[inline]
    fn count_stale_before(&self, stop: HeapItem) -> usize {
        if !self.track_stale {
            return 0;
        }
        let mut count = 0usize;
        for &(sk, sn) in &self.stale {
            if sk < stop.key || (sk == stop.key && sn > stop.node) {
                count += 1;
            }
        }
        count
    }

    #[inline]
    fn count_all_stale(&self) -> usize {
        if self.track_stale {
            self.stale.len()
        } else {
            0
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn relax_edge(
    node_u32: u32,
    current_dist: f64,
    neighbor: usize,
    weight: f64,
    dists: &mut [f64],
    preds: &mut [u32],
    frontier: &mut IndexedDijkstraHeap,
    stats: &mut DijkstraSearchStats,
) {
    let d = dists[neighbor];
    let candidate = current_dist + weight;
    // Settled nodes have `d = -inf`, so `candidate - d = +inf` rejects them in the
    // same branch as dominated candidates. Unreached nodes have `d = +inf`. Every
    // edge is at least 1 long, so the relative tolerance cannot shrink to zero.
    if candidate - d > RELATIVE_EPSILON * candidate {
        return;
    }
    if candidate < d || node_u32 < preds[neighbor] {
        dists[neighbor] = candidate;
        preds[neighbor] = node_u32;
        stats.relaxations += 1;
        frontier.push_or_decrease(neighbor, candidate.to_bits(), stats);
    }
}

fn finish_predecessors(preds: &[u32]) -> Vec<usize> {
    preds
        .iter()
        .map(|&p| {
            if p == NO_PREDECESSOR_U32 {
                NO_PREDECESSOR
            } else {
                p as usize
            }
        })
        .collect()
}

/// Runs Dijkstra, expanding only the rows that settle before the goal.
///
/// Returns predecessor indices when the goal settles, `Ok(None)` when no path
/// exists, or [`BudgetExhausted`] when `watch` stops expansion. Costs are
/// Euclidean edge weights; ties prefer the lower predecessor index.
pub(crate) fn run_dijkstra<I: Iterator<Item = (usize, f64)>>(
    node_count: usize,
    neighbors: impl Fn(usize) -> I,
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    track_stale: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    let mut dists = vec![f64::INFINITY; node_count];
    let mut preds = vec![NO_PREDECESSOR_U32; node_count];
    dists[start_index] = 0.0;

    let mut frontier = IndexedDijkstraHeap::new(node_count, track_stale);
    frontier.push_or_decrease(start_index, 0.0_f64.to_bits(), stats);

    while let Some(current) = frontier.pop() {
        let node = current.node as usize;
        let current_dist = dists[node];
        dists[node] = f64::NEG_INFINITY;
        stats.settled_nodes += 1;
        if node == goal_index {
            stats.stale_pops += frontier.count_stale_before(current);
            return Ok(Some(finish_predecessors(&preds)));
        }

        if let Err(reason) = watch.check(stats.settled_nodes) {
            stats.stale_pops += frontier.count_stale_before(current);
            return Err(reason);
        }

        let node_u32 = current.node;
        for (neighbor, weight) in neighbors(node) {
            relax_edge(
                node_u32,
                current_dist,
                neighbor,
                weight,
                &mut dists,
                &mut preds,
                &mut frontier,
                stats,
            );
        }
    }

    stats.stale_pops += frontier.count_all_stale();
    Ok(None)
}

/// [`run_dijkstra`] on a prepared graph. Unless `track_stale` is set, bit-mask
/// graphs skip neighbors that cannot affect the route.
pub(crate) fn run_dijkstra_csr(
    csr: &VisibilityGraphCsr,
    node_count: usize,
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    track_stale: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    match csr {
        VisibilityGraphCsr::BitCols64 {
            width,
            height,
            masks,
            blocked_fwd,
            non_open_cols,
            dist_table,
            ..
        } => run_dijkstra_bit_cols::<u64>(
            masks,
            blocked_fwd,
            non_open_cols,
            dist_table,
            *width,
            *height,
            start_index,
            goal_index,
            stats,
            watch,
            track_stale,
        ),
        VisibilityGraphCsr::BitCols128 {
            width,
            height,
            masks,
            blocked_fwd,
            non_open_cols,
            dist_table,
            ..
        } => run_dijkstra_bit_cols::<u128>(
            masks,
            blocked_fwd,
            non_open_cols,
            dist_table,
            *width,
            *height,
            start_index,
            goal_index,
            stats,
            watch,
            track_stale,
        ),
        VisibilityGraphCsr::Explicit {
            offsets,
            neighbors,
            weights,
        } => {
            let mut dists = vec![f64::INFINITY; node_count];
            let mut preds = vec![NO_PREDECESSOR_U32; node_count];
            dists[start_index] = 0.0;

            let mut frontier = IndexedDijkstraHeap::new(node_count, track_stale);
            frontier.push_or_decrease(start_index, 0.0_f64.to_bits(), stats);

            while let Some(current) = frontier.pop() {
                let node = current.node as usize;
                let current_dist = dists[node];
                dists[node] = f64::NEG_INFINITY;
                stats.settled_nodes += 1;
                if node == goal_index {
                    stats.stale_pops += frontier.count_stale_before(current);
                    return Ok(Some(finish_predecessors(&preds)));
                }

                if let Err(reason) = watch.check(stats.settled_nodes) {
                    stats.stale_pops += frontier.count_stale_before(current);
                    return Err(reason);
                }

                let node_u32 = current.node;
                let start = offsets[node] as usize;
                let end = offsets[node + 1] as usize;
                for (&neighbor_u32, &weight) in
                    neighbors[start..end].iter().zip(&weights[start..end])
                {
                    relax_edge(
                        node_u32,
                        current_dist,
                        neighbor_u32 as usize,
                        weight,
                        &mut dists,
                        &mut preds,
                        &mut frontier,
                        stats,
                    );
                }
            }

            stats.stale_pops += frontier.count_all_stale();
            Ok(None)
        }
    }
}

/// First and last column worth relaxing, and the reach in rows (`usize::MAX`
/// without a limit).
///
/// Once the goal has a cost, a vertex beyond the remaining distance would pop
/// after the goal, so skipping it changes neither the route nor `settled_nodes`.
/// The slack of 2 covers ties and rounding. `track_stale` turns this off,
/// because every skipped push would be missing from the other counters.
#[inline(always)]
fn column_reach_bounds(
    ax: usize,
    width: usize,
    first_unsettled: usize,
    last_unsettled: usize,
    current_dist: f64,
    goal_dist: f64,
    track_stale: bool,
) -> (usize, usize, usize) {
    if !track_stale && goal_dist.is_finite() {
        let rem = (goal_dist - current_dist).max(0.0) + 2.0 + 4.0 * RELATIVE_EPSILON * goal_dist;
        if rem < width as f64 {
            let reach = rem.ceil() as usize;
            let bx_lo = first_unsettled.max(ax.saturating_sub(reach));
            let bx_hi = last_unsettled.min(ax.saturating_add(reach));
            return (bx_lo, bx_hi, reach);
        }
    }
    (first_unsettled, last_unsettled, usize::MAX)
}

#[inline(always)]
fn gcd_usize(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Relaxes vertices `(bx_start..=bx_end, ay)`. Segments along a grid line are
/// always legal, so this needs no visibility mask.
#[allow(clippy::too_many_arguments)]
#[inline]
fn relax_grid_line_horizontal<W: BitWord>(
    node_u32: u32,
    ax: usize,
    ay: usize,
    bx_start: usize,
    bx_end: usize,
    stride: usize,
    current_dist: f64,
    settled_cols: &[W],
    dist_table: &GridDistanceTable,
    dists: &mut [f64],
    preds: &mut [u32],
    frontier: &mut IndexedDijkstraHeap,
    stats: &mut DijkstraSearchStats,
) {
    let y_bit = W::ONE << ay;
    for (bx, &settled_col) in settled_cols
        .iter()
        .enumerate()
        .take(bx_end + 1)
        .skip(bx_start)
    {
        if (settled_col & y_bit) != W::ZERO {
            continue;
        }
        let neighbor = bx * stride + ay;
        let d = dists[neighbor];
        let candidate = current_dist + dist_table.mirrored_row(ax.abs_diff(bx), ay)[ay];
        if candidate - d <= RELATIVE_EPSILON * candidate
            && (candidate < d || node_u32 < preds[neighbor])
        {
            dists[neighbor] = candidate;
            preds[neighbor] = node_u32;
            stats.relaxations += 1;
            frontier.push_or_decrease(neighbor, candidate.to_bits(), stats);
        }
    }
}

/// Relaxes vertices `(ax, by_start..=by_end)`, also without a visibility mask.
#[allow(clippy::too_many_arguments)]
#[inline]
fn relax_grid_line_vertical<W: BitWord>(
    node_u32: u32,
    ax: usize,
    ay: usize,
    by_start: usize,
    by_end: usize,
    stride: usize,
    current_dist: f64,
    settled_cols: &[W],
    dist_table: &GridDistanceTable,
    dists: &mut [f64],
    preds: &mut [u32],
    frontier: &mut IndexedDijkstraHeap,
    stats: &mut DijkstraSearchStats,
) {
    let settled = settled_cols[ax];
    let dist_row = dist_table.mirrored_row(0, ay);
    let col_base = ax * stride;
    for (by, &weight) in dist_row.iter().enumerate().take(by_end + 1).skip(by_start) {
        if ((settled >> by) & W::ONE) != W::ZERO {
            continue;
        }
        let neighbor = col_base + by;
        let d = dists[neighbor];
        let candidate = current_dist + weight;
        if candidate - d <= RELATIVE_EPSILON * candidate
            && (candidate < d || node_u32 < preds[neighbor])
        {
            dists[neighbor] = candidate;
            preds[neighbor] = node_u32;
            stats.relaxations += 1;
            frontier.push_or_decrease(neighbor, candidate.to_bits(), stats);
        }
    }
}

/// Relaxes only the vertices beyond `(ax, ay)` on the ray from its predecessor.
/// The caller handles turns into a wall along a grid line.
///
/// Every other turn stays in open cells and can be cut short, so it never lies
/// on a shortest route. Continuing the ray of another tied predecessor costs as
/// much as such a turn. The straight ray must stay: it can win predecessor ties.
#[allow(clippy::too_many_arguments)]
#[inline]
fn relax_open_collinear_ray<W: BitWord>(
    node_u32: u32,
    pred_u32: u32,
    ax: usize,
    ay: usize,
    width: usize,
    height: usize,
    current_dist: f64,
    settled_cols: &[W],
    dist_table: &GridDistanceTable,
    dists: &mut [f64],
    preds: &mut [u32],
    frontier: &mut IndexedDijkstraHeap,
    stats: &mut DijkstraSearchStats,
    mut is_visible: impl FnMut(usize, usize) -> bool,
) {
    let stride = height + 1;
    let px = pred_u32 as usize / stride;
    let py = pred_u32 as usize % stride;
    let dx = ax as isize - px as isize;
    let dy = ay as isize - py as isize;
    let g = gcd_usize(dx.unsigned_abs(), dy.unsigned_abs()) as isize;
    let sx = dx / g;
    let sy = dy / g;
    let w_i = width as isize;
    let h_i = height as isize;
    let mut vx = ax as isize + sx;
    let mut vy = ay as isize + sy;
    while vx >= 0 && vx <= w_i && vy >= 0 && vy <= h_i {
        let bx = vx as usize;
        let by = vy as usize;
        if ((settled_cols[bx] >> by) & W::ONE) == W::ZERO {
            let neighbor = bx * stride + by;
            let d = dists[neighbor];
            let candidate = current_dist + dist_table.mirrored_row(ax.abs_diff(bx), ay)[by];
            if candidate - d <= RELATIVE_EPSILON * candidate
                && (candidate < d || node_u32 < preds[neighbor])
            {
                if !is_visible(bx, by) {
                    break;
                }
                dists[neighbor] = candidate;
                preds[neighbor] = node_u32;
                stats.relaxations += 1;
                frontier.push_or_decrease(neighbor, candidate.to_bits(), stats);
            }
        }
        vx += sx;
        vy += sy;
    }
}

/// Expands a vertex if a shortest route can leave it only straight ahead or
/// along a grid line inside a wall. Returns `false` if it needs its full row.
///
/// Must not run for the start, which has no predecessor, for searches that
/// report every relaxation, or beyond the size limit in `run_dijkstra_bit_cols`.
#[allow(clippy::too_many_arguments)]
#[inline]
fn try_relax_non_turning_vertex<W: BitWord>(
    node_u32: u32,
    pred_u32: u32,
    ax: usize,
    ay: usize,
    width: usize,
    height: usize,
    first_unsettled: usize,
    last_unsettled: usize,
    current_dist: f64,
    goal_dist: f64,
    blocked_fwd: &[W],
    non_open_cols: &[W],
    settled_cols: &[W],
    dist_table: &GridDistanceTable,
    dists: &mut [f64],
    preds: &mut [u32],
    frontier: &mut IndexedDijkstraHeap,
    stats: &mut DijkstraSearchStats,
    is_visible: impl FnMut(usize, usize) -> bool,
) -> bool {
    let stride = height + 1;
    let qmask = if ((non_open_cols[ax] >> ay) & W::ONE) == W::ZERO {
        0u8
    } else {
        quadrant_mask_from_cols(blocked_fwd, width, height, ax, ay)
    };
    if qmask == 0 {
        relax_open_collinear_ray(
            node_u32,
            pred_u32,
            ax,
            ay,
            width,
            height,
            current_dist,
            settled_cols,
            dist_table,
            dists,
            preds,
            frontier,
            stats,
            is_visible,
        );
        return true;
    }
    if qmask == 0b1111 {
        // Every sloped segment enters a blocked cell, so the two grid lines are
        // the whole visibility row.
        let (bx_lo, bx_hi, _) = column_reach_bounds(
            ax,
            width,
            first_unsettled,
            last_unsettled,
            current_dist,
            goal_dist,
            false,
        );
        if bx_lo <= bx_hi {
            relax_grid_line_horizontal(
                node_u32,
                ax,
                ay,
                bx_lo,
                bx_hi,
                stride,
                current_dist,
                settled_cols,
                dist_table,
                dists,
                preds,
                frontier,
                stats,
            );
        }
        relax_grid_line_vertical(
            node_u32,
            ax,
            ay,
            0,
            height,
            stride,
            current_dist,
            settled_cols,
            dist_table,
            dists,
            preds,
            frontier,
            stats,
        );
        return true;
    }
    let px = pred_u32 as usize / stride;
    let py = pred_u32 as usize % stride;
    // Flat walls to the west, east, north and south (bits NW 1, NE 2, SW 4, SE 8).
    // From the open side or along the wall, only the grid line into the wall can
    // be a turn. A route that comes out of the wall can turn anywhere, and so can
    // one at a corner or pinch: both need the full row.
    let flat_wall_handled = match qmask {
        0b0101 if px >= ax => {
            if ax > 0 {
                relax_grid_line_horizontal(
                    node_u32,
                    ax,
                    ay,
                    first_unsettled,
                    (ax - 1).min(last_unsettled),
                    stride,
                    current_dist,
                    settled_cols,
                    dist_table,
                    dists,
                    preds,
                    frontier,
                    stats,
                );
            }
            true
        }
        0b1010 if px <= ax => {
            if ax < width && ax < last_unsettled {
                relax_grid_line_horizontal(
                    node_u32,
                    ax,
                    ay,
                    (ax + 1).max(first_unsettled),
                    last_unsettled,
                    stride,
                    current_dist,
                    settled_cols,
                    dist_table,
                    dists,
                    preds,
                    frontier,
                    stats,
                );
            }
            true
        }
        0b0011 if py >= ay => {
            if ay > 0 {
                relax_grid_line_vertical(
                    node_u32,
                    ax,
                    ay,
                    0,
                    ay - 1,
                    stride,
                    current_dist,
                    settled_cols,
                    dist_table,
                    dists,
                    preds,
                    frontier,
                    stats,
                );
            }
            true
        }
        0b1100 if py <= ay => {
            if ay < height {
                relax_grid_line_vertical(
                    node_u32,
                    ax,
                    ay,
                    ay + 1,
                    height,
                    stride,
                    current_dist,
                    settled_cols,
                    dist_table,
                    dists,
                    preds,
                    frontier,
                    stats,
                );
            }
            true
        }
        _ => false,
    };
    if flat_wall_handled {
        relax_open_collinear_ray(
            node_u32,
            pred_u32,
            ax,
            ay,
            width,
            height,
            current_dist,
            settled_cols,
            dist_table,
            dists,
            preds,
            frontier,
            stats,
            is_visible,
        );
        return true;
    }
    false
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn relax_row_columns<W: BitWord>(
    node_u32: u32,
    ax: usize,
    ay: usize,
    stride: usize,
    current_dist: f64,
    bx_lo: usize,
    bx_hi: usize,
    row: &[W],
    settled_cols: &[W],
    dist_table: &GridDistanceTable,
    dists: &mut [f64],
    preds: &mut [u32],
    frontier: &mut IndexedDijkstraHeap,
    stats: &mut DijkstraSearchStats,
) {
    for bx in bx_lo..=bx_hi {
        let active = row[bx] & !settled_cols[bx];
        if active == W::ZERO {
            continue;
        }
        let dist_row = dist_table.mirrored_row(ax.abs_diff(bx), ay);
        let col_base = bx * stride;
        let col_dists = &mut dists[col_base..col_base + stride];
        let col_preds = &mut preds[col_base..col_base + stride];
        active.for_each_bit(|by| {
            let d = col_dists[by];
            let candidate = current_dist + dist_row[by];
            if candidate - d > RELATIVE_EPSILON * candidate {
                return;
            }
            if candidate < d || node_u32 < col_preds[by] {
                col_dists[by] = candidate;
                col_preds[by] = node_u32;
                stats.relaxations += 1;
                frontier.push_or_decrease(col_base + by, candidate.to_bits(), stats);
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn run_dijkstra_bit_cols<W: BitWord>(
    masks: &[W],
    blocked_fwd: &[W],
    non_open_cols: &[W],
    dist_table: &GridDistanceTable,
    width: usize,
    height: usize,
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    track_stale: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    let stride = height + 1;
    let cols = width + 1;
    let node_count = cols * stride;
    let all_y = W::low_mask(stride);
    // Cutting a turn short must save more than the `RELATIVE_EPSILON` tie
    // tolerance. The smallest saving shrinks as segments grow, so larger grids
    // relax every turn.
    let prune_open = !track_stale && width <= 256 && height < 128;

    let mut dists = vec![f64::INFINITY; node_count];
    let mut preds = vec![NO_PREDECESSOR_U32; node_count];
    // Outer columns whose vertices are all settled drop out of every later scan.
    let mut settled_cols = vec![W::ZERO; cols];
    let mut first_unsettled = 0usize;
    let mut last_unsettled = width;
    dists[start_index] = 0.0;

    let mut frontier = IndexedDijkstraHeap::new(node_count, track_stale);
    frontier.push_or_decrease(start_index, 0.0_f64.to_bits(), stats);

    while let Some(current) = frontier.pop() {
        let node = current.node as usize;
        let current_dist = dists[node];
        dists[node] = f64::NEG_INFINITY;
        let ax = node / stride;
        let ay = node % stride;
        settled_cols[ax] |= W::ONE << ay;
        if settled_cols[ax] == all_y {
            while first_unsettled <= last_unsettled && settled_cols[first_unsettled] == all_y {
                first_unsettled += 1;
            }
            while last_unsettled > first_unsettled && settled_cols[last_unsettled] == all_y {
                last_unsettled -= 1;
            }
        }
        stats.settled_nodes += 1;
        if node == goal_index {
            stats.stale_pops += frontier.count_stale_before(current);
            return Ok(Some(finish_predecessors(&preds)));
        }

        if let Err(reason) = watch.check(stats.settled_nodes) {
            stats.stale_pops += frontier.count_stale_before(current);
            return Err(reason);
        }

        if first_unsettled > last_unsettled {
            continue;
        }
        let row = &masks[node * cols..(node + 1) * cols];
        if prune_open
            && node != start_index
            && try_relax_non_turning_vertex(
                current.node,
                preds[node],
                ax,
                ay,
                width,
                height,
                first_unsettled,
                last_unsettled,
                current_dist,
                dists[goal_index],
                blocked_fwd,
                non_open_cols,
                &settled_cols,
                dist_table,
                &mut dists,
                &mut preds,
                &mut frontier,
                stats,
                |bx, by| ((row[bx] >> by) & W::ONE) != W::ZERO,
            )
        {
            continue;
        }
        let (bx_lo, bx_hi, _) = column_reach_bounds(
            ax,
            width,
            first_unsettled,
            last_unsettled,
            current_dist,
            dists[goal_index],
            track_stale,
        );
        if bx_lo > bx_hi {
            continue;
        }
        relax_row_columns(
            current.node,
            ax,
            ay,
            stride,
            current_dist,
            bx_lo,
            bx_hi,
            row,
            &settled_cols,
            dist_table,
            &mut dists,
            &mut preds,
            &mut frontier,
            stats,
        );
    }

    stats.stale_pops += frontier.count_all_stale();
    Ok(None)
}

/// Dijkstra that computes a vertex's visibility row only when it expands it.
///
/// Counting accepted edges needs every row. With `collect_build_diagnostics`,
/// the rows of vertices that were never expanded are therefore computed after
/// the search ends, even when the budget ran out.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_dijkstra_shadowcast(
    grid: &Grid,
    shadowcast: &ShadowcastGrid,
    width: usize,
    height: usize,
    start_index: usize,
    goal_index: usize,
    build_stats: &mut VisibilityGraphBuildStats,
    search_stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    collect_build_diagnostics: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    match shadowcast {
        ShadowcastGrid::U64(cols) => run_dijkstra_shadowcast_typed(
            grid,
            cols,
            width,
            height,
            start_index,
            goal_index,
            build_stats,
            search_stats,
            watch,
            collect_build_diagnostics,
        ),
        ShadowcastGrid::U128(cols) => run_dijkstra_shadowcast_typed(
            grid,
            cols,
            width,
            height,
            start_index,
            goal_index,
            build_stats,
            search_stats,
            watch,
            collect_build_diagnostics,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn run_dijkstra_shadowcast_typed<W: BitWord>(
    grid: &Grid,
    shadow: &ShadowcastColumns<W>,
    width: usize,
    height: usize,
    start_index: usize,
    goal_index: usize,
    build_stats: &mut VisibilityGraphBuildStats,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    collect_build_diagnostics: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    let stride = height + 1;
    let cols = width + 1;
    let node_count = cols * stride;
    let all_y = shadow.all_y_mask();
    build_stats.visibility_checks += node_count * (node_count - 1) / 2;
    // Same size limit as in `run_dijkstra_bit_cols`.
    let prune_open = !collect_build_diagnostics && width <= 256 && height < 128;
    let non_open_cols = if prune_open {
        shadow.non_open_cols()
    } else {
        Vec::new()
    };

    let dist_table = GridDistanceTable::new(width, height);
    let mut dists = vec![f64::INFINITY; node_count];
    let mut preds = vec![NO_PREDECESSOR_U32; node_count];
    let mut settled_cols = vec![W::ZERO; cols];
    let mut counted_cols = if collect_build_diagnostics {
        vec![W::ZERO; cols]
    } else {
        Vec::new()
    };
    let mut first_unsettled = 0usize;
    let mut last_unsettled = width;
    let mut row_vis = vec![W::ZERO; cols];
    let mut stack = Vec::with_capacity(64);
    let mut total_directed_edges = 0usize;
    dists[start_index] = 0.0;

    let mut frontier = IndexedDijkstraHeap::new(node_count, collect_build_diagnostics);
    frontier.push_or_decrease(start_index, 0.0_f64.to_bits(), stats);

    let finish_edge_count =
        |counted: &[W], stack: &mut Vec<ShadowCone>, row_vis: &mut [W], mut total: usize| {
            for (x, &mask) in counted.iter().enumerate() {
                let mut missing = all_y & !mask;
                while missing != W::ZERO {
                    let y = missing.trailing_zeros();
                    missing = missing.clear_lowest_bit();
                    shadow.fill_visibility_row(x, y, 0, width, height, stack, row_vis);
                    for &word in row_vis.iter() {
                        total += word.count_ones();
                    }
                }
            }
            total / 2
        };

    while let Some(current) = frontier.pop() {
        let node = current.node as usize;
        let current_dist = dists[node];
        dists[node] = f64::NEG_INFINITY;
        let ax = node / stride;
        let ay = node % stride;
        settled_cols[ax] |= W::ONE << ay;
        if settled_cols[ax] == all_y {
            while first_unsettled <= last_unsettled && settled_cols[first_unsettled] == all_y {
                first_unsettled += 1;
            }
            while last_unsettled > first_unsettled && settled_cols[last_unsettled] == all_y {
                last_unsettled -= 1;
            }
        }
        stats.settled_nodes += 1;
        if node == goal_index {
            stats.stale_pops += frontier.count_stale_before(current);
            if collect_build_diagnostics {
                build_stats.accepted_undirected_edges += finish_edge_count(
                    &counted_cols,
                    &mut stack,
                    &mut row_vis,
                    total_directed_edges,
                );
            }
            return Ok(Some(finish_predecessors(&preds)));
        }

        if let Err(reason) = watch.check(stats.settled_nodes) {
            stats.stale_pops += frontier.count_stale_before(current);
            if collect_build_diagnostics {
                build_stats.accepted_undirected_edges += finish_edge_count(
                    &counted_cols,
                    &mut stack,
                    &mut row_vis,
                    total_directed_edges,
                );
            }
            return Err(reason);
        }

        if collect_build_diagnostics {
            shadow.fill_visibility_row(ax, ay, 0, width, height, &mut stack, &mut row_vis);
            counted_cols[ax] |= W::ONE << ay;
            for &word in &row_vis {
                total_directed_edges += word.count_ones();
            }
            if first_unsettled <= last_unsettled {
                relax_row_columns(
                    current.node,
                    ax,
                    ay,
                    stride,
                    current_dist,
                    first_unsettled,
                    last_unsettled,
                    &row_vis,
                    &settled_cols,
                    &dist_table,
                    &mut dists,
                    &mut preds,
                    &mut frontier,
                    stats,
                );
            }
        } else {
            if first_unsettled > last_unsettled {
                continue;
            }
            if prune_open && node != start_index {
                let from = Point2::new(ax as f64, ay as f64);
                if try_relax_non_turning_vertex(
                    current.node,
                    preds[node],
                    ax,
                    ay,
                    width,
                    height,
                    first_unsettled,
                    last_unsettled,
                    current_dist,
                    dists[goal_index],
                    shadow.blocked_fwd(),
                    &non_open_cols,
                    &settled_cols,
                    &dist_table,
                    &mut dists,
                    &mut preds,
                    &mut frontier,
                    stats,
                    |bx, by| vertex_segment_is_legal(grid, from, Point2::new(bx as f64, by as f64)),
                ) {
                    continue;
                }
            }
            let (bx_lo, bx_hi, reach) = column_reach_bounds(
                ax,
                width,
                first_unsettled,
                last_unsettled,
                current_dist,
                dists[goal_index],
                false,
            );
            if bx_lo > bx_hi {
                continue;
            }
            let max_dy_reach = reach.min(height);
            shadow.fill_visibility_row(
                ax,
                ay,
                bx_lo,
                bx_hi,
                max_dy_reach,
                &mut stack,
                &mut row_vis,
            );
            relax_row_columns(
                current.node,
                ax,
                ay,
                stride,
                current_dist,
                bx_lo,
                bx_hi,
                &row_vis,
                &settled_cols,
                &dist_table,
                &mut dists,
                &mut preds,
                &mut frontier,
                stats,
            );
        }
    }

    stats.stale_pops += frontier.count_all_stale();
    if collect_build_diagnostics {
        build_stats.accepted_undirected_edges += finish_edge_count(
            &counted_cols,
            &mut stack,
            &mut row_vis,
            total_directed_edges,
        );
    }
    Ok(None)
}

/// Dijkstra for grids without blocked cells, where every vertex sees every other.
/// Tests no segment, so the caller must rule out blocked cells first.
pub(crate) fn run_dijkstra_complete(
    width: usize,
    height: usize,
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    track_stale: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    let stride = height + 1;
    let node_count = (width + 1) * stride;
    let dist_table = GridDistanceTable::new(width, height);

    let mut dists = vec![f64::INFINITY; node_count];
    let mut preds = vec![NO_PREDECESSOR_U32; node_count];
    dists[start_index] = 0.0;

    let mut frontier = IndexedDijkstraHeap::new(node_count, track_stale);
    frontier.push_or_decrease(start_index, 0.0_f64.to_bits(), stats);

    while let Some(current) = frontier.pop() {
        let node = current.node as usize;
        let current_dist = dists[node];
        dists[node] = f64::NEG_INFINITY;
        stats.settled_nodes += 1;
        if node == goal_index {
            stats.stale_pops += frontier.count_stale_before(current);
            return Ok(Some(finish_predecessors(&preds)));
        }

        if let Err(reason) = watch.check(stats.settled_nodes) {
            stats.stale_pops += frontier.count_stale_before(current);
            return Err(reason);
        }

        let node_u32 = current.node;
        let ax = node / stride;
        let ay = node % stride;
        let (bx_lo, bx_hi, _) = column_reach_bounds(
            ax,
            width,
            0,
            width,
            current_dist,
            dists[goal_index],
            track_stale,
        );
        for bx in bx_lo..=bx_hi {
            let dist_row = dist_table.mirrored_row(ax.abs_diff(bx), ay);
            let col_base = bx * stride;
            let col_dists = &mut dists[col_base..col_base + stride];
            let col_preds = &mut preds[col_base..col_base + stride];
            for by in 0..stride {
                let d = col_dists[by];
                let candidate = current_dist + dist_row[by];
                if candidate - d > RELATIVE_EPSILON * candidate {
                    continue;
                }
                if candidate < d || node_u32 < col_preds[by] {
                    col_dists[by] = candidate;
                    col_preds[by] = node_u32;
                    stats.relaxations += 1;
                    frontier.push_or_decrease(col_base + by, candidate.to_bits(), stats);
                }
            }
        }
    }

    stats.stale_pops += frontier.count_all_stale();
    Ok(None)
}

/// Dijkstra for obstructed grids beyond the limits of [`ShadowcastGrid::new`].
///
/// Traces a segment only if it would lower the neighbor's cost or win a
/// predecessor tie. It cannot count accepted edges, so diagnostic searches use
/// [`build_visibility_adjacency`] instead.
pub(crate) fn run_dijkstra_lazy_scalar(
    grid: &Grid,
    nodes: &[Point2],
    start_index: usize,
    goal_index: usize,
    stats: &mut DijkstraSearchStats,
    watch: &BudgetWatch,
    track_stale: bool,
) -> Result<Option<Vec<usize>>, BudgetExhausted> {
    let width = grid.width();
    let height = grid.height();
    let stride = height + 1;
    let node_count = nodes.len();
    let exact_lattice = node_count == (width + 1) * stride;
    let dist_table = exact_lattice.then(|| GridDistanceTable::new(width, height));

    let mut dists = vec![f64::INFINITY; node_count];
    let mut preds = vec![NO_PREDECESSOR_U32; node_count];
    dists[start_index] = 0.0;

    let mut frontier = IndexedDijkstraHeap::new(node_count, track_stale);
    frontier.push_or_decrease(start_index, 0.0_f64.to_bits(), stats);

    while let Some(current) = frontier.pop() {
        let node = current.node as usize;
        let current_dist = dists[node];
        dists[node] = f64::NEG_INFINITY;
        stats.settled_nodes += 1;
        if node == goal_index {
            stats.stale_pops += frontier.count_stale_before(current);
            return Ok(Some(finish_predecessors(&preds)));
        }

        if let Err(reason) = watch.check(stats.settled_nodes) {
            stats.stale_pops += frontier.count_stale_before(current);
            return Err(reason);
        }

        let node_u32 = current.node;
        let from = nodes[node];
        if let Some(ref table) = dist_table {
            let ax = node / stride;
            let ay = node % stride;
            for bx in 0..=width {
                let dist_row = table.mirrored_row(ax.abs_diff(bx), ay);
                let col_base = bx * stride;
                for (by, &weight) in dist_row.iter().enumerate() {
                    let neighbor = col_base + by;
                    let d = dists[neighbor];
                    let candidate = current_dist + weight;
                    if candidate - d > RELATIVE_EPSILON * candidate {
                        continue;
                    }
                    if !(candidate < d || node_u32 < preds[neighbor])
                        || !vertex_segment_is_legal(grid, from, nodes[neighbor])
                    {
                        continue;
                    }
                    dists[neighbor] = candidate;
                    preds[neighbor] = node_u32;
                    stats.relaxations += 1;
                    frontier.push_or_decrease(neighbor, candidate.to_bits(), stats);
                }
            }
        } else {
            for (neighbor, &to) in nodes.iter().enumerate() {
                let d = dists[neighbor];
                let weight = from.distance_to(to);
                let candidate = current_dist + weight;
                if candidate - d > RELATIVE_EPSILON * candidate {
                    continue;
                }
                if !(candidate < d || node_u32 < preds[neighbor])
                    || !vertex_segment_is_legal(grid, from, to)
                {
                    continue;
                }
                dists[neighbor] = candidate;
                preds[neighbor] = node_u32;
                stats.relaxations += 1;
                frontier.push_or_decrease(neighbor, candidate.to_bits(), stats);
            }
        }
    }

    stats.stale_pops += frontier.count_all_stale();
    Ok(None)
}

/// Walks `predecessors` from `goal_index` back to the start and returns the vertex path.
pub(crate) fn reconstruct_path(
    nodes: &[Point2],
    predecessors: &[usize],
    goal_index: usize,
) -> Vec<Point2> {
    let mut path = vec![nodes[goal_index]];
    let mut current = goal_index;
    while predecessors[current] != NO_PREDECESSOR {
        current = predecessors[current];
        path.push(nodes[current]);
    }
    path.reverse();
    path
}

/// Drops intermediate collinear vertices when every simplified segment stays legal.
///
/// Two legal segments can meet at a diagonal pinch that a single segment may
/// not cross. If any shortcut fails `segment_legal`, keep the original path.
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

fn are_collinear(a: Point2, b: Point2, c: Point2) -> bool {
    let abx = b.x - a.x;
    let aby = b.y - a.y;
    let bcx = c.x - b.x;
    let bcy = c.y - b.y;
    (abx * bcy - aby * bcx).abs() <= 1e-12
}
