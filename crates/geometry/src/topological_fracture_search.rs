//! Exact polygonal pathfinder using topological fracture search (TFS).
//!
//! # Surface
//!
//! Online [`crate::continuous::PolygonPathfinder`] alternative to the visibility
//! graph. It searches candidate paths before settling scene vertices. A **taut**
//! candidate can still cross obstacles. The best-first search resolves collisions
//! on demand:
//!
//! 1. Start with the straight segment from start to goal.
//! 2. **Fracture** the first blocked segment around an obstacle. Try both
//!    directions along its boundary and shortcut each chain where visible.
//! 3. Queue each distinct taut path once, cheapest first. Use the first legal
//!    detour as an upper bound, then settle the goal in the visibility graph.
//!
//! # Cost and behavior
//!
//! **Cost model**: Euclidean length of the taut polyline. **Exactness**: same
//! free-space contract as [`crate::visibility_graph::VisibilityGraph`]. A clear
//! direct segment needs no proof search. For blocked segments, both phases
//! share one expansion count and deadline.
//!
//! Use [`TopologicalFractureSearch::inspect`] for expansion counters
//! (keep/revert); plain [`PolygonPathfinder::search`] stays lean.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

use crate::continuous::{PolygonPath, PolygonPathfinder, PolygonSearchResult};
use crate::polygonal::{Point2, Polygon, PolygonScene, PolygonSearchRequest};
use crate::spatial::BoundsTree;

const EPSILON: f64 = 1e-9;
const VISIBILITY_CACHE_CLEAR_THRESHOLD: usize = 4096;
// Fracture paths can proliferate or cycle around a sealed passage. After a
// short search, prove the answer without a bound rather than exhausting them.
const FRACTURE_POP_LIMIT: usize = 8;

/// Word-at-a-time hasher for keys made of coordinate bits. It does not resist chosen
/// keys. The maps are never iterated, so hash order cannot affect a result.
#[derive(Default)]
struct FastHasher(u64);

impl Hasher for FastHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let (chunks, rem) = bytes.as_chunks::<8>();
        for &chunk in chunks {
            self.write_u64(u64::from_ne_bytes(chunk));
        }
        if !rem.is_empty() {
            let mut tail = 0u64;
            for (i, &byte) in rem.iter().enumerate() {
                tail |= u64::from(byte) << (i * 8);
            }
            self.write_u64(tail);
        }
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    #[inline]
    fn write_usize(&mut self, value: usize) {
        self.write_u64(value as u64);
    }
}

type FastHashMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
type FastHashSet<T> = HashSet<T, BuildHasherDefault<FastHasher>>;

/// Online exact continuous pathfinder via topological fracture search.
///
/// Each query owns its frontier and caches; nothing persists between queries.
/// Endpoints that fail [`PolygonScene::is_walkable`] produce typed errors. A
/// subsequent failure of [`PolygonScene::validate`], including a sealed endpoint,
/// yields `NoPath`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TopologicalFractureSearch;

/// Expansion counters collected only by [`TopologicalFractureSearch::inspect`].
///
/// Compare search work on the same scene, not elapsed time or heap bytes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TfsDiagnostics {
    /// Fracture pops plus settled visibility vertices, including the solution.
    pub visited_nodes: usize,
    /// Times an obstructed taut path was fractured against an obstacle.
    pub fractures: usize,
    /// Child candidates produced by fracture (before visited-set filtering). A
    /// chain of one vertex counts once per direction.
    pub children_generated: usize,
    /// Children inserted into the frontier (new taut path keys only).
    pub children_admitted: usize,
    /// Largest anchor count before tautening among candidates admitted to the frontier.
    pub max_anchors: usize,
    /// Peak taut polyline vertex count observed on any node.
    pub max_taut_len: usize,
    /// Peak fracture heap size, excluding the visibility proof.
    pub peak_frontier_len: usize,
    /// Peak fracture frontier size plus visited path keys, excluding the proof,
    /// shortcut cache and scratch space. Stays zero on budget exhaustion.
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
        let execution = search_impl::<true, true>(scene, request);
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
        search_impl::<false, true>(scene, request).result
    }
}

/// Only the private unseeded proof comparison needs a raw candidate.
pub(super) fn unproven_path(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
) -> Option<PolygonPath> {
    search_impl::<false, false>(scene, request)
        .result
        .ok()?
        .path()
        .cloned()
}

struct SearchExecution {
    result: PolygonSearchResult,
    diagnostics: TfsDiagnostics,
}

fn search_impl<const TRACK: bool, const PROVE: bool>(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
) -> SearchExecution {
    let mut diagnostics = TfsDiagnostics::default();

    let Ok(index) = scene.validate_static_and_index() else {
        return SearchExecution {
            result: crate::continuous::not_found(0),
            diagnostics,
        };
    };
    if !scene.point_is_traversable_with(request.start, index.as_ref())
        || !scene.point_is_traversable_with(request.goal, index.as_ref())
    {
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

    let mut parameters = Vec::new();
    // Both endpoints are traversable, so an interior test decides the direct segment.
    // If it is blocked, the status also names the obstacle for the first fracture.
    let direct_status = segment_interior_collision(
        scene,
        request.start,
        request.goal,
        index.as_ref(),
        &mut parameters,
    );
    if direct_status == SEG_WALKABLE {
        let cost = request.start.distance_to(request.goal);
        let result = crate::continuous::found(
            PolygonPath::from_points_with_cost(vec![request.start, request.goal], cost)
                .expect("polygon path contains at least one point"),
            1,
        );
        if TRACK {
            diagnostics.visited_nodes = 1;
            diagnostics.max_anchors = 2;
            diagnostics.max_taut_len = 2;
            diagnostics.peak_frontier_len = 1;
            diagnostics.memory_proxy = 2;
        }
        return SearchExecution {
            result,
            diagnostics,
        };
    }

    let root = FractureNode::new(2, vec![request.start, request.goal]);
    let mut frontier = BinaryHeap::from([root]);
    let mut visited = FastHashSet::default();
    visited.insert(path_key(frontier.peek().expect("root node").taut_path()));
    let mut ctx = QueryContext::new(scene, request.start, request.goal, index, parameters);
    ctx.visibility
        .insert(segment_key(request.start, request.goal), direct_status);
    let mut key_buf = Vec::new();
    let mut anchors_buf = Vec::new();
    let mut exits_buf = Vec::new();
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

    let mut incumbent = None;
    while let Some(node) = frontier.pop() {
        visited_nodes += 1;
        if TRACK {
            diagnostics.visited_nodes = visited_nodes;
            diagnostics.max_anchors = diagnostics.max_anchors.max(node.anchor_count);
            diagnostics.max_taut_len = diagnostics.max_taut_len.max(node.taut_path.len());
        }

        if let Err(reason) = watch.check(visited_nodes) {
            return SearchExecution {
                result: Err(crate::continuous::budget_error(reason)),
                diagnostics,
            };
        }

        let collision = first_collision(&mut ctx, node.taut_path());
        if matches!(collision, Collision::Clear) {
            // A shortcut can erase a corner needed by a better route. Also,
            // epsilon deduplication may have replaced the goal with a corner.
            if node.taut_path.last() == Some(&request.goal) && node.cost.is_finite() {
                incumbent = PolygonPath::from_points_with_cost(node.taut_path, node.cost).ok();
            }
            break;
        }
        if visited_nodes >= FRACTURE_POP_LIMIT {
            break;
        }
        let Collision::Fracture(segment_index, obstacle_index) = collision else {
            continue;
        };
        if TRACK {
            diagnostics.fractures += 1;
        }

        fracture_node::<TRACK>(
            &mut ctx,
            &node,
            segment_index,
            obstacle_index,
            &mut anchors_buf,
            &mut exits_buf,
            |anchor_count, taut_path| {
                if TRACK {
                    diagnostics.children_generated += 1;
                }
                // Siblings reuse the anchor buffer. Check membership using a scratch
                // key and copy only when the frontier needs to retain a new path.
                fill_path_key(taut_path, &mut key_buf);
                if !visited.contains(key_buf.as_slice()) {
                    visited.insert(key_buf.clone());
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

    if !PROVE {
        return SearchExecution {
            result: match incumbent {
                Some(path) => crate::continuous::found(path, visited_nodes),
                None => crate::continuous::not_found(visited_nodes),
            },
            diagnostics,
        };
    }
    let memory_proxy = diagnostics.peak_frontier_len + visited.len();
    let index = ctx.index.take();
    drop((ctx, frontier, visited));
    let result = crate::visibility_graph::shortest_path_lazy(
        scene,
        request,
        index.as_ref(),
        watch,
        &mut visited_nodes,
        incumbent,
    );
    if TRACK {
        diagnostics.visited_nodes = visited_nodes;
        if result.is_ok() {
            diagnostics.memory_proxy = memory_proxy;
        }
    }
    SearchExecution {
        result,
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

// A segment status is the lowest index of a blocking obstacle or one of these two.
// `SEG_BLOCKED_OTHER` means blocked with no obstacle to fracture: a sealed endpoint,
// or an interpolated point outside the world.
const SEG_WALKABLE: u32 = u32::MAX;
const SEG_BLOCKED_OTHER: u32 = u32::MAX - 1;

/// Scene, scratch space and caches of one query. Cached values depend only on the
/// scene and the key's exact coordinate bits, so clearing a cache only costs work.
struct QueryContext<'a> {
    scene: &'a PolygonScene,
    // The endpoints are validated before the search and never tested again.
    start_key: [u64; 2],
    goal_key: [u64; 2],
    index: Option<BoundsTree>,
    point_traversable: FastHashMap<[u64; 2], bool>,
    // Off for the smallest scenes, which test each point directly.
    cache_points: bool,
    // Segment statuses, keyed by direction.
    visibility: FastHashMap<[u64; 4], u32>,
    parameters: Vec<f64>,
}

impl<'a> QueryContext<'a> {
    fn new(
        scene: &'a PolygonScene,
        start: Point2,
        goal: Point2,
        index: Option<BoundsTree>,
        parameters: Vec<f64>,
    ) -> Self {
        let cache_points = scene.obstacles.len() >= 4;

        Self {
            scene,
            start_key: point_key(start),
            goal_key: point_key(goal),
            index,
            point_traversable: FastHashMap::default(),
            cache_points,
            visibility: FastHashMap::default(),
            parameters,
        }
    }

    #[inline]
    fn is_point_traversable(&mut self, point: Point2) -> bool {
        let key = point_key(point);
        if key == self.start_key || key == self.goal_key {
            return true;
        }
        if !self.cache_points {
            return self
                .scene
                .point_is_traversable_with(point, self.index.as_ref());
        }
        if let Some(&cached) = self.point_traversable.get(&key) {
            return cached;
        }
        let result = self
            .scene
            .point_is_traversable_with(point, self.index.as_ref());
        self.point_traversable.insert(key, result);
        result
    }

    fn segment_status(&mut self, a: Point2, b: Point2) -> u32 {
        let key = segment_key(a, b);
        if let Some(&cached) = self.visibility.get(&key) {
            return cached;
        }
        let endpoints_ok = self.is_point_traversable(a) && self.is_point_traversable(b);
        let mut status =
            segment_interior_collision(self.scene, a, b, self.index.as_ref(), &mut self.parameters);
        if !endpoints_ok && status == SEG_WALKABLE {
            status = SEG_BLOCKED_OTHER;
        }
        self.visibility.insert(key, status);
        status
    }

    #[inline]
    fn segment_is_walkable(&mut self, a: Point2, b: Point2) -> bool {
        self.segment_status(a, b) == SEG_WALKABLE
    }
}

/// Returns the segment status without testing the endpoints. Every branch reports the
/// lowest blocking index, because the fractured obstacle decides which children enter
/// the frontier.
fn segment_interior_collision(
    scene: &PolygonScene,
    start: Point2,
    end: Point2,
    index: Option<&BoundsTree>,
    parameters: &mut Vec<f64>,
) -> u32 {
    let mut status = SEG_WALKABLE;
    for point in scene.segment_samples(start, end, parameters, index) {
        if !scene.world_bounds.contains(point) {
            status = status.min(SEG_BLOCKED_OTHER);
        } else if let Some(i) = scene.blocking_obstacle(point, index) {
            status = status.min(i as u32);
            if status == 0 {
                return status;
            }
        }
    }
    scene
        .first_crossing(start, end, index, status as usize)
        .map_or(status, |i| i as u32)
}

#[inline]
fn point_key(point: Point2) -> [u64; 2] {
    [point.x.to_bits(), point.y.to_bits()]
}

fn fracture_node<const TRACK: bool>(
    ctx: &mut QueryContext<'_>,
    node: &FractureNode,
    segment_index: usize,
    obstacle_index: usize,
    anchors: &mut Vec<Point2>,
    exits: &mut Vec<usize>,
    mut emit: impl FnMut(usize, &[Point2]),
) {
    let start = node.taut_path()[segment_index];
    let goal = node.taut_path()[segment_index + 1];
    let parent_end = *node
        .taut_path()
        .last()
        .expect("a fractured path has a segment");
    let obstacle = &ctx.scene.obstacles[obstacle_index];
    let vertices = obstacle.vertices();

    // Statuses carry over between fractures. Clearing only here bounds the cache and
    // keeps the entries that sibling chains of one fracture share.
    if ctx.visibility.len() > VISIBILITY_CACHE_CLEAR_THRESHOLD {
        ctx.visibility.clear();
    }

    // All entries share the same exits. Test only the fractured obstacle here:
    // a collision with another obstacle can be resolved by a later fracture.
    let mut exits_computed = false;
    for (start_vertex_index, &branch_start) in vertices.iter().enumerate() {
        if segment_collides_obstacle(ctx, start, branch_start, obstacle) {
            continue;
        }

        if !exits_computed {
            exits.clear();
            for (i, &v) in vertices.iter().enumerate() {
                if !segment_collides_obstacle(ctx, v, goal, obstacle) {
                    exits.push(i);
                }
            }
            exits_computed = true;
        }
        for &goal_vertex_index in exits.iter() {
            // Both directions give the same chain of one vertex. Tracking emits it twice
            // so that `children_generated` still counts each direction.
            if start_vertex_index == goal_vertex_index {
                anchors.clear();
                anchors.reserve(node.taut_path.len() + 1);
                anchors.extend_from_slice(&node.taut_path()[..=segment_index]);
                push_unique_point(anchors, vertices[start_vertex_index]);
                for &point in &node.taut_path()[(segment_index + 1)..] {
                    push_unique_point(anchors, point);
                }

                let anchor_count = anchors.len();
                tauten_path(anchors, parent_end, &mut |a, b| {
                    ctx.segment_is_walkable(a, b)
                });
                emit(anchor_count, anchors);
                if TRACK {
                    emit(anchor_count, anchors);
                }
                continue;
            }
            for forward in [true, false] {
                anchors.clear();
                anchors.reserve(node.taut_path.len() + vertices.len());
                anchors.extend_from_slice(&node.taut_path()[..=segment_index]);
                append_chain(
                    anchors,
                    vertices,
                    start_vertex_index,
                    goal_vertex_index,
                    forward,
                );
                for &point in &node.taut_path()[(segment_index + 1)..] {
                    push_unique_point(anchors, point);
                }

                let anchor_count = anchors.len();
                tauten_path(anchors, parent_end, &mut |a, b| {
                    ctx.segment_is_walkable(a, b)
                });
                emit(anchor_count, anchors);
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

enum Collision {
    Clear,
    Blocked,
    Fracture(usize, usize),
}

fn first_collision(ctx: &mut QueryContext<'_>, path: &[Point2]) -> Collision {
    let mut result = Collision::Clear;
    for (segment_index, pair) in path.windows(2).enumerate() {
        let status = ctx.segment_status(pair[0], pair[1]);
        if status == SEG_WALKABLE {
            continue;
        }
        // A later sealed edge may name an obstacle we can still fracture.
        if status < SEG_BLOCKED_OTHER {
            return Collision::Fracture(segment_index, status as usize);
        }
        result = Collision::Blocked;
    }

    result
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
    ctx: &mut QueryContext<'_>,
    start: Point2,
    end: Point2,
    obstacle: &Polygon,
) -> bool {
    let blocks = |point| obstacle.blocks_point(point, Some(ctx.scene.world_bounds));
    blocks(start)
        || blocks(end)
        || ctx
            .scene
            .segment_samples(start, end, &mut ctx.parameters, ctx.index.as_ref())
            .any(blocks)
        || obstacle.vetoes_segment(start, end, ctx.scene.world_bounds)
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

fn fill_path_key(path: &[Point2], out: &mut Vec<(u64, u64)>) {
    out.clear();
    out.extend(
        path.iter()
            .map(|point| (point.x.to_bits(), point.y.to_bits())),
    );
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
