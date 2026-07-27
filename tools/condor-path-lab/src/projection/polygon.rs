//! Obstacle entity → polygonal scene projection.
//!
//! Builds a continuous [`PolygonScene`](condor_geometry::polygonal::PolygonScene)
//! in level-pixel space from Obstacle entities and their Vertices arrays. World
//! bounds match the level rectangle; free space is the complement of obstacles.

use condor_geometry::polygonal::{Point2, Polygon, PolygonScene, WorldBounds};

use crate::document::ActiveSurface;

use super::{ProjectionError, ProjectionIdentifiers, point_field_to_point2};

/// Session remaps for Obstacle entity and Vertices field identifiers.
#[derive(Debug, Clone, Default)]
pub struct PolygonProjectionConfig {
    /// Session remaps for Obstacle entity and Vertices field names.
    pub identifiers: ProjectionIdentifiers,
}

/// Continuous polygonal scene: level bounds plus Obstacle polygons in pixel space.
#[derive(Debug, Clone)]
pub struct PolygonProjection {
    /// Free-space scene in level-pixel coordinates.
    pub scene: PolygonScene,
    /// Number of Obstacle polygons included.
    pub obstacle_count: usize,
}

/// Builds a [`PolygonProjection`] from Obstacle entities on the active surface.
///
/// Each Obstacle needs a Vertices `Array<Point>` (≥3). Points convert from LDtk
/// cell `cx`/`cy` into level pixels via the IntGrid layer. World bounds match
/// the level `pxWid`×`pxHei` rectangle origin at (0, 0).
pub fn project_polygon(
    surface: &ActiveSurface,
    config: &PolygonProjectionConfig,
) -> Result<PolygonProjection, ProjectionError> {
    let ids = &config.identifiers;
    let mut obstacles = Vec::new();
    for entity in &surface.entities {
        if entity.identifier != ids.obstacle {
            continue;
        }
        let field = entity
            .fields
            .iter()
            .find(|f| f.identifier == ids.obstacle_vertices)
            .ok_or_else(|| {
                ProjectionError::MissingData(format!(
                    "Obstacle {} missing {} field",
                    entity.iid, ids.obstacle_vertices
                ))
            })?;
        let points = field
            .value
            .as_ref()
            .and_then(|v| v.as_array())
            .ok_or_else(|| {
                ProjectionError::Invalid(format!(
                    "Obstacle {} Vertices must be an array",
                    entity.iid
                ))
            })?;
        if points.len() < 3 {
            return Err(ProjectionError::Invalid(format!(
                "Obstacle {} needs at least 3 vertices",
                entity.iid
            )));
        }
        let mut verts = Vec::with_capacity(points.len());
        for p in points {
            verts.push(point_field_to_point2(p, surface)?);
        }
        obstacles.push(Polygon::new(verts));
    }

    let scene = PolygonScene {
        world_bounds: WorldBounds::new(
            Point2::new(0.0, 0.0),
            Point2::new(surface.px_wid as f64, surface.px_hei as f64),
        ),
        obstacles,
    };
    let obstacle_count = scene.obstacles.len();
    Ok(PolygonProjection {
        scene,
        obstacle_count,
    })
}
