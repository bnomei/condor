//! Planar projections from an active LDtk surface.
//!
//! Turns authored IntGrid / Obstacle / NavCell data into Condor runtime inputs
//! ([`GridProjection`], [`PolygonProjection`], [`NavmeshProjection`]). Solvers
//! never read LDtk JSON directly—this is the sole document→domain boundary.

mod grid;
mod navmesh;
mod polygon;

pub use grid::{GridProjection, project_grid};
pub use navmesh::{NavmeshProjection, NavmeshProjectionConfig, project_navmesh};
pub use polygon::{PolygonProjection, PolygonProjectionConfig, project_polygon};

use crate::document::{ActiveSurface, AssignmentConfig, EntityView};

/// Which projection family a solver requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionKind {
    /// Discrete rectangular grid (cell or grid-continuous endpoints).
    Grid,
    /// Continuous free-space polygon scene.
    Polygon,
    /// Convex-cell navmesh with portals.
    Navmesh,
}

/// Tagged planar scene produced from the active LDtk surface for a solver family.
#[derive(Debug, Clone)]
pub enum PlanarProjection {
    /// Grid substrate ready for discrete / any-angle / MAPF / replan solvers.
    Grid(GridProjection),
    /// Polygon scene for continuous free-space solvers.
    Polygon(PolygonProjection),
    /// Navmesh for static / prepared navmesh solvers.
    Navmesh(NavmeshProjection),
}

/// Projection failures: missing authored data versus invalid geometry/bounds.
#[derive(Debug, Clone)]
pub enum ProjectionError {
    /// Required IntGrid layer, entity, field, or mapping is absent.
    MissingData(String),
    /// Dimensions, polygon, portal link, or mesh validation failed.
    Invalid(String),
}

impl std::fmt::Display for ProjectionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingData(msg) | Self::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for ProjectionError {}

/// Session-only remaps for projection entity/field identifiers.
///
/// Defaults match Path Lab conventions (`Obstacle`/`Vertices`, `NavCell`/
/// `NavPortal` with `CellA`/`CellB`/`Left`/`Right`/`Enabled`). Never written
/// into LDtk; keep in memory beside assignment config.
#[derive(Debug, Clone)]
pub struct ProjectionIdentifiers {
    /// Agent/Goal assignment identifier remaps.
    pub assignment: AssignmentConfig,
    /// Obstacle entity identifier for polygon projection.
    pub obstacle: String,
    /// Obstacle vertices field identifier.
    pub obstacle_vertices: String,
    /// NavCell entity identifier.
    pub nav_cell: String,
    /// NavCell vertices field identifier.
    pub nav_cell_vertices: String,
    /// NavCell enabled field identifier.
    pub nav_cell_enabled: String,
    /// NavPortal entity identifier.
    pub nav_portal: String,
    /// Portal cell-A reference field.
    pub portal_cell_a: String,
    /// Portal cell-B reference field.
    pub portal_cell_b: String,
    /// Portal left endpoint field.
    pub portal_left: String,
    /// Portal right endpoint field.
    pub portal_right: String,
    /// Portal enabled field.
    pub portal_enabled: String,
}

impl Default for ProjectionIdentifiers {
    fn default() -> Self {
        Self {
            assignment: AssignmentConfig::default(),
            obstacle: "Obstacle".into(),
            obstacle_vertices: "Vertices".into(),
            nav_cell: "NavCell".into(),
            nav_cell_vertices: "Vertices".into(),
            nav_cell_enabled: "Enabled".into(),
            nav_portal: "NavPortal".into(),
            portal_cell_a: "CellA".into(),
            portal_cell_b: "CellB".into(),
            portal_left: "Left".into(),
            portal_right: "Right".into(),
            portal_enabled: "Enabled".into(),
        }
    }
}

/// Entity `px` as a continuous level-pixel `Point2` (no grid snap).
pub fn entity_px_point2(entity: &EntityView) -> condor_geometry::polygonal::Point2 {
    condor_geometry::polygonal::Point2::new(entity.px.0 as f64, entity.px.1 as f64)
}

/// Converts entity pixel position into an in-bounds IntGrid cell for grid solvers.
///
/// Uses the active layer offset and grid size (`px` → cell via Euclidean
/// division). Fails when the resulting cell lies outside the IntGrid extent.
pub fn grid_point_from_entity(
    entity: &EntityView,
    surface: &ActiveSurface,
) -> Result<condor_grid::Point, ProjectionError> {
    if surface.grid_size <= 0 {
        return Err(ProjectionError::Invalid(
            "IntGrid layer has invalid grid size".into(),
        ));
    }
    let x = (entity.px.0 - surface.layer_offset.0).div_euclid(surface.grid_size);
    let y = (entity.px.1 - surface.layer_offset.1).div_euclid(surface.grid_size);
    if x < 0 || y < 0 || x >= surface.grid_width || y >= surface.grid_height {
        return Err(ProjectionError::Invalid(format!(
            "entity {} grid endpoint out of bounds",
            entity.iid
        )));
    }
    Ok(condor_grid::Point::new(x as usize, y as usize))
}

/// LDtk Point field (`cx`/`cy` cell coords) → level-pixel `Point2`.
///
/// Multiplies by `grid_size` and adds the active IntGrid layer offset so
/// obstacle vertices and navmesh portals share the same continuous space.
pub fn point_field_to_point2(
    value: &serde_json::Value,
    surface: &ActiveSurface,
) -> Result<condor_geometry::polygonal::Point2, ProjectionError> {
    let cx = value
        .get("cx")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| ProjectionError::Invalid("Point missing cx".into()))?;
    let cy = value
        .get("cy")
        .and_then(|v| v.as_i64())
        .ok_or_else(|| ProjectionError::Invalid("Point missing cy".into()))?;
    let x = cx as f64 * surface.grid_size as f64 + surface.layer_offset.0 as f64;
    let y = cy as f64 * surface.grid_size as f64 + surface.layer_offset.1 as f64;
    Ok(condor_geometry::polygonal::Point2::new(x, y))
}
