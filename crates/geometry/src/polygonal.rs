//! Polygon obstacle scenes and free-space predicates for the polygonal lane.
//!
//! Substrate shared by online [`crate::continuous::PolygonPathfinder`] solvers
//! and source-rooted prepared maps: a [`WorldBounds`] rectangle, simple
//! [`Polygon`] obstacle rings, and walkability / segment legality under a
//! geometry epsilon. **Free space** is the closed world rectangle minus strict
//! obstacle interiors; points on sealed world-boundary edges (obstacle edges
//! collinear with the world frame) are non-traversable for endpoints and
//! segments. Embedded public packs and oracle adapters remain in the facade.
//!
//! # Contract
//!
//! Build a [`PolygonScene`] from a validated [`WorldBounds`] and disjoint
//! [`Polygon`] obstacles, then use its walkability predicates as the shared
//! legality rule for online solvers and prepared maps. This module owns runtime
//! geometry only; embedded public packs are a facade concern.
//!
//! Segment legality requires a directed walk over the merged contacts of all
//! obstacles. Reversing a near-graze can still change the answer. A merge
//! cannot excuse physical contact with a sealed edge or a crossing of an
//! obstacle's uncovered interior; see [`PolygonScene::segment_is_walkable`].

mod crossing;

use crate::spatial::{BoundsTree, ring_bounds};

const EPSILON: f64 = 1e-9;

/// Continuous 2D point in polygon-scene coordinates (not grid cells).
pub use condor_core::Point2;

/// Axis-aligned rectangular world extent that bounds a [`PolygonScene`].
///
/// Free space is the closed rectangle minus obstacle interiors. Constructors
/// do not enforce `min < max`; call [`WorldBounds::validate`] before search
/// setup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    /// Inclusive lower-left corner of the axis-aligned world rectangle.
    pub min: Point2,
    /// Inclusive upper-right corner of the axis-aligned world rectangle.
    pub max: Point2,
}

/// Static geometry or endpoint validation failure for polygonal scenes.
///
/// Variants describe invariants required before online search or prepared-map
/// preprocess.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PolygonValidationError {
    /// `min` is not strictly less than `max` on both axes (zero or negative area).
    #[error("polygon scene world bounds must have positive area")]
    InvalidWorldBounds,
    /// Obstacle ring has fewer than three vertices.
    #[error("polygon obstacle {obstacle_index} must have at least three vertices (found {actual})")]
    TooFewVertices {
        /// Index into [`PolygonScene::obstacles`].
        obstacle_index: usize,
        /// Observed vertex count.
        actual: usize,
    },
    /// Two vertices of the same obstacle coincide within geometry epsilon.
    #[error(
        "polygon obstacle {obstacle_index} repeats vertices {first_vertex_index} and {second_vertex_index}"
    )]
    DuplicateVertices {
        /// Index into [`PolygonScene::obstacles`].
        obstacle_index: usize,
        /// First repeated vertex index.
        first_vertex_index: usize,
        /// Second repeated vertex index.
        second_vertex_index: usize,
    },
    /// Obstacle has near-zero signed area (degenerate ring).
    #[error("polygon obstacle {obstacle_index} must have non-zero area")]
    ZeroArea {
        /// Index into [`PolygonScene::obstacles`].
        obstacle_index: usize,
    },
    /// Obstacle vertex lies outside the inclusive world rectangle.
    #[error(
        "polygon obstacle {obstacle_index} vertex {vertex_index} {vertex:?} must stay inside world bounds"
    )]
    VertexOutsideBounds {
        /// Index into [`PolygonScene::obstacles`].
        obstacle_index: usize,
        /// Offending vertex index within the obstacle ring.
        vertex_index: usize,
        /// Offending vertex coordinates.
        vertex: Point2,
    },
    /// Non-adjacent edges of the same obstacle cross, touch, or overlap.
    #[error(
        "polygon obstacle {obstacle_index} edges starting at vertices {first_edge_start_index} and {second_edge_start_index} intersect"
    )]
    SelfIntersection {
        /// Index into [`PolygonScene::obstacles`].
        obstacle_index: usize,
        /// Start vertex index of the first intersecting edge.
        first_edge_start_index: usize,
        /// Start vertex index of the second intersecting edge.
        second_edge_start_index: usize,
    },
    /// Two obstacles touch, overlap, or contain one another.
    #[error("polygon obstacles {left_index} and {right_index} must be disjoint")]
    ObstaclesOverlap {
        /// First overlapping obstacle index.
        left_index: usize,
        /// Second overlapping obstacle index.
        right_index: usize,
    },
    /// Start, goal, or source is outside free space (including sealed boundary).
    #[error("polygon scene {endpoint:?} endpoint {point:?} must lie in traversable free space")]
    EndpointNotTraversable {
        /// Which endpoint role failed traversability.
        endpoint: PolygonEndpoint,
        /// Rejected continuous point.
        point: Point2,
    },
}

/// Endpoint role carried by [`PolygonValidationError::EndpointNotTraversable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PolygonEndpoint {
    /// Request start for pair search.
    Start,
    /// Request goal for pair search or map query.
    Goal,
    /// Fixed source for source-rooted shortest-path maps.
    Source,
}

impl WorldBounds {
    /// Constructs bounds without validating area. Prefer [`WorldBounds::validate`].
    #[must_use]
    pub const fn new(min: Point2, max: Point2) -> Self {
        Self { min, max }
    }

    /// Inclusive containment with geometry epsilon (points on the rectangle edge count as inside).
    #[must_use]
    pub fn contains(self, point: Point2) -> bool {
        point.x >= self.min.x - EPSILON
            && point.x <= self.max.x + EPSILON
            && point.y >= self.min.y - EPSILON
            && point.y <= self.max.y + EPSILON
    }

    /// Ensures the rectangle has strictly positive width and height.
    ///
    /// # Errors
    ///
    /// Returns [`PolygonValidationError::InvalidWorldBounds`] when the bounds do
    /// not have positive area.
    pub fn validate(self) -> Result<(), PolygonValidationError> {
        if self.min.x >= self.max.x || self.min.y >= self.max.y {
            return Err(PolygonValidationError::InvalidWorldBounds);
        }

        Ok(())
    }
}

/// Simple polygon obstacle: closed ordered vertex ring, not necessarily convex.
///
/// Does not auto-validate. Scene validation requires at least three distinct
/// vertices, non-zero area, vertices inside world bounds, no self-intersections,
/// and pairwise disjointness with other obstacles.
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon {
    vertices: Vec<Point2>,
}

impl Polygon {
    /// Builds an obstacle from a vertex ring. Does not check geometry invariants.
    #[must_use]
    pub fn new(vertices: Vec<Point2>) -> Self {
        Self { vertices }
    }

    /// Obstacle ring vertices in declaration order (not rewound by constructors).
    #[must_use]
    pub fn vertices(&self) -> &[Point2] {
        &self.vertices
    }

    /// Shoelace signed area (positive for counter-clockwise rings in this coordinate system).
    ///
    /// Absolute value near zero is treated as degenerate during validation.
    #[must_use]
    pub fn signed_area(&self) -> f64 {
        let mut area = 0.0;
        for (a, b) in polygon_edges(&self.vertices) {
            area += (a.x * b.y) - (b.x * a.y);
        }
        area / 2.0
    }

    /// Ray-cast interior test: true only for strict interior points.
    ///
    /// Points on any edge of the boundary ring return `false` (boundary is free
    /// space unless the edge is sealed against the world boundary).
    #[must_use]
    pub fn contains_point_strict(&self, point: Point2) -> bool {
        self.blocks_point(point, None)
    }

    // Bounds add sealed edges to the strict interior test. The scene, not
    // this obstacle, checks whether the point lies inside the world.
    pub(crate) fn blocks_point(&self, point: Point2, bounds: Option<WorldBounds>) -> bool {
        let Some(mut start) = self.vertices.last().copied() else {
            return false;
        };
        let mut inside = false;
        for (index, &end) in self.vertices.iter().enumerate() {
            if point_on_segment(point, start, end) {
                // A vertex on a free edge can also belong to a later sealed edge.
                return bounds.is_some_and(|bounds| {
                    edge_lies_on_world_boundary(start, end, bounds)
                        || self.vertices[index..].windows(2).any(|edge| {
                            point_on_segment(point, edge[0], edge[1])
                                && edge_lies_on_world_boundary(edge[0], edge[1], bounds)
                        })
                });
            }
            let crosses = ((start.y > point.y) != (end.y > point.y))
                && (point.x
                    < ((end.x - start.x) * (point.y - start.y) / (end.y - start.y)) + start.x);
            if crosses {
                inside = !inside;
            }
            start = end;
        }
        inside
    }

    /// Validates this obstacle as if it were obstacle index `0` in `world_bounds`.
    ///
    /// # Errors
    ///
    /// Returns a [`PolygonValidationError`] describing the violated polygon
    /// geometry invariant.
    pub fn validate(&self, world_bounds: WorldBounds) -> Result<(), PolygonValidationError> {
        self.validate_at(0, world_bounds)
    }

    fn validate_at(
        &self,
        obstacle_index: usize,
        world_bounds: WorldBounds,
    ) -> Result<(), PolygonValidationError> {
        if self.vertices.len() < 3 {
            return Err(PolygonValidationError::TooFewVertices {
                obstacle_index,
                actual: self.vertices.len(),
            });
        }

        if let Some((first_vertex_index, second_vertex_index)) =
            duplicate_vertex_indices(self.vertices())
        {
            return Err(PolygonValidationError::DuplicateVertices {
                obstacle_index,
                first_vertex_index,
                second_vertex_index,
            });
        }

        if self.signed_area().abs() <= EPSILON {
            return Err(PolygonValidationError::ZeroArea { obstacle_index });
        }

        for (vertex_index, vertex) in self.vertices().iter().enumerate() {
            if !world_bounds.contains(*vertex) {
                return Err(PolygonValidationError::VertexOutsideBounds {
                    obstacle_index,
                    vertex_index,
                    vertex: *vertex,
                });
            }
        }

        if let Some((first_edge_start_index, second_edge_start_index)) =
            self_intersection_edge_indices(self.vertices())
        {
            return Err(PolygonValidationError::SelfIntersection {
                obstacle_index,
                first_edge_start_index,
                second_edge_start_index,
            });
        }

        Ok(())
    }
}

/// Start/goal pair for online polygonal search.
///
/// Coordinates are continuous scene space. Callers validate endpoints through
/// the scene (or accept pathfinder-reported invalid-endpoint errors). Optional
/// [`condor_core::SearchBudget`] caps expansions and/or wall-clock time; default
/// is unlimited.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolygonSearchRequest {
    /// Continuous start endpoint in scene coordinates.
    pub start: Point2,
    /// Continuous goal endpoint in scene coordinates.
    pub goal: Point2,
    /// Optional expansion / wall-clock caps for this query (default unlimited).
    pub budget: condor_core::SearchBudget,
}

impl PolygonSearchRequest {
    /// Builds a request with an unlimited budget without validating walkability.
    #[must_use]
    pub const fn new(start: Point2, goal: Point2) -> Self {
        Self {
            start,
            goal,
            budget: condor_core::SearchBudget::UNLIMITED,
        }
    }

    /// Returns a copy of this request with the given budget.
    #[must_use]
    pub const fn with_budget(mut self, budget: condor_core::SearchBudget) -> Self {
        self.budget = budget;
        self
    }
}

/// Bounded free space with polygon obstacles and walkability predicates.
///
/// Public fields are the static scene snapshot: world rectangle plus obstacle
/// rings. Pathfinders and prepared maps treat geometry as immutable for a query.
/// Prefer [`Self::validate_static`] / [`Self::validate`] before trusting a hand-
/// built scene; constructors do not enforce invariants.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonScene {
    /// Axis-aligned world rectangle that bounds free space.
    pub world_bounds: WorldBounds,
    /// Simple polygon obstacle rings; free space is the world rectangle minus their strict interiors.
    pub obstacles: Vec<Polygon>,
}

impl PolygonScene {
    /// Point free-space test: in bounds and not strictly inside any obstacle.
    ///
    /// Does **not** reject sealed world-boundary edges by itself; endpoint
    /// validation (`validate`, `validate_source`, `validate_goal`) and
    /// [`Self::segment_is_walkable`] apply the sealed-edge rule.
    #[must_use]
    pub fn is_walkable(&self, point: Point2) -> bool {
        self.world_bounds.contains(point)
            && !self
                .obstacles
                .iter()
                .any(|obstacle| obstacle.contains_point_strict(point))
    }

    /// Whether the entire segment is traversable, including both endpoints.
    ///
    /// Endpoints, merged contacts and interval midpoints must be traversable.
    /// Check in travel order: near-coincident contacts can merge differently
    /// in reverse. Passing those checks is necessary but not sufficient.
    ///
    /// On finite valid scenes, even a single physical touch of a closed sealed
    /// edge blocks travel. So does a positive interval strictly inside a ring
    /// outside its own free-edge bands, bracketed on both sides by points not
    /// in that uncovered interior (possibly the endpoints). For these extra
    /// checks the stored coordinates are exact. A free edge covers points with
    /// absolute cross product at most `1e-9` and dot product from `-1e-9` to
    /// squared edge length plus `1e-9`, inclusive. Endpoint validation retains
    /// its rounded comparisons.
    #[must_use]
    pub fn segment_is_walkable(&self, start: Point2, end: Point2) -> bool {
        self.segment_is_walkable_with_scratch(start, end, &mut Vec::new())
    }

    pub(crate) fn segment_is_walkable_with_scratch(
        &self,
        start: Point2,
        end: Point2,
        scratch: &mut Vec<f64>,
    ) -> bool {
        point_is_traversable(self, start)
            && point_is_traversable(self, end)
            && self.segment_interior_is_walkable(start, end, scratch, None)
    }

    /// Whether every computed contact point stays within `EPSILON` of its edge.
    ///
    /// Rounding moves a contact by at most about `4e-15 * edge length * coordinate`.
    /// Past this product the merged interval walk can reject a legal grazing
    /// segment, so shortcuts that skip the walk no longer give its answer.
    fn crossings_are_exact(&self) -> bool {
        const LIMIT: f64 = 2e5;
        let WorldBounds { min, max } = self.world_bounds;
        let reach = min
            .x
            .abs()
            .max(min.y.abs())
            .max(max.x.abs())
            .max(max.y.abs());
        self.obstacles.iter().all(|obstacle| {
            polygon_edges(obstacle.vertices())
                .all(|(a, b)| ((b.x - a.x).abs() + (b.y - a.y).abs()) * reach < LIMIT)
        })
    }

    /// Tests visibility between endpoints already checked by [`point_is_traversable`].
    /// [`Self::is_walkable`] alone does not rule out sealed endpoints.
    pub(crate) fn segment_interior_is_walkable(
        &self,
        start: Point2,
        end: Point2,
        scratch: &mut Vec<f64>,
        index: Option<&BoundsTree>,
    ) -> bool {
        self.segment_samples(start, end, scratch, index)
            .all(|point| self.point_is_traversable_with(point, index))
            && self
                .first_crossing(start, end, index, self.obstacles.len())
                .is_none()
    }

    // TFS already has a sampled blocker. Only an earlier ring can change it.
    pub(crate) fn first_crossing(
        &self,
        start: Point2,
        end: Point2,
        index: Option<&BoundsTree>,
        before: usize,
    ) -> Option<usize> {
        let blocks = |i: usize| self.obstacles[i].vetoes_segment(start, end, self.world_bounds);
        if let Some(tree) = index {
            tree.overlapping_segment(start, end, EPSILON)
                .filter(|&i| i < before && blocks(i))
                .min()
        } else {
            (0..before.min(self.obstacles.len())).find(|&i| blocks(i))
        }
    }

    // Every ring contributes to the same merge. Even a vertex just outside
    // the ray box can split a different ring's interval on a short ray.
    pub(crate) fn segment_samples<'a>(
        &self,
        start: Point2,
        end: Point2,
        scratch: &'a mut Vec<f64>,
        index: Option<&BoundsTree>,
    ) -> impl Iterator<Item = Point2> + 'a {
        let span = (end.x - start.x).abs().max((end.y - start.y).abs());
        let parameters = if let Some(tree) = index
            && span > EPSILON
        {
            // The line iterator bounds the same cross product as the edge
            // walk at box extrema. A rejected box can supply no contact.
            let pad = (8.0 * EPSILON / span).max(EPSILON);
            let hits = tree
                .overlapping_segment(start, end, pad)
                .map(|i| &self.obstacles[i]);
            segment_parameters(start, end, hits, scratch)
        } else {
            segment_parameters(start, end, &self.obstacles, scratch)
        };
        let midpoints = parameters
            .windows(2)
            .filter(|p| p[1] - p[0] > EPSILON)
            .map(move |p| interpolate_segment(start, end, (p[0] + p[1]) / 2.0));
        // Even with only two parameters, the last one need not be 1.
        // And interpolation at 1 can round away from the endpoint.
        let contacts = parameters
            .iter()
            .map(move |&t| interpolate_segment(start, end, t))
            .filter(move |&point| point != start && point != end);
        midpoints.chain(contacts)
    }

    pub(crate) fn validate_static_and_index(
        &self,
    ) -> Result<Option<BoundsTree>, PolygonValidationError> {
        self.world_bounds.validate()?;

        let WorldBounds { min, max } = self.world_bounds;
        let scale = min
            .x
            .abs()
            .max(min.y.abs())
            .max(max.x.abs())
            .max(max.y.abs());
        // Bound absolute roundoff in cross, dot and length comparisons by
        // 112 * 2^-53 * 256² < EPSILON. Above this scale use the full walk.
        // Both perpendicular and longitudinal tolerances are then at most
        // 2 * EPSILON / length; 8 leaves room for rounding and both axes.
        let build_boxes = self.obstacles.len() >= 3 && scale + EPSILON <= 256.0;
        let mut boxes = if build_boxes {
            Vec::with_capacity(self.obstacles.len())
        } else {
            Vec::new()
        };
        let mut boxes_ok = build_boxes;

        for (obstacle_index, obstacle) in self.obstacles.iter().enumerate() {
            obstacle.validate_at(obstacle_index, self.world_bounds)?;
            if boxes_ok {
                let vertices = obstacle.vertices();
                let mut padding = EPSILON;
                for (a, b) in polygon_edges(vertices) {
                    let dx = b.x - a.x;
                    let dy = b.y - a.y;
                    padding = padding.max(8.0 * EPSILON / dx.abs().max(dy.abs()));
                    // The winding comparison is monotone between endpoint y's.
                    // Include its computed far endpoint, even for subnormal dy.
                    if dy != 0.0 {
                        padding = padding.max(((dx * dy / dy + a.x) - b.x).abs());
                    }
                }
                if padding.is_finite() {
                    boxes.push(ring_bounds(vertices, padding));
                } else {
                    boxes_ok = false;
                }
            }
        }

        let boxes = boxes_ok.then_some(boxes);
        let index = if let Some(ref b) = boxes
            && self.obstacles.len() >= 5
        {
            Some(BoundsTree::new(b.iter().copied()))
        } else {
            None
        };

        if let (Some(tree), Some(b)) = (index.as_ref(), boxes.as_ref()) {
            let mut candidates = Vec::new();
            for (left_index, left) in self.obstacles.iter().enumerate() {
                candidates.clear();
                for right_index in tree.overlapping(b[left_index]) {
                    if right_index > left_index {
                        candidates.push(right_index);
                    }
                }
                // Restore input order so the reported pair matches the linear scan.
                if candidates.len() > 1 {
                    candidates.sort_unstable();
                }
                for &right_index in &candidates {
                    if polygons_intersect_or_overlap(left, &self.obstacles[right_index]) {
                        return Err(PolygonValidationError::ObstaclesOverlap {
                            left_index,
                            right_index,
                        });
                    }
                }
            }
        } else {
            validate_obstacle_disjointness_with_boxes(&self.obstacles, boxes.as_deref())?;
        }

        Ok(index)
    }

    pub(crate) fn point_is_traversable_with(
        &self,
        point: Point2,
        index: Option<&BoundsTree>,
    ) -> bool {
        self.world_bounds.contains(point) && self.blocking_obstacle(point, index).is_none()
    }

    pub(crate) fn blocking_obstacle(
        &self,
        point: Point2,
        index: Option<&BoundsTree>,
    ) -> Option<usize> {
        if let Some(tree) = index {
            tree.overlapping(WorldBounds::new(point, point))
                .filter(|&i| self.obstacles[i].blocks_point(point, Some(self.world_bounds)))
                .min()
        } else {
            self.obstacles
                .iter()
                .position(|obstacle| obstacle.blocks_point(point, Some(self.world_bounds)))
        }
    }

    /// Validates world bounds, obstacle geometry, and pairwise obstacle disjointness.
    ///
    /// # Errors
    ///
    /// Returns a [`PolygonValidationError`] for invalid bounds, obstacle
    /// geometry, or intersecting obstacles.
    pub fn validate_static(&self) -> Result<(), PolygonValidationError> {
        self.validate_static_and_index().map(|_| ())
    }

    /// Validates static scene invariants and that `source` is traversable.
    ///
    /// # Errors
    ///
    /// Returns a [`PolygonValidationError`] when static geometry or the source
    /// endpoint is invalid.
    pub fn validate_source(&self, source: Point2) -> Result<(), PolygonValidationError> {
        self.validate_static()?;
        validate_traversable_endpoint(self, source, PolygonEndpoint::Source)
    }

    /// Validates static scene invariants and that `goal` is traversable.
    ///
    /// # Errors
    ///
    /// Returns a [`PolygonValidationError`] when static geometry or the goal
    /// endpoint is invalid.
    pub fn validate_goal(&self, goal: Point2) -> Result<(), PolygonValidationError> {
        self.validate_static()?;
        validate_traversable_endpoint(self, goal, PolygonEndpoint::Goal)
    }

    /// Validates static scene invariants and that both endpoints are traversable.
    ///
    /// # Errors
    ///
    /// Returns a [`PolygonValidationError`] when static geometry or either
    /// endpoint is invalid.
    pub fn validate(&self, request: PolygonSearchRequest) -> Result<(), PolygonValidationError> {
        self.validate_static()?;
        validate_traversable_endpoint(self, request.start, PolygonEndpoint::Start)?;
        validate_traversable_endpoint(self, request.goal, PolygonEndpoint::Goal)?;
        Ok(())
    }
}

fn polygon_edges(vertices: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    vertices
        .windows(2)
        .map(|pair| (pair[0], pair[1]))
        .chain(vertices.last().copied().zip(vertices.first().copied()))
}

/// Partitions a segment at obstacle contacts for visibility and fracture tests.
/// Use the returned slice: the `[0, 1]` fast path leaves the scratch vector empty.
pub(crate) fn segment_parameters<'a, 'b>(
    start: Point2,
    end: Point2,
    obstacles: impl IntoIterator<Item = &'b Polygon>,
    parameters: &'a mut Vec<f64>,
) -> &'a [f64] {
    parameters.clear();
    let a_dx = end.x - start.x;
    let a_dy = end.y - start.y;
    let finite_direction = a_dx.is_finite() && a_dy.is_finite();
    for obstacle in obstacles {
        let vertices = obstacle.vertices();
        let Some(mut edge_start) = vertices.last().copied() else {
            continue;
        };
        let mut first = (a_dx * (edge_start.y - start.y)) - (a_dy * (edge_start.x - start.x));
        for &edge_end in vertices {
            let second = (a_dx * (edge_end.y - start.y)) - (a_dy * (edge_end.x - start.x));
            append_intersection_parameters(
                start,
                end,
                edge_start,
                edge_end,
                first,
                second,
                finite_direction,
                parameters,
            );
            edge_start = edge_end;
            first = second;
        }
    }
    if parameters.is_empty() {
        return &[0.0, 1.0];
    }
    parameters.extend([0.0, 1.0]);
    parameters.sort_unstable_by(f64::total_cmp);
    parameters.dedup_by(|left, right| (*left - *right).abs() <= EPSILON);
    parameters
}

pub(crate) fn interpolate_segment(start: Point2, end: Point2, parameter: f64) -> Point2 {
    Point2::new(
        start.x + ((end.x - start.x) * parameter),
        start.y + ((end.y - start.y) * parameter),
    )
}

// `first` and `second` are `orientation(a_start, a_end, ..)` of the edge ends. Ring
// walks carry them from one edge to the next.
#[allow(clippy::too_many_arguments)]
fn append_intersection_parameters(
    a_start: Point2,
    a_end: Point2,
    b_start: Point2,
    b_end: Point2,
    first: f64,
    second: f64,
    finite_direction: bool,
    parameters: &mut Vec<f64>,
) {
    // A same-side edge can only contribute a query endpoint, already present
    // at 0 or 1. Retain the full contact test if the direction overflowed.
    if first.abs() > EPSILON
        && second.abs() > EPSILON
        && first.is_sign_positive() == second.is_sign_positive()
        && finite_direction
    {
        return;
    }

    if let Some(crosses) = strict_crossing_with_o12(a_start, a_end, b_start, b_end, first, second) {
        if crosses {
            parameters.extend(proper_intersection_parameter(
                a_start, a_end, b_start, b_end,
            ));
        }
        return;
    }

    // Only an edge vertex on the query line and distinct from both endpoints
    // can add an interior parameter. Use exact equality even for close vertices.
    if finite_direction
        && (first.abs() > EPSILON || b_start == a_start || b_start == a_end)
        && (second.abs() > EPSILON || b_end == a_start || b_end == a_end)
    {
        return;
    }

    let mut hits = [0.0; 4];
    let mut count = 0;
    for point in [a_start, a_end, b_start, b_end] {
        if point_on_segment(point, a_start, a_end) && point_on_segment(point, b_start, b_end) {
            hits[count] = segment_parameter(point, a_start, a_end);
            count += 1;
        }
    }

    // Epsilon equality is nontransitive. Merge this edge's hits before the global merge.
    let hits = &mut hits[..count];
    hits.sort_unstable_by(f64::total_cmp);
    let mut last = None;
    for &hit in hits.iter() {
        if last.is_some_and(|previous: f64| (hit - previous).abs() <= EPSILON) {
            continue;
        }
        last = Some(hit);
        if hit != 0.0 && hit != 1.0 {
            parameters.push(hit);
        }
    }
}

fn segment_parameter(point: Point2, start: Point2, end: Point2) -> f64 {
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    if dx.abs() >= dy.abs() && dx.abs() > EPSILON {
        ((point.x - start.x) / dx).clamp(0.0, 1.0)
    } else if dy.abs() > EPSILON {
        ((point.y - start.y) / dy).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn proper_intersection_parameter(
    a_start: Point2,
    a_end: Point2,
    b_start: Point2,
    b_end: Point2,
) -> Option<f64> {
    let a_dx = a_end.x - a_start.x;
    let a_dy = a_end.y - a_start.y;
    let b_dx = b_end.x - b_start.x;
    let b_dy = b_end.y - b_start.y;
    let denominator = cross(a_dx, a_dy, b_dx, b_dy);
    if denominator.abs() <= EPSILON {
        return None;
    }

    let offset_x = b_start.x - a_start.x;
    let offset_y = b_start.y - a_start.y;
    Some((cross(offset_x, offset_y, b_dx, b_dy) / denominator).clamp(0.0, 1.0))
}

fn validate_obstacle_disjointness_with_boxes(
    obstacles: &[Polygon],
    boxes: Option<&[WorldBounds]>,
) -> Result<(), PolygonValidationError> {
    for (left_index, left) in obstacles.iter().enumerate() {
        for (right_index, right) in obstacles.iter().enumerate().skip(left_index + 1) {
            if let Some(boxes) = boxes {
                let a = boxes[left_index];
                let b = boxes[right_index];
                if a.max.x < b.min.x || a.min.x > b.max.x || a.max.y < b.min.y || a.min.y > b.max.y
                {
                    continue;
                }
            }
            if polygons_intersect_or_overlap(left, right) {
                return Err(PolygonValidationError::ObstaclesOverlap {
                    left_index,
                    right_index,
                });
            }
        }
    }

    Ok(())
}

fn polygons_intersect_or_overlap(left: &Polygon, right: &Polygon) -> bool {
    polygon_edges(left.vertices()).any(|left_edge| {
        polygon_edges(right.vertices()).any(|right_edge| {
            segments_intersect(left_edge.0, left_edge.1, right_edge.0, right_edge.1)
        })
    }) || left
        .vertices()
        .iter()
        .copied()
        .any(|vertex| right.contains_point_strict(vertex))
        || right
            .vertices()
            .iter()
            .copied()
            .any(|vertex| left.contains_point_strict(vertex))
}

pub(crate) fn point_is_traversable(scene: &PolygonScene, point: Point2) -> bool {
    scene.world_bounds.contains(point)
        && !scene
            .obstacles
            .iter()
            .any(|obstacle| obstacle.blocks_point(point, Some(scene.world_bounds)))
}

fn validate_traversable_endpoint(
    scene: &PolygonScene,
    point: Point2,
    endpoint: PolygonEndpoint,
) -> Result<(), PolygonValidationError> {
    if !point_is_traversable(scene, point) {
        return Err(PolygonValidationError::EndpointNotTraversable { endpoint, point });
    }

    Ok(())
}

pub(crate) fn edge_lies_on_world_boundary(start: Point2, end: Point2, bounds: WorldBounds) -> bool {
    ((start.x - bounds.min.x).abs() <= EPSILON && (end.x - bounds.min.x).abs() <= EPSILON)
        || ((start.x - bounds.max.x).abs() <= EPSILON && (end.x - bounds.max.x).abs() <= EPSILON)
        || ((start.y - bounds.min.y).abs() <= EPSILON && (end.y - bounds.min.y).abs() <= EPSILON)
        || ((start.y - bounds.max.y).abs() <= EPSILON && (end.y - bounds.max.y).abs() <= EPSILON)
}

/// Directions in which a shortest path can continue after the leg `prev -> origin`,
/// where `origin` is a corner of a convex obstacle. Any other bend enters the
/// obstacle or can be tightened into the free space around `origin`, which gives a
/// shorter route. Legs shorter than 0.05 always pass; see [`MIN_TAUT_LEG_SQ`].
#[derive(Debug, Clone, Copy)]
pub(crate) enum TautCone {
    /// No pruning: the source, a corner without a wedge, a short incoming leg or a
    /// near-degenerate corner angle.
    Full,
    /// The incoming leg points into the corner, so no bend here wraps around it.
    Empty,
    /// Counter-clockwise wedge from `r` to `l`. One side is the incoming direction,
    /// the other the obstacle edge that the path would wrap around.
    Sector {
        rx: f64,
        ry: f64,
        r_len_sq: f64,
        lx: f64,
        ly: f64,
        l_len_sq: f64,
    },
}

/// Tightening a bend that misses the cone by 0.001 rad saves at least `2.5e-7` of
/// its shorter leg. From 0.05 on, that exceeds `EPSILON`. A smaller saving counts as
/// a tie, which node order decides, so pruning it could change the route. Another
/// corner very close to the bend can still limit the saving to such a tie.
const MIN_TAUT_LEG_SQ: f64 = 0.05 * 0.05;

impl TautCone {
    #[inline(always)]
    pub(crate) fn allows(self, dx: f64, dy: f64, d2: f64) -> bool {
        if d2 < MIN_TAUT_LEG_SQ {
            return true;
        }
        match self {
            Self::Full => true,
            Self::Empty => false,
            Self::Sector {
                rx,
                ry,
                r_len_sq,
                lx,
                ly,
                l_len_sq,
            } => {
                // `1e-6` is a squared sine: a ray may miss either side by 0.001 rad.
                let cr = rx * dy - ry * dx;
                if cr < 0.0 && cr * cr > 1e-6 * r_len_sq * d2 {
                    return false;
                }
                let cl = dx * ly - dy * lx;
                !(cl < 0.0 && cl * cl > 1e-6 * l_len_sq * d2)
            }
        }
    }
}

/// Corner triangle of a convex obstacle, used to reject rays without an interval
/// walk. Convexity of the whole ring keeps the triangle inside the obstacle; `e1`
/// turns counter-clockwise to `e2` across it. `det == 0.0` means no wedge: no ray is
/// rejected and every taut cone is [`TautCone::Full`].
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LocalWedge {
    e1_x: f64,
    e1_y: f64,
    e2_x: f64,
    e2_y: f64,
    e1_len_sq: f64,
    e2_len_sq: f64,
    det: f64,
    // Least cross products with `e1` and `e2` at which a ray counts as clear of them.
    e1_margin: f64,
    e2_margin: f64,
}

impl LocalWedge {
    pub(crate) const NONE: Self = Self {
        e1_x: 0.0,
        e1_y: 0.0,
        e2_x: 0.0,
        e2_y: 0.0,
        e1_len_sq: 0.0,
        e2_len_sq: 0.0,
        det: 0.0,
        e1_margin: 0.0,
        e2_margin: 0.0,
    };

    fn from_corner(origin: Point2, e1_pt: Point2, e2_pt: Point2) -> Self {
        let e1_x = e1_pt.x - origin.x;
        let e1_y = e1_pt.y - origin.y;
        let e2_x = e2_pt.x - origin.x;
        let e2_y = e2_pt.y - origin.y;
        let det = e1_x * e2_y - e1_y * e2_x;
        let e1_len_sq = e1_x * e1_x + e1_y * e1_y;
        let e2_len_sq = e2_x * e2_x + e2_y * e2_y;
        let e1_len = e1_len_sq.sqrt();
        let e2_len = e2_len_sq.sqrt();
        if det <= 0.0
            || !det.is_finite()
            || !e1_len_sq.is_finite()
            || !e2_len_sq.is_finite()
            || !e1_len.is_finite()
            || !e2_len.is_finite()
        {
            return Self::NONE;
        }
        // The walk's contact tolerance is a cross product too. On edges shorter than
        // one unit the margin must not shrink below it.
        let e1_margin = 8.0 * EPSILON * e1_len.max(1.0);
        let e2_margin = 8.0 * EPSILON * e2_len.max(1.0);
        if !e1_margin.is_finite() || !e2_margin.is_finite() {
            return Self::NONE;
        }
        Self {
            e1_x,
            e1_y,
            e2_x,
            e2_y,
            e1_len_sq,
            e2_len_sq,
            det,
            e1_margin,
            e2_margin,
        }
    }

    /// Cone for leaving `origin` after the leg from `prev`. The side tests use the
    /// 0.001 rad margin of [`TautCone::allows`], so near-straight routes stay open.
    #[inline]
    pub(crate) fn taut_cone(self, origin: Point2, prev: Point2) -> TautCone {
        if self.det == 0.0 {
            return TautCone::Full;
        }
        let in_x = origin.x - prev.x;
        let in_y = origin.y - prev.y;
        let in_len_sq = in_x * in_x + in_y * in_y;
        if !in_len_sq.is_finite()
            || in_len_sq < MIN_TAUT_LEG_SQ
            || self.det * self.det <= 1e-10 * self.e1_len_sq * self.e2_len_sq
        {
            return TautCone::Full;
        }
        let c_e1 = in_x * self.e1_y - in_y * self.e1_x;
        let c_e2 = in_x * self.e2_y - in_y * self.e2_x;
        let eps1_sq = 1e-6 * in_len_sq * self.e1_len_sq;
        let eps2_sq = 1e-6 * in_len_sq * self.e2_len_sq;
        if c_e1 < 0.0 && c_e1 * c_e1 > eps1_sq && c_e2 > 0.0 && c_e2 * c_e2 > eps2_sq {
            return TautCone::Empty;
        }
        if (c_e1 >= 0.0 || c_e1 * c_e1 <= eps1_sq) && (c_e2 >= 0.0 || c_e2 * c_e2 <= eps2_sq) {
            return TautCone::Sector {
                rx: in_x,
                ry: in_y,
                r_len_sq: in_len_sq,
                lx: self.e1_x,
                ly: self.e1_y,
                l_len_sq: self.e1_len_sq,
            };
        }
        if (c_e1 <= 0.0 || c_e1 * c_e1 <= eps1_sq) && (c_e2 <= 0.0 || c_e2 * c_e2 <= eps2_sq) {
            return TautCone::Sector {
                rx: self.e2_x,
                ry: self.e2_y,
                r_len_sq: self.e2_len_sq,
                lx: in_x,
                ly: in_y,
                l_len_sq: in_len_sq,
            };
        }
        TautCone::Full
    }

    #[inline(always)]
    pub(crate) fn blocks_ray(self, origin: Point2, target: Point2) -> bool {
        if self.det == 0.0 {
            return false;
        }
        let dx = target.x - origin.x;
        let dy = target.y - origin.y;
        let c1 = self.e1_x * dy - self.e1_y * dx;
        let c2 = dx * self.e2_y - dy * self.e2_x;
        if c1 > 0.0 && c2 > 0.0 {
            // The ray leaves the triangle at `t_tri`. Reject it only if that stretch
            // outlasts the walk's interval merge and ends clear of both edges.
            let t_tri = (self.det / (c1 + c2)).min(1.0);
            return t_tri > 4.0 * EPSILON
                && c1 * t_tri > self.e1_margin
                && c2 * t_tri > self.e2_margin;
        }
        false
    }
}

// Returns twice the signed area. One near-collinear vertex makes the whole ring
// count as non-convex, which only gives up its wedges.
fn polygon_signed_area_and_convexity(vertices: &[Point2]) -> (f64, bool) {
    let n = vertices.len();
    if n < 3 {
        return (0.0, false);
    }
    let mut area2 = 0.0;
    for i in 0..n {
        let a = vertices[i];
        let b = vertices[(i + 1) % n];
        area2 += a.x * b.y - b.x * a.y;
    }
    if !area2.is_finite() || area2.abs() <= EPSILON {
        return (0.0, false);
    }
    let sign = area2 > 0.0;
    let mut convex = true;
    for i in 0..n {
        let prev = vertices[(i + n - 1) % n];
        let curr = vertices[i];
        let next = vertices[(i + 1) % n];
        let cross_val =
            (curr.x - prev.x) * (next.y - curr.y) - (curr.y - prev.y) * (next.x - curr.x);
        if !cross_val.is_finite() || cross_val.abs() <= EPSILON || (cross_val > 0.0) != sign {
            convex = false;
            break;
        }
    }
    (area2, convex)
}

/// Returns parallel arrays of nodes, traversability flags and corner wedges:
/// `prefix` first, then obstacle vertices in scene order. Solvers break cost ties by
/// this order. The scene must be valid and every `prefix` point traversable. Without
/// exact crossings every wedge is [`LocalWedge::NONE`], which also disables
/// taut-cone pruning.
pub(crate) fn collect_scene_visibility_nodes(
    scene: &PolygonScene,
    prefix: &[Point2],
) -> (Vec<Point2>, Vec<bool>, Vec<LocalWedge>) {
    let extra_cap: usize = scene.obstacles.iter().map(|o| o.vertices().len()).sum();
    let total_cap = prefix.len() + extra_cap;
    let mut nodes = Vec::with_capacity(total_cap);
    let mut traversable = Vec::with_capacity(total_cap);
    let mut wedges = Vec::with_capacity(total_cap);
    for &p in prefix {
        nodes.push(p);
        traversable.push(true);
        wedges.push(LocalWedge::NONE);
    }

    let bounds = scene.world_bounds;
    let exact = scene.crossings_are_exact();
    for obstacle in &scene.obstacles {
        let vertices = obstacle.vertices();
        let n = vertices.len();
        if n < 3 {
            continue;
        }
        let (area2, convex) = polygon_signed_area_and_convexity(vertices);
        let convex = convex && exact;
        let ccw = area2 > 0.0;
        for i in 0..n {
            let v = vertices[i];
            let prev = vertices[(i + n - 1) % n];
            let next = vertices[(i + 1) % n];
            let wedge = if convex {
                if ccw {
                    LocalWedge::from_corner(v, next, prev)
                } else {
                    LocalWedge::from_corner(v, prev, next)
                }
            } else {
                LocalWedge::NONE
            };
            // Valid obstacles share no vertex, so only the prefix can repeat one. The
            // prefix point then takes over its wedge.
            if let Some(pos) = prefix.iter().position(|&p| points_equal(p, v)) {
                wedges[pos] = wedge;
                continue;
            }
            // Obstacles are disjoint, so only an adjacent sealed edge blocks a vertex.
            let sealed = edge_lies_on_world_boundary(prev, v, bounds)
                || edge_lies_on_world_boundary(v, next, bounds);
            nodes.push(v);
            traversable.push(!sealed);
            wedges.push(wedge);
        }
    }

    (nodes, traversable, wedges)
}

fn duplicate_vertex_indices(vertices: &[Point2]) -> Option<(usize, usize)> {
    for (index, vertex) in vertices.iter().enumerate() {
        if let Some(second_index) = vertices
            .iter()
            .enumerate()
            .skip(index + 1)
            .find_map(|(second_index, other)| points_equal(*vertex, *other).then_some(second_index))
        {
            return Some((index, second_index));
        }
    }

    None
}

fn self_intersection_edge_indices(vertices: &[Point2]) -> Option<(usize, usize)> {
    let edge_count = vertices.len();
    for first_index in 0..edge_count {
        let first = (
            vertices[first_index],
            vertices[(first_index + 1) % edge_count],
        );
        for second_index in (first_index + 1)..edge_count {
            if edges_are_adjacent(first_index, second_index, edge_count) {
                continue;
            }

            let second = (
                vertices[second_index],
                vertices[(second_index + 1) % edge_count],
            );
            if segments_intersect(first.0, first.1, second.0, second.1) {
                return Some((first_index, second_index));
            }
        }
    }

    None
}

fn edges_are_adjacent(first_index: usize, second_index: usize, edge_count: usize) -> bool {
    first_index == second_index
        || (first_index + 1) % edge_count == second_index
        || (second_index + 1) % edge_count == first_index
}

fn segments_intersect(a_start: Point2, a_end: Point2, b_start: Point2, b_end: Point2) -> bool {
    strict_crossing(a_start, a_end, b_start, b_end).unwrap_or_else(|| {
        point_on_segment(a_start, b_start, b_end)
            || point_on_segment(a_end, b_start, b_end)
            || point_on_segment(b_start, a_start, a_end)
            || point_on_segment(b_end, a_start, a_end)
    })
}

// Near-collinear endpoints need the full contact test, including segment bounds.
fn strict_crossing(a_start: Point2, a_end: Point2, b_start: Point2, b_end: Point2) -> Option<bool> {
    let o1 = orientation(a_start, a_end, b_start);
    let o2 = orientation(a_start, a_end, b_end);
    strict_crossing_with_o12(a_start, a_end, b_start, b_end, o1, o2)
}

#[inline]
fn strict_crossing_with_o12(
    a_start: Point2,
    a_end: Point2,
    b_start: Point2,
    b_end: Point2,
    o1: f64,
    o2: f64,
) -> Option<bool> {
    if o1.abs() <= EPSILON || o2.abs() <= EPSILON {
        return None;
    }
    let o3 = orientation(b_start, b_end, a_start);
    if o3.abs() <= EPSILON {
        return None;
    }
    let o4 = orientation(b_start, b_end, a_end);
    if o4.abs() <= EPSILON {
        return None;
    }
    Some(
        o1.is_sign_positive() != o2.is_sign_positive()
            && o3.is_sign_positive() != o4.is_sign_positive(),
    )
}

fn orientation(start: Point2, end: Point2, point: Point2) -> f64 {
    ((end.x - start.x) * (point.y - start.y)) - ((end.y - start.y) * (point.x - start.x))
}

fn cross(ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    (ax * by) - (ay * bx)
}

fn points_equal(left: Point2, right: Point2) -> bool {
    (left.x - right.x).abs() <= EPSILON && (left.y - right.y).abs() <= EPSILON
}

fn point_on_segment(point: Point2, start: Point2, end: Point2) -> bool {
    let cross =
        ((point.y - start.y) * (end.x - start.x)) - ((point.x - start.x) * (end.y - start.y));
    if cross.abs() > EPSILON {
        return false;
    }

    let dot = ((point.x - start.x) * (end.x - start.x)) + ((point.y - start.y) * (end.y - start.y));
    if dot < -EPSILON {
        return false;
    }

    let length_sq =
        ((end.x - start.x) * (end.x - start.x)) + ((end.y - start.y) * (end.y - start.y));
    dot <= length_sq + EPSILON
}

#[cfg(test)]
mod tests {
    use super::{
        Point2, Polygon, PolygonEndpoint, PolygonScene, PolygonSearchRequest,
        PolygonValidationError, WorldBounds,
    };

    #[test]
    fn scene_validation_reports_the_failing_obstacle_index() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![
                Polygon::new(vec![
                    Point2::new(1.0, 1.0),
                    Point2::new(2.0, 1.0),
                    Point2::new(1.0, 2.0),
                ]),
                Polygon::new(vec![Point2::new(4.0, 4.0), Point2::new(5.0, 4.0)]),
            ],
        };

        assert_eq!(
            scene.validate_static(),
            Err(PolygonValidationError::TooFewVertices {
                obstacle_index: 1,
                actual: 2,
            })
        );
    }

    #[test]
    fn polygon_validation_reports_duplicate_vertex_indices() {
        let polygon = Polygon::new(vec![
            Point2::new(1.0, 1.0),
            Point2::new(4.0, 1.0),
            Point2::new(4.0, 4.0),
            Point2::new(1.0, 1.0),
        ]);

        assert_eq!(
            polygon.validate(WorldBounds::new(
                Point2::new(0.0, 0.0),
                Point2::new(10.0, 10.0),
            )),
            Err(PolygonValidationError::DuplicateVertices {
                obstacle_index: 0,
                first_vertex_index: 0,
                second_vertex_index: 3,
            })
        );
    }

    #[test]
    fn polygon_validation_reports_intersecting_edge_indices() {
        let polygon = Polygon::new(vec![
            Point2::new(2.0, 7.0),
            Point2::new(4.0, 2.0),
            Point2::new(8.0, 7.0),
            Point2::new(2.0, 4.0),
            Point2::new(8.0, 4.0),
        ]);

        assert_eq!(
            polygon.validate(WorldBounds::new(
                Point2::new(0.0, 0.0),
                Point2::new(10.0, 10.0),
            )),
            Err(PolygonValidationError::SelfIntersection {
                obstacle_index: 0,
                first_edge_start_index: 0,
                second_edge_start_index: 2,
            })
        );
    }

    #[test]
    fn rejects_requests_that_start_on_a_sealed_boundary_edge() {
        let scene = sealed_boundary_scene();
        let request = PolygonSearchRequest::new(Point2::new(5.0, 0.0), Point2::new(2.0, 5.0));

        assert_eq!(
            scene.validate(request),
            Err(PolygonValidationError::EndpointNotTraversable {
                endpoint: PolygonEndpoint::Start,
                point: Point2::new(5.0, 0.0),
            })
        );
    }

    #[test]
    fn rejects_sources_that_start_on_a_sealed_boundary_edge() {
        let scene = sealed_boundary_scene();
        // The upper right corner meets the free right edge before the sealed top edge.
        for point in [Point2::new(5.0, 0.0), Point2::new(6.0, 10.0)] {
            assert!(scene.is_walkable(point));
            assert_eq!(
                scene.validate_source(point),
                Err(PolygonValidationError::EndpointNotTraversable {
                    endpoint: PolygonEndpoint::Source,
                    point,
                })
            );
        }
    }

    #[test]
    fn rejects_goals_inside_an_obstacle_for_repeated_query_validation() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 4.0),
                Point2::new(6.0, 4.0),
                Point2::new(6.0, 6.0),
                Point2::new(4.0, 6.0),
            ])],
        };

        assert_eq!(
            scene.validate_goal(Point2::new(5.0, 5.0)),
            Err(PolygonValidationError::EndpointNotTraversable {
                endpoint: PolygonEndpoint::Goal,
                point: Point2::new(5.0, 5.0),
            })
        );
    }

    #[test]
    fn rejects_segments_that_try_to_slide_along_a_sealed_boundary_edge() {
        let scene = sealed_boundary_scene();
        assert!(!scene.segment_is_walkable(Point2::new(4.5, 0.0), Point2::new(5.5, 0.0)));
    }

    fn sealed_boundary_scene() -> PolygonScene {
        PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        }
    }
}
