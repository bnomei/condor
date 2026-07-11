//! Polygon obstacle scenes, free-space predicates, and benchmark fixture loading.
//!
//! A [`PolygonScene`] models continuous 2D free space inside axis-aligned
//! [`WorldBounds`] with simple polygon obstacles. Pathfinders and prepared maps
//! treat this as the authoritative geometry for walkability and Euclidean cost.
//!
//! ## Walkability contracts
//!
//! - [`PolygonScene::is_walkable`]: point is inside world bounds and not strictly
//!   inside any obstacle interior. Obstacle boundary points (non-sealed) count
//!   as free space.
//! - [`PolygonScene::segment_is_walkable`]: every sample of the open segment
//!   (endpoints, edge intersections, interval midpoints) must be traversable.
//! - **Sealed edges**: obstacle edges that lie on the world boundary are
//!   non-traversable. Endpoints on sealed edges fail
//!   [`PolygonScene::validate`] / `validate_source` / `validate_goal` even when
//!   they pass the looser point predicate used by some online checks.
//!
//! ## Validation vs search
//!
//! Static geometry (bounds, simple polygons, pairwise disjoint obstacles) is
//! checked by [`PolygonScene::validate_static`]. Search requests add endpoint
//! traversability. Fixture loaders enforce oracles (exact path cost or
//! structural no-path proofs) after geometry validation.

use serde::Deserialize;

use crate::{ArtifactDataError, ArtifactLoadError};

const MANIFEST: &str = include_str!("../fixtures/polygon_scene_pack_v0.toml");
const STRESS_MANIFEST: &str = include_str!("../fixtures/polygon_scene_stress_pack_v0.toml");
const EPSILON: f64 = 1e-9;

/// Which embedded polygon scene pack a multi-pack loader should open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonScenePackKind {
    /// Starter continuous pack (`polygon-scene-pack-v0-alpha`).
    Starter,
    /// Condor-owned continuous stress pack (`polygon-scene-stress-pack-v0-alpha`).
    Stress,
}

impl PolygonScenePackKind {
    /// Stable pack identifier stored in the TOML manifest.
    #[must_use]
    pub const fn pack_id(self) -> &'static str {
        match self {
            Self::Starter => "polygon-scene-pack-v0-alpha",
            Self::Stress => "polygon-scene-stress-pack-v0-alpha",
        }
    }

    /// Repository-relative path of the embedded fixture manifest.
    #[must_use]
    pub const fn manifest_path(self) -> &'static str {
        match self {
            Self::Starter => "fixtures/polygon_scene_pack_v0.toml",
            Self::Stress => "fixtures/polygon_scene_stress_pack_v0.toml",
        }
    }

    /// Loads and validates the embedded pack for this kind.
    ///
    /// # Errors
    ///
    /// Returns [`ArtifactLoadError`] when the manifest is malformed or a scene
    /// violates its geometry or oracle contract.
    pub fn load(self) -> Result<PolygonScenePack, ArtifactLoadError> {
        match self {
            Self::Starter => load_polygon_scene_pack(),
            Self::Stress => load_polygon_scene_stress_pack(),
        }
    }
}

/// Continuous 2D point in polygon-scene coordinates (not grid cells).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

impl Point2 {
    /// Constructs a scene-space point. No bounds or NaN checks.
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Euclidean distance to `other` (path cost for a single free-space segment).
    #[must_use]
    pub fn distance_to(self, other: Self) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl From<(f64, f64)> for Point2 {
    fn from((x, y): (f64, f64)) -> Self {
        Self::new(x, y)
    }
}

/// Axis-aligned rectangular world extent that bounds a [`PolygonScene`].
///
/// Free space is the closed rectangle minus obstacle interiors. Constructors do
/// not enforce `min < max`; call [`WorldBounds::validate`] before search setup.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    pub min: Point2,
    pub max: Point2,
}

/// Static geometry or endpoint validation failure for polygonal scenes.
///
/// Variants describe invariants required before online [`crate::PolygonPathfinder`]
/// search or prepared-map preprocess. Fixture loaders map these into artifact
/// load errors.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum PolygonValidationError {
    /// `min` is not strictly less than `max` on both axes (zero or negative area).
    #[error("polygon scene world bounds must have positive area")]
    InvalidWorldBounds,
    /// Obstacle ring has fewer than three vertices.
    #[error("polygon obstacle {obstacle_index} must have at least three vertices (found {actual})")]
    TooFewVertices {
        obstacle_index: usize,
        actual: usize,
    },
    /// Two vertices of the same obstacle coincide within geometry epsilon.
    #[error(
        "polygon obstacle {obstacle_index} repeats vertices {first_vertex_index} and {second_vertex_index}"
    )]
    DuplicateVertices {
        obstacle_index: usize,
        first_vertex_index: usize,
        second_vertex_index: usize,
    },
    /// Obstacle has near-zero signed area (degenerate ring).
    #[error("polygon obstacle {obstacle_index} must have non-zero area")]
    ZeroArea { obstacle_index: usize },
    /// Obstacle vertex lies outside the inclusive world rectangle.
    #[error(
        "polygon obstacle {obstacle_index} vertex {vertex_index} {vertex:?} must stay inside world bounds"
    )]
    VertexOutsideBounds {
        obstacle_index: usize,
        vertex_index: usize,
        vertex: Point2,
    },
    /// Non-adjacent edges of the same obstacle properly intersect.
    #[error(
        "polygon obstacle {obstacle_index} edges starting at vertices {first_edge_start_index} and {second_edge_start_index} intersect"
    )]
    SelfIntersection {
        obstacle_index: usize,
        first_edge_start_index: usize,
        second_edge_start_index: usize,
    },
    /// Two obstacles share interior points, edge crossings, or nested vertices.
    #[error("polygon obstacles {left_index} and {right_index} must be disjoint")]
    ObstaclesOverlap {
        left_index: usize,
        right_index: usize,
    },
    /// Start, goal, or source is outside free space (including sealed boundary).
    #[error("polygon scene {endpoint:?} endpoint {point:?} must lie in traversable free space")]
    EndpointNotTraversable {
        endpoint: PolygonEndpoint,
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
/// Does not auto-validate. Scene validation requires ≥3 distinct vertices,
/// non-zero area, vertices inside world bounds, no self-intersections, and
/// pairwise disjointness with other obstacles.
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
        if polygon_edges(self.vertices()).any(|(start, end)| point_on_segment(point, start, end)) {
            return false;
        }

        let mut inside = false;
        for (start, end) in polygon_edges(self.vertices()) {
            let crosses = ((start.y > point.y) != (end.y > point.y))
                && (point.x
                    < ((end.x - start.x) * (point.y - start.y) / (end.y - start.y)) + start.x);
            if crosses {
                inside = !inside;
            }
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

/// Start/goal pair for online [`crate::PolygonPathfinder`] search.
///
/// Coordinates are continuous scene space. Callers validate endpoints through
/// the scene (or accept pathfinder-reported invalid-endpoint errors).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolygonSearchRequest {
    pub start: Point2,
    pub goal: Point2,
}

impl PolygonSearchRequest {
    /// Builds a request without validating walkability.
    #[must_use]
    pub const fn new(start: Point2, goal: Point2) -> Self {
        Self { start, goal }
    }
}

/// Bounded free space with polygon obstacles and walkability predicates.
///
/// Public fields are the static scene snapshot: world rectangle plus obstacle
/// rings. Pathfinders and prepared maps treat geometry as immutable for a query.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonScene {
    pub world_bounds: WorldBounds,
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

    /// Whether the segment from `start` to `end` stays in free space.
    ///
    /// Rejects either endpoint when non-traversable (including sealed boundary),
    /// then samples every obstacle-edge intersection parameter and each open
    /// sub-interval midpoint. Visibility graphs and TFS use this as the edge
    /// legality predicate; cost is always Euclidean length of accepted segments.
    #[must_use]
    pub fn segment_is_walkable(&self, start: Point2, end: Point2) -> bool {
        if !point_is_traversable(self, start) || !point_is_traversable(self, end) {
            return false;
        }

        let mut parameters = vec![0.0, 1.0];
        for obstacle in &self.obstacles {
            for (edge_start, edge_end) in polygon_edges(obstacle.vertices()) {
                parameters.extend(segment_intersection_parameters(
                    start, end, edge_start, edge_end,
                ));
            }
        }

        sort_and_dedup_parameters(&mut parameters);

        for parameter in &parameters {
            let point = interpolate_segment(start, end, *parameter);
            if !point_is_traversable(self, point) {
                return false;
            }
        }

        for interval in parameters.windows(2) {
            let start_parameter = interval[0];
            let end_parameter = interval[1];
            if end_parameter - start_parameter <= EPSILON {
                continue;
            }

            let midpoint = interpolate_segment(start, end, (start_parameter + end_parameter) / 2.0);
            if !point_is_traversable(self, midpoint) {
                return false;
            }
        }

        true
    }

    /// Validates world bounds, obstacle geometry, and pairwise obstacle disjointness.
    ///
    /// # Errors
    ///
    /// Returns a [`PolygonValidationError`] for invalid bounds, obstacle
    /// geometry, or intersecting obstacles.
    pub fn validate_static(&self) -> Result<(), PolygonValidationError> {
        self.world_bounds.validate()?;

        for (obstacle_index, obstacle) in self.obstacles.iter().enumerate() {
            obstacle.validate_at(obstacle_index, self.world_bounds)?;
        }

        validate_obstacle_disjointness(&self.obstacles)?;

        Ok(())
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

/// Axis of a full-width/height obstacle that separates start from goal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeparationAxis {
    /// Obstacle spans the world vertically and splits left/right free space.
    Vertical,
    /// Obstacle spans the world horizontally and splits below/above free space.
    Horizontal,
}

/// Structural certificate that no continuous free-space path exists.
///
/// Used by fixture oracles; solvers still prove no-path by search exhaustion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoPathProof {
    /// Obstacle touches both opposite world boundaries on `axis` and endpoints
    /// lie on opposite sides of that separator.
    BoundarySeparator {
        obstacle_index: usize,
        axis: SeparationAxis,
    },
}

/// Expected search outcome attached to a polygon benchmark fixture.
#[derive(Debug, Clone, PartialEq)]
pub enum PolygonSceneOracle {
    /// Reachable: witness polyline must be walkable and match `expected_cost` within epsilon.
    ExactPathCost {
        expected_cost: f64,
        witness_path: Vec<Point2>,
    },
    /// Unreachable: structural separator proof checked at load time.
    NoPath { proof: NoPathProof },
}

/// One validated polygon benchmark scene with request and oracle metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonSceneFixture {
    pub scene_id: String,
    pub family: String,
    pub scene: PolygonScene,
    pub request: PolygonSearchRequest,
    pub oracle: PolygonSceneOracle,
}

impl PolygonSceneFixture {
    /// Criterion / report slice: `"reachable"` or `"no-path"`.
    #[must_use]
    pub fn benchmark_slice(&self) -> &'static str {
        match self.oracle {
            PolygonSceneOracle::ExactPathCost { .. } => "reachable",
            PolygonSceneOracle::NoPath { .. } => "no-path",
        }
    }

    /// Stable path fragment `{slice}/{family}/{scene_id}` for report grouping.
    #[must_use]
    pub fn benchmark_path(&self) -> String {
        format!(
            "{}/{}/{}",
            self.benchmark_slice(),
            self.family,
            self.scene_id
        )
    }

    /// Full benchmark id `{algorithm}/{benchmark_path}` for capture reports.
    #[must_use]
    pub fn benchmark_id(&self, algorithm: &str) -> String {
        format!("{algorithm}/{}", self.benchmark_path())
    }

    /// Human-readable reason string for scorecards and catalog exports.
    #[must_use]
    pub fn benchmark_reason(&self) -> String {
        let obstacle_count = self.scene.obstacles.len();
        let obstacle_label = if obstacle_count == 1 {
            "polygon obstacle"
        } else {
            "polygon obstacles"
        };

        match self.oracle {
            PolygonSceneOracle::ExactPathCost { .. } => {
                format!("Exact continuous scene with {obstacle_count} {obstacle_label}")
            }
            PolygonSceneOracle::NoPath { .. } => {
                format!("Continuous separator scene with {obstacle_count} {obstacle_label}")
            }
        }
    }
}

/// Loaded polygon benchmark pack: identity, format version, and validated fixtures.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonScenePack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenes: Vec<PolygonSceneFixture>,
}

/// Loads the embedded starter polygon scene pack (`polygon-scene-pack-v0-alpha`).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the manifest or any fixture fails validation.
pub fn load_polygon_scene_pack() -> Result<PolygonScenePack, ArtifactLoadError> {
    load_polygon_scene_pack_from_str(MANIFEST).map_err(ArtifactLoadError::polygon)
}

/// Loads the embedded continuous stress pack (`polygon-scene-stress-pack-v0-alpha`).
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the manifest or any fixture fails validation.
pub fn load_polygon_scene_stress_pack() -> Result<PolygonScenePack, ArtifactLoadError> {
    load_polygon_scene_pack_from_str(STRESS_MANIFEST).map_err(ArtifactLoadError::polygon)
}

fn load_polygon_scene_pack_from_str(manifest: &str) -> Result<PolygonScenePack, ArtifactDataError> {
    let pack: PolygonScenePackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "polygon scene pack",
            pack.format_version,
        ));
    }

    if pack.pack_id.trim().is_empty() {
        return Err(ArtifactDataError::empty_identifier(
            "polygon scene pack",
            "pack_id",
        ));
    }

    let scenes = pack
        .scenes
        .into_iter()
        .map(build_fixture)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(PolygonScenePack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenes,
    })
}

#[derive(Debug, Deserialize)]
struct PolygonScenePackManifest {
    pack_id: String,
    format_version: u32,
    scenes: Vec<PolygonSceneSpec>,
}

#[derive(Debug, Deserialize)]
struct PolygonSceneSpec {
    scene_id: String,
    family: String,
    world_bounds: [f64; 4],
    start: [f64; 2],
    goal: [f64; 2],
    #[serde(default)]
    obstacles: Vec<PolygonSpec>,
    oracle_kind: String,
    expected_cost: Option<f64>,
    witness_path: Option<Vec<[f64; 2]>>,
    proof_kind: Option<String>,
    proof_obstacle_index: Option<usize>,
    proof_axis: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PolygonSpec {
    vertices: Vec<[f64; 2]>,
}

fn build_fixture(spec: PolygonSceneSpec) -> Result<PolygonSceneFixture, ArtifactDataError> {
    if spec.family.trim().is_empty() {
        return Err(ArtifactDataError::missing_required_field(
            spec.scene_id.clone(),
            "family",
        ));
    }

    let scene = PolygonScene {
        world_bounds: WorldBounds::new(
            Point2::new(spec.world_bounds[0], spec.world_bounds[1]),
            Point2::new(spec.world_bounds[2], spec.world_bounds[3]),
        ),
        obstacles: spec
            .obstacles
            .into_iter()
            .map(|polygon| {
                Polygon::new(
                    polygon
                        .vertices
                        .into_iter()
                        .map(|vertex| Point2::new(vertex[0], vertex[1]))
                        .collect(),
                )
            })
            .collect(),
    };
    let request = PolygonSearchRequest::new(
        Point2::new(spec.start[0], spec.start[1]),
        Point2::new(spec.goal[0], spec.goal[1]),
    );

    scene.validate(request)?;

    let oracle = match spec.oracle_kind.as_str() {
        "exact-path-cost" => {
            let expected_cost = spec.expected_cost.ok_or_else(|| {
                ArtifactDataError::missing_required_field(spec.scene_id.clone(), "expected_cost")
            })?;
            let witness_path = spec
                .witness_path
                .ok_or_else(|| {
                    ArtifactDataError::missing_required_field(spec.scene_id.clone(), "witness_path")
                })?
                .into_iter()
                .map(|point| Point2::new(point[0], point[1]))
                .collect();

            PolygonSceneOracle::ExactPathCost {
                expected_cost,
                witness_path,
            }
        }
        "no-path" => {
            let proof_kind = spec.proof_kind.as_deref().ok_or_else(|| {
                ArtifactDataError::missing_required_field(spec.scene_id.clone(), "proof_kind")
            })?;
            let obstacle_index = spec.proof_obstacle_index.ok_or_else(|| {
                ArtifactDataError::missing_required_field(
                    spec.scene_id.clone(),
                    "proof_obstacle_index",
                )
            })?;
            let axis = match spec.proof_axis.as_deref() {
                Some("vertical") => SeparationAxis::Vertical,
                Some("horizontal") => SeparationAxis::Horizontal,
                Some(other) => {
                    return Err(ArtifactDataError::invalid_value(
                        spec.scene_id.clone(),
                        "proof_axis",
                        crate::ArtifactContractLocation::NONE,
                        other,
                    ));
                }
                None => {
                    return Err(ArtifactDataError::missing_required_field(
                        spec.scene_id.clone(),
                        "proof_axis",
                    ));
                }
            };

            let proof = match proof_kind {
                "boundary-separator" => NoPathProof::BoundarySeparator {
                    obstacle_index,
                    axis,
                },
                other => {
                    return Err(ArtifactDataError::invalid_value(
                        spec.scene_id.clone(),
                        "proof_kind",
                        crate::ArtifactContractLocation::NONE,
                        other,
                    ));
                }
            };

            PolygonSceneOracle::NoPath { proof }
        }
        other => {
            return Err(ArtifactDataError::invalid_value(
                spec.scene_id.clone(),
                "oracle_kind",
                crate::ArtifactContractLocation::NONE,
                other,
            ));
        }
    };

    validate_oracle(&scene, request, &oracle, spec.scene_id.as_str())?;

    Ok(PolygonSceneFixture {
        scene_id: spec.scene_id,
        family: spec.family,
        scene,
        request,
        oracle,
    })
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
    parameters.dedup_by(|left, right| (*left - *right).abs() <= EPSILON);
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
    let mut parameters = Vec::with_capacity(2);
    for point in [a_start, a_end, b_start, b_end] {
        if point_on_segment(point, a_start, a_end) && point_on_segment(point, b_start, b_end) {
            parameters.push(segment_parameter(point, a_start, a_end));
        }
    }

    if !parameters.is_empty() {
        sort_and_dedup_parameters(&mut parameters);
        return parameters;
    }

    if let Some(parameter) = proper_intersection_parameter(a_start, a_end, b_start, b_end) {
        parameters.push(parameter);
    }

    parameters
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
    let o1 = orientation(a_start, a_end, b_start);
    let o2 = orientation(a_start, a_end, b_end);
    let o3 = orientation(b_start, b_end, a_start);
    let o4 = orientation(b_start, b_end, a_end);

    let properly_crosses = (o1 > EPSILON && o2 < -EPSILON || o1 < -EPSILON && o2 > EPSILON)
        && (o3 > EPSILON && o4 < -EPSILON || o3 < -EPSILON && o4 > EPSILON);
    if !properly_crosses {
        return None;
    }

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

fn validate_oracle(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    oracle: &PolygonSceneOracle,
    scene_id: &str,
) -> Result<(), ArtifactDataError> {
    match oracle {
        PolygonSceneOracle::ExactPathCost {
            expected_cost,
            witness_path,
        } => validate_exact_path_oracle(scene, request, *expected_cost, witness_path, scene_id),
        PolygonSceneOracle::NoPath { proof } => {
            validate_no_path_proof(scene, request, *proof, scene_id)
        }
    }
}

fn validate_exact_path_oracle(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    expected_cost: f64,
    witness_path: &[Point2],
    scene_id: &str,
) -> Result<(), ArtifactDataError> {
    if witness_path.len() < 2 {
        return Err(ArtifactDataError::invalid_value(
            scene_id,
            "witness_path",
            crate::ArtifactContractLocation::NONE,
            witness_path.len(),
        ));
    }

    if witness_path.first() != Some(&request.start) {
        return Err(ArtifactDataError::inconsistent_data(
            scene_id,
            "witness_path/start",
            crate::ArtifactContractLocation::index(0),
            format!("{:?}", witness_path.first()),
        ));
    }

    if witness_path.last() != Some(&request.goal) {
        return Err(ArtifactDataError::inconsistent_data(
            scene_id,
            "witness_path/goal",
            crate::ArtifactContractLocation::index(witness_path.len() - 1),
            format!("{:?}", witness_path.last()),
        ));
    }

    for pair in witness_path.windows(2) {
        validate_polyline_segment(scene, pair[0], pair[1], scene_id)?;
    }

    let actual_cost = polyline_length(witness_path);
    if (actual_cost - expected_cost).abs() > EPSILON {
        return Err(ArtifactDataError::inconsistent_data(
            scene_id,
            "witness_path/expected_cost",
            crate::ArtifactContractLocation::NONE,
            actual_cost,
        ));
    }

    Ok(())
}

fn validate_no_path_proof(
    scene: &PolygonScene,
    request: PolygonSearchRequest,
    proof: NoPathProof,
    scene_id: &str,
) -> Result<(), ArtifactDataError> {
    match proof {
        NoPathProof::BoundarySeparator {
            obstacle_index,
            axis,
        } => {
            let obstacle = scene.obstacles.get(obstacle_index).ok_or_else(|| {
                ArtifactDataError::invalid_reference(
                    scene_id,
                    "proof_obstacle_index",
                    crate::ArtifactContractLocation::index(obstacle_index),
                    obstacle_index,
                )
            })?;
            let (min_x, max_x, min_y, max_y) = polygon_bounds(obstacle.vertices());

            match axis {
                SeparationAxis::Vertical => {
                    if (min_y - scene.world_bounds.min.y).abs() > EPSILON
                        || (max_y - scene.world_bounds.max.y).abs() > EPSILON
                    {
                        return Err(ArtifactDataError::inconsistent_data(
                            scene_id,
                            "proof_axis/world_bounds",
                            crate::ArtifactContractLocation::index(obstacle_index),
                            "vertical",
                        ));
                    }

                    let start_left = request.start.x < min_x;
                    let goal_left = request.goal.x < min_x;
                    let start_right = request.start.x > max_x;
                    let goal_right = request.goal.x > max_x;
                    if !((start_left && goal_right) || (start_right && goal_left)) {
                        return Err(ArtifactDataError::inconsistent_data(
                            scene_id,
                            "proof_axis/start_goal",
                            crate::ArtifactContractLocation::index(obstacle_index),
                            "vertical",
                        ));
                    }
                }
                SeparationAxis::Horizontal => {
                    if (min_x - scene.world_bounds.min.x).abs() > EPSILON
                        || (max_x - scene.world_bounds.max.x).abs() > EPSILON
                    {
                        return Err(ArtifactDataError::inconsistent_data(
                            scene_id,
                            "proof_axis/world_bounds",
                            crate::ArtifactContractLocation::index(obstacle_index),
                            "horizontal",
                        ));
                    }

                    let start_below = request.start.y < min_y;
                    let goal_below = request.goal.y < min_y;
                    let start_above = request.start.y > max_y;
                    let goal_above = request.goal.y > max_y;
                    if !((start_below && goal_above) || (start_above && goal_below)) {
                        return Err(ArtifactDataError::inconsistent_data(
                            scene_id,
                            "proof_axis/start_goal",
                            crate::ArtifactContractLocation::index(obstacle_index),
                            "horizontal",
                        ));
                    }
                }
            }

            Ok(())
        }
    }
}

fn validate_polyline_segment(
    scene: &PolygonScene,
    start: Point2,
    end: Point2,
    scene_id: &str,
) -> Result<(), ArtifactDataError> {
    if !scene.segment_is_walkable(start, end) {
        return Err(ArtifactDataError::inconsistent_data(
            scene_id,
            "witness_path",
            crate::ArtifactContractLocation::NONE,
            format!("{:?}->{:?}", start, end),
        ));
    }

    Ok(())
}

fn validate_obstacle_disjointness(obstacles: &[Polygon]) -> Result<(), PolygonValidationError> {
    for (left_index, left) in obstacles.iter().enumerate() {
        for (right_index, right) in obstacles.iter().enumerate().skip(left_index + 1) {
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

fn point_is_traversable(scene: &PolygonScene, point: Point2) -> bool {
    scene.world_bounds.contains(point)
        && !scene
            .obstacles
            .iter()
            .any(|obstacle| obstacle.contains_point_strict(point))
        && !point_on_sealed_boundary(scene, point)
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

fn point_on_sealed_boundary(scene: &PolygonScene, point: Point2) -> bool {
    scene.obstacles.iter().any(|obstacle| {
        polygon_edges(obstacle.vertices()).any(|(start, end)| {
            point_on_segment(point, start, end)
                && edge_lies_on_world_boundary(start, end, scene.world_bounds)
        })
    })
}

fn edge_lies_on_world_boundary(start: Point2, end: Point2, bounds: WorldBounds) -> bool {
    ((start.x - bounds.min.x).abs() <= EPSILON && (end.x - bounds.min.x).abs() <= EPSILON)
        || ((start.x - bounds.max.x).abs() <= EPSILON && (end.x - bounds.max.x).abs() <= EPSILON)
        || ((start.y - bounds.min.y).abs() <= EPSILON && (end.y - bounds.min.y).abs() <= EPSILON)
        || ((start.y - bounds.max.y).abs() <= EPSILON && (end.y - bounds.max.y).abs() <= EPSILON)
}

fn polyline_length(path: &[Point2]) -> f64 {
    path.windows(2)
        .map(|pair| pair[0].distance_to(pair[1]))
        .sum()
}

fn polygon_bounds(vertices: &[Point2]) -> (f64, f64, f64, f64) {
    let min_x = vertices
        .iter()
        .map(|vertex| vertex.x)
        .fold(f64::INFINITY, f64::min);
    let max_x = vertices
        .iter()
        .map(|vertex| vertex.x)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = vertices
        .iter()
        .map(|vertex| vertex.y)
        .fold(f64::INFINITY, f64::min);
    let max_y = vertices
        .iter()
        .map(|vertex| vertex.y)
        .fold(f64::NEG_INFINITY, f64::max);
    (min_x, max_x, min_y, max_y)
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
    let a_start_on_b = point_on_segment(a_start, b_start, b_end);
    let a_end_on_b = point_on_segment(a_end, b_start, b_end);
    let b_start_on_a = point_on_segment(b_start, a_start, a_end);
    let b_end_on_a = point_on_segment(b_end, a_start, a_end);
    if a_start_on_b || a_end_on_b || b_start_on_a || b_end_on_a {
        return true;
    }

    let o1 = orientation(a_start, a_end, b_start);
    let o2 = orientation(a_start, a_end, b_end);
    let o3 = orientation(b_start, b_end, a_start);
    let o4 = orientation(b_start, b_end, a_end);

    (o1 > EPSILON && o2 < -EPSILON || o1 < -EPSILON && o2 > EPSILON)
        && (o3 > EPSILON && o4 < -EPSILON || o3 < -EPSILON && o4 > EPSILON)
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
        Point2, Polygon, PolygonScene, PolygonSearchRequest, PolygonValidationError, WorldBounds,
        load_polygon_scene_pack_from_str,
    };
    use crate::{ArtifactContractError, ArtifactContractLocation, ArtifactDataError};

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
    fn rejects_self_intersecting_obstacles() {
        let manifest = r#"
pack_id = "polygon-scene-pack-v0-alpha"
format_version = 1

[[scenes]]
scene_id = "self-intersecting"
family = "invalid"
world_bounds = [0.0, 0.0, 10.0, 10.0]
start = [1.0, 1.0]
goal = [9.0, 1.0]
oracle_kind = "exact-path-cost"
expected_cost = 8.0
witness_path = [[1.0, 1.0], [9.0, 1.0]]

[[scenes.obstacles]]
vertices = [[2.0, 7.0], [4.0, 2.0], [8.0, 7.0], [2.0, 4.0], [8.0, 4.0]]
"#;

        let error = load_polygon_scene_pack_from_str(manifest).unwrap_err();
        assert!(matches!(
            error,
            ArtifactDataError::PolygonValidation(PolygonValidationError::SelfIntersection {
                obstacle_index: 0,
                first_edge_start_index: 0,
                second_edge_start_index: 2,
            })
        ));
    }

    #[test]
    fn rejects_overlapping_obstacles() {
        let manifest = r#"
pack_id = "polygon-scene-pack-v0-alpha"
format_version = 1

[[scenes]]
scene_id = "overlapping-obstacles"
family = "invalid"
world_bounds = [0.0, 0.0, 10.0, 10.0]
start = [1.0, 1.0]
goal = [9.0, 1.0]
oracle_kind = "exact-path-cost"
expected_cost = 8.0
witness_path = [[1.0, 1.0], [9.0, 1.0]]

[[scenes.obstacles]]
vertices = [[2.0, 2.0], [5.0, 2.0], [5.0, 5.0], [2.0, 5.0]]

[[scenes.obstacles]]
vertices = [[4.0, 3.0], [7.0, 3.0], [7.0, 6.0], [4.0, 6.0]]
"#;

        let error = load_polygon_scene_pack_from_str(manifest).unwrap_err();
        assert!(
            error.to_string().contains("must be disjoint"),
            "unexpected error: {error}"
        );
    }

    #[test]
    fn rejects_invalid_exact_path_cost_oracles() {
        let manifest = r#"
pack_id = "polygon-scene-pack-v0-alpha"
format_version = 1

[[scenes]]
scene_id = "wrong-cost"
family = "invalid"
world_bounds = [0.0, 0.0, 10.0, 10.0]
start = [1.0, 1.0]
goal = [9.0, 1.0]
oracle_kind = "exact-path-cost"
expected_cost = 7.0
witness_path = [[1.0, 1.0], [9.0, 1.0]]
"#;

        let error = load_polygon_scene_pack_from_str(manifest).unwrap_err();
        assert!(matches!(
            error,
            ArtifactDataError::Contract(contract)
                if *contract == ArtifactContractError::InconsistentData {
                artifact: "wrong-cost".into(),
                field: "witness_path/expected_cost".into(),
                location: ArtifactContractLocation::NONE,
                value: "8".into(),
            }
        ));
    }

    #[test]
    fn rejects_invalid_boundary_separator_proofs() {
        let manifest = r#"
pack_id = "polygon-scene-pack-v0-alpha"
format_version = 1

[[scenes]]
scene_id = "bad-proof"
family = "invalid"
world_bounds = [0.0, 0.0, 10.0, 10.0]
start = [2.0, 5.0]
goal = [8.0, 5.0]
oracle_kind = "no-path"
proof_kind = "boundary-separator"
proof_obstacle_index = 1
proof_axis = "vertical"

[[scenes.obstacles]]
vertices = [[4.0, 0.0], [6.0, 0.0], [6.0, 10.0], [4.0, 10.0]]
"#;

        let error = load_polygon_scene_pack_from_str(manifest).unwrap_err();
        assert!(matches!(
            error,
            ArtifactDataError::Contract(contract)
                if *contract == ArtifactContractError::InvalidReference {
                artifact: "bad-proof".into(),
                field: "proof_obstacle_index".into(),
                location: ArtifactContractLocation::index(1),
                value: "1".into(),
            }
        ));
    }

    #[test]
    fn rejects_requests_that_start_on_a_sealed_boundary_edge() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        };
        let request = PolygonSearchRequest::new(Point2::new(5.0, 0.0), Point2::new(2.0, 5.0));

        let error = scene.validate(request).unwrap_err();

        assert_eq!(
            error,
            crate::polygonal::PolygonValidationError::EndpointNotTraversable {
                endpoint: crate::polygonal::PolygonEndpoint::Start,
                point: Point2::new(5.0, 0.0),
            }
        );
    }

    #[test]
    fn rejects_sources_that_start_on_a_sealed_boundary_edge() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        };

        let error = scene.validate_source(Point2::new(5.0, 0.0)).unwrap_err();

        assert_eq!(
            error,
            crate::polygonal::PolygonValidationError::EndpointNotTraversable {
                endpoint: crate::polygonal::PolygonEndpoint::Source,
                point: Point2::new(5.0, 0.0),
            }
        );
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

        let error = scene.validate_goal(Point2::new(5.0, 5.0)).unwrap_err();

        assert_eq!(
            error,
            crate::polygonal::PolygonValidationError::EndpointNotTraversable {
                endpoint: crate::polygonal::PolygonEndpoint::Goal,
                point: Point2::new(5.0, 5.0),
            }
        );
    }

    #[test]
    fn rejects_segments_that_try_to_slide_along_a_sealed_boundary_edge() {
        let scene = PolygonScene {
            world_bounds: WorldBounds::new(Point2::new(0.0, 0.0), Point2::new(10.0, 10.0)),
            obstacles: vec![Polygon::new(vec![
                Point2::new(4.0, 0.0),
                Point2::new(6.0, 0.0),
                Point2::new(6.0, 10.0),
                Point2::new(4.0, 10.0),
            ])],
        };

        assert!(!scene.segment_is_walkable(Point2::new(4.5, 0.0), Point2::new(5.5, 0.0)));
    }
}
