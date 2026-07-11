//! Any-angle grid pathfinding types, line-of-sight checks, and benchmark fixtures.
//!
//! Any-angle search uses continuous coordinates on a blocked grid with Euclidean
//! edge costs between mutually visible points.

use serde::Deserialize;
use std::{error::Error, fmt};

use crate::{
    error::{ArtifactDataError, ArtifactLoadError},
    grid::Grid,
    point::Point,
    polygonal::Point2,
    search::SearchOutcome,
};

/// Embedded any-angle benchmark pack with prebuilt grids and requests.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAngleBenchmarkPack {
    pub pack_id: String,
    pub format_version: u32,
    pub scenarios: Vec<AnyAngleBenchmarkScenario>,
}

/// One any-angle benchmark scenario with grid, request, and catalog metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAngleBenchmarkScenario {
    pub benchmark_path: String,
    pub scenario_id: String,
    pub family: String,
    pub slice: String,
    pub benchmark_reason: String,
    pub width: usize,
    pub height: usize,
    pub grid: Grid,
    pub request: AnyAngleSearchRequest,
}

impl AnyAngleBenchmarkScenario {
    #[must_use]
    pub fn benchmark_id(&self, algorithm: &str) -> String {
        format!("{algorithm}/{}", self.benchmark_path)
    }
}

/// Loads the embedded any-angle benchmark pack.
///
/// # Errors
///
/// Returns [`ArtifactLoadError`] when the embedded manifest is malformed or a
/// scenario cannot be materialized.
pub fn load_any_angle_benchmark_pack() -> Result<AnyAngleBenchmarkPack, ArtifactLoadError> {
    load_any_angle_benchmark_pack_from_str(include_str!(
        "../fixtures/any_angle_benchmark_pack_v0.toml"
    ))
    .map_err(ArtifactLoadError::any_angle)
}

fn load_any_angle_benchmark_pack_from_str(
    manifest: &str,
) -> Result<AnyAngleBenchmarkPack, ArtifactDataError> {
    let pack: AnyAngleBenchmarkPackManifest = toml::from_str(manifest)?;
    if pack.format_version != 1 {
        return Err(ArtifactDataError::unsupported_version(
            "any-angle benchmark pack",
            pack.format_version,
        ));
    }

    let scenarios = pack
        .scenarios
        .into_iter()
        .map(build_benchmark_scenario)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(AnyAngleBenchmarkPack {
        pack_id: pack.pack_id,
        format_version: pack.format_version,
        scenarios,
    })
}

#[derive(Debug, Deserialize)]
struct AnyAngleBenchmarkPackManifest {
    pack_id: String,
    format_version: u32,
    scenarios: Vec<AnyAngleBenchmarkScenarioSpec>,
}

#[derive(Debug, Deserialize)]
struct AnyAngleBenchmarkScenarioSpec {
    scenario_id: String,
    family: String,
    slice: String,
    benchmark_reason: String,
    width: usize,
    height: usize,
    start: [f64; 2],
    goal: [f64; 2],
    #[serde(default)]
    blocked_cells: Vec<[usize; 2]>,
}

fn build_benchmark_scenario(
    spec: AnyAngleBenchmarkScenarioSpec,
) -> Result<AnyAngleBenchmarkScenario, ArtifactDataError> {
    let mut grid = Grid::new(spec.width, spec.height)?;
    for blocked in spec.blocked_cells {
        grid.set_cell(
            Point::new(blocked[0], blocked[1]),
            crate::grid::Cell::Blocked,
        )?;
    }

    let request = AnyAngleSearchRequest::new(
        Point2::new(spec.start[0], spec.start[1]),
        Point2::new(spec.goal[0], spec.goal[1]),
    );

    Ok(AnyAngleBenchmarkScenario {
        benchmark_path: format!("{}/{}/{}", spec.slice, spec.family, spec.scenario_id),
        scenario_id: spec.scenario_id,
        family: spec.family,
        slice: spec.slice,
        benchmark_reason: spec.benchmark_reason,
        width: spec.width,
        height: spec.height,
        grid,
        request,
    })
}

/// Start and goal endpoints for an any-angle grid search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnyAngleSearchRequest {
    pub start: Point2,
    pub goal: Point2,
}

impl AnyAngleSearchRequest {
    /// Pairs continuous start and goal; validity is checked at search time, not here.
    #[must_use]
    pub fn new(start: Point2, goal: Point2) -> Self {
        Self { start, goal }
    }
}

/// Non-empty polyline in grid coordinates with Euclidean traversal cost.
#[derive(Debug, Clone, PartialEq)]
pub struct AnyAnglePath {
    points: Vec<Point2>,
    cost: f64,
}

/// Error returned when any-angle path construction violates invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AnyAnglePathBuildError {
    /// `from_points*` require at least one vertex.
    #[error("any-angle paths must contain at least one point")]
    Empty,
}

impl AnyAnglePath {
    /// Builds a path and sets cost to the sum of consecutive Euclidean segments.
    ///
    /// # Errors
    ///
    /// Returns [`AnyAnglePathBuildError::Empty`] when `points` is empty.
    pub fn from_points(points: Vec<Point2>) -> Result<Self, AnyAnglePathBuildError> {
        if points.is_empty() {
            return Err(AnyAnglePathBuildError::Empty);
        }
        let cost = points
            .windows(2)
            .map(|pair| pair[0].distance_to(pair[1]))
            .sum();
        Ok(Self { points, cost })
    }

    /// Builds a path with an explicit cost (callers must ensure consistency with geometry).
    ///
    /// # Errors
    ///
    /// Returns [`AnyAnglePathBuildError::Empty`] when `points` is empty.
    pub fn from_points_with_cost(
        points: Vec<Point2>,
        cost: f64,
    ) -> Result<Self, AnyAnglePathBuildError> {
        if points.is_empty() {
            return Err(AnyAnglePathBuildError::Empty);
        }
        Ok(Self { points, cost })
    }

    #[must_use]
    pub fn points(&self) -> &[Point2] {
        &self.points
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Always `false` for successfully constructed paths (`from_points*` reject empty).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// First vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn start(&self) -> Point2 {
        self.points[0]
    }

    /// Last vertex.
    ///
    /// # Panics
    ///
    /// Panics if the path is empty (cannot occur for values built via `from_points*`).
    #[must_use]
    pub fn goal(&self) -> Point2 {
        self.points[self.points.len() - 1]
    }

    /// Euclidean polyline length, or the explicit value from `from_points_with_cost`.
    #[must_use]
    pub const fn cost(&self) -> f64 {
        self.cost
    }
}

/// Counters produced by an any-angle search.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnyAngleSearchStats {
    pub visited_nodes: usize,
}

/// Invalid any-angle search request (endpoints rejected before search).
///
/// Unreachable but valid endpoints produce
/// [`SearchOutcome::NoPath`], not these variants.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnyAngleSearchError {
    /// Start is not a valid free-space position on the grid.
    InvalidStart { point: Point2 },
    /// Goal is not a valid free-space position on the grid.
    InvalidGoal { point: Point2 },
}

impl fmt::Display for AnyAngleSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidStart { point } => write!(formatter, "invalid any-angle start: {point:?}"),
            Self::InvalidGoal { point } => write!(formatter, "invalid any-angle goal: {point:?}"),
        }
    }
}

impl Error for AnyAngleSearchError {}

/// Validated result of an any-angle search.
pub type AnyAngleSearchResult =
    Result<SearchOutcome<AnyAnglePath, AnyAngleSearchStats>, AnyAngleSearchError>;

pub(crate) const fn found(path: AnyAnglePath, visited_nodes: usize) -> AnyAngleSearchResult {
    Ok(SearchOutcome::found(
        path,
        AnyAngleSearchStats { visited_nodes },
    ))
}

pub(crate) const fn not_found(visited_nodes: usize) -> AnyAngleSearchResult {
    Ok(SearchOutcome::no_path(AnyAngleSearchStats {
        visited_nodes,
    }))
}

impl SearchOutcome<AnyAnglePath, AnyAngleSearchStats> {
    #[must_use]
    pub const fn visited_nodes(&self) -> usize {
        self.stats().visited_nodes
    }

    #[must_use]
    pub fn cost(&self) -> Option<f64> {
        self.path().map(AnyAnglePath::cost)
    }
}

/// Any-angle grid pathfinding algorithm entrypoint.
///
/// Search uses continuous coordinates on a blocked [`Grid`] with Euclidean edge
/// costs between mutually visible points ([`has_line_of_sight`]).
pub trait AnyAnglePathfinder {
    /// Stable algorithm identifier for benchmarks, logs, and solver portfolios.
    fn name(&self) -> &'static str;

    /// Runs one any-angle search on `grid` for `request`.
    ///
    /// Returns `Err` for invalid endpoints, `Ok(NoPath)` when no route exists,
    /// and `Ok(Found)` with a non-empty polyline when a route is found.
    fn search(&self, grid: &Grid, request: AnyAngleSearchRequest) -> AnyAngleSearchResult;
}

/// Returns whether `start` and `end` are mutually visible on `grid`.
///
/// Coordinates are rounded to cell centers. The check uses no-corner-cut
/// semantics: diagonal sight lines cannot pass through opposite blocked corners.
#[must_use]
pub fn has_line_of_sight(grid: &Grid, start: Point2, end: Point2) -> bool {
    let mut x0 = start.x.round() as i64;
    let mut y0 = start.y.round() as i64;
    let x1 = end.x.round() as i64;
    let y1 = end.y.round() as i64;

    let mut dx = x1 - x0;
    let mut dy = y1 - y0;
    let mut f = 0;

    let sx = if dx < 0 {
        dx = -dx;
        -1
    } else {
        1
    };

    let sy = if dy < 0 {
        dy = -dy;
        -1
    } else {
        1
    };

    if dx >= dy {
        while x0 != x1 {
            f += dy;
            if f >= dx {
                if is_blocked(grid, x0 + (sx - 1) / 2, y0 + (sy - 1) / 2) {
                    return false;
                }
                y0 += sy;
                f -= dx;
            }
            if f != 0 && is_blocked(grid, x0 + (sx - 1) / 2, y0 + (sy - 1) / 2) {
                return false;
            }
            if dy == 0
                && is_blocked(grid, x0 + (sx - 1) / 2, y0)
                && is_blocked(grid, x0 + (sx - 1) / 2, y0 - 1)
            {
                return false;
            }
            x0 += sx;
        }
    } else {
        while y0 != y1 {
            f += dx;
            if f >= dy {
                if is_blocked(grid, x0 + (sx - 1) / 2, y0 + (sy - 1) / 2) {
                    return false;
                }
                x0 += sx;
                f -= dy;
            }
            if f != 0 && is_blocked(grid, x0 + (sx - 1) / 2, y0 + (sy - 1) / 2) {
                return false;
            }
            if dx == 0
                && is_blocked(grid, x0, y0 + (sy - 1) / 2)
                && is_blocked(grid, x0 - 1, y0 + (sy - 1) / 2)
            {
                return false;
            }
            y0 += sy;
        }
    }

    true
}

fn is_blocked(grid: &Grid, x: i64, y: i64) -> bool {
    if x < 0 || x >= grid.width() as i64 || y < 0 || y >= grid.height() as i64 {
        return true;
    }
    !grid.is_walkable(Point::new(x as usize, y as usize))
}
